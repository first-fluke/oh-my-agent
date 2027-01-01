---
title: "CLI-opties"
description: Referentie voor de opties van de oma CLI, met globale vlaggen, uitvoerbeheer, hernoemde schrijfwijzen, opties per commando, exitcodes en een register dat uit oma describe wordt gegenereerd.
---

# CLI-opties

## Snelle referentie {#quick-reference}

| Ik wil... | Gebruik |
|:-------------|:----|
| Uitvoeren zonder bevestigingsvragen | `-y` / `--yes` (ook ondersteund: `OMA_YES=1`, `CI=true`); `oma update --ci` voor eenvoudige, niet-interactieve uitvoer |
| JSON krijgen | `--json`, `--output json` of `OH_MY_AG_OUTPUT_FORMAT=json`. Zie [Uitvoeropties](#output-options) voor uitzonderingen |
| De globale installatie aanspreken | `-g` / `--global` of `OMA_INSTALL_GLOBAL=1`; `OMA_HOME` verplaatst de globale opslagroot |
| Een voorbeeld bekijken voordat er iets verandert | `--dry-run` waar een commando dit vermeldt. Zie [Welke commando's JSON ondersteunen](#commands-supporting-json-output) |
| De vlaggen van een commando bekijken | `oma <command> --help`, `oma describe "<command>"` of het [register](#complete-public-option-registry) aan het einde van deze pagina |
| Een script repareren dat na een upgrade niet meer werkt | [Hernoemde commando's en opties](#renamed-commands-and-options) |
| In een script vertakken op fouten | [Exitcodes](#exit-codes) |

---

## Globale opties {#global-options}

Deze opties zijn beschikbaar op het hoofdcommando `oma` / `oh-my-agent`:

| Vlag | Beschrijving |
|:-----|:-----------|
| `-g, --global` | Werk met de globale OMA-installatie (`~/.oma/.agents/` of `$OMA_HOME/.agents/`) in plaats van met `<cwd>/.agents/` |
| `-y, --yes` | Sla bevestigingsvragen over wanneer het gekozen commando bevestiging ondersteunt; veiligheidscontroles per commando blijven van kracht. Houdt ook rekening met `OMA_YES=1` en `CI=true` |
| `-V, --version` | Toon het versienummer en sluit af |
| `-h, --help` | Toon de help voor het commando |

Alle subcommando's ondersteunen ook `-h, --help` om hun eigen helptekst te tonen.

`--global` stelt de installatieroot voor het hele proces in. Daardoor verwijzen `install`, `update`, `link` en `uninstall` naar de globale installatie, ongeacht de huidige map:

| Modus | Hoe je deze kiest | Locatie van `.agents/` |
|:-----|:-----------------|:--------------------|
| Project (standaard) | niets | `<cwd>/.agents/` |
| Globaal | `--global` of `OMA_INSTALL_GLOBAL=1` | `$OMA_HOME/.agents/` (standaard `~/.oma/.agents/`) |

`OMA_HOME=<abs-path>` wijzigt de globale opslagroot; dit moet een absoluut pad zijn. Projectinstallaties gebruiken nog steeds de cwd. Voer `oma home --json` uit om de opgeloste locaties te tonen en `oma home migrate --dry-run` om een migratie van legacy-gegevens vooraf te bekijken. Zie [Globale installatie](../guide/global-install.md).

---

## Hernoemde commando's en opties {#renamed-commands-and-options}

Commandopaden gebruiken spaties in plaats van dubbele punten, en verschillende commando's en opties zijn hernoemd. De oude schrijfwijzen worden afgewezen, niet als alias behandeld:

- Een oud commando faalt met `Unknown command: ... Use oma --help.` of `Unexpected argument for oma <group>. Use oma <replacement>.`
- De kale groepsnamen `state` en `stats` tonen nu de help van de groep in plaats van iets uit te voeren.
- Een oude optie faalt met `Removed option <old>. Use <new>.`; de verwijderde actievlaggen van `state` en `stats` falen met `Removed option <old>. Use an explicit action; see oma --help.`

Wat oudere versies in schedulers, MCP-bestanden en Git-hooks hebben geschreven, blijft werken: `schedule:run`, `bridge`, `serena check`, `serena reap` en `serena daemon:gc` worden nog herkend.

| Oud commando | Gebruik nu |
|:------------|:--------|
| elk pad met dubbele punt `a:b` (`agent:spawn`, `state:emit`, ...) | het pad met spaties (`agent spawn`, `state emit`) |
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
| `skills audit` / `lint` / `eval` | `skill ...` (enkelvoud) |
| `slide new`, `slide viewer` | `slide create`, `slide preview` |
| `slide pdf` / `png` / `pptx` | `slide export pdf` / `png` / `pptx` |
| `slide import-pptx`, `slide fetch-video`, `slide styles ...` | `slide import pptx`, `slide asset fetch-video`, `slide style ...` |
| `image list-vendors`, `video list-providers` | `image vendor list`, `video provider list` |
| `schedule:add`, `schedule:remove` | `schedule create`, `schedule delete` |
| `verify <agent-type>` | `verify agent <agent-type>` |

| Oude optie | Gebruik nu |
|:-----------|:--------|
| `-m, --model <vendor>` | `--vendor <vendor>` |
| `-r, --root <path>` | `--project-root <path>` |
| `--sid`, `--session` | `--session-id <id>` |
| `--format <fmt>` | `--output <format>` (`search media --format` is ongewijzigd) |
| `--out <dir>`, `--out-dir` | `--output-dir <path>` |
| `--out <file>`, `--out-file` | `--output-file <path>`; `--report-file <path>` op `slide validate` en `explain validate` |
| `--dir` | `--workspace <path>` op `slide`-commando's, `--output-dir <path>` op `slide create`, `--input-dir <path>` op `explain validate` |
| `--max` | `--limit <n>` op `scholar search` |
| `--allow-external-out` | `--allow-external-output` |
| `--timeout <seconds>`, `--timeout <ms>`, `--timeout-minutes` | `--timeout <duration>` (`30s`, `2m`). Een eenheid is verplicht waar de oude waarde in milliseconden of minuten was |
| `--max-age-days` | `--max-age <duration>`; `--expires-after <duration>` op `schedule create` |

---

## Uitvoeropties {#output-options}

Veel commando's ondersteunen machineleesbare uitvoer voor CI/CD-pipelines en automatisering. Je kunt op drie manieren JSON-uitvoer aanvragen.

### 1. --json-vlag {#1---json-flag}

```bash
oma stats get --json
oma doctor --json
oma cleanup --json
```

De vlag `--json` is alleen beschikbaar op de paden die dit vermelden. Leid ondersteuning niet af uit een commandofamilie: `image`, `video` en `slide` bieden bijvoorbeeld `--output` op de paden waar het register dit vermeldt, terwijl `search` altijd JSON afdrukt.

### 2. --output-vlag {#2---output-flag}

```bash
oma stats get --output json
oma doctor --output text
```

Op de meeste commando's accepteert `--output` de waarden `text` of `json`. De vlag biedt dezelfde functionaliteit als `--json`, maar laat je ook expliciet tekstuitvoer aanvragen, wat handig is wanneer de omgevingsvariabele op `json` staat.

**Validatie:** bij een ongeldig formaat geeft de CLI deze fout: `Invalid output format: {value}. Expected one of text, json`.

### 3. Omgevingsvariabele OH_MY_AG_OUTPUT_FORMAT {#3-oh_my_ag_output_format-environment-variable}

```bash
export OH_MY_AG_OUTPUT_FORMAT=json
oma stats get # outputs JSON
oma doctor # outputs JSON
oma retro # outputs JSON
```

Stel deze omgevingsvariabele in op `json` om JSON de standaard te maken op commando's die dit ondersteunen. Alleen `json` wordt herkend; elke andere waarde wordt genegeerd en de uitvoer blijft tekst.

### Hoe het formaat wordt gekozen {#how-the-format-is-chosen}

Een vlag op de commandoregel wint van de omgevingsvariabele. Zowel `--json` als een niet-JSON-waarde voor `--output` meegeven is een fout, geen voorrangsregel.

| Je geeft mee | Variabele niet ingesteld | `OH_MY_AG_OUTPUT_FORMAT=json` |
|:---------|:---------------|:------------------------------|
| niets | tekst | JSON |
| `--json` of `--output json` | JSON | JSON |
| `--output text` | tekst | tekst |
| `--json --output text` | fout: `--json conflicts with --output. Choose one output format.` | dezelfde fout |

Sommige commando's gebruiken hun eigen formaatwaarden:

| Commando's | Formaatbeheer |
|:---------|:---------------|
| `search ...` | Altijd JSON; `--pretty` regelt alleen de inspringing. `search providers` en `search web` accepteren ook `--json` |
| `describe` | Altijd JSON |
| `image ...`, `video ...` | `--output text\|json` (standaard `text`) |
| `slide validate` | `--output json\|concise` (standaard `concise`) |
| `explain validate` | `--output concise\|json` (standaard `concise`) of `--json` |
| `hook probe` | `--output text\|md\|json` |

### Welke commando's JSON ondersteunen {#commands-supporting-json-output}

Elk commando dat `--json` of `--output` accepteert, meldt `supportsJsonOutput: true` in `oma describe`, en het [register](#complete-public-option-registry) aan het einde van deze pagina toont de vlaggen per pad. Commando's die zonder vlag altijd JSON afdrukken (de meeste `search`-subcommando's) zijn niet gemarkeerd; `describe` accepteert `--json` en is wel gemarkeerd. Zo toon je de paden vanuit de CLI:

```bash
oma describe | jq -r '.. | objects | select(.supportsJsonOutput? == true) | .path'
```

Gebruik `select(.supportsDryRun? == true)` op dezelfde manier om commando's met `--dry-run` te vinden.

---

## Opties per commando {#per-command-options}

### install

```text
oma install [--preset <name>] [--web-search <provider>] [--code-intelligence <provider>] [--semantic-memory <provider>] [--honcho-url <url>] [--honcho-workspace <id>]
```

`--preset` selecteert een installatiepreset uit [Presets](../getting-started/installation.md#presets): een rolpakket (`all`, `engineer`, `researcher`, `marketing`) of een oudere naam die alleen skills betreft (`fullstack`, `frontend`, `research`, `content`, enz.). De optie heeft voorrang op de interactieve presetvraag en op de standaard `all` bij onbeheerde installatie. Rolpakketten vullen vooraf de skills, de DevTools-browserkeuze en de code-intelligenceprovider (`oma-code`) in en worden opgeslagen als `preset:` op het hoogste niveau in `.agents/oma-config.yaml` zodat `oma update` ze opnieuw toepast; oudere namen selecteren alleen skills en worden niet als `preset:` opgeslagen. Onbekende namen, lege waarden en `custom` mislukken vóór de installatie; een individuele selectie maak je in het interactieve Custom-menu. Beide lagen laten de gedeelde bestanden van de runtime, workflow- en agentdefinities, hooks en behouden skills intact. Zie [Kies een setup](../getting-started/choose-setup.md) om instructies tijdelijk voor één skill te laden.

De interactieve installer schrijft de geselecteerde providerinstellingen naar `.agents/oma-config.yaml`. De browser-DevTools-selectie en de vault-verwijzing van `oma memory keys` volgen dezelfde regel; de CLI-vendorselectie en `oma model propose --write` doen dat wanneer er geen `oma-config.yaml` is. De providervlaggen kiezen de integraties voor websearch, code-intelligentie en semantisch geheugen; `--honcho-url` en `--honcho-workspace` configureren de Honcho-geheugendienst wanneer die provider is gekozen. De rootvlag `-y, --yes` geldt wanneer een installatieproces om bevestiging vraagt.

### doctor

```text
oma doctor [--json] [--output <format>] [--profile]
```

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--json` | Geef JSON terug in plaats van opgemaakte tekst. | `false` |
| `--output <format>` | Expliciet uitvoerformaat (`text` of `json`). Zie [Uitvoeropties](#output-options). | `text` |
| `--profile` | Toon de profielgezondheidsmatrix (opgeloste modelslug, CLI en authenticatiestatus per agent uit de actieve `model_preset`- en `agents:`-overschrijvingen). Zie [Modellen per agent](../guide/per-agent-models.md). | `false` |

Met `--json` heeft het rapport de velden `ok` en `issues` op het hoogste niveau, en `doctor` sluit af met `1` wanneer `issues` groter is dan nul.

### update

```text
oma update [-f | --force] [--with-new-skills] [--ci] [-y | --yes] [--all] [--vendor <vendors>] [--preset <name>]
oma update mcp [-y | --yes] [--ci] [--all] [--vendor <vendors>] [--preset <name>]
```

| Vlag | Kort | Beschrijving | Standaard |
|:-----|:------|:-----------|:--------|
| `--force` | `-f` | Overschrijf tijdens de update door de gebruiker aangepaste configuratiebestanden. Dit betreft `oma-config.yaml` en `mcp.json`. Zonder deze vlag blijven deze bestanden zoals ze zijn. De `stack/`-mappen blijven met en zonder deze vlag behouden. | `false` |
| `--with-new-skills` | | Installeer skills die sinds de huidige installatie aan het register zijn toegevoegd. Zonder deze vlag beslist het opgeslagen installatiepreset (`all` behoudt nieuwe skills; de samengestelde rolpakketten niet). | `false` tenzij het opgeslagen preset `all` is |
| `--ci` | | Voer uit in niet-interactieve CI-modus. Sla alle bevestigingsvragen over en gebruik gewone console-uitvoer in plaats van spinners en animaties. Vereist voor CI/CD-pipelines zonder stdin. | `false` |
| `--yes` | `-y` | Sla bevestigingsvragen over. Maakt geen ontbrekende vendormappen aan tenzij dit wordt gecombineerd met `--all` of `--vendor`. | `false` |
| `--allow-downgrade` | | Vervangt nieuwere geïnstalleerde assets door de release van deze oudere CLI. Zonder de vlag werkt `oma update` eerst de CLI bij en stopt, of eindigt met een fout en het uit te voeren commando, zonder assets te schrijven (interactief kan het in plaats daarvan om bevestiging vragen). | `false` |
| `--all` | | Maak alle ondersteunde projectgebonden vendors aan of werk ze bij. | `false` |
| `--vendor <vendors>` | | Maak een kommagescheiden vendorlijst aan of werk die bij, bijvoorbeeld `claude,qwen`. | Alleen bestaande vendormappen |
| `--preset <name>` | | Installatiepreset om opnieuw toe te passen en te bewaren: `all`, `engineer`, `researcher` of `marketing`. Zonder deze optie leest `oma update` de opgeslagen `preset:` opnieuw voor het beleid rond nieuwe skills en past `oma update mcp` de browserkeuze ervan opnieuw toe als er geen browserkeuze is opgeslagen. Oudere namen die alleen skills betreffen worden hier niet geaccepteerd. | Opgeslagen `preset:` (geen als niet ingesteld) |

`oma update mcp` gebruikt dezelfde besturing met `--yes`, `--ci`, `--all`, `--vendor` en `--preset` bij het kiezen van browser-MCP-servers. Dit commando gebruikt `--force` en `--with-new-skills` niet. Het commando synchroniseert ook de MCP-vermelding voor `providers.code_intelligence`.

Een opgeslagen (of nieuw meegegeven) rolpakket bepaalt ook het beleid voor nieuwe skills bij `oma update` wanneer `--with-new-skills` ontbreekt: `all` behoudt skills die in de release zijn toegevoegd, terwijl de samengestelde pakketten (`engineer`, `researcher`, `marketing`) dat niet doen. Een expliciete `--with-new-skills` installeert nieuwe releaseskills voor elk pakket.

**Gedrag met --force:**
- `oma-config.yaml` wordt vervangen door de standaard uit het register.
- `mcp.json` wordt vervangen door de standaard uit het register.
- De backendmap `stack/` (taalspecifieke resources) wordt vervangen.
- Alle andere bestanden worden altijd bijgewerkt, ongeacht deze vlag.

**Gedrag met --ci:**
- Geen `console.clear()` bij de start.
- `@clack/prompts` wordt vervangen door gewone `console.log`.
- Vragen over concurrentdetectie worden overgeslagen.
- Fouten worden gegooid in plaats van `process.exit(1)` aan te roepen.

**Vendorbereik:**
- `oma update` werkt alleen vendormappen bij die al bestaan.
- `oma update --yes` gebruikt hetzelfde vendorbereik, zonder vragen.
- `oma update --all` maakt alle ondersteunde projectgebonden vendors aan of werkt ze bij.
- `oma update --vendor claude,qwen` maakt alleen de opgegeven vendors aan of werkt ze bij.

### stats

```text
oma stats get [--json | --output <format>]
oma stats reset [--json | --output <format>]
```

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--json` | Geef JSON terug. `stats get` drukt het metriekobject af; `stats reset` drukt `{"reset":true}` af. | `false` |
| `--output <format>` | Geef `text` of `json` terug. | `text` |

`oma stats reset` is het resetcommando; `oma stats get --reset` faalt met `Removed option --reset`.

:::note
`stats get` is niet alleen-lezen. Elke aanroep telt als een sessie en telt de diff van de laatste 10 commits op bij de cumulatieve bestands- en regeltellers in `.agents/state/metrics.json`, dus poll het niet.
:::

### retro

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--compare` | Vergelijk het huidige tijdvenster met het vorige venster van dezelfde lengte. Toont verschilmetrieken (bijvoorbeeld commits +12, toegevoegde regels -340). | `false` |

**Indeling van het vensterargument:** een getal gevolgd door `h`, `d` of `w`.
- `24h`: 24 uur
- `7d`: 7 dagen
- `2w`: 2 weken
- Laat weg voor de standaardwaarde (7 dagen)

Maanden worden niet ondersteund: `oma retro 1m` faalt met `Invalid window: 1m. Use: 24h, 7d, 14d, 30d, 2w`.

### cleanup

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

| Vlag | Kort | Beschrijving | Standaard |
|:-----|:------|:-----------|:--------|
| `--dry-run` | | Voorbeeldmodus. Somt alle items op die zouden worden opgeschoond, maar wijzigt niets. Exitcode 0, ongeacht de bevindingen. | `false` |

**Wat wordt opgeschoond:**
1. Verweesde PID-bestanden: `/tmp/subagent-*.pid` waarvan het aangewezen proces niet meer draait.
2. Verweesde logbestanden: `/tmp/subagent-*.log` die bij beëindigde PID's horen.

### agent spawn

```text
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

| Vlag | Kort | Beschrijving | Standaard |
|:-----|:------|:-----------|:--------|
| `--resumed-from` | — | Koppel een retry aan de voorafgaande run-ID. | |
| `--fallback-vendors` | — | Expliciete, geordende kommagescheiden keten van fallback-vendors. | |
| `--task-id` | — | Taak-ID uit het sessieplan. | Agent-ID |
| `--vendor` | — | Overschrijving van de CLI-vendor. `--help` noemt `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` en `pi`. | Uit configuratie opgelost |
| `--workspace` | `-w` | Werkmap voor de agent. Zonder waarde of met `.` de eerste gebruikelijke map van de rol die bestaat, zoals `apps/web`, en anders de huidige map. | Automatisch gedetecteerd of `.` |
| `--isolation` | — | Isolatiemodus: `worktree` maakt per spawn een git-worktree aan; de standaard is `none`. | `none` |
| `--read-only` | — | Voor een reviewer: de agent wijzigt geen bestand, en zijn antwoord wordt als rapport opgeslagen. Zie [`agent spawn`](./commands.md#agent-spawn). | `false` |

**Validatie:**
- `agent-id` en `session-id` mogen geen `..`, `?`, `#`, `%` of control-tekens bevatten. `agent spawn` heeft geen vaste lijst met agent-ID's; model- en vendorroutering herkennen `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` en `explore`, plus aliassen zoals `backend-engineer`, `qa-reviewer` en `research-explorer`.
- `--vendor` moet een oma-vendor-ID zijn: `antigravity`, `claude`, `codex`, `commandcode`, `copilot`, `cursor`, `grok`, `hermes`, `kimi`, `kiro`, `opencode`, `pi`, `qwen` of `zcode`. De onderstaande tabel behandelt de acht vendors die `--help` noemt.

**Vendorgedrag:**

| Vendor | Commando | Vlag voor automatisch goedkeuren | Promptvlag |
|:-------|:--------|:-----------------|:-----------|
| antigravity | `agy` | `--dangerously-skip-permissions` | `-p` |
| claude | `claude` | (geen) | `-p` |
| codex | `codex` | `--sandbox workspace-write` | (geen; prompt is positioneel) |
| cursor | `cursor agent`, `cursor-agent` | vendorafhankelijk | `-p` |
| opencode | `opencode` | vendorafhankelijk | `-p` |
| qwen | `qwen` | `--yolo` | `-p` |
| grok | `grok` | vendorafhankelijk | `-p` |
| pi | `pi` | onderdrukt in de modus `--read-only` | prompt is positioneel |

Deze standaardwaarden kunnen worden overschreven in `.agents/skills/oma-orchestration/config/cli-config.yaml`.

Codex blijft in zijn workspace-write-sandbox draaien. oma schakelt netwerktoegang in en voegt de projectroot, de OMA-statemap (`~/.oma`) en bestaande package-managercaches toe als schrijfbare mappen. Codex houdt `.agents/` alleen-lezen; oma opent daarin alleen `.agents/results` en `.agents/state`, waar een agent zijn rapport en notities schrijft. `oma update` vervangt `cli-config.yaml`; stel daarom een blijvende modus in met `OMA_CODEX_SANDBOX`: `read-only`, `workspace-write` (standaard) of `danger-full-access` (geen sandbox en geen goedkeuringen).

### agent status

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--project-root <path>` | Project waarvan het agent-run-register en de bestanden `.agents/state/memories/result-{agent}.md` worden gelezen. `-r` en `--root` zijn verwijderd en falen met `Removed option -r. Use --project-root.` | Huidige werkmap |

Het commando drukt per gevraagde agent één regel `{agent-id}:{status}` af. Voor elke agent gebruikt het de eerste bron die bestaat:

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

| Status | Betekenis |
|:-------|:--------|
| `running`, `completed`, `partial`, `blocked`, `failed` | Status die in het agent-run-register is vastgelegd |
| `failed` | Wordt ook gemeld wanneer een geregistreerde run `running` is maar het runnerproces verdwenen is |
| `stale` | De geregistreerde run is `completed`, maar het resultaatbewijs valideert niet meer |
| `legacy-<status>` | Geen geregistreerde run; `result-{agent}.md` heeft een header `## Status: <status>` |
| `unverified` | Geen geregistreerde run; `result-{agent}.md` heeft geen statusheader |
| `legacy-completed` | Geen run of resultaatbestand; het `.status`-bestand van de sessie zegt `completed` (elke andere waarde wordt ongewijzigd afgedrukt) |
| `crashed` | Het legacy-PID-bestand verwijst naar een beëindigd proces |
| `not-found` | Geen run, resultaatbestand, statusbestand of PID-bestand |

Zie [Agentresultaten en hervatten](../guide/agent-results-and-resume.md) voor hoe runs worden vastgelegd.

### recap

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--window <period>` | Tijdvenster als `<n>h`, `<n>d` of `<n>w` (bijvoorbeeld `1d`, `3d`, `7d`, `2w`, `30d`). Waarden boven 30 dagen worden met een waarschuwing begrensd tot 30 dagen. Wordt genegeerd wanneer `--date` is ingesteld. | `1d` |
| `--date <date>` | Specifieke datum (`YYYY-MM-DD`). Heeft voorrang op `--window`. | |
| `--since <date>` | Eerste dag van een periode (`YYYY-MM-DD`); niet te combineren met `--window` of `--date` | |
| `--until <date>` | Laatste dag van de periode, inbegrepen (`YYYY-MM-DD`); vereist `--since` | vandaag |
| `--tool <tools>` | Filter sessies op tool. Kommagescheiden: `antigravity`, `claude`, `codex`, `cursor`, `grok`, `qwen`. | alle tools |
| `--top <n>` | Toon alleen de bovenste N projecten/onderwerpen in het overzicht. | onbeperkt |
| `--sort <metric>` | Sorteer sessies op `count` of `duration`. | `count` |
| `--mermaid` | Geef een Mermaid-Gantt-grafiek terug in plaats van het standaardoverzicht. `--json` heeft voorrang. | `false` |
| `--graph` | Open de interactieve grafiek in het webdashboard (`/recap`). Heeft voorrang op `--mermaid` en `--json`. | `false` |

### search

```text
oma search <subcommand> [...]
```

Elk `search`-subcommando schrijft zonder vlag JSON naar stdout; `providers` en `web` accepteren ook `--json`. Geen enkel subcommando accepteert `--output`. `--pretty` wijzigt alleen de inspringing.

| Subcommando | Belangrijke opties |
|:-----------|:---------------|
| `providers` | `--json`, `--pretty` |
| `web <query>` | `--provider <id>`, `--limit <n>` (standaard `10`), `--timeout <duration>` (standaard `15s`), `--json`, `--pretty` |
| `fetch <url>` | `--only`, `--skip`, `--include-archive`, `--timeout <duration>` (standaard `15s`), `--locale`, `--pretty` |
| `meta <url>` / `archive <url>` / `api fetch <url>` / `rss fetch <url>` | `--timeout <duration>` (standaard `15s`), `--locale` (standaard `en-US,en;q=0.9`), `--pretty` |
| `api search <query>` | `--platforms <list>`, `--timeout <duration>`, `--locale`, `--pretty` |
| `rss google <query>` | `--locale` (standaard `en-US`) |
| `media <url>` | `--subs`, `--sub-lang <list>` (standaard `en`), `--format <spec>`, `--timeout <duration>` (standaard `30s`), `--pretty` |
| `code <query>` | `--host <github\|gitlab>` (standaard `github`), `--language`, `--repo`, `--limit` (standaard `20`), `--pretty` |
| `trust <domain>` | `--pretty` |
| `doctor` | geen (voert binaire controles uit voor Chrome / `python3 curl_cffi` / `yt-dlp` / `gh`) |

`search` gebruikt de gedeelde exitcodeschaal; zie [Exitcodes](#exit-codes).

### image

```text
oma image <subcommand> [...]
```

Het uitvoerformaat wordt per subcommando geregeld met `--output <text|json>`.

`image generate` accepteert:

| Vlag | Kort | Beschrijving | Standaard |
|:-----|:------|:-----------|:--------|
| `--vendor <name>` | | `auto` \| `codex` \| `antigravity` \| `pollinations` \| `all`. `auto` gebruikt de eerste beschikbare vendor, `all` vergelijkt ze. | `image.default_vendor`, anders `auto` |
| `--size <size>` | | `WxH` waarbij beide randen deelbaar zijn door 16, 16–3840 bedragen, de beeldverhouding 1:3–3:1 is, of `auto`. | `image.default_size`, anders `1024x1024` |
| `--quality <level>` | | `low` \| `medium` \| `high` \| `auto`. | `image.default_quality`, anders `auto` |
| `--count <n>` | `-n` | Aantal afbeeldingen, 1..5. | `1` |
| `--output-dir <dir>` | | Uitvoermap. Deze moet binnen `$PWD` liggen tenzij `--allow-external-output` is ingesteld. | `.agents/results/images/{timestamp}/` |
| `--allow-external-output` | | Sta `--output-dir`-paden buiten `$PWD` toe. | `false` |
| `--model <name>` | | Model van de vendor `pollinations`; `codex` en `antigravity` kiezen hun model zelf. | `flux` |
| `--timeout <duration>` | | Time-out per afbeelding met een duurwaarde. | `image.default_timeout_sec`, anders `180` |
| `--reference <path>` | `-r` | Referentieafbeelding voor overdracht van stijl/onderwerp. Herhaalbaar (`-r a.png -r b.png`) of kommagescheiden. Wordt gecontroleerd op grootte (≤5MB), formaat (PNG/JPEG/GIF/WebP via magic bytes) en aantal: `codex` neemt er hoogstens 5, `antigravity` hoogstens 3. Meer, of ook maar één bij `pollinations`, wordt afgewezen met exitcode 4. | |
| `--yes` | `-y` | Sla de bevestigingsvraag over kosten over. | `false` |
| `--no-prompt-in-manifest` | | Sla de SHA256 van de prompt op in plaats van de ruwe tekst in `manifest.json`. | `false` |
| `--dry-run` | | Druk plan en kostenraming af; voer niets uit. | `false` |
| `--output <format>` | | `text` \| `json`. | `text` |

`image edit <picture> <change...>` accepteert `--vendor auto|codex|antigravity`, `--output-dir`, `--allow-external-output`, `--timeout`, `--yes`, `--no-prompt-in-manifest`, `--dry-run` en `--output`; zie [Een afbeelding aanpassen](../guide/image-generation.md#editing-a-picture).

`image doctor` en `image vendor list` accepteren `--output <text|json>`. Gebruik `image vendor list` om vendors te vinden; de oude schrijfwijze `image list-vendors` faalt.

### video

```text
oma video generate <brief...> [options]
oma video doctor [--output <format>] [--install|--upgrade|--install-mpt|--install-strudel]
oma video compose <run-dir> [--output <format>] [--refresh] [--offline]
oma video render <run-dir> [--output <format>]
oma video provider list [--output <format>]
```

`video generate` accepteert de plannings- en opnameopties `--mode`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor`, `--capture`, `--source`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` en `--capture-stop`. Daarnaast accepteert het `--output-dir`, `--allow-external-output`, `--max-usd`, `--seed`, `--timeout`, `--script`, `--dry-run`, `--force`, `--yes`, `--output` en `--no-brief-in-manifest`. Een demo gebruikt een opname die je aanlevert met `--capture`; `file` is de standaardbron, en `--source web --url <url>` voegt alleen de URL als context toe. `--polish` leidt de opname door de `Demo`-compositie, waar persoonsgegevens worden gemaskeerd; zonder die optie is de uitvoer-MP4 de ruwe opname. Voor een normale render zijn een geschreven compositie en een werkende compositor nodig; placeholders zijn beperkt tot het testpad `OMA_VIDEO_MOCK=1`.

`video doctor` rapporteert of installeert de HyperFrames/MPT/Strudel-toolchain. `compose` bereidt het compositiecontract van de run voor en `render` voert lint uit, rendert en controleert de uitvoer. `provider list` rapporteert de status van providers en sleutels. Lees [Video genereren](../guide/video-generation.md) voor het runmanifest en de herstelvolgorde.

### memory init

```text
oma memory init [--json] [--output <format>] [--force]
```

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--force` | Overschrijf lege of bestaande schemabestanden in `.agents/state/memories/`. Zonder deze vlag worden bestaande bestanden niet aangeraakt. | `false` |

### verify

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

| Vlag | Kort | Beschrijving | Standaard |
|:-----|:------|:-----------|:--------|
| `--workspace` | `-w` | Pad naar de workspacemap die moet worden geverifieerd. | Huidige werkmap |
| `--session-id <id>` | | Selecteer het sessieplan en de rapporten. Verplicht wanneer er meerdere plannen bestaan, tenzij een runreceipt de sessie identificeert. | |
| `--task-id <id>` | | Selecteer het bereik en het rapport van één taak. Vereist `--session-id` of `--run-id`. | |
| `--run-id <id>` | | Selecteer het exacte runrapport. Sessie en taak worden afgeleid uit de lokale receipt; ontbreekt die, geef dan beide ID's expliciet op. | |

**Agenttypen:** `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, of de volledige agentnaam (`db-engineer`).

`verify judge` controleert of het `/oma-mode`-judge-rapport voor `--session-id` is gebonden aan een onafhankelijke `judge`- (of `qa-reviewer`-)run-receipt of aan een vastgelegde inline fallback. Een iteratie na de vijfde faalt. `--iteration <n>` kiest één judge-iteratie in plaats van de nieuwste, en `--no-emit` onderdrukt het `gate.failed`-event bij een mislukking.

`verify reviews` controleert of elke review die `.agents/results/reviews-{sessionId}.json` als nodig vastlegt, een eigen voltooide reviewer-run heeft. `--no-emit` onderdrukt de gebeurtenis `gate.failed` bij een mislukking.

De oude schrijfwijze `oma verify <agent-type>` faalt; gebruik `verify agent <agent-type>`.

---

## Exitcodes {#exit-codes}

**Gedeelde schaal (`image`, `video`, `search`):**

| Code | Betekenis |
|:-----|:--------|
| `0` | geslaagd |
| `1` | algemene fout |
| `2` | geblokkeerd, of een veiligheidsweigering van de provider |
| `3` | niet gevonden |
| `4` | ongeldige invoer |
| `5` | authenticatie vereist, of de binary van de provider is niet geïnstalleerd |
| `6` | time-out |

**Per commando:**

| Commando | Codes |
|:--------|:------|
| `doctor --json` | `0` geen problemen, `1` een of meer problemen |
| `verify agent` | `0` alle controles geslaagd, `1` een controle mislukt of het agenttype is ongeldig, `2` workspace niet gevonden |
| `verify judge` | `0` judge-rapport gebonden aan een onafhankelijke run of een vastgelegde inline fallback, `1` niet geverifieerd |
| `verify reviews` | `0` elke benodigde review heeft een eigen voltooide run, `1` niet geverifieerd |
| `docs verify` | `1` gebroken verwijzingen gevonden |
| `vault get` | `1` ongeldige sleutelnaam, `2` geen vermelding gevonden |

---

## Praktische voorbeelden {#practical-examples}

### CI-pipeline: bijwerken en verifiëren {#ci-pipeline-update-and-verify}

```bash
# Update in CI mode, then fail the job when doctor reports any issue
oma update --ci
oma doctor --json | jq -e '.ok' > /dev/null
```

### Batchuitvoering van agenten met statusbewaking {#batch-agent-execution-with-status-monitoring}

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

### Opschonen in CI na tests {#cleanup-in-ci-after-tests}

```bash
# Clean up all orphaned processes without prompts
oma cleanup --json
```

### Workspacebewuste verificatie {#workspace-aware-verification}

```bash
# Verify each domain in its workspace
oma verify agent backend -w ./apps/api
oma verify agent frontend -w ./apps/web
oma verify agent mobile -w ./apps/mobile
```

### Retro met vergelijking voor sprintreviews {#retro-with-comparison-for-sprint-reviews}

```bash
# Two-week sprint retro with comparison to previous sprint
oma retro 2w --compare
```

### Volledig healthcheckscript {#full-health-check-script}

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

### Describe voor agentintrospectie {#describe-for-agent-introspection}

```bash
# An AI agent can discover available commands
oma describe | jq '.command.subcommands[] | {name, description}'

# Get details about a specific command
oma describe "agent spawn" | jq '.command.options[] | {flags, description}'
```

---

## Volledig openbaar optieregister {#complete-public-option-registry}

Elke rij is een commandopad dat zelfstandig wordt uitgevoerd; groepen die alleen help tonen zijn weggelaten, en de gedeelde rootvlaggen staan beschreven in [Globale opties](#global-options). Standaardwaarden staan naast hun optie. Voer `oma describe "<path>"` uit voor de volledige JSON van één pad.

:::note
Deze tabel wordt gegenereerd uit `oma describe`. Bewerk deze niet met de hand: voer `node apps/cli/scripts/generate-cli-reference.mjs` uit om de tabel opnieuw te genereren, of voeg `--check` toe om te laten falen wanneer de tabel verouderd is.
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

## Zie ook {#see-also}

- [CLI-commando's](./commands.md): gedrag en voorbeelden per commando.
- Vendorregelbestanden (`.cursor/rules`, ...) worden opnieuw gegenereerd door [`oma link <vendor>`](./commands.md#link), niet door een afzonderlijk `export`-commando.
- [Configuratiereferentie](../guide/configuration-reference.md): de configuratiesleutels die deze vlaggen overschrijven.
- [Geautomatiseerde updates](../guide/automated-updates.md): `oma update` uitvoeren vanuit de GitHub Action.
- [Globale installatie](../guide/global-install.md): installatieroots voor project en globaal.
- [Probleemoplossing](../guide/troubleshooting.md)
