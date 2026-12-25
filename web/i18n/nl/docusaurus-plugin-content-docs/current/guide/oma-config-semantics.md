---
title: "Gids: Semantiek van oma-config.yaml"
sidebar_label: Configuratie laden
description: Hoe OMA globale en projectgebonden YAML-instellingen laadt en lokale instellingen toepast.
---

## Overzicht

OMA leest globale standaardwaarden uit `$OMA_HOME/.agents/` (standaard `~/.oma/.agents/`)
en legt daar de dichtstbijzijnde project-`.agents/` overheen die boven de werkmap wordt gevonden.
Elke scope kan deze lagen hebben:

- **Gedeeld**: `oma-config.yaml`.
- **Lokaal**: `oma-config.local.yaml`.

Gedeelde en lokale projectinstellingen overschrijven globale instellingen. Verschillende
bovenliggende projectroots worden nooit samengevoegd; een lege dichtstbijzijnde `.agents/` is nog steeds een
projectgrens. Globale standaardwaarden veranderen de projectidentiteit niet. Zie de
[configuratiereferentie](/docs/guide/configuration-reference) voor ondersteunde sleutels en standaardwaarden.

## Resolutieproces

OMA voert dezelfde stappen uit voor de globale scope en voor de dichtstbijzijnde projectscope, en voegt daarna de twee resultaten samen:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Als er geen project-`.agents/` wordt gevonden, of als de zoektocht de globale `.agents/`-map zelf bereikt, wordt alleen het globale resultaat gebruikt.

## Voorrangstabel {#precedence-table}

Latere rijen winnen. Gewone maps worden recursief samengevoegd; arrays, scalars en `null` vervangen de eerdere waarde.

| Volgorde | Laag | Regel |
|:-----:|-------|------|
| 1 | Globale `oma-config.yaml` | OMA leest de gedeelde configuratie uit `.agents/oma-config.yaml`. |
| 2 | Globale `oma-config.local.yaml` | Een ongeldig lokaal bestand stopt het laden van de configuratie. |
| 3 | Project-`oma-config.yaml` | Dichtstbijzijnde project-`.agents/` in of boven de werkmap. |
| 4 | Project-`oma-config.local.yaml` | Een ongeldig lokaal bestand stopt het laden van de configuratie. |
| 5 | `OMA_MODEL_PRESET` | Een niet-lege waarde vervangt `model_preset` voor dat proces. Een lege waarde is een fout. |

:::tip[Welk bestand bewerk ik?]
OMA leest de gedeelde configuratie uit `.agents/oma-config.yaml`. Binnen elk bereik heeft `oma-config.local.yaml` voorrang op `oma-config.yaml`. `oma doctor --profile` toont de geladen bestanden onder **Configuration sources**.
:::

Zet voor een projectlokale override alleen de gewijzigde leaves in het lokale bestand. Zo houd je bijvoorbeeld een lokale modelkeuze buiten het gedeelde bestand:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Voer de opdracht vanuit het project uit, zodat de dichtstbijzijnde `.agents/`-map wordt geselecteerd. Een ongeldig lokaal bestand geeft een duidelijke fout; herstel of verwijder het voordat je opnieuw probeert.

## Je configuratie controleren

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Voer `oma update` uit om een oudere CUE-configuratie te migreren. OMA maakt een reservekopie van de originele bestanden en zet aangepaste instellingen om als `cue` beschikbaar is. Bij een mislukte conversie blijft het oude bestand bewaard. Verplaats de instellingen naar het bijbehorende gedeelde of lokale YAML-bestand.

| Symptoom of melding | Oorzaak | Oplossing |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | De variabele is geëxporteerd maar leeg | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Typfout, of een naam die onder de verwijderde sleutel `custom_presets` was gedefinieerd | Gebruik een preset die in de foutmelding wordt genoemd |
| `Legacy preset name "..." is no longer valid` | Een sleutel van vóór de hernoeming, zoals `claude-only` | Hernoem hem zoals de melding aangeeft, of voer `oma update` uit |
| `[model-registry] User inline model "..." failed validation` | Een onvolledige of ongeldige vermelding in `models:` | Zie [Modelslugs inline opnemen](/docs/guide/per-agent-models#inlining-model-slugs) |

## Standaardwaarden

| Sleutel | Standaard | Wanneer toegepast |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Beide bestanden ontbreken of de sleutel ontbreekt |
| `serena.mode` | `bridge` | Beide bestanden ontbreken of de sleutel ontbreekt |
| `serena.auto_update` | `true` | Beide bestanden ontbreken of de sleutel ontbreekt |
| `telemetry` | `false` | Beide bestanden ontbreken of de sleutel ontbreekt |
| `vendor_auto_update` | niet ingesteld | Beide bestanden ontbreken of de sleutel ontbreekt; de update-instellingen van de vendors blijven dan ongemoeid |
| `language` | `en` | Beide bestanden ontbreken of de sleutel ontbreekt |
| `model_preset` | Vereist | De meegeleverde projectsjabloon gebruikt `auto`; het schema vereist een niet-lege waarde. |
| `translation_voice` | `balanced` | Beide bestanden ontbreken of de sleutel ontbreekt |
| `timezone` | Systeemtijdzone | Beide bestanden ontbreken of de sleutel ontbreekt |

## Reden voor de leesvolgorde

Bewerk `~/.oma/.agents/oma-config.yaml` (met `OMA_HOME` ingesteld: `<OMA_HOME>/.agents/oma-config.yaml`)
voor gebruikersbrede standaardwaarden. Gedeelde/lokale projectbestanden overschrijven die standaardwaarden
zonder niet-gerelateerde bovenliggende projecten te erven. Een projectselectie `none`
voor semantisch geheugen overschrijft de globale AgentMemory-selectie.

## Opmerkingen {#notes}

- `language` in `oma-config.yaml` bepaalt de antwoordtaal van agenten. De installatie behoudt een opgeslagen waarde in zowel de interactieve als de onbeheerde modus. Nieuwe installaties lezen `LC_ALL`, daarna `LC_MESSAGES` en dan `LANG`, en vallen terug op de runtime-locale wanneer geen van die variabelen is ingesteld. Regionale, script- en encoding-achtervoegsels worden omgezet naar een ondersteunde basistaal; niet-ondersteunde locales, `C` en `POSIX` gebruiken `en`. Er is geen taalprompt. Waarschuwingen bij installatie en updates gebruiken de systeemlocale (`$LANG`).
- `auto_update_cli` gebruikt projectoverrides vóór globale standaardwaarden en staat standaard aan wanneer geen van beide scopes de sleutel instelt.
- `telemetry` (standaard `false`) wordt vertaald naar de eigen opt-out van elke vendor. `oma install`, `oma update` en `oma link` schrijven die waarden als volgt: Claude `DISABLE_TELEMETRY` + `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen `privacy.usageStatisticsEnabled`, Codex `analytics.enabled` + `feedback.enabled`, Grok `[features] telemetry` en Antigravity (agy) `enableTelemetry` in `~/.gemini/antigravity-cli/settings.json`. Met `telemetry: true` meld je je opnieuw aan door oma’s opt-out voor die vendor te verwijderen.
- `vendor_auto_update` is standaard niet ingesteld, en oma laat dan de update-instellingen van elke vendor ongemoeid. `false` schrijft bij `oma install` / `oma update` / `oma link` de eigen update-opt-out van de vendor: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` en Qwen `general.enableAutoUpdate` in de projectconfiguratie; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` en Copilot `autoUpdate` in de gebruikersconfiguratie van elke CLI, zodra die CLI zijn configuratiemap heeft aangemaakt. `true` verwijdert de opt-outs die oma heeft geschreven. Antigravity, Cursor, pi, Command Code, ZCode en Hermes hebben geen opt-out in een configuratiebestand en worden niet gewijzigd.
- `diagram` is buiten gebruik gesteld en wordt genegeerd: `archify` en `stack-diagram` worden nu rechtstreeks als upstream agent-skills opgelost, zonder eigen CLI-commando en zonder configuratiesectie. Zie [Diagramengine](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` beperkt hoe vaak de per-run HyperFrames-toolchain op de nieuwste versies wordt gecontroleerd (`oma video compose`, `oma update`); de heygen-com/hyperframes-skills zijn installs via de skills-CLI.
- `market` (`path|python|save_dir`) configureert de geïnstalleerde `last30days`-engine achter `oma market`; `managed|channel|check_interval_min` zijn verouderd en worden genegeerd. Zie [Market Research](/docs/guide/market-research).
- Het getypeerde runtime-schema dekt `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` en de sparse skillsecties. Meegeleverde sjablonen bevatten ook blokken die door consumers worden beheerd, zoals `scm`, `memory`, `serena_reaper` en `mcp`; hun consumers beheren de geneste sleutels. Leid geen sleutel af uit deze lijst: gebruik de [configuratiereferentie](/docs/guide/configuration-reference) en de featuregids voor dat blok.
- `oma-config.yaml` rechtstreeks bewerken is veilig. `oma install` en `oma update` gebruiken veldvervanging op regexniveau en behouden door de gebruiker bewerkte sleutels die ze niet beheren, zoals aangepaste `agents:`-overrides en `session.quota_cap`.
- `oma update` voegt bovendien top-level sleutels toe die het meegeleverde sjabloon definieert maar die in jouw bestand ontbreken, met de standaardwaarden uit het sjabloon, onder een marker `# Added by oma update`. Sleutels die al bestaan worden nooit aangepast: bestaande inhoud blijft byte-identiek. Sleutels die je bewust hebt verwijderd, verschijnen opnieuw met de standaardwaarde uit het sjabloon. Stel de waarde expliciet in in plaats van de sleutel te verwijderen als je daarvan wilt afwijken.
