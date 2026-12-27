# 031 · Adding a language to `oma-code`

- Status: **Proposed**
- Date: 2026-12-27
- Checked against `main` at `e9012585c`
- Scope: the progressive architecture for adding a new language to `oma-code`, and the prompting and optimization playbook for agents building or tuning one

`oma-code` answers questions about code with no daemon, no persistent index, and no writes inside the project. Adding a language is not a single jump from text search to full semantic analysis: it is five layers, each independently useful and verifiable, built on the same core contracts in `crates/oma-code-core/`.

---

## Part 1 · New language support RFC (progressive 5-layer architecture)

### Layer 0 · Language-agnostic baseline (`oma-code-core`)

Every language starts with `files` and `search` already working. Nothing in `oma-code-core` needs to change to get:

- **Git-aware file discovery**: tracked files plus untracked unignored files (`git ls-files --cached --others --exclude-standard` semantics), honoring `.gitignore` even without a repository, skipping `node_modules`, other worktrees, symlinks, and ignored cache/environment directories marked by `CACHEDIR.TAG` or `pyvenv.cfg` (`crates/oma-code-core/src/files.rs`).
- **Fast text reads**: `Context::read` reads each file once per question so every step sees the same snapshot. On macOS and Windows, clean tracked files are read out of Git's packfiles instead of opening each file on disk.
- **Zero-write, zero-network guarantees**: nothing is written into the project directory, and no question requires network access.

### Layer 1 · Syntax (`oma-code-syntax`)

Layer 1 adds `symbols` (`outline`, `find`, `find_places`) and `body` (`bodies`) without starting any external program or loading a project graph.

- **Parser choice**: embed either a `tree-sitter` grammar (as Dart does) or a native Rust parser from the compiler crate (as TypeScript uses `tsrs` and Python uses `ty`'s Ruff parser).
- **Unified collector**: every parser feeds `crates/oma-code-syntax/src/collect.rs` (`Collector`, `Piece`, `Owner`, `Gap`, `Flags`) and registers in `crates/oma-code-syntax/src/outline.rs`.
- **Error tolerance and bounded recursion**: a parser must never abort on broken code. Record every unparsed region via `Collector::miss` so the answer names each `Gap` instead of claiming completeness. Use `Collector::enter`, which caps nesting at `DEEPEST = 100` to prevent stack overflow on pathological inputs.

### Layer 2 · Semantic engine (`oma-code-<lang>` + `Engine` trait)

Layer 2 adds `definition`, `references`, and `diagnostics`.

1. **Registration**:
   - Add the variant to `Language` in `crates/oma-code-core/src/engine.rs`: `Language::ALL`, `Language::of`, `Language::extensions`, `Display`, and `Language::checking` (if project config files are checked alongside sources, as Dart checks `pubspec.yaml` and `analysis_options.yaml`).
   - Add `crates/oma-code-<lang>` to `crates/Cargo.toml`, `crates/oma-code/Cargo.toml`, and the dispatch match in `crates/oma-code/src/main.rs`.
2. **Required `Engine` methods**:
   - `language(&self)` — returns the `Language` variant.
   - `status(&self, context)` — reports toolchain availability (`EngineStatus`) without starting any subprocess.
   - `limits(&self, operation)` — per-operation time/memory budgets (`Limits`).
   - `definition(&self, context, places)` — resolves each place to its declaration(s), never stopping at an import unless it leads nowhere. Override `meanings` when a single syntax site names two declarations (such as destructuring `{ total }` in TypeScript), and `means_file` when a name can refer to a whole file.
   - `references(&self, context, symbol)` — returns every use of `symbol` in unignored project files (excluding the declaration itself) with syntactic use kinds (`read`, `write`, `call`, `type`, `label`, `parameter`, `declaration`, `import`, `text`, `mock`, `use`). Override `references_of_all` if checking multiple symbols together is faster than `Found::join` + `Found::settled`.
   - `diagnostics(&self, context, first: Look, next: &mut Next<'_>)` — checks `first.files` (applying `first.texts` overrides when non-empty, or `Look::take_texts` for backends that cannot represent deleted files), reports `Found<Vec<Checked>>` (`Checked::Analysed` or `Checked::Excluded`) to `next`, and loops while `next` returns `Some(Look)`.

#### Backend selection rubric

| Tier | Architecture | Examples | Contract & operational rules |
|---|---|---|---|
| **Tier 1 (preferred)** | In-process Rust compiler/checker crate | `tsrs` (`oma-code-typescript`), `ty` (`oma-code-python` / `oma-code-ty`) | Shares `Context::read` and `Context::reader()` across threads; reserves machine memory via `Context::work(usual_mb)`; isolates compiler panics into `Open` places; runs on a 512 MB thread stack; skips teardown when `Context::ends_with_question()` is true and frees memory when another engine follows (`is_followed`). |
| **Tier 2 (fallback)** | Official compiler or LSP started per question | Dart analysis server (`oma-code-dart`) | Started strictly through `Server::start(&context, command, usual_mb, protocol)` or `Context::start`; process-group (macOS/Linux) or Job Object (Windows) cleanup on drop or caller death; 50 ms watchdog enforces memory, time, and reader liveness; caches live outside the project in isolated or copy-on-write temp dirs; calls `Context::changed(files)` to mark files mutated on disk during the run as `Open` (`Why::Changed`). |

Never introduce a long-lived daemon, background file watcher, or project-local index directory to work around Tier-2 startup cost. If a Tier-2 tool writes a global cache (like `~/.dartServer`), isolate or copy-on-write it in the temporary folder so concurrent questions and read-only sandboxes still work without mutating the repository.

### Layer 3 · Correctness contract (zero silent omissions)

`oma-code`'s core invariant is enforced by its return type: `Answer<T> = Result<Found<T>, Refusal>`. Every answer is either `Found::Complete` or `Found::Incomplete` with explicit `Open` entries (`path`, optional `at`, `why`, `message`). Valid `Why` variants in `crates/oma-code-core/src/answer.rs` are `Undecided`, `NoName`, `Untyped`, `Text`, `Missing`, `Syntax`, `Unread`, `Changed`, and `Late`. An empty result requires the same proof as a non-empty one.

Verify every language across three tiers before claiming support:

1. **Edge-case fixtures (`traps/`)**: minimal files exercising every tricky construct of the language (see `crates/oma-code-typescript/traps` and `crates/oma-code-dart/compare/traps`), run in `cargo test`.
2. **Known questions (`crates/check/`)**: pinned public repositories with ground-truth answers in `crates/check/questions.json.gz`, graded by `crates/check/check.py` (including `--many` batched definition parity) and enforced on Linux and Windows by `.github/workflows/code-tool-known.yml`. `crates/check/expected.json` may only list `open` or `refused` items (never `wrong` or `silent`) and must only shrink (`check.py shrink`).
3. **Randomized full-vs-narrow differential comparison**: compare narrow `oma-code` answers against the full compiler or language server on random declarations, names, and files in real public repositories (`.github/workflows/code-tool-compare.yml` for TypeScript and Python; `.github/workflows/code-tool-dart.yml` for Dart across multiple SDK versions).

**Strict rule on comparison explainers**: never hide a real engine bug inside a comparison explainer. An explainer may only classify a difference when the source code itself proves why the narrow engine and reference compiler legitimately differ (for example, an intentional scope boundary documented in `crates/README.md`). Every unexplained difference must either fix the engine or produce an explicit `Open` place.

### Layer 4 · Large-repo scaling by bottleneck layer

Once answers are right on small and medium repos, scale to 10k–120k+ file repositories by eliminating work in three layers:

- **(A) File listing & manifests**:
  - Never trigger a full `context.files()` or `context.scan()` in `definition` or `diagnostics` when a narrow lookup suffices.
  - Use `Context::named(names, near)` to find manifests (`tsconfig.json`, `pyproject.toml`, `pubspec.yaml`, `pom.xml`) from Git's index plus nearby folders; use `Context::index(near)`, `Context::files_in(folder)`, `Context::project_files_in(folder)`, `Context::lists(path)`, and `Reader::names_in(folder)` so compilers and resolvers never walk unrelated subtrees.
- **(B) Config & import-graph sharing**:
  - Deduplicate import path strings and module resolvers across projects so identical paths are resolved once.
  - Share file listings across projects that cover the same file set.
  - Perform a single-pass multi-project census instead of scanning the repository once per subproject, and climb reverse-ownership / inclusion lists list by list.
- **(C) Checker budgets**:
  - Divide and conquer large packages or candidate file sets into bounded batches.
  - Settle uninstalled-package and undeclared-global places early (marking them `Why::Missing` or proving them unrelated) before paying for full type checking.
  - Check remaining memory (`oma_code_memory::free_mb()` and `Context::check()`): reset in-process checker caches (like `ty`'s salsa tables) or skip guaranteed-OOM loads while preserving already-settled uses and naming every skipped place in `open`.

### Layer 5 · `dependents` and `references_of_files`

Layer 5 enables cross-file edit feedback (`diagnostics` with `"dependents": true` and `baseline`) and whole-file reference tracking.

- **Syntax-only `Surface` comparison first**: `crates/oma-code-core/src/dependents.rs` provides `Surface`, `Shape`, `Brings`, `Uses`, `Difference`, `differences()`, `Links`, and `dependents()`. Call `differences()` on the changed files before listing or scanning the project (`!context.is_listed()`). When a change only touches a function body or adds a new unrelated declaration (`Difference::is_nothing()`), return empty immediately with near-zero cost.
- **Graph propagation**: follow changed names through imports, re-exports (`Brings::Names`), wildcard imports (`Brings::All`), type signatures (`Shape::uses` via `Surface::hand_on`), global/unimported declarations (`Surface::everywhere`), and deleted or newly added files (`Before::Text`, `Before::Nothing`, `Before::Unknown`). Project-wide configuration edits (e.g. build manifests or compiler options) must emit an `Open` entry instead of guessing.
- **`references_of_files`**: implement `Engine::lists_uses_of_files` and `Engine::references_of_files` to return every import naming a target file and every use of a symbol standing for that file, including deleted files.
- **Validation**: measure `dependents` on real commits of public projects with `crates/check/elsewhere.py` (`elsewhere.json`). Track recall, precision, quiet body-edit overhead, and the 3-second edit-hook budget (`HOOK_S = 3` in `crates/check/elsewhere.py`; `DEFAULT_TIMEOUT_MS = 3_000` in `cli/commands/hook/diagnostic-feedback.ts`, passed as `withinMs`, where two thirds of the budget starts new files and the remainder checks baseline errors).

---

### Worked example · Java (and JVM languages)

Applying the five layers to Java illustrates how a Tier-2 ecosystem fits `oma-code` without breaking its invariants:

- **Layer 1 (syntax)**: add `tree-sitter-java` to `crates/oma-code-syntax/src/java.rs` and feed `collect.rs`. Collect packages, classes, interfaces, records, enums, annotation types, constructors, fields, methods, and nested types. Disambiguate overloaded methods by parameter lists where needed, and record syntax errors as `Gap`s.
- **Layer 2 (engine)**:
  - **Tier-2 backend**: run `javac` (or Eclipse JDT LS via `Server::start` with `Protocol::LanguageServer`) per question, because no in-process Rust Java type checker matches `javac` semantics.
  - **Project discovery**: locate `pom.xml`, `build.gradle`, `build.gradle.kts`, and `settings.gradle*` via `Context::named(names, near)` without a full repository walk.
  - **Cache & process isolation**: pass a per-question workspace/data directory under the temporary folder (copy-on-write or symlinked dependency cache from `~/.m2` / `~/.gradle` read-only) so nothing is written inside the project, concurrent questions never lock each other out, and JVM processes terminate with the question under process-group / Job Object cleanup. Cap `-Xmx` to match `usual_mb` and `Limits`.
- **Layer 3 (correctness)**:
  - Build `crates/oma-code-java/traps/` covering generics, wildcards, varargs, overload resolution, nested/anonymous classes, default interface methods, records, sealed classes, static imports, and package-private access.
  - Add public Maven/Gradle repositories to `crates/check/` and a manual `code-tool-java.yml` differential workflow comparing narrow answers against full `javac` / JDT LS.
- **Layer 4 (large-repo scaling)**:
  - Keep `definition` and `diagnostics` off full repo scans using `Context::named` for module manifests and `Context::files_in` for `src/main/java` / `src/test/java` source roots.
  - Share parsed module classpaths across subprojects in multi-module builds; settle unresolved external jars early as `Why::Missing` before invoking type resolution; batch files per module within the memory budget.
- **Layer 5 (`dependents` & `references` hierarchy)**:
  - Build the `Surface` graph purely from syntax: `package`, `import`, `import static`, wildcard imports, same-package visibility, and `module-info.java` (`exports`, `opens`, `requires transitive`). Quiet edits inside method bodies return empty without ever starting the JVM.
  - Mark edits to `pom.xml`, `build.gradle*`, `settings.gradle*`, or `module-info.java` as `Open` when classpath or module visibility changes affect the whole module.
  - For `references`, group overridden/implemented methods into one family across project classes and interfaces (matching `oma-code`'s rule for TypeScript, Python, and Dart: ancestors and descendants belong to the family, unrelated siblings do not, and `super.m()` is not a use of the overriding method).
- **Documented caveats ("What an answer does not promise" in `crates/README.md`)**:
  - Compile-time annotation processors (Lombok, MapStruct, Dagger, AutoValue) that synthesize methods, builders, or types not present in source.
  - Reflection (`Class.forName`, `Method.invoke`, field injection, Spring/CDI classpath scanning) and runtime bytecode weaving / dynamic proxies.

---

## Part 2 · Per-language agent prompting and optimization playbook

The lessons from building and scaling TypeScript, Python, and Dart in `oma-code` show that coding agents perform best when constrained by explicit invariants, real measurements, and narrow file ownership.

### 1 · Measurement-first discipline

Never optimize from intuition. Before editing code:

1. **Pick 2–3 large public repositories** (10k–120k+ files) that represent real monorepos, multi-package layouts, and heavy dependency graphs for the target language.
2. **Profile by phase**: break total wall time and peak memory into file listing, config/manifest discovery, import-graph construction, parser/syntax passes, and checker/LSP execution. Attack the largest phase first.
3. **Run alternating paired benchmarks** (A/B/A/B, at least 3–5 pairs) measuring:
   - **Instruction count** (deterministic signal immune to background CPU jitter),
   - **Peak memory** (RSS / process-tree high-water mark),
   - **Wall time** (median and worst-case).
4. **macOS allocator hygiene**: always unset `MallocSpaceEfficient` and `MallocNanoZone` before timing or memory runs on macOS so system allocator overrides do not distort RSS or latency.
5. **Statistical honesty**: small accuracy differences on blind sets can be noise. For example, on `oma-code`'s 883-question blind benchmark against Serena (`crates/README.md`), `oma-code` answered 874 right vs Serena's 869 (14 vs 9 differences) — a gap small enough to be chance. Report sample sizes and confidence intervals rather than claiming wins from tiny deltas.

### 2 · Reusable prompt blocks for coding agents

Drop these blocks directly into task briefs when dispatching agents on a language crate.

#### Block A · First-principles backend & CS-primitives prompt

```text
Treat the problem from first principles using standard CS primitives:
- Divide & conquer large packages or candidate sets into bounded batches.
- Deduplicate and share work across projects (paths, resolvers, config listings, single-pass census).
- Settle easy cases early (syntax-only proofs, uninstalled packages, undeclared globals) before invoking the checker.
- Budget memory and time explicitly via Context::check(), Context::work(), and free_mb().

Do NOT treat an external compiler, LSP, or vendored crate as an untouchable black box.
Inspect its cache layout, startup flags, protocol overhead, and graph inputs. If a default
behavior (like scanning 20,000 cache files or loading unused bodies) dominates latency,
bypass, trim, or isolate it without weakening correctness.
```

#### Block B · Correctness & anti-regression invariant block

```text
Non-negotiable invariants for every change:
1. Zero silent omissions: every place in the text is either returned, proven unrelated, or
   named in `open` with the right `Why`. Never drop a use or definition to gain speed.
2. Proof-backed `open` reductions: only remove an `open` entry when the source proves the
   answer. Never suppress a real bug inside a comparison explainer.
3. No full-scan regressions: `definition`, `diagnostics`, and quiet-edit `dependents` must
   not call `context.files()` or `context.scan()` when `Context::named`, `files_in`,
   `project_files_in`, `index`, or `Reader::names_in` suffices. Assert `!context.is_listed()`
   in regression tests.
4. No writes inside the project, no network access, and every started subprocess ends with
   the question.
```

#### Block C · PR delivery & before/after evidence table block

```text
Include a before/after evidence table in the PR description covering:
- Public repo(s) and pinned commit SHA(s)
- Exact question/command and seed
- Alternating paired measurements: instructions, peak MB, wall ms (before vs after, delta)
- Correctness checks: `cargo test --workspace`, `crates/check/check.py` (known questions),
  and `code-tool-compare.yml` / `code-tool-dart.yml` / `elsewhere.py` results as applicable.
```

### 3 · Parallel worker track splitting & file-ownership boundaries

When multiple agents work on one language concurrently, split by vertical layer with disjoint file ownership so branches rebase cleanly:

| Track | Scope | Owned paths |
|---|---|---|
| **A · Syntax & traps** | Parser integration, `Collector` mapping, error-recovery gaps, edge-case fixtures | `crates/oma-code-syntax/src/<lang>.rs`, `crates/oma-code-<lang>/traps/` (or `compare/traps/`) |
| **B · Graph, config & budgets** | Manifest discovery, cross-project sharing, batching, OOM/memory budgeting | `crates/oma-code-<lang>/src/{project,graph,config,budget}*.rs` |
| **C · `dependents` & file refs** | `Surface` extractor, `Links` resolver, `references_of_files`, `elsewhere.json` commits | `crates/oma-code-<lang>/src/dependents.rs`, `crates/check/elsewhere.json` |
| **D · Comparison triage** | Running randomized differential tests with new seeds and fixing root-cause mismatches | `crates/oma-code-<lang>/src/random.rs` (or `compare/`), targeted engine fixes |

Avoid assigning two workers to the same engine orchestrator file or to `crates/check/expected.json` simultaneously; regenerate `expected.json` once after tracks merge.

### 4 · Reviewer checklist before merging any language PR

- [ ] **Full diff read**: inspect every changed line, especially any change to `open` filtering, comparison explainers, or unsafe/allocator code.
- [ ] **Small-project & `traps/` loss check**: confirm no optimization dropped a use, definition, or diagnostic on small fixtures or `traps/`.
- [ ] **Full-scan regression check**: verify `definition`, `diagnostics`, and quiet body-edit `dependents` did not introduce an accidental `context.files()` or `context.scan()` call.
- [ ] **Documentation parity**: update `crates/README.md` (crate table, language behavior, and "What an answer does not promise") and `docs/capability-providers.md` if user-visible behavior changed.
- [ ] **Commit headline discipline**: use `chore(code):` or `chore(docs):` for non-releasing changes. Do not use `docs(...):` or release-triggering prefixes unless an npm CLI release is intended, and never bump versions by hand.
- [ ] **Post-merge verification**: confirm `main` CI passes (`code-tool.yml` including macOS, `code-tool-known.yml` across all repositories on Linux and Windows), and manually dispatch `code-tool-compare.yml` (or `code-tool-dart.yml`) with a fresh seed after semantic engine changes.
