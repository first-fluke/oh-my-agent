---
title: "Opcje CLI"
description: Referencja opcji CLI oma — flagi globalne, kontrola wyjścia, zmienione nazwy, opcje poszczególnych poleceń, kody wyjścia oraz rejestr generowany z oma describe.
---

# Opcje CLI

## Szybka referencja {#quick-reference}

| Chcę... | Użyj |
|:-------------|:----|
| Uruchomić bez pytań | `-y` / `--yes` (honorowane są też `OMA_YES=1` i `CI=true`); `oma update --ci` daje zwykłe, nieinteraktywne wyjście |
| Otrzymać JSON | `--json`, `--output json` lub `OH_MY_AG_OUTPUT_FORMAT=json`. Wyjątki opisuje sekcja [Opcje wyjścia](#output-options) |
| Działać na instalacji globalnej | `-g` / `--global` lub `OMA_INSTALL_GLOBAL=1`; `OMA_HOME` przenosi katalog główny przechowywania globalnego |
| Podejrzeć zmiany przed ich wprowadzeniem | `--dry-run` tam, gdzie polecenie je wymienia. Zobacz [Które polecenia obsługują JSON](#commands-supporting-json-output) |
| Zobaczyć flagi polecenia | `oma <command> --help`, `oma describe "<command>"` lub [rejestr](#complete-public-option-registry) na końcu tej strony |
| Naprawić skrypt, który przestał działać po aktualizacji | [Zmienione nazwy poleceń i opcji](#renamed-commands-and-options) |
| Rozgałęzić skrypt w zależności od błędu | [Kody wyjścia](#exit-codes) |

---

## Opcje globalne {#global-options}

Te opcje są dostępne dla głównego polecenia `oma` / `oh-my-agent`:

| Flaga | Opis |
|:-----|:-----------|
| `-g, --global` | Działa na globalnej instalacji OMA (`~/.oma/.agents/` lub `$OMA_HOME/.agents/`) zamiast na `<cwd>/.agents/` |
| `-y, --yes` | Pomija pytania, gdy wybrane polecenie obsługuje potwierdzenie; kontrole bezpieczeństwa danego polecenia nadal obowiązują. Honoruje też `OMA_YES=1` i `CI=true` |
| `-V, --version` | Wypisuje numer wersji i kończy działanie |
| `-h, --help` | Wyświetla pomoc dla polecenia |

Wszystkie podpolecenia obsługują również `-h, --help`, aby wyświetlić własny tekst pomocy.

`--global` ustawia katalog główny instalacji dla całego procesu, więc `install`, `update`, `link` i `uninstall` używają instalacji globalnej niezależnie od bieżącego katalogu:

| Tryb | Jak go wybrać | Położenie `.agents/` |
|:-----|:-----------------|:--------------------|
| Projekt (domyślnie) | nic | `<cwd>/.agents/` |
| Globalny | `--global` lub `OMA_INSTALL_GLOBAL=1` | `$OMA_HOME/.agents/` (domyślnie `~/.oma/.agents/`) |

`OMA_HOME=<abs-path>` zmienia katalog główny przechowywania globalnego; musi to być ścieżka bezwzględna. Instalacje projektowe nadal używają cwd. Uruchom `oma home --json`, aby wyświetlić rozpoznane lokalizacje, oraz `oma home migrate --dry-run`, aby podejrzeć migrację starszych danych. Zobacz [Instalacja globalna](../guide/global-install.md).

---

## Zmienione nazwy poleceń i opcji {#renamed-commands-and-options}

Ścieżki poleceń używają spacji, a nie dwukropków, a kilka poleceń i opcji zmieniło nazwy. Stare formy są odrzucane, a nie traktowane jako aliasy:

- Stare polecenie kończy się błędem `Unknown command: ... Use oma --help.` lub `Unexpected argument for oma <group>. Use oma <replacement>.`
- Same nazwy grup `state` i `stats` wyświetlają teraz pomoc grupy zamiast uruchamiać polecenie.
- Stara opcja kończy się błędem `Removed option <old>. Use <new>.`; usunięte flagi akcji `state` i `stats` kończą się błędem `Removed option <old>. Use an explicit action; see oma --help.`

To, co starsze wersje zapisały w harmonogramach, plikach MCP i hookach Git, nadal działa: `schedule:run`, `bridge`, `serena check`, `serena reap` i `serena daemon:gc` są wciąż rozpoznawane.

| Stare polecenie | Użyj teraz |
|:------------|:--------|
| dowolna ścieżka z dwukropkiem `a:b` (`agent:spawn`, `state:emit`, ...) | ścieżka rozdzielona spacjami (`agent spawn`, `state emit`) |
| `hook --vendor ...` | `hook run --vendor ...` |
| `intel run` | `intel suggest` |
| `state`, `state:get <id>` | `state list`, `state get <id>` |
| `state --activate` / `--archive` / `--purge` | `state activate` / `state archive` / `state purge` |
| `state:required-decisions` | `state decisions list` |
| `state:inject-log ... --entry <file>` | `state inject-log list`, `state inject-log get <session-id> <file>` |
| `stats`, `stats --reset` | `stats get`, `stats reset` |
| `memory:retry-drain` | `memory retry drain` |
| `vault rm` | `vault delete` |
| `search api <url>`, `search rss <url>` | `search api fetch <url>`, `search rss fetch <url>` |
| `search api:search`, `search rss:google` | `search api search`, `search rss google` |
| `skills audit` / `lint` / `eval` | `skill ...` (liczba pojedyncza) |
| `slide new`, `slide viewer` | `slide create`, `slide preview` |
| `slide pdf` / `png` / `pptx` | `slide export pdf` / `png` / `pptx` |
| `slide import-pptx`, `slide fetch-video`, `slide styles ...` | `slide import pptx`, `slide asset fetch-video`, `slide style ...` |
| `image list-vendors`, `video list-providers` | `image vendor list`, `video provider list` |
| `schedule:add`, `schedule:remove` | `schedule create`, `schedule delete` |
| `verify <agent-type>` | `verify agent <agent-type>` |

| Stara opcja | Użyj teraz |
|:-----------|:--------|
| `-m, --model <vendor>` | `--vendor <vendor>` |
| `-r, --root <path>` | `--project-root <path>` |
| `--sid`, `--session` | `--session-id <id>` |
| `--format <fmt>` | `--output <format>` (`search media --format` pozostaje bez zmian) |
| `--out <dir>`, `--out-dir` | `--output-dir <path>` |
| `--out <file>`, `--out-file` | `--output-file <path>`; `--report-file <path>` w `slide validate` i `explain validate` |
| `--dir` | `--workspace <path>` w poleceniach `slide`, `--output-dir <path>` w `slide create`, `--input-dir <path>` w `explain validate` |
| `--max` | `--limit <n>` w `scholar search` |
| `--allow-external-out` | `--allow-external-output` |
| `--timeout <seconds>`, `--timeout <ms>`, `--timeout-minutes` | `--timeout <duration>` (`30s`, `2m`). Jednostka jest wymagana tam, gdzie stara wartość była w milisekundach lub minutach |
| `--max-age-days` | `--max-age <duration>`; `--expires-after <duration>` w `schedule create` |

---

## Opcje wyjścia {#output-options}

Wiele poleceń obsługuje wyjście maszynowe dla potoków CI/CD i automatyzacji. Wyjście JSON można zażądać na trzy sposoby.

### 1. Flaga --json

```bash
oma stats get --json
oma doctor --json
oma cleanup --json
```

Flaga `--json` jest dostępna tylko na ścieżkach, które ją wymieniają. Nie wyciągaj wniosków z samej rodziny poleceń: na przykład końcowe ścieżki `image`, `video` i `slide` udostępniają `--output` tam, gdzie wymienia je rejestr, a `search` zawsze wypisuje JSON.

### 2. Flaga --output

```bash
oma stats get --output json
oma doctor --output text
```

W większości poleceń `--output` przyjmuje `text` lub `json`. Zapewnia tę samą funkcję co `--json`, ale pozwala też jawnie zażądać wyjścia tekstowego, co przydaje się, gdy zmienna środowiskowa jest ustawiona na `json`.

**Walidacja:** Jeśli podano nieprawidłowy format, CLI zgłasza: `Invalid output format: {value}. Expected one of text, json`.

### 3. Zmienna środowiskowa OH_MY_AG_OUTPUT_FORMAT

```bash
export OH_MY_AG_OUTPUT_FORMAT=json
oma stats get # outputs JSON
oma doctor # outputs JSON
oma retro # outputs JSON
```

Ustaw tę zmienną środowiskową na `json`, aby JSON był domyślnym formatem w poleceniach, które go obsługują. Rozpoznawane jest tylko `json`; każda inna wartość jest ignorowana, a wyjście pozostaje tekstowe.

### Jak wybierany jest format {#how-the-format-is-chosen}

Flaga w wierszu poleceń wygrywa ze zmienną środowiskową. Podanie jednocześnie `--json` i `--output` z wartością inną niż JSON jest błędem, a nie regułą pierwszeństwa.

| Podajesz | Zmienna nieustawiona | `OH_MY_AG_OUTPUT_FORMAT=json` |
|:---------|:---------------|:------------------------------|
| nic | tekst | JSON |
| `--json` lub `--output json` | JSON | JSON |
| `--output text` | tekst | tekst |
| `--json --output text` | błąd: `--json conflicts with --output. Choose one output format.` | ten sam błąd |

Niektóre polecenia używają własnych wartości formatu:

| Polecenia | Kontrola formatu |
|:---------|:---------------|
| `search ...` | Zawsze JSON; `--pretty` dodaje tylko wcięcia. `search providers` i `search web` przyjmują też `--json` |
| `describe` | Zawsze JSON |
| `image ...`, `video ...` | `--output text\|json` (domyślnie `text`) |
| `slide validate` | `--output json\|concise` (domyślnie `concise`) |
| `explain validate` | `--output concise\|json` (domyślnie `concise`) lub `--json` |
| `hook probe` | `--output text\|md\|json` |

### Które polecenia obsługują JSON {#commands-supporting-json-output}

Każde polecenie przyjmujące `--json` lub `--output` zgłasza `supportsJsonOutput: true` w `oma describe`, a [rejestr](#complete-public-option-registry) na końcu tej strony wymienia flagi dla każdej ścieżki. Polecenia, które zawsze wypisują JSON bez flagi (większość podpoleceń `search`), nie są oznaczone; `describe` przyjmuje `--json` i jest oznaczone. Aby wyświetlić te ścieżki z poziomu CLI:

```bash
oma describe | jq -r '.. | objects | select(.supportsJsonOutput? == true) | .path'
```

W ten sam sposób użyj `select(.supportsDryRun? == true)`, aby znaleźć polecenia z `--dry-run`.

---

## Opcje poszczególnych poleceń {#per-command-options}

### install

```text
oma install [--preset <name>] [--web-search <provider>] [--code-intelligence <provider>] [--semantic-memory <provider>] [--honcho-url <url>] [--honcho-workspace <id>]
```

`--preset` wybiera preset instalacyjny z [Presety](../getting-started/installation.md#presets): pakiet rolowy (`all`, `engineer`, `researcher`, `marketing`) albo starszą nazwę dotyczącą tylko umiejętności (`fullstack`, `frontend`, `research`, `content` itd.). Zastępuje interaktywne pytanie o preset oraz nieinteraktywne domyślne `all`. Pakiety rolowe wstępnie wypełniają umiejętności, wybór przeglądarki DevTools i dostawcę code intelligence (`oma-code`) oraz są zapisywane jako `preset:` na najwyższym poziomie w `.agents/oma-config.yaml`, aby `oma update` mógł je ponownie zastosować; starsze nazwy wybierają tylko umiejętności i nie są zapisywane jako `preset:`. Nieznane nazwy, puste wartości i `custom` kończą się błędem przed instalacją; indywidualny wybór korzysta z interaktywnego menu Custom. Obie warstwy zachowują pliki współdzielone runtime'u, definicje workflowów i agentów, hooki oraz zachowane umiejętności. Tymczasowe ładowanie instrukcji jednej umiejętności opisuje [Wybierz konfigurację](../getting-started/choose-setup.md).

Instalator interaktywny zapisuje ustawienia wybranego dostawcy w `.agents/oma-config.yaml`. Wybór DevTools przeglądarki i odwołanie do sejfu z `oma memory keys` podlegają tej samej zasadzie, a wybór vendorów CLI i `oma model propose --write` – gdy nie ma `oma-config.yaml`. Flagi dostawców wybierają integracje wyszukiwania w sieci, inteligencji kodu i pamięci semantycznej; `--honcho-url` i `--honcho-workspace` konfigurują usługę pamięci Honcho po wybraniu tego dostawcy. Główna flaga `-y, --yes` działa, gdy przebieg instalacji prosi o potwierdzenie.

### doctor

```text
oma doctor [--json] [--output <format>] [--profile]
```

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--json` | Emituje JSON zamiast sformatowanego tekstu. | `false` |
| `--output <format>` | Jawny format wyjścia (`text` lub `json`). Zobacz [Opcje wyjścia](#output-options). | `text` |
| `--profile` | Wyświetla macierz zdrowia profilu (rozpoznany slug modelu, CLI i status uwierzytelnienia każdego agenta z aktywnego `model_preset` oraz nadpisań `agents:`). Zobacz [Modele per agent](../guide/per-agent-models.md). | `false` |

Z `--json` raport ma pola najwyższego poziomu `ok` i `issues`, a `doctor` kończy się kodem `1`, gdy `issues` jest większe od zera.

### update

```text
oma update [-f | --force] [--with-new-skills] [--ci] [-y | --yes] [--all] [--vendor <vendors>] [--preset <name>]
oma update mcp [-y | --yes] [--ci] [--all] [--vendor <vendors>] [--preset <name>]
```

| Flaga | Skrót | Opis | Domyślnie |
|:-----|:------|:-----------|:--------|
| `--force` | `-f` | Nadpisuje dostosowane przez użytkownika pliki konfiguracji podczas aktualizacji. Dotyczy: `oma-config.yaml`, `mcp.json`. Bez tej flagi pliki pozostają bez zmian. Katalogi `stack/` są zachowywane zarówno z flagą, jak i bez niej. | `false` |
| `--with-new-skills` | | Instaluje umiejętności dodane do rejestru od bieżącej instalacji. Gdy flagi brak, decyduje zapisany preset instalacyjny (`all` zachowuje nowe umiejętności; wyselekcjonowane pakiety rolowe nie). | `false`, chyba że zapisany preset to `all` |
| `--ci` | | Uruchamia nieinteraktywny tryb CI. Pomija wszystkie pytania o potwierdzenie i używa zwykłego wyjścia konsoli zamiast spinnerów i animacji. Wymagane w potokach CI/CD bez stdin. | `false` |
| `--yes` | `-y` | Pomija pytania. Nie tworzy brakujących katalogów dostawców, chyba że użyto `--all` lub `--vendor`. | `false` |
| `--allow-downgrade` | | Zastępuje nowsze zainstalowane zasoby wydaniem tego starszego CLI. Bez tej flagi `oma update` najpierw aktualizuje CLI i zatrzymuje się albo kończy z błędem i poleceniem do wykonania, nie zapisując zasobów (w trybie interaktywnym może zamiast tego poprosić o potwierdzenie). | `false` |
| `--all` | | Tworzy lub aktualizuje wszystkich obsługiwanych dostawców zakresu projektu. | `false` |
| `--vendor <vendors>` | | Tworzy lub aktualizuje listę dostawców rozdzielaną przecinkami, np. `claude,qwen`. | Tylko istniejące katalogi dostawców |
| `--preset <name>` | | Preset instalacyjny do ponownego zastosowania i zapisania: `all`, `engineer`, `researcher` lub `marketing`. Bez niego `oma update` ponownie odczytuje zapisany `preset:` dla polityki nowych umiejętności, a `oma update mcp` ponownie stosuje jego wybór przeglądarki, gdy nie zapisano wyboru przeglądarki. Starsze nazwy dotyczące tylko umiejętności nie są tu akceptowane. | Zapisany `preset:` (brak, jeśli nie ustawiono) |

`oma update mcp` używa tych samych opcji `--yes`, `--ci`, `--all`, `--vendor` i `--preset` przy wyborze serwerów MCP przeglądarki. Nie używa `--force` ani `--with-new-skills`. Polecenie synchronizuje też wpis MCP dla `providers.code_intelligence`.

Zapisany (lub nowo przekazany) pakiet rolowy decyduje też o polityce nowych umiejętności przy `oma update`, gdy brakuje `--with-new-skills`: `all` zachowuje umiejętności dodane w wydaniu, natomiast wyselekcjonowane pakiety (`engineer`, `researcher`, `marketing`) nie. Jawna flaga `--with-new-skills` instaluje nowe umiejętności z wydania dla każdego pakietu.

**Działanie z --force:**
- `oma-config.yaml` jest zastępowany domyślną wersją z rejestru.
- `mcp.json` jest zastępowany domyślną wersją z rejestru.
- Katalog backendu `stack/` (zasoby zależne od języka) jest zastępowany.
- Wszystkie pozostałe pliki są aktualizowane niezależnie od tej flagi.

**Działanie z --ci:**
- Brak `console.clear()` przy starcie.
- `@clack/prompts` zostaje zastąpione zwykłym `console.log`.
- Pytania o wykrycie konkurencyjnych narzędzi są pomijane.
- Błędy są zgłaszane jako wyjątki zamiast wywołania `process.exit(1)`.

**Zakres dostawców:**
- `oma update` aktualizuje tylko katalogi dostawców, które już istnieją.
- `oma update --yes` używa tego samego zakresu dostawców bez pytań.
- `oma update --all` tworzy lub aktualizuje wszystkich obsługiwanych dostawców zakresu projektu.
- `oma update --vendor claude,qwen` tworzy lub aktualizuje tylko wymienionych dostawców.

### stats

```text
oma stats get [--json | --output <format>]
oma stats reset [--json | --output <format>]
```

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--json` | Emituje JSON. `stats get` wypisuje obiekt metryk; `stats reset` wypisuje `{"reset":true}`. | `false` |
| `--output <format>` | Emituje `text` lub `json`. | `text` |

`oma stats reset` jest poleceniem resetowania; `oma stats get --reset` kończy się błędem `Removed option --reset`.

:::note
`stats get` nie jest tylko do odczytu. Każde wywołanie liczy się jako sesja i dodaje diff ostatnich 10 commitów do skumulowanych liczników plików i wierszy w `.agents/state/metrics.json`, więc nie odpytuj go cyklicznie.
:::

### retro

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--compare` | Porównuje bieżące okno czasowe z poprzednim o tej samej długości. Pokazuje metryki delta (np. commity +12, dodane wiersze -340). | `false` |

**Format argumentu window:** liczba, po której następuje `h`, `d` lub `w`.
- `24h`: 24 godziny
- `7d`: 7 dni
- `2w`: 2 tygodnie
- Pominięcie oznacza wartość domyślną (7 dni)

Miesiące nie są obsługiwane: `oma retro 1m` kończy się błędem `Invalid window: 1m. Use: 24h, 7d, 14d, 30d, 2w`.

### cleanup

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

| Flaga | Skrót | Opis | Domyślnie |
|:-----|:------|:-----------|:--------|
| `--dry-run` | | Tryb podglądu. Wyświetla elementy do wyczyszczenia, ale niczego nie zmienia. Kod wyjścia 0 niezależnie od wyników. | `false` |

**Co zostaje wyczyszczone:**
1. Osierocone pliki PID: `/tmp/subagent-*.pid`, gdy wskazany proces już nie działa.
2. Osierocone pliki dziennika: `/tmp/subagent-*.log` odpowiadające nieaktywnym PID-om.

### agent spawn

```text
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

| Flaga | Skrót | Opis | Domyślnie |
|:-----|:------|:-----------|:--------|
| `--resumed-from` | — | Łączy ponowienie z poprzednim identyfikatorem uruchomienia. | |
| `--fallback-vendors` | — | Jawny, uporządkowany łańcuch dostawców fallbacku rozdzielony przecinkami. | |
| `--task-id` | — | ID zadania z planu sesji. | ID agenta |
| `--vendor` | — | Nadpisanie dostawcy CLI. `--help` wymienia `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` i `pi`. | Rozpoznany z konfiguracji |
| `--workspace` | `-w` | Katalog roboczy agenta. Jeśli opcję pominięto lub podano `.`, pierwszy istniejący typowy folder tej roli, np. `apps/web`, a jeśli go nie ma, bieżący katalog. | Wykryty automatycznie lub `.` |
| `--isolation` | — | Tryb izolacji: `worktree` tworzy git worktree przy każdym uruchomieniu; domyślnie `none`. | `none` |
| `--read-only` | — | Dla recenzenta: agent nie zmienia żadnego pliku, a jego odpowiedź jest zapisywana jako raport. Zobacz [`agent spawn`](./commands.md#agent-spawn). | `false` |

**Walidacja:**
- `agent-id` i `session-id` nie mogą zawierać `..`, `?`, `#`, `%` ani znaków sterujących. `agent spawn` nie ma stałej listy identyfikatorów agentów; routing modeli i dostawców rozpoznaje `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` i `explore`, a także aliasy takie jak `backend-engineer`, `qa-reviewer` i `research-explorer`.
- `--vendor` musi być identyfikatorem dostawcy oma: `antigravity`, `claude`, `codex`, `commandcode`, `copilot`, `cursor`, `grok`, `hermes`, `kimi`, `kiro`, `opencode`, `pi`, `qwen` lub `zcode`. Poniższa tabela obejmuje osiem dostawców wymienionych przez `--help`.

**Działanie zależne od dostawcy:**

| Dostawca | Polecenie | Flaga automatycznej zgody | Flaga promptu |
|:-------|:--------|:-----------------|:-----------|
| antigravity | `agy` | `--dangerously-skip-permissions` | `-p` |
| claude | `claude` | (brak) | `-p` |
| codex | `codex` | `--sandbox workspace-write` | (brak; prompt jest pozycyjny) |
| cursor | `cursor agent`, `cursor-agent` | zależna od dostawcy | `-p` |
| opencode | `opencode` | zależna od dostawcy | `-p` |
| qwen | `qwen` | `--yolo` | `-p` |
| grok | `grok` | zależna od dostawcy | `-p` |
| pi | `pi` | wyłączona w trybie `--read-only` | prompt jest pozycyjny |

Te wartości domyślne można nadpisać w `.agents/skills/oma-orchestration/config/cli-config.yaml`.

Codex zachowuje swój sandbox workspace-write. oma włącza dostęp do sieci i dodaje katalog główny projektu, katalog stanu OMA (`~/.oma`) oraz istniejące cache menedżerów pakietów jako katalogi zapisywalne. Codex utrzymuje `.agents/` tylko do odczytu, więc oma otwiera w nim jedynie `.agents/results` i `.agents/state`, gdzie agent zapisuje raport i notatki. `oma update` zastępuje `cli-config.yaml`, więc trwały tryb ustaw przez `OMA_CODEX_SANDBOX`: `read-only`, `workspace-write` (domyślnie) albo `danger-full-access` (bez sandboxa i bez zatwierdzeń).

### agent status

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--project-root <path>` | Projekt, z którego odczytywany jest rejestr uruchomień agentów i pliki `.agents/state/memories/result-{agent}.md`. `-r` i `--root` zostały usunięte i kończą się błędem `Removed option -r. Use --project-root.` | Bieżący katalog roboczy |

Polecenie wypisuje jeden wiersz `{agent-id}:{status}` dla każdego żądanego agenta. Dla każdego agenta używa pierwszego istniejącego źródła:

```mermaid
flowchart TD
  start["agent status SESSION AGENT"] --> reg{"Run for this session and agent in the agent-run registry?"}
  reg -->|yes| regStatus["Registry status, downgraded to failed or stale"]
  reg -->|no| result{"result-AGENT.md exists?"}
  result -->|yes| legacy["legacy-STATUS, or unverified without a header"]
  result -->|no| statusFile{"subagent-SESSION-AGENT.status in the OS temp dir?"}
  statusFile -->|yes| exited["legacy-completed, or the status in the file"]
  statusFile -->|no| pidFile{"subagent-SESSION-AGENT.pid in the OS temp dir?"}
  pidFile -->|no| notFound["not-found"]
  pidFile -->|yes| alive{"Process alive?"}
  alive -->|yes| running["running"]
  alive -->|no| crashed["crashed"]
```

| Status | Znaczenie |
|:-------|:--------|
| `running`, `completed`, `partial`, `blocked`, `failed` | Status zapisany w rejestrze uruchomień agentów |
| `failed` | Zgłaszany także wtedy, gdy zarejestrowane uruchomienie ma status `running`, ale jego proces runnera już nie istnieje |
| `stale` | Zarejestrowane uruchomienie ma status `completed`, ale dowody wyniku nie przechodzą już walidacji |
| `legacy-<status>` | Brak zarejestrowanego uruchomienia; `result-{agent}.md` ma nagłówek `## Status: <status>` |
| `unverified` | Brak zarejestrowanego uruchomienia; `result-{agent}.md` nie ma nagłówka statusu |
| `legacy-completed` | Brak uruchomienia i pliku wyniku; plik `.status` sesji zawiera `completed` (każda inna wartość jest wypisywana bez zmian) |
| `crashed` | Starszy plik PID wskazuje na nieaktywny proces |
| `not-found` | Brak uruchomienia, pliku wyniku, pliku statusu i pliku PID |

Sposób zapisywania uruchomień opisuje [Wyniki agentów i wznawianie](../guide/agent-results-and-resume.md).

### recap

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--window <period>` | Okno czasowe w postaci `<n>h`, `<n>d` lub `<n>w` (na przykład `1d`, `3d`, `7d`, `2w`, `30d`). Wartości powyżej 30 dni są przycinane do 30 dni z ostrzeżeniem. Ignorowane, gdy ustawiono `--date`. | `1d` |
| `--date <date>` | Konkretna data (`YYYY-MM-DD`). Ma pierwszeństwo przed `--window`. | |
| `--since <date>` | Pierwszy dzień okresu (`YYYY-MM-DD`); nie łączy się z `--window` ani `--date` | |
| `--until <date>` | Ostatni dzień okresu, włącznie (`YYYY-MM-DD`); wymaga `--since` | dzisiaj |
| `--tool <tools>` | Filtruje sesje według narzędzia. Wartości rozdzielane przecinkami: `antigravity`, `claude`, `codex`, `cursor`, `grok`, `qwen`. | wszystkie narzędzia |
| `--top <n>` | Pokazuje w podsumowaniu tylko N najważniejszych projektów/tematów. | bez limitu |
| `--sort <metric>` | Sortuje sesje według `count` lub `duration`. | `count` |
| `--mermaid` | Zamiast domyślnego podsumowania wypisuje wykres Gantta Mermaid. `--json` ma pierwszeństwo. | `false` |
| `--graph` | Otwiera interaktywny graf w dashboardzie webowym (`/recap`). Ma pierwszeństwo przed `--mermaid` i `--json`. | `false` |

### search

```text
oma search <subcommand> [...]
```

Każde podpolecenie `search` wypisuje JSON na stdout bez żadnej flagi; `providers` i `web` przyjmują też `--json`. Żadne nie przyjmuje `--output`. `--pretty` zmienia tylko wcięcia.

| Podpolecenie | Ważne opcje |
|:-----------|:---------------|
| `providers` | `--json`, `--pretty` |
| `web <query>` | `--provider <id>`, `--limit <n>` (domyślnie `10`), `--timeout <duration>` (domyślnie `15s`), `--json`, `--pretty` |
| `fetch <url>` | `--only`, `--skip`, `--include-archive`, `--timeout <duration>` (domyślnie `15s`), `--locale`, `--pretty` |
| `meta <url>` / `archive <url>` / `api fetch <url>` / `rss fetch <url>` | `--timeout <duration>` (domyślnie `15s`), `--locale` (domyślnie `en-US,en;q=0.9`), `--pretty` |
| `api search <query>` | `--platforms <list>`, `--timeout <duration>`, `--locale`, `--pretty` |
| `rss google <query>` | `--locale` (domyślnie `en-US`) |
| `media <url>` | `--subs`, `--sub-lang <list>` (domyślnie `en`), `--format <spec>`, `--timeout <duration>` (domyślnie `30s`), `--pretty` |
| `code <query>` | `--host <github\|gitlab>` (domyślnie `github`), `--language`, `--repo`, `--limit` (domyślnie `20`), `--pretty` |
| `trust <domain>` | `--pretty` |
| `doctor` | brak (uruchamia kontrole binariów Chrome / `python3 curl_cffi` / `yt-dlp` / `gh`) |

`search` używa wspólnej skali kodów wyjścia; zobacz [Kody wyjścia](#exit-codes).

### image

```text
oma image <subcommand> [...]
```

Format wyjścia jest kontrolowany osobno dla każdego podpolecenia przez `--output <text|json>`.

`image generate` przyjmuje:

| Flaga | Skrót | Opis | Domyślnie |
|:-----|:------|:-----------|:--------|
| `--vendor <name>` | | `auto` \| `codex` \| `antigravity` \| `pollinations` \| `all`. `auto` używa pierwszego gotowego dostawcy, `all` porównuje wszystkich. | `image.default_vendor`, w przeciwnym razie `auto` |
| `--size <size>` | | `WxH` z obiema krawędziami podzielnymi przez 16, w zakresie 16–3840 i proporcją 1:3–3:1, albo `auto`. | `image.default_size`, w przeciwnym razie `1024x1024` |
| `--quality <level>` | | `low` \| `medium` \| `high` \| `auto`. | `image.default_quality`, w przeciwnym razie `auto` |
| `--count <n>` | `-n` | Liczba obrazów, 1..5. | `1` |
| `--output-dir <dir>` | | Katalog wyjściowy. Musi znajdować się w `$PWD`, chyba że ustawiono `--allow-external-output`. | `.agents/results/images/{timestamp}/` |
| `--allow-external-output` | | Zezwala na ścieżki `--output-dir` poza `$PWD`. | `false` |
| `--model <name>` | | Model dostawcy `pollinations`; `codex` i `antigravity` same wybierają swój model. | `flux` |
| `--timeout <duration>` | | Timeout obrazu podany jako czas trwania. | `image.default_timeout_sec`, w przeciwnym razie `180` |
| `--reference <path>` | `-r` | Obraz referencyjny do przeniesienia stylu/tematu. Można powtarzać (`-r a.png -r b.png`) lub podać listę rozdzielaną przecinkami. Sprawdzany jest rozmiar (≤5 MB), format (PNG/JPEG/GIF/WebP przez magic bytes) i liczba: `codex` przyjmuje do 5, `antigravity` do 3. Więcej, albo choćby jeden przy `pollinations`, jest odrzucane z kodem 4. | |
| `--yes` | `-y` | Pomija pytanie o potwierdzenie kosztu. | `false` |
| `--no-prompt-in-manifest` | | Zapisuje SHA256 promptu zamiast tekstu źródłowego w `manifest.json`. | `false` |
| `--dry-run` | | Wypisuje plan i szacowany koszt; niczego nie uruchamia. | `false` |
| `--output <format>` | | `text` \| `json`. | `text` |

`image edit <picture> <change...>` przyjmuje `--vendor auto|codex|antigravity`, `--output-dir`, `--allow-external-output`, `--timeout`, `--yes`, `--no-prompt-in-manifest`, `--dry-run` i `--output`; zobacz [Edycja obrazu](../guide/image-generation.md#editing-a-picture).

`image doctor` i `image vendor list` przyjmują `--output <text|json>`. Do wykrywania dostawców używaj `image vendor list`; stara forma `image list-vendors` kończy się błędem.

### video

```text
oma video generate <brief...> [options]
oma video doctor [--output <format>] [--install|--upgrade|--install-mpt|--install-strudel]
oma video compose <run-dir> [--output <format>] [--refresh] [--offline]
oma video render <run-dir> [--output <format>]
oma video provider list [--output <format>]
```

`video generate` przyjmuje opcje planowania i przechwytywania `--mode`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor`, `--capture`, `--source`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` i `--capture-stop`. Przyjmuje też `--output-dir`, `--allow-external-output`, `--max-usd`, `--seed`, `--timeout`, `--script`, `--dry-run`, `--force`, `--yes`, `--output` oraz `--no-brief-in-manifest`. Demo korzysta z nagrania dostarczonego przez `--capture`; domyślne źródło to `file`, a `--source web --url <url>` jedynie dodaje URL jako kontekst. `--polish` kieruje nagranie przez kompozycję `Demo`, w której dane osobowe są maskowane; bez tej opcji wynikowy plik MP4 to surowe nagranie. Zwykłe renderowanie wymaga utworzonej kompozycji i działającego kompozytora; placeholdery są ograniczone do ścieżki testowej `OMA_VIDEO_MOCK=1`.

`video doctor` raportuje lub przygotowuje toolchain HyperFrames/MPT/Strudel. `compose` przygotowuje kontrakt kompozycji uruchomienia, a `render` lintuje, renderuje i bada wynik. `provider list` raportuje status dostawcy i klucza. Manifest uruchomienia i sekwencję odzyskiwania opisuje [Generowanie wideo](../guide/video-generation.md).

### memory init

```text
oma memory init [--json] [--output <format>] [--force]
```

| Flaga | Opis | Domyślnie |
|:-----|:-----------|:--------|
| `--force` | Nadpisuje puste lub istniejące pliki schematu w `.agents/state/memories/`. Bez tej flagi istniejące pliki pozostają nietknięte. | `false` |

### verify

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

| Flaga | Skrót | Opis | Domyślnie |
|:-----|:------|:-----------|:--------|
| `--workspace` | `-w` | Ścieżka katalogu workspace do weryfikacji. | Bieżący katalog roboczy |
| `--session-id <id>` | | Wybiera plan sesji i raporty. Wymagane, gdy istnieje wiele planów, chyba że potwierdzenie uruchomienia identyfikuje sesję. | |
| `--task-id <id>` | | Wybiera zakres i raport jednego zadania. Wymaga `--session-id` lub `--run-id`. | |
| `--run-id <id>` | | Wybiera raport konkretnego uruchomienia. Sesja i zadanie są ustalane z lokalnego potwierdzenia; jeśli go brak, podaj oba identyfikatory jawnie. | |

**Typy agentów:** `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` albo pełna nazwa agenta (`db-engineer`).

`verify judge` sprawdza, czy raport sędziego `/oma-mode` dla `--session-id` jest powiązany z niezależnym potwierdzeniem uruchomienia `judge` (lub `qa-reviewer`) albo z zapisanym fallbackiem inline. Iteracja po piątej kończy się niepowodzeniem. `--iteration <n>` wybiera jedną iterację sędziego zamiast najnowszej, a `--no-emit` pomija zdarzenie `gate.failed` przy niepowodzeniu.

`verify reviews` sprawdza, czy każdy przegląd zapisany w `.agents/results/reviews-{sessionId}.json` jako wymagany ma własne ukończone uruchomienie recenzenta. `--no-emit` wyłącza zdarzenie `gate.failed` po niepowodzeniu.

Stara forma `oma verify <agent-type>` kończy się błędem; użyj `verify agent <agent-type>`.

---

## Kody wyjścia {#exit-codes}

**Wspólna skala (`image`, `video`, `search`):**

| Kod | Znaczenie |
|:-----|:--------|
| `0` | powodzenie |
| `1` | błąd ogólny |
| `2` | zablokowane lub odmowa ze względów bezpieczeństwa po stronie dostawcy |
| `3` | nie znaleziono |
| `4` | nieprawidłowe dane wejściowe |
| `5` | wymagane uwierzytelnienie lub binarium dostawcy nie jest zainstalowane |
| `6` | timeout |

**Zależne od polecenia:**

| Polecenie | Kody |
|:--------|:------|
| `doctor --json` | `0` brak problemów, `1` jeden lub więcej problemów |
| `verify agent` | `0` wszystkie kontrole przeszły, `1` kontrola nie przeszła lub typ agenta jest nieprawidłowy, `2` nie znaleziono workspace |
| `verify judge` | `0` raport sędziego powiązany z niezależnym uruchomieniem lub zapisanym fallbackiem inline, `1` niezweryfikowany |
| `verify reviews` | `0` każdy wymagany przegląd ma własne ukończone uruchomienie, `1` nie zweryfikowano |
| `docs verify` | `1` znaleziono uszkodzone referencje |
| `vault get` | `1` nieprawidłowa nazwa klucza, `2` brak takiego wpisu |

---

## Praktyczne przykłady {#practical-examples}

### Pipeline CI: aktualizacja i weryfikacja {#ci-pipeline-update-and-verify}

```bash
# Update in CI mode, then fail the job when doctor reports any issue
oma update --ci
oma doctor --json | jq -e '.ok' > /dev/null
```

### Wsadowe uruchamianie agentów z monitoringiem statusu {#batch-agent-execution-with-status-monitoring}

```bash
# Choose the session ID first and pass it to both commands
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent spawn backend "Implement the auth API" "$SESSION_ID" -w ./apps/api &
oma agent spawn frontend "Build the login form" "$SESSION_ID" -w ./apps/web &
oma agent spawn mobile "Build the auth screens" "$SESSION_ID" -w ./apps/mobile &

# Check status every 5 seconds
watch -n 5 "oma agent status $SESSION_ID backend frontend mobile"
# Without `watch` (stock macOS), loop instead:
# while sleep 5; do oma agent status "$SESSION_ID" backend frontend mobile; done
```

### Czyszczenie w CI po testach {#cleanup-in-ci-after-tests}

```bash
# Clean up all orphaned processes without prompts
oma cleanup --json
```

### Weryfikacja uwzględniająca workspace {#workspace-aware-verification}

```bash
# Verify each domain in its workspace
oma verify agent backend -w ./apps/api
oma verify agent frontend -w ./apps/web
oma verify agent mobile -w ./apps/mobile
```

### Retro z porównaniem do przeglądu sprintu {#retro-with-comparison-for-sprint-reviews}

```bash
# Two-week sprint retro with comparison to previous sprint
oma retro 2w --compare
```

### Pełny skrypt kontroli zdrowia {#full-health-check-script}

```bash
#!/usr/bin/env bash
set -euo pipefail

echo "=== oh-my-agent Health Check ==="

report="$(mktemp)"
# doctor exits 1 when it finds issues; keep the report and continue
oma doctor --json > "$report" || true

# Check CLI installations
jq -r '.clis[] | "\(.name): \(if .installed then "OK (\(.version // "unknown"))" else "MISSING" end)"' "$report"
jq -r '"Issues: \(.issues)"' "$report"

# Check auth status (an object of booleans keyed by github and each vendor ID)
oma auth status --json | jq -r 'to_entries[] | "\(.key): \(if .value then "authenticated" else "not authenticated" end)"'

echo "=== Done ==="
```

### Describe do introspekcji agentów {#describe-for-agent-introspection}

```bash
# An AI agent can discover available commands
oma describe | jq '.command.subcommands[] | {name, description}'

# Get details about a specific command
oma describe "agent spawn" | jq '.command.options[] | {flags, description}'
```

---

## Pełny publiczny rejestr opcji {#complete-public-option-registry}

Każdy wiersz to ścieżka polecenia, które działa samodzielnie; grupy, które tylko wyświetlają pomoc, pominięto, a wspólne flagi główne opisuje sekcja [Opcje globalne](#global-options). Wartości domyślne podano obok opcji. Uruchom `oma describe "<path>"`, aby uzyskać pełny JSON jednej ścieżki.

:::note
Ta tabela jest generowana z `oma describe`. Nie edytuj jej ręcznie: uruchom `node apps/cli/scripts/generate-cli-reference.mjs`, aby ją wygenerować ponownie, albo dodaj `--check`, aby zakończyć z błędem, gdy jest nieaktualna.
:::

<!-- oma:generated cli-registry:start -->

| Command | Arguments | Options | Description |
|:--|:--|:--|:--|
| `agent batch` | `<agent-id> <prompt-template>` | `--items <file>`, `--check <command>`, `--vendor <vendor>`, `--fallback-vendors <vendors>`, `--model-id <id>`, `--edit-only`, `--concurrency <count>` (default: `3`), `--max-attempts <count>` (default: `2`), `--session-id <id>`, `-w, --workspace <path>`, `--dry-run`, `--timeout-seconds <seconds>`, `--deadline <timestamp>` | Run one bounded agent session per worklist item until each item's check passes |
| `agent begin` | `<agent-id> <task-id> <session-id>` | `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--project-root <path>`, `-w, --workspace <path>` | Start an evidence-backed native agent run |
| `agent board` | `<action> [values...]` | `--board <name>`, `--actor <label>`, `--owner <label>`, `--note <text>`, `--json` | Use an available Qwen Agent Board alongside OMA run receipts |
| `agent context` | `<agent-id>` | `--project-root <path>`, `--difficulty <level>` (default: `Medium`) | Load graph-selected context for a native dispatch prompt |
| `agent finish` | `<run-id> <result-file>` | `--project-root <path>`, `--no-recheck` | Record a claim and decide about it: checks that are missing or out of date run first, so this can take as long as they do |
| `agent restore` | `<run-id> [files...]` | `--project-root <path>`, `--dry-run` | Bring delivered files back as the run claimed them, byte for byte: these files, or all of the run except those whose present content another accepted claim needs (JSON on stdout) |
| `agent resume` | `<session-id>` | `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--project-root <path>`, `--dry-run`, `--no-agents`, `--no-recheck`, `--rerun-failed`, `--max-attempts <count>` (default: `3`) | Decide about the tasks of a session: reuse current evidence, run the checks that are missing or out of date, and start an agent only for the rest |
| `agent review` | — | `--session-id <id>`, `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--vendor <vendor>`, `-p, --prompt <prompt>`, `-w, --workspace <path>`, `--no-uncommitted` | Run code review using external CLI (codex/claude/qwen/grok) |
| `agent spawn` | `<agent-id> <prompt> <session-id>` | `--resumed-from <run-id>`, `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--fallback-vendors <vendors>`, `--task-id <id>`, `--vendor <vendor>`, `-w, --workspace <path>`, `--isolation <mode>`, `--read-only`, `--edit-only`, `--model-id <id>`, `--no-recheck` | Spawn a subagent (prompt can be inline text or a file path) |
| `agent status` | `<session-id> [agent-ids...]` | `--project-root <path>` (default: current directory) | Check status of subagents |
| `agent verify` | `<run-id> [command...]` | `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--project-root <path>`, `--required`, `--affected <paths...>` | Execute verification argv after -- and record its real exit code (receipts as JSON on stdout, output of the checks on stderr) |
| `auth status` | — | `--json`, `--output <format>` | Check authentication status of all supported CLIs |
| `cleanup` | — | `--dry-run`, `--json`, `--output <format>` | Clean up orphaned subagent processes and temp files |
| `code check` | — | `--project <path>` (default: `apps/mobile`), `--dart-sdk <path>`, `--timeout <duration>` (default: `60s`), `--staged` | Analyze a Dart package with the project's Dart SDK |
| `code hotspots` | `[path]` | `--limit <n>` (default: `30`), `--json`, `--output <format>` | Rank the code files that change often and are complex |
| `code install` | — | — | Fetch the oma-code of this OMA version |
| `describe` | `[command-path]` | `--json` | Describe CLI commands as JSON for runtime introspection |
| `docs i18n` | — | `--json`, `--min-severity <level>` (default: `MEDIUM`) | Detect drift between source docs and their translations (web/docs and web/i18n/{lang}/... unless docs.i18n in oma-config.yaml names other places). Emits structural signals (line count, heading count, last-commit timestamp) per pair so the host LLM can decide which translations need a diff-sync patch. The CLI never edits translations. Exit code: 1 when there was nothing to compare. |
| `docs lint` | — | `--json`, `--locales <list>` | Lint translated docs for content-level anti-patterns (em-dashes in CJK targets, etc.). Complements `oma docs i18n` (structural drift) with style/anti-pattern checks per the oma-translation language profiles. The CLI never auto-fixes — it only reports issues for the host LLM to restructure. Reads the same translations as `oma docs i18n`. Exit code: 1 when there was nothing to check. |
| `docs migrate` | — | `--dry-run`, `--json` | Consolidate engineering decisions and result reports into their canonical directories |
| `docs sync` | `[diff-range]` | `--json` | Given a git diff, list docs that reference changed files. The host LLM (skill runtime) is expected to read this list plus the diff and propose patches per the SKILL.md contract — the CLI never auto-edits docs. Default diff-range: --cached (staged changes), fallback to HEAD~1..HEAD. |
| `docs verify` | `[path]` | `--json`, `--report-file <path>`, `--no-urls`, `--urls-sync` | Extract file, link, and script references from docs and report broken targets. Regenerates docs/generated/doc-refs.json as a side effect. Exit code: 0 = clean, 1 = broken refs found or nothing to check. URL link checking is delegated to `lychee` (install: brew install lychee). |
| `doctor` | — | `--profile`, `--json`, `--output <format>` | Check CLI installations, MCP configs, and skill status |
| `emit` | — | `--target <target>` (default: `all`), `--output-dir <path>` (default: `.`), `--json`, `--output <format>` | Emit standards-conformant artifacts from the .agents/ SSOT (Agent Skills spec, Agent Plugins package, Claude Code plugin marketplace, Pi package, Antigravity/Grok/ZCode/Kimi plugin manifests, AGENTS.md, apps/cli/AGENTS.md) |
| `explain components` | `[name]` | `--json`, `--output <format>` | List the components a draft can use, or print one component's syntax |
| `explain lint` | `[file]` | `--style <level>`, `--lang <code>`, `--json`, `--output <format>` | Check the prose of a draft (file or stdin) without rendering |
| `explain patch` | `<html> [file]` | `--panel <id>`, `--open`, `--json`, `--output <format>` | Replace one panel of a rendered page from its embedded draft (new panel from file or stdin) |
| `explain render` | `[file]` | `--output-file <path>`, `--template <name>`, `--theme <name>`, `--mode <mode>`, `--style <level>`, `--lang <code>`, `--open`, `--json`, `--output <format>` | Render a Markdown draft (file or stdin) into one self-contained HTML explanation |
| `explain validate` | `[file]` | `--input-dir <path>`, `--output <format>` (default: `concise`), `--report-file <path>`, `--json` | Validate self-contained explain HTML report artifacts |
| `goal cycle` | — | `--session-id <id>`, `--task-id <id>`, `--max <n>` (default: `2`), `--json`, `--output <format>` | Tell whether a review round is left, counted from the run receipts of that review |
| `goal set` | — | `--workflow <name>`, `--session-id <id>`, `--gate <keyword>`, `--budget-minutes <n>`, `--end <status>`, `--reason <text>`, `--description <text>`, `--json`, `--output <format>` | Attach a goal contract (deterministic stop gate / wall-clock budget) to an active persistent workflow |
| `goal status` | — | `--workflow <name>`, `--session-id <id>`, `--check-fresh`, `--json`, `--output <format>` | Show the latest gate pass for an OMA session |
| `help` | — | — | Show help information |
| `home` | — | `--json`, `--output <format>` | Inspect and migrate OMA global storage |
| `home migrate` | — | `--dry-run`, `--json`, `--output <format>` | Copy legacy OMA global files; preserve originals |
| `hook probe` | — | `--vendor <list>`, `--output <format>` (default: `text`), `--hooks-dir <dir>` | Probe per-vendor L1 hook compatibility and print a matrix |
| `hook run` | — | `--vendor <v>`, `--event <e>`, `--matcher <m>`, `--background`, `--raw` | Dispatch a vendor hook event through the centralised oma hook router |
| `image doctor` | — | `--output <format>` (default: `text`) | Show per vendor whether it is ready, what it can do and what a picture costs |
| `image edit` | `<picture> <change...>` | `--vendor <name>`, `--output-dir <path>`, `--allow-external-output`, `--timeout <duration>`, `-y, --yes`, `--no-prompt-in-manifest`, `--dry-run`, `--output <format>` (default: `text`) | Change one thing in a picture with codex or antigravity; the original stays as it is |
| `image generate` | `<prompt...>` | `--vendor <name>`, `--size <size>`, `--quality <level>`, `-n, --count <n>`, `--output-dir <path>`, `--allow-external-output`, `--model <name>`, `--timeout <duration>`, `-r, --reference <path>`, `-y, --yes`, `--no-prompt-in-manifest`, `--dry-run`, `--output <format>` (default: `text`) | Generate images via codex (your ChatGPT plan), antigravity (`agy` CLI, free with Gemini Code Assist sign-in), or pollinations (API key, paid from its pollen balance) |
| `image vendor list` | — | `--output <format>` (default: `text`) | List registered vendors and supported models |
| `install` | — | `--target <name>`, `--workflows-dir <path>`, `--preset <name>`, `--web-search <provider>`, `--code-intelligence <provider>`, `--semantic-memory <provider>`, `--honcho-url <url>`, `--honcho-workspace <id>` | Install oh-my-agent skills and configurations |
| `intel suggest` | — | `--config <path>`, `--topic <topic>`, `--target <target>`, `--repos <repos>`, `--since <window>`, `--last-commits <n>`, `--output-dir <path>`, `--dry-run`, `--fixture <path>`, `--create-issue`, `--base-repo <owner/name>`, `--yes`, `--json`, `--output <format>` | Suggest high-value product work from market/code intelligence |
| `link` | `[vendors...]` | `--dry-run` | Regenerate vendor files (.claude/, .cursor/, etc.) from .agents/ SSOT |
| `market detect-trap` | `<topic>` | `--force` | Preflight check that refuses keyword-trap queries |
| `market resolve` | — | `--refresh`, `--offline`, `--json`, `--output <format>` | Report the installed last30days engine oma will run (pin or skills-CLI install) and the Python it uses |
| `market run` | `[args...]` | — | Run the last30days engine (scripts/last30days.py) with the given arguments; --save-dir defaults to market.save_dir |
| `market update` | — | `-y, --yes`, `--json`, `--output <format>` | Install the last30days version that OMA has reviewed, or move an installed one to it (bunx skills add) |
| `memory daemon restart` | — | `--port <port>` (default: `3111`), `--dry-run`, `--json`, `--output <format>` | Restart the OMA-owned AgentMemory daemon |
| `memory daemon start` | — | `--port <port>` (default: `3111`), `--dry-run`, `--json`, `--output <format>` | Start AgentMemory in the background |
| `memory daemon status` | — | `--json`, `--output <format>` | Show daemon status |
| `memory daemon stop` | — | `--dry-run`, `--json`, `--output <format>` | Stop the OMA-owned AgentMemory daemon |
| `memory gc` | — | `--scope <scope>` (default: `all`), `--keep <count>`, `--max-age <duration>`, `--dry-run`, `--json`, `--output <format>` | Garbage-collect project-local memory: prune old L1 sessions, the file copies and snapshots of their agent runs, and ephemeral Serena files |
| `memory hub scope` | — | `--namespace <id>`, `--json`, `--output <format>` | Preview an exact local binding and its shared work scope |
| `memory hub serve` | — | — | Run the private handoff gateway on loopback |
| `memory hub sync` | — | `--target <id>`, `--recover`, `--confirm-close <revision>`, `--json`, `--output <format>` | Exchange queued summaries and refresh the advisory cache |
| `memory import` | — | `--source <source>` (default: `all`), `--since <since>` (default: `30d`), `--dry-run`, `--force-partial`, `--json`, `--output <format>` | Import vendor conversation history into AgentMemory |
| `memory init` | — | `--force`, `--json`, `--output <format>` | Initialize the coordination store in .agents/state/memories |
| `memory keys` | — | `--kind <kind>` (default: `connection`), `--profile <name>` (default: `oma`), `--key-env <name>` (default: `LLM_OPENAI_API_KEY`), `--from-env <name>`, `--dry-run`, `--json`, `--output <format>` | Configure Honcho connection or local embedding credentials |
| `memory maintain` | `<action>` | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Maintain AgentMemory local storage: backup, prune, vacuum |
| `memory maintain backup` | — | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Back up AgentMemory local storage |
| `memory maintain prune` | — | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Delete AgentMemory backups beyond --keep |
| `memory maintain vacuum` | — | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Run SQLite VACUUM on AgentMemory storage |
| `memory retry drain` | — | `--dry-run`, `--json`, `--output <format>` | Drain queued semantic-memory deliveries |
| `memory service install` | — | `--port <port>` (default: `3111`), `--dry-run`, `--json`, `--output <format>` | Install AgentMemory launchd/systemd service integration |
| `memory service uninstall` | — | `--dry-run`, `--json`, `--output <format>` | Uninstall AgentMemory launchd/systemd service integration |
| `memory setup` | — | `--endpoint <url>`, `--port <port>`, `--install`, `--start`, `--dry-run`, `--json`, `--output <format>` | Prepare AgentMemory endpoint configuration |
| `memory status` | — | `--json`, `--output <format>` | Show selected semantic-memory provider health |
| `memory upgrade` | — | `--port <port>`, `--dry-run`, `--json`, `--output <format>` | Stop, backup, upgrade, restart, and health-check AgentMemory |
| `model check` | — | `--json`, `--fail-on-drift`, `--owner <name>`, `--probe` | Check model registry against live vendor model lists |
| `model probe` | `<slug>` | `--json`, `--timeout <duration>` | Probe a model slug against its vendor CLI to verify it is accepted |
| `model propose` | — | `--json`, `--owner <name>`, `--write`, `--timeout <duration>` | Run model:check --probe internally and generate an oma-config `models:` patch for accepted candidates |
| `profile create` | `<slot>` | `--json`, `--output <format>` | Create a local profile |
| `profile list` | — | `--json`, `--output <format>` | List local profiles |
| `profile run` | `<slot> <command> [args...]` | — | Run one command with OMA_PROFILE set for the child process |
| `profile show` | `[slot]` | `--json`, `--output <format>` | Show a local profile |
| `profile use` | `<slot>` | `--shell <shell>`, `--json`, `--output <format>` | Print shell code to activate an existing profile |
| `recap` | — | `--window <period>`, `--date <date>`, `--since <date>`, `--until <date>`, `--tool <tools>`, `--top <n>`, `--sort <metric>` (default: `count`), `--mermaid`, `--graph`, `--json`, `--output <format>` | Recap AI tool conversation history |
| `retro` | `[window]` | `--compare`, `--json`, `--output <format>` | Engineering retrospective with metrics & trends |
| `run merge` | — | `--session-id <id>`, `-y, --yes`, `--json`, `--output <format>` | Commit and merge the finished tasks of a plan into the current branch, then run its checks |
| `run worktrees` | — | `--session-id <id>`, `--task-id <ids...>`, `--json`, `--output <format>` | Give each task of a plan that can start a folder and a branch of its own |
| `schedule create` | `<agent-id> <prompt>` | `--cron <expr>`, `--every <phrase>`, `--vendor <vendor>`, `-w, --workspace <path>`, `--once`, `--expires-after <duration>`, `--env <keys>`, `--dry-run`, `--accept-rounded` | Register a scheduled agent job |
| `schedule delete` | `<id>` | — | Remove a scheduled job from manifest and OS scheduler |
| `schedule list` | — | `--json`, `--output <format>` | List scheduled jobs with OS drift state (synced/stale/missing-in-os/orphan-in-os), grouped by project |
| `schedule run` | `<id>` | `--oma-home <path>`, `--oma-state-home <path>`, `--registration <identity>` | Execute a scheduled job by id (invoked by OS scheduler; not normally called directly) |
| `schedule sync` | — | `--prune` | Re-sync manifest → OS scheduler (registers missing jobs, rewrites stale commands). Use --prune to remove orphan OS jobs. |
| `scholar cite` | `<id>` | `--style <style>` (default: `bibtex`) | Reference entry for a DOI or arXiv:&lt;id&gt;, from the record doi.org holds |
| `scholar get` | `<id>` | `--section <name>` | Fetch a sidecar (knows record_id) or work metadata (W-id, DOI, arXiv:&lt;id&gt;, CorpusId:&lt;n&gt;, S2 paperId) |
| `scholar lint` | `<file>` | `--lenient`, `--fail-on-warning` | Validate a .knows.yaml or .knows.json sidecar (v0.9.0) |
| `scholar resolve` | `<query...>` | — | Find best paper match across knows.academy, OpenAlex, Semantic Scholar |
| `scholar search` | `<query...>` | `--limit <n>` (default: `10`), `--year-min <year>`, `--always-fallback` | Search papers (knows.academy + OpenAlex; Semantic Scholar when OpenAlex has none) |
| `search api fetch` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fetch a URL through its matched platform API |
| `search api search` | `<query>` | `--platforms <list>`, `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fan-out keyword search across platforms that support it |
| `search archive` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fetch via AMP / archive.today / Wayback |
| `search code` | `<query>` | `--host <github\|gitlab>` (default: `github`), `--language <lang>`, `--repo <owner/repo>`, `--limit <n>` (default: `20`), `--pretty` | Search code via gh / glab |
| `search doctor` | — | — | Check dependencies (Chrome, python3 curl_cffi, yt-dlp, gh) |
| `search fetch` | `<url>` | `--only <strategies>`, `--skip <strategies>`, `--include-archive`, `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fetch URL via auto-escalating strategy pipeline |
| `search media` | `<url>` | `--subs`, `--sub-lang <list>` (default: `en`), `--format <spec>`, `--timeout <duration>` (default: `30s`), `--pretty` | Extract media metadata via yt-dlp (1858 sites) |
| `search meta` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Extract OGP / JSON-LD / Schema.org from URL |
| `search providers` | — | `--json`, `--pretty` | List registered search providers and inspect selection without network calls |
| `search rss fetch` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Discover and parse RSS/Atom feed for a URL |
| `search rss google` | `<query>` | `--locale <value>` (default: `en-US`) | Build Google News RSS URL for a query |
| `search trust` | `<domain>` | `--pretty` | Resolve trust level / score for a domain |
| `search web` | `<query>` | `--provider <id>`, `--limit <n>` (default: `10`), `--timeout <duration>` (default: `15s`), `--json`, `--pretty` | Search with the selected web provider (Brave and Exa have CLI adapters) |
| `skill audit` | — | `--json`, `--output <format>` | Check frontmatter description similarity between installed skills |
| `skill eval` | — | `--skill <id>`, `--mock`, `--live`, `--against <path>`, `--record`, `--yes`, `--task-dir <path>`, `--max-tasks <n>`, `--trials <n>`, `--require-coverage`, `--neg-transfer`, `--routing`, `--json`, `--output <format>` | Measure per-skill utility lift (treatment vs baseline on held-out tasks) |
| `skill lint` | — | `--skill <id>`, `--json`, `--output <format>` | Detect per-skill authoring smells (frontmatter, structure, broken refs) |
| `slide asset fetch-video` | `<url>` | `--workspace <path>`, `--output-name <name>` | Download video via yt-dlp into ./assets/ and print local ref |
| `slide bundle` | — | `--workspace <path>`, `--output-file <path>`, `--inline-fonts` | Merge per-slide files into a single self-contained .html deliverable |
| `slide create` | — | `--output-dir <path>` (default: `my-deck`), `--force` | Scaffold a new slide working directory with starter HTML, assets/, and meta.json |
| `slide doctor` | — | — | Probe required deps (chrome, puppeteer-core) and optional deps (yt-dlp, pptxgenjs) |
| `slide edit` | — | `--workspace <path>`, `--port <n>` (default: `0`) | Open browser bbox editor (node:http server at 127.0.0.1, dispatches to oma agent runner) |
| `slide export pdf` | — | `--workspace <path>`, `--output-file <path>` | Export slides to PDF via puppeteer-core |
| `slide export png` | — | `--workspace <path>`, `--output-dir <path>`, `--resolution <res>` (default: `1080p`) | Export each slide as a PNG image via puppeteer-core |
| `slide export pptx` | — | `--workspace <path>`, `--output-file <path>`, `--pictures-only` | [EXPERIMENTAL] Export to PPTX: text that can be edited above a picture of each slide |
| `slide import pptx` | `<file>` | `--workspace <path>` | Import a .pptx file into slide fragments via officeparser (bunx, best-effort) |
| `slide preview` | — | `--workspace <path>` | Build viewer.html (deck-stage web component + speaker-notes panel, toggle with `n`) |
| `slide style get` | `<slug>` | `--refresh` | Print one style: a vendored preset, or a bold template's design.md at its pinned commit (cached for offline use) |
| `slide style list` | — | — | Print every style on one line: color scheme, mood, what it suits and what it does not |
| `slide style preview` | `<slug>` | — | Print the colors and fonts of a style |
| `slide validate` | — | `--workspace <path>`, `--output <format>` (default: `concise`), `--slide <file>`, `--report-file <path>` | Geometric quality gate — renders slides via puppeteer-core and checks overflow/overlap/font-size |
| `stack detect` | `[dir]` | `--json`, `--output <format>` | List the backend, frontend and mobile parts of a project from its manifests; reads only |
| `star` | — | — | Star oh-my-agent on GitHub |
| `state activate` | `<session-id>` | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Set the active session for a category |
| `state archive` | — | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Move inactive terminal sessions to the state archive |
| `state decisions list` | `[workflow]` | `--agent <id>`, `--json`, `--output <format>` | List workflow checkpoints or available agent decision subjects |
| `state emit` | `<kind> [payload]` | `--session-id <id>`, `--category <category>` (default: `main`), `--vendor <vendor>`, `--vendor-sid <vendorSid>`, `--parent-event-id <eventId>`, `--causality-key <key>`, `--ts <iso>`, `--no-mirror`, `--json`, `--output <format>` | Append an OMA L1 workflow event |
| `state get` | `<sid>` | `--json`, `--output <format>` | Inspect one OMA L1 session by ID |
| `state inject-log get` | `<session-id> <file>` | `--json`, `--output <format>` | Print one inject audit log entry for a session |
| `state inject-log list` | `<sid>` | `--entry <file>`, `--json`, `--output <format>` | List or view per-boundary inject audit logs |
| `state list` | — | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Inspect OMA L1 workflow state |
| `state migrate` | — | `--runtime`, `--include-active`, `--dry-run`, `--json`, `--output <format>` | Migrate project state to the home profile |
| `state purge` | — | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Delete inactive sessions older than --older-than |
| `state repair` | — | `--dry-run`, `--json`, `--output <format>` | Repair OMA L1 workflow state files |
| `state summary` | `[sid]` | `--category <category>` (default: `main`), `--json`, `--output <format>` | Export a session summary to the coordination store |
| `state sync-views` | — | `--session-id <id>`, `--json`, `--output <format>` | Project L1 workflow events and agent-run receipts into coordination Markdown views |
| `state trajectory` | `[sid]` | `--category <category>` (default: `main`), `--open`, `--width <columns>`, `--sequence`, `--ascii`, `--json`, `--output <format>` | Show a session trajectory: L1 events joined with vendor transcripts |
| `state verify` | — | `--workflow <workflow>`, `--checkpoint <checkpoint>`, `--instance <id>`, `--session-id <id>`, `--category <category>` (default: `main`), `--no-emit-missing`, `--json`, `--output <format>` | Verify that a workflow checkpoint, or a whole run, has its decisions |
| `stats get` | — | `--json`, `--output <format>` | View productivity metrics |
| `stats reset` | — | `--json`, `--output <format>` | Reset productivity metrics data |
| `test-smells` | `[files...]` | `--base <ref>`, `--project-root <path>` (default: `.`), `--options <json>`, `--explain [smells...]`, `--json`, `--output <format>` | Find test smells in Vitest, pytest and Dart tests with oma-code |
| `uninstall` | — | `--target <name>`, `--workflows-dir <path>`, `--dry-run`, `-y, --yes` | Remove oh-my-agent's owned files (preserves oma-config.yaml, mcp.json, and user-authored skills) |
| `update` | — | `-f, --force`, `--with-new-skills`, `--ci`, `-y, --yes`, `--allow-downgrade`, `--all`, `--vendor <vendors>`, `--preset <name>` | Update skills to latest version from registry |
| `update mcp` | — | `-y, --yes`, `--ci`, `--all`, `--vendor <vendors>`, `--preset <name>` | Choose browsers and sync the configured code-intelligence MCP server |
| `vault delete` | `<name>` | — | Remove a secret from the keychain and the index |
| `vault get` | `<name>` | — | Print stored value to stdout (for: export KEY=$(oma vault get &lt;name&gt;)) |
| `vault list` | — | `--json` | List stored secret names (values never displayed) |
| `vault store` | `<name>` | `--value <value>` | Store a secret under &lt;name&gt; (interactive password prompt) |
| `verify agent` | `<agent-type>` | `-w, --workspace <path>` (default: current directory), `--session-id <id>`, `--task-id <id>`, `--run-id <id>`, `--json`, `--output <format>` | Run the check battery on one agent's output. Roles: architecture, design, qa, judge, pm, engineer, backend, frontend, mobile, db, debug, refactor, docs, tf-infra, explore (or the full agent name, such as db-engineer) |
| `verify judge` | — | `--session-id <id>`, `--iteration <n>`, `--no-emit`, `--json`, `--output <format>` | Check that the /oma-mode judge report is bound to an independent judge run |
| `verify reviews` | — | `--session-id <id>`, `--no-emit`, `--json`, `--output <format>` | Check that each due /ultrawork review has a reviewer run of its own |
| `version` | — | — | Show version number |
| `video compose` | `<runDir>` | `--output <format>` (default: `text`), `--refresh`, `--offline` | Scaffold the run's Hyperframes project on the latest toolchain + heygen-com/hyperframes; prints the authoring contract |
| `video doctor` | — | `--output <format>` (default: `text`), `--install`, `--upgrade`, `--install-mpt`, `--install-strudel` | Check video provider and compositor readiness |
| `video generate` | `<brief...>` | `--mode <mode>`, `--aspect <aspect>`, `--locale <lang>`, `--captions <style>`, `--visual <mode>`, `--voice <profile>`, `--music <mode>`, `--duration <sec>`, `--compositor <name>`, `--capture <path>`, `--source <kind>` (default: `file`), `--url <url>`, `--device <name>`, `--ready-selector <css>`, `--show-cursor`, `--polish`, `--capture-timeout <sec>`, `--capture-stop <mode>`, `--output-dir <path>`, `--allow-external-output`, `--max-usd <n>`, `--seed <n>`, `--timeout <duration>`, `-y, --yes`, `--force`, `--dry-run`, `--script <path>`, `--output <format>` (default: `text`), `--no-brief-in-manifest` | Generate a video run directory from a brief |
| `video provider list` | — | `--output <format>` (default: `text`) | List video providers and availability |
| `video render` | `<runDir>` | `--output <format>` (default: `text`) | Re-render a run directory from render-spec.json |
| `visualize` | — | `--focus <node-or-path>`, `--affected <paths...>`, `--json`, `--output <format>` | Visualize project structure as a dependency graph |
| `voice say` | `<text...>` | `--profile <name>`, `--output-file <file>`, `--language <code>`, `--engine <engine>`, `--force`, `--no-manifest` | Write the text as speech to a WAV file; plays nothing |
| `voice transcribe` | `<file>` | `--output-file <file>`, `--language <code>`, `--model <size>`, `--force` | Write what is said in an audio file to a Markdown file |

<!-- oma:generated cli-registry:end -->

---

## Zobacz też {#see-also}

- [Polecenia CLI](./commands.md): działanie i przykłady dla każdego polecenia.
- Pliki reguł dostawców (`.cursor/rules`, ...) są regenerowane przez [`oma link <vendor>`](./commands.md#link), a nie przez osobne polecenie `export`.
- [Referencja konfiguracji](../guide/configuration-reference.md): klucze konfiguracji, które nadpisują te flagi.
- [Automatyczne aktualizacje](../guide/automated-updates.md): uruchamianie `oma update` z GitHub Action.
- [Instalacja globalna](../guide/global-install.md): katalogi główne instalacji projektowej i globalnej.
- [Rozwiązywanie problemów](../guide/troubleshooting.md)
