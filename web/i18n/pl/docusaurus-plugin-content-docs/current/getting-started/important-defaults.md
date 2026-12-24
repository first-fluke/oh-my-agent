---
title: Ważne wartości domyślne
description: Wartości domyślne oh-my-agent wpływające na routing, wybór modelu, dostawców, aktualizacje, telemetrię, Browser MCP, transport Sereny i odzyskiwanie workflowów.
---

# Ważne wartości domyślne

Te wartości domyślne dotyczą zainstalowanego runtime’u OMA. Załadowanie jednej umiejętności przez
`skills use` dostarcza instrukcji bez konfigurowania hooków projektu, dostawców
ani usług. Zacznij od [Wybierz konfigurację](./choose-setup.md), aby wybrać tę ścieżkę zadania
albo instalację runtime’u.

Wartości domyślne dobrano tak, aby pierwszy projekt był użyteczny, a konfiguracja należąca do użytkownika pozostawała stabilna. Są rozstrzygane w czasie działania, więc pominięty klucz może zachowywać się inaczej niż jawnie pusta wartość. Zacznij tutaj, gdy harness działa, ale inaczej, niż oczekujesz.

## Wartości domyślne wpływające na pierwsze uruchomienie

| Obszar | Wartość domyślna | Skutek | Nadpisanie |
|---|---|---|---|
| Język odpowiedzi | Zapisany język, w przeciwnym razie język systemu; zapasowo `en` | Instalacja wykrywa język bez pytania. Locale regionalne są mapowane na obsługiwany język bazowy, np. `ko_KR.UTF-8` → `ko`; nieobsługiwane locale używają `en`. Język promptu użytkownika ma pierwszeństwo przed tym ustawieniem. | `language` w `.agents/oma-config.yaml` |
| Routing modeli ([preset modelu](./glossary.md#model-preset)) | `auto` | Używana jest natywna konfiguracja agentów bieżącego runtime’u. Nieznane runtime’y wracają do `agents.default.cli`, gdy jest ustawione. | `model_preset`, `agents.default.cli` albo `agents.<id>` |
| Treść umiejętności ([preset umiejętności](./glossary.md#skill-preset)) | Interaktywny wybór; `all` przy instalacji nienadzorowanej, chyba że podano `--preset` | Preset wybiera umiejętności. Pliki współdzielone, wszystkie definicje workflowów i agentów, hooki oraz konfiguracja dostawców pozostają częścią instalacji runtime’u; pozostałe istniejące umiejętności są zachowywane. | `oma install --preset <name>`; zobacz [limity presetów](./installation.md#presets) |
| Inteligencja kodu ([dostawca możliwości](./glossary.md#capability-provider)) | `serena` | Nowa instalacja próbuje zainstalować Serenę i podłącza jej konfigurację MCP. | `providers.code_intelligence: gortex` albo `serena` |
| Strażnik wyszukiwania kodu | `block` | Dopóki skonfigurowany jest dostawca inteligencji kodu, hook PreToolUse odmawia użycia natywnych `Grep`/`Glob` oraz rekurencyjnego wyszukiwania w powłoce (`rg`, `grep -r`, `find -name`) i kieruje agenta do narzędzi dostawcy. Wyszukiwania ograniczone do potwierdzonych wykluczeń lub ścieżek spoza projektu są dozwolone. Hook nie reklamuje obejścia dla kodu źródłowego projektu. | `providers.code_intelligence_guard: off` |
| Strażnik ról | włączony | W Claude Code i Codex hook PreToolUse odrzuca edycje projektu przez role, które tylko recenzują lub badają, oraz edycje `.agents/` przez każdą rolę. Pliki z ich wynikami są dozwolone. Edycji przez polecenie powłoki nie widzi. | `role_guard.enabled: false` |
| Pamięć semantyczna | `agentmemory` | Instalacja i aktualizacja ponownie używają działającego endpointu AgentMemory albo instalują i uruchamiają zarządzaną usługę lokalną. Jeśli instalacja, uruchomienie lub health check AgentMemory się nie powiedzie, `oma install` i `oma update` wyświetlą ostrzeżenie i mimo to zakończą działanie; uruchom `oma memory status` i `oma memory setup --start`, aby to naprawić. Jawne niestandardowe endpointy są sprawdzane bez zastępowania. | `providers.semantic_memory: honcho` albo `none`; `OMA_NO_AGENTMEMORY=1` pomija konfigurację AgentMemory. |
| Wyszukiwanie w sieci | `native` | Wyszukiwanie korzysta z natywnego kanału sieciowego runtime’u, chyba że wybrano dostawcę. | `providers.web` |
| Dostawca dokumentacji | `context7` | Gdy umiejętność tego zażąda, wyszukiwanie dokumentacji korzysta z dostawcy Context7. | `providers.docs` |
| Telemetria | wyłączona | Podczas linkowania OMA zapisuje ustawienia rezygnacji z telemetrii dostawców. | `telemetry: true` |
| Automatyczna aktualizacja CLI | włączona | CLI sprawdza dostępność aktualizacji, chyba że je wyłączysz. Gdy zasoby projektu są nowsze niż CLI, hooki informują o tym agenta i aktualizują w tle wyłącznie CLI. | `auto_update_cli: false` |
| Format daty | `ISO` | Daty używają formatu ISO, gdy projekt nie ustawi innego formatu. | `date_format: US` albo `EU` |
| Strefa czasowa | systemowa strefa czasowa | Zaplanowane i raportowane godziny są zgodne z hostem, gdy `timezone` jest pominięte. | `timezone: Australia/Sydney` (albo inna nazwa IANA) |
| Transport Sereny | `bridge` | Sesje współdzielą jeden serwer Sereny na projekt. Bridge jest jedyną drogą: sam uruchamia ponownie demona, który padł w trakcie sesji, i nie ma automatycznego powrotu do stdio. | `serena.mode: stdio` |
| Automatyczna aktualizacja Sereny | włączona | `oma update` aktualizuje lokalne narzędzie Sereny, gdy jest to możliwe. | `serena.auto_update: false` |
| Zaufanie projektów Sereny | zaufaj wszystkim projektom | W nowych konfiguracjach Sereny 2.x, gdy `trusted_project_path_patterns` brakuje lub jest puste, OMA ustawia `["**"]`, aby obowiązywały `ls_specific_settings` projektu. Zaufanie do projektu pozwala też na jego `activation_command`; wzorce zdefiniowane przez użytkownika nigdy nie są nadpisywane. | `serena.trust_all_projects: false` |
| Browser DevTools MCP | nieustawione | Istniejące wpisy przeglądarek są zachowywane; nowa instalacja interaktywna oferuje `aside`. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` albo `[]` |
| Serena Reaper | ścieżka harmonogramu wyłączona | `serena_reaper.enabled: false` pozostawia okresowe sprzątanie nieaktywne. Interaktywne `oma serena reap` nadal działa. | `serena_reaper.enabled: true` oraz `oma serena reaper enable` |

Nazwy dostawców i wartości domyślne pochodzą z loaderów runtime’u oraz promptów instalatora. Plik konfiguracji wygenerowany przez instalator zawiera komentarze dla dostępnych sekcji; użyj ich jako przewodnika po schemacie właściwym dla danej wersji.

## Priorytet konfiguracji

OMA ładuje globalne wartości domyślne z `$OMA_HOME/.agents/` (domyślnie `~/.oma/.agents/`), a następnie nakłada na nie wspólną konfigurację najbliższego projektowego `.agents/` oraz jej plik lokalny. Różne nadrzędne katalogi główne projektów nie są scalane. `OMA_MODEL_PRESET` nadpisuje `model_preset` po załadowaniu plików. Nieprawidłowa lokalna konfiguracja zatrzymuje ładowanie. W każdym zakresie ustawienia z `oma-config.local.yaml` mają pierwszeństwo przed `oma-config.yaml`.

Routing modeli ma dwa szczególne przypadki przed kolejnością stałego presetu:

- Przy `model_preset: auto` używana jest natywna konfiguracja agenta/modelu bieżącego runtime’u. Jawne nadpisania `agents.<id>` nadal mają pierwszeństwo; nieznany runtime może użyć `agents.default.cli`.
- Przy `model_preset: free` (albo dowolnym innym dostawcy LLM `providers.<name>`) potomne uruchomienia używają tej bramy. `providers.free.default_model` wybiera model bramy i zastępuje przypięcia modeli per agent; gdy jest pominięty, używane jest `FREELLM_MODEL` albo zapasowa wartość dostawcy `auto`.

Dla stałego presetu obowiązuje następująca kolejność:

1. Jawne nadpisanie `agents.<id>`.
2. Wpis wbudowanego presetu dla danej roli. Rola, której preset nie wymienia, podąża za runtime'em, tak jak przy `auto`.

`agents.default.cli` odczytuje tylko `oma agent spawn`: wskazuje dostawcę uruchamianego, gdy runtime jest nieznany. `custom_presets` i `agents.orchestrator` nie są już odczytywane; `oma doctor` wymienia je, gdy plik konfiguracji nadal je zawiera.

Preset `free` dostarcza wartości domyślne dla wszystkich trzech ustawień dostawcy: `base_url` to `http://127.0.0.1:31415/v1`, `api_key_env` to `FREELLM_API_KEY` (akceptowany jest też alias zgodności `FREELLMAPI_API_KEY`), a `model` to `auto`. Nadal potrzebny jest działający klucz API we wskazanej zmiennej środowiskowej; nie ma zapasowego dostawcy. Ustaw te wartości w `oma-config.local.yaml`, gdy mają pozostać lokalne dla komputera, albo użyj `FREELLM_BASE_URL` i `FREELLM_MODEL` do nadpisań na poziomie procesu.

## Wartości domyślne o zaskakujących skutkach

Pominięty klucz `mcp.devtools_browsers` oznacza „pozostaw bieżące wpisy przeglądarek bez zmian”. Jawnie pusta lista usuwa wpisy przeglądarek podczas uzgadniania. Procesy Browser MCP działają osobno dla każdej sesji agenta, więc włączaj je tylko wtedy, gdy zadanie steruje przeglądarką.

Domyślny tryb Sereny `bridge` ogranicza liczbę zduplikowanych procesów serwera językowego, gdy kilku agentów pracuje w jednym projekcie. Nie ma automatycznego powrotu do stdio: bridge jest jedyną drogą i sam się odbudowuje — gdy współdzielony demon padnie w trakcie sesji, uruchamia nowy i ponownie inicjuje sesję, a gdy Serena jest niedostępna, guard wyszukiwania kodu przestaje blokować wyszukiwanie natywne. `stdio` pozostaje jawnym wyborem dla ścisłej izolacji procesów. Serena sama naprawia swoje dzieci serwera językowego przy następnym wywołaniu narzędzia; reaper pamięci jest oddzielny i nie trzeba go włączać do normalnej pracy.

Serena 2.x pozostawia `trusted_project_path_patterns` puste w nowych konfiguracjach, co oznacza, że `ls_specific_settings` na poziomie projektu (w tym ustawienia OMA dotyczące SDK Darta i leniwej analizy) są ignorowane. OMA domyślnie ufa wszystkim projektom, zapisując `trusted_project_path_patterns: ["**"]` tylko wtedy, gdy klucza brakuje lub jest pusty; istniejące wzorce użytkownika są zachowywane. Ponieważ zaufane projekty mogą również uruchamiać `activation_command`, ustaw `serena.trust_all_projects: false` w `oma-config.yaml`, jeśli nie chcesz, aby OMA zarządzał zaufaniem.

Domyślne ustawienie telemetrii to rezygnacja. Ustawienie `telemetry: true` usuwa wpisy rezygnacji OMA dostawców przy następnym linkowaniu lub aktualizacji, co może ponownie włączyć funkcje dostawcy zależne od telemetrii. To ustawienie steruje zmianami integracji dostawców; nie zmienia plików kosztu sesji zapisywanych przez OMA na potrzeby własnego rozliczania.

Raportowanie użycia przez Serenę to osobne ustawienie, domyślnie wyłączone: OMA ustawia `SERENA_USAGE_REPORTING=false` dla Sereny, którą uruchamia, oraz we wpisach MCP `stdio`, które zapisuje. Aby zachować raportowanie, ustaw zmienną na `true` w swoim środowisku lub w bloku `env` wpisu MCP Sereny, który ma tam pierwszeństwo.

## Ścieżki odzyskiwania

| Objaw | Najpierw sprawdź | Odzyskiwanie |
|---|---|---|
| Pliki dostawcy są nieaktualne | `oma doctor` i `oma link --dry-run` | Uruchom `oma link <vendor>` po edycji `.agents/`; zachowaj SSOT jako źródło. |
| Model nie jest akceptowany | `oma doctor --profile` | Przełącz na `auto`, użyj wbudowanego presetu albo zdefiniuj slug modelu pod `models:`. |
| Narzędzia Sereny przekraczają limit czasu | `oma doctor` i sekcja dostawcy | Spróbuj `serena.mode: stdio`; jeśli problemem jest pamięć, wyświetl podgląd za pomocą `oma serena reap --dry-run`. |
| [Trwały workflow](./glossary.md#persistent-workflow) nie chce się zatrzymać | `.agents/state/*-state.json` | Powiedz `workflow done`; sprawdź plik stanu tylko wtedy, gdy workflow nie posprzątał po sobie. |
| Zaplanowany reaper nic nie robi | Sekcja Serena Reaper w `oma doctor` | Ustaw `serena_reaper.enabled: true`, a następnie uruchom `oma serena reaper enable`. |
| Lokalna konfiguracja uniemożliwia start | Ścieżka błędu w `oma doctor` | Popraw albo usuń lokalną nakładkę. |

Kontynuuj przez [Instalację](./installation.md), [Konfigurację modeli per agent](../guide/per-agent-models.md) albo [semantykę konfiguracji OMA](../guide/oma-config-semantics.md). Problemy, których tu nie wymieniono, opisuje [Rozwiązywanie problemów](../guide/troubleshooting.md).
