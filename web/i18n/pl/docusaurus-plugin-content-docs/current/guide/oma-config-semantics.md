---
title: "Przewodnik: semantyka oma-config.yaml"
sidebar_label: Ładowanie konfiguracji
description: Jak OMA wczytuje globalne i projektowe ustawienia YAML oraz nakłada ustawienia lokalne.
---

## Przegląd

OMA odczytuje globalne wartości domyślne z `$OMA_HOME/.agents/` (domyślnie `~/.oma/.agents/`),
a następnie nakłada na nie najbliższy projektowy katalog `.agents/` znaleziony powyżej katalogu roboczego.
Każdy zakres może mieć następujące warstwy:

- **Współdzielona**: `oma-config.yaml`.
- **Lokalna**: `oma-config.local.yaml`.

Współdzielone i lokalne ustawienia projektu nadpisują ustawienia globalne. Różne katalogi główne
projektów nadrzędnych nigdy nie są scalane; pusty najbliższy katalog `.agents/` nadal wyznacza granicę
projektu. Globalne wartości domyślne nie zmieniają tożsamości projektu. Obsługiwane klucze i wartości domyślne opisano w
[konfiguracji referencyjnej](/docs/guide/configuration-reference).

## Przebieg rozstrzygania

OMA wykonuje te same kroki dla zakresu globalnego i dla najbliższego zakresu projektu, a następnie scala oba wyniki:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Gdy nie znaleziono projektowego katalogu `.agents/` albo przechodzenie w górę dociera do samego globalnego katalogu `.agents/`, używany jest wyłącznie wynik globalny.

## Tabela priorytetu {#precedence-table}

Późniejsze wiersze wygrywają. Zwykłe mapy są scalane rekurencyjnie; tablice, skalary i `null` zastępują wcześniejszą wartość.

| Kolejność | Warstwa | Zasada |
|:-----:|-------|------|
| 1 | Globalny `oma-config.yaml` | OMA odczytuje wspólną konfigurację z `.agents/oma-config.yaml`. |
| 2 | Globalny `oma-config.local.yaml` | Nieprawidłowy plik lokalny przerywa wczytywanie konfiguracji. |
| 3 | Projektowy `oma-config.yaml` | Najbliższy projektowy katalog `.agents/` w katalogu roboczym lub powyżej niego. |
| 4 | Projektowy `oma-config.local.yaml` | Nieprawidłowy plik lokalny przerywa wczytywanie konfiguracji. |
| 5 | `OMA_MODEL_PRESET` | Niepusta wartość zastępuje `model_preset` dla tego procesu. Pusta wartość jest błędem. |

:::tip[Który plik edytować?]
OMA odczytuje wspólną konfigurację z `.agents/oma-config.yaml`. W każdym zakresie ustawienia z `oma-config.local.yaml` mają pierwszeństwo przed `oma-config.yaml`. `oma doctor --profile` wymienia wczytane pliki w sekcji **Configuration sources**.
:::

Aby ustawić lokalne nadpisanie projektu, umieść w lokalnym pliku tylko zmienione liście. Na przykład lokalny wybór modelu może pozostać poza plikiem współdzielonym:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Uruchom polecenie z projektu, aby wybrany został najbliższy katalog `.agents/`. Niepoprawny plik lokalny kończy się wyraźnym błędem; napraw go albo usuń przed ponowieniem próby.

## Sprawdzanie konfiguracji

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Uruchom `oma update`, aby przenieść starszą konfigurację CUE. OMA tworzy kopię zapasową plików i konwertuje zmienione ustawienia, jeśli dostępne jest `cue`. Jeśli konwersja się nie powiedzie, OMA zachowa stary plik. Przenieś jego ustawienia do odpowiedniego wspólnego lub lokalnego pliku YAML.

| Objaw lub komunikat | Przyczyna | Rozwiązanie |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | Zmienna jest wyeksportowana, ale pusta | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Literówka albo nazwa zdefiniowana pod usuniętym kluczem `custom_presets` | Użyj presetu wymienionego w komunikacie błędu |
| `Legacy preset name "..." is no longer valid` | Klucz sprzed zmiany nazwy, np. `claude-only` | Zmień nazwę zgodnie z komunikatem albo uruchom `oma update` |
| `[model-registry] User inline model "..." failed validation` | Niekompletny lub niepoprawny wpis `models:` | Zobacz [Wstawianie slugów modeli](/docs/guide/per-agent-models#inlining-model-slugs) |

## Wartości domyślne

| Klucz | Domyślna wartość | Kiedy stosowana |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Oba pliki nie istnieją albo brakuje klucza |
| `serena.mode` | `bridge` | Oba pliki nie istnieją albo brakuje klucza |
| `serena.auto_update` | `true` | Oba pliki nie istnieją albo brakuje klucza |
| `telemetry` | `false` | Oba pliki nie istnieją albo brakuje klucza |
| `vendor_auto_update` | nieustawione | Oba pliki nie istnieją albo brakuje klucza; ustawienia aktualizacji dostawców pozostają wtedy bez zmian |
| `language` | `en` | Oba pliki nie istnieją albo brakuje klucza |
| `model_preset` | Wymagane | Dostarczony szablon projektu używa `auto`; schemat wymaga niepustej wartości. |
| `translation_voice` | `balanced` | Oba pliki nie istnieją albo brakuje klucza |
| `timezone` | Strefa systemowa | Oba pliki nie istnieją albo brakuje klucza |

## Uzasadnienie kolejności odczytu

Edytuj `~/.oma/.agents/oma-config.yaml` (przy ustawionym `OMA_HOME`: `<OMA_HOME>/.agents/oma-config.yaml`),
aby ustawić wartości domyślne dla całego użytkownika. Współdzielone i lokalne pliki projektu nadpisują te wartości
bez dziedziczenia niepowiązanych projektów nadrzędnych. Wybór `none` w projekcie
dla pamięci semantycznej nadpisuje globalny wybór AgentMemory.

## Uwagi {#notes}

- `language` w `oma-config.yaml` steruje językiem odpowiedzi agenta. Instalacja zachowuje zapisaną wartość zarówno w trybie interaktywnym, jak i bez nadzoru. Nowe instalacje czytają `LC_ALL`, `LC_MESSAGES`, a potem `LANG`, a gdy żadna nie jest ustawiona, wracają do lokalizacji runtime. Sufiksy regionu, pisma i kodowania mapują się na obsługiwany język bazowy; nieobsługiwane lokalizacje, `C` i `POSIX` używają `en`. Nie ma pytania o język. Komunikaty ostrzegawcze instalacji i aktualizacji używają lokalizacji systemu (`$LANG`).
- `auto_update_cli` używa nadpisań projektu przed globalnymi wartościami domyślnymi i jest domyślnie włączone, gdy żaden zakres go nie ustawia.
- `telemetry` (domyślnie `false`) mapuje się na wyłączenie telemetrii właściwe dla każdego vendora, zapisywane przez `oma install` / `oma update` / `oma link`: Claude `DISABLE_TELEMETRY` + `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen `privacy.usageStatisticsEnabled`, Codex `analytics.enabled` + `feedback.enabled`, Grok `[features] telemetry` oraz Antigravity (agy) `enableTelemetry` w `~/.gemini/antigravity-cli/settings.json`. Ustawienie `telemetry: true` ponownie włącza telemetrię, usuwając wyłączenie oma dla danego vendora.
- `vendor_auto_update` domyślnie nie jest ustawione i oma nie zmienia wtedy ustawień aktualizacji żadnego vendora. `false` sprawia, że `oma install` / `oma update` / `oma link` zapisują wyłączenie aktualizacji właściwe dla vendora: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` i Qwen `general.enableAutoUpdate` w konfiguracji projektu; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` i Copilot `autoUpdate` w konfiguracji użytkownika każdego CLI, gdy to CLI utworzyło już swój katalog konfiguracji. `true` usuwa wyłączenia zapisane przez oma. Antigravity, Cursor, pi, Command Code, ZCode i Hermes nie mają wyłączenia w pliku konfiguracji i nie są zmieniane.
- `diagram` jest wycofane i ignorowane: `archify` i `stack-diagram` są teraz rozstrzygane bezpośrednio jako nadrzędne umiejętności agenta, bez osobnego polecenia CLI i bez sekcji konfiguracji. Zobacz [Silnik diagramów](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` ogranicza częstotliwość kontroli najnowszych wersji dla uruchamianego per run toolchainu HyperFrames (`oma video compose`, `oma update`); umiejętności heygen-com/hyperframes są instalowane przez CLI skills.
- `market` (`path|python|save_dir`) konfiguruje zainstalowany silnik `last30days` za `oma market`; `managed|channel|check_interval_min` są przestarzałe i ignorowane. Zobacz [Badanie rynku](/docs/guide/market-research).
- Typowany schemat runtime obejmuje `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` oraz rzadkie sekcje umiejętności. Dostarczone szablony zawierają też bloki należące do konsumentów, takie jak `scm`, `memory`, `serena_reaper` i `mcp`; ich konsumenci są właścicielami zagnieżdżonych kluczy. Nie wnioskuj o kluczu na podstawie tej listy — użyj [konfiguracji referencyjnej](/docs/guide/configuration-reference) i przewodnika funkcji dla danego bloku.
- Bezpośrednia edycja `oma-config.yaml` jest bezpieczna. `oma install` i `oma update` używają zamiany pól na poziomie wyrażeń regularnych i zachowują edytowane przez użytkownika klucze, którymi nie zarządzają (np. własne nadpisania `agents:` i `session.quota_cap`).
- `oma update` dodatkowo dopisuje klucze najwyższego poziomu zdefiniowane w dostarczonym szablonie, których brakuje w pliku (z wartościami domyślnymi szablonu), pod znacznikiem `# Added by oma update`. Posiadane już klucze nigdy nie są modyfikowane — ich istniejąca zawartość pozostaje identyczna bajtowo. Klucze celowo usunięte pojawią się ponownie z wartością domyślną szablonu; aby zrezygnować, ustaw wartość jawnie zamiast usuwać klucz.
