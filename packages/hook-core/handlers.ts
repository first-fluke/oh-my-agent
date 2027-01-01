import type {
  HandlerCtx,
  HandlerResult,
  HookInput,
} from "../../.agents/hooks/core/types.js";

export type RunFn = (
  input: HookInput,
  ctx: HandlerCtx,
) => Promise<HandlerResult | null>;

/** Loads a handler when it is its turn, so that an event pays for its own only. */
export function onDemand(load: () => Promise<{ run: RunFn }>): RunFn {
  return async (input, ctx) => (await load()).run(input, ctx);
}

export const CORE_HANDLERS: Readonly<Record<string, RunFn>> = {
  "keyword-detector": onDemand(
    () => import("../../.agents/hooks/core/keyword-detector.js"),
  ),
  "skill-injector": onDemand(
    () => import("../../.agents/hooks/core/skill-injector.js"),
  ),
  "skill-route": onDemand(
    () => import("../../.agents/hooks/core/skill-route.js"),
  ),
  "code-intelligence-primer": onDemand(
    () => import("../../.agents/hooks/core/code-intelligence-primer.js"),
  ),
  "state-boundary": onDemand(
    () => import("../../.agents/hooks/core/state-boundary.js"),
  ),
  "scm-guard": onDemand(() => import("../../.agents/hooks/core/scm-guard.js")),
  "code-intelligence-guard": onDemand(
    () => import("../../.agents/hooks/core/code-intelligence-guard.js"),
  ),
  "role-guard": onDemand(
    () => import("../../.agents/hooks/core/role-guard.js"),
  ),
  "refactor-guard": onDemand(
    () => import("../../.agents/hooks/core/refactor-guard.js"),
  ),
  "test-filter": onDemand(
    () => import("../../.agents/hooks/core/test-filter.js"),
  ),
  "persistent-mode": onDemand(
    () => import("../../.agents/hooks/core/persistent-mode.js"),
  ),
};
