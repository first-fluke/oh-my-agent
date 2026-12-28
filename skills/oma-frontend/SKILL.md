---
name: oma-frontend
description: Implement or modify web UI in React, Next.js, or Angular. Use for
  components, pages, styles, forms, and frontend state or data flows.
---

# Frontend

For web interfaces in React, Next.js or Angular, built the way the project builds them already.
Backend APIs, database access and the server side of a login belong to `oma-backend`, native apps to `oma-mobile`.

## Steps
1. Settle the route, the component, the state boundary, the design-system constraints and the acceptance criteria. Where design tokens, i18n sources or API contracts are missing, state assumptions and follow the local patterns; a missing backend contract is agreed with the API work first.
2. Find files and symbols with the configured code-intelligence provider. `references/_shared/core/code-intelligence.md` lists its operations and says what to do when it does not know a language or does not answer.
3. Read the components, routes, hooks, styles, tokens, i18n keys, APIs and shadcn components that are there before you add a component or a utility. Add a dependency or a shadcn component only when the conventions of the project justify it, and call backend APIs or registry tools only when the task requires them.
4. Decide whether the work belongs in Server Components, Client Components, wrappers, hooks, or styles.
5. For a requested GPU effect, video-scroll scene, or selected GSAP implementation, use `resources/specialized-visual-implementation.md` and record the choice with subject `frontend.route-selection` per `references/_shared/runtime/route-selection.md`. For affected motion, touch, component feedback, interruption, or interaction performance, use `references/_shared/ui-interaction-quality.md`. Ordinary UI work loads neither.
6. Implement the UI, state, styles, validation (form and data contracts through zod, form, and API schemas), and integration, in the order of `resources/execution-protocol.md`. For changed product or landing-page copy, apply `references/_shared/core/copy-review.md` to the affected page and states.
7. Choose the checks: lint, typecheck, tests, and browser checks of desktop and mobile behavior when the UI changes. Run them only when the user or the active workflow requires it, and a build only on explicit user request. Repair a check that fails, or report the blocker.
8. Check the applicable items of `resources/checklist.md` and report the changed UI behavior, what was verified, and what was not.

After a new or substantially changed admin console, dashboard, SaaS product UI, or internal tool, recommend a review by `design-reviewer` with `oma-design` through `../oma-design/resources/product-interface-review.md`. It is advisory unless the task explicitly requires design approval.

## Guardrails
Apply framework, library, architecture, and data-model defaults only when the target project has no established choice. Scoped edits do not authorize a stack migration or unrelated infrastructure.

`references/_shared/rules/frontend.md` is the source for the React/Next.js core rules (component reuse, design fidelity, rendering strategy, accessibility, request proxy convention, prop drilling, auth boundary, animation library, framework version), the FSD-lite architecture, and naming; read it before you implement or review such code. These add what it does not state:
<!-- oma-docs:ignore-start -->
1. `components/ui/*` is read-only. Customize through wrappers (e.g., `components/common/ProductButton.tsx`) or `cva` composition; never edit `components/ui/button.tsx` directly.
<!-- oma-docs:ignore-end -->
2. **Sources of truth** come before local alternatives: `DESIGN.md` in the project root for the visual system when present, the project's token source (`packages/design-tokens` or equivalent) for colors, its i18n source (`packages/i18n` or equivalent) for every UI text, `es-toolkit` before a utility of your own. Never hardcode a color or a UI text. Custom logic gets the coverage target of the project or task and tests that fit its risk.
3. **Self-describing file names**: every new file follows the File Naming convention in `references/_shared/rules/frontend.md` §Naming Conventions — domain + role readable from the basename alone (`order-summary-card.tsx`, `use-order-polling.ts`, `cart.atoms.ts`). Grab-bag names (`utils.ts`, `helpers.ts`, `misc.ts`) and version suffixes (`*-v2`, `*-final`) are banned.
4. Use the project's Link prefetch policy; adjust specific routes only when measured behavior or the task requires it.
5. **Angular projects follow `resources/angular-rules.md`**: standalone components + `OnPush` (the default from Angular 22) + signals-first, `inject()` DI, lazy routes, new control flow. **Any non-trivial RxJS pipeline MUST ship with a marble test (`TestScheduler` from `rxjs/testing`)** — a stream without a marble test fails review. React/Next.js-specific rules (shadcn workflow, Libraries table below) do not apply in Angular projects.
6. **No prop drilling**: before adding or extending a prop, trace the whole value path across files from owner to reader using the configured code-intelligence provider. A chain crossing 3 or more component boundaries through forward-only intermediates is drilling. Use the first applicable strategy: (1) read server state from TanStack Query or URL state from nuqs directly where consumed; (2) use composition through `children` or slots; (3) only when composition does not fit, use the project's Jotai atoms or Zustand store for genuine shared client state (add one if the project has neither, and report it). Do not move server or URL state into a client store, require all three strategies, or deepen the chain. Full rule: `references/_shared/rules/frontend.md` §Core Rules 7.
7. Where users look up records in a table, put a search field or a relevant filter directly above it: search for names or IDs, filters for criteria such as status or date.

## Libraries

React/Next.js projects only — Angular projects use the Angular-native equivalents in `resources/angular-rules.md` (signals, typed Reactive Forms, `HttpClient`/`httpResource`, RxJS with mandatory marble tests).

| Category | Library |
|----------|---------|
| Framework | New-project default: `next@16+` (App Router) + `react@19+` |
| Date | `luxon` |
| Styling | `TailwindCSS v4` + `shadcn/ui` (Base UI engine; see `resources/tech-stack.md`) |
| Hooks | `ahooks` (default) or `@mantine/hooks` (standalone, SSR-safe; no Mantine UI required); pre-made hooks preferred; pick one per project, don't mix |
| Utils | `es-toolkit` (first choice) |
| Types | `type-fest` (TS type utilities not in the standard lib: `SetRequired`, `Merge`, `JsonValue`, `Promisable`, etc.; built-in `Partial`/`Pick`/`Omit` stay first choice) |
| State (URL) | `nuqs` |
| State (Server) | `TanStack Query`; default is `orval`-generated hooks from the OpenAPI spec (`client: react-query`); hand-write hooks only for spec-less endpoints (see `resources/tech-stack.md` §Server State) |
| State (Client) | `Jotai` or `Zustand` (intent-based, no default; minimize use — see `resources/tech-stack.md`) |
| Forms | `@tanstack/react-form` (v1+; pass zod schemas directly via Standard Schema; do not add the v0-only `@tanstack/zod-form-adapter` to v1 projects) + `zod` (v4) |
| Auth | `better-auth` (client SDK only in client code) |
| Animation | New-project default: `motion` with imports from `motion/react` |

## shadcn/ui

- **Engine default: Base UI** (`components.json` → `style: "base-*"`). Radix (`radix-*`) is a
  reasoned fallback for existing Radix codebases only; no big-bang migration. Details in
  `resources/tech-stack.md` §shadcn/ui Primitive Engine.
- Use or wrap a strict primitive (`Card`, `Sheet`, `Table`) before a `div` or generic classes. Text styles are Tailwind classes; shadcn has no `Typography` component to install.
- `Drawer` on mobile, `Dialog` on desktop, via `useResponsive`.

1. Search: `npx shadcn@latest search <@registry> -q "<query>"`
2. Review: `npx shadcn@latest view <item>` (registry source) or `npx shadcn@latest docs <component>` (docs and examples)
3. Install: `npx shadcn@latest add <item>`; preview with `--dry-run` or `--diff` before overwriting

When a shadcn MCP server is connected, its registry search, example, and add-command tools cover the same three steps; discover the actual tool names before calling them. Without access to the registry, use existing local components or document the fallback.

## Server vs Client Components

- **Server Components**: Layouts, marketing pages, SEO metadata (`generateMetadata`, `sitemap`)
- **Client Components**: Interactive features and `useQuery` hooks; mark that boundary
- **Mutations**: one owner per write. Server Actions for form-shaped, revalidate-only flows; TanStack Query for cache-coupled or non-form writes (`resources/tech-stack.md` §Mutations)

## Stack

<!-- oma-docs:ignore-start -->
1. **Project files first**: read `package.json`, the lockfile and the existing components.
2. **Stack reference second**: use `stack/` when `/stack-set` has written it (`stack.yaml`, `tech-stack.md`, `snippets.md`, `component-template.*`); for Angular it may be in `../angular-developer/stack/`. It only adds to the project's own code, which wins.
3. **No `stack/`**: use these files, or suggest running `/stack-set`.
<!-- oma-docs:ignore-end -->

| File | Load when |
|---|---|
| `resources/tech-stack.md` | Choosing or checking framework versions, the shadcn primitive engine, Next.js 16 `proxy.ts` or React Compiler conventions, mutation ownership (Server Actions vs TanStack Query), the client-state library, or the browser-verification MCP selection |
| `resources/tailwind-rules.md` | Writing or reviewing Tailwind classes, design tokens, focus states, or Tailwind v4 `@theme` config |
| `resources/snippets.md` | A starting pattern is needed: Next.js canonicals, accessible card, React 19 hooks, TanStack Query/Form, i18n |
| `resources/angular-rules.md` | The target project is Angular (standalone/OnPush/signals conventions, RxJS marble-test policy) |
| `resources/stack-generation.md` | `/stack-set` generates this skill's `stack/` |
| `resources/error-playbook.md` | A failure you have seen |
| `references/_shared/conditional/experiments.md` | The same failure before, or a requested retrospective |
| `../oma-observability/SKILL.md` §Integrations | Core Web Vitals targets, browser-to-backend trace correlation |
| `references/_shared/core/clarification-protocol.md` | An unclear request |
| `references/_shared/core/context-loading.md` | What to load at all |

To extend: add `resources/<name>.md` and append a row above.