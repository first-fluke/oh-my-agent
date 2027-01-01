import { exchangeHub, HubConflict, HubRejected } from "../io/hub-client.js";
import { resolveHandoffScope } from "./handoff-scope.js";
import { readHubState, saveHubState } from "./hub-cache.js";
import { pendingHubUpdates } from "./hub-outbox.js";
import { digest, type HubSnapshot, stream } from "./hub-protocol.js";
import { type HubTarget, hubTarget } from "./hub-target.js";
import { claimMemoryRetries } from "./memory-retry-claims.js";
import { acquireMemoryRetryDrainLock } from "./memory-retry-queue.js";

function checkProgress(old: HubSnapshot | undefined, view: HubSnapshot) {
  if (!old) return;
  if (
    view.revision < old.revision ||
    (view.revision === old.revision && digest(old) !== digest(view)) ||
    (old.closed && !view.closed)
  )
    throw new HubRejected();
  if (view.closed) return;
  for (const prior of old.entries) {
    const successor = view.entries.find(
      (e) => stream(e) === stream(prior) && e.seq === prior.seq + 1,
    );
    if (successor && successor.prev !== prior.id) throw new HubRejected();
    const next = view.entries.find(
      (e) =>
        stream(e) === stream(prior) && e.summary.kind === prior.summary.kind,
    );
    if (
      !next ||
      next.seq < prior.seq ||
      (next.seq === prior.seq && digest(next) !== digest(prior))
    )
      throw new HubRejected();
  }
}

interface SyncOptions {
  target?: string;
  recover?: boolean;
  confirmClose?: string;
}

async function syncClaimed(target: HubTarget, options: SyncOptions) {
  const state = readHubState(target);
  const recover = options.recover || options.confirmClose !== undefined;
  let delivered = 0;
  // A writer can commit while the tombstone is in flight. Keep its L1
  // evidence and explicitly report any updates the closed hub never ACKed.
  const closed = () => ({
    status: "closed",
    delivered,
    remaining: pendingHubUpdates(target, state.acks).length,
  });
  if (state.view?.closed) return closed();
  if (state.quarantined && !recover) return { status: "quarantined" };
  if (Date.now() < state.retryAt && !recover)
    return { status: "backoff", retryAt: state.retryAt };
  let closeId: string | undefined;
  let preparing = true;
  try {
    let pending = pendingHubUpdates(target, state.acks);
    // Each append also pulls the bounded view. An idle reader sends scope only.
    if (!pending.length) pending.push({ scope: target.scope });
    for (let sent = 0; sent < 16 && pending.length; sent++) {
      // A parallel session may have appended while the earlier requests ran.
      // Re-read under the same claim, without holding a lock over the network.
      if (pending[0]?.ifRevision !== undefined) {
        preparing = true;
        pending = pendingHubUpdates(target, state.acks);
      }
      const request = pending.shift();
      if (!request) break;
      preparing = false;
      const { update } = request;
      if (request.ifRevision !== undefined && update) {
        closeId = update.id;
        if (options.confirmClose !== undefined) {
          // Confirmation applies only to the previously reviewed conflict.
          // Newly delivered local writes require another review, even if
          // the caller happened to guess the resulting revision.
          if (
            delivered ||
            !state.quarantined ||
            state.closeConflict !== closeId ||
            !state.view ||
            options.confirmClose !== String(state.view.revision)
          )
            throw new HubConflict();
          request.ifRevision = state.view.revision;
        }
      }
      const { view, ack } = await exchangeHub(target, request);
      checkProgress(state.view, view);
      if (update && ack === update.id) {
        state.acks[update.writer] = { seq: update.seq, id: ack };
        delivered++;
      }
      state.view = view;
      state.refreshedAt = Date.now();
      state.failures = 0;
      state.retryAt = 0;
      state.quarantined = false;
      delete state.closeConflict;
      // The ACK advances atomically with the cache, independently of any
      // semantic provider. A lost reply replays exactly the same update.
      saveHubState(target, state);
      if (view.closed) return closed();
    }
    return {
      status: "synced",
      delivered,
      remaining: pending.length,
      revision: state.view?.revision,
    };
  } catch (error) {
    if (preparing || error instanceof HubRejected || state.quarantined) {
      state.quarantined = true;
      delete state.closeConflict;
      saveHubState(target, state);
      if (error instanceof HubConflict) {
        let view: HubSnapshot;
        try {
          view = (await exchangeHub(target, { scope: target.scope })).view;
          checkProgress(state.view, view);
        } catch {
          // An unverifiable revision cannot authorize confirmation.
          return { status: "quarantined", delivered };
        }
        state.view = view;
        state.refreshedAt = Date.now();
        state.quarantined = !view.closed;
        if (!view.closed && closeId) state.closeConflict = closeId;
        saveHubState(target, state);
        if (view.closed) return closed();
        return { status: "conflict", delivered, revision: view.revision };
      }
      return { status: "quarantined", delivered };
    }
    state.failures = Math.min(10, state.failures + 1);
    state.retryAt = Date.now() + Math.min(300_000, 1000 * 2 ** state.failures);
    saveHubState(target, state);
    return { status: "offline", delivered, retryAt: state.retryAt };
  }
}

async function transaction<T>(projectDir: string, run: () => T) {
  const release = await acquireMemoryRetryDrainLock(projectDir, 1000);
  try {
    return run();
  } finally {
    release();
  }
}

export async function syncHub(projectDir: string, options: SyncOptions = {}) {
  try {
    const target = hubTarget(
      projectDir,
      resolveHandoffScope(projectDir, "hub-sync"),
    );
    if (options.target && options.target !== target.tag)
      return { status: "quarantined" };
    const claim = await transaction(projectDir, () =>
      claimMemoryRetries(projectDir, [`hub-${target.tag}`]),
    );
    if (!claim) return { status: "busy" };
    try {
      return await syncClaimed(target, options);
    } finally {
      await transaction(projectDir, claim.release);
    }
  } catch {
    // No raw exceptions, config, event text or credentials in CLI diagnostics.
    return { status: "unavailable" };
  }
}
