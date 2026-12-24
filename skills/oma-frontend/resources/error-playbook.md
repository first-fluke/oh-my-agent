# Frontend Agent - Error Recovery Playbook

When you encounter a failure, find the matching scenario and follow the recovery steps.
Use the relevant recovery steps. If required information or authority is missing, pause the dependent action and continue independent work.

---

## TypeScript Compilation Error

**Symptoms**: `TS2322`, `TS2345`, `Type X is not assignable to type Y`

1. Read the error: which file, which line, which types conflict
2. Check: is the interface/type definition correct?
3. Check: is the API response type matching the expected shape?
4. If API mismatch: update the type to match actual response (don't cast with `as any`)
5. If generic issue: use explicit type parameter `<Type>` instead of inference
6. **NEVER do this**: `@ts-ignore`, `as any` (hides type issues without resolving them)

---

## Build Error

**Symptoms**: `next build` fails, `Module not found`, `SyntaxError`

1. Read the full error: which module, which file
2. If missing dependency: add it through the project's package manager when project conventions and the task scope justify it, and list it in the result; otherwise report it as "requires `<pm> add X`" instead of installing
3. If import path wrong: search for the component export to find the correct path
4. If dynamic import issue: ensure component is client-side (`'use client'`)
5. Re-run the build only if the user explicitly requested a build; otherwise use relevant non-build checks and report the verification limit.

---

## Test Failure

**Symptoms**: `vitest` FAILED, `expect(X).toBe(Y)` assertion errors

1. Read the error: expected vs received, which test file
2. Locate the component by name and check its implementation
3. Determine: test outdated or implementation wrong?
   - Test expects old behavior → update test
   - Component bug → fix component
4. Re-run the specific test (`npx vitest run path/to/test.ts`) only when the user or the active workflow asked for test runs; otherwise name it in your result
5. **After 3 failures**: Try a different approach. Record in progress

---

## Hydration Mismatch (Next.js)

**Symptoms**: `Hydration failed`, `Text content does not match server-rendered HTML`

1. Find the component that renders differently on server vs client
2. Common causes:
   - `Date.now()` or `Math.random()` in render
   - Browser-only APIs (`window`, `localStorage`) read while rendering
   - Conditional rendering based on client-only state
3. Fix: keep the server and first client render identical. Read browser-only values with `useSyncExternalStore(subscribe, getSnapshot, getServerSnapshot)`; use a narrowly scoped `dynamic(..., { ssr: false })` boundary (in a Client Component) when rendering must be client-only
4. If third-party component: wrap with `dynamic(() => import(...), { ssr: false })`

---

## API Integration Error

**Symptoms**: `Network Error`, `CORS`, `401 Unauthorized`, wrong data shape

1. **CORS**: Check backend CORS config; is frontend origin allowed?
2. **401**: Check token; is it in the header? is it expired?
3. **Wrong data**: Log `response.data` and compare with expected type
4. **Network Error**: Is the backend running? Correct port?
5. If backend isn't your responsibility: document the expected API contract in result

---

## Styling / Layout Broken

**Symptoms**: Component renders but looks wrong, responsive breakpoint fails

1. Check Tailwind classes: typo? wrong breakpoint prefix?
2. Check parent container: is it blocking layout? (`overflow-hidden`, fixed width)
3. Test at the task's target breakpoints (checklist §Styling)
4. Use browser DevTools to inspect computed styles
5. If dark mode issue: check `dark:` variants applied

---

## Rate Limit, Workflow State, Repeated Failures

Follow `../references/_shared/core/runtime-errors.md`.
