# Continue work on another device

OMA can share a short handoff for an exact Git branch and, optionally, an issue or pull request. A Claude session on one computer can leave a blocker for a new Codex chat on another. The receiving chat needs neither a local workflow nor a search hit.

Sharing is **off by default**. Installing OMA starts no hub listener or hub requests. The gateway and client have their own configuration. Leave AgentMemory on its existing endpoint. It remains a rebuildable search layer. Honcho and `none` also work with the separate handoff option.

## 1. Choose what to share

Use the same OMA release on both clients and the gateway. This implementation requires a POSIX account, its normal home directory and the default `~/.oma/u/<slot>` profile store. Use trusted machines and checkouts. Keep `~/.oma-hub` outside Git, with no symlinks, owned by the account. Use mode `0700` for that directory and `0600` for each policy and key file. Run the following on all three hosts.

```sh
umask 077
mkdir -p "$HOME/.oma-hub"
chmod 700 "$HOME/.oma-hub"
```

Generate a new shared profile namespace once with `openssl rand -hex 16`. Copy this non-secret identifier to both clients. Use a different namespace for each group of profiles that should remain isolated. Keep each client's existing local profile UUID. In each trusted checkout, select the intended profile and **exactly the same branch**. Set the same optional issue or PR in the environment of OMA and the vendor.

```sh
export OMA_HANDOFF_WORK=issue:42
oma memory hub scope --namespace "$NAMESPACE"
```

Use `pr:42` for a PR or unset `OMA_HANDOFF_WORK` for branch-only work. Inspect the Git origin and branch on both machines before approving the binding. The preview uses the local [origin trust rules](../cli/state/event-spec.md#cross-vendor-handoff). Detached HEAD, ambiguous remotes, and untrusted clones do not qualify. The two `scope` objects must match. The `local` pins normally differ. They incorporate the checkout, profile slot and UUID, local repository and exact work. A fork, another branch of the same issue, or a new checkout needs separate approval. Keep the pins local.

## 2. Set up a private gateway

Use a dedicated Tailnet node with MagicDNS and HTTPS enabled. Restrict TCP 443 to the intended client devices in the [tailnet policy](https://tailscale.com/docs/features/access-control/acls). Remove any broader rule granting access to that node. Use its lowercase HTTPS origin, for example `https://hub.example.ts.net`, with no slash, port, path, user information or query. Clients validate TLS and reject redirects.

Generate a separate credential on the gateway for **each device**. Set `ORIGIN` to the real origin above. This writes one space-separated line containing the origin, device ID and a fresh 32-byte bearer secret. Only the device ID is printed.

```sh
umask 077
device=$(openssl rand -hex 16)
{ printf '%s %s ' "$ORIGIN" "$device" && openssl rand -hex 32; } > "$HOME/.oma-hub/$device.key"
printf '%s\n' "$device"
```

Transfer each key file through a secure channel to the same filename under that client's `~/.oma-hub`. Keep a copy on the gateway. Never put the key contents in JSON, command arguments, chat, the checkout or the AgentMemory configuration.

Create `~/.oma-hub/gateway.json` on the gateway. Replace the example values with the real origin, device IDs and the **scope only** from the previews. Add one exact grant per device and scope. Each grant permits reading and contributing summaries, including explicitly closing this work.

```json
{
  "version": 1,
  "origin": "https://hub.example.ts.net",
  "grants": [
    {
      "device": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      "scope": {
        "profile": "11111111111111111111111111111111",
        "repo": "22222222222222222222222222222222",
        "work": "33333333333333333333333333333333",
        "branch": "44444444444444444444444444444444"
      }
    },
    {
      "device": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
      "scope": {
        "profile": "11111111111111111111111111111111",
        "repo": "22222222222222222222222222222222",
        "work": "33333333333333333333333333333333",
        "branch": "44444444444444444444444444444444"
      }
    }
  ]
}
```

Start `oma memory hub serve` in the foreground, or under a supervisor running as that account. Run a single instance per store. The only listener is `127.0.0.1:43117`. In another terminal on that node, configure [Tailscale Serve](https://tailscale.com/docs/reference/tailscale-cli/serve) for private TLS termination.

```sh
tailscale serve --bg --https=443 http://127.0.0.1:43117
tailscale serve status
```

Check that the displayed HTTPS origin matches the key files and that only authorized Tailnet devices can connect. Keep Funnel disabled. Never publish the loopback port or point the proxy at AgentMemory. OMA accepts only `POST /v1/sync` and implements no admin or forwarding routes.

## 3. Enable the clients and hand off

On each client create `~/.oma-hub/client.json` with that client's device ID. Paste the entire result of its own scope preview as an entry in `bindings`. Use exactly one matching binding.

```json
{
  "version": 1,
  "origin": "https://hub.example.ts.net",
  "device": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "bindings": [
    {
      "local": "55555555555555555555555555555555",
      "scope": {
        "profile": "11111111111111111111111111111111",
        "repo": "22222222222222222222222222222222",
        "work": "33333333333333333333333333333333",
        "branch": "44444444444444444444444444444444"
      }
    }
  ]
}
```

Only new captures with an approved binding enter the outbox. On device A, use a normal workflow or record an explicit summary with a fresh local session ID.

```sh
oma state emit blocker.raised '{"summary":"Waiting for the fixture","remediation":"Check the sample data"}' --session-id "handoff-$(openssl rand -hex 12)"
oma memory hub sync --json
```

On device B, check out the same commit for checkpoint recall. Run `oma memory hub sync --json` **before** opening the new vendor chat. A successful sync reports `synced` and a revision. A busy detached drain may still be finishing, and each drain sends at most 16 pending records. Confirm `remaining` is zero on A and the revision has reached B. Open the new chat and ask `이어서 해줘`. The bounded card labels the shared writer and age. Verify the evidence locally before acting.

Prompt boundaries and new captures also launch a detached sync when eligible. The hook reads only the local cache. A first prompt with an empty cache can finish before the first pull. An empty card leaves the next prompt eligible. A previously shown card stays deduplicated until a new boundary. Nothing copies code, uncommitted changes or the previous session. Each machine retains its own L1 history, approvals and active workflow.

## What crosses the network

| Record | Shared fields |
| --- | --- |
| `decision.made` | Subject, decision, rationale |
| `attempt.failed` | Cause, resolution, optional gate and base commit |
| `blocker.raised` | Summary, optional severity and remediation |
| `work.checkpoint` | Base commit, staged, unstaged and untracked counts, verification and next step, or a terminal closed marker |

The protocol adds opaque profile, repository, work, branch, device, writer and event identifiers, time, sequence, predecessor and revision information. The server keeps the latest summary of each kind per writer and digest receipts for deduplication. It rejects unknown fields, credentials outside the grant, unsafe text and oversized messages. Text fields are single-line and capped at 160 characters. The client redacts suspect fields before export. Prompts, transcripts, paths, patches, event envelopes, gate output, fingerprints and whole indexes have no wire fields. **Write summaries for the authorized readers.** Pattern matching cannot identify every secret embedded in prose. Never paste private material into a summary. Hashes of predictable identifiers can be guessed. The gateway operator can read shared text.

Local evidence takes priority in the same quoted, untrusted card. Shared entries never supply a session ID, an instruction or an approval. The usual age limit and checkpoint HEAD checks apply. The 500-byte target, 800-byte ceiling and separate 200 ms optional search budget are unchanged. Offline machines can show cached evidence until they learn about revocation or closure.

## Recovery and shutdown

- **Offline.** L1 remains immediately available. Durable intents reference exact committed events. Local provider receipts and hub receipts advance separately. Retry on subsequent activity backs off from two seconds to five minutes. Use `oma memory hub sync --recover` after restoring connectivity. Keep the original checkout, profile and L1 log until delivery finishes. Archived or removed source sessions cannot be replayed from their digest alone.
- **Quarantine.** A rejected key, grant, redirect, conflict or invalid reply suspends automatic sync and hides that cache. Restore the original binding, key and endpoint before using `--recover`. A different origin gets a different queue. Never rename or copy a queue to redirect older records. `unavailable` also covers a missing binding, unsafe permissions or corrupt local state. Inspect those files privately.
- **Close work.** An explicit local `work.checkpoint` with `closed: true` and the [required checkpoint fields](../cli/state/event-spec.md#workcheckpoint) permanently closes the shared scope. Ending a chat does not close work. A competing write can cause `conflict`. Run `sync --recover` to see the conflicting revision again. Review the competing work with its owner. Only if closure is still intended, run `oma memory hub sync --confirm-close <revision>` with that exact revision. Closure removes the summaries and retains the tombstone and deduplication receipts. It leaves each device's own L1 evidence untouched. Start new work with a new scope.
- **Revoke or rotate.** Remove that device's grants and key file on the gateway. Policy and keys are checked on every request. Replace the client and gateway key files with a new secret for the same device and origin before restoring grants and running `--recover`. Revocation cannot erase an offline copy or previously rendered card.
- **Disable.** Remove the binding or move `client.json` outside `~/.oma-hub`, then remove the local key. Revoke server access first if in-flight requests must be denied. Stop the gateway process and disable its dedicated proxy with `tailscale serve --https=443 off`. Keep private backups of `gateway-*.json` including tombstones. Never roll an active store back to an older snapshot.
- **Limits.** This single-host gateway accepts 8 KiB requests, 256 KiB responses, 32 writer streams and 4,095 ordinary updates per scope, with room for a final close. Each local session can create a writer. At capacity the gateway refuses new writes instead of evicting history. Move new work to a fresh scope. After unrecoverable store loss, retire the old grants and enroll a fresh namespace on all clients. Never rebuild shared ordering from AgentMemory search results.
