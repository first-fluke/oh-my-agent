# Mobile Agent - Execution Protocol

## Preparation
Use the task's scope, existing project conventions, and acceptance criteria. Follow `../references/_shared/core/execution-policy.md` when it has not already been supplied. Read only references needed by the selected operation; consult lessons or recovery guides for an observed issue. Expand planning depth only when the change requires it.

## Step 1: Analyze
- Read the task requirements carefully
- Identify target platform: check for `*.xcodeproj`, `*.xcworkspace` or `Package.swift` with neither `pubspec.yaml` nor `react-native` (Swift iOS), `settings.gradle.kts` + `com.android.application` plugin (Kotlin Android), `pubspec.yaml` (Flutter), or `package.json` + `react-native` dep (React Native)
<!-- oma-docs:ignore-start -->
- Resolve the stack reference: when this skill has a `stack/` directory (written by `/stack-set`), use `stack/stack.yaml`, `stack/tech-stack.md`, and `stack/snippets.md`; otherwise use the detected platform's `variants/<platform>/` files
- **If Swift**: identify which `Features/` modules are affected; check for `Core/Networking/openapi.yaml`
<!-- oma-docs:ignore-end -->
- **If Kotlin Android**: identify which `ui/<feature>` slices are affected; read the `openApiGenerate {}` block in `app/build.gradle.kts` for the spec path and generated packages; find the Hilt module that constructs the generated `*Api` (Ktor engine lives there, not in repositories)
- **If Flutter**: identify screens, widgets, and Riverpod/Bloc providers
- **If React Native**: identify screens, query/mutation hooks (`src/features/*/queries.ts`), Zustand stores, and navigation types
- Explore existing code through the configured `code_intelligence` capability. If it is unavailable or times out, do not native-search feature roots. Native search is only for paths outside this project or ignored paths; record that limit.
- Determine platform-specific requirements (iOS HIG vs Material Design 3)
- List assumptions; ask if unclear

## Step 2: Plan
- **Swift**: plan using `App/Core/Features/Shared` layers; define the `@Observable` view model state enum; identify which `Operations` + `Components` types the feature needs from the generated `Client`
- **Kotlin Android**: plan using `app/{ui,data,di}`; define the sealed `UiState` the `@HiltViewModel` exposes through `StateFlow`; identify which generated `*Api` operations and `…generated.model` types the feature needs; decide whether a Room-backed repository cache is required
- **Flutter**: decide on feature structure using Clean Architecture; define entities (domain) and repository interfaces; plan state management (Riverpod providers); identify navigation routes (GoRouter)
- **React Native**: define the query key factory and query/mutation hooks (TanStack Query = repository layer); decide Zustand store shape for client state; plan typed React Navigation routes; decide persistence needs (MMKV persister, keychain for secrets)
- Plan offline-first strategy if required
- Note platform differences (iOS HIG vs Material Design 3)

## Step 3: Implement
- **Honor the task's `test_approach`** (see `../references/_shared/core/test-approach.md`): for `tdd` tasks, write and run the focused test first (record the RED failure), make the minimal change (GREEN), then continue
- Create/modify files in this order (Flutter shown; Swift maps to Core → Features → Tests, Kotlin to data → di → ui/<feature> → ui/navigation → tests, RN to api → queries/mutations → store → ui → navigation → tests):
  1. Domain: entities and repository interfaces
  2. Data: models, API clients (Dio / axios / generated Client / generated `*Api`), repository implementations
  3. Presentation: providers/hooks/view models, screens, widgets, composables
  4. Navigation: GoRouter routes / typed React Navigation routes / router-owned NavigationStack / `@Serializable` Navigation Compose routes
  5. Tests: unit + widget/component tests
<!-- oma-docs:ignore-start -->
- Use the platform's snippets as the screen reference (`variants/<platform>/snippets.md`): Flutter §4 + §6 (notifier + screen), Swift §3–§4 (view model + view), React Native §5–§6 (hooks + screen), Kotlin §5–§6 (view model + screen). When `stack/snippets.md` exists, use its equivalent sections instead
<!-- oma-docs:ignore-end -->
- Follow Clean Architecture layers strictly

## Step 4: Verify
- Check applicable items in `resources/checklist.md`
<!-- oma-docs:ignore-start -->
- Select the relevant checks (the `verify:` commands in `stack/stack.yaml` when present, otherwise the variant's); run them only when the user or the active workflow requires it, and report what was not verified
<!-- oma-docs:ignore-end -->
- Use `../references/_shared/core/common-checklist.md` only for cross-domain verification
- For `tdd` tasks, append the `TDD_EVIDENCE` block (test command, RED, GREEN) to the result file per `../references/_shared/core/test-approach.md`
- Verify supported target platforms; native Swift iOS does not require Android checks and native Kotlin Android does not require iOS checks. Respect the build policy when selecting tests (Gradle test tasks compile Kotlin).
- Verify 60fps performance (no jank)
- Check dark mode support

## On Error
See `resources/error-playbook.md` for recovery steps.
