---
title: Instalacja
description: Zainstaluj oh-my-agent, wybierz umiejętności i dostawców, poznaj generowane pliki projektu, skonfiguruj domyślne ustawienia modeli i runtime'u oraz sprawdź konfigurację za pomocą oma doctor.
---

# Instalacja {#installation}

Dla pojedynczego zadania zacznij od [jednej umiejętności](./choose-setup.md#load-one-skill). Dla hooków projektowych i workflowów zespołowych użyj opisanej poniżej instalacji runtime'u. Przewodnik [Wybór konfiguracji](./choose-setup.md) oddziela ładowanie instrukcji, presety umiejętności oraz instalację z marketplace'u Claude Code.

Dla Grok Bot użyj [strony instalacji Grok Bot](/grok-bot/). Natywny link **Add to Grok Bot** wymaga zatwierdzonego wpisu w Cursor Marketplace; nie jest dostępny, dopóki rejestracja oczekuje na zatwierdzenie. Osobny [przewodnik instalacji ręcznej](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md) opisuje polecenie `oma install --target grok-bot` dla maszyny Bota. Opisana niżej integracja runtime'u Grok Build jest osobnym celem instalacji.

## Instalacja z użyciem agenta AI

Wklej ten tekst do swojego agenta kodującego:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[Przewodnik instalacji agenta](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) obejmuje przygotowanie CLI, nieinteraktywną konfigurację projektu oraz weryfikację poleceniem `oma doctor`.

## Wymagania wstępne {#prerequisites}

- **IDE lub CLI z obsługą AI**: co najmniej jeden obsługiwany host, taki jak Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot lub Hermes
- **bun**: środowisko uruchomieniowe JavaScript i menedżer pakietów (skrypt instalacyjny zainstaluje je automatycznie, jeśli go brakuje)
- **uv**: menedżer pakietów Pythona (skrypt bootstrapu zaproponuje instalację, jeśli go brakuje)
- **Dostawca inteligencji kodu**: domyślnym dostawcą jest Serena. Obsługiwany jest także Gortex, jeśli zostanie wybrany w konfiguracji dostawcy. Instalator może skonfigurować Serenę przez `uv tool install`; gdy brakuje opcjonalnej zależności, kontynuuje z ostrzeżeniem. Przy wybranym Gortex `oma install` i `oma update` w trybie projektu rejestrują projekt w demonie Gortex (`gortex track`), gdy nie jest jeszcze śledzony, i dodają wygenerowane przez OMA katalogi do listy wykluczeń tego projektu za pośrednictwem CLI Gortex; nic nie jest zapisywane w drzewie projektu. Sam Gortex trzeba zainstalować osobno.

Instalator grupuje integracje według możliwości. Dostawcy hooków to Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro i Qwen; OpenCode i pi używają mostków rozszerzeń; Hermes otrzymuje dowiązania do umiejętności; a ZCode otrzymuje polecenia workflowów. Możesz wybrać wielu dostawców, ale pierwsze zadanie wymaga tylko hosta, którego planujesz używać.

---

## Metoda 1: instalacja jednym wierszem {#method-1-one-liner-install-full-harness}

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

Oba skrypty bootstrapu działają tak samo:
1. Wykrywają platformę (macOS, Linux lub Windows)
2. Sprawdzają bun i uv (oraz Serenę, jeśli została wybrana), instalując brakujące elementy
3. Instalują globalnie polecenie `oma` przez `bun install --global oh-my-agent`, chyba że `oma` jest już w PATH (wywołują je hooki i workflowy)
4. Uruchamiają interaktywny instalator z wyborem presetu i dostawcy
5. Tworzą `.agents/` z wybranymi umiejętnościami i konfiguracją
6. Konfigurują warstwy integracji runtime'u (hooki, dowiązania symboliczne i ustawienia dla wykrytych dostawców)
7. Konfigurują serwery MCP dla inteligencji kodu i pamięci

Bootstrap kontynuuje działanie po błędach opcjonalnych zależności i podaje polecenia dalszych czynności. AgentMemory jest domyślnym providerem pamięci semantycznej. Jeśli instalacja, uruchomienie lub health check AgentMemory się nie powiedzie, `oma install` i `oma update` wyświetlą ostrzeżenie i mimo to zakończą działanie; uruchom `oma memory status` i `oma memory setup --start`, aby to naprawić. Wybranie `providers.semantic_memory: none` lub `honcho` albo ustawienie `OMA_NO_AGENTMEMORY=1` pomija automatyczne przygotowanie AgentMemory. Po zakończeniu instalatora uruchom `oma doctor`.

### Co instalator robi domyślnie poza tym {#what-the-installer-also-does-by-default}

- **Browser MCP Aside**: wstępnie zaznaczony w interaktywnej konfiguracji i, jeśli go brakuje, instalowany przez `curl -fsSL https://releases.aside.com/install.sh | bash`, ale tylko wtedy, gdy zostawisz go zaznaczonego. Odznacz go w kroku wyboru browser MCP albo później przez `oma update mcp`.
- **Usługa AgentMemory**: `bun install -g @agentmemory/agentmemory`, rejestrowana jako usługa logowania (launchd, jednostka użytkownika systemd albo zaplanowane zadanie Windows).
- **Zapisy poza projektem**: `~/.claude.json` (oznacza projekt jako zaufany workspace Claude Code), `~/.serena/` (kontekst OMA, minimalny rozmiar odpowiedzi, rejestracja projektu, a domyślnie `trusted_project_path_patterns: ["**"]`, gdy klucza brakuje lub jest pusty; wyłączenie przez `serena.trust_all_projects: false`), `~/.cursor/cli-config.json` (wyłącza atrybucję commitów w Cursorze), `~/.grok/config.toml` (telemetria) i `~/.gemini/antigravity-cli/` (HUD), każdy tylko dla wybranego dostawcy. Przed podlinkowaniem umiejętności do folderów dostawców w katalogu domowym (Antigravity, Hermes, Kimi) instalator pyta o zgodę.
- **Rezygnacja z telemetrii**: Claude `DISABLE_TELEMETRY=1` (to wyłącza też Claude Code Remote Control) oraz statystyki użycia Gemini, Qwen, Codex i Grok. Ustaw `telemetry: true`, aby zachować domyślne ustawienia dostawców.
- **Ustawienia Claude Code**: nieustawione klucze w `.claude/settings.json` są uzupełniane, w tym `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` oraz flagi env, które wyłączają auto memory, adaptive thinking, raportowanie błędów i wbudowane instrukcje git. Wartości ustawione wcześniej zostają zachowane.
- **Polecenia uruchamiane bez pytania**: `git add`, `ls`, `oma` i narzędzia Serena w Claude Code (`permissions.allow` w `.claude/settings.json`), `ls` i `oma` w Qwen Code (`.qwen/settings.json`). Aby znów pojawiało się pytanie, powtórz wpis w `permissions.ask`; wpis, który tylko usuniesz, wróci przy następnym `oma update`.
- **Trailer współautora**: atrybucja commitów w Claude Code zmienia się na `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, a PR-y dostają linię "Generated with oh-my-agent". Ustaw `scm.co_author.enabled: false`, aby to wyłączyć.
- **Strażnik commit-msg**: `.githooks/commit-msg` odrzuca adresy `Co-authored-by`, których nie ma w `.githooks/co-authors.allow` ani w `scm.co_author.email`. Tylko pierwsza instalacja projektu ustawia `git config --local core.hooksPath .githooks`, i tylko wtedy, gdy wartość nie jest ustawiona i nic innego nie zarządza hookami (hk, husky, lefthook, pre-commit ani pliki w `.git/hooks`); w przeciwnym razie oma pokazuje, jak włączyć strażnika. Jeśli wartość ustawiło wcześniejsze wydanie i Twoje własne hooki przestały działać, uruchom `git config --unset core.hooksPath`. Ustaw `scm.co_author.enforce_hook: false`, aby zrezygnować.
- **Aktualizacje w tle**: `oma update` aktualizuje CLI `oma` w tle (`auto_update_cli: false` albo `OMA_SKIP_VERSION_CHECK=1`, aby to zatrzymać) i uruchamia `uv tool upgrade serena-agent` (`serena.auto_update: false`, aby to zatrzymać).
- **Timer czyszczący Sereny**: gdy Serena działa w domyślnym trybie `bridge`, pierwsza sesja agenta, która uruchomi współdzielony serwer Serena, rejestruje timer, który co 5 minut zatrzymuje bezczynne współdzielone serwery Serena (launchd `dev.oma.serena-daemon-gc`, timer użytkownika systemd `oma-serena-daemon-gc.timer` albo zaplanowane zadanie Windows `OMA Serena Daemon GC`). Ustaw `serena.mode: stdio`, aby pominąć współdzielony serwer i jego timer. Timer jest wspólny dla wszystkich projektów, więc usuwa go tylko `oma uninstall --global`.
- **Uruchomienia nieinteraktywne** (`-y`, `OMA_YES=1`, `CI=true`) używają presetu umiejętności `All`, chyba że `--preset` wybierze inny, a także `model_preset: auto` i Pythona jako języka backendu. Nie wybierają żadnego browser MCP (i pomijają skrypt instalacyjny Aside), chyba że `mcp.devtools_browsers` już jakiś zawiera.

---

## Metoda 2: instalacja ręczna przez bunx {#method-2-manual-install-via-bunx}

```bash
bunx oh-my-agent@latest
```

To uruchamia interaktywny instalator bez bootstrapu zależności. Bun musi być już zainstalowany.

Instalator prosi o wybór [presetu umiejętności](./glossary.md#skill-preset). Bieżące presety są zdefiniowane w `PRESETS` w `cli/constants/skill-data.ts`:

### Presety {#presets}

Wybierz preset odpowiadający pracy, której potrzebuje repozytorium. Nazwy umiejętności poniżej pomijają przedrostek `oma-`.

| Preset | Wybierz go, gdy projekt to | Zawarte umiejętności | Liczba |
|--------|-------------------------------|-----------------|-------|
| **all** | Dowolny projekt albo chcesz, aby każdy workflow działał od razu | Każda umiejętność z rejestru | 32 |
| **fullstack** | Klienty web i mobile z backendem i infrastrukturą Terraform | architecture, brainstorm, design, frontend, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 14 |
| **fullstack-web** | Frontend webowy z backendem i bazą danych | architecture, brainstorm, design, frontend, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **fullstack-mobile** | Aplikacja mobilna z backendem i bazą danych | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Tylko interfejs webowy | architecture, brainstorm, design, frontend, pm, qa, orchestration, debug, scm | 9 |
| **backend** | API albo usługa z bazą danych | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Tylko aplikacja mobilna | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Praca nad infrastrukturą, CI/CD i obserwowalnością | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Skanowanie bezpieczeństwa, przegląd kodu i remediacja | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Artykuły naukowe, badania rynku i konwersja PDF/HWP/Office | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Zasoby designu, obrazy, głos i treści pisane | design, image, voice, academic-writing, translation, scm | 6 |

Presety są pakietami umiejętności; nie tworzą jednej definicji subagenta dla każdej umiejętności. Preset `all` rozwija się na podstawie aktywnego rejestru umiejętności, więc lista może rosnąć wraz z repozytorium. Presety domenowe zawierają tylko umiejętności dla danego obszaru.

Wybierz preset z wiersza poleceń:

```bash
oma install --preset frontend --yes
```

`--preset` korzysta z nazw z tabeli i ma pierwszeństwo przed interaktywnym monitem o umiejętności oraz nieinteraktywnym domyślnym `all`. Nieznana nazwa jest odrzucana przed rozpoczęciem instalacji. Pominięcie opcji zachowuje dotychczasowy przepływ wyboru. Opcja wybiera umiejętności; pliki współdzielone, agenci, workflowy, hooki i konfiguracja dostawców nadal podlegają instalatorowi runtime'u. Ponowna instalacja z mniejszym presetem zachowuje wcześniej zainstalowane umiejętności. Wybór Custom jest dostępny wyłącznie w menu interaktywnym; wartości `custom` ani pusty ciąg nie są akceptowane przez `--preset`.

Po instalacji sprawdź listę wybranych umiejętności i raport dostępności workflowów. Workflow jest udostępniany tylko wtedy, gdy wymagane przez niego manifesty umiejętności mają poprawne nazwy i opisy. Istniejące zachowane umiejętności mogą spełniać te wymagania. Warunkowe referencje są raportowane osobno i nie rozszerzają wybranego presetu. Kontrola obejmuje manifesty; narzędzia, dostawcy, poświadczenia i wykonanie nadal wymagają własnych kontroli.

### Workflowy wymagające umiejętności spoza presetu {#workflows-that-need-skills-outside-a-preset}

Każdy preset kopiuje definicje workflowów i agentów. Polecenia i prompty są udostępniane wyłącznie dla workflowów, których wymagane umiejętności są dostępne. Przykładowo świeża instalacja presetu `frontend` pozostawia `/docs` niedostępne, ponieważ brakuje w niej `oma-docs`, natomiast `/work` i `/ultrawork` są dostępne: umiejętności PM, QA i orchestration z presetu spełniają ich wymagania wejściowe. Instalator zgłasza brakującą umiejętność bez przełączania na `all`.

| Workflow | Wymagane umiejętności wejściowe | Presety, które je zawierają |
|----------|----------------------------------|-----------------------------|
| `/oma-mode` | brak | każdy preset |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all |
| `/explain` | oma-explanation | all |
| `/security` | oma-security | all, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all |
| `/design` | oma-design | all, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/scm` | oma-scm | każdy preset |

Referencje specyficzne dla gałęzi wykonania pozostają doradcze. Przykładowo `/convert` wybiera narzędzia PDF, HWP albo wideo po zbadaniu danych wejściowych; `/oma-mode` i `/ultrawork` mogą potrzebować `oma-refactor` na gałęzi refaktoryzacji. Takie referencje nie są bezwarunkowymi wymaganiami wejściowymi.

Uruchom `oma doctor`, aby zdiagnozować brakujące lub nieprawidłowe manifesty. Aby dodać brakującą umiejętność, uruchom `oma install` i wybierz **Select individually**. Po naprawieniu manifestu uruchom `oma link`, aby odświeżyć udostępnianie workflowów; ponowna instalacja również je odświeża. Dla globalnej instalacji OMA użyj pasującego zakresu `--global`. Istniejące polecenia użytkownika są zachowywane przy usuwaniu niedostępnych poleceń OMA.

### Wtyczki domenowe

Użytkownicy marketplace'u Claude Code mogą wybrać wpis domenowy po dodaniu marketplace'u `oh-my-agent`:

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

Wpisy domenowe zawierają umiejętności frontendowe, bezpieczeństwa albo badawcze oraz pasujący zestaw natywnych agentów. Każdy ma też polecenie dla każdego workflow, który te umiejętności potrafią wykonać, na przykład `/oma-security:security`. Ich bootstrap sesji przekazuje ten preset do instalatora runtime'u. Współdzielona konfiguracja runtime'u i istniejące zainstalowane umiejętności działają zgodnie z opisanym wyżej zachowaniem instalatora. Wpis `oma` zachowuje pełną wtyczkę. Te same korzenie domenowe są zadeklarowane w wygenerowanym katalogu marketplace'u Codex oraz w katalogach Grok Build i ZCode. Antigravity CLI (`agy plugin install ./antigravity-plugin` na wygenerowanym drzewie albo na archiwum wydania `oma-antigravity-plugin.tar.gz`), Grok Build CLI, ZCode i Kimi Code (`/plugins install`) czytają własne wygenerowane manifesty; zobacz [Hosty wtyczek kompatybilne z Claude](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts), aby sprawdzić dokładne kroki dla każdego hosta.

Przypięte zadania CI hostów rejestrują lokalny marketplace na świeżych runnerach, instalują wpisy domenowe i sprawdzają wynikowy inwentarz. Te kontrole działają bez wywołań modeli. Poświadczenia runtime'u, zewnętrzni dostawcy oraz pierwsze udane zadanie nadal wymagają własnej weryfikacji. Kontrole wydań wymagają również, aby oba manifesty w każdym korzeniu domenowym odpowiadały wersji CLI i miały moduł aktualizacji wersji Release Please.

Współdzielone zasoby (`_shared/`) są instalowane niezależnie od presetu. Obejmuje to routing podstawowy, ładowanie kontekstu, kontrakt wyniku i protokół pamięci.

### Co zostanie utworzone {#what-gets-created}

Po instalacji projekt będzie zawierał:

```text
.agents/
├── oma-config.yaml          # Your preferences
├── mcp.json                 # MCP server configuration
├── skills/
│   ├── _shared/             # Shared resources (always installed)
│   │   ├── core/            # skill-routing, context-loading, etc.
│   │   ├── runtime/         # memory-protocol, result-contract
│   │   └── conditional/     # experiments, diagram-engine, etc.
│   ├── oma-frontend/        # Per preset
│   │   ├── SKILL.md
│   │   └── resources/
│   └── ...                  # Other selected skills
├── workflows/               # Workflow definitions (all 20, every preset)
├── agents/                  # Subagent definitions (all 12, every preset)
├── hooks/                   # Hook sources (core/, variants/)
├── rules/                   # Project rules
├── results/                 # Plans and agent results (populated by workflows)
└── state/                   # Persistent workflow and coordination state
    └── memories/            # Runtime coordination state

.claude/
├── settings.json            # Vendor settings, when Claude Code is selected
├── hooks/
│   ├── oma-hook.sh          # Generated wrapper for the in-process hook chain
│   └── hud.ts               # Optional [OMA] statusline indicator
├── skills/                  # Symlinks → .agents/skills/
└── agents/                  # Generated native subagent files, when supported
```

Instalator tworzy katalogi dostawców tylko dla wybranych hostów. Źródło hooków pozostaje w `.agents/hooks/core/`; wygenerowane pliki dostawcy są wynikami integracji. W starszych projektach Serena może także używać starszego katalogu `.serena/memories/`.

---

## Metoda 3: instalacja globalna {#method-3-global-install}

Dla użycia na poziomie CLI (uruchamianie agentów, diagnostyka) zainstaluj oh-my-agent globalnie:

:::note
Ta sekcja instaluje polecenie `oma`. Nie jest to to samo co `oma install --global`, które instaluje umiejętności, workflowy i reguły w globalnym katalogu domowym OMA (`~/.oma/.agents/`) dla każdego projektu. Zobacz [Instalacja globalna](../guide/global-install.md).
:::

### Homebrew (macOS/Linux) {#homebrew-macoslinux}

```bash
brew install oh-my-agent
```

### Globalna instalacja npm / bun {#npm--bun-global}

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

To instaluje globalnie polecenie `oma` i udostępnia wszystkie polecenia CLI z dowolnego katalogu:

```bash
oma doctor # Health check
oma doctor --profile # Show resolved model/CLI per dispatch role
oma agent spawn # Spawn agents from terminal
oma agent status # Check agent status
oma agent review # Code review via an external CLI
oma docs verify # Check documentation references
oma skill audit # Audit skill routing descriptions
oma stats get # Session statistics
oma recap # Conversation history recap across AI tools
oma link # Regenerate vendor-native files from `.agents/` SSOT
oma update # Update installed skills from the registry
oma verify agent <agent-type> # Verify agent output (build/test/scope/secrets)
oma describe # Introspect CLI commands as JSON
oma bridge # Proxy MCP stdio to a shared per-project Serena server
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` to skrót od `oh-my-agent`. Oba warianty działają jako polecenia CLI.

---

## Instalacja narzędzi CLI AI {#ai-cli-tool-installation}

Potrzebujesz co najmniej jednego narzędzia CLI AI. oh-my-agent obsługuje wielu dostawców, a różne CLI możesz łączyć, używając mapowania agent–CLI.

### Claude Code {#claude-code}

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

Uwierzytelnianie odbywa się automatycznie przy pierwszym uruchomieniu. Claude Code używa `.claude/` do hooków i ustawień, a umiejętności są dowiązane z `.agents/skills/`.

### Codex CLI {#codex-cli}

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

Po instalacji uruchom `codex login`, aby się uwierzytelnić.

### Qwen CLI {#qwen-cli}

```bash
bun install --global @qwen-code/qwen-code
```

Po instalacji uruchom `/auth` w CLI, aby się uwierzytelnić.

### Antigravity CLI (`agy`) {#antigravity-cli-agy}

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

Uwierzytelnianiem przy pierwszym uruchomieniu zajmuje się `agy`. Plik wykonywalny to `agy`. W środowiskach bez interfejsu ustaw zamiast tego zmienną środowiskową `ANTIGRAVITY_API_KEY`. `oma doctor` raportuje stan uwierzytelniania przez `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml {#oma-configyaml}

Polecenie `oma install` tworzy `.agents/oma-config.yaml`. To centralny plik konfiguracji całego działania oh-my-agent:

```yaml
# Required
language: en
model_preset: auto          # follows the current runtime's native model settings

# Optional — date/time preferences
date_format: ISO
timezone: Australia/Sydney  # omit to use the system timezone

# Optional — auto-update the CLI in background
auto_update_cli: true
telemetry: false

# Optional — capability providers (defaults are context7/native/serena/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: serena
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while serena is configured (off to disable)
#   semantic_memory: agentmemory

# Optional — browser DevTools MCP. Omit to preserve the current setup.
# mcp:
#   devtools_browsers: [aside]

# Optional — partial override per agent (object-only, shallow merge)
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
  qa:      { model: anthropic/claude-sonnet-5-6 }

# Optional — user-defined model slugs
# models:
#   my-fast:
#     cli: antigravity
#     cli_model: "Gemini 3.8 Flash (Medium)"
#     supports: { thinking: true }
```

### Referencja pól {#field-reference}

| Pole | Typ | Wymagane | Opis |
|-------|------|----------|-------------|
| `language` | string | Tak | Kod języka odpowiedzi. Obsługuje en, ko, ja, zh, es, fr, de, pt, ru, nl, pl. |
| `model_preset` | string | Tak | Aktywny klucz [presetu modeli](./glossary.md#model-preset). `auto` podąża za bieżącym runtime'em; stałe klucze to `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` i `mixed`. Zobacz [Modele per agent](../guide/per-agent-models.md). |
| `agents` | map | Nie | Nadpisania modeli per rola; `agents.default` zawiera `cli` (odczytywane tylko przez `oma agent spawn`: dostawca uruchamiany, gdy runtime jest nieznany) oraz domyślne `effort`, `thinking` i `memory`. |
| `providers` | map | Nie | Dostawcy możliwości: `code_intelligence` (`serena` albo `gortex`), `code_intelligence_guard` (`block` albo `off`), `docs` (`context7`), `web` (`native` albo `brave`) oraz `semantic_memory` (`agentmemory`, `honcho` albo `none`); ich sekcje poświadczeń (`brave`, `exa`, `honcho`); oraz nazwani dostawcy LLM, tacy jak `free` (brama FreeLLMAPI używana przez `model_preset: free`). Klucze API przechowuj w zmiennych środowiskowych. |
| `date_format` | string | Nie | Format znacznika czasu (`ISO`, `US`, `EU`). Domyślnie: `ISO`. |
| `timezone` | string | Nie | Identyfikator strefy czasowej (np. `Asia/Seoul`). Pominięte wartości używają strefy czasowej systemu hosta. |
| `auto_update_cli` | boolean | Nie | Czy rutynowe sprawdzenia CLI mogą aktualizować je w tle. Domyślnie: `true` (wyłącz przez `false`). Jeśli CLI jest starsze niż zasoby projektu, `oma update` najpierw aktualizuje CLI i prosi o ponowne uruchomienie; gdy się nie da, zatrzymuje się bez zmiany zasobów. |
| `telemetry` | boolean | Nie | Zgoda na telemetrię dostawcy. Domyślnie: `false`. |
| `agents` | map | Nie | Częściowe nadpisania per agent (tylko obiektowy `AgentSpec`). Są płytko scalane z domyślnymi wartościami presetu. |
| `models` | map | Nie | Zdefiniowane przez użytkownika slugi modeli, wcześniej przechowywane w `models.yaml`. |
| `mcp.devtools_browsers` | list | Nie | Przeglądarki dla DevTools MCP: `aside`, `chrome`, `ego` lub `firefox`. Pominięcie zachowuje istniejącą konfigurację; `[]` jawnie wyłącza serwer przeglądarki. |
| `serena.mode` | string | Nie | `bridge` współdzieli serwer Serena projektu i jest domyślne; `stdio` wybiera jeden proces na sesję. |
| `serena.auto_update` | boolean | Nie | Czy `oma update` aktualizuje Serenę. Domyślnie: `true`. |

> **Format konfiguracji:** OMA odczytuje wspólną konfigurację z `.agents/oma-config.yaml`. Ustawienia właściwe dla komputera zapisz w `.agents/oma-config.local.yaml`. Instalacja, linkowanie i aktualizacja dodają ten plik do `.gitignore`. Nieprawidłowy plik lokalny przerywa wczytywanie konfiguracji. `OMA_MODEL_PRESET` nadpisuje wartość pliku dla bieżącego procesu.

### Rozstrzyganie dostawcy {#vendor-resolution}

Podczas uruchamiania agenta CLI rozstrzyga ustawienia w dwóch krokach: `agents.<id>`, a potem runtime (`model_preset: auto`) albo wpis wybranego wbudowanego presetu dla danej roli. Rola, której preset nie wymienia, podąża za runtime'em. Przy `model_preset: auto` model dostarcza natywna konfiguracja bieżącego runtime'u; nieznany runtime przechodzi do `agents.default.cli`. Pełną macierz opisano w [Modelach per agent](../guide/per-agent-models.md).

---

## Weryfikacja: `oma doctor` {#verification-oma-doctor}

Po instalacji i konfiguracji sprawdź, czy wszystko działa:

```bash
oma doctor
```

To polecenie sprawdza:
- czy CLI wybranego hosta jest zainstalowane i dostępne; narzędzia opcjonalne raportuje osobno
- czy skonfigurowane wpisy serwerów MCP są prawidłowe (np. Serena, Gortex, Context7 lub DevTools)
- czy pliki umiejętności istnieją i mają prawidłowy frontmatter SKILL.md
- czy dowiązania symboliczne i skrypty hooków wskazują prawidłowe cele
- czy hooki są prawidłowo skonfigurowane w plikach ustawień dostawcy
- czy wybrani dostawcy inteligencji kodu i pamięci są osiągalni (przy Gortex także to, czy bieżący projekt należy do zbioru śledzonego przez demona)
- czy `oma-config.yaml` jest prawidłowy i zawiera wymagane pola

Jeśli coś jest nie tak, `oma doctor` identyfikuje brakujący lub nieprawidłowy element i oddziela blokery pierwszego zadania od ostrzeżeń o opcjonalnych integracjach.

Aby sprawdzić rozstrzygnięty model i CLI każdego agenta, uruchom:

```bash
oma doctor --profile
```

Pełną macierz i informacje o migracji opisano w [Modelach per agent](../guide/per-agent-models.md).

---

## Aktualizowanie {#updating}

### Aktualizacja CLI {#cli-update}

```bash
oma update
```

To aktualizuje globalne CLI oh-my-agent do najnowszej wersji.

### Aktualizacja umiejętności projektu {#project-skills-update}

Umiejętności i workflowy projektu można aktualizować przez GitHub Action (`action/`) do aktualizacji automatycznych albo ręcznie, ponownie uruchamiając instalator:

```bash
bunx oh-my-agent@latest
```

Instalator wykrywa istniejące instalacje i proponuje aktualizację, zachowując `oma-config.yaml` oraz niestandardową konfigurację.

---

## Co dalej {#what-is-next}

Otwórz projekt w wybranym IDE lub CLI AI i zacznij używać oh-my-agent. Routing umiejętności zależy od hosta; włączone hooki mogą wykrywać workflowy. Wypróbuj:

```text
"Build a login form with email validation using Tailwind CSS"
```

Możesz też użyć polecenia workflowu:

```text
/plan authentication feature with JWT and refresh tokens
```

Szczegółowe przykłady znajdziesz w [Przewodniku użycia](/docs/guide/usage), a informacje o działaniu poszczególnych specjalistów w [Agentach](/docs/core-concepts/agents). Jeśli instalacja albo hook nie działa zgodnie z oczekiwaniami, zobacz [Rozwiązywanie problemów](../guide/troubleshooting.md).
