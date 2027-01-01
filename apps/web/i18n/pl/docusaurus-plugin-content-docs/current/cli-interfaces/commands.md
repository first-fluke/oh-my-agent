---
title: "Polecenia CLI"
description: Kompletna referencja wszystkich poleceń CLI oh-my-agent — składnia, opcje i przykłady uporządkowane według kategorii.
---

# Polecenia CLI

Po instalacji globalnej (`bun install --global oh-my-agent`) używaj `oma` lub `oh-my-agent`. Aby uruchomić narzędzie jednorazowo bez instalacji, użyj `npx oh-my-agent`.

Zmienną środowiskową `OH_MY_AG_OUTPUT_FORMAT` można ustawić na `json`, aby JSON był domyślnym wyjściem w poleceniach korzystających ze wspólnych opcji `--json` / `--output`. Jawne `--output text` nadal ma pierwszeństwo.

Jeśli polecenie kończy się błędem `Unknown command`, `Unexpected argument` lub `Removed option`, zajrzyj do sekcji [Usunięte formy zapisu](#aliases) na tej stronie; problemy z instalacją, hookami i działaniem opisuje [Rozwiązywanie problemów](../guide/troubleshooting.md).

## Zacznij od zadania {#start-with-a-task}

Wybierz najmniejsze polecenie, które odpowiada na Twoje pytanie. Każde z poniższych poleceń wypisuje ścieżkę lub raport, który możesz sprawdzić przed przejściem dalej.

| Zadanie | Zacznij tutaj | Oczekiwany wynik |
|:-----|:-----------|:----------------|
| Instalacja lub naprawa projektu | `oma install` następnie `oma doctor` | Zainstalowane zasoby i raport zdrowia; użyj `oma doctor --profile`, gdy chodzi o wybór modelu. |
| Znalezienie polecenia lub opcji agenta | `oma describe` lub `oma describe "image generate"` | JSON opisujący argumenty, opcje i zagnieżdżone polecenia. |
| Generowanie obrazu | `oma image generate "<prompt>" --output json` | Ścieżki obrazów i manifest w `.agents/results/images/`. |
| Planowanie lub renderowanie wideo | `oma video generate "<brief>" --dry-run` | Katalog uruchomienia z artefaktami planowania; compose i render uruchamiaj dopiero po utworzeniu kompozycji. |
| Generowanie mowy lub transkrypcja audio | `oma voice say "<text>" --profile <name>` lub `oma voice transcribe <file>` | Plik WAV lub transkrypt Markdown, każdy z manifestem, w `.agents/results/voice/`. |
| Utworzenie interaktywnego objaśnienia kodu | `/explain` | Zweryfikowany, samowystarczalny artefakt HTML w `.agents/results/explain/`. |
| Sprawdzenie objaśnienia HTML | `oma explain validate <file>` | Deterministyczna kontrola samodzielnego pliku HTML. |
| Badanie sygnałów społeczności | `oma market detect-trap "<topic>"` | Wynik preflight; kontynuuj przez `oma market resolve --output json` i uruchomienie upstream dopiero po pomyślnym przejściu. |
| Konwersja lub inspekcja artykułu | `oma scholar search "<query>"` | Wyniki wyszukiwania z Knows, OpenAlex lub Semantic Scholar; pobierz sidecar przez `oma scholar get`. |
| Utworzenie prezentacji | `oma slide create --output-dir <dir>` | Katalog roboczy, który można wypełnić, zweryfikować, zbundlować i wyeksportować. |
| Przegląd rozbieżności dokumentacji | `oma docs verify --json` | Ustrukturyzowany raport uszkodzonych odwołań i odtworzony indeks referencji. |
| Zaplanowanie cyklicznego agenta | `oma schedule create backend "<task>" --every 2h --dry-run` | Rozpoznane wyrażenie cron; nic nie zostanie zarejestrowane, dopóki nie uruchomisz polecenia ponownie bez `--dry-run`. |
| Sprawdzenie jakości umiejętności | `oma skill lint` lub `oma skill audit` | Raporty offline; przed każdym poleceniem wywołującym modele zajrzyj do sekcji [Wybór polecenia dla umiejętności](#choosing-a-skill-command). |

Poniższe kanoniczne nazwy pochodzą z `oma describe`. Akceptowane są wyłącznie te ścieżki rozdzielone spacjami: starsze formy, takie jak `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, formy z dwukropkiem, takie jak `agent:spawn`, oraz krótkie nazwy `viz`, `s` i `img` kończą się błędem `Unknown command` lub `Unexpected argument`. Zobacz [Aliasy i usunięte formy zapisu](#aliases).

## Bieżąca lista poleceń {#current-command-surface}

Użyj `--help` danej rodziny albo `oma describe <path>`, aby poznać dokładną składnię argumentów; [Opcje CLI](./options.md) zawierają kompletną macierz flag rejestru.

| Rodzina | Zarejestrowane ścieżki |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

Inne procesy OMA wywołują kilka wewnętrznych punktów wejścia (`hook script`, `hook cli-update`, `schedule inspect`). Nadal działają, ale pomoc i `oma describe` je ukrywają; nie musisz uruchamiać ich ręcznie.

Gdy polecenie przekazuje pozostałe argumenty innemu narzędziu, rejestr celowo pozostawia jego opcje otwarte. Dotyczy to `market run` i `profile run`; przed operacją zmieniającą dane lub korzystającą z sieci przeczytaj pomoc rozpoznanego narzędzia nadrzędnego.

---

## Konfiguracja i instalacja {#setup--installation}

### install

`oma` bez argumentów uruchamia interaktywny instalator runtime'u. `oma install` jest jawną formą i przyjmuje preset umiejętności oraz opcje wyboru dostawców. Do tymczasowego załadowania instrukcji na jedno zadanie użyj strony [Wybierz konfigurację](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Opcja | Akceptowane wartości |
|:-------|:----------------|
| `--preset <name>` | Preset instalacyjny dla roli (`all`, `engineer`, `researcher` albo `marketing`) lub starszy preset samych umiejętności (`frontend`, `research`, `fullstack` oraz pozostałe [nazwane presety umiejętności](../getting-started/installation.md#presets)). Indywidualny wybór Custom korzysta z menu interaktywnego. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origin API Honcho (domyślnie dla nowego połączenia: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID workspace Honcho (domyślnie dla nowego połączenia: `oma`) |

Pominięte `--web-search`, `--code-intelligence` i `--semantic-memory` zachowują zapisany wybór dostawcy. `--honcho-url` i `--honcho-workspace` konfigurują nowe połączenie Honcho, gdy wybrano tego dostawcę. Główna flaga `-y, --yes` pomija pytania i używa wartości domyślnych; `--global` kieruje instalację do `$OMA_HOME/.agents/` (domyślnie `~/.oma/.agents/`). Instalacja projektowa pozostaje w `<cwd>/.agents/` nawet wtedy, gdy ustawiono `OMA_HOME`.

`--preset` ma pierwszeństwo przed interaktywnym pytaniem o preset oraz nieinteraktywnym domyślnym `all`. Nieznane nazwy, puste wartości i `custom` są odrzucane przed instalacją. Pakiet roli wstępnie ustawia listę umiejętności, wybór serwera MCP przeglądarki DevTools oraz dostawcę inteligencji kodu i jest zapisywany na najwyższym poziomie jako `preset:` w `.agents/oma-config.yaml`; każdą wstępnie ustawioną wartość można nadal zmienić w jej własnym pytaniu. Starsza nazwa obejmująca same umiejętności wybiera tylko treść umiejętności. Żadna z tych warstw nie filtruje plików współdzielonych, definicji workflowów i agentów ani hooków, i obie zachowują inne zainstalowane umiejętności. [Workflowy wymagające umiejętności spoza presetu](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) mogą więc różnić się od wybranego zestawu.

**Co robi:**
1. Uruchamia migracje, które nie wymagają wyboru dostawcy.
2. W trybie interaktywnym wykrywa inne narzędzia agentów i pyta, czy je odinstalować (domyślnie: zachowaj). Instalacje z `--yes`, `OMA_YES` i CI zachowują je; `oma update` nie proponuje usunięcia.
3. Używa `--preset`, gdy go podano; w przeciwnym razie w trybie interaktywnym najpierw pyta o preset instalacyjny (jego wstępne umiejętności można dopasować lub zastąpić przez wybór Custom) i przy nieinteraktywnej reinstalacji ponownie wykorzystuje zapisany `preset:`. Świeża konfiguracja nieinteraktywna bez `--preset` instaluje wszystkie umiejętności.
4. Jeśli wybrano backend, pyta o wariant języka (Python, Node.js, Rust, Other).
5. Pyta, które narzędzia CLI skonfigurować.
6. Pobiera najnowszy tarball z rejestru.
7. Instaluje współdzielone zasoby, workflowy, konfiguracje i wybrane umiejętności.
8. Instaluje adaptacje dostawców dla wybranych dostawców. Zmiany na poziomie projektu i HOME opisuje [to, co instalator robi domyślnie poza tym](../getting-started/installation.md#what-the-installer-also-does-by-default).
9. Tworzy dowiązania symboliczne CLI.
10. Oferuje zalecaną **globalną** konfigurację git (jawne potwierdzenie):
    - `rerere.enabled=true` — ponowne używanie rozwiązań konfliktów merge wielu agentów
    - `init.defaultBranch=main` — spójna domyślna gałąź dla nowych repozytoriów
    - Całkowicie pomijana przy `--yes` / CI (zamiast tego wypisywane są wskazówki ręcznej naprawy)
11. Oferuje konfigurację MCP tam, gdzie ma to zastosowanie.
12. Prosi o dodanie gwiazdki GitHub, jeśli `gh` jest uwierzytelnione.

Końcowe podsumowanie wymienia wybrane umiejętności i sprawdza wskazane manifesty umiejętności na podstawie faktycznie obecnych plików, w tym zachowanych umiejętności i gałęzi warunkowych. Zgłasza brakujące albo nieczytelne odwołania umiejętności w workflowach i agentach oraz wskazuje polecenie doctor dla tego korzenia instalacji. To statyczne pokrycie manifestów; zawartość zasobów, narzędzia, dostawcy i wykonanie nie są weryfikowane.

**Przykład:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Kontrola instalacji CLI, konfiguracji MCP i statusu umiejętności.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście w formacie JSON. Polecenie kończy się kodem `1`, gdy licznik `issues` w raporcie jest większy od zera. |
| `--output <format>` | Format wyjścia (`text` lub `json`) |
| `--profile` | Wyświetla macierz zdrowia profilu: rozpoznany slug modelu, CLI i status uwierzytelnienia dla każdego agenta z aktywnego `model_preset` oraz nadpisań `agents:`. Zobacz [Modele per agent](../guide/per-agent-models.md). |

**Co sprawdza:**
- Instalacje CLI: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` i `pi` (wersja i ścieżka). Brakujące CLI liczy się jako problem tylko wtedy, gdy wymienia je `vendors:` w `oma-config.yaml`.
- Status uwierzytelnienia każdego CLI.
- Konfigurację MCP każdego zainstalowanego CLI: pierwszy plik czytany przez hosta, który wskazuje serwer, najpierw projektu, potem użytkownika.
- Zainstalowane umiejętności: które są obecne i jaki mają status.
- Katalog pamięci: obecność `.agents/state/memories/` i liczba plików (starsze projekty używają starszej ścieżki `.serena/memories/`).
- Znaczniki podwójnej instalacji (projektowa i globalna) oraz powiązane ostrzeżenia.
- Zalecaną **globalną** konfigurację git (`gitRecommended` w JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Każda niezgodność zwiększa łączną liczbę problemów (`issues` w JSON)
- Plik kontekstu dostawcy projektu (blok OMA w `AGENTS.md`, gdy zainstalowano Codex, Qwen lub Claude Code ≥ 2.1.277).
- Zdrowie AgentMemory, stanu i hooków, języki, dla których odpowiada `oma-code`, oraz powiązane liczniki problemów.
- Umiejętności i workflowy dostawców wymienionych w `vendors` (`hostSkills` w JSON): czego brakuje w folderze, który czyta dany dostawca. Dla większości jest to `.agents/skills`, a dla Claude Code, Hermes i Kiro własny folder. Każdy folder z brakami wlicza się do łącznej liczby problemów, a `oma link` go uzupełnia.
- Stare wpisy w folderach dostawców: dowiązania i pliki, które zapisało oma, dla dostawcy wybranego lub nie. Wpisy, których workflow lub umiejętność nie istnieje już w `.agents/` (`danglingWrappers` w JSON), otwierają brakujący plik i każdy wlicza się do łącznej liczby problemów. Wpisy, które pokazują umiejętność lub workflow po raz drugi (`secondEntries` w JSON), są tylko informacją. `oma link` usuwa jedne i drugie.
- Dowiązania, które Git zapisał jako pliki tekstowe (`linkTexts` w JSON), jak dzieje się w Windows bez trybu dewelopera: dostawca niczego tam nie znajduje, a OMA zostawia plik bez zmian. Raport podaje je razem z poleceniami, które pomagają; zobacz [Rozwiązywanie problemów](../guide/troubleshooting.md#find-your-error). Wszystkie razem liczą się jako jeden problem.
- Wycofane umiejętności (`retiredSkills` w JSON): umiejętności zainstalowane przez oma, których to wydanie już nie dostarcza. Są zachowywane, bo na dysku nie widać, czy zostały przez ciebie zmienione, a raport wypisuje polecenie usuwające każdą z nich. To informacja, nie jest liczona jako problem.
- Skille wymienione dwa razy (`pluginDuplicates` w JSON): plugin oh-my-agent w Claude Code lub Codex jest włączony, a `oma install` dał te same skille projektowi albo tobie. Raport podaje nazwy skilli i sposób wyłączenia pluginu w tym projekcie. Nic nie jest wyłączane i nie liczy się to jako problem.
- Raporty w Codex (`codexReports` w JSON): projekt używa Codex, ale konfiguracja Codex użytkownika utrzymuje `.agents/results` i `.agents/state` w trybie tylko do odczytu. Raport podaje stronę z ustawieniem, [Uprawnienia Codex](../guide/codex-permissions.md). Nie liczy się to jako problem.

**Automatyczna naprawa:** Jeśli wykryto brakujące umiejętności, `doctor` oferuje ich interaktywną instalację. Jeśli zalecana konfiguracja git jest nieobecna lub błędna, oferuje te same globalne poprawki wymagające zgody co install/update. Bez terminala albo przy `CI=true` lub `OMA_YES=1` o nic nie pyta i zgłasza te problemy wraz z poleceniem, które naprawia każdy z nich.

**Przykłady:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Aktualizuje umiejętności do najnowszej wersji z rejestru.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `-f, --force` | Nadpisuje konfiguracyjne pliki użytkownika (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Instaluje umiejętności nowe w tym wydaniu; bez tej flagi decyduje zapisany preset instalacyjny (`all` zachowuje nowe umiejętności, wyselekcjonowane pakiety ról nie), w przeciwnym razie odświeża tylko już zainstalowane. |
| `--ci` | Uruchamia nieinteraktywny tryb CI (pomija pytania, zwykłe wyjście tekstowe) |
| `-y, --yes` | Pomija pytania. Zakres dostawców się nie zmienia: aktualizowane są tylko istniejące katalogi dostawców, chyba że podano `--all` lub `--vendor`. |
| `--allow-downgrade` | Zastępuje nowsze zainstalowane zasoby wydaniem tego starszego CLI. Bez tej flagi `oma update` najpierw aktualizuje CLI i zatrzymuje się albo kończy z błędem i poleceniem do wykonania, nie zapisując zasobów (w trybie interaktywnym może zamiast tego poprosić o potwierdzenie). |
| `--all` | Tworzy lub aktualizuje wszystkich obsługiwanych dostawców zakresu projektu. |
| `--vendor <vendors>` | Tworzy lub aktualizuje wskazanych dostawców. Przyjmuje listę rozdzielaną przecinkami, np. `claude,qwen`. |
| `--preset <name>` | Preset instalacyjny do ponownego zastosowania i zapisania (`all`, `engineer`, `researcher` albo `marketing`). Bez tej flagi zapisany `preset:` decyduje o polityce wobec nowych umiejętności. Akceptowany również jako `oma update mcp --preset <name>`, gdzie ponownie stosuje domyślny wybór przeglądarki dla pakietu. |

**Co robi:**
1. Przyjmuje wersję uruchomionego CLI jako wydanie do zainstalowania (`bunx oh-my-agent@25.9.0 update` instaluje 25.9.0).
2. Porównuje ją z lokalną wersją w `.agents/skills/_version.json`.
3. Jeśli wersja jest aktualna, kończy działanie.
4. Pobiera zasób `agent-skills.tar.gz` tego wydania i sprawdza jego sumę kontrolną przed rozpakowaniem. Wydanie bez tego zasobu zatrzymuje uruchomienie.
5. Zachowuje pliki dostosowane przez użytkownika (chyba że podano `--force`).
6. Kopiuje nowe pliki do `.agents/`.
7. Przywraca zachowane pliki.
8. Aktualizuje adaptacje dostawców i odświeża dowiązania symboliczne. Domyślnie dotyka tylko katalogów dostawców, które już istnieją w projekcie. Ten sam krok usuwa wrappery oma, których workflow lub umiejętność nie istnieje już w `.agents/`, w każdym katalogu dostawcy, także u dostawców niewybranych i w wycofanym katalogu `.gemini/`. To czyszczenie działa również wtedy, gdy instalacja jest już aktualna.
9. Oferuje zalecaną **globalną** konfigurację git (taką samą, jak przy install: `rerere.enabled`, `init.defaultBranch`). Pomijana przy `--yes` / `--ci` oraz bez terminala.

**Przykłady:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` ma własne opcje `--yes`, `--ci`, `--all`, `--vendor <vendors>` i `--preset <name>`. Wybiera obsługiwane serwery MCP przeglądarki (Aside, Chrome DevTools lub Firefox DevTools) albo ego lite CLI dla wybranych dostawców zakresu projektu. Polecenie synchronizuje też wpis MCP dla `providers.code_intelligence`.

### uninstall

Wyświetla podgląd lub usuwa pliki należące do OMA z wybranego katalogu instalacji:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` wyświetla pliki do usunięcia bez ich zmieniania. `--yes` pomija pytanie o potwierdzenie. Polecenie zachowuje `oma-config.yaml`, `mcp.json` oraz napisane przez Ciebie umiejętności, agentów, workflowy i reguły.

W katalogach hosta usuwa hooki, wtyczki, wygenerowanych agentów i reguły OMA, wpisy MCP uruchamiające `oma` oraz blok OMA w `AGENTS.md`. Twoje własne wpisy w tych samych plikach pozostają na miejscu; podgląd oznacza takie pliki znakiem `~`. Inne ustawienia dodane przez OMA, takie jak uprawnienia, `env`, serwery MCP przeglądarki, wiersze w `.gitignore` i `.githooks/`, również pozostają.

Usługa AgentMemory, `oma-code` oraz timery skonfigurowane przez starsze wersje dla Sereny obsługują każdy projekt na maszynie, więc usuwa je wyłącznie `oma uninstall --global`.

Jeśli podgląd obejmuje potrzebny Ci plik, przerwij i zachowaj wynik dry-run do przeglądu.

### link

Regeneruje pliki właściwe dla dostawców z jedynego źródła prawdy `.agents/`, bez ponownej instalacji.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` pokazuje, co zostałoby zapisane, bez zmieniania plików.

**Przykłady:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Bez `--global` link kieruje do `<cwd>/.agents/`, a z nim do `~/.oma/.agents/` (lub `$OMA_HOME/.agents/`). `OMA_HOME` nie zmienia celu projektowego. Zobacz [Instalacja globalna](../guide/global-install.md).

**Co robi:**
1. Ponownie buduje pliki agentów właściwe dla dostawcy z `.agents/agents/`
2. Odświeża hooki i ustawienia lokalne wybranych dostawców
3. Regeneruje blok integracji `AGENTS.md` dla każdego skonfigurowanego dostawcy, w tym Claude Code. `CLAUDE.md` i `GEMINI.md` nigdy nie są tworzone ani nie otrzymują bloku OMA. Claude Code ≥ 2.1.277 odczytuje `AGENTS.md` natywnie, ale ignoruje go za każdym razem, gdy istnieje `CLAUDE.md`, więc gdy obecny jest należący do użytkownika `CLAUDE.md`, link dopisuje pojedynczą linię importu `@AGENTS.md`; `oma update` usuwa też starszy blok OMA z `CLAUDE.md`, gdy wykryje tę wersję lub gdy `vendors` nie zawiera `claude`
4. Dowiązuje każdy workflow w `.agents/skills`, folderze, który czyta większość dostawców. Claude Code, Hermes i Kiro go nie czytają, dlatego polecenie umieszcza dowiązania do umiejętności i workflowów w ich własnym folderze i tworzy go, gdy go brakuje. Folder Hermes znajduje się w Twoim HOME i powstaje tylko wtedy, gdy Hermes jest wymieniony w `vendors`.
5. Usuwa stare wpisy oma z każdego katalogu dostawcy, nie tylko u linkowanych dostawców: dowiązania i wygenerowane pliki, których workflow lub umiejętność już nie istnieje, a gdy dostawca sam czyta `.agents/skills`, wszystkie. Plik, który został przez ciebie napisany lub zmieniony, zostaje. Jeśli nadal prowadzi do workflow, którego już nie ma, komunikat podaje jego nazwę. `--dry-run` wypisuje, co zostałoby usunięte
6. Zapisuje każdy serwer z adresem (`url`) z `.agents/mcp.json` w pliku MCP każdego vendora, w postaci, której ten vendor oczekuje, i podaje, gdzie się do niego zalogować. Vendor zachowuje serwer, który ma już pod tą nazwą; Cursor i Antigravity podążają za wspólnym plikiem. Serwer skopiowany przez OMA do Claude Code, Cursor lub Antigravity jest usuwany, gdy znika ze wspólnego pliku, chyba że zmieniłeś jego wpis. Serwer, którego nagłówki lub adres zawierają klucz albo odwołanie, nie trafia do żadnego kolejnego vendora; link wymienia vendorów, którym go brakuje

Użyj tego po edycji `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` lub definicji hooków.

**Zachowanie modeli:**
- Natywny dispatch tego samego dostawcy używa modelu z wygenerowanego pliku agenta dostawcy.
- Zewnętrzny dispatch awaryjny używa `default_model` każdego dostawcy z `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Zachowanie dispatchu:**
- Jeśli docelowy dostawca odpowiada bieżącemu runtime i runtime obsługuje natywne agenty ról, OMA używa natywnego dispatchu.
- W przeciwnym razie OMA przechodzi do `oma agent spawn`.

### Ponowna konfiguracja istniejącej instalacji {#setup-workflow}

Nie ma workflow `/setup`. Aby zmienić zainstalowany projekt, uruchom ponownie `oma install` albo użyj `oma update mcp`, aby wybrać serwery MCP przeglądarki. Wybór modelu dla każdego agenta sprawdzisz przez `oma doctor --profile`; przypięcia modeli per agent znajdują się w sekcji `agents:` pliku `.agents/oma-config.yaml` ([Modele per agent](../guide/per-agent-models.md)).

---

## Monitoring i metryki {#monitoring--metrics}

### stats

Wyświetla metryki produktywności.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Śledzone metryki:**
- Liczba sesji
- Użyte umiejętności (z częstotliwością)
- Ukończone zadania
- Łączny czas sesji
- Zmienione pliki, dodane i usunięte wiersze
- Znacznik czasu ostatniej aktualizacji

**Telemetria kosztów** (agregowana ze wszystkich plików `session-cost-*.md` w `.agents/state/memories/`):
- Zapisane tokeny, z rozróżnieniem rzeczywistego natywnego zużycia i szacunków na podstawie długości promptu
- Łączna liczba uruchomień
- Zarezerwowane uruchomienia i przebiegi z częściowym pokryciem natywnego zużycia
- Szacunkowa kwota USD według tabeli stawek dla dostawcy; ten szacunek jest osobny od rzeczywistej liczby tokenów
- Rozbicie według dostawcy (tokeny · uruchomienia · USD)

Szacunek USD nie jest kwotą zgodną z rozliczeniem. Skonfiguruj `session.quota_cap` w `.agents/oma-config.yaml`, aby zablokować następne uruchomienie, gdy zapisane zużycie tokenów albo liczba uruchomień osiągnie limit. Brak natywnego zużycia zachowuje jawny szacunek, a działające procesy potomne nie są przerywane. Zobacz [limity kwot sesji](../guide/configuration-reference.md#session-quota-caps).

Metryki są przechowywane w `.agents/state/metrics.json`; gdy istnieje, odczytywany jest starszy `.serena/metrics.json`. Dane pochodzą ze statystyk git i plików pamięci.

**Przykłady:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Tworzy podsumowanie historii rozmów narzędzi AI z sesji Claude, Codex, Antigravity, Qwen, Cursor i Grok.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--window <period>` | Okno czasowe: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Konkretna data (`YYYY-MM-DD`); ma pierwszeństwo przed `--window` | |
| `--since <date>` | Pierwszy dzień okresu (`YYYY-MM-DD`); nie łączy się z `--window` ani `--date` | |
| `--until <date>` | Ostatni dzień okresu, włącznie (`YYYY-MM-DD`); wymaga `--since` | dzisiaj |
| `--tool <tools>` | Filtr rozdzielany przecinkami: `grok,claude,codex,qwen,cursor,antigravity` | wszystkie |
| `--top <n>` | Pokazuje N najważniejszych projektów/tematów | |
| `--sort <metric>` | Sortuje według `count` lub `duration` | `count` |
| `--mermaid` | Wyjście jako wykres Gantta Mermaid | |
| `--graph` | Otwiera interaktywny graf w przeglądarce | |
| `--json` / `--output <format>` | Wyjście maszynowe | `text` |

**Przykłady:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Ostatnie 7 dni
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Retrospektywa inżynierska z metrykami i trendami.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Argumenty:**

| Argument | Opis | Domyślnie |
|:---------|:-----------|:--------|
| `window` | Okno czasowe `<n>h`, `<n>d` lub `<n>w` (na przykład `24h`, `7d`, `2w`). Miesiące nie są akceptowane; użyj `30d`. | Ostatnie 7 dni |

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |
| `--compare` | Porównuje bieżące okno z wcześniejszym oknem o tej samej długości |

**Co wyświetla:**
- Podsumowanie gotowe do publikacji (metryki w jednym wierszu)
- Tabelę podsumowania (commity, zmienione pliki, dodane/usunięte wiersze, kontrybutorzy)
- Trendy względem ostatniej retrospektywy (jeśli istnieje poprzedni snapshot)
- Ranking kontrybutorów
- Rozkład czasu commitów (histogram godzinowy)
- Sesje pracy
- Rozbicie typów commitów (feat, fix, chore itd.)
- Hotspoty (najczęściej zmieniane pliki)

W klonie częściowym (`git clone --filter=blob:none`) liczby wierszy są pomijane (`null` w JSON), ponieważ Git musiałby w tym celu pobrać stare zawartości plików.

**Przykłady:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## Globalny katalog domowy, sesje i profile lokalne {#global-home-sessions-and-local-profiles}

### home migrate

Kopiuje należące do OMA globalne definicje i metadane runtime do ujednoliconego katalogu domowego:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` wybiera globalny katalog główny przechowywania, domyślnie `~/.oma`. Definicje
używają jego `.agents/`; harmonogramy używają `schedule/`; indeks nazw kluczy vault
używa `state/`. Przechowywanie profili używa `u/`, chyba że `OMA_STATE_HOME` jawnie wskazuje
inny katalog główny profili.

Migracja zachowuje oryginalną zawartość, pomija identyczne kopie, scala nazwy kluczy
vault i raportuje konflikty w miejscu docelowym lub dane w użyciu. Zweryfikowane katalogi
umiejętności należące do OMA mogą zostać zarchiwizowane w `$OMA_HOME/backup/legacy-global-skills/`,
zanim ich stare ścieżki wykrywania staną się zarządzanymi dowiązaniami do zmigrowanych kopii.
Umiejętności użytkownika i obce dowiązania pozostają na miejscu. Migracja nie przenosi
uwierzytelnienia dostawców, sekretów OS Keychain ani danych pamięci zewnętrznej. Globalne
install/update uruchamiają tę migrację automatycznie. Rejestracja zadań systemowych jest osobna:
po migracji uruchom `oma schedule sync`, jeśli istnieją harmonogramy.

### state list

Wyświetla sesje workflow OMA bieżącego projektu. Jawne globalne wyszukiwanie
wyświetla sesje ze wszystkich projektów w wybranym profilu lokalnym:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` działa tylko do odczytu. Nie można go łączyć z aktywacją sesji ani
konserwacją. Zwykłe odczyty i zapisy sesji zachowują zakres projektu.
Starsze sesje z innych repozytoriów muszą najpierw zostać zmigrowane do pamięci domowej, zanim
pojawią się na zbiorczej liście.

### profile

Zarządza lokalnymi profilami przechowywania w `~/.oma/u/<slot>/`. Sloty to
nieujemne liczby dziesiętne; są niezależne od presetów modeli i
kont logowania dostawców.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` wypisuje aktywację powłoki; jej ewaluacja ustawia `OMA_PROFILE` w
bieżącej powłoce. Samo uruchomienie nie modyfikuje powłoki nadrzędnej, nie zmienia
już działających aplikacji ani nie zapisuje osobnego domyślnego ustawienia tylko dla CLI. Polecenia CLI
i hooki dostawców uruchomione z aktywowanej powłoki dziedziczą ten sam profil.
Domyślny jest profil `0`; przechowywanie podąża za `OMA_HOME` (domyślnie `~/.oma`). Jawne `OMA_STATE_HOME` nadpisuje wyłącznie przechowywanie profili.
`profile run <slot> -- <command> [args...]` wybiera profil tylko dla tego
polecenia i jego procesów potomnych. Separator zachowuje opcje potomnego polecenia, takie jak `--help`
i `--json`, przy tym poleceniu.

---

## Zarządzanie agentami {#agent-management}

### agent spawn

Uruchamia proces subagenta.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Argumenty:**

| Argument | Wymagane | Opis |
|:---------|:---------|:-----------|
| `agent-id` | Tak | Typ agenta. Jedna z wartości: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Tak | Opis zadania. Tekst inline lub ścieżka do pliku. |
| `session-id` | Tak | Identyfikator sesji, na przykład `20260324-143000` albo `sid` przebiegu workflowu |

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--vendor <vendor>` | Nadpisanie dostawcy CLI: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Katalog roboczy agenta. Jeśli opcję pominięto lub podano `.`, pierwszy istniejący typowy folder tej roli, np. `apps/web`, a jeśli go nie ma, bieżący katalog. |
| `--resumed-from <run-id>` | Łączy ponowną próbę z identyfikatorem poprzedniego uruchomienia. |
| `--task-id <id>` | Identyfikator zadania z planu sesji. Domyślnie identyfikator agenta. |
| `--isolation <mode>` | Izolacja pojedynczego uruchomienia. Obecnie obsługuje `worktree`: tworzy świeży git worktree w `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` na gałęzi `oma/{sessionId}/{agentId}` i uruchamia tam agenta. Worktree pozostaje po zakończeniu, z niezatwierdzonymi zmianami agenta; wypisywane są polecenia do ich przejrzenia, zatwierdzenia, scalenia lub odrzucenia (bez auto-merge). |
| `--read-only` | Dla recenzenta: agent nie zmienia żadnego pliku, a jego ostatnia wiadomość jest zapisywana jako raport w `.agents/results/`. `claude`, `codex`, `grok` i `qwen` startują z opcjami [`agent review`](#agent-review); ta sekcja podaje też, co taki agent może robić i jakiej wersji potrzebuje. `pi` startuje bez narzędzi do edycji i powłoki. Każdy inny dostawca potrzebuje `read_only_flag` w swojej konfiguracji i bez niej jest odrzucany. |
| `--fallback-vendors <vendors>` | Włącza uporządkowany, rozdzielany przecinkami łańcuch maksymalnie trzech skonfigurowanych dostawców CLI. Kontynuacja wymaga rozpoznanego wyczerpania limitu, limitu szybkości lub błędu przejściowego oraz nowego bezpiecznego punktu przekazania. |
| `--no-recheck` | Pomija uruchamianie brakujących lub nieaktualnych sprawdzeń przy kończeniu uruchomienia. Bez tej opcji rodzic uruchamia je z Twoimi uprawnieniami poza piaskownicą agenta. |

**Kolejność wyboru dostawcy:** flaga `--vendor` > nadpisanie `agents:` w `oma-config.yaml` > domyślne wartości agenta z aktywnego `model_preset`.

**Rozpoznawanie promptu:** Jeśli argument promptu jest ścieżką do istniejącego pliku, jego zawartość staje się promptem. W przeciwnym razie argument jest traktowany jako tekst inline. Polityka wykonywania, kontrakt wyniku i to, czego potrzebuje tylko ten dostawca, są dołączane automatycznie.

**Kody wyjścia:**

| Kod | Znaczenie |
|:-----|:--------|
| `0` | Rekord uruchomienia zakończył się statusem `completed`. |
| `3` | Proces dostawcy zakończył się kodem 0, ale uruchomienie nie zakończyło się jako zweryfikowane uruchomienie `completed` (na przykład `partial`, `blocked` lub `failed`), a w zapisie pojawia się zdarzenie `blocker.raised` z kodem `spawn.incomplete-result`. Ten kod jest zwracany także wtedy, gdy nie może wystartować następca z `--fallback-vendors`. Nie uznawaj takiego uruchomienia za ukończone. Wypisywane są powody i ścieżka pliku wyniku. |
| `130` | Przerwane (Ctrl+C lub SIGTERM). |
| inny | Sam proces dostawcy zakończył się błędem; jego kod wyjścia jest przekazywany dalej. |

Rekord uruchomienia i zgłoszenie, które decydują o statusie `completed`, opisuje [Wyniki agentów i wznawianie](../guide/agent-results-and-resume.md).

**Przykłady:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Przełączenie dostawcy:** kandydaci fallbacku muszą mieć wpis dostawcy w
zainstalowanej konfiguracji CLI. Każda próba używa konfiguracji modelu swojego dostawcy docelowego
i przechodzi przez istniejące kontrole limitu sesji. Proxy wielodostawcowe `pi`
jest wyłączone z tej początkowej funkcji fallbacku dostawców.
Nie są tworzone dodatkowe dane uwierzytelniające dostawców ani płatna trasa API.

Po włączeniu failover zadanie otrzymuje instrukcje przygotowania
bezpiecznego rekordu przekazania dla danego uruchomienia w `.agents/results/`. Następca odczytuje
ten rekord i sprawdza workspace przed kontynuowaniem pozostałej pracy.
Wyczerpanie limitu bez użytecznego punktu kontrolnego kończy się rekordem
wymagającym przeglądu. Anulowanie, zwykłe błędy zadania i ukończone uruchomienia nie rozpoczynają
kolejnej próby. `--read-only` nie znosi wymogu punktu kontrolnego.

Zdarzenia sesji zapisują powód przejścia oraz dostawcę źródłowego/docelowego; każda
próba ma własną tożsamość uruchomienia, a następca odwołuje się do poprzednika.
Dotyczy to podprocesów uruchamianych przez `oma agent spawn`; nie
przełącza automatycznie istniejącej interaktywnej rozmowy w aplikacji dostawcy.
Pominięcie `--fallback-vendors` zachowuje zwykłe uruchomienie z jednym dostawcą.

### agent status

Sprawdza status jednego lub większej liczby subagentów.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Argumenty:**

| Argument | Wymagane | Opis |
|:---------|:---------|:-----------|
| `session-id` | Tak | Identyfikator sprawdzanej sesji |
| `agent-ids` | Nie | Lista identyfikatorów agentów rozdzielonych spacjami. Jeśli ją pominiesz, polecenie niczego nie wypisze. |

**Opcje:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--project-root <path>` | Projekt, którego rekordy uruchomień, pamięci i pliki PID są sprawdzane | Bieżący katalog |

**Wartości statusu:**
- `running`, `completed`, `partial`, `blocked`, `failed`: status najnowszego rekordu uruchomienia tego agenta w sesji. `running` pojawia się także wtedy, gdy OMA na końcu `finish` i `spawn` uruchamia brakujące lub nieaktualne sprawdzenia zgłoszenia. Rekord `running`, którego proces wykonawczy już nie istnieje, jest zgłaszany jako `failed`. Krótka i długa nazwa roli (`backend`, `backend-engineer`) znajdują te same uruchomienia.
- `stale`: uruchomienie jest zapisane jako `completed`, ale jego dowody przestały przechodzić walidację.
- `legacy-<status>`, `unverified`, `legacy-completed`: odczytane ze starszego pliku `result-<agent>.md` lub tymczasowego pliku statusu, gdy nie istnieje rekord uruchomienia.
- `running` / `crashed` z pliku PID: proces działa albo już nie istnieje.
- `not-found`: nie znaleziono rekordu uruchomienia, pliku wyniku, pliku statusu ani pliku PID.

**Format wyjścia:** Jeden wiersz na agenta: `{agent-id}:{status}`

**Przykłady:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

Uruchamia przegląd kodu za pomocą zewnętrznego CLI AI (codex, claude, qwen lub grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--vendor <vendor>` | Używany dostawca CLI: `codex`, `claude`, `qwen` lub `grok`. Gdy dostawca z konfiguracji nie jest obsługiwany, domyślnie używany jest `codex`. |
| `-p, --prompt <prompt>` | Własny prompt przeglądu. Jeśli go pominiesz, używany jest domyślny prompt przeglądu kodu. |
| `-w, --workspace <path>` | Ścieżka do przeglądu. Domyślnie bieżący katalog roboczy. |
| `--no-uncommitted` | Przegląda tylko zacommitowane zmiany: commity, których nie ma domyślna gałąź, a gdy takich nie ma, ostatni commit. |

**Co robi:**
- Działa w nowej sesji albo w tej wskazanej przez `--session-id`.
- Dla `codex`: używa natywnego podpolecenia `codex review`.
- Dla `claude`, `qwen` i `grok`: buduje żądanie przeglądu na podstawie promptu i wywołuje CLI z promptem przeglądu.
- Domyślnie przegląda niezacommitowane zmiany w katalogu roboczym, także pliki, których Git jeszcze nie śledzi.
- Z `--no-uncommitted` przegląda commity dodane od chwili, gdy gałąź odeszła od domyślnej gałęzi (`origin/HEAD`, a gdy jej nie ma, `main` lub `master`). Gdy takich commitów nie ma, na przykład na domyślnej gałęzi po pushu, przegląda ostatni commit. Niezacommitowane zmiany są pomijane.

**Co może recenzent:**

Przegląd nie zmienia żadnego pliku. Każde CLI działa w najwęższym trybie, w którym nadal czyta całe repozytorium i bez pytania uruchamia `git diff`, `git show`, `git log` i `git status`. Flaga `auto_approve_flag` dostawcy nigdy nie jest używana. Wersja starsza niż ta w tabeli jest odrzucana z błędem.

| Dostawca | Od wersji | Co uniemożliwia zapis |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | Piaskownica tylko do odczytu, niezależnie od ustawień Codexa. Aplikacje i wtyczki są wyłączone. |
| `claude` | 2.1.323 | Brak narzędzi do edycji. Polecenia działają w piaskownicy Claude Code, w której repozytorium jest tylko do odczytu, a sieć jest zablokowana. |
| `qwen` | 0.21.5 | Tryb planowania bez narzędzi do edycji, w którym działają tylko polecenia odczytujące. |
| `grok` | 1.0.114 | Piaskownica tylko do odczytu. Brak narzędzi do edycji. To wersja z npm, którą Grok z instalatora wypisuje jako `public`. |

- Recenzent może używać jedynie narzędzi MCP dostawcy `oma-code` służących wyłącznie do odczytu. Przy wyborze `gortex` lub `serena` wyszukuje za pomocą `rg`, `grep` i `find`.
- W systemie Linux piaskownica `claude` wymaga `bubblewrap` i `socat`, a piaskownica `grok` wymaga `bubblewrap`. Bez `bubblewrap` Grok się nie uruchamia. Claude Code informuje, że piaskownica jest wyłączona, i uruchamia wtedy tylko polecenia odczytujące oraz te, na które pozwalają ustawienia użytkownika.
- W systemie Windows `claude` i `grok` nie mają takiej piaskownicy: polecenie, na które pozwalają ustawienia użytkownika, nadal może zmienić pliki. OMA informuje o tym na początku przeglądu.
- Pozostają dwie luki. Claude Code uruchamia polecenie poza piaskownicą, gdy ustawienia użytkownika wymieniają je w `sandbox.excludedCommands`, a reguła na nie pozwala. W systemie Linux polecenie Groka nadal może zmienić uprawnienia pliku.
- Grok kończy przegląd na pierwszym poleceniu, które wymaga pytania, na przykład takim, które zapisuje do pliku przez `>`. OMA informuje wtedy, że przegląd nie jest kompletny, i kończy działanie z kodem wyjścia 1.

**Przykłady:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set {#goal-set}

Dołącza kontrakt celu do aktywnego trwałego workflow (oma-mode, ultrawork, work). Kontrakt jest mechanicznie egzekwowany przez hook Stop trybu trwałego, więc ukończenie nie jest już oceną modelu.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Podaj co najmniej jedną z opcji `--gate`, `--budget-minutes`, `--end` lub `--description`; w przeciwnym razie polecenie kończy się błędem `Nothing to set`. Zobacz hasła [trwały workflow](../getting-started/glossary.md#persistent-workflow) i [bramka zatrzymania](../getting-started/glossary.md#stop-gate) w słowniku.

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--gate <keyword>` | Deterministyczna bramka zatrzymania: `typecheck`, `test` lub `lint`. Mapuje się na skrypt o tej samej nazwie w package.json i jest uruchamiana jako tablica argv, bez powłoki. Gdy ustawiona, hook Stop pozwala zakończyć workflow **tylko po pomyślnym przejściu skryptu**; przy błędzie blokuje zakończenie i pokazuje końcówkę wyjścia, aby agent wiedział, co naprawić. Polecenia dowolne są odrzucane — wartość bramki znajduje się w pliku stanu zapisywalnym przez agenta, więc wykonanie dowolnego tekstu omijałoby warstwę uprawnień. |
| `--budget-minutes <n>` | Budżet czasu rzeczywistego liczony od aktywacji workflow. Po przekroczeniu hook Stop dezaktywuje workflow i pozwala na uczciwe częściowe zatrzymanie (werdykt maszynowy zapisany jako `gate.failed` z `gate: "budget"` w śladzie zdarzeń sesji). |
| `--end <status>`, `--reason <text>` | Kończy nieukończony przebieg jako `partial` albo `failed` i podaje, co go zakończyło. Następne zatrzymanie kończy workflow bez uruchamiania bramki, także w Orca, i zapisuje go jako nieudany wraz z powodem. Ukończony przebieg potwierdza `--gate`. |
| `--description <text>` | Zrozumiały dla człowieka opis celu. Tylko informacyjny. |
| `--workflow <name>` | Docelowy workflow, gdy aktywnych jest kilka trwałych workflow. |
| `--session-id <id>` | Przebieg, którego dotyczy polecenie: identyfikator jego sesji albo przyrostek identyfikatora sesji dostawcy w nazwie pliku stanu. Wymagany z `--end` oraz gdy aktywnych jest kilka trwałych workflow. |

**Uwagi dotyczące działania:**
- Przejście bramki → workflow zostaje dezaktywowany, emitowane jest `gate.passed`, a zatrzymanie jest dozwolone.
- Każde uruchomienie bramki ma budżet 25 sekund (`OMA_GATE_TIMEOUT_MS` może go tylko obniżyć). Błąd bramki i timeout liczą się do limitu wzmocnień (5), więc stale niespełniona bramka nie może blokować zatrzymania bez końca. Wybieraj `--gate test` tylko wtedy, gdy skrypt `test` kończy się z dużym zapasem w tym budżecie.
- Dopóki sesja czeka na swoich subagentów lub polecenia w tle, a [w Orca](../core-concepts/parallel-execution.md#inside-orca) zawsze, zatrzymanie jest dozwolone i bramka się nie uruchamia. `--budget-minutes` nadal się liczy.
- Zanim bramka, która przeszła, albo `--end` zakończy workflow, hook Stop raz pyta o wymagane decyzje, których przebieg nie zapisał. Tę samą listę pokazuje [`state verify`](#state).
- Bez kontraktu celu tryb trwały działa dokładnie jak wcześniej (tylko monity wzmacniające) — kontrakt jest w pełni opcjonalny.

**Przykłady:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle {#goal-cycle}

Mówi, czy przegląd może odbyć się jeszcze raz. Zmiana ma dwie rundy przeglądu, a poprawka potrzebuje tej drugiej. Odpowiedź pochodzi z potwierdzeń uruchomień tego przeglądu: nikt nie musi liczyć, a samo pytanie niczego nie zmienia. `/work`, `/ultrawork` i `/review` pytają, zanim zlecą naprawę ustalenia.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--session-id <id>` | Sesja, w której działa przegląd; w `/ultrawork` i `/review` jest to `{sessionId}-reviews`. Wymagane. |
| `--task-id <id>` | Identyfikator zadania przeglądu. Wymagane. |
| `--max <n>` | Liczba rund przeglądu, które może mieć zmiana. Domyślnie: `2`. |

**Uwagi dotyczące działania:**
- Każde ukończone uruchomienie przeglądu to jedna runda. Przerwane uruchomienie się nie liczy, ale po 3 próbach (lub `max_attempts` z planu) również nie zostaje żadna runda.
- Nowa sesja, która kontynuuje plan (`lineage_id`), nie zaczyna liczenia od nowa.

**Kody wyjścia:** `0`, gdy może zacząć się kolejna runda; `3`, gdy nie została żadna runda; `1`, gdy nie ma odpowiedzi, na przykład dlatego, że plan nie zawiera takiego zadania.

**Przykład:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees {#run-worktrees}

Daje każdemu zadaniu planu własny folder i własną gałąź, żeby agenci mogli pracować jednocześnie i nie ruszać sobie nawzajem plików. Dostaje je każde zadanie, które może teraz wystartować. Uruchamiaj to polecenie ponownie po każdym `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--session-id <id>` | Sesja planu `.agents/results/plan-{sessionId}.json`. Wymagane. |
| `--task-id <ids...>` | Tylko te zadania, także wtedy, gdy ich praca jest już scalona i wymaga poprawki. |

**Uwagi dotyczące działania:**
- Folder leży obok repozytorium, `{repository}-{sessionId}-{taskId}`, na gałęzi `oma/{sessionId}/{taskId}`, i startuje z ostatniego commita twojej gałęzi. Nie ma w nim niezatwierdzonych zmian; polecenie je wymienia.
- Zawiera plan oraz to, co Git ignoruje w `docs/plans/` i `.agents/results/api-contracts/`, ale nie zawiera zainstalowanych pakietów ani pliku `.env`.
- Role `qa`, `design`, `judge` i `explore` nie zmieniają plików i nie dostają folderu. Zadanie zakończone niepowodzeniem zachowuje folder na następną próbę.

### run merge {#run-merge}

Zatwierdza to, co ukończone zadania zostawiły w swoich folderach, scala je z twoją bieżącą gałęzią w kolejności zależności i uruchamia sprawdzenia planu na wyniku.

```text
oma run merge --session-id <id> [--yes]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--session-id <id>` | Sesja planu. Wymagane. |
| `-y, --yes` | Zapisuje commity bez pytania. Agent może użyć tej opcji tylko wtedy, gdy wyrazisz zgodę. Bez niej polecenie pokazuje, co by zrobiło, i pyta; bez terminala niczego nie zmienia i kończy się kodem `1`. |

**Uwagi dotyczące działania:**
- Scala także worktree utworzone przez `oma agent spawn --isolation worktree`, Claude Code lub Orca: uruchomienie zadania mówi, gdzie ono pracowało.
- Tytuł zadania staje się komunikatem commita. Commity mają twoją tożsamość Git, przechodzą przez hooki Git projektu i `scm.merge_invariants`, a linię współautora dostają tylko wtedy, gdy wymaga jej `scm.co_author`. Nic nie jest wypychane.
- Zatrzymuje się przed pierwszym commitem i wymienia pliki, gdy twoje własne zmiany nie są zatwierdzone, gdy nowy plik istnieje po obu stronach albo gdy zadanie zostawiło prawdopodobny sekret lub plik poza swoim `scope`.
- Konflikt pozostaje otwarty w twoim folderze. Rozwiąż go, zatwierdź i uruchom polecenie ponownie: przejdzie do pozostałych zadań. Możesz też cofnąć scalanie przez `git merge --abort`.
- Raporty, plany i kontrakty napisane przez agentów są kopiowane do projektu. Po scaleniu folder utworzony przez `oma run worktrees` jest usuwany, chyba że ignorowany plik istnieje tylko tam.

**Kody wyjścia:** `0`, gdy cała ukończona praca jest scalona i wszystkie sprawdzenia przechodzą; `1`, gdy coś jest otwarte, na przykład nieukończone zadanie, konflikt lub nieudane sprawdzenie.

**Przykład:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Agenci zaplanowani {#scheduled-agents}

### Cykl życia harmonogramu {#schedule-lifecycle}

Zaplanowane zadanie przechodzi przez poniższe polecenia. Każde uruchomienie wyzwala systemowy harmonogram, a nie działający proces `oma`.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Etap | Wyzwalany przez | Co się dzieje | Gdzie jest zapisywane |
|:------|:-------------|:-------------|:------------|
| Podgląd | `schedule create ... --dry-run` | Rozpoznaje wyrażenie cron i wypisuje ewentualną uwagę o zaokrągleniu `--every` | tylko stdout |
| Rejestracja | `schedule create` | Zapisuje plik `--env`, jeśli o to poproszono, rejestruje zadanie systemowe, a następnie zapisuje wpis manifestu | systemowy harmonogram; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Wyzwolenie | Systemowy harmonogram | Uruchamia `oma schedule run <id>`; cykliczne zadanie, które przekroczyło wiek `--expires-after`, zostaje usunięte zamiast uruchomione | — |
| Uruchomienie | `schedule run` | Uruchamia `oma agent spawn` dla zadania z timeoutem 1 godziny | `~/.oma/schedule/runs/<id>/` |
| Zapis | `schedule run` | Aktualizuje `lastFiredAt`; zadanie `--once` usuwa dopiero po uruchomieniu zakończonym kodem 0 | manifest |
| Inspekcja i naprawa | `schedule list`, `schedule sync` | Porównuje manifest z systemowym harmonogramem i naprawia rozbieżności | — |
| Usunięcie | `schedule delete <id>` | Usuwa zadanie z manifestu i systemowego harmonogramu | — |

`~/.oma` to domyślna wartość `OMA_HOME`. Objawy takie jak zadanie, które nigdy się nie uruchamia, opisuje [Rozwiązywanie problemów](../guide/troubleshooting.md).

### schedule create

Rejestruje zadanie agenta uruchamiane według harmonogramu. Wymagane jest dokładnie jedno z `--cron` lub `--every`.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Argumenty:**

| Argument | Wymagane | Opis |
|:---------|:---------|:-----------|
| `agent-id` | Tak | ID agenta przekazywane do `oma agent spawn` w chwili uruchomienia, na przykład `backend`, `frontend`, `qa` albo alias pliku agenta, taki jak `qa-reviewer`. Nie jest weryfikowane, dopóki zadanie się nie uruchomi. |
| `prompt` | Tak | Opis zadania przekazywany agentowi w chwili uruchomienia |

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--cron "<expr>"` | Pięciopolowe wyrażenie cron (np. `"0 9 * * *"`). Wyklucza się z `--every`. |
| `--every "<phrase>"` | Interwał w języku naturalnym: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Wartość, która nie jest czystym krokiem cron (na przykład `7m`), zostaje zaokrąglona, a zadanie **nie** jest rejestrowane, dopóki nie dodasz `--accept-rounded`. Wyklucza się z `--cron`. |
| `--vendor <vendor>` | Nadpisanie dostawcy CLI przekazywane do `oma agent spawn`: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Domyślnie automatyczne wykrywanie. |
| `-w, --workspace <path>` | Katalog roboczy agenta. Domyślnie bieżący katalog w chwili rejestracji. |
| `--once` | Tryb jednorazowy: uruchamia się raz, a po udanym uruchomieniu sam się usuwa. |
| `--expires-after <duration>` | Usuwa cykliczne zadanie przy pierwszym uruchomieniu po osiągnięciu tego wieku. Podaj pełne dni z jednostką `d`, na przykład `30d`; `0` oznacza bezterminowo. Sama liczba, taka jak `30`, oraz wartości takie jak `12h` lub `2w` są odrzucane. |
| `--env <KEY1,KEY2>` | Zapisuje nazwane zmienne środowiskowe w `~/.oma/schedule/env/<id>` (0600), aby wstrzyknąć je podczas uruchomienia. Zapisywane są tylko wymienione klucze, nigdy pełny zrzut środowiska. |
| `--dry-run` | Wypisuje rozpoznane wyrażenie cron i ewentualną uwagę o zaokrągleniu bez tworzenia zadania systemowego, wpisu manifestu ani pliku env. |
| `--accept-rounded` | Rejestruje interwał zaokrąglony przez `--every` po przejrzeniu podglądu. |

**Co robi:**
1. Analizuje i sprawdza wyrażenie cron (albo konwertuje frazę `--every` na cron). Z `--dry-run` kończy w tym miejscu.
2. Z `--env` zapisuje wymienione zmienne w `~/.oma/schedule/env/<id>`.
3. Rejestruje zadanie w systemowym harmonogramie: launchd w macOS; w Linuksie timer systemd `--user` albo crontab użytkownika, gdy systemd jest niedostępny; Harmonogram zadań (`schtasks`) w Windows; crontab w innych systemach POSIX. Zadanie systemowe wywołuje `oma schedule run <id>` w skonfigurowanym interwale.
4. Zapisuje zadanie w `~/.oma/schedule/schedules.json` (globalny manifest, uprawnienia 0600).

**Przykłady:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

Podgląd dla `--every 7m` wypisuje:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Pełną instrukcję znajdziesz w przewodniku [Agenci zaplanowani](../guide/scheduled-agents.md).

### schedule list

Wyświetla wszystkie zaplanowane zadania ze wszystkich projektów, pogrupowane według projektu, wraz ze stanem rozbieżności z systemem operacyjnym.

```text
oma schedule list [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Stany rozbieżności:**

| Stan | Znaczenie | Naprawa |
|:------|:--------|:-------|
| `synced` | Wpis manifestu i zadanie systemowe są zgodne | — |
| `stale` | Rejestracja w systemie wywołuje polecenie, którego bieżące CLI już nie akceptuje | `oma schedule sync` (robi to także `oma update`) |
| `missing-in-os` | Wpis manifestu nie ma zadania systemowego | `oma schedule sync` |
| `orphan-in-os` | System ma zadanie nieobecne w manifeście | `oma schedule sync --prune` |

**Przykłady:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Usuwa zaplanowane zadanie zarówno z manifestu, jak i z systemowego harmonogramu.

```text
oma schedule delete <id>
```

**Argumenty:**

| Argument | Wymagane | Opis |
|:---------|:---------|:-----------|
| `id` | Tak | ID zadania z `schedule list` (format: `sch_`, po którym następuje 12 znaków z zakresu `a-z` i `2-7`) |

**Przykład:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Uruchamia zaplanowane zadanie po ID. To punkt wejścia wywoływany przez systemowy harmonogram w chwili uruchomienia. Zwykle nie wywołuje się go ręcznie, ale służy do debugowania zadania.

```text
oma schedule run <id>
```

**Co robi:**
1. Wyszukuje `<id>` w manifeście (kończy się niezerowym kodem, jeśli go nie znaleziono).
2. Usuwa cykliczne zadanie, którego wiek `--expires-after` minął, zamiast je uruchamiać.
3. Ładuje zapisane zmienne środowiskowe z `~/.oma/schedule/env/<id>` i wstrzykuje je.
4. Wywołuje `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` z timeoutem 1 godziny. `--vendor` jest przekazywane tylko wtedy, gdy zadanie je ma.
5. Zapisuje wynik w `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Aktualizuje `lastFiredAt` w manifeście. Zadanie `--once` jest usuwane dopiero po uruchomieniu zakończonym kodem 0; nieudane zadanie jednorazowe uruchomi się ponownie w następnym pasującym terminie.
7. Wyraźnie zgłasza wygaśnięcie uwierzytelnienia: kończy się niezerowo i wypisuje `re-auth required: <vendor>` na stderr. Inne błędy także kończą się niezerowym kodem. Nigdy nie kończy się po cichu sukcesem.

**Przykład:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Ponownie synchronizuje manifest z systemowym harmonogramem. Naprawia rozbieżności po migracji systemu lub zresetowaniu harmonogramu.

```text
oma schedule sync [--prune]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--prune` | Usuwa również zadania systemowe nieobecne w manifeście (orphan-in-os). Bez `--prune` osierocone zadania są tylko zgłaszane. |

**Przykłady:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Zarządzanie pamięcią {#memory-management}

### memory init

Inicjalizuje schemat pamięci koordynacji.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |
| `--force` | Nadpisuje puste lub istniejące pliki schematu |

**Co robi:** Tworzy strukturę katalogów `.agents/state/memories/` z początkowymi plikami schematu, których agenci i workflow używają do odczytu i zapisu stanu koordynacji.

**Przykłady:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Integracje i narzędzia {#integration--utilities}

### auth status

Sprawdza status uwierzytelnienia wszystkich obsługiwanych CLI.

```text
oma auth status [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Sprawdza:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi i OpenCode CLI. `--json` wypisuje jedną wartość logiczną na klucz, na przykład `{ "github": true, "claude": true, "codex": false, ... }`.

**Przykłady:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Wypisuje części backendowe, frontendowe i mobilne projektu na podstawie manifestów. Tylko czyta: pliki, które Git śledzi lub których nie ignoruje, bez folderów zależności i buildów. `/stack-set` zaczyna od niego.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Bez `dir` czyta katalog główny projektu. Każda część ma `path`, `language`, `framework`, `skill` (którego `stack/` ją opisuje), `from` (pliki, z których wynika odpowiedź) i `details` (wersje i biblioteki). Folder bez jednej jasnej odpowiedzi trafia do `unsure` wraz z powodem, na przykład gdy `package.json` i `pyproject.toml` leżą obok siebie.

**Przykład:**
```bash
oma stack detect --json
```

### verify

Weryfikuje wynik subagenta względem oczekiwanych kryteriów.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Argumenty `verify agent`:**

| Argument | Wymagane | Opis |
|:---------|:---------|:-----------|
| `agent-type` | Tak | Rola: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` albo pełna nazwa agenta (`db-engineer`) |

**Opcje:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Ścieżka workspace do weryfikacji | Bieżący katalog |
| `--session-id <id>` | Wybiera plan sesji i raporty | |
| `--task-id <id>` | Wybiera zakres i raport jednego zadania; wymaga ID sesji lub uruchomienia | |
| `--run-id <id>` | Wybiera dokładny raport uruchomienia; sesję i zadanie wnioskuje z lokalnego potwierdzenia uruchomienia | |
| `--json` | Wyjście w formacie JSON | |
| `--output <format>` | Format wyjścia (`text` lub `json`) | |

**Co robi:** Uruchamia skonfigurowane kontrole dla wskazanego typu agenta, w tym testy, inspekcje statyczne i zgodność zakresu. Kontrole kodu workspace nadal sprawdzają workspace, gdy wybrano zadanie lub uruchomienie.

Gdy pasuje kilka planów sesji lub potwierdzeń uruchomień, weryfikacja kończy się błędem i prosi o jawną tożsamość zamiast wybierać plik po nazwie. Nowe uruchomienie bez raportu nie może ponownie użyć raportu wcześniejszego uruchomienia. `--run-id` sprawdza agenta i workspace z potwierdzenia, zanim użyje jego sesji i zadania. Bez lokalnego potwierdzenia podaj wszystkie trzy identyfikatory. Starsze raporty TDD bez zakresu są akceptowane tylko ze starszym planem `.agents/plan.json`.

`verify judge` to bramka sędziego `/oma-mode`. Czyta wyłącznie artefakty i kończy się kodem `0`, gdy `.agents/results/result-judge-{sessionId}-iter{N}.md` jest powiązany przez skrót treści z zakończonym potwierdzeniem uruchomienia `judge` (lub `qa-reviewer`) w sesji `{sessionId}-judge`, którego odcisk workspace nadal się zgadza, albo gdy plik sesji zawiera wpis `judge-inline-fallback at iteration {N}`. Sprawdza najnowszą iterację, chyba że `--iteration` wskaże konkretną, a w przeciwnym razie kończy się kodem `1` z podaniem przyczyny i sposobu naprawy — także dla każdej iteracji po piątej, czyli po limicie `/oma-mode` — dopisując zdarzenie `gate.failed` do aktywnej sesji, chyba że ustawiono `--no-emit`. Każdy wiersz `warning:` nie blokuje: jeden informuje o sędzim inline, drugi o sędzim, który ma tego samego dostawcę i model co implementujący.

`verify reviews` to bramka przeglądów `/ultrawork`. Czyta `.agents/results/reviews-{sessionId}.json`, czyli zapis wymaganych przeglądów, oraz potwierdzenia uruchomień. Kończy się kodem `0` tylko wtedy, gdy każdy wymagany przegląd (`plan`, `verify`, `refine`, `flow`, `release`) ma ukończone uruchomienie `qa-reviewer` z tym identyfikatorem zadania w sesji `{sessionId}-reviews`. `verify` jest zawsze wymagany, każdy przegląd musi mieć wpis z uzasadnieniem, a liczy się najnowsze uruchomienie danego przeglądu. Potwierdzenie nie wskazuje agenta, więc agent, który sam rozpoczyna i kończy kilka uruchomień, nie zostanie wykryty. Po niepowodzeniu do aktywnej sesji dodawane jest zdarzenie `gate.failed`, chyba że użyto `--no-emit`.

Zarejestrowana ścieżka to `verify agent`; stara forma najwyższego poziomu `oma verify <agent-type>` jest odrzucana z błędem `Unexpected argument`.

**Wspólne kontrole (wszystkie typy agentów):**
- **Kontrola zakresu**: Odczytuje zakresy zadań z `.agents/results/plan-{sessionId}.json` w katalogu głównym projektu, także gdy `--workspace` jest podkatalogiem lub osobnym worktree. Kończy się błędem przy pliku widocznym w `git diff` albo nowym, nieśledzonym pliku poza zakresem agenta. Nie liczą się pliki innego zadania z planu, nowe pliki sprzed planu ani własne pliki OMA.
- **Dowody TDD**: Wymaga, aby wybrany raport każdego objętego zadania zawierał jego dokładne ID zadania oraz własne niepuste wpisy `red:` i `green:`. Raporty z innej sesji lub ponownej próby nie mogą zastąpić wybranego raportu.
- **Sekrety zakodowane na stałe**: Skanuje pliki `.py`, `.ts`, `.tsx`, `.js`, `.dart` pod kątem wzorców takich jak `password = "..."`, `api_key = "..."` (z wyłączeniem plików testowych/przykładowych). Czytane są tylko pliki śledzone przez Git lub przez niego nieignorowane.
- **Test Smells**: Parsuje pliki testów, które drzewo robocze zmienia względem `HEAD` (oraz nieśledzone), i kończy się błędem przy testach, które przechodzą niezależnie od kodu. Nic nie jest uruchamiane. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) są parsowane przez `oxc-parser`: brak asercji (`JS001`), test z fokusem (`JS002`), pominięty test (`JS003`), zduplikowany tytuł (`JS004`), zduplikowany hook (`JS005`), nieoczekiwana obietnica bez `await` (`JS006`), tautologiczna asercja (`JS007`). Python (`test_*.py`, `*_test.py`) jest parsowany przez `ast` z biblioteki standardowej za pomocą `uv run --no-project python`, z rezerwą na `python3`: brak asercji (`TS001`), asercje tylko w `if`/`for`/`while`/`except` (`TS002`), połknięty wyjątek (`TS003`), bezwarunkowe pominięcie lub nieścisły `xfail` (`TS004`), tautologia (`TS005`). Test sprawdzający wyłącznie brak awarii zaznacza to w tytule lub komentarzu (`smoke`, `does not throw`); każdy inny celowy przypadek otrzymuje `test-smell: ignore[CODE] <reason>` w komentarzu w zgłoszonym wierszu lub wierszu powyżej. Pomijane, gdy nie zmieniono żadnego pliku testowego; ostrzega, gdy zmienionego pliku testowego nie da się sparsować. `--json` wypisuje każde znalezisko w `details`.
- **Komentarze TODO/FIXME**: Zlicza komentarze `TODO`, `FIXME`, `HACK`, `XXX` (ostrzega, jeśli znajdzie któryś z nich).

**Kontrole specyficzne dla agenta:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Typ agenta | Dodatkowe kontrole |
|:-----------|:-----------------|
| `backend` | Walidacja składni, wyszukiwanie możliwych SQL injection (dla Pythona regułą `S608` programu ruff przez `uvx`, w innych przypadkach wzorcami tekstowymi) i testy, wszystko z poleceń `verify` w `.agents/skills/oma-backend/stack/stack.yaml` (zapisywanym przez `/stack-set`). Pomijane, gdy tego pliku brak |
| `frontend` | Walidacja składni i testy z poleceń `verify` w `.agents/skills/oma-frontend/stack/stack.yaml` (lub `.agents/skills/angular-developer/stack/stack.yaml`, jeśli ta umiejętność jest zainstalowana); bez tego pliku kompilacja TypeScript (`tsc --noEmit`) i testy frontendu (`vitest`). Zawsze: wykrywanie stylów inline (`style={{`, tylko ostrzeżenie), użycie typu `any` (błąd powyżej 3) |
| `mobile` | Walidacja składni i testy z poleceń `verify` w `.agents/skills/oma-mobile/stack/stack.yaml`; bez tego pliku analiza Flutter/Dart (`flutter analyze` lub `dart analyze`) i testy Flutter (`flutter test`) |
| `engineer` | Sprawdzenia `backend`, `frontend` i `mobile` dla każdej domeny, której dotyka zmiana: domeny, których skille wymienia zadanie z planu (`oma-backend`, `oma-frontend`, `oma-mobile`), a bez planu lub takiej nazwy — części z `oma stack detect`, w których leżą zmienione pliki. Każde sprawdzenie podaje swoją domenę, a domena bez zmienionego pliku jest pomijana |
| `qa` | Kończy się błędem, gdy sesja nie ma raportu QA (`.agents/results/result-qa-*.md`) albo raport nie podaje werdyktu (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Uruchamia testy Pythona lub frontendu na podstawie wykrytego typu projektu |
| `pm` | Sprawdza, czy `.agents/results/plan-{sessionId}.json` istnieje i zawiera poprawny JSON |
| `refactor` | Ostrzega, gdy istniejący wcześniej plik testów został zmieniony lub usunięty |
| `db` | Kończy się błędem, gdy nowa migracja Alembic, Prisma Migrate, SQLx lub sea-orm-migration nie ma drogi powrotnej ani komentarza `irreversible: <reason>` |
| `docs` | Kończy się błędem przy zepsutych odwołaniach w dokumentach zmienionych przez to zadanie, tak jak znajduje je `oma docs verify` |
| `tf-infra` | `terraform fmt -check` na zmienionych plikach i `terraform validate` na ich modułach; pomijane, gdy brakuje terraform lub `terraform init` |
| `architecture` | Ostrzega o zmienionych plikach poza `docs/decisions/` i `.agents/results/` |
| pozostałe role | Tylko wspólne sprawdzenia |
<!-- oma-docs:ignore-end -->

`stack.yaml` jest czytany z workspace'u, a jeśli go tam nie ma, z katalogu głównego projektu. Jego polecenia działają w folderze zawierającym ten `.agents/` albo w `verify.cwd` poniżej niego, na przykład w jednej części monorepo.

Sprawdzenia dla `engineer`, `refactor`, `db`, `docs`, `tf-infra` i `architecture` obejmują to, co ta rola zmieniła od napisania planu, łącznie z commitami, a bez planu to, co nie zostało zacommitowane. Pliki z zakresu innego zadania pozostają przy tym zadaniu.

**Format wyjścia:**
Każda kontrola zgłasza `PASS`, `FAIL`, `WARN` albo `SKIP` wraz ze szczegółowym komunikatem. Wynik ogólny ma `ok: true` tylko wtedy, gdy żadna kontrola nie zakończyła się błędem.

**Przykłady:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Przekazuje zdarzenie hooka dostawcy przez jeden punkt wejścia hooków oma. To kanoniczne ABI wywoływane przez wygenerowany wrapper `oma-hook.sh` każdego dostawcy. Można go także użyć bezpośrednio do debugowania lub testowania łańcuchów handlerów w izolacji.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Opcje:**

| Flaga | Wymagane | Opis |
|:-----|:---------|:-----------|
| `--vendor <v>` | Tak | Tożsamość dostawcy. Jedna z wartości: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` lub `qwen`. |
| `--event <e>` | Tak | Natywna nazwa zdarzenia hooka zarejestrowana w ustawieniach dostawcy (np. `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Nie | Opcjonalna nazwa narzędzia / matcher przekazany z rejestracji hooka (np. `Bash`) |
| `--raw` | Nie | Wypisuje wynik handlerów jako JSON. Używają tego mostki w procesie; `--vendor` przyjmuje wtedy także `pi`, `opencode` i `kilo` |

**Kontrakt stdin / stdout:**
- **stdin**: natywny dla dostawcy ładunek JSON (ten sam obiekt, który dostawca przekazuje procesom hooka).
- **stdout**: JSON w dialekcie dostawcy (lub zwykły tekst dla promptów kiro), gdy handler zadziała; pusty, gdy żaden handler nie wytworzy wyjścia.
- **kod wyjścia**: zawsze `0` (fail-open — błędy są zapisywane na stderr, a agent nigdy nie jest blokowany).

**Przepływ danych w czasie działania:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Debugowanie łańcuchów handlerów w izolacji:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Pusty stdout oznacza, że łańcuch nie wykonał działania dla tego zdarzenia. Nazwa zdarzenia, której tabela tras dostawcy nie rejestruje (na przykład `BeforeTool` dla `antigravity`), uruchamia pusty łańcuch i niczego nie wypisuje. Obiekt JSON na stdout jest dialektem dostawcy, który otrzymałaby sesja agenta.

**Uwagi dotyczące zakresu:**
- Wpisy `statusLine`/hud nie przechodzą przez `oma hook run` (wyświetlanie na szybkiej ścieżce pozostaje na bezpośredniej ścieżce `bun`).
- Gdy to samo zdarzenie rejestruje instalacja projektowa i globalna, globalna nic nie robi w `oma hook run`; obsługują je hooki projektu.

Implementację routera znajdziesz w `apps/cli/commands/hook/command.ts`, a macierz zgodności dostawców w `apps/cli/commands/hook/probe/`.

**Przykłady:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` uruchamia jeden zainstalowany handler hooka przez adapter pamięci CLI.

---

### hook probe

Bada zgodność hooków każdego dostawcy i wyświetla macierz pokrycia.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Opcje:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--vendor <list>` | Dostawcy do zbadania, rozdzieleni przecinkami | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Format wyjścia: `text`, `md` lub `json` | `text` |
| `--hooks-dir <dir>` | Nadpisuje katalog `.agents/hooks/core` | Automatycznie wykrywany |

**Co sprawdza:** Dla każdego dostawcy bada, czy obecne są główne skrypty hooków (`keyword-detector`, `persistent-mode` itd.) oraz czy wariantowy JSON poprawnie mapuje zdarzenia na łańcuchy handlerów. Kod wyjścia `1`, jeśli którykolwiek dostawca zgłosi status `failed`.

**Przykłady:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

Zarządza kluczami API i innymi sekretami w magazynie kluczy systemu (macOS Keychain, Linux Secret Service lub Windows Credential Manager), obsługiwanym przez `@napi-rs/keyring`. Wartości nigdy nie trafiają do historii powłoki ani plików środowiskowych; w `~/.oma/state/vault-index.json` zapisywane są tylko nazwy kluczy, aby `oma vault list` mogło je wyświetlić bez ujawniania sekretów.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Podpolecenia:**

| Podpolecenie | Opis |
|:------------|:-----------|
| `store <name>` | Pyta o wartość sekretu (ukryte wejście) i zapisuje ją pod `name` w systemowym magazynie kluczy. `--value <value>` przyjmuje wartość inline do użycia nieinteraktywnego (jest widoczna w historii powłoki; preferuj prompt). |
| `get <name>` | Wypisuje zapisaną wartość na stdout bez ozdobników, aby można było użyć jej w powłoce: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Kończy się kodem `2`, gdy klucz nie istnieje. |
| `list` | Wyświetla nazwy zapisanych kluczy ze znacznikami czasu `createdAt`. Wartości nigdy nie są wyświetlane. |
| `delete <name>` | Usuwa sekret z magazynu kluczy i indeksu. Stara forma `vault rm` jest odrzucana. |

**Reguły nazw kluczy:** 1–64 znaki z `[A-Za-z0-9._-]`. Przykłady: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Zależność natywna:** Natywny moduł `@napi-rs/keyring` jest ładowany leniwie; jeśli ładowanie się nie powiedzie (np. na bezgłowym Linuksie bez `libsecret` lub `gnome-keyring`), polecenie pokazuje jawny błąd ze wskazówką instalacji zamiast po cichu korzystać z fallbacku.

**Przykłady:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

Czyści osierocone procesy subagentów i pliki tymczasowe.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--dry-run` | Pokazuje, co zostałoby wyczyszczone, bez wprowadzania zmian |
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Co czyści:**
- Osierocone pliki `subagent-*.pid` w systemowym katalogu tymczasowym (`os.tmpdir()`: zwykle `/tmp` w Linuksie, `$TMPDIR` w macOS, `%TEMP%` w Windows).
- Osierocone pliki `subagent-*.log` w tym samym katalogu.

**Przykłady:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Przygotowuje `oma-code`, program, który odpowiada na pytania agentów o kod, i sprawdza nim pakiet Dart.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Podpolecenia:**

| Polecenie | Opis |
|:--------|:-----------|
| `code install` | Pobiera `oma-code` dla tej wersji OMA do `$OMA_HOME/tools/oma-code/` (domyślnie `~/.oma/tools/oma-code/`) i sprawdza jego SHA-256. `oma install` i `oma update` robią to samo. |
| `code check` | Analizuje pakiet Dart za pomocą SDK Dart projektu, na przykład w hooku Git. `--project` domyślnie wskazuje `apps/mobile`; `--timeout` (domyślnie `60s`) dotyczy każdego pytania; `--staged` odrzuca dane wejściowe różniące się od indeksu Git. |

Na co `oma-code` potrafi odpowiedzieć i dla jakich języków: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Tworzy ranking plików z kodem, które często się zmieniają i są złożone: to pierwsi kandydaci do refaktoryzacji.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Argumenty:**

| Argument | Opis | Domyślnie |
|:---------|:-----------|:--------|
| `path` | Folder, którego pliki trafiają do rankingu | Bieżący katalog |

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--limit <n>` | Liczba wyświetlanych plików (domyślnie: `30`) |
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Co wyświetla:** dla każdego pliku `changes` (commity z ostatniego roku), `complexity` (łączna złożoność cyklomatyczna wszystkich funkcji) i `score` (iloczyn obu wartości), od najwyższego wyniku. Mierzy 300 najczęściej zmienianych plików z kodem.

Wymaga [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` lub `pip install lizard`.

**Przykład:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize

Wizualizuje strukturę projektu jako graf zależności.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--focus <node-or-path>` | Wybiera tylko referencje wymagane (przechodnio) przez węzeł lub ścieżkę |
| `--affected <paths...>` | Znajduje definicje, workflow i kontrole, na które wpływają zmiany w tych ścieżkach |
| `--json` | Wyjście w formacie JSON |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Co robi:** Analizuje strukturę projektu i generuje graf zależności pokazujący relacje między umiejętnościami, agentami, workflow i współdzielonymi zasobami.

**Przykłady:**
```bash
oma visualize
oma visualize --json
```

### search

Mechanizmy wyszukiwania obejmujące pobieranie, metadane, RSS, media, kod i ocenę zaufania. Większość podpoleceń wypisuje JSON na stdout (z formatowaniem przy `--pretty`); `rss google` wypisuje URL.

```text
oma search <subcommand> ...
```

**Podpolecenia:**

| Podpolecenie | Cel |
|:-----------|:--------|
| `fetch <url>` | Pobiera URL przez potok strategii o rosnącym poziomie (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Pobiera przez dopasowany handler API platformy (pierwsza strategia, którą próbuje `fetch`) |
| `api search <query>` | Rozsyła wyszukiwanie słów kluczowych do obsługujących je platform (`--platforms <list>`) |
| `meta <url>` | Wyodrębnia metadane OGP / JSON-LD / Schema.org |
| `rss fetch <url>` | Wykrywa i analizuje kanał RSS / Atom |
| `rss google <query>` | Buduje adres RSS Google News dla zapytania (`--locale`, domyślnie `en-US`) |
| `web <query>` | Wyszukuje przez wybranego dostawcę web (`--provider`, `--limit`, `--timeout`) |
| `providers` | Wyświetla zarejestrowanych dostawców bez wykonywania żądania sieciowego |
| `media <url>` | Wyodrębnia metadane mediów przez `yt-dlp` (1858 witryn) |
| `archive <url>` | Pobiera przez fallback AMP / archive.today / Wayback |
| `trust <domain>` | Rozpoznaje poziom / wynik zaufania domeny |
| `code <query>` | Wyszukuje kod przez `gh` (GitHub) lub `glab` (GitLab) |
| `doctor` | Sprawdza zależności (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Wspólne opcje podpoleceń URL/zapytania:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Timeout każdej strategii, na przykład `15s` (nieakceptowany przez `trust` ani `code`) | `15s` (`30s` dla `media`) |
| `--locale <value>` | Nagłówek `Accept-Language` | `en-US,en;q=0.9` |
| `--pretty` | Formatuje wyjście JSON | `false` |

**Dodatkowe opcje `fetch`:**

| Flaga | Opis |
|:-----|:-----------|
| `--only <strategies>` | Strategie do uruchomienia, rozdzielone przecinkami (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Strategie do pominięcia, rozdzielone przecinkami |
| `--include-archive` | Dodaje strategię archive jako ostatni fallback |

**Dodatkowe opcje `media`:**

| Flaga | Opis |
|:-----|:-----------|
| `--subs` | Zapisuje napisy |
| `--sub-lang <list>` | Języki napisów, rozdzielone przecinkami (domyślnie: `en`) |
| `--format <spec>` | Specyfikacja formatu yt-dlp |

**Dodatkowe opcje `code`:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Host | `github` |
| `--language <lang>` | Filtr języka | |
| `--repo <owner/repo>` | Ogranicza do repozytorium | |
| `--limit <n>` | Maksymalna liczba wyników | `20` |

**Kody wyjścia:** `0` powodzenie, `1` błąd, `2` zablokowane, `3` nie znaleziono, `4` nieprawidłowe dane wejściowe, `5` wymagane uwierzytelnienie, `6` timeout.

**Przykłady:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

Rejestr udostępnia też następujące jawne pomocnicze polecenia wykrywania:

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` emituje JSON nawet bez `--json` (z wyjątkiem `rss google`, które wypisuje URL). `--pretty` zmienia tylko sposób prezentacji, nie schemat wyniku. `search web` przyjmuje `--provider`, `--limit`, `--timeout`, `--json` i `--pretty`. Jeśli strategia jest zablokowana lub brakuje zależności, użyj tabeli kodów wyjścia powyżej i ponownie uruchom `oma search doctor` przed zmianą strategii.

### image

Generowanie obrazów AI u dostawcy, u którego jesteś zalogowany, albo u kilku w celu porównania.

```text
oma image <subcommand> ...
```

**Podpolecenia:**

| Podpolecenie | Cel |
|:-----------|:--------|
| `generate <prompt...>` | Generuje obrazy przez `codex` (twój plan ChatGPT), `antigravity` (CLI `agy`, bezpłatnie po zalogowaniu do Gemini Code Assist) lub `pollinations` (klucz API, płatne z salda pollen) |
| `edit <picture> <change...>` | Zmienia jedną rzecz na obrazie przez `codex` lub `antigravity`; oryginał zostaje bez zmian |
| `doctor` | Pokazuje dla każdego dostawcy, czy jest gotowy, co potrafi i ile kosztuje obraz |
| `vendor list` | Wyświetla zarejestrowanych dostawców i obsługiwane modele |

**Opcje `image generate`:**

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (pierwszy gotowy dostawca) \| `codex` \| `antigravity` \| `pollinations` \| `all` (porównanie) | `image.default_vendor`, w przeciwnym razie `auto` |
| `--size <size>` | Dowolne `WxH` z krawędziami podzielnymi przez 16, w zakresie 16–3840 i proporcją 1:3–3:1; akceptowane jest też `auto`. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Liczba obrazów (1..5) | `1` |
| `--output-dir <path>` | Katalog wyjściowy | `.agents/results/images/{timestamp}-{shortid}/` (z przyrostkiem `-compare` przy `--vendor all`) |
| `--allow-external-output` | Zezwala na ścieżki wyjściowe poza `$PWD` | `false` |
| `--model <name>` | Model dostawcy `pollinations`; `codex` i `antigravity` same wybierają swój model. | `flux` |
| `--timeout <duration>` | Timeout pojedynczego obrazu | `180s` |
| `-r, --reference <path>` | Obrazy referencyjne; opcję można powtarzać lub podać listę rozdzielaną przecinkami. `codex` przyjmuje do 5, `antigravity` do 3, `pollinations` żadnego. Każdy ≤5 MB PNG/JPEG/GIF/WebP (sprawdzany po magic bytes). | |
| `-y, --yes` | Pomija potwierdzenie kosztu | `false` |
| `--no-prompt-in-manifest` | Zapisuje SHA256 promptu zamiast tekstu źródłowego | `false` |
| `--dry-run` | Wypisuje plan i szacowany koszt; niczego nie uruchamia | `false` |
| `--output <format>` | Format wyjścia CLI: `text` \| `json` | `text` |

Każde uruchomienie zapisuje obok wygenerowanych obrazów `manifest.json` z dostawcą, modelem, promptem (lub hashem), rozmiarem, jakością i kosztem. Żadnego nie zastępuje: w folderze, który ma już taki plik, zapisuje `manifest-2.json`, `manifest-3.json` i tak dalej oraz wypisuje ścieżkę.

**Opcje `image edit`:** `--vendor auto|codex|antigravity` (`auto` bierze `codex`, potem `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` i `--output`, jak w `generate`. Wynik zapisywany jest jako `<name>-edit.<ext>` bez zastępowania plików; `pollinations` i `--vendor all` są odrzucane z kodem wyjścia 4. Dostawca rysuje cały obraz od nowa i wybiera rozmiar oraz format; zobacz [Edycja obrazu](../guide/image-generation.md#editing-a-picture).

**Przykłady:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Zmień jedną rzecz na obrazie; cup.png zostaje, out/cup-edit.png jest nowy
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Planuje, tworzy i renderuje krótkie filmy, materiały objaśniające i dema. `generate` tworzy brief, skrypt, specyfikację renderowania i manifest uruchomienia; przed wygenerowaniem prawdziwego MP4 potrzebna jest kompozycja i działający kompozytor.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` przyjmuje `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` i `--capture-stop duration:<seconds>|selector:<css>`. Demo korzysta z nagrania, które dostarczasz przez `--capture`; domyślne źródło to `--source file`, a `--source web --url <url>` jedynie dodaje URL jako kontekst (CLI nie otwiera ani nie nagrywa przeglądarki). `--polish` kieruje nagranie przez kompozycję `Demo`, w której dane osobowe są maskowane; bez tej opcji wynikowy plik MP4 to surowe, niezamaskowane nagranie. `--visual stock` wybiera dostawcę Pexels, gdy ustawiony jest jego klucz, a slajd jako materiał wizualny wymaga, aby `visual.ref` w skrypcie wskazywał istniejący katalog decka. `--output-dir` wybiera katalog główny uruchomienia, `--allow-external-output` zezwala na ścieżkę poza `$PWD`, `--max-usd` ustawia limit kosztu, `-y, --yes` pomija potwierdzenie kosztu, `--seed` stabilizuje dane planowania, `--timeout` ogranicza czas każdego wywołania dostawcy materiałów wizualnych lub muzyki, `--script` wstrzykuje `script.json` napisany przez agenta, a `--no-brief-in-manifest` zapisuje hash briefu zamiast jego tekstu. `--dry-run` kończy działanie po planowaniu. `--output text|json` steruje obudową odpowiedzi CLI. `--force` tworzy każdy obraz od nowa; bez tej flagi obrazy z wcześniejszego uruchomienia zostają, jeśli w żądaniu nic się nie zmieniło.

`doctor` sprawdza buforowany toolchain HyperFrames/MPT i przyjmuje `--install`, `--upgrade`, `--install-mpt` oraz `--install-strudel`. `provider list` raportuje dostępność dostawców i status kluczy. `compose` tworzy szkielet lub odświeża kompozycję uruchomienia i raportuje kontrakt autorstwa; `render` lintuje, renderuje i bada wynik. Brak kompozytora, kompozycji lub zależności toolchainu jest błędem. Jedynym trybem placeholdera jest ścieżka testowa `OMA_VIDEO_MOCK=1`; zwykłe uruchomienie nigdy nie zastępuje MP4 tekstem ani małym plikiem.

Pomyślne wyjście JSON zawiera `runDir`, `manifestPath`, `scriptPath` i `renderSpecPath`; manifest zapisuje wybranych dostawców, dane wejściowe i wygenerowane zasoby. Po `compose` opracuj wygenerowaną kompozycję zgodnie z jej `AUTHORING.md`, a następnie ponownie uruchom `render`. Jeśli klucz dostawcy jest niedostępny, uruchom `oma video doctor`; jeśli uruchomienie demo zatrzyma się z instrukcjami nagrywania, dostarcz nagranie przez `--capture`; jeśli renderowanie się nie powiedzie, przed ponowieniem napraw diagnostykę kompozycji.

### voice

Zamienia tekst w plik WAV albo plik audio w transkrypt z lokalną aplikacją Voicebox lub backendem VoiceStudio (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` przyjmuje `--profile`, `--output-file`, `--language`, `--engine`, `--force` i `--no-manifest`. Bez `--profile` bierze `voice.asset_profile`; `--language` i `--engine` działają tylko z Voicebox i nic nie jest odtwarzane. `transcribe` przyjmuje `--output-file`, `--language`, `--model` i `--force`. Bez `--output-file` wynik trafia do nowego folderu w `.agents/results/voice/`. Oba zapisują `manifest.json` i zostawiają istniejący plik, dopóki nie podasz `--force`. Voicebox odmawia, gdy brakuje modelu; VoiceStudio może pobrać wagi silnika mowy przy pierwszym użyciu.

### star

Dodaje gwiazdkę repozytorium oh-my-agent na GitHubie.

```text
oma star
```

Nie ma opcji. Wymaga zainstalowanego i uwierzytelnionego CLI `gh`. Dodaje gwiazdkę repozytorium `first-fluke/oh-my-agent`.

**Przykład:**
```bash
oma star
```

### describe

Opisuje polecenia CLI jako JSON do introspekcji w czasie działania.

```text
oma describe [command-path]
```

**Argumenty:**

| Argument | Wymagane | Opis |
|:---------|:---------|:-----------|
| `command-path` | Nie | Polecenie do opisania. Jeśli pominięte, opisuje program główny. |

**Co robi:** Wypisuje obiekt JSON z nazwą, opisem, argumentami, opcjami i podpoleceniami. Agenci AI używają go do poznania możliwości CLI. Ścieżki zapisuje się ze spacjami, na przykład `skill eval`; formy z dwukropkiem i inne usunięte formy zwracają `Unknown command`. `--json` jest akceptowane i nic nie zmienia, ponieważ odpowiedź to zawsze JSON.

**Przykłady:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Polecenia badań i artefaktów {#research-and-artifact-commands}

Te rodziny przydają się, gdy wynikiem jest artefakt badawczy, prezentacja lub raport. Opisy są tu celowo krótkie; powiązane przewodniki wyjaśniają workflow i sposoby odzyskiwania po błędach.

### intel suggest

Sugeruje pracę nad produktem na podstawie sygnałów rynkowych i sygnałów z repozytorium:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` dostarcza pełną konfigurację. Przy uruchomieniach jednorazowych `--topic`, `--target`, `--repos`, `--since` i `--last-commits` wybierają dane wejściowe. `--output-dir` steruje lokalnymi raportami, a `--fixture` dostarcza lokalny fixture JSON do deterministycznego przeglądu. `--create-issue` zgłasza zaakceptowanych kandydatów w GitHubie i wymaga skonfigurowanego celu oraz potwierdzenia; połącz je z `--base-repo <owner/name>`, aby wybrać repozytorium, a `--yes` stosuj tylko w zatwierdzonym kontekście automatyzacji. `--dry-run` i `--json` są bezpiecznymi ścieżkami inspekcji.

### market

Rodzina market przekazuje pracę rozpoznanemu nadrzędnemu silnikowi `last30days`. Zacznij od bramki i resolvera:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` zwraca kod 2 i propozycję przeformułowania dla pułapki słów kluczowych lub zbyt szerokich tematów; `--force` omija tę bramkę tylko wtedy, gdy użytkownik jawnie chce kontynuować. `market resolve` przyjmuje `--refresh` i `--offline`, a `market update` instaluje wersję last30days sprawdzoną przez OMA albo przenosi do niej zainstalowany silnik. Najpierw pyta; bez terminala albo z `--json` niczego nie instaluje bez `--yes`. `market run` przekazuje pozostałe argumenty rozpoznanemu silnikowi Pythona i dodaje `--save-dir` z `market.save_dir`, gdy podano temat. Przed wyborem flag upstream przeczytaj [Badania rynku](../guide/market-research.md); wynik `--help` należy do zarządzanego silnika i zmienia się wraz z wydaniem.

### docs

Użyj rodziny docs do sprawdzenia rozbieżności w dokumentacji. Polecenia służą do raportowania; `sync` wyświetla kandydatów dla agenta hosta i samo nie edytuje plików.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` sprawdza lokalne referencje i regeneruje `docs/generated/doc-refs.json`; `--urls-sync` czeka na opcjonalny przebieg URL `lychee`. `sync` domyślnie używa zmian staged, a następnie `HEAD~1..HEAD`, i emituje kandydatów `{doc, changedFiles, matchedRefs}`. `i18n` raportuje strukturalne rozbieżności między dokumentami źródłowymi a tłumaczeniami, a `lint` raportuje problemy stylu przetłumaczonego dokumentu (`cjk-em-dash`, `wrong-language`, `broken-bold`). Oba czytają `web/docs` i foldery Docusaurusa w `web/i18n`; inne miejsca podaje [`docs.i18n` w `oma-config.yaml`](../guide/configuration-reference.md). Sprawdzenie, które nie znajdzie żadnego dokumentu, kończy się błędem. Żadne z tych podpoleceń nie edytuje dokumentacji automatycznie.

### slide

`oma slide` działa na katalogu roboczym z fragmentami slajdów HTML 1920×1080. Minimalna ścieżka pracy wygląda tak:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

Bramka jakości raportuje przepełnienia, nakładanie się elementów i problemy z rozmiarem czcionki. Użyj `--slide <file>` do sprawdzenia pojedynczego slajdu i `--report-file <path>` z wyjściem JSON. Eksportuj dopiero po walidacji:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

Eksport PPTX jest eksperymentalny: tekst znajduje się w polach tekstowych nad obrazem każdego slajdu, a `--pictures-only` pozostawia cały tekst w obrazach. `slide import pptx <file>`, `slide asset fetch-video <url>` oraz `slide style list|preview|get <slug>` obsługują zasoby wejściowe i wykrywanie stylów. Decyzje autorskie oraz ograniczenia stałego obszaru opisuje [oma-slide](../guide/content-and-research.md#slides-and-presentations).

### scholar

Wyszukuje artykuły i metadane prac, a następnie weryfikuje sidecary przed udostępnieniem:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` może ograniczyć wyniki OpenAlex przez `--year-min` i dołączyć Semantic Scholar przez `--always-fallback`. `get --section` przyjmuje `statements`, `evidence`, `relations`, `artifacts` lub `citation`. `lint --lenient` obniża wiszące referencje między rekordami do ostrzeżeń; `--fail-on-warning` traktuje ostrzeżenia jako błąd CI. CLI przeszukuje jednocześnie Knows i OpenAlex, sięga po Semantic Scholar, gdy OpenAlex nic nie znajdzie, i pokazuje artykuł o tym samym tytule tylko raz; nie przesyła sidecarów upstream. `cite` wypisuje dla DOI lub `arXiv:<id>` wpis bibliograficzny BibTeX, APA albo IEEE (`--style`) z rekordu rejestru DOI; pole, którego tam brakuje, jest pomijane.

### explain

`/explain` to workflow służący do pisania. CLI renderuje szkic napisany przez ten workflow i weryfikuje wynik:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` zamienia szkic Markdown (plik albo stdin przez `-`) w jedną samodzielną stronę HTML zapisywaną w `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; inną ścieżkę wskazuje `--output-file`. Szkic zawiera wyłącznie treść: jeden panel na każdy nagłówek `## `, a w nim bloki komponentów (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). Renderer oblicza układ diagramów, rozkłada panele w wierszach i nakłada motyw (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` ustawia kontrolę tekstu; przy `strict` już jedno ostrzeżenie przerywa renderowanie. `components [name]` wypisuje składnię komponentu. `patch` podmienia jeden panel na podstawie szkicu osadzonego w stronie. `render --template sheet|doc` wybiera między siatką paneli a jedną kolumną ze spisem treści. `lint` sprawdza sam tekst szkicu, bez renderowania.

Przekaż plik albo `--input-dir`, nie oba naraz. Walidacja obejmuje kontrakt samowystarczalnego HTML i raportuje błędy maszynowo; nie ocenia poprawności objaśnienia. Zobacz [Objaśnianie kodu](../guide/code-explainer.md).

## Inspekcja stanu, modeli i pamięci {#state-model-and-memory-inspection}

Poniższe rodziny udostępniają trwały stan workflow oraz diagnostykę modeli i dostawców. W działaniach czyszczących preferuj `--dry-run`, a gdy wynik ma zostać użyty przez inny program, wybierz `--json`.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` wymienia decyzje, które przebieg `work`, `ultrawork` albo `oma-mode` powinien był zapisać, a nie zapisał; które były wymagane, pokazują jego potwierdzenia uruchomień. Z `--checkpoint` i `--instance` polecenie sprawdza jedną decyzję dowolnego workflow; punkty kontrolne workflow wyświetlisz przez `state decisions list <workflow>`. `state summary [session-id]` eksportuje podsumowanie sesji do magazynu koordynacji.

`state emit` zapisuje jedno zdarzenie [L1](../getting-started/glossary.md#l1-and-l2-memory) z jawną kategorią i metadanymi sesji. Decyzję wymaganą przez workflow odrzuca, gdy brakuje w niej `instanceId`, czyli informacji, czego dotyczy. `state migrate` przenosi starsze sesje do wybranego profilu. `state repair` naprawia nieprawidłowe pliki stanu. `state decisions list` i `state inject-log list|get` sprawdzają wymagane decyzje oraz wpisy audytu wstrzyknięć. `state trajectory` łączy zdarzenia L1 sesji z transkryptami sesji dostawców, w których działała. Wynikiem jest jeden rejestr, tura po turze, z promptami, odpowiedziami modelu, wywołaniami narzędzi, czasami trwania i zużyciem tokenów; `--open` wyświetla go w dashboardzie webowym pod adresem `/trajectory`. Transkrypty są odczytywane z magazynu sesji każdego dostawcy: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness i Cursor. Uwzględniane są `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` i `DSH_HOME`. Kiro zapisuje czas tylko dla promptów, a Cursor nie zapisuje ani czasu, ani wyników narzędzi, dlatego transkrypt Cursora jest pokazywany w całości, bez przycinania do sesji. Dostawca bez czytelnego transkryptu pojawia się tylko ze swoimi zdarzeniami L1. `state activate`, `state archive` i `state purge` są jawnymi działaniami; stare flagi działań boolowskich są odrzucane. Archiwizuj lub usuwaj dopiero po przejrzeniu dry-run, bo te polecenia zmieniają stan lokalny.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` porównuje rejestr z bieżącymi listami dostawców i może badać nowych kandydatów. `model probe` testuje jeden slug przez CLI dostawcy. `model propose` emituje łatkę `oma-config` `models:`; używaj `--write` tylko wtedy, gdy zamierzasz zmienić konfigurację. Dostępność dostawcy i limity mogą spowodować błąd badania, nawet gdy wpis rejestru jest prawidłowy.

### agent evidence commands

Natywne uruchomienia agentów korzystają z sekwencji opartej na dowodach:

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context`: ładuje kontekst wybrany przez graf dla roli.
- `agent begin`: rozpoczyna uruchomienie, wypisuje wygenerowany identyfikator uruchomienia i `claimPath` oraz ostrzega, gdy w tym checkoucie nie ma planu sesji.
- `agent verify`: wykonuje przypięte sprawdzenia (`--required`), zawęża je przez `--affected` albo uruchamia polecenie po `--`. Stdout wypisuje wyłącznie pokwitowania JSON; wyjście sprawdzeń trafia na stderr.
- `agent finish`: zapisuje zgłoszenie i przed podjęciem decyzji uruchamia brakujące lub nieaktualne sprawdzenia. Odrzuca plik zapisany przed `begin` lub `claimPath` innego uruchomienia, pozostawiając uruchomienie otwarte.
- `agent resume`: z `--dry-run` klasyfikuje każde zadanie jako `reused`, `ready` (z `due`: `recheck` lub `agent`), `running` lub `blocked`. Z `--no-agents` wykonuje należne ponowne sprawdzenia i rozstrzyga bez uruchamiania agentów. `--rerun-failed` ponownie uruchamia też nieudane sprawdzenia, mimo że żaden plik się nie zmienił. `--max-attempts <n>` (domyślnie `3`) ogranicza liczbę ponowień agenta dozwolonych przez plan.
- `agent restore <run-id> [files...]`: przywraca dostarczone pliki bajt po bajcie z kopii zapisanej podczas `finish`, zachowując kopię zastąpionej zawartości. `--dry-run` wypisuje JSON na stdout i diff na stderr bez zapisywania. Plik, którego obecnej zawartości wymaga inne zaakceptowane zgłoszenie, pozostaje bez zmian, chyba że wskażesz go jawnie.

Przekaż `--no-recheck` do `agent finish`, `agent resume` lub `agent spawn`, aby pominąć automatyczne sprawdzenia. W przeciwnym razie działają one z uprawnieniami wywołującego: poza piaskownicą agenta dla `spawn` i wewnątrz niej, gdy natywny agent sam wywołuje `finish`. `agent verify`, `agent finish`, `agent restore` i `agent resume` przyjmują `--project-root <path>`, aby wskazać inny projekt.

Kształt planu i zgłoszenia opisuje [Wyniki agenta i wznawianie](../guide/agent-results-and-resume.md). Te polecenia służą kontraktowi wykonania OMA; zwykła praca może korzystać z `agent spawn` lub `agent review`.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` przyjmuje `all` (domyślnie), `sessions` lub `serena`. `--max-age <duration>` wymaga jednostki, na przykład `50d`; `0` wyłącza przycinanie według wieku. Podczas przycinania sesji `memory gc` usuwa również kopie dostarczonych plików i migawki drzewa roboczego wymieniane wyłącznie przez uruchomienia usuniętych sesji (`prunedRunFiles` w JSON); same rekordy uruchomień pozostają.

`memory keys` konfiguruje połączenie Honcho lub dane uwierzytelniające embeddingów; `--dry-run` pokazuje miejsca docelowe bez odczytu ani zapisu kluczy. `memory setup` przygotowuje punkt końcowy AgentMemory i może opcjonalnie wykonać `--install` lub `--start`. `memory daemon` i `memory service` zarządzają lokalnym procesem lub integracją usługi systemowej. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` i `memory gc` są działaniami konserwacyjnymi; przed ich zastosowaniem sprawdź ich JSON lub wynik dry-run. Kopia zapasowa obejmuje `~/.agentmemory`, a jeśli AgentMemory trzyma swój magazyn w innym folderze, także ten folder jako `data-dir/`.

[Przenoszenie pracy między urządzeniami](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) jest domyślnie wyłączone. Przechowuj dane uwierzytelniające urządzeń poza repozytorium. `oma memory hub scope --namespace <id>` pokazuje, z którą kopią roboczą i konkretną gałęzią zostanie powiązana praca, oraz uwzględnia opcjonalną zmienną `OMA_HANDOFF_WORK`. Na hoście bramy uruchom `oma memory hub serve` za prywatnym serwerem proxy HTTPS w sieci tailnet. Brama nasłuchuje tylko na interfejsie pętli zwrotnej. Przed otwarciem CLI innego dostawcy uruchom `oma memory hub sync`, aby wymienić podsumowania oczyszczone z danych wrażliwych i zachować je w lokalnej pamięci podręcznej jako wskazówki.

## Zarządzanie umiejętnościami {#skill-management}

### Wybór polecenia dla umiejętności {#choosing-a-skill-command}

Zacznij od poleceń offline. Polecenia oznaczone jako **na żywo** wywołują modele przez skonfigurowane CLI dostawców, co zużywa limit lub kosztuje pieniądze; większość z nich wypisuje podgląd kosztu i prosi o potwierdzenie, chyba że podasz `--yes`.

| Cel | Polecenie | Wywołania modeli | Zapisuje | Warunek wstępny |
|:-----|:--------|:------------|:-------|:-------------|
| Sprawdzenie nakładania się opisów umiejętności | `oma skill audit` | Brak | Nic | Zainstalowane umiejętności |
| Lint autorstwa SKILL.md | `oma skill lint [--skill <id>]` | Brak | Nic | Zainstalowane umiejętności |
| Odtworzenie zapisanych werdyktów użyteczności | `oma skill eval --skill <id>` (mock, domyślnie) | Brak | Nic | Fixture zadań w `.agents/eval/<id>/` z zapisanymi `_rollouts/`; do podjęcia decyzji co najmniej 5 zadań możliwych do oceny |
| Pomiar użyteczności umiejętności | `oma skill eval --skill <id> --live [--record]` | **Na żywo**: wariant baseline i treatment dla każdego zadania (powtarzane przy `--trials`) oraz wywołania sędziego | `_rollouts/` tylko z `--record` | Fixture zadań |

Wyniki „no coverage” lub „insufficient” opisuje [Rozwiązywanie problemów](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Sprawdza zainstalowane umiejętności pod kątem nakładających się opisów, ogólnej specjalizacji typu black hole i spadku jakości routingu przy dużej bibliotece.

```text
oma skill audit [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--json` | Wyjście JSON dla CI/CD |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Co sprawdza:**
- **Podobieństwo opisów parami**: podobieństwo cosinusowe TF-IDF między każdą parą zainstalowanych umiejętności. Ostrzega od ≥ 60%, kończy się błędem od ≥ 75%.
- **Wykrywanie black hole**: oznacza umiejętność, której średnie podobieństwo do wszystkich innych jest dodatnim odstępstwem (≥ średnia + 1,5 × odchylenie standardowe), co wskazuje na zbyt ogólny opis mogący przejąć routing.
- **Spadek jakości wraz z rozmiarem biblioteki**: ostrzega, gdy zainstalowano ponad 60 umiejętności (dokładność routingu spada logarytmicznie wraz ze wzrostem biblioteki).
- **Kontrola skupienia**: ostrzega, gdy umiejętność rozrasta się w pakiet — ponad 20 dokumentów referencyjnych (pliki `.md` poza `SKILL.md`, z wyłączeniem drzew vendored) lub treść `SKILL.md` przekracza 25 000 znaków. Skupione umiejętności działają lepiej niż pakiety (SkillsBench, arXiv:2602.12670); rozwiązaniem jest podział, nie usunięcie.

**Kody wyjścia:** `0`, gdy wszystkie wyniki są w paśmie ostrzeżeń lub nie ma wyników; `1`, gdy co najmniej jedna para jest w paśmie błędu.

**Przykłady:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Wykrywa problemy autorskie pojedynczej umiejętności: wady jakościowe wewnątrz jednego `SKILL.md`, podczas gdy `skill audit` sprawdza relacje *między* umiejętnościami. Opiera się na taksonomii problemów umiejętności z arXiv:2607.01456 (ponad 99% rzeczywistych plików SKILL.md zawiera co najmniej jeden problem).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--skill <id>` | Lintuje jedną umiejętność |
| `--json` | Wyjście JSON dla CI/CD |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Problemy:**

| Problem | Ważność | Znaczenie |
|:------|:---------|:--------|
| `missing-name` | fail | brak `name` we frontmatter lub pusta wartość |
| `missing-description` | fail | brak `description` we frontmatter lub pusta wartość — zależy od niego routing |
| `weak-description` | warn | opis krótszy niż 40 znaków — zbyt ubogi, by na nim routować |
| `body-too-long` | warn | Treść SKILL.md przekracza 500 wierszy — przenieś szczegóły do `resources/` za mechanizmem stopniowego ujawniania |
| `template-placeholder` | warn | pozostawiony tekst `{Placeholder}` poza fragmentami kodu |
| `broken-reference` | fail | odwołuje się do nieistniejącego pliku w `resources/`, `config/`, `scripts/` lub `assets/` |
| `verbose-description` | warn | opis dłuższy niż 350 znaków — zostaw w nim wyzwalacze routingu i wykluczenia, a szczegóły działania przenieś do referencji |
| `malformed-frontmatter` | fail | SKILL.md nie zaczyna się od poprawnego mapowania frontmatter YAML |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | umiejętność wybrana przez `--skill` nie jest katalogiem, nie ma SKILL.md lub nie da się jej odczytać |

**Kody wyjścia:** `0`, gdy nie ma problemu o ważności fail; `1`, gdy występuje co najmniej jeden problem fail.

**Przykłady:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Mierzy użyteczność pojedynczej umiejętności: czy jej załadowanie rzeczywiście poprawia wyniki zadań odłożonych do testu? To odpowiednik `skill audit` po stronie *użyteczności* (tamto polecenie mierzy nakładanie się granic opisów). Tam, gdzie `audit` pyta „czy dwie umiejętności się dublują?”, `eval` pyta „czy ta umiejętność pomaga?”.

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Opcje:**

| Flaga | Opis |
|:-----|:-----------|
| `--skill <id>` | Umiejętność lub workflow do oceny (prosta nazwa, bez separatorów ścieżki). Domyślnie `_all`. |
| `--mock` | Odtwarza zapisane rollouts z `_rollouts/` (domyślnie; deterministyczne, bez dispatchu LLM). Bezpieczne dla CI. |
| `--live` | Dispatch agenta na żywo — dla każdego zadania uruchamia dwa warianty (baseline i treatment) przez wewnętrzny dispatch. Pokazuje podgląd kosztu i pyta o potwierdzenie, chyba że podano `--yes`. |
| `--against <path>` | Uruchamia też inne `SKILL.md` albo folder, który je zawiera, i porównuje teksty. Wymaga `--live` i `--skill`. |
| `--record` | Zapisuje przechwycone rollouts na żywo (w tym werdykty sędziego) w `_rollouts/` do przyszłego odtwarzania `--mock`. Ma znaczenie tylko z `--live`. |
| `--yes` | Pomija pytanie o potwierdzenie podglądu kosztu. Ma znaczenie tylko z `--live`. |
| `--task-dir <path>` | Nadpisuje katalog fixture zadań (musi znajdować się w katalogu głównym workspace). Domyślnie: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Ogranicza liczbę ocenianych zadań (stosowane w deterministycznej kolejności sortowania). |
| `--trials <n>` | Powtarza każdy wariant n razy w naprzemiennej kolejności (1–10; tylko z `--live`). |
| `--neg-transfer` | Dodatkowo próbkuje sąsiednie zadania z tej samej domeny, aby wykryć transfer negatywny (domyślnie wyłączone). |
| `--routing` | Mierzy aktywację: którą zainstalowaną umiejętność model załadowałby dla każdego zadania (`--live` mierzy; mock odtwarza nagranie). |
| `--require-coverage` | Kończy się niezerowo, gdy znaleziono mniej niż 5 zadań (zapobiega cichemu sukcesowi w CI). |
| `--json` | Wyjście JSON dla CI/CD |
| `--output <format>` | Format wyjścia (`text` lub `json`) |

**Jak to działa:**

Dla każdego fixture zadania w `.agents/eval/<skill>/`:
1. **Wariant baseline** — prompt zadania jest wysyłany bez załadowanej umiejętności.
2. **Wariant treatment** — `SKILL.md` zostaje dodany przed promptem, a następnie prompt jest wysyłany. Pliki umiejętności leżą w folderze, który podaje prompt.
3. Każdy wariant jest oceniany przez własny checker (domyślnie judge; assert lub regex dla deterministycznych ustawień; command dla zadań, które zmieniają projekt).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Decyzje:**

| Decyzja | Warunek |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` przy co najmniej 2 próbach i 95% przedziale powyżej zera |
| `warn` | `utilityLift > 0%`, ale za mało na `pass` |
| `fail` | `utilityLift ≤ 0%` (kod wyjścia 1) |
| `insufficient` | Mniej niż 5 zadań możliwych do oceny (kod wyjścia 1 tylko z `--require-coverage`) |

**Zalecany tryb:** Użyj `--live` z checkerami judge, aby zmierzyć rzeczywistą użyteczność umiejętności. Użyj `--mock`, aby odtwarzać zapisane werdykty judge offline lub uruchamiać deterministyczne kontrole kontraktu `assert`/`regex`.

**Wybór trybu:** o trybie decydują wyłącznie flagi. Uruchomienie jest na żywo tylko po podaniu `--live`; domyślnie działa odtwarzanie mock. Żadna zmienna środowiskowa tego nie nadpisuje, więc nie umieszczaj `--live` w poleceniach CI.

**Kody wyjścia:** `0` dla pass lub warn; `1` dla fail albo insufficient z `--require-coverage`.

**Przykłady:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

Format fixture `.agents/eval/` i typy checkerów opisuje przewodnik [Ocena użyteczności umiejętności](../guide/skill-eval.md).

---

### help

Wyświetla informacje pomocy.

```text
oma help
```

Wyświetla pełny tekst pomocy ze wszystkimi dostępnymi poleceniami.

### version

Wyświetla numer wersji.

```text
oma version
```

Wypisuje bieżącą wersję CLI i kończy działanie.

---

## Rozwiązywanie problemów {#troubleshooting}

| Objaw | Przyczyna | Rozwiązanie |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Krótki alias (`viz`, `s`, `img`), forma z dwukropkiem (`agent:spawn`, `memory:init`) lub forma mnoga `skills audit` / `lint` / `eval` | Użyj kanonicznej ścieżki z sekcji [Aliasy i usunięte formy zapisu](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Podpolecenie o zmienionej nazwie, takie jak `vault rm`, `search api <url>` lub `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (także `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | Nazwa opcji została zmieniona | Użyj formy wypisanej w komunikacie: `--project-root`, `--session-id`, `--timeout`, `--expires-after` lub `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Opcja czasu trwania, taka jak `--expires-after` lub `--max-age`, otrzymała samą liczbę | Dodaj jednostkę, na przykład `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | Wartość `--every` nie jest czystym krokiem cron | Sprawdź podgląd przez `--dry-run`, a następnie dodaj `--accept-rounded` lub użyj `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` uruchomiono bez kontraktu | Dodaj `--gate`, `--budget-minutes`, `--end` lub `--description` |

Problemy z instalacją, dostawcami, hookami i harmonogramami opisuje przewodnik [Rozwiązywanie problemów](../guide/troubleshooting.md).

---

## Zmienne środowiskowe {#environment-variables}

| Zmienna | Opis | Używane przez |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Ustaw `json`, aby JSON był domyślnym wyjściem; jawne `--output text` ma pierwszeństwo | Polecenia korzystające ze wspólnych opcji `--json` / `--output` |
| `MEMORIES_DIR` | Nadpisuje ścieżkę katalogu pamięci | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Obniża 25-sekundowy budżet bramki zatrzymania ustawiany przez `oma goal set --gate` | hook Stop trybu trwałego |

`oma skill eval` nie ma zmiennej środowiskowej nadpisującej tryb; uruchomienie na żywo włącza wyłącznie `--live`.

---

## Aliasy i usunięte formy zapisu {#aliases}

`oma` to jedyny alias: krótka nazwa pliku wykonywalnego dla `oh-my-agent`; oba są instalowane z pakietem.

Starsze formy zapisu są odrzucane z błędem `Unknown command`, `Unexpected argument` lub `Removed option`. Używaj formy kanonicznej:

| Stara forma | Użyj |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Formy z dwukropkiem, takie jak `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Brak zamiennika: usunięto odczyt historii Gemini CLI; Antigravity ma własny (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Podaj URL bezpośrednio w kliencie MCP |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) lub `--max-age <duration>` (`memory gc`) |

To, co starsze wersje zapisały w harmonogramach, plikach MCP i hookach Git, nadal działa: `schedule:run`, `bridge`, `serena check`, `serena reap` i `serena daemon:gc` są wciąż rozpoznawane.
