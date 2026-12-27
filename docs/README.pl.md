# oh-my-agent

**Wypuszczaj ponad 400 kontrybucji dziennie.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## Instalacja

### Dla ludzi

Uruchom to w katalogu głównym projektu.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### Dla agentów AI

Wklej to do swojego agenta kodującego:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[Przewodnik instalacji dla agenta](./agent-install.md) opisuje konfigurację bez interakcji i weryfikację. Jeśli jesteś tym agentem, przeczytaj ten przewodnik i przeprowadź instalację.

Następnie otwórz agenta i wpisz `/oma-mode build a TODO app with login`.

oh-my-agent (`oma`) zamienia Claude Code, Codex CLI, Cursor i innych agentów kodujących w zespół. Planista dzieli pracę, inżynierowie budują równolegle, recenzent sprawdza wynik, a debuger naprawia przyczynę.

## Zacznij od zadania

Wybierz zadanie. Załaduj jedną umiejętność do agenta, którego już używasz, albo zainstaluj cały zespół.

| Twoje zadanie | Zacznij tutaj | Pierwsza prośba |
|---|---|---|
| [Przegląd kodu napisanego przez AI](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [Projekt ekranu administracyjnego](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [Naprawa padającego testu](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| Przegląd granic systemu | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| Uruchom cały zespół | [Zainstaluj oma](#install) | `/oma-mode add login to this app` |

Uruchom polecenie `skills use` w terminalu agenta. Ładuje ono tę jedną umiejętność. Pełny zespół z workflowami daje [instalacja oma](#install). Pozostałe opcje są w [Wybierz konfigurację](../web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

Po instalacji uruchom `oma doctor`. [Pierwsze 5 minut](#your-first-5-minutes) zaczyna się od zadania tylko do odczytu, zanim pojawią się workflowy zespołu.

## Co dostajesz

**Workflowy** to to, co wpisujesz (albo po prostu mówisz). Przywołują one **role**, czyli specjalistów. **Umiejętności** (skills) to wiedza praktyczna: każda rola ma własne, a resztę agent ładuje wtedy, gdy zadanie ich wymaga.

| | Co daje | Wypróbuj |
|---|---|---|
| **Role specjalistów** | PM, architekt, inżynierowie backendu, frontendu, mobile, baz danych i infrastruktury, recenzent QA, debuger, refaktoryzator, opiekun dokumentacji, badacz ([poznaj ich](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflowy** | Slash commands od `/brainstorm` i `/plan` po `/review`, `/debug` i `/scm`. Tryby persystentne uruchamiają się też wtedy, gdy zwykła prośba wymienia je po nazwie | „ultrawork: add rate limiting” |
| **Umiejętności** | Wiedza domenowa ładowana tylko wtedy, gdy zadanie jej potrzebuje: UI, API, schematy, Terraform, CI, bezpieczeństwo, git, obserwowalność | ładuje się sama, np. „add a Terraform S3 bucket” |
| **Pliki, które możesz otworzyć** | Plany, dokumenty projektowe, kontrakty API, ADR-y, notatki o błędach, wyniki per agent, dowody z audytu bezpieczeństwa, objaśniacze HTML, podsumowania | `ls .agents/results` |
| **Research i treści** | Wyszukiwanie ze wskazaniem źródeł, badania rynku, publikacje naukowe, prezentacje, filmy MP4, obrazy, lokalny głos, PDF/HWP/Office do Markdown | `/video`, `/convert` |
| **Jeden katalog, wiele środowisk** | Jeden przenośny katalog `.agents/`, zapisywany do własnych plików konfiguracyjnych każdego środowiska | `oma link cursor` |

**[Instalacja](#install)** · **[Pierwsze 5 minut](#your-first-5-minutes)** · **[Zespół](#meet-the-team)** · **[Który workflow?](#how-the-team-works-together)** · **[Wszystko w zestawie](#everything-in-the-box)** · **[Działa z](#works-with)** · **[FAQ](#faq)** · **[Dokumentacja](https://firstfluke.com/oh-my-agent/)**

## Szczegóły instalacji

Skrypt instaluje [bun](https://bun.sh), jeśli go brakuje, instaluje globalnie polecenie `oma` (`bun install --global oh-my-agent`, pomijane, gdy `oma` jest już w PATH), a następnie uruchamia interaktywną konfigurację. Hooki (wykrywanie słów kluczowych i bramka Stop) oraz kilka workflowów wywołują globalnie zainstalowane polecenie `oma`. Gdy hooki go nie znajdą, po cichu nic nie robią. Jeśli pomijasz skrypt, zainstaluj je samodzielnie przez `bun install --global oh-my-agent` (działają też `npm install --global oh-my-agent` i `brew install oh-my-agent`).

<details>
<summary>Windows albo instalacja bez skryptu</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# Dowolny OS z zainstalowanym bun: ta sama konfiguracja plus globalne polecenie `oma`
bun install --global oh-my-agent
oma
```

Na Windowsie instalator ukrywa Antigravity, Hermes i Kimi, a wrapper hooków jest skryptem bash. Domyślny browser MCP Aside instaluje się przez `bash`, więc odznacz go, jeśli nie masz basha.

</details>

Konfiguracja zachowuje zapisany język odpowiedzi albo wykrywa go z systemu. Pyta, które środowiska agentów podłączyć, o dostawców możliwości, browser MCP, preset modeli i preset umiejętności. **Wybierz `All` dla referencji umiejętności używanych we wszystkich workflowach**: presety domenowe pomijają część tych umiejętności. Dostępność dostawców i weryfikacja zadań pozostają osobnymi kontrolami.

Gdy chcesz umiejętności jednej domeny, wybierz preset jawnie:

```bash
oma install --preset frontend --yes
```

To wybiera osiem umiejętności presetu frontend. Instalator nadal konfiguruje runtime, dostawców i wspólne pliki workflowów oraz zachowuje wcześniej zainstalowane umiejętności. Własny wybór jest dostępny w instalatorze interaktywnym. Zobacz [wartości presetów](../web/docs/getting-started/installation.md#presets) i [zależności workflowów](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>Co instalator robi domyślnie poza tym</summary>

- Instaluje **bun** (wymagany). Próbuje zainstalować **uv**, którego potrzebują skille do PDF, slajdów i rynków, oraz pobiera **`oma-code`** do `~/.oma/tools/`, sprawdzając jego SHA-256. Jeśli któraś z tych czynności się nie powiedzie, kontynuuje z ostrzeżeniem.
- Wstępnie zaznacza browser MCP **Aside** w interaktywnej konfiguracji i instaluje go przez `curl -fsSL https://releases.aside.com/install.sh | bash` tylko wtedy, gdy zostawisz go zaznaczonego. Odznacz go w kroku wyboru browser MCP albo zmień później przez `oma update mcp`.
- Używa **AgentMemory** jako pamięci semantycznej, co uruchamia `bun install -g @agentmemory/agentmemory` i rejestruje go jako usługę logowania (launchd, jednostka użytkownika systemd albo zaplanowane zadanie Windows). Wybierz dostawcę `none` albo ustaw `OMA_NO_AGENTMEMORY=1`, aby to pominąć.
- Pyta, zanim podlinkuje umiejętności do folderu Hermes w katalogu domowym. W `$HOME` bez `--global` prosi o potwierdzenie.
- Bez pytania zapisuje kilka plików poza projektem: `~/.claude.json` (oznacza projekt jako zaufany workspace Claude Code), `~/.cursor/cli-config.json` (wyłącza atrybucję commitów w Cursorze), `~/.grok/config.toml` (telemetria) i `~/.gemini/antigravity-cli/` (HUD), każdy tylko dla wybranego przez ciebie dostawcy.
- Zapisuje **rezygnację z telemetrii** w ustawieniach dostawców (Claude `DISABLE_TELEMETRY=1`, co wyłącza też Claude Code Remote Control; statystyki użycia Gemini, Qwen, Codex i Grok). Ustaw `telemetry: true`, aby zachować domyślne ustawienia dostawców.
- Wyłącza **automatyczne zapisywanie pamięci Qwen Code**, dodając `memory.enableManagedAutoMemory: false`, gdy ustawienia nie ma. Jawne preferencje `true` albo `false` oraz inne ustawienia pamięci zostają zachowane.
- Dodaje do `.claude/settings.json` nieustawione opcje Claude Code, w tym `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` oraz flagi env, które wyłączają auto memory, adaptive thinking, raportowanie błędów i wbudowane instrukcje git. Wartości ustawione wcześniej zostają zachowane.
- Pozwala Claude Code uruchamiać `git add`, `ls`, `oma` i narzędzia `oma-code` **bez pytania** (`permissions.allow` w `.claude/settings.json`), a Qwen Code `ls` i `oma` (`.qwen/settings.json`). Aby znów pojawiało się pytanie, powtórz wpis w `permissions.ask`; wpis, który tylko usuniesz, wróci przy następnym `oma update`.
- Dodaje **trailer współautora**: atrybucja commitów w Claude Code zmienia się na `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, a PR-y dostają linię "Generated with oh-my-agent". Ustaw `scm.co_author.enabled: false`, aby to wyłączyć.
- Instaluje w `.githooks/` **strażnika commit-msg**, który odrzuca adresy `Co-authored-by` spoza listy. Tylko pierwsza instalacja projektu ustawia `git config --local core.hooksPath .githooks`, i tylko wtedy, gdy nic innego nie zarządza hookami. Ustaw `scm.co_author.enforce_hook: false`, aby zrezygnować.
- `oma update` aktualizuje CLI `oma` w tle (`auto_update_cli: false` albo `OMA_SKIP_VERSION_CHECK=1`, aby to zatrzymać) i pobiera odpowiadający mu `oma-code`. Jeśli CLI jest starsze niż zasoby projektu, `oma update` aktualizuje CLI i zatrzymuje się, abyś uruchomił polecenie ponownie; gdy się nie da, kończy bez zmian (`--allow-downgrade` to zmienia).
- Gdy zasoby projektu są nowsze niż CLI `oma`, `oma hook` raz na sesję informuje agenta, że hooki mogą być pomijane do czasu aktualizacji CLI, i — o ile nie ustawiono `auto_update_cli: false` — aktualizuje w tle wyłącznie CLI (najwyżej raz na sześć godzin; wynik trafia do `.agents/state/cli-self-update.json`). Hook nigdy nie uruchamia `oma update`. `OMA_SKIP_VERSION_CHECK=1` wyłącza to sprawdzanie.
- Uruchomienia nieinteraktywne (`-y`, `OMA_YES=1`, `CI=true`) używają presetu umiejętności `All`, chyba że `--preset` wybierze inny, oraz `model_preset: auto` i Pythona jako języka backendu. Nie wybierają żadnego browser MCP (i pomijają skrypt instalacyjny Aside), chyba że `mcp.devtools_browsers` już jakiś zawiera.

</details>

<details>
<summary>Presety umiejętności</summary>

| Preset | Umiejętności |
|--------|--------|
| **All** | **Wszystkie umiejętności** (zalecane) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack bez mobile i tf-infra |
| Fullstack Mobile | Fullstack bez frontend i tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Wybierasz umiejętności pojedynczo |

Spośród nazwanych presetów tylko `All` zawiera docs, security, refactor, explanation, recap, video, slide i skill-creation (możesz też wybrać je w `Custom`). W presetach Research i Content brakuje umiejętności, na których opierają się `/plan`, `/review`, `/debug`, `/architecture` i `/brainstorm`. Zobacz [Workflowy wymagające umiejętności spoza presetu](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

<a id="your-first-5-minutes"></a>
## Pierwsze 5 minut

1. **Wybierz konfigurację.** Do zadania poniżej załaduj `oma-scm` przez `bunx skills use first-fluke/oh-my-agent@oma-scm` albo użyj polecenia instalacji runtime powyżej. [Wybierz konfigurację](../web/docs/getting-started/choose-setup.md) opisuje obie ścieżki.
2. **Przy instalacji runtime sprawdź instalację:**

   ```bash
   oma doctor
   ```

   Raport pokazuje stan CLI i plików umiejętności. Liczby umiejętności odzwierciedlają obecne pliki, w tym umiejętności zachowane; mogą różnić się od wyboru bieżącego presetu. Jeśli `oma` nie zostanie znalezione, otwórz nowy terminal albo uruchom `bun install --global oh-my-agent`.
3. **Otwórz istniejące repozytorium Git i uruchom jedno zadanie tylko do odczytu.** `oma-scm` jest w każdym nazwanym presecie; przy wyborze Custom dołącz je samodzielnie.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Sprawdź wynik.** Zgłoszona gałąź i zmiany powinny zgadzać się z wyjściem Git. Załadowanie instrukcji albo dokończenie instalacji nie oznacza, że to zadanie zostało wykonane.

Do większej pracy wybierz workflow, którego przywoływane umiejętności są zainstalowane. `/oma-mode` przyjmuje cel podany zwykłym zdaniem i sam dobiera workflow; sekcja [Jak zespół współpracuje](#how-the-team-works-together) porównuje workflowy zespołu.

<a id="meet-the-team"></a>
## Poznaj zespół

Zespołem kieruje Twój własny agent. W `/work` i `/ultrawork` przekazuje każde zadanie właściwemu specjaliście, który działa jako osobny subagent. `/plan`, `/architecture` i `/docs` działają w bieżącej sesji z umiejętnością danej roli, a `/review` i `/debug` przy dużym zakresie przywołują swojego specjalistę. Gdy rola jest przypisana do CLI innego dostawcy, `oma agent spawn` uruchamia ją tam. W [Orca](https://github.com/stablyai/orca) każdy specjalista działa zamiast tego jako worker Orca, u dostawcy, dla którego skonfigurowano rolę.

| Twój specjalista | Ma przy sobie | Jak go przywołać | Co zostawia |
|---|---|---|---|
| **Product manager** (`pm-planner`) | oma-pm | `/plan` | JSON planu i tracker w `docs/plans/work/` dla pracy Medium i Complex (prośby Simple dostają bezpośrednią rekomendację) |
| **Architekt** (`architecture-reviewer`) | oma-architecture | `/architecture` | ADR lub rekomendacja w `.agents/results/architecture/` |
| **Inżynierowie backendu, frontendu, mobile, baz danych i infrastruktury** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Kod, testy i plik `result-<agent>` dla każdego zadania |
| **Recenzent QA** (`qa-reviewer`) | oma-qa | `/review` | Ustalenia uszeregowane od CRITICAL do LOW, każde z file:line i kodem poprawki |
| **Debuger** (`debug-investigator`) | oma-debug | `/debug` | Minimalna poprawka, test regresji i raport błędu w `.agents/results/bugs/` |

<details>
<summary>Pozostałe role i umiejętności bez roli</summary>

| Twój specjalista | Ma przy sobie | Jak go przywołać | Co zostawia |
|---|---|---|---|
| **Refaktoryzator** (`refactor-engineer`) | oma-refactor | faza REFINE w `/ultrawork` | Modyfikacje w małych krokach, które nie zmieniają zachowania, i plik `result-<agent>` dla każdego zadania |
| **Opiekun dokumentacji** (`docs-curator`) | oma-docs | `/docs` albo „verify docs” | `docs/generated/doc-refs.json` i poprawki dokumentacji, które zatwierdzisz |
| **Badacz** (`research-explorer`) | oma-search, oma-market, oma-scholar | prośba o research | Cytowane źródła ze wskazaniem ich pochodzenia; briefy rynkowe w `.agents/results/market/` |
| **Inżynier** (`engineer`) | umiejętności, których wymaga zmiana | `/oma-mode`, `/work` | Jedna zmiana obejmująca kilka umiejętności, np. API wraz z ekranem, i plik `result-<agent>` |
| **Sędzia** (`judge`) | — | `/oma-mode` | Werdykt dla każdego kryterium ukończenia w `.agents/results/` |

Inżynier infrastruktury (`tf-infra-engineer`) ma polecenie pytać przed każdym destrukcyjnym lub produkcyjnym `apply` albo `destroy`. Pozostałe umiejętności (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, treści i media) nie mają dedykowanej roli. Agent ładuje je sam, a dla większości z nich skill injector podpowiada właściwą na podstawie Twojego promptu.

</details>

<a id="how-the-team-works-together"></a>
## Jak zespół współpracuje

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Każdy krok przekazuje plik następnemu. `/brainstorm` zapisuje projekt, który czyta `/plan`, a `/plan` zapisuje plan, w którym każde zadanie ma agenta, zależności, kryteria akceptacji i polecenie sprawdzające. `/work` ładuje istniejący `plan-*.json` (albo tworzy go przez PM, jeśli żadnego nie ma), uruchamia inżynierów równolegle poziom po poziomie, weryfikuje zadania i prowadzi pętle przeglądu i poprawek QA. `/ultrawork` dodaje pięć faz z bramkami i odizolowanymi przeglądami, tyloma, ilu wymaga zmiana. Pomiń każdy etap, którego nie potrzebujesz; każdy etap działa też samodzielnie.

**Który workflow ma pokierować zespołem?**

| Czego chcesz | Uruchom | Jak się kończy |
|---|---|---|
| Podać cel i pozwolić oma poprowadzić pracę | `/oma-mode` | Wybiera trasę, wykonuje ją bez pytania, której użyć, i kontynuuje, aż sędzia ze świeżym kontekstem zaliczy każde kryterium ukończenia; zatrzymuje się z raportem częściowym, gdy kryteria są zablokowane, albo po 5 iteracjach |
| Tylko planu | `/plan` | Plik planu dla pracy obejmującej wiele obszarów albo bezpośrednia rekomendacja dla małej pracy |
| Funkcja obejmująca kilka obszarów albo wykonanie istniejącego pliku `/plan` | `/work` | Ładuje istniejący `plan-*.json` albo tworzy go przez PM, uruchamia inżynierów równolegle poziom po poziomie, weryfikuje checki każdego zadania (do 3 prób) i prowadzi pętle przeglądu i poprawek QA (ustalenia CRITICAL i HIGH, do 2 rund przeglądu) |
| Tej samej budowy z odizolowanymi przeglądami | `/ultrawork` | Pięć faz z bramkami (PLAN, IMPL, VERIFY, REFINE, SHIP) i do 10 przeglądów, tyle, ile wymaga zmiana, zawsze w świeżej sesji recenzenta |
| Zespołu działającego według harmonogramu | `oma schedule create qa-reviewer "review open PRs" --every 2h` | Jeden log Markdown na przebieg w `~/.oma/schedule/runs/<id>/` |

Workflow uruchamia slash command: `/work` w większości środowisk, `/skill:work` w Kimi Code i Pi. OpenCode używa `@work`, a ZCode `$work`; w Codex podaj nazwę workflowu w wiadomości ([szczegóły](./SUPPORTED_AGENTS.md#skills-and-workflows)). Zwykła prośba go nie uruchamia, ale w środowiskach z prompt hookiem i tak dostaje podpowiedź umiejętności: wielojęzyczne banki słów kluczowych dopasowują prompt i wskazują agentowi pasujące umiejętności („run a security audit” przywołuje `oma-qa`). Podpowiedź ma charakter doradczy, a słowa kluczowe w blokach kodu są ignorowane.

`/oma-mode`, `/work` i `/ultrawork` są **persystentne**, gdy wywołujesz je po nazwie, jako slash command albo zwykłym tekstem („ultrawork: add rate limiting”). Agent jest wtedy odsyłany do pracy, gdy próbuje zatrzymać się zbyt wcześnie (najwyżej 5 razy po każdej Twojej wiadomości), dopóki nie powiesz **„workflow done”** albo po prostu „stop”. Tylko te workflowy można uruchomić zwykłym zdaniem, i to wyłącznie po nazwie.

**Jeszcze nie zmierzono.** Nie wiadomo jeszcze, czy oma daje lepsze wyniki niż czysty Claude Code. [Próba na jednym prompcie](../benchmarks/README.md) pokazuje, jak działa i ile kosztuje: od $4.04 do $8.19 za każdy z czterech buildów z oma, $2.37 za jedyny build z czystym Claude Code. Tak mała liczba buildów nie pozwala ułożyć rankingu narzędzi.

<details>
<summary>Wszystkie workflowy</summary>

| Komenda | Co robi |
|---------|--------------|
| `/architecture` | Waży kompromisy projektowe i przygotowuje rekomendację, przegląd lub ADR |
| `/brainstorm` | Bada pomysły i ograniczenia, a przed planowaniem przygotowuje zatwierdzony projekt |
| `/convert` | Konwertuje PDF/HWP/Office do Markdown albo transkoduje obrazy, wideo i audio przez ffmpeg |
| `/debug` | Odtwarza błąd, naprawia jego przyczynę, pisze test regresji i szuka podobnych wzorców |
| `/deepinit` | Pisze AGENTS.md, którego potrzebuje istniejąca baza kodu; inne dokumenty na życzenie |
| `/design` | Określa zakres zadania projektowego i dostarcza ustalenia, DESIGN.md lub tokeny za pomocą oma-design |
| `/docs` | Znajduje zepsute odwołania w dokumentacji i proponuje poprawki dla dokumentów, których dotknął diff |
| `/explain` | Zamienia diff, PR, gałąź lub temat w samodzielny, interaktywny objaśniacz HTML |
| `/oma-mode` | Przyjmuje cel, wybiera trasę, wykonuje ją i kontynuuje do osiągnięcia celu albo limitu (persystentny) |
| `/plan` | Rozbija funkcjonalność na zadania z priorytetami i kontraktami API |
| `/recap` | Podsumowuje historię Twoich rozmów z AI z danego dnia lub okresu |
| `/review` | Przegląda bezpieczeństwo (OWASP Top 10), wydajność, dostępność (WCAG 2.2 AA) i jakość kodu |
| `/schedule` | Rejestruje zadanie agenta uruchamiane cyklicznie w zadanym interwale |
| `/scm` | Obsługuje gałęzie, scalenia, konflikty, worktrees i Conventional Commits |
| `/security` | Skanuje kod źródłowy, umiejętności agentów i komponenty MCP, weryfikuje ustalenia i konfiguruje bramki CI |
| `/stack-set` | Wykrywa Twój stos technologiczny i generuje dla umiejętności domenowych referencje specyficzne dla tego stosu |
| `/ultrawork` | Pięć faz (PLAN, IMPL, VERIFY, REFINE, SHIP), każdy przegląd w świeżej sesji recenzenta (persystentny) |
| `/video` | Zamienia brief w gotowy plik MP4 przez pipeline działający także bez kluczy |
| `/work` | Kanoniczny zespołowy workflow wieloagentowy: ładuje albo tworzy plan, uruchamia specjalistów równolegle, weryfikuje zadania i prowadzi przegląd QA (persystentny) |

Test ocenia detektor na oznaczonym korpusie 212 angielskich i koreańskich promptów. CI kończy się niepowodzeniem powyżej 10% false fire lub 20% missed fire. Ostatni pomiar: **0% missed-fire, 0% false-fire**. Pełna dokumentacja: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## Wszystko w zestawie

<details>
<summary><strong>Planowanie i projektowanie</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Komenda | Co robi | Zapisuje |
|---|---|---|
| `/brainstorm` | Zadaje po jednym pytaniu doprecyzowującym i proponuje 2-3 podejścia, które działają na różne sposoby, a potem przekazuje pracę do `/plan`. Nie pisze kodu | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Ocenia pracę jako Simple, Medium lub Complex; pracę Medium i Complex dzieli na zadania, każde z agentem, zależnościami, kryteriami akceptacji i poleceniem sprawdzającym, a gdy praca przekracza granicę, definiuje kontrakty API | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, kontrakty w `.agents/results/api-contracts/` w razie potrzeby |
| `/architecture` | Najpierw czyta wcześniejsze decyzje, porównuje co najmniej 2 opcje i oznacza zastąpione ADR-y jako superseded | ADR lub rekomendacja w `.agents/results/architecture/` |
| `/design` | Ustala zakres i kontekst, dobiera wytyczne projektowe do zadania, a potem dostarcza ustalenia z audytu, `DESIGN.md` lub tokeny zmapowane na istniejący system tokenów projektu | Ustalenia, `DESIGN.md`, tokeny designu |

</details>

<details>
<summary><strong>Budowa</strong>: umiejętności domenowe oraz <code>/stack-set</code>, by dopasować je do Twojego stosu</summary>

| Umiejętność | Buduje |
|---|---|
| oma-frontend | UI w React/Next.js lub Angular zgodne z Twoimi tokenami oraz zasadami i18n i dostępności |
| oma-backend | API, uwierzytelnianie i dostęp do danych w warstwach router → service → repository |
| oma-mobile | Aplikacje we Flutterze, React Native lub Swifcie |
| oma-db | Schematy, migracje, strojenie zapytań, plany wyszukiwania wektorowego/RAG |
| oma-tf-infra | Terraform dla dowolnej chmury, z wyraźnie wskazanym ryzykiem dryfu, zmian destrukcyjnych i kosztów |
| oma-dev-workflow | Zadania mise, lint/format/typecheck, commitlint, git hooks, CI/CD i releasy |
| oma-observability | OpenTelemetry, SLO, alerting i analiza incydentów |

`/stack-set` czyta Twoje manifesty i zapisuje referencje specyficzne dla stosu dla umiejętności backend, frontend i mobile. W monorepo inżynierowie frontendu, backendu i mobile zaczynają w pierwszym istniejącym typowym folderze, np. `apps/web` lub `apps/api`; każdy inny podaj przez `-w`.

</details>

<details>
<summary><strong>Przegląd, poprawki i wydanie</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refaktoryzacja, <code>/scm</code></summary>

| Komenda lub umiejętność | Co robi | Zapisuje |
|---|---|---|
| `/review` | Audyt zależności, a potem OWASP Top 10, wydajność, WCAG 2.2 AA i jakość kodu. Każde ustalenie dostaje file:line i kod poprawki | Raport w czacie i w `.agents/results/result-review-<session>.md` |
| `/security` | Skanuje Twój kod źródłowy, umiejętności agentów i serwery MCP (Cisco Skill and MCP Scanner; Deepsec lub Cloudflare `security-audit` na żądanie) i weryfikuje ustalenia. Pentesty uruchamia tylko na wyraźne żądanie i wyłącznie na platformie uruchomieniowej, którą sam dostarczasz i która została sprawdzona. Workflow wymaga, by silnik, który nie zdołał się uruchomić, był zgłaszany jako nieudany, a nie jako czysty | `.agents/results/security/<run-id>/` |
| `/debug` | Odtwarza błąd, naprawia jego przyczynę minimalną zmianą, dodaje test regresji i szuka tego samego wzorca w innych miejscach | Poprawka i test oraz raport błędu w `.agents/results/bugs/` |
| oma-refactor | Zmienia strukturę bez zmiany zachowania: najpierw testy charakteryzujące, potem małe kroki zawierające wyłącznie refaktoryzację | `.agents/results/refactor/` |
| `/scm` | Conventional Commits podzielone według logicznych zmian; gałęzie, scalenia, rebase'y i worktrees | Commity i gałęzie |

</details>

<details>
<summary><strong>Dokumentacja i wiedza</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, tłumaczenie</summary>

| Komenda lub umiejętność | Co robi | Zapisuje |
|---|---|---|
| `/deepinit` | Zapisuje to, czego kod nie mówi, aby agenci dobrze pracowali w istniejącym repo | `AGENTS.md` |
| `/docs` | Znajduje zepsute odwołania, poprawia dokumenty, których dotknął diff (stosując tylko zatwierdzone przez Ciebie poprawki), i wykrywa nieaktualne tłumaczenia | `docs/generated/doc-refs.json`, poprawione dokumenty |
| `/explain` | Zamienia PR, gałąź lub zmianę w stage'u w przewodnik HTML z quizem z 5 pytań, a temat w jednostronicowy wizualny objaśniacz | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Podsumowuje Twoje rozmowy z AI w różnych narzędziach z danego dnia lub okresu | `.agents/results/recap/<date>.md` |
| oma-translation | Tłumaczenie, które brzmi naturalnie; placeholdery, kod i klucze lokalizacji pozostają bez zmian | Przetłumaczony tekst |

</details>

<details>
<summary><strong>Research</strong>: wyszukiwanie, rynek, publikacje, pisanie akademickie</summary>

| Umiejętność | Co robi | Zapisuje |
|---|---|---|
| oma-search | Wyszukiwanie w dokumentacji, sieci i kodzie z zaznaczeniem, co zostało przeczytane, a co znane jest tylko z fragmentu | Wyniki ze wskazaniem źródeł |
| oma-market | Problemy klientów, trendy i konkurencja na podstawie sygnałów społecznościowych, ujęte w SWOT, 5 sił Portera i PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Wyszukuje publikacje, czytając zwięzły plik twierdzeń (format Knows, około 700 tokenów) zamiast pełnego PDF (około 10K tokenów) | `<paper>.knows.yaml` |
| oma-academic-writing | Pisze i audytuje prozę akademicką według rubryki | Twój plik |

</details>

<details>
<summary><strong>Treści i media</strong>: <code>/video</code>, <code>/convert</code>, slajdy, obrazy, głos</summary>

| Komenda lub umiejętność | Co tworzy | Zapisuje |
|---|---|---|
| `/video` | Shorty, materiały objaśniające lub dema jako gotowy plik MP4; dostawcy wymagający kluczy mają zamienniki bez kluczy | `.agents/results/videos/<run>/` z manifestem |
| oma-slide | Decki HTML 1920×1080 eksportowane do PDF, PNG lub PPTX | `.agents/results/slides/<session>/` |
| oma-image | Obrazy przez CLI dostawców, w których jesteś zalogowany, na życzenie obok siebie do porównania | `.agents/results/images/<run>/` |
| oma-voice | Lokalna synteza mowy i transkrypcja przez aplikację Voicebox | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP lub Office do Markdown; konwersja obrazów, wideo i audio przez ffmpeg | Obok pliku wejściowego |

Te pipeline'y zgłaszają brak źródła lub klucza dostawcy, zamiast po cichu zwracać uboższy wynik.

</details>

<details>
<summary><strong>Hooki, które działają bez proszenia</strong></summary>

| Hook | Co robi | Wyłączenie / limit |
|---|---|---|
| Start po słowie kluczowym | Uruchamia `/oma-mode`, `/work` lub `/ultrawork`, gdy zwykła prośba wymienia go po nazwie | Pytania, zdania, które tylko wspominają nazwę, wklejony tekst i bloki kodu są pomijane |
| Skill injector | Wskazuje agentowi właściwe umiejętności dla promptu | Wstrzymany, gdy aktywny jest persystentny workflow |
| Bramka Stop | Odsyła persystentny workflow do pracy, ale nie w Orca ani wtedy, gdy jego subagenci jeszcze działają; z `oma goal set --gate test` zatrzymanie jest dozwolone, gdy ten skrypt zakończy się kodem 0 w ciągu 25 s | Powiedz „workflow done”; hook przestaje też blokować po 5 blokadach bez wiadomości od Ciebie |
| Strażnik refaktoryzacji | Przy zatrzymaniu oznacza dla `refactor-engineer` edytowane pliki dłuższe niż 500 linii | Opt-in: `refactor_guard.enabled` |
| Strażnik ról | W Claude Code i Codex nie pozwala rolom, które tylko recenzują lub badają, edytować projektu, a żadnej roli edytować `.agents/` | `role_guard.enabled: false`; edycji przez powłokę nie widzi |
| Strażnik sekretów | Blokuje `git add` plików `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` i podobnych | Poprzedź to jedno polecenie `OMA_SCM_ALLOW_SECRETS=1` |
| Strażnik wyszukiwania kodu | Blokuje natywne rekurencyjne wyszukiwanie w projekcie, aby agent używał `oma-code`, Sereny lub Gortex. Polecenie wykonujące też inną pracę działa, ze wskazówką | `providers.code_intelligence_guard: off` |
| Filtr testów | Zostawia z wyjścia testów tylko błędy i podsumowania, więc zużywa się mniej tokenów | `OMA_TEST_FILTER=0` |
| Pamięć sesji | Gdy przełączasz lub wznawiasz sesję (albo po kompaktowaniu), ponownie wstrzykuje ostatnie zdarzenia aktywnej sesji oraz przywołania z AgentMemory | Dostawca pamięci `none` lub `OMA_NO_AGENTMEMORY=1` wyłącza przywoływanie; lokalny snapshot zdarzeń pozostaje |

`oma hook probe` sprawdza, czy prompt hooki oma akceptują dane wejściowe hooków każdego środowiska (nie uruchamia samego środowiska). To, które hooki podłącza każde środowisko, opisuje sekcja [Różnice między hostami](#host-differences).

</details>

<details>
<summary><strong>Równolegli agenci i sesje</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` uruchamia rolę w Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi lub Qwen Code, z `--isolation worktree` i `--fallback-vendors`. Te cele dispatchu to część integracji instalatora.
- `oma run worktrees` daje każdemu zadaniu planu własny folder. `oma run merge` pyta cię o zgodę, zatwierdza i scala ukończone zadania oraz uruchamia sprawdzenia planu na wyniku.
- Dodaj `--read-only` do przeglądu: agent nie zmienia żadnego pliku, a jego odpowiedź jest zapisywana jako raport. Claude Code, Codex, Grok i Qwen Code startują tak samo jak przy `oma agent review`, a Pi startuje bez `edit`, `write`, `bash` i `powershell`. Inne CLI wymagają jawnego `read_only_flag`; brakująca, pusta albo znana konfliktowa flaga zatrzymuje dispatch. Własne flagi deklarują wsparcie w Twoim CLI albo wrapperze. Wyłączenia narzędzi Pi nie ograniczają dowolnych narzędzi rozszerzeń ani MCP; OMA nie dodaje piaskownicy systemu operacyjnego.
- `oma state list --all-projects` i `oma state get <sid>`: sesje i każde zarejestrowane zdarzenie.
- `oma stats get` (metryki produktywności), `oma retro` (retrospektywa gita), `oma recap --window 7d` (co zrobiłeś w różnych narzędziach AI).
- `oma visualize --affected <paths>`: które umiejętności, workflowy, agenci i sprawdzenia zależą od zmienionych przez Ciebie plików `.agents/`.

</details>

<details>
<summary><strong>Code intelligence, pamięć i MCP</strong></summary>

| Slot | Domyślnie | Alternatywy |
|---|---|---|
| Dokumentacja | Context7 | — |
| Wyszukiwanie w sieci | Natywne wyszukiwanie runtime’u | Brave Search |
| Code intelligence | `oma-code` | Serena, Gortex (eksperymentalny) |
| Pamięć semantyczna | AgentMemory | Honcho (eksperymentalny), none |
| Browser MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` to własny program OMA do pytań o kod. Przeszukuje każdy plik oraz znajduje symbole, definicje, użycia i błędy w TypeScript, JavaScript, Python i Dart. Na obsługiwanych hostach agent dowiaduje się też po każdej edycji i każdym poleceniu powłoki, które błędy są nowe. Pytanie uruchamia to, czego potrzebuje, i zaraz to kończy, więc nic nie pozostaje uruchomione. Wybór dostawcy jest niezależny od środowiska uruchomieniowego agenta; możliwości zależą od dostawcy i hosta.

W 883 nowych pytaniach o kod w TypeScript, Pythonie i Darcie `oma-code 0.3.1` dało 874 poprawne odpowiedzi, Serena 869, a Gortex 677 z 853, które obsługuje. `oma-code` prowadzi w TypeScript i JavaScript. Serena prowadzi w Darcie oraz wtedy, gdy każdy rodzaj pytania waży tyle, ile częstość zapytań agentów. Łącznie we wszystkich rodzajach różnica między nimi może być dziełem przypadku. Pytania napisaliśmy sami. Wszystkie liczby i to, co nie jest w nich uczciwe: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

Agenci koordynują się przez zwykłe pliki w `.agents/state/`, bez zewnętrznej usługi. Szczegóły: [Dostawcy możliwości](./capability-providers.md).

</details>

<details>
<summary><strong>Coraz lepiej z czasem</strong></summary>

- `oma skill eval` mierzy przyrost, jaki daje umiejętność w porównaniu z baseline na odłożonych zadaniach ([przewodnik skill-eval](../web/docs/guide/skill-eval.md)).
- `oma emit` eksportuje źródło `.agents/` jako pakiet Agent Skills, pakiet Agent Plugins, marketplace pluginów Claude Code albo `AGENTS.md`.

</details>

<details>
<summary><strong>Konfiguracja i zabezpieczenia</strong></summary>

- Jeden należący do Ciebie plik `.agents/oma-config.yaml` przetrwa aktualizacje (resetuje go tylko `oma update --force`); nad nim mogą leżeć prywatne nakładki `.local.yaml`. `language` ustawia język odpowiedzi.
- Reguły projektu (backend, commit, database, debug, design i inne) ładuje się jako natywne reguły w Claude Code i Cursor, a ich indeks trafia do zarządzanego bloku `AGENTS.md` zapisywanego dla Codex, Qwen Code i Pi.
- Aktualizacje zachowują kopie zapasowe konfiguracji i migracji w `.agents/backup/`; dostarczane umiejętności i workflowy są zastępowane w miejscu, więc lokalne zmiany trzymaj poza nimi. `oma uninstall --dry-run` pokazuje, co zostałoby usunięte. `first-fluke/oma-update-action@v1` uruchamia `oma update` w CI i otwiera PR.

</details>

<details>
<summary><strong>Wszystkie skille</strong></summary>

| Skill | Co robi |
|---|---|
| **oma-academic-writing** | Pisze, redaguje i audytuje prozę akademicką |
| **oma-architecture** | Waży kompromisy architektoniczne i wyznacza granice modułów z analizą ADR/ATAM/CBAM |
| **oma-backend** | Buduje API, uwierzytelnianie i dostęp do danych w Pythonie, Node.js lub Rust |
| **oma-brainstorm** | Eksploruje pomysły razem z Tobą, zanim zaczniesz budować |
| **oma-db** | Projektuje schematy, migracje, indeksy i vector stores |
| **oma-debug** | Znajduje przyczynę błędu, naprawia go i pisze test regresji |
| **oma-design** | Buduje design systemy z tokenami, dostępnością i responsywnymi layoutami |
| **oma-dev-workflow** | Automatyzuje CI/CD, releasy i zadania w monorepo |
| **oma-docs** | Sprawdza dokumentację pod kątem zepsutych odwołań, synchronizuje ją ze zmianami w kodzie i wykrywa rozjazdy tłumaczeń |
| **oma-explanation** | Zamienia diff, PR, gałąź lub temat w samodzielny objaśniacz HTML, z quizem dla zmian w kodzie |
| **oma-frontend** | Buduje UI w React/Next.js lub Angular |
| **oma-hwp** | Odczytuje pliki HWP, HWPX, HWPML, Word, Excel i PowerPoint jako Markdown |
| **oma-image** | Generuje obrazy i warianty na podstawie referencji, zmienia jedną rzecz na obrazie oraz pozwala porównać dostawców AI obok siebie |
| **oma-market** | Bada Twój rynek na podstawie sygnałów ze społeczności i ujmuje go w ramy SWOT, 5F i PESTEL |
| **oma-mobile** | Buduje aplikacje mobilne we Flutter, React Native lub natywnym Swift |
| **oma-observability** | Kieruje pracę obserwabilności przez metryki, logi, traces, SLO i analizę incydentów |
| **oma-orchestration** | Uruchamia wiele agentów równolegle z poziomu CLI |
| **oma-pdf** | Konwertuje pliki PDF do Markdown |
| **oma-pm** | Planuje zadania, rozbija wymagania i definiuje kontrakty API |
| **oma-qa** | Przegląda zmiany pod kątem poprawności, bezpieczeństwa OWASP, wydajności i dostępności |
| **oma-recap** | Podsumowuje historię rozmów w tematyczne raporty z pracy |
| **oma-refactor** | Refaktoryzuje bez zmiany zachowania, wykorzystując wybór hotspotów, testy charakteryzujące i małe kroki zawierające wyłącznie refactor |
| **oma-scholar** | Przeszukuje literaturę akademicką i tworzy sidecary artykułów Knows z tezami, dowodami i recenzją naukową |
| **oma-scm** | Zarządza branchami, mergami, worktrees i Conventional Commits |
| **oma-search** | Kieruje każde zapytanie do najlepszego źródła i podaje, skąd pochodzi każdy wynik i czy został faktycznie przeczytany |
| **oma-security** | Skanuje kod źródłowy, umiejętności agentów i komponenty MCP oraz weryfikuje ustalenia; pentesty uruchamia tylko na platformie dostarczonej i sprawdzonej przez użytkownika |
| **oma-skill-creation** | Pisze i audytuje nowe skille OMA |
| **oma-slide** | Generuje decki prezentacji HTML i eksportuje je do PDF/PNG/PPTX |
| **oma-tf-infra** | Provisionuje wielochmurową infrastrukturę za pomocą Terraform |
| **oma-translation** | Tłumaczy tak, by tekst brzmiał, jakby napisał go native speaker |
| **oma-unslop** | Sprawdza i upraszcza teksty interfejsów i stron docelowych. |
| **oma-video** | Generuje krótkie filmy, materiały objaśniające i dema przez pipeline HyperFrames działający także bez kluczy |
| **oma-voice** | Generuje voiceover i transkrybuje audio bezpośrednio na urządzeniu |

</details>

<a id="works-with"></a>
## Działa z

Cele instalatora: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode i ZCode. Pominięte środowisko podłączysz przez `oma link <vendor>`. Środowiska różnią się dostępnymi hookami; pełna macierz jest w [Obsługiwanych agentach](./SUPPORTED_AGENTS.md).

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md) dodaje panel boczny i akcje palety poleceń (Orca 1.4.197+ z wtyczkami eksperymentalnymi).
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md) podłącza kontrole OMA przez wtyczkę Cordis. Wymaga `oma` w `PATH`.

<details>
<summary>Logo środowisk (cele instalatora oraz Amp i DeepSeek Harness)</summary>

natywne = oma zapisuje własne pliki konfiguracyjne środowiska; adapter = oma dodaje też shimy hooków lub agentów. Amp sam czyta `.agents/skills/` i nie jest celem instalatora.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>natywne + adapter</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>natywne + adapter</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>natywny SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>natywne + adapter</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>natywny dispatch</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>natywnie zgodne</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>natywnie zgodne</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>czyta .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>natywne + adapter</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>natywne hooki</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>natywne hooki + agenci</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& więcej</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Różnice między hostami: które środowiska mają wykrywanie słów kluczowych i bramkę Stop</summary>

| Środowisko | Wykrywanie słów kluczowych | Bramka Stop |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | tak | tak |
| Cursor | tak | tak (wraca jako wiadomość uzupełniająca) |
| Antigravity | tak | tak (uruchamia handlery przez bun, nie przez wrapper `oma`) |
| OpenCode, Pi | tak | best-effort (Pi wymaga buildu z `agent_settled`) |
| Kiro | tak | nie: Kiro ignoruje wyjście hooka Stop |
| CommandCode | brak prompt hooka | tak |
| GitHub Copilot | częściowo: Copilot odrzuca tekst prompt hooka | tak |
| Hermes, ZCode | brak hooków | brak hooków |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Modele per agent</summary>

`model_preset` w `.agents/oma-config.yaml` określa, którego modelu używa każda rola agenta. Wartość domyślna, `auto`, podąża za własnymi ustawieniami agenta i modelu w działającym środowisku.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` używa Claude dla architektury, QA, PM i dokumentacji, a Codex `gpt-6.1-terra` dla ról implementacyjnych, więc wymaga zarówno Claude Code, jak i Codex CLI.
- `free` kieruje ruch przez bramę FreeLLMAPI i wymaga `FREELLM_API_KEY` oraz działającego serwera.
- `kiro` nie występuje w menu instalatora; ustaw go w pliku konfiguracyjnym.
- `oma doctor --profile` wypisuje rozwiązany model dla każdej roli.
- Pełny przewodnik: [Modele per agent](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>Czy potrzebuję wszystkich umiejętności?</strong></summary>

Nie. Zobacz [Presety umiejętności](#install); `All` to bezpieczny wybór domyślny.

</details>

<details>
<summary><strong>Skąd mam wiedzieć, że to działa?</strong></summary>

`oma doctor` pokazuje zainstalowane umiejętności i ostrzega, gdy hooki nie mogą znaleźć `oma`. W trakcie persystentnego workflowu `oma state list` pokazuje aktywną sesję, a `oma state get <sid>` jej zdarzenia bramek. Ostrzega też, gdy CLI jest starsze niż zasoby projektu.

</details>

<details>
<summary><strong>Czy to zużywa więcej tokenów?</strong></summary>

Zwykle tak. Umiejętności ładują się tylko wtedy, gdy zadanie ich potrzebuje, ale workflowy wieloagentowe i przeglądy w świeżym kontekście kosztują więcej. W [próbie na jednym prompcie](../benchmarks/README.md) build z oma kosztował od 1.7x do 3.5x tyle co czysty Claude Code.

</details>

<details>
<summary><strong>Hook Stop ciągle blokuje. Jak z tego wyjść?</strong></summary>

Wyślij „stop”, „cancel” albo „workflow done” jako całą wiadomość (działają też inne obsługiwane języki) lub usuń `.agents/state/<workflow>-state-<sid>.json`. Jeśli nie zrobisz żadnej z tych rzeczy, hook sam przestanie blokować po 5 blokadach bez wiadomości od Ciebie i zapisze workflow jako nieudany.

</details>

<details>
<summary><strong>Jak zaktualizować lub odinstalować?</strong></summary>

`oma update` odświeża umiejętności, workflowy i hooki, zachowując Twoją konfigurację (`--with-new-skills` dodaje umiejętności nowe w danym wydaniu; `oma update mcp` pozwala ponownie wybrać browser MCP). `oma uninstall --dry-run` pokazuje, co zostałoby usunięte; `oma uninstall` usuwa to, zachowując `oma-config.yaml`, `mcp.json` i umiejętności, które napisałeś sam. Więcej rozwiązań: [Troubleshooting](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>Co oh-my-agent pozostawia modelowi?</strong></summary>

Planowanie i wybór kolejnego kroku należą do modelu Twojego agenta; oma nie ma stałego grafu workflowów. Co oma wymusza poza modelem: zabezpieczenia narzędzi (strażnicy sekretów i wyszukiwania), budżety, limity ponowień i zatrzymania, dziennik zdarzeń oraz, gdy ustawisz bramkę, zatrzymanie, które czeka, aż Twoje własne sprawdzenia przejdą.

</details>

## Dowiedz się więcej

- **[Strona dokumentacji](https://first-fluke.github.io/oh-my-agent/)**: przewodniki, samouczki i dokumentacja CLI. Zacznij od [Szybkiego startu](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) i [Instalacji](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Dlaczego oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: kiedy go wybrać i jakie są kompromisy
- **[Raport z benchmarku](../benchmarks/README.md)**: próbne buildy z oma, czystym Claude Code, superpowers, ECC i oh-my-claudecode na jednym prompcie, z metodą, wynikami, zrzutami ekranu i zastrzeżeniami
- **[Obsługiwani agenci](./SUPPORTED_AGENTS.md)**: macierz wsparcia dla różnych środowisk
- **[Szczegółowa dokumentacja](./AGENTS_SPEC.md)**: specyfikacja techniczna i architektura
- **[Dostawcy możliwości](./capability-providers.md)**: `oma-code`, Serena oraz eksperymentalna konfiguracja, routing i ograniczenia Gortex i Honcho

> Dodaj projekt do ulubionych na GitHubie.
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Szablon startowy: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## Bibliografia

<details>
<summary>Badania, na których opiera się projekt (6 prac)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## Licencja

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
