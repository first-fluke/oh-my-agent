---
name: oma-mobile
description: Implement Flutter, React Native, native Swift, or native Kotlin
  Android apps. Use for mobile screens, widgets, platform integrations, and
  application data flows.
---

# Mobile

For apps in Flutter, React Native, Swift or Kotlin, built the way the project builds them already.
Web interfaces belong to `oma-frontend`, backend APIs to `oma-backend`.

## Steps
1. Detect the platform and the stack (see Stack), and settle the target platforms, the screen or feature, the layer, the state boundary and the acceptance criteria. Say what you assume where an SDK, a permission or an API contract is missing; a missing backend contract is agreed with the API work first.
2. Find files and symbols with the configured code-intelligence provider. `references/_shared/core/code-intelligence.md` lists its operations and says what to do when it does not know a language or does not answer.
3. Read the domain, data and presentation code that is there: widgets or screens, providers or blocs, API clients, tests, dependencies.
4. Implement in the order that `resources/execution-protocol.md` gives for the platform, within the guardrails, offline behavior and tests included. Complex business logic goes into the domain and data layers before the presentation. A missing permission or native capability gets explicit platform configuration, or is reported as a blocker. For changed screen copy, apply `references/_shared/core/copy-review.md` to the affected flow and states.
<!-- oma-docs:ignore-start -->
5. Choose the test level and the verification commands: the `verify:` block of `stack/stack.yaml` when present, otherwise the variant's. Typical are unit and widget tests, and E2E for critical flows; when a critical flow changes, its E2E coverage changes with it. Run them only when the user or the active workflow requires it, and never build unless the user asked for a build. Repair a check that fails, or report it.
<!-- oma-docs:ignore-end -->
6. Check the applicable items of `resources/checklist.md` and report the behavior, the platforms covered, what was verified, and what was not, for example because the SDK or the emulator is missing.

## Guardrails
Apply framework, library, architecture, and data-model defaults only when the target project has no established choice. Scoped edits do not authorize a stack migration or unrelated infrastructure.
1. Clean Architecture: domain -> data -> presentation (Swift native: `App/Core/Features/Shared`; Kotlin native: `app/{ui,data,di}` + `api-client`); business logic never lives in widgets, views, or composables
2. State management is the variant's solution — Flutter: Riverpod/Bloc; React Native: Zustand + TanStack Query; Swift: `@MainActor @Observable`; Kotlin: `@HiltViewModel` + `StateFlow`. No raw setState or ad-hoc state for complex logic
3. Material Design 3 (Android) + iOS HIG (iOS)
4. Release resources with the platform's lifecycle: Flutter controllers in `dispose()`; React Native effect cleanups; Swift structured `.task {}`; Kotlin `viewModelScope`
5. Use the platform transport with auth/retry/logging interception and offline handling: Flutter uses Dio, React Native uses axios behind TanStack Query, Swift uses generated `Client` middleware, and Kotlin uses Ktor plugins on the generated `*Api` client.
6. 60fps target; cover the supported target platforms (Swift iOS needs iOS only; Kotlin Android needs Android only). Secrets live in secure storage only (flutter_secure_storage / Keychain / react-native-keychain / Android Keystore-backed storage) — never plain prefs or MMKV
7. E2E for critical user flows: Maestro (Flutter / React Native / Kotlin) or XCUITest (Swift native)
8. Read `## Guardrails` in `variants/<platform>/tech-stack.md` of the selected platform before you edit its code, also when `stack/` exists.

## Stack

<!-- oma-docs:ignore-start -->
1. **Project files first**: detect the platform from `*.xcodeproj`, `*.xcworkspace` or `Package.swift` with neither `pubspec.yaml` nor `react-native` (Swift iOS), `settings.gradle.kts` + `com.android.application` (Kotlin Android), `pubspec.yaml` (Flutter), or `package.json` + `react-native` (React Native), and read the existing code.
2. **Stack reference second**: use `stack/` when it exists; otherwise the matching `variants/<platform>/`. `/stack-set` writes `stack/` from the detected project, seeded from the variant, and `oma verify agent mobile` reads `stack/stack.yaml`. Either one only adds conventions and snippets: the project's own code wins.
3. **Neither applies**: ask the user or suggest running `/stack-set`.
<!-- oma-docs:ignore-end -->

Load only the selected platform's files, all in that one folder:

<!-- oma-docs:ignore-start -->
- `stack.yaml`: the structured declaration (`language`, `framework`, `state`, `navigation`, `http_client`, …) and the `verify:` contract. Schema: `variants/stack.schema.json`.
- `tech-stack.md`: the same for a human reader; `stack.yaml` wins on conflict.
- `snippets.md`: code for the data layer, state, screens and tests.
<!-- oma-docs:ignore-end -->

| Platform | Variant files |
|---|---|
| Swift iOS | `variants/swift-ios/tech-stack.md`, `variants/swift-ios/snippets.md` |
| Kotlin Android | `variants/kotlin-android/tech-stack.md`, `variants/kotlin-android/snippets.md` |
| Flutter | `variants/flutter/tech-stack.md`, `variants/flutter/snippets.md` |
| React Native | `variants/react-native/tech-stack.md`, `variants/react-native/snippets.md` |

## When it is needed
- Choosing a platform, or a response cache: `resources/tech-stack.md`. What each variant holds: `variants/README.md`.
- A failure you have seen: `resources/error-playbook.md`. The same failure before, or a retrospective: `references/_shared/conditional/experiments.md`.
- Offline queuing, crash analytics, battery-aware sampling: `../oma-observability/SKILL.md` §Integrations.
- `/stack-set` generates this skill's `stack/`: `resources/stack-generation.md`.
- An unclear request: `references/_shared/core/clarification-protocol.md`. What to load: `references/_shared/core/context-loading.md`.