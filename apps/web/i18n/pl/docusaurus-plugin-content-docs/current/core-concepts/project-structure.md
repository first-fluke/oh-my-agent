---
title: Struktura projektu
description: "Mapa instalacji oh-my-agent przeznaczona dla czytelnika: SSOT w .agents/, przykładowe zasoby umiejętności, workflowy, definicje agentów przechowywane w repozytorium, stan runtime'u, warstwy integracji dostawców oraz układ repozytorium źródłowego."
---

# Struktura projektu {#project-structure}

Po instalacji oh-my-agent projekt zyskuje dwa podstawowe drzewa katalogów: `.agents/` (jedyne źródło prawdy, w tym magazyn koordynacji `.agents/state/memories/`) oraz warstwy integracji runtime'u (np. `.claude/`, `.cursor/`, `.codex/`).

---

## Przykładowe drzewo katalogów {#representative-directory-tree}

Poniższe drzewo szczegółowo pokazuje współdzielone zasoby i przykładowe umiejętności domenowe. Pominięte umiejętności stosują ten sam wzorzec `SKILL.md` oraz opcjonalnych katalogów `resources/`, `stack/` lub katalogów właściwych dla danej umiejętności. Gdy wygenerowany albo opcjonalny plik jest nieobecny, za źródło prawdy uznawaj aktywne drzewo `.agents/`.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: źródło prawdy {#agents-the-source-of-truth}

To główny katalog. Znajduje się tu wszystko, czego potrzebują agenci. Jest to jedyny katalog, który ma znaczenie dla zachowania agentów. Wszystkie pozostałe katalogi są z niego wyprowadzane.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: centralny plik konfiguracji zawierający:
- `language`: kod języka odpowiedzi (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: tekstowy format znacznika czasu (`ISO`, `US` lub `EU`; domyślnie `ISO`)
- `timezone`: identyfikator strefy czasowej IANA; pominięte wartości używają strefy czasowej systemu
- `model_preset`: aktywny klucz presetu modelu (`auto` domyślnie albo stały preset wbudowany)
- `providers`: dostawcy możliwości dla dokumentacji, sieci, inteligencji kodu i pamięci semantycznej
- `auto_update_cli`: sprawdzanie aktualizacji w tle (domyślnie `true`, wyłącz przez `false`)
- `telemetry`: zgoda na telemetrię dostawcy (domyślnie `false`)
- `mcp.devtools_browsers`: opcjonalna lista przeglądarek; brak wartości zachowuje istniejące wpisy
- `agents`: opcjonalne nadpisania per agent (tylko obiektowy `AgentSpec`)
- `models`: opcjonalne slugi modeli zdefiniowane przez użytkownika

Ta lista obejmuje najczęściej używane klucze. Obsługiwane klucze, ich typy i wartości domyślne opisuje [referencja konfiguracji](../guide/configuration-reference.md), a sposób łączenia plików `oma-config.yaml` i lokalnych nakładek — [semantyka oma-config](../guide/oma-config-semantics.md).

### skills/ {#skills}

Tu znajdują się specjalistyczne umiejętności. Zawiera katalogi umiejętności oraz zasoby `_shared`; preset `all` buduje się na podstawie tego aktywnego drzewa.

**`_shared/`**: zasoby używane przez wszystkich agentów:
- `core/`: polityka wykonywania, reguły inteligencji kodu, routing, ładowanie kontekstu, protokół doprecyzowania, podejście do testów i szablony kontraktów API
- `runtime/`: protokół pamięci, specyfikacja zdarzeń i kontrakt wyniku
- `conditional/`: eksperymenty i wnioski oraz silnik diagramów (ładowane tylko po wyzwoleniu)

**`oma-{skill}/`**: katalogi poszczególnych umiejętności. Każdy zawiera:
- `SKILL.md`: warstwa 1 ładowana po routingu umiejętności. Tożsamość, routing i główne reguły.
- `resources/`: warstwa 2 ładowana na żądanie. Protokoły wykonywania, przykłady, checklisty, podręczniki błędów, stosy technologiczne, fragmenty i szablony.
- Niektóre umiejętności mają dodatkowe podkatalogi: `stack/` (wariant backendu wybrany podczas instalacji albo referencje wygenerowane przez `/stack-set`), `variants/` (dostarczane referencje stosu; umiejętność zainstalowana bez wybranego wariantu zachowuje swój katalog `variants/` i czyta pasujący wariant) oraz skrypty i konfiguracje właściwe dla umiejętności.

**`{workflow}/`**: Jeden folder na każdy workflow OMA (`SKILL.md` z `disable-model-invocation: true` i `metadata.oma-kind: workflow`, plus opcjonalnie `resources/` dla `oma-mode` i `ultrawork`). Ponieważ `SKILL.md` jest prawdziwym plikiem, każdy host, w tym Codex i Antigravity, pokazuje workflow natywnie bez duplikatów. OMA nie liczy folderów workflow jako umiejętności.

### workflows/ (opcjonalne, własne workflow) {#workflows}

OMA dostarcza wbudowane workflow w `.agents/skills/{workflow}/SKILL.md`. Jeśli trzymasz własne workflow projektu jako samodzielne pliki Markdown w `.agents/workflows/{name}.md`, `oma link` nadal linkuje je do `.agents/skills/{name}/SKILL.md` i zachowuje podczas aktualizacji oraz odinstalowywania.

Workflow trwałe: `oma-mode`, `work` i `ultrawork`.
Workflow nietrwałe obejmują `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` i `video`.

### agents/ {#agents}

Definicje subagentów używane przy uruchamianiu agentów przez narzędzie Agent (Claude Code) lub CLI, a także ustawienia per dostawca w `variants/`. Każdy plik definiuje:
- frontmatter: `name`, `description`, `skills` (którą umiejętność załadować)
- odwołanie do protokołu wykonywania (kontrakt wyniku i plik wyniku przypisany do uruchomienia)
- podsumowanie architektury
- numerowane reguły domenowe
- stwierdzenie: „Nigdy nie modyfikuj plików `.agents/`”

### plan-\{sessionId\}.json {#plan-sessionidjson}

Generowany przez workflow `/plan`. Zawiera uporządkowany podział zadania z przypisaniami agentów, priorytetami, zależnościami i kryteriami akceptacji. Jest używany przez `/work`. Towarzyszący, czytelny dla człowieka tracker znajduje się w `docs/plans/work/{NNN}-{name}.md` (cykl życia określa pole `Status`). Zachowane propozycje podejść i decyzje znajdują się w `docs/decisions/{NNN}-{name}.md`.

### state/ {#state}

Aktywne pliki stanu workflowów trwałych. Te pliki JSON istnieją tylko, gdy trwa workflow. Ich usunięcie (albo powiedzenie „workflow done”) wyłącza workflow.

Podkatalog `state/memories/` jest kanonicznym magazynem pamięci koordynacji: przechowuje stan sesji orkiestratora, tablicę zadań, pliki postępu i wyników poszczególnych agentów, metryki sesji oraz telemetrię kosztów. CLI rozstrzyga tę ścieżkę jako pierwszą (starsze projekty przechodzą do starszej lokalizacji `.serena/memories/`). Zobacz [`.agents/state/memories/: stan runtime'u](#agentsstatememories-runtime-state) poniżej.

### results/ {#results}

Pliki wyników agentów. Ukończeni agenci tworzą je ze statusem (completed/failed), podsumowaniem, listą zmienionych plików i checklistą kryteriów akceptacji. Orkiestrator odczytuje je podczas zbierania wyników.

### mcp.json {#mcpjson}

Konfiguracja serwerów MCP zawierająca:
- definicje serwerów (`oma-code` itd.)
- konfigurację pamięci: `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (nazwy narzędzi odczytu/zapisu/edycji)

---

## .claude/: integracja z IDE {#.claude-ide-integration}

Ten katalog łączy oh-my-agent z Claude Code i innymi IDE.

### settings.json {#settingsjson}

Rejestruje hooki i uprawnienia Claude Code. Każdy wpis hooka zdarzenia korzysta teraz z kanonicznego ABI `oma hook run`:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

Wpis `statusLine` nadal korzysta z bezpośredniej ścieżki `bun` (wyświetlanie na gorącej ścieżce, bez routingu przez `oma hook run`).

### hooks/ {#hooks}

Katalog `hooks/` dostawcy zawiera **wyłącznie pliki, które coś z tego katalogu wykonuje lub odczytuje w runtime**. Sam łańcuch handlerów (wykrywanie słów kluczowych, tryb trwały, wstrzykiwanie umiejętności, …) działa w procesie wewnątrz pliku binarnego `oma` przez `oma hook run` — pliki handlerów `.ts` są dołączane do CLI podczas budowania i NIE są materializowane w katalogach dostawców.

**`oma-hook.sh`**: skrypt opakowujący generowany przez `oma link`/`oma install`/`oma update`. Każde zdarzenie hooka dostawcy przechodzi przez ten plik. Kolejność rozstrzygania w runtime: `$OMA_BIN` (jawne nadpisanie) → `command -v oma` (PATH) → dobrze znane katalogi instalacji, takie jak `$HOME/.bun/bin` i `$HOME/.local/share/mise/shims` (agenci uruchamiani z GUI dziedziczą minimalny PATH) → `exit 0` (fail-open, agent nigdy nie jest blokowany). Skrypt nie zawiera danych zależnych od konkretnej maszyny, więc jest identyczny bajtowo u każdego dewelopera i można go bezpiecznie commitować. Przekazuje `"$@"` bez zmian, dzięki czemu argumenty `--vendor`, `--event` i `--matcher` docierają do `oma hook run`.

**`hud.ts`**: renderuje wskaźnik `[OMA]` na pasku stanu, pokazując nazwę modelu, użycie kontekstu (kolory: zielony/żółty/czerwony) i stan aktywnego workflowu. Jest rejestrowany bezpośrednio pod `statusLine` (bez routingu przez `oma hook run`), aby zachować opóźnienie renderowania gorącej ścieżki. Jest materializowany tylko dla dostawców, których wariant rejestruje `statusLine` lub zdarzenie tylko dla HUD (np.

**`filter-test-output.sh`**: Filtr powłoki przycinający gadatliwe wyjście runnerów testowych. Wbudowany handler test-filter przepisuje wykryte polecenia testowe Bash tak, aby przechodziły przez kopię w `.agents/hooks/core/` projektu lub instalacji globalnej (`~/.oma`), gdy projekt jej nie ma. Pakiet npm opencode i mod Command Code używają kopii, którą same dostarczają.

#### Gdzie faktycznie znajduje się logika handlerów {#where-the-handler-logic-actually-lives}

Źródła handlerów są SSOT w `.agents/hooks/core/` i działają w procesie przez `oma hook run`:

**`keyword-detector.ts`**: czysty handler (`run(input, ctx): HandlerResult | null`) do wykrywania słów kluczowych. Logika:
1. Czyści wejście (usuwa bloki kodu, ciągi w cudzysłowach i wklejone bloki echo systemu)
2. Skanuje oczyszczone wejście pod kątem wyzwalających `keywords`
3. Sprawdza wzorce informacyjne w 60-znakowym oknie wokół każdego dopasowania oraz to, czy zdanie wywołuje workflow (`workflow-call.ts`)
4. Zwraca wynik `context` wstrzykujący `[OMA WORKFLOW: ...]`


**`persistent-mode.ts`**: czysty handler (`run()`), który sprawdza aktywne pliki stanu w `.agents/state/` i wzmacnia wykonywanie trwałego workflowu. Jest wywoływany w procesie przez `oma hook run` dla zdarzeń `Stop`.

**`scm-guard.ts`**: Czysty handler (`run()`) dla `PreToolUse` (narzędzia Bash/powłoki), który blokuje `git add`, `git stage` i `git commit -a`, gdy dodałyby do poczekalni plik mogący zawierać sekrety. Egzekwuje `scm.forbidden_patterns` minus `scm.allowed_exceptions` z `.agents/oma-config.yaml` (wbudowane wartości domyślne, gdy ich brak); `*.env.schema` (Varlock) jest zawsze dozwolone. Działa przed `test-filter` w łańcuchu dla claude, codex, cursor, grok, kimi, kiro i qwen, a także w moście opencode (`tool.execute.before` rzuca wyjątek, aby zablokować) i moście pi (`tool_call` zwraca `{ block: true, reason }`); polecenie z prefiksem `OMA_SCM_ALLOW_SECRETS=1` omija strażnika po wyraźnej zgodzie użytkownika. Szerokie dodawanie (`git add -A`, `git add .`, `git add <folder>`) nie jest blokowane za samą szerokość, ponieważ ta reguła zależy od zgody użytkownika, której hook nie widzi. Strażnik pyta Git, które nowe lub zmienione pliki zostałyby dodane, i blokuje tylko wtedy, gdy któryś pasuje. Wyszukiwanie, `echo` albo komunikat commita, który tylko cytuje takie polecenie, pozostają nietknięte. Ten sam handler blokuje `git commit`, dopóki działa jeszcze podagent sesji, ponieważ hook pre-commit odkładający nieprzygotowane zmiany do stasha może usunąć trwające edycje podagenta. Otwarte podagenty pochodzą z hooków `SubagentStart` / `SubagentStop` hosta (Claude Code, Codex, Copilot) i są zapisywane po jednym pliku pod `.agents/state/open-subagents/`; start bez zatrzymania wygasa po dwóch godzinach, a dwa rodzaje agentów są ignorowane: wbudowane tylko do odczytu `Explore` i `Plan` oraz w Claude Code podagent sesji, którego definicja odbiera `Write`, `Edit`, `NotebookEdit` i `Agent` (recenzenci). Commit z prefiksem `OMA_SCM_ALLOW_BUSY=1` omija sprawdzenie po potwierdzeniu przez użytkownika, że agenci nie edytują drzewa.

**`code-intelligence-guard.ts`**: Czysty handler (`run()`) dla `PreToolUse`, który mechanicznie egzekwuje regułę „Code Search”. Dopóki `providers.code_intelligence` wskazuje na `oma-code`, `gortex` lub `serena`, a `providers.code_intelligence_guard` nie ma wartości `off`, blokuje natywne narzędzia wyszukiwania (`Grep`, `Glob` w Claude Code) oraz polecenia powłoki, które tylko przeszukują projekt (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), a powód odmowy podaje nazwę narzędzia dostawcy do użycia zamiast nich (dla `oma-code`: `code_search`, `code_files` lub `code_symbols`). Gdy polecenie wykonuje też inną pracę, jak `npm test && grep -rn total src`, odmowa zmarnowałaby tę pracę. Polecenie zostaje więc uruchomione, a agent dostaje krótką wskazówkę z nazwą narzędzia do następnego wyszukiwania. Czytanie pliku liczy się jako inna praca; `cd`, `echo` czy `| head` już nie. Strażnik czyta cały wiersz polecenia wraz z pętlami, grupami, `$(…)` i `bash -c '…'`. Nierekurencyjny `grep` (filtry potoków, pojedyncze pliki), `rg` filtrujący potok, wyszukiwanie wyłącznie w nazwanych plikach, wyszukiwanie kierujące wynik do innego programu lub pliku (`| xargs sed -i`, `> list.txt`), `find` bez predykatu nazwy oraz odczyty nigdy nie są blokowane. Rejestrowany zaraz po `scm-guard` dla claude, codex, cursor, grok, kimi, kiro i qwen; instalator łączy matchery łańcucha, więc wpis `PreToolUse` w Claude staje się `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`.

**`role-guard.ts`**: czysty handler (`run()`) dla `PreToolUse`, który trzyma subagenta w granicach jego roli na hostach podających rolę w zdarzeniu (Claude Code i Codex). Odmawia edycji projektu rolom `qa-reviewer`, `design-reviewer`, `judge` i `research-explorer`, a edycji `.agents/` każdej roli, którą definiuje instalacja. `.agents/results/`, `.agents/state/`, folder notatek ustawiony w `.agents/mcp.json` oraz pliki spoza projektu pozostają dozwolone. Tam, gdzie `.agents/` jest źródłem, a nie wynikiem instalacji (`_version.json` nie ma `mode`), można je edytować. Handler czyta ścieżki narzędzi edycji i `apply_patch`; pliku zapisanego przez polecenie powłoki nie widzi. `role_guard.enabled: false` go wyłącza.

**`triggers.json`**: statycznie wbudowane w plik binarny `oma` podczas budowania mapowanie słów kluczowych na workflowy (źródło: `.agents/hooks/core/triggers.json`). Definiuje:
- `workflows`: mapę nazwy workflowu na `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` zawiera nazwy, które uruchamiają workflow.
- `informationalPatterns`: frazy wskazujące pytania (odfiltrowywane z automatycznego wykrywania)

Sekcje językowe w `keywords` i `informationalPatterns` stosują następującą konwencję:
- `*`: uniwersalne/angielskie.
- `en`: funkcjonalnie równoważne z `*`.
- `ko`/`ja`/`zh`/itd.: sformułowania specyficzne dla języka.

Każda sekcja jest zawsze ładowana; ustawienie `language` w `.agents/oma-config.yaml` steruje wyłącznie językiem odpowiedzi. Granice słów zależą od samego słowa kluczowego: słowa kluczowe ASCII dopasowują się jako całe słowa, a słowa kluczowe zawierające tekst spoza ASCII — jako podciągi.

#### Izolowane debugowanie łańcucha handlerów {#debugging-a-handler-chain-in-isolation}

Dowolny łańcuch handlerów możesz uruchomić z prawdziwym payloadem bez wywoływania aktywnej sesji agenta:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` zawsze kończy się kodem 0 (fail-open). Pusty stdout oznacza, że łańcuch nic nie zrobił dla tego zdarzenia. Gdy handler zadziała, JSON w dialekcie dostawcy (albo zwykły tekst dla promptów kiro) jest zapisywany na stdout.

#### Aktualizacja instalacji starszych niż oma 8.43.0 {#migration-from-pre-019-installs}

Instalacje starsze niż oma 8.43.0 zawierające stare wpisy `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` są automatycznie migrowane przy następnym uruchomieniu `oma install`, `oma update` lub `oma link`. Instalator stosuje zamianę opartą na markerach: zastępuje tylko grupy hooków zarządzane przez OMA (rozpoznane po wzorcach `name`/`command`); grupy hooków dodane samodzielnie pozostawia w pierwotnej kolejności. Ścieżka `statusLine`/HUD pozostaje bez zmian. Mostek pi działający w procesie nie jest zmieniany. Zobacz `apps/cli/commands/hook/command.ts` dla implementacji routera oraz `apps/cli/platform/hooks-composer/` dla logiki materializacji per dostawca.

### skills/ {#skills-1}

Dowiązania symboliczne do każdej umiejętności i dostępnego workflow w `.agents/skills/`. Claude Code czyta tylko ten katalog; `.agents/` pozostaje jedynym źródłem prawdy. Większość pozostałych narzędzi sama czyta `.agents/skills/` i nie potrzebuje takiego katalogu.

### agents/ {#agents-1}

Definicje subagentów sformatowane dla narzędzia Agent Claude Code, generowane z `.agents/agents/`. Odwołują się do plików umiejętności.

---

## .agents/state/memories/: stan runtime'u {#agentsstatememories-runtime-state}

Tu agenci zapisują postęp podczas sesji orkiestracji. To kanoniczny magazyn pamięci koordynacji; CLI rozstrzyga tę ścieżkę jako pierwszą i przechodzi do starszej lokalizacji `.serena/memories/` w projektach utworzonych przed zmianą. Pliki sesji i tablicy zadań zawierają identyfikator sesji; pliki postępu i wyników zawierają identyfikatory agenta, zadania, uruchomienia i sesji.

| Plik | Właściciel | Cel |
|------|-------|---------|
| `task-board-{sessionId}.md` | Orchestrator | Przydziały zadań: agent, zadanie, priorytet, status, zależności |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | To uruchomienie | Wpis, gdy coś się zmieniło: ukończona część, przeszkoda, inne podejście |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | To uruchomienie | Końcowy wynik: status ukończenia, podsumowanie, zmienione pliki, kryteria akceptacji |
| `session-metrics.md` | Orchestrator | Istotne korekty i dowody z eksperymentów |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Wiersze dowodów dla rzeczywistych eksperymentów |
| `lessons-{sessionId}.md` | Orchestrator | Wnioski poparte dowodami z eksperymentów (warunkowo) |
| `session-work-{sessionId}.md` | Workflow work | Stan sesji właściwy dla workflowu work |
| `session-ultrawork-{sessionId}.md` | Workflow ultrawork | Śledzenie faz workflowu ultrawork |
| `session-oma-mode-{sessionId}.md` | Workflow oma-mode | Kryteria, zapisy iteracji i wyniki sędziego dla jednego uruchomienia |
| `session-cost-{sessionId}.md` | System | Telemetria kosztu uruchomień dla sesji |
| `archive/metrics-{date}.md` | System | Zarchiwizowane metryki sesji (retencja 30 dni) |

Ścieżki plików pamięci i nazwy narzędzi można konfigurować w `.agents/mcp.json` za pomocą `memoryConfig`.

---

## Struktura repozytorium źródłowego oh-my-agent {#oh-my-agent-source-repository-structure}

Jeśli pracujesz nad samym oh-my-agent (a nie tylko go używasz), repozytorium jest monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

W repozytorium źródłowym modyfikowanie `.agents/` jest dozwolone (to wyjątek SSOT dla samego repozytorium). Reguły `.agents/` zakazujące modyfikacji tego katalogu dotyczą projektów użytkowników, a nie repozytorium oh-my-agent.

Polecenia deweloperskie (uruchamiane z katalogu głównego repozytorium):
- `bun run test`: testy CLI (vitest)
- `bun run lint`: lintowanie workspace'ów CLI i web
- `bun run build`: budowanie CLI
- `bun run typecheck`: sprawdzanie typów CLI i web
- Commity muszą korzystać z formatu conventional commit (wymuszane przez commitlint)

---

## Zobacz także {#see-also}

- [Workflowy](./workflows.md): co robi każdy workflow w `.agents/skills/`
- [Wykonywanie równoległe](./parallel-execution.md): jak powstają pliki pamięci przypisane do uruchomienia
- [Instalacja globalna](../guide/global-install.md): tryb projektowy i tryb globalny
- [Referencja konfiguracji](../guide/configuration-reference.md)
- [Semantyka oma-config](../guide/oma-config-semantics.md)
- [Rozwiązywanie problemów](../guide/troubleshooting.md)
- [Słownik](../getting-started/glossary.md)
