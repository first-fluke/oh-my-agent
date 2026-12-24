/**
 * Live evaluation issues one subprocess per arm, neighbor arm, and judge
 * call. Running them strictly one after another makes a run last as long as
 * all of those waits together; a small bounded pool keeps the same recordings
 * and scores while overlapping them.
 */
export const DEFAULT_EVAL_CONCURRENCY = 4;
export const MAX_EVAL_CONCURRENCY = 16;

export function evalConcurrency(): number {
  const configured = Number.parseInt(
    process.env.OMA_SKILL_EVAL_CONCURRENCY ?? "",
    10,
  );
  if (!Number.isFinite(configured)) return DEFAULT_EVAL_CONCURRENCY;
  return Math.min(MAX_EVAL_CONCURRENCY, Math.max(1, configured));
}

/**
 * A pool that every model process of an evaluation goes through. Tasks may
 * overlap as they like: at most `limit` processes run at any time.
 */
export function createDispatchPool(limit = evalConcurrency()) {
  let free = limit;
  const waiting: Array<() => void> = [];
  return async <T>(dispatch: () => T | Promise<T>): Promise<T> => {
    if (free > 0) free -= 1;
    else await new Promise<void>((resolve) => waiting.push(resolve));
    try {
      return await dispatch();
    } finally {
      const next = waiting.shift();
      if (next) next();
      else free += 1;
    }
  };
}
