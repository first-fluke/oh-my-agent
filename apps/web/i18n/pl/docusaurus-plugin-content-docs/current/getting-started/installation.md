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
- **Dostawca inteligencji kodu**: domyślnym dostawcą jest `oma-code`. Instalator pobiera `oma-code`; gdy to się nie uda, kontynuuje z ostrzeżeniem, a `oma code install` ponawia próbę. Przy wybranym Gortex `oma install` i `oma update` w trybie projektu rejestrują projekt w demonie Gortex (`gortex track`), gdy nie jest jeszcze śledzony, i dodają wygenerowane przez OMA katalogi do listy wykluczeń tego projektu za pośrednictwem CLI Gortex; nic nie jest zapisywane w drzewie projektu. Sam Gortex trzeba zainstalować osobno.
- Jeśli wybierasz Serenę, zainstaluj ją osobno i upewnij się, że polecenie `serena` jest dostępne w `PATH` hosta MCP. Wybierz Serenę poleceniem `oma install --code-intelligence serena`. OMA rejestruje ją przez stdio bez pobierania `oma-code` ani uruchamiania usługi w tle.

Instalator grupuje integracje według możliwości. Dostawcy hooków to Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro i Qwen; OpenCode i pi używają mostków rozszerzeń; Hermes otrzymuje dowiązania do umiejętności; a ZCode otrzymuje serwery MCP. Możesz wybrać wielu dostawców, ale pierwsze zadanie wymaga tylko hosta, którego planujesz używać.

---

## Metoda 1: instalacja jednym wierszem {#method-1-one-liner-install-full-harness}

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

Oba skrypty bootstrapu działają tak samo:
1. Wykrywają platformę (macOS, Linux lub Windows)
2. Sprawdzają bun i uv, instalując brakujące elementy
3. Instalują globalnie polecenie `oma` przez `bun install --global oh-my-agent`, chyba że `oma` jest już w PATH (wywołują je hooki i workflowy)
4. Uruchamiają interaktywny instalator z wyborem presetu i dostawcy
5. Tworzą `.agents/` z wybranymi umiejętnościami i konfiguracją
6. Konfigurują warstwy integracji runtime'u (hooki, dowiązania symboliczne i ustawienia dla wykrytych dostawców)
7. Konfigurują serwery MCP dla inteligencji kodu i pamięci

Bootstrap kontynuuje działanie po błędach opcjonalnych zależności i podaje polecenia dalszych czynności. AgentMemory jest domyślnym providerem pamięci semantycznej. Jeśli instalacja, uruchomienie lub health check AgentMemory się nie powiedzie, `oma install` i `oma update` wyświetlą ostrzeżenie i mimo to zakończą działanie; uruchom `oma memory status` i `oma memory setup --start`, aby to naprawić. Wybranie `providers.semantic_memory: none` lub `honcho` albo ustawienie `OMA_NO_AGENTMEMORY=1` pomija automatyczne przygotowanie AgentMemory. Po zakończeniu instalatora uruchom `oma doctor`.

### Co instalator robi domyślnie poza tym {#what-the-installer-also-does-by-default}

- **Browser MCP Aside**: wstępnie zaznaczony w interaktywnej konfiguracji i, jeśli go brakuje, instalowany przez `curl -fsSL https://releases.aside.com/install.sh | bash`, ale tylko wtedy, gdy zostawisz go zaznaczonego. Odznacz go w kroku wyboru browser MCP albo później przez `oma update mcp`.
- **Usługa AgentMemory**: `bun install -g @agentmemory/agentmemory`, rejestrowana jako usługa logowania (launchd, jednostka użytkownika systemd albo zaplanowane zadanie Windows).
- **Zapisy poza projektem**: `~/.claude.json` (oznacza projekt jako zaufany workspace Claude Code), `~/.cursor/cli-config.json` (wyłącza atrybucję commitów w Cursorze), `~/.grok/config.toml` (telemetria) i `~/.gemini/antigravity-cli/` (HUD), każdy tylko dla wybranego dostawcy. Przed podlinkowaniem umiejętności do folderów dostawców w katalogu domowym (Antigravity, Hermes, Kimi) instalator pyta o zgodę.
- **Rezygnacja z telemetrii**: Claude `DISABLE_TELEMETRY=1` (to wyłącza też Claude Code Remote Control) oraz statystyki użycia Gemini, Qwen, Codex i Grok. Ustaw `telemetry: true`, aby zachować domyślne ustawienia dostawców.
- **Ustawienia Claude Code**: nieustawione klucze w `.claude/settings.json` są uzupełniane, w tym `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` oraz flagi env, które wyłączają auto memory, adaptive thinking, raportowanie błędów i wbudowane instrukcje git. Wartości ustawione wcześniej zostają zachowane.
- **Polecenia uruchamiane bez pytania**: `git add`, `ls`, `oma` i narzędzia `oma-code` w Claude Code (`permissions.allow` w `.claude/settings.json`), `ls` i `oma` w Qwen Code (`.qwen/settings.json`). Aby znów pojawiało się pytanie, powtórz wpis w `permissions.ask`; wpis, który tylko usuniesz, wróci przy następnym `oma update`.
- **Trailer współautora**: atrybucja commitów w Claude Code zmienia się na `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, a PR-y dostają linię "Generated with oh-my-agent". Ustaw `scm.co_author.enabled: false`, aby to wyłączyć. Własny trailer i własna linia Claude Code w PR-ach też są wtedy wyłączone: jeśli nie masz ustawionego własnego tekstu, oma zapisuje `attribution.commit: ""` i `attribution.pr: ""` w `.claude/settings.json` (przy instalacji globalnej w `~/.claude/settings.json`). Jeśli włączysz to ponownie, usuń też te dwa klucze, bo oma nie zastępuje pustego tekstu.
- **Wyłączone natywne trailery commitów**: niezależnie od ustawienia `scm.co_author`, plik `.github/copilot/settings.json` otrzymuje `includeCoAuthoredBy: false` dla Copilot CLI, a `.commandcode/settings.json` otrzymuje `attribution.commit: ""`, dzięki czemu Command Code nie dopisuje już `Co-authored-by: CommandCodeBot`. Instalacja globalna zapisuje ustawienie Command Code w `~/.commandcode/settings.json`; ustawienie Copilota obowiązuje wyłącznie w projekcie.
- **Strażnik commit-msg**: `.githooks/commit-msg` odrzuca adresy `Co-authored-by`, których nie ma w `.githooks/co-authors.allow` ani w `scm.co_author.email`. Tylko pierwsza instalacja projektu ustawia `git config --local core.hooksPath .githooks`, i tylko wtedy, gdy wartość nie jest ustawiona i nic innego nie zarządza hookami (hk, husky, lefthook, pre-commit ani pliki w `.git/hooks`); w przeciwnym razie oma pokazuje, jak włączyć strażnika. Jeśli wartość ustawiło wcześniejsze wydanie i Twoje własne hooki przestały działać, uruchom `git config --unset core.hooksPath`. Ustaw `scm.co_author.enforce_hook: false`, aby zrezygnować.
- **Aktualizacje w tle**: `oma update` aktualizuje CLI `oma` w tle (`auto_update_cli: false` albo `OMA_SKIP_VERSION_CHECK=1`, aby to zatrzymać) i pobiera odpowiadający mu `oma-code`.
- **Uruchomienia nieinteraktywne** (`-y`, `OMA_YES=1`, `CI=true`) używają zapisanego presetu instalacyjnego przy reinstalacji, a w przeciwnym razie wszystkich umiejętności, chyba że `--preset` wybierze inny preset (pakiet roli albo starszy preset umiejętności), a także `model_preset: auto` i Pythona jako języka backendu. Nie wybierają żadnego browser MCP (i pomijają skrypt instalacyjny Aside), chyba że zapisany wpis w `mcp.devtools_browsers` lub pakiet roli taki jak `marketing` już jakiś wybiera. Świeże uruchomienie bez nadzoru bez `--preset` instaluje wszystkie umiejętności, ale nie zapisuje `preset:`; przekaż `--preset all`, aby zapisać ten wybór.

---

## Metoda 2: instalacja ręczna przez bunx {#method-2-manual-install-via-bunx}

```bash
bunx oh-my-agent@latest
```

To uruchamia interaktywny instalator bez bootstrapu zależności. Bun musi być już zainstalowany.

Instalator najpierw pyta o preset instalacyjny, a potem pozwala dostosować każdą wstępnie ustawioną wartość. Pakiety ról są zdefiniowane w `apps/cli/platform/install-presets.ts`, a starsze presety samych umiejętności w `PRESETS` w `apps/cli/constants/skill-data.ts`. Te dwie warstwy dzielą tylko jedną nazwę `--preset`, czyli `all`, która w obu wskazuje tę samą listę wszystkich umiejętności:

### Presety {#presets}

Wybierz preset odpowiadający pracy, której potrzebuje repozytorium. Nazwy umiejętności poniżej pomijają przedrostek `oma-`.

**Presety instalacyjne ról** odpowiadają na kilka pytań naraz: wstępnie ustawiają listę umiejętności, wybór serwera MCP przeglądarki DevTools oraz dostawcę inteligencji kodu, a także określają politykę wobec nowych umiejętności, którą później stosuje `oma update`. Każdą wstępnie ustawioną wartość można nadal nadpisać osobno w jej własnym pytaniu (lub odpowiednią flagą dostawcy) w trybie interaktywnym; zapisany wybór dostawcy albo przeglądarki nadal ma pierwszeństwo przy reinstalacji.

| Preset | Wybierz go, gdy projekt to | Zawarte umiejętności | Wstępny wybór MCP przeglądarki | Inteligencja kodu | Nowe umiejętności przy aktualizacji |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | Dowolny projekt albo chcesz, aby każdy workflow działał od razu | Każda umiejętność z rejestru (33) | Domyślne pytanie (interaktywnie wstępnie wybrane Aside; bez nadzoru brak, chyba że zapisano) | `oma-code` | Zachowywane (zachowanie `--with-new-skills`) |
| **engineer** | Repozytorium oprogramowania: implementacja, przegląd, debugowanie, infrastruktura i workflow repozytorium | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Domyślne pytanie | `oma-code` | Nieinstalowane automatycznie; przekaż `--with-new-skills`, aby je dodać |
| **researcher** | Badania literatury, rynku lub dokumentów i pisanie akademickie | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | Brak wstępnego wyboru (zapisany wybór nadal obowiązuje) | `oma-code` | Nieinstalowane automatycznie; przekaż `--with-new-skills`, aby je dodać |
| **marketing** | Badania rynku, projektowanie wizualne, produkcja treści i prezentacje | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Wstępnie wybrane Chrome DevTools (zapisany wybór nadal obowiązuje) | `oma-code` | Nieinstalowane automatycznie; przekaż `--with-new-skills`, aby je dodać |

Pakiet roli wybrany w interaktywnym pytaniu albo przez `--preset all|engineer|researcher|marketing` jest zapisywany na najwyższym poziomie jako `preset:` w `.agents/oma-config.yaml`. Ponownie stosuje go `oma update` (który odczytuje jego politykę nowych umiejętności) oraz `oma update mcp` (który ponownie stosuje wstępny wybór przeglądarki, gdy nie ma zapisanego wyboru przeglądarki); przekaż `--preset <name>` do `oma update` albo `oma update mcp`, aby nadpisać i zapisać inny pakiet. Przy nieinteraktywnej reinstalacji zapisany pakiet jest używany ponownie. Świeże uruchomienie nieinteraktywne bez zapisanego pakietu instaluje wszystkie umiejętności, ale nie zapisuje `preset:`; przekaż `--preset all`, aby go zapisać.

**Starsze presety samych umiejętności** pozostają akceptowane przez `--preset` dla istniejących skryptów. Wybierają tylko oś umiejętności: nie ustawiają wstępnie serwera MCP przeglądarki, dostawcy inteligencji kodu ani polityki wobec nowych umiejętności i nie są zapisywane jako `preset:`. Pliki współdzielone, agenci, workflowy, hooki i konfiguracja dostawców nadal podlegają instalatorowi runtime'u, a ponowna instalacja z mniejszym presetem zachowuje wcześniej zainstalowane umiejętności.

| Preset | Wybierz go, gdy projekt to | Zawarte umiejętności | Liczba |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | Klienty web i mobile z backendem i infrastrukturą Terraform | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | Frontend webowy z backendem i bazą danych | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | Aplikacja mobilna z backendem i bazą danych | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Tylko interfejs webowy | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | API albo usługa z bazą danych | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Tylko aplikacja mobilna | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Praca nad infrastrukturą, CI/CD i obserwowalnością | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Skanowanie bezpieczeństwa, przegląd kodu i remediacja | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Artykuły naukowe, badania rynku i konwersja PDF/HWP/Office | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Zasoby designu, obrazy, głos i treści pisane | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Presety są pakietami umiejętności; nie tworzą jednej definicji subagenta dla każdej umiejętności. Preset `all` rozwija się na podstawie aktywnego rejestru umiejętności, więc lista może rosnąć wraz z repozytorium. Wyselekcjonowane pakiety ról i starsze presety domenowe zawierają tylko umiejętności dla danego obszaru.

Wybierz preset z wiersza poleceń:

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` korzysta z nazw pakietów ról i starszych nazw z tabel powyżej oraz ma pierwszeństwo przed interaktywnymi pytaniami o preset i umiejętności, a także przed nieinteraktywnym domyślnym `all`. Nieznana nazwa jest odrzucana przed rozpoczęciem instalacji. Pominięcie opcji wyświetla pytanie o preset w trybie interaktywnym i zachowuje dotychczasowy przepływ wyboru w trybie bez nadzoru. Wybór Custom jest dostępny wyłącznie w menu interaktywnym; wartości `custom` ani pusty ciąg nie są akceptowane przez `--preset`. W trybie interaktywnym wstępnie wybrane umiejętności pakietu roli można nadal dopasować, gdy instalator zapyta, czy chcesz je dostosować.

Po instalacji sprawdź listę wybranych umiejętności i raport dostępności workflowów. Workflow jest udostępniany tylko wtedy, gdy wymagane przez niego manifesty umiejętności mają poprawne nazwy i opisy. Istniejące zachowane umiejętności mogą spełniać te wymagania. Warunkowe referencje są raportowane osobno i nie rozszerzają wybranego presetu. Kontrola obejmuje manifesty; narzędzia, dostawcy, poświadczenia i wykonanie nadal wymagają własnych kontroli.

### Workflowy wymagające umiejętności spoza presetu {#workflows-that-need-skills-outside-a-preset}

Każdy preset kopiuje definicje workflowów i agentów. Polecenia i prompty są udostępniane wyłącznie dla workflowów, których wymagane umiejętności są dostępne. Przykładowo świeża instalacja presetu frontend pozostawia `/docs` niedostępne, ponieważ brakuje w niej `oma-docs`, natomiast `/work` i `/ultrawork` są dostępne: umiejętności PM, QA i orchestration z presetu spełniają ich wymagania wejściowe. Pakiety ról podlegają tej samej zasadzie: świeża instalacja `engineer` spełnia wymagania `/docs`, `/explain` i `/security`, świeża instalacja `researcher` spełnia wymagania `/explain`, ale nie `/plan` ani `/review` (nie ma PM ani QA), a świeża instalacja `marketing` spełnia wymagania `/video` i `/plan`, ale nie `/review`. Instalator zgłasza brakującą umiejętność bez przełączania na `all`.

| Workflow | Wymagane umiejętności wejściowe | Presety, które je zawierają |
|----------|----------------------------------|-----------------------------|
| `/oma-mode` | brak | każdy preset |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all, engineer |
| `/explain` | oma-explanation | all, engineer, researcher |
| `/security` | oma-security | all, engineer, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all, marketing |
| `/design` | oma-design | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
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

Instalator tworzy katalogi dostawców tylko dla wybranych hostów. Źródło hooków pozostaje w `.agents/hooks/core/`; wygenerowane pliki dostawcy są wynikami integracji.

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

# Optional — capability providers (defaults are context7/native/oma-code/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: oma-code
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while the provider is available (off to disable)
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
| `preset` | string | Nie | Zapisany preset instalacyjny roli (`all`, `engineer`, `researcher` albo `marketing`) wybrany podczas instalacji. `oma update` ponownie stosuje jego politykę nowych umiejętności, a `oma update mcp` wstępny wybór przeglądarki; przekaż `--preset` do jednego z tych poleceń, aby nadpisać i zapisać nowy pakiet. Zobacz [Presety](#presets). Jest odrębny od `model_preset`. |
| `agents` | map | Nie | Nadpisania modeli per rola; `agents.default` zawiera `cli` (odczytywane tylko przez `oma agent spawn`: dostawca uruchamiany, gdy runtime jest nieznany) oraz domyślne `effort`, `thinking` i `memory`. |
| `providers` | map | Nie | Dostawcy możliwości: `code_intelligence` (`oma-code`, `gortex` lub `serena`), `code_intelligence_guard` (`block` albo `off`), `docs` (`context7`), `web` (`native` albo `brave`) oraz `semantic_memory` (`agentmemory`, `honcho` albo `none`); ich sekcje poświadczeń (`brave`, `exa`, `honcho`); oraz nazwani dostawcy LLM, tacy jak `free` (brama FreeLLMAPI używana przez `model_preset: free`). Klucze API przechowuj w zmiennych środowiskowych. |
| `date_format` | string | Nie | Format znacznika czasu (`ISO`, `US`, `EU`). Domyślnie: `ISO`. |
| `timezone` | string | Nie | Identyfikator strefy czasowej (np. `Asia/Seoul`). Pominięte wartości używają strefy czasowej systemu hosta. |
| `auto_update_cli` | boolean | Nie | Czy `oma update` aktualizuje również CLI. Polecenie czeka na menedżer pakietów i sprawdza, którą wersję wybiera PATH. Domyślnie: `true` (wyłącz przez `false`). Jeśli CLI jest starsze niż zasoby projektu, `oma update` najpierw aktualizuje CLI i prosi o ponowne uruchomienie; gdy się nie da, zatrzymuje się bez zmiany zasobów. |
| `telemetry` | boolean | Nie | Zgoda na telemetrię dostawcy. Domyślnie: `false`. |
| `agents` | map | Nie | Częściowe nadpisania per agent (tylko obiektowy `AgentSpec`). Są płytko scalane z domyślnymi wartościami presetu. |
| `models` | map | Nie | Zdefiniowane przez użytkownika slugi modeli, wcześniej przechowywane w `models.yaml`. |
| `mcp.devtools_browsers` | list | Nie | Przeglądarki dla DevTools MCP: `aside`, `chrome`, `ego` lub `firefox`. Pominięcie zachowuje istniejącą konfigurację; `[]` jawnie wyłącza serwer przeglądarki. |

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
- czy skonfigurowane wpisy serwerów MCP są prawidłowe (np. `oma-code`, Gortex, Serena, Context7 lub DevTools)
- czy pliki umiejętności istnieją i mają prawidłowy frontmatter SKILL.md
- czy dowiązania symboliczne i skrypty hooków wskazują prawidłowe cele
- czy hooki są prawidłowo skonfigurowane w plikach ustawień dostawcy
- czy wybrani dostawcy inteligencji kodu i pamięci są osiągalni (przy Gortex także to, czy bieżący projekt należy do zbioru śledzonego przez demona)
- W przypadku Sereny `oma doctor` sprawdza `PATH` i wpis MCP.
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

Umiejętności i workflowy projektu można aktualizować przez GitHub Action (`apps/update-action/`) do aktualizacji automatycznych albo ręcznie, ponownie uruchamiając instalator:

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
