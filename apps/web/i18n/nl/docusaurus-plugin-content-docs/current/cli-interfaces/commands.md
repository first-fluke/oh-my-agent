---
title: "CLI-commando's"
description: Volledige referentie voor alle CLI-commando's van oh-my-agent, met syntaxis, opties en voorbeelden per categorie.
---

# CLI-commando's

Gebruik na een globale installatie (`bun install --global oh-my-agent`) `oma` of `oh-my-agent`. Gebruik `npx oh-my-agent` voor eenmalig gebruik zonder installatie.

Je kunt de omgevingsvariabele `OH_MY_AG_OUTPUT_FORMAT` instellen op `json` om JSON de standaarduitvoer te maken voor commando's die de gedeelde opties `--json` / `--output` gebruiken. Een expliciete `--output text` heeft nog steeds voorrang.

Als een commando mislukt met `Unknown command`, `Unexpected argument` of `Removed option`, zie dan [Verwijderde schrijfwijzen](#aliases) op deze pagina; voor problemen met installatie, hooks en runtime, zie [Probleemoplossing](../guide/troubleshooting.md).

## Begin met een taak

Kies het kleinste commando dat je vraag beantwoordt. Elk commando hieronder print een pad of rapport dat je kunt inspecteren voordat je verdergaat.

| Taak | Begin hier | Verwacht resultaat |
|:-----|:-----------|:----------------|
| Een project installeren of herstellen | `oma install` en daarna `oma doctor` | Geïnstalleerde resources en een gezondheidsrapport; gebruik `oma doctor --profile` wanneer modelresolutie de vraag is. |
| Een commando of optie van een agent vinden | `oma describe` of `oma describe "image generate"` | JSON met argumenten, opties en geneste commando's. |
| Een afbeelding genereren | `oma image generate "<prompt>" --output json` | Afbeeldingspaden en een manifest onder `.agents/results/images/`. |
| Video plannen of renderen | `oma video generate "<brief>" --dry-run` | Een runmap met planningsartefacten; compose en render pas nadat de compositie is geschreven. |
| Spraak genereren of audio transcriberen | `oma voice say "<text>" --profile <name>` of `oma voice transcribe <file>` | Een WAV-bestand of een Markdown-transcript, elk met een manifest, onder `.agents/results/voice/`. |
| Een interactieve code-uitleg maken | `/explain` | Een gevalideerd zelfstandig HTML-artefact onder `.agents/results/explain/`. |
| Een HTML-uitleg valideren | `oma explain validate <file>` | Deterministische controle van de zelfstandige HTML. |
| Communitysignalen onderzoeken | `oma market detect-trap "<topic>"` | Een preflightresultaat; ga alleen verder met `oma market resolve --output json` en de upstream-run wanneer de controle slaagt. |
| Een paper converteren of inspecteren | `oma scholar search "<query>"` | Zoekresultaten van Knows, OpenAlex of Semantic Scholar; haal een sidecar op met `oma scholar get`. |
| Een slide deck bouwen | `oma slide create --output-dir <dir>` | Een werkmap die je kunt schrijven, valideren, bundelen en exporteren. |
| Documentatiedrift controleren | `oma docs verify --json` | Een gestructureerd rapport met gebroken verwijzingen en een opnieuw gegenereerde verwijzingsindex. |
| Een terugkerende agent plannen | `oma schedule create backend "<task>" --every 2h --dry-run` | De opgeloste cronexpressie; er wordt niets geregistreerd totdat je het commando opnieuw uitvoert zonder `--dry-run`. |
| De kwaliteit van skills controleren | `oma skill lint` of `oma skill audit` | Offline rapporten; lees [Een skillcommando kiezen](#choosing-a-skill-command) voordat je een commando gebruikt dat modellen aanroept. |

De canonieke namen hieronder komen uit `oma describe`. Alleen deze door spaties gescheiden paden worden geaccepteerd: oudere schrijfwijzen zoals `slide new`, `slide viewer`, `image list-vendors` en `video list-providers`, vormen met een dubbele punt zoals `agent:spawn` en de korte namen `viz`, `s` en `img` mislukken met `Unknown command` of `Unexpected argument`. Zie [Aliassen en verwijderde schrijfwijzen](#aliases).

## Huidig commandolandschap

Gebruik `--help` van een familie of `oma describe <path>` voor de exacte argumentgrammatica; [CLI-opties](./options.md) bevat de volledige vlaggenmatrix van het register.

| Familie | Geregistreerde paden |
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

Andere OMA-processen roepen een paar interne entrypoints aan (`hook script`, `hook cli-update`, `schedule inspect`). Ze werken nog steeds, maar help en `oma describe` verbergen ze; je hebt ze niet handmatig nodig.

Wanneer een commando de resterende argumenten doorgeeft aan een andere tool, laat het register de opties bewust open. Dit geldt voor `market run` en `profile run`; lees de opgeloste upstream-help voordat je een wijzigende of netwerkgebonden bewerking uitvoert.

---

## Instellen en installeren

### install

`oma` zonder argumenten start de interactieve runtime-installer. `oma install` is de expliciete vorm en accepteert een skillpreset plus opties voor providerselectie. Gebruik [Kies een setup](../getting-started/choose-setup.md) om instructies tijdelijk voor één taak te laden.

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Optie | Toegestane waarden |
|:-------|:----------------|
| `--preset <name>` | Een rol-installatiepreset (`all`, `engineer`, `researcher` of `marketing`) of een oudere preset met alleen skills (`frontend`, `research`, `fullstack` en de andere [benoemde skillpresets](../getting-started/installation.md#presets)). Een individuele Custom-selectie maak je in het interactieve menu. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origin van de Honcho-API (standaard voor een nieuwe verbinding: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID van de Honcho-workspace (standaard voor een nieuwe verbinding: `oma`) |

`--web-search`, `--code-intelligence` en `--semantic-memory` behouden de opgeslagen providerkeuze wanneer je ze weglaat. `--honcho-url` en `--honcho-workspace` configureren een nieuwe Honcho-verbinding wanneer die provider is geselecteerd. De rootvlag `-y, --yes` slaat vragen over en gebruikt standaardwaarden; `--global` richt zich op `$OMA_HOME/.agents/` (standaard `~/.oma/.agents/`). Een projectinstallatie blijft in `<cwd>/.agents/`, ook wanneer `OMA_HOME` is ingesteld.

`--preset` heeft voorrang op de interactieve presetvraag en op de standaard `all` bij onbeheerde installatie. Onbekende namen, lege waarden en `custom` worden vóór de installatie geweigerd. Een rolbundel vult de skilllijst, de selectie voor de DevTools-browser-MCP en de code-intelligence-provider vooraf in en wordt op het hoogste niveau opgeslagen als `preset:` in `.agents/oma-config.yaml`; elke vooraf ingevulde waarde kan nog steeds bij de eigen prompt worden gewijzigd. Een oudere naam met alleen skills selecteert alleen skillinhoud. Geen van beide lagen filtert gedeelde bestanden, workflow- of agentdefinities of hooks, en beide behouden andere geïnstalleerde skills. [Workflowafhankelijkheden](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) kunnen daardoor afwijken van de geselecteerde bundel.

**Wat het doet:**
1. Voert migraties uit waarvoor geen leverancier hoeft te worden gekozen.
2. Detecteert in de interactieve modus andere agenttools en vraagt of die moeten worden verwijderd (standaard: behouden). Installaties met `--yes`, `OMA_YES` en in CI behouden ze; `oma update` biedt geen verwijdering aan.
3. Gebruikt `--preset` als die is opgegeven; vraagt anders in de interactieve modus eerst om een installatiepreset (de vooraf ingevulde skills kunnen worden bijgesteld of via Custom-selectie worden vervangen) en hergebruikt de opgeslagen `preset:` bij een onbeheerde herinstallatie. Een nieuwe onbeheerde setup zonder `--preset` installeert elke skill.
4. Als Backend is geselecteerd, vraagt het om de taalvariant (Python, Node.js, Rust, Other).
5. Vraagt welke CLI-tools moeten worden geconfigureerd.
6. Downloadt de nieuwste tarball uit het register.
7. Installeert gedeelde resources, workflows, configuraties en geselecteerde skills.
8. Installeert vendor-aanpassingen voor geselecteerde vendors. Zie [installatie-effecten](../getting-started/installation.md#what-the-installer-also-does-by-default) voor wijzigingen op project- en HOME-niveau.
9. Maakt CLI-symlinks aan.
10. Biedt aanbevolen **globale** git-configuratie aan (bevestiging via opt-in):
    - `rerere.enabled=true` — hergebruik van mergeconflicten tussen agenten
    - `init.defaultBranch=main` — een consistente standaardbranch voor nieuwe repositories
    - Wordt volledig overgeslagen onder `--yes` / CI (print in plaats daarvan handmatige hersteltips)
11. Biedt aan MCP te configureren waar dat van toepassing is.
12. Vraagt om een GitHub-star als `gh` geauthenticeerd is.

De eindsamenvatting toont de geselecteerde skills en controleert de skillmanifesten waarnaar wordt verwezen aan de hand van de bestanden die er daadwerkelijk staan, inclusief behouden skills en conditionele takken. Ze meldt ontbrekende of onleesbare skillverwijzingen in workflows en agents en verwijst naar het doctor-commando voor die installatieroot. Dit is statische manifestdekking; de inhoud van resources, tools, providers en de uitvoering worden niet geverifieerd.

**Voorbeeld:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Gezondheidscontrole voor CLI-installaties, MCP-configuraties en skillstatus.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON. Het commando sluit af met `1` wanneer het aantal `issues` in het rapport groter is dan nul. |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |
| `--profile` | Toon de profielgezondheidsmatrix. Toont per agent de opgeloste modelslug, CLI en authenticatiestatus uit de actieve `model_preset`- en `agents:`-overschrijvingen. Zie [Modellen per agent](../guide/per-agent-models.md). |

**Wat het controleert:**
- CLI-installaties: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` en `pi` (versie en pad). Een ontbrekende CLI telt alleen als probleem wanneer `vendors:` in `oma-config.yaml` die noemt.
- Authenticatiestatus voor elke CLI.
- MCP-configuratie van elke geïnstalleerde CLI: het eerste bestand dat de host leest en dat een server noemt, project vóór gebruiker.
- Geïnstalleerde skills: welke skills aanwezig zijn en wat hun status is.
- Map van de memorystore: aanwezigheid en aantal bestanden van `.agents/state/memories/` (oudere projecten vallen terug op het legacy-pad `.serena/memories/`).
- Markeringen voor dubbele installatie (project tegenover globaal) en bijbehorende waarschuwingen.
- Aanbevolen **globale** git-configuratie (`gitRecommended` in JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Elke afwijking telt mee in het totaal aantal problemen (`issues` in JSON)
- Vendorcontextbestand van het project (OMA-blok in `AGENTS.md` wanneer Codex, Qwen of Claude Code ≥ 2.1.277 is geïnstalleerd).
- Gezondheid van AgentMemory en state/hooks, de talen waarvoor `oma-code` antwoord geeft en bijbehorende probleemtellers.
- Skills en workflows van de vendors die in `vendors` staan (`hostSkills` in JSON): wat ontbreekt in de map die elke vendor leest. Voor de meeste is dat `.agents/skills`, voor Claude Code, Hermes en Kiro een eigen map. Elke map waarin iets ontbreekt telt mee in het totale aantal problemen, en `oma link` vult die aan.
- Oude items in de vendormappen: links en bestanden die oma heeft geschreven, of de vendor nu geselecteerd is of niet. Items waarvan de workflow of skill niet meer bestaat in `.agents/` (`danglingWrappers` in JSON) openen een ontbrekend bestand, en elk telt mee in het totale aantal problemen. Items die een skill of workflow een tweede keer tonen (`secondEntries` in JSON) zijn alleen een melding. `oma link` verwijdert beide.
- Links die Git als tekstbestand heeft geschreven (`linkTexts` in JSON), zoals op Windows zonder de ontwikkelaarsmodus: de vendor vindt daar niets, en OMA laat het bestand zoals het is. Het rapport noemt ze en de commando's die helpen; zie [Probleemoplossing](../guide/troubleshooting.md#find-your-error). Samen tellen ze als één probleem.
- Vervallen skills (`retiredSkills` in JSON): skills die oma heeft geïnstalleerd en die deze release niet meer levert. Ze blijven staan, omdat op schijf niet te zien is of je ze hebt gewijzigd, en het rapport toont voor elke skill het commando om die te verwijderen. Dit is een melding en telt niet als probleem.
- Dubbel vermelde skills (`pluginDuplicates` in JSON): de oh-my-agent-plugin van Claude Code of Codex staat aan terwijl `oma install` dezelfde skills aan het project of aan jou gaf. Het rapport noemt de skills en hoe je de plugin voor dit project uitzet. Er wordt niets uitgezet en het telt niet als probleem.
- Rapporten in Codex (`codexReports` in JSON): het project gebruikt Codex, maar je Codex-configuratie houdt `.agents/results` en `.agents/state` alleen-lezen. Het rapport noemt de pagina met de instelling, [Codex-rechten](../guide/codex-permissions.md). Dit telt niet als probleem.

**Automatisch herstel:** als ontbrekende skills worden gevonden, biedt `doctor` aan ze interactief te installeren. Als aanbevolen git-configuratie ontbreekt of onjuist is, biedt het dezelfde globale opt-in-herstelacties als install/update. Zonder terminal, of met `CI=true` of `OMA_YES=1`, vraagt het niets en meldt het deze bevindingen met het commando dat elk ervan oplost.

**Voorbeelden:**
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

Werk skills bij naar de nieuwste versie uit het register.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `-f, --force` | Overschrijf door de gebruiker aangepaste configuratiebestanden (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Installeer skills die nieuw zijn in deze release; zonder deze vlag beslist de opgeslagen installatiepreset (`all` neemt nieuwe skills mee, de gecureerde rolbundels niet), anders worden alleen al geïnstalleerde skills vernieuwd. |
| `--ci` | Voer uit in niet-interactieve CI-modus (vragen overslaan, gewone tekstuitvoer) |
| `-y, --yes` | Sla vragen over. Het vendorbereik blijft gelijk: alleen bestaande vendormappen worden bijgewerkt, tenzij `--all` of `--vendor` is opgegeven. |
| `--allow-downgrade` | Vervangt nieuwere geïnstalleerde assets door de release van deze oudere CLI. Zonder de vlag werkt `oma update` eerst de CLI bij en stopt, of eindigt met een fout en het uit te voeren commando, zonder assets te schrijven (interactief kan het in plaats daarvan om bevestiging vragen). |
| `--all` | Maak alle ondersteunde projectgebonden vendors aan of werk ze bij. |
| `--vendor <vendors>` | Maak specifieke vendors aan of werk ze bij. Accepteert een kommagescheiden lijst, zoals `claude,qwen`. |
| `--preset <name>` | Installatiepreset om opnieuw toe te passen en op te slaan (`all`, `engineer`, `researcher` of `marketing`). Zonder deze optie bepaalt de opgeslagen `preset:` het beleid voor nieuwe skills. Ook geaccepteerd als `oma update mcp --preset <name>`, waarmee de vooraf gekozen browser van de bundel opnieuw wordt toegepast. |

**Wat het doet:**
1. Neemt de versie van de draaiende CLI als de te installeren release (`bunx oh-my-agent@25.9.0 update` installeert 25.9.0).
2. Vergelijkt met de lokale versie in `.agents/skills/_version.json`.
3. Sluit af als de installatie al actueel is.
4. Downloadt het asset `agent-skills.tar.gz` van die release en controleert de checksum voordat het wordt uitgepakt. Een release zonder dat asset stopt de run.
5. Behoudt door de gebruiker aangepaste bestanden (tenzij `--force`).
6. Kopieert nieuwe bestanden naar `.agents/`.
7. Zet behouden bestanden terug.
8. Werkt vendor-aanpassingen bij en vernieuwt symlinks. Standaard worden alleen vendormappen aangeraakt die al in het project bestaan. Dezelfde stap verwijdert oma's wrappers waarvan de workflow of skill niet meer bestaat in `.agents/`, in elke vendormap, ook van niet-geselecteerde vendors en in de vervallen map `.gemini/`. Deze opschoning draait ook wanneer de installatie al up-to-date is.
9. Biedt aanbevolen **globale** git-configuratie aan (dezelfde opt-in als bij install: `rerere.enabled`, `init.defaultBranch`). Wordt overgeslagen onder `--yes` / `--ci` en zonder terminal.

**Voorbeelden:**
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

`oma update mcp` heeft eigen opties `--yes`, `--ci`, `--all`, `--vendor <vendors>` en `--preset <name>`. Het kiest ondersteunde browser-MCP-servers (Aside, Chrome DevTools of Firefox DevTools), of de ego lite CLI, voor de geselecteerde projectgebonden vendors. Het commando synchroniseert ook de MCP-vermelding voor `providers.code_intelligence`.

### uninstall

Bekijk vooraf of verwijder bestanden die OMA beheert uit de geselecteerde installatieroot:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` somt verwijderingen op zonder bestanden te wijzigen. `--yes` slaat de bevestigingsvraag over. Het commando behoudt `oma-config.yaml`, `mcp.json` en de skills, agents, workflows en regels die je zelf hebt geschreven.

In de hostmappen verwijdert het OMA's hooks, plug-ins, gegenereerde agents en regels, MCP-items die `oma` starten, en het OMA-blok in `AGENTS.md`. Je eigen items in dezelfde bestanden blijven staan; de preview markeert zulke bestanden met `~`. Andere instellingen die OMA heeft toegevoegd, zoals machtigingen, `env`, browser-MCP-servers, `.gitignore`-regels en `.githooks/`, blijven ook staan.

De AgentMemory-service, `oma-code` en de timers die oudere versies voor Serena hebben ingesteld dienen elk project op de machine, dus alleen `oma uninstall --global` verwijdert ze.

Als de preview een bestand bevat dat je nog nodig hebt, stop dan en bewaar de dry-run-uitvoer voor beoordeling.

### link

Genereer vendor-native bestanden opnieuw vanuit de `.agents/`-bron van waarheid, zonder opnieuw te installeren.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` toont vooraf wat zou worden geschreven, zonder bestanden te wijzigen.

**Voorbeelden:**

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

Zonder `--global` richt link zich op `<cwd>/.agents/`; met deze vlag op `~/.oma/.agents/` (of `$OMA_HOME/.agents/`). `OMA_HOME` verandert het projectdoel niet. Zie [Globale installatie](../guide/global-install.md).

**Wat het doet:**
1. Bouwt vendor-native agentbestanden opnieuw op vanuit `.agents/agents/`
2. Vernieuwt hooks en lokale instellingen voor de geselecteerde vendors
3. Genereert het integratieblok in `AGENTS.md` opnieuw voor elke geconfigureerde vendor, Claude Code inbegrepen. `CLAUDE.md` en `GEMINI.md` worden nooit aangemaakt of van een OMA-blok voorzien. Claude Code ≥ 2.1.277 leest `AGENTS.md` native, maar negeert het zodra er een `CLAUDE.md` bestaat; daarom voegt link, wanneer er een `CLAUDE.md` van de gebruiker aanwezig is, één importregel `@AGENTS.md` toe; `oma update` verwijdert bovendien het legacy-OMA-blok uit `CLAUDE.md` zodra die versie wordt gedetecteerd, of wanneer `claude` niet in `vendors` staat
4. Linkt elke workflow in `.agents/skills`, de map die de meeste vendors lezen. Claude Code, Hermes en Kiro lezen die niet; daarom zet het commando links naar de skills en workflows in hun eigen map en maakt het die aan als die ontbreekt. De map van Hermes staat in je HOME en wordt alleen aangemaakt als Hermes in `vendors` staat.
5. Verwijdert oma's oude items uit elke vendormap, niet alleen van de vendors die worden gelinkt: links en gegenereerde bestanden waarvan de workflow of skill niet meer bestaat, en alle items als de vendor `.agents/skills` zelf leest. Een bestand dat je zelf hebt geschreven of gewijzigd blijft staan. Leidt het nog naar een workflow die niet meer bestaat, dan noemt een melding het bestand. `--dry-run` toont wat verwijderd zou worden
6. Schrijft elke server met een adres (`url`) uit `.agents/mcp.json` naar het MCP-bestand van elke vendor, in de vorm die deze vendor verwacht, en toont waar je je ervoor aanmeldt. Een vendor behoudt een server die hij al onder die naam heeft; Cursor en Antigravity volgen het gedeelde bestand. Een server die OMA naar Claude Code, Cursor of Antigravity kopieerde, wordt verwijderd zodra hij uit het gedeelde bestand verdwijnt, tenzij je de vermelding hebt gewijzigd. Een server waarvan de headers of het adres een sleutel of een verwijzing bevatten, gaat naar geen andere vendor; link noemt de vendors die hem missen

Gebruik dit na het bewerken van `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` of hookdefinities.

**Modelgedrag:**
- Native dispatch naar dezelfde vendor gebruikt het model uit het gegenereerde vendor-agentbestand.
- Externe fallback-dispatch gebruikt `default_model` van elke vendor uit `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Dispatchgedrag:**
- Als de doelvendor overeenkomt met de huidige runtime en die runtime native rolagents ondersteunt, gebruikt OMA native dispatch.
- Anders valt OMA terug op `oma agent spawn`.

### Een bestaande installatie opnieuw configureren {#setup-workflow}

Er is geen `/setup`-workflow. Om een geïnstalleerd project te wijzigen, voer je `oma install` opnieuw uit, of gebruik je `oma update mcp` om de browser-MCP-servers te kiezen. Controleer de modelresolutie per agent met `oma doctor --profile`; modelpins per agent staan onder `agents:` in `.agents/oma-config.yaml` ([Modellen per agent](../guide/per-agent-models.md)).

---

## Monitoring en metrieken

### stats

Bekijk productiviteitsmetrieken.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Bijgehouden metrieken:**
- Aantal sessies
- Gebruikte skills (met frequentie)
- Voltooide taken
- Totale sessieduur
- Gewijzigde bestanden, toegevoegde regels en verwijderde regels
- Tijdstip van de laatste update

**Kostentelemetrie** (samengevoegd over elk `session-cost-*.md`-bestand onder `.agents/state/memories/`):
- Geregistreerde tokens, waarbij werkelijk native verbruik wordt onderscheiden van schattingen op basis van promptlengte
- Totaal aantal spawns
- Gereserveerde spawns en runs waarvan het native verbruik maar gedeeltelijk is gedekt
- Geschatte USD met een tarieftabel per vendor; deze schatting staat los van de werkelijke tokenaantallen
- Uitsplitsing per vendor (tokens · spawns · USD)

De USD-schatting is geen factuurprecies bedrag. Configureer `session.quota_cap` in `.agents/oma-config.yaml` om de volgende spawn te blokkeren wanneer het geregistreerde tokenverbruik of het aantal spawns een limiet bereikt. Ontbrekend native verbruik behoudt een expliciete schatting, en draaiende children worden niet onderbroken. Zie [Sessiequota](../guide/configuration-reference.md#session-quota-caps).

Metrieken worden opgeslagen in `.agents/state/metrics.json`; een legacy `.serena/metrics.json` wordt gelezen als die bestaat. Gegevens komen uit git-statistieken en memorybestanden.

**Voorbeelden:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Vat de gespreksgeschiedenis van AI-tools in Claude-, Codex-, Gemini-, Antigravity-, Qwen-, Cursor- en Groksessies samen.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--window <period>` | Tijdvenster: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Specifieke datum (`YYYY-MM-DD`); heeft voorrang op `--window` | |
| `--since <date>` | Eerste dag van een periode (`YYYY-MM-DD`); niet te combineren met `--window` of `--date` | |
| `--until <date>` | Laatste dag van de periode, inbegrepen (`YYYY-MM-DD`); vereist `--since` | vandaag |
| `--tool <tools>` | Kommagescheiden filter: `grok,claude,codex,qwen,cursor,antigravity` | alle |
| `--top <n>` | Toon de bovenste N projecten/onderwerpen | |
| `--sort <metric>` | Sorteer op `count` of `duration` | `count` |
| `--mermaid` | Geef een Mermaid-Gantt-grafiek terug | |
| `--graph` | Open een interactieve grafiek in de browser | |
| `--json` / `--output <format>` | Machineleesbare uitvoer | `text` |

**Voorbeelden:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Laatste 7 dagen
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Technische terugblik met metrieken en trends.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Argumenten:**

| Argument | Beschrijving | Standaard |
|:---------|:-----------|:--------|
| `window` | Tijdvenster `<n>h`, `<n>d` of `<n>w` (bijvoorbeeld `24h`, `7d`, `2w`). Maanden worden niet geaccepteerd; gebruik `30d`. | Afgelopen 7 dagen |

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |
| `--compare` | Vergelijk het huidige venster met het vorige venster van dezelfde lengte |

**Wat het toont:**
- Deelbare samenvatting (metrieken op één regel)
- Overzichtstabel (commits, gewijzigde bestanden, toegevoegde/verwijderde regels, bijdragers)
- Trends tegenover de vorige retro (als er een vorige momentopname bestaat)
- Ranglijst van bijdragers
- Verdeling van commitmomenten (histogram per uur)
- Werksessies
- Uitsplitsing van committypen (feat, fix, chore enzovoort)
- Hotspots (meest gewijzigde bestanden)

In een gedeeltelijke kloon (`git clone --filter=blob:none`) ontbreken de regelaantallen (`null` in JSON), omdat Git daarvoor oude bestandsinhoud zou moeten downloaden.

**Voorbeelden:**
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

## Globale home, sessies en lokale profielen

### home migrate

Kopieer globale definities en runtimemetadata die OMA beheert naar de uniforme home:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` selecteert de globale opslagroot, standaard `~/.oma`. Definities
gebruiken de `.agents/` daarin; schedules gebruiken `schedule/`; de index
met vault-sleutelnamen gebruikt `state/`. Profielopslag gebruikt `u/`, tenzij
`OMA_STATE_HOME` expliciet een andere profielroot selecteert.

De migratie behoudt de oorspronkelijke inhoud, slaat identieke kopieën over, voegt
vault-sleutelnamen samen en meldt conflicten op de bestemming of gegevens die in gebruik zijn.
Geverifieerde skillmappen die OMA beheert, kunnen worden gearchiveerd onder
`$OMA_HOME/backup/legacy-global-skills/` voordat hun oude ontdekkingspaden beheerde
links naar de gemigreerde kopieën worden. Skills van gebruikers en vreemde links blijven
op hun plaats. Vendorauthenticatie, secrets in de OS-keychain en externe memorygegevens
worden niet verplaatst. Een globale install/update voert deze migratie automatisch uit.
Registratie van OS-jobs staat hier los van: voer na de migratie `oma schedule sync` uit
wanneer er schedules bestaan.

### state list

Toon de OMA-workflowsessies van het huidige project. Expliciete globale ontdekking
verzamelt sessies uit projecten binnen het geselecteerde lokale profiel:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` is alleen-lezen. Je kunt deze vlag niet combineren met sessieactivatie of
onderhoud. Normale sessielees- en schrijfacties behouden hun projectscope.
Legacy-sessies van andere repositories moeten eerst naar homeopslag worden gemigreerd
voordat ze in de gecombineerde lijst verschijnen.

### profile

Beheer lokale opslagprofielen onder `~/.oma/u/<slot>/`. Slots zijn
niet-negatieve decimale gehele getallen; ze staan los van modelpresets en
providerloginaccounts.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` print shellactivatie; bij evaluatie wordt `OMA_PROFILE` in de
huidige shell ingesteld. Het wijzigt de bovenliggende shell niet wanneer je het op zichzelf uitvoert, verandert al draaiende applicaties niet en slaat geen afzonderlijke CLI-standaard op. CLI-commando's
en vendorhooks die vanuit de geactiveerde shell starten, erven hetzelfde profiel.
Het standaardprofiel is `0`; de opslag volgt `OMA_HOME` (standaard `~/.oma`). Een expliciete `OMA_STATE_HOME` overschrijft alleen de profielopslag.
`profile run <slot> -- <command> [args...]` selecteert het profiel alleen voor dat
commando en zijn kinderen. De scheiding zorgt dat opties zoals `--help`
en `--json` aan het kindcommando gekoppeld blijven.

---

## Agentbeheer

### agent spawn

Spawn een subagentproces.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Argumenten:**

| Argument | Verplicht | Beschrijving |
|:---------|:---------|:-----------|
| `agent-id` | Ja | Agenttype. Een van: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Ja | Taakomschrijving. Kan inline tekst of een bestandspad zijn. |
| `session-id` | Ja | Sessie-ID, bijvoorbeeld `20260324-143000` of de `sid` van een workflowrun |

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--vendor <vendor>` | Overschrijving van de CLI-vendor: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Werkmap voor de agent. Zonder waarde of met `.` de eerste gebruikelijke map van de rol die bestaat, zoals `apps/web`, en anders de huidige map. |
| `--resumed-from <run-id>` | Koppelt een nieuwe poging aan de run-ID van de vorige run. |
| `--task-id <id>` | Taak-ID uit het sessieplan. Standaard de agent-ID. |
| `--isolation <mode>` | Isolatiemodus per spawn. Ondersteunt momenteel `worktree`: maakt een verse git-worktree aan op `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` op branch `oma/{sessionId}/{agentId}` en voert de agent daar uit. De worktree blijft na afloop behouden, met de niet-gecommitte wijzigingen van de agent; de commando's om ze te bekijken, te committen, te mergen of weg te gooien worden afgedrukt (geen automatische merge). |
| `--read-only` | Voor een reviewer: de agent wijzigt geen bestand, en zijn laatste bericht wordt als rapport opgeslagen in `.agents/results/`. `claude`, `codex`, `grok` en `qwen` starten met de opties van [`agent review`](#agent-review); daar staat ook wat zo'n agent kan en welke versie nodig is. `pi` start zonder zijn bewerkings- en shelltools. Elke andere vendor heeft een `read_only_flag` in zijn configuratie nodig en wordt zonder die vlag geweigerd. |
| `--fallback-vendors <vendors>` | Kies expliciet voor een geordende, kommagescheiden keten van maximaal drie geconfigureerde CLI-vendors. Doorgaan vereist een herkende quota-, rate-limit- of tijdelijke fout en een nieuw safe-handoff-checkpoint. |
| `--no-recheck` | Sla het uitvoeren van ontbrekende of verouderde controles bij het afronden van de run over. Zonder deze optie voert het bovenliggende proces ze uit met jouw rechten buiten de sandbox van de agent. |

**Volgorde voor vendorresolutie:** vlag `--vendor` > `agents:`-overschrijving in `oma-config.yaml` > standaardwaarden van agenten in de actieve `model_preset`.

**Promptresolutie:** als het promptargument een pad naar een bestaand bestand is, wordt de bestandsinhoud als prompt gebruikt. Anders wordt het argument als inline tekst gebruikt. Het uitvoeringsbeleid, het resultaatcontract en wat alleen die vendor nodig heeft worden automatisch toegevoegd.

**Exitcodes:**

| Code | Betekenis |
|:-----|:--------|
| `0` | Het runrecord is geëindigd als `completed`. |
| `3` | Het vendorproces eindigde met 0, maar de run eindigde niet als geverifieerde `completed`-run (bijvoorbeeld `partial`, `blocked` of `failed`), en er wordt een `blocker.raised`-event met code `spawn.incomplete-result` vastgelegd. Wordt ook teruggegeven wanneer een opvolger uit `--fallback-vendors` niet kan starten. Beschouw de spawn niet als voltooid. De redenen en het pad van het resultaatbestand worden afgedrukt. |
| `130` | Onderbroken (Ctrl+C of SIGTERM). |
| overige | Het vendorproces zelf is mislukt; de exitcode wordt doorgegeven. |

Zie [Agentresultaten en hervatten](../guide/agent-results-and-resume.md) voor het runrecord en de claim die bepalen of een run `completed` is.

**Voorbeelden:**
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

**Vendorfailover:** fallbackkandidaten moeten een vendorvermelding in de
geïnstalleerde CLI-configuratie hebben. Elke poging gebruikt de modelconfiguratie van de
doelvendor en doorloopt de bestaande sessiequotacontroles. De multi-providerproxy
`pi` is uitgesloten van deze eerste vendorfallbackfunctie.
Er worden geen extra providercredentials of betaalde API-routes aangemaakt.

Wanneer failover is ingeschakeld, krijgt de taak instructies om een
run-specifiek safe-handoffrecord onder `.agents/results/` voor te bereiden. Een opvolger leest
dat record en controleert de workspace voordat het resterende werk doorgaat.
Uitputting van het quota zonder bruikbaar checkpoint stopt met een needs-reviewrecord.
Annulering, gewone taakfouten en voltooide runs starten geen nieuwe poging. `--read-only`
heft de checkpointverplichting niet op.

Sessiegebeurtenissen leggen de overgangsreden en bron-/doelvendors vast; elke
poging heeft een eigen runidentiteit en de opvolger verwijst naar zijn voorganger.
Dit geldt voor subprocessen die door `oma agent spawn` worden gestart; een bestaande interactieve conversatie in een vendorapp schakelt niet automatisch om.
Als je `--fallback-vendors` weglaat, blijft de gebruikelijke uitvoering met één vendor actief.

### agent status

Controleer de status van een of meer subagenten.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Argumenten:**

| Argument | Verplicht | Beschrijving |
|:---------|:---------|:-----------|
| `session-id` | Ja | Het te controleren sessie-ID |
| `agent-ids` | Nee | Door spaties gescheiden lijst met agent-ID's. Als deze ontbreekt, is er geen uitvoer. |

**Opties:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--project-root <path>` | Project waarvan runrecords, memories en PID-bestanden worden gecontroleerd | Huidige map |

**Statuswaarden:**
- `running`, `completed`, `partial`, `blocked`, `failed`: de status van het nieuwste runrecord voor die agent in de sessie. `running` verschijnt ook terwijl OMA aan het eind van `finish` en `spawn` ontbrekende of verouderde controles van een claim uitvoert. Een `running`-record waarvan het runnerproces is verdwenen, wordt gemeld als `failed`. De korte en de lange naam van een rol (`backend`, `backend-engineer`) vinden dezelfde runs.
- `stale`: de run is vastgelegd als `completed`, maar het bewijs ervan valideert niet meer.
- `legacy-<status>`, `unverified`, `legacy-completed`: gelezen uit een ouder `result-<agent>.md`-bestand of een tijdelijk statusbestand wanneer er geen runrecord bestaat.
- `running` / `crashed` uit een PID-bestand: het proces leeft, of het is verdwenen.
- `not-found`: er is geen runrecord, resultaatbestand, statusbestand of PID-bestand gevonden.

**Uitvoerformaat:** één regel per agent: `{agent-id}:{status}`

**Voorbeelden:**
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

Voer een codereview uit met een externe AI-CLI (codex, claude, qwen of grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--vendor <vendor>` | Te gebruiken CLI-vendor: `codex`, `claude`, `qwen` of `grok`. Valt terug op `codex` wanneer de opgeloste configuratievendor niet wordt ondersteund. |
| `-p, --prompt <prompt>` | Aangepaste reviewprompt. Zonder deze optie wordt een standaardcodereviewprompt gebruikt. |
| `-w, --workspace <path>` | Te reviewen pad. Standaard de huidige werkmap. |
| `--no-uncommitted` | Beoordeel alleen vastgelegde wijzigingen: de commits die de standaardbranch niet heeft, of de laatste commit als die er niet zijn. |

**Wat het doet:**
- Draait in een nieuwe sessie, of in de sessie die met `--session-id` is opgegeven.
- Voor `codex`: gebruikt het native subcommando `codex review`.
- Voor `claude`, `qwen` en `grok`: stelt een reviewaanvraag met prompt samen en roept de CLI aan met de reviewprompt.
- Beoordeelt standaard niet-vastgelegde wijzigingen in de werkmap, ook bestanden die Git nog niet kent.
- Met `--no-uncommitted` worden de commits beoordeeld die zijn gemaakt sinds de branch zich van de standaardbranch (`origin/HEAD`, anders `main` of `master`) afsplitste. Zijn die er niet, bijvoorbeeld op de standaardbranch na een push, dan wordt de laatste commit beoordeeld. Niet-vastgelegde wijzigingen blijven buiten beschouwing.

**Wat een reviewer mag:**

Een review wijzigt geen enkel bestand. Elke CLI start in de strengste modus waarin die nog de hele repository leest en `git diff`, `git show`, `git log` en `git status` zonder vraag uitvoert. De `auto_approve_flag` van de vendor wordt nooit gebruikt. Een oudere versie dan die in de tabel wordt met een fout geweigerd.

| Vendor | Vanaf versie | Wat schrijven verhindert |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | De read-onlysandbox, ongeacht de instellingen van Codex. Apps en plug-ins staan uit. |
| `claude` | 2.1.323 | Er zijn geen bewerkingstools. Commando's draaien in de sandbox van Claude Code, waarin de repository alleen-lezen is en het netwerk dicht. |
| `qwen` | 0.21.5 | De planmodus zonder bewerkingstools, waarin alleen lezende commando's draaien. |
| `grok` | 1.0.114 | De read-onlysandbox. Er zijn geen bewerkingstools. Dit is de versie in npm, die de Grok van het installatieprogramma als `public` toont. |

- De reviewer heeft alleen toegang tot de MCP-tools van `oma-code` die uitsluitend lezen. Bij `gortex` of `serena` zoekt de reviewer met `rg`, `grep` en `find`.
- Op Linux heeft de sandbox van `claude` `bubblewrap` en `socat` nodig, en die van `grok` `bubblewrap`. Zonder `bubblewrap` start Grok niet. Claude Code meldt dat de sandbox uitstaat en voert dan alleen lezende commando's uit en commando's die de instellingen van de gebruiker toestaan.
- Op Windows hebben `claude` en `grok` zo'n sandbox niet: een commando dat de instellingen van de gebruiker toestaan, kan nog steeds bestanden wijzigen. OMA meldt dat bij de start van de review.
- Er blijven twee gaten. Claude Code voert een commando buiten de sandbox uit als de instellingen van de gebruiker het in `sandbox.excludedCommands` noemen en een regel het toestaat. Op Linux kan een commando van Grok nog steeds de rechten van een bestand wijzigen.
- Grok beëindigt een review bij het eerste commando dat een vraag nodig heeft, bijvoorbeeld een commando dat met `>` naar een bestand schrijft. OMA meldt dan dat de review niet volledig is en eindigt met exitcode 1.

**Voorbeelden:**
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

### goal set

Koppel een doelcontract aan een actieve persistente workflow (oma-mode, ultrawork, work). Het contract wordt mechanisch afgedwongen door de Stop-hook van de persistente modus; voltooiing is daardoor geen inschatting van het model.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Geef minstens één van `--gate`, `--budget-minutes`, `--end` of `--description` op; anders mislukt het commando met `Nothing to set`. Zie [Persistente workflow](../getting-started/glossary.md#persistent-workflow) en [Stop gate](../getting-started/glossary.md#stop-gate) in de woordenlijst.

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--gate <keyword>` | Deterministische stop gate: `typecheck`, `test` of `lint`. Koppelt aan het gelijknamige script in package.json, uitgevoerd als argv-array zonder shell. Zolang deze is ingesteld, mag de Stop-hook de workflow **alleen beëindigen wanneer dit script slaagt**; bij een fout blokkeert de hook met het einde van de uitvoer zodat de agent weet wat moet worden hersteld. Vrije commando's worden geweigerd — de gatewaarde staat in een door de agent beschrijfbaar statusbestand, dus willekeurige tekenreeksen daaruit uitvoeren zou de toestemmingslaag omzeilen. |
| `--budget-minutes <n>` | Klokbudget gemeten vanaf workflowactivatie. Wanneer dit wordt overschreden, deactiveert de Stop-hook de workflow en staat een eerlijke gedeeltelijke stop toe (machineverdict, vastgelegd als `gate.failed` met `gate: "budget"` in het eventlog van de sessie). |
| `--end <status>`, `--reason <text>` | Beëindigt een onvoltooide run als `partial` of `failed` en zegt wat hem heeft beëindigd. De volgende stop beëindigt de workflow zonder gaterun, ook binnen Orca, en legt hem met die reden vast als mislukt. Een voltooide run bewijs je met `--gate`. |
| `--description <text>` | Menselijke beschrijving van het doel. Alleen informatief. |
| `--workflow <name>` | Doelworkflow wanneer meerdere persistente workflows actief zijn. |
| `--session-id <id>` | De run waarvoor het geldt: zijn sessie-ID, of het achtervoegsel met de vendorsessie-ID in het statusbestand. Nodig met `--end` en wanneer meerdere persistente workflows actief zijn. |

**Gedragsnotities:**
- Gate geslaagd → de workflow wordt gedeactiveerd, `gate.passed` wordt uitgegeven en de stop wordt toegestaan.
- Elke gaterun heeft een budget van 25 seconden (`OMA_GATE_TIMEOUT_MS` kan dit alleen verlagen). Een gatefout en een time-out tellen beide mee voor de reinforcementlimiet (5), zodat een permanent rode gate stops niet eindeloos blokkeert. Gebruik `--gate test` alleen wanneer het `test`-script ruim binnen dat budget klaar is.
- Zolang de sessie op haar subagenten of achtergrondcommando's wacht, en [binnen Orca](../core-concepts/parallel-execution.md#inside-orca) altijd, is stoppen toegestaan en draait de gate niet. `--budget-minutes` telt wel door.
- Voordat een geslaagde gate of `--end` de workflow beëindigt, vraagt de Stop-hook één keer naar de vereiste beslissingen die de run niet heeft vastgelegd. [`state verify`](#state) toont dezelfde lijst.
- Zonder doelcontract gedraagt de persistente modus zich precies als voorheen (alleen reinforcementprompts); het contract is volledig opt-in.

**Voorbeelden:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle

Zegt of een review nog een keer mag plaatsvinden. Een wijziging krijgt twee reviewrondes, en een reparatie heeft de tweede nodig. Het antwoord komt uit de run-receipts van die review: niemand hoeft te tellen, en vragen verandert niets. `/work`, `/ultrawork` en `/review` vragen het voordat ze een bevinding laten herstellen.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--session-id <id>` | Sessie waarin de review draait; bij `/ultrawork` en `/review` is dat `{sessionId}-reviews`. Verplicht. |
| `--task-id <id>` | Taak-ID van de review. Verplicht. |
| `--max <n>` | Reviewrondes die de wijziging mag hebben. Standaard: `2`. |

**Gedragsnotities:**
- Elke afgeronde run van de review is een ronde. Een afgebroken run is dat niet, maar na 3 pogingen (of `max_attempts` van het plan) is er evenmin nog een ronde over.
- Een nieuwe sessie die het plan voortzet (`lineage_id`) begint niet opnieuw te tellen.

**Exitcodes:** `0` er mag nog een ronde beginnen; `3` er is geen ronde meer over; `1` er is geen antwoord, bijvoorbeeld omdat het plan die taak niet heeft.

**Voorbeeld:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees

Geeft elke taak van een plan een eigen map en een eigen branch, zodat agents tegelijk kunnen werken zonder elkaars bestanden aan te raken. Elke taak die nu kan beginnen, krijgt er een. Voer het commando opnieuw uit na elke `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--session-id <id>` | Sessie van het plan `.agents/results/plan-{sessionId}.json`. Verplicht. |
| `--task-id <ids...>` | Alleen deze taken, ook als hun werk al is samengevoegd en een reparatie nodig heeft. |

**Gedragsnotities:**
- De map staat naast de repository, `{repository}-{sessionId}-{taskId}`, op de branch `oma/{sessionId}/{taskId}`, en begint bij de laatste commit van je branch. Niet-gecommitte wijzigingen zitten er niet in; het commando noemt ze.
- De map bevat het plan en wat Git negeert in `docs/plans/` en `.agents/results/api-contracts/`, maar geen geïnstalleerde pakketten en geen `.env`-bestand.
- De rollen `qa`, `design`, `judge` en `explore` wijzigen geen bestanden en krijgen geen map. Een mislukte taak houdt haar map voor de volgende poging.

### run merge

Commit wat de voltooide taken in hun mappen hebben achtergelaten, voegt ze in de volgorde van hun afhankelijkheden samen in je huidige branch en voert de controles van het plan uit op het resultaat.

```text
oma run merge --session-id <id> [--yes]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--session-id <id>` | Sessie van het plan. Verplicht. |
| `-y, --yes` | Schrijft de commits zonder te vragen. Een agent mag deze optie alleen gebruiken als je akkoord bent gegaan. Zonder de optie toont het commando wat het zou doen en vraagt het om bevestiging; zonder terminal verandert het niets en eindigt het met `1`. |

**Gedragsnotities:**
- Ook worktrees die `oma agent spawn --isolation worktree`, Claude Code of Orca hebben gemaakt, worden samengevoegd: de run van een taak vertelt waar er is gewerkt.
- De titel van de taak wordt het commitbericht. De commits hebben je Git-identiteit, gaan door de Git-hooks van het project en door `scm.merge_invariants`, en krijgen alleen een co-auteurregel als `scm.co_author` daarom vraagt. Er wordt niets gepusht.
- Het commando stopt vóór de eerste commit en noemt de bestanden als je eigen wijzigingen niet gecommit zijn, als een nieuw bestand aan beide kanten bestaat, of als een taak een vermoedelijk geheim of een bestand buiten haar `scope` heeft achtergelaten.
- Een conflict blijft open in je map. Los het op, commit het en voer het commando opnieuw uit: het gaat verder met de resterende taken. Of draai de merge terug met `git merge --abort`.
- Rapporten, plannen en contracten die de agents hebben geschreven, worden naar het project gekopieerd. Een map van `oma run worktrees` wordt na het samenvoegen verwijderd, tenzij een genegeerd bestand alleen daar bestaat.

**Exitcodes:** `0` al het voltooide werk is samengevoegd en elke controle slaagt; `1` er staat nog iets open, zoals een onvoltooide taak, een conflict of een mislukte controle.

**Voorbeeld:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Geplande agents {#scheduled-agents}

### Levenscyclus van een schedule

Een geplande job doorloopt de commando's hieronder. De OS-scheduler start elke run, niet een draaiend `oma`-proces.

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

| Fase | Gestart door | Wat er gebeurt | Vastgelegd in |
|:------|:-------------|:-------------|:------------|
| Preview | `schedule create ... --dry-run` | Lost de cronexpressie op en print een eventuele afrondingsnotitie voor `--every` | alleen stdout |
| Registreren | `schedule create` | Schrijft het `--env`-bestand wanneer dat is gevraagd, registreert de OS-job en schrijft daarna de manifestvermelding | OS-scheduler; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Starten | OS-scheduler | Voert `oma schedule run <id>` uit; een terugkerende job die ouder is dan zijn `--expires-after`-leeftijd wordt verwijderd in plaats van uitgevoerd | — |
| Uitvoeren | `schedule run` | Voert `oma agent spawn` uit voor de job met een time-out van 1 uur | `~/.oma/schedule/runs/<id>/` |
| Vastleggen | `schedule run` | Werkt `lastFiredAt` bij; verwijdert een `--once`-job pas na een run die met 0 eindigt | manifest |
| Inspecteren en herstellen | `schedule list`, `schedule sync` | Vergelijkt het manifest met de OS-scheduler en herstelt drift | — |
| Verwijderen | `schedule delete <id>` | Verwijdert de job uit het manifest en de OS-scheduler | — |

`~/.oma` is de standaard-`OMA_HOME`. Zie [Probleemoplossing](../guide/troubleshooting.md) voor symptomen zoals een job die nooit start.

### schedule create

Registreer een geplande agentjob. Precies één van `--cron` of `--every` is verplicht.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Argumenten:**

| Argument | Verplicht | Beschrijving |
|:---------|:---------|:-----------|
| `agent-id` | Ja | Agent-ID die op het startmoment aan `oma agent spawn` wordt doorgegeven, bijvoorbeeld `backend`, `frontend`, `qa` of een alias uit een agentbestand zoals `qa-reviewer`. De waarde wordt pas gevalideerd wanneer de job start. |
| `prompt` | Ja | Taakomschrijving die op het startmoment aan de agent wordt doorgegeven |

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--cron "<expr>"` | Cronexpressie met 5 velden (bijvoorbeeld `"0 9 * * *"`). Kan niet samen met `--every`. |
| `--every "<phrase>"` | Interval in natuurlijke taal: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Een waarde die geen zuivere cronstap is (bijvoorbeeld `7m`), wordt afgerond, en de job wordt **niet** geregistreerd tenzij je `--accept-rounded` toevoegt. Kan niet samen met `--cron`. |
| `--vendor <vendor>` | CLI-vendoroverschrijving die aan `oma agent spawn` wordt doorgegeven: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Standaard automatische detectie. |
| `-w, --workspace <path>` | Werkmap voor de agent. Standaard de huidige map op het registratiemoment. |
| `--once` | Eenmalige modus: wordt één keer uitgevoerd en verwijdert zichzelf na een geslaagde run. |
| `--expires-after <duration>` | Verwijder een terugkerende job bij de eerste start nadat deze leeftijd is bereikt. Geef hele dagen op met de eenheid `d`, bijvoorbeeld `30d`; `0` betekent nooit. Een kaal getal zoals `30` en waarden zoals `12h` of `2w` worden geweigerd. |
| `--env <KEY1,KEY2>` | Sla benoemde env-vars op in `~/.oma/schedule/env/<id>` (0600) voor injectie tijdens de run. Alleen de opgegeven sleutels worden vastgelegd; nooit een volledige env-dump. |
| `--dry-run` | Print de opgeloste cron en een eventuele afrondingsnotitie zonder een OS-job, manifestvermelding of env-bestand aan te maken. |
| `--accept-rounded` | Registreer een interval dat `--every` heeft afgerond, nadat je de preview hebt bekeken. |

**Wat het doet:**
1. Parseert en valideert de cronexpressie (of zet de `--every`-zin om naar cron). Met `--dry-run` stopt het hier.
2. Met `--env` schrijft het de opgegeven variabelen naar `~/.oma/schedule/env/<id>`.
3. Registreert de job bij de OS-scheduler: launchd op macOS; op Linux een systemd-`--user`-timer, of de crontab van de gebruiker wanneer systemd niet beschikbaar is; Task Scheduler (`schtasks`) op Windows; crontab op andere POSIX-systemen. De OS-job roept `oma schedule run <id>` aan volgens het geconfigureerde interval.
4. Schrijft de job naar `~/.oma/schedule/schedules.json` (globaal manifest, rechten 0600).

**Voorbeelden:**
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

De preview voor `--every 7m` print:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Zie de [gids voor geplande agents](../guide/scheduled-agents.md) voor een volledige rondleiding.

### schedule list

Toon alle geplande jobs in alle projecten, gegroepeerd per project, met de OS-driftstatus.

```text
oma schedule list [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Driftstatussen:**

| Status | Betekenis | Herstel |
|:------|:--------|:-------|
| `synced` | De manifestvermelding en de OS-job komen overeen | — |
| `stale` | De OS-registratie roept een commando aan dat de huidige CLI niet meer accepteert | `oma schedule sync` (`oma update` doet dit ook) |
| `missing-in-os` | Een manifestvermelding heeft geen OS-job | `oma schedule sync` |
| `orphan-in-os` | Het OS heeft een job die niet in het manifest staat | `oma schedule sync --prune` |

**Voorbeelden:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Verwijder een geplande job uit zowel het manifest als de OS-scheduler.

```text
oma schedule delete <id>
```

**Argumenten:**

| Argument | Verplicht | Beschrijving |
|:---------|:---------|:-----------|
| `id` | Ja | Job-ID uit `schedule list` (formaat: `sch_` gevolgd door 12 tekens uit `a-z` en `2-7`) |

**Voorbeeld:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Voer een geplande job uit op ID. Dit is het ingangspunt dat de OS-scheduler op het startmoment aanroept. Normaal niet handmatig uitvoeren, maar wel bruikbaar om een job te debuggen.

```text
oma schedule run <id>
```

**Wat het doet:**
1. Zoekt `<id>` op in het manifest (sluit af met een niet-nulcode als het niet wordt gevonden).
2. Verwijdert een terugkerende job waarvan de `--expires-after`-leeftijd is verstreken, in plaats van die uit te voeren.
3. Laadt vastgelegde env-vars uit `~/.oma/schedule/env/<id>` en injecteert ze.
4. Roept `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` aan met een time-out van 1 uur. `--vendor` wordt alleen doorgegeven wanneer de job er een heeft.
5. Schrijft het resultaat naar `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Werkt `lastFiredAt` in het manifest bij. Een `--once`-job wordt pas verwijderd na een run die met 0 eindigt; een mislukte eenmalige job start opnieuw op het volgende passende tijdstip.
7. Faalt luid bij verlopen authenticatie: sluit af met een niet-nulcode en print `re-auth required: <vendor>` naar stderr. Andere fouten sluiten ook af met een niet-nulcode. Slaagt nooit stilzwijgend.

**Voorbeeld:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Synchroniseer het manifest opnieuw met de OS-scheduler. Herstelt drift na systeemmigraties of resets van de OS-scheduler.

```text
oma schedule sync [--prune]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--prune` | Verwijder ook OS-jobs die niet in het manifest staan (orphan-in-os). Zonder `--prune` worden verweesde jobs gemeld maar niet verwijderd. |

**Voorbeelden:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Geheugenbeheer

### memory init

Initialiseer het schema van de coordination memory store.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |
| `--force` | Overschrijf lege of bestaande schemabestanden |

**Wat het doet:** maakt de mapstructuur `.agents/state/memories/` aan met initiële schemabestanden die agenten en workflows gebruiken om coördinatiestatus te lezen en te schrijven.

**Voorbeelden:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Integraties en hulpprogramma's

### auth status

Controleer de authenticatiestatus van alle ondersteunde CLI's.

```text
oma auth status [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Controles:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi en OpenCode CLI. `--json` print één booleaanse waarde per sleutel, bijvoorbeeld `{ "github": true, "claude": true, "codex": false, ... }`.

**Voorbeelden:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Geeft op basis van de manifesten de backend-, frontend- en mobile-onderdelen van een project weer. Het commando leest alleen: de bestanden die Git volgt of niet negeert, zonder dependency- en buildmappen. `/stack-set` begint ermee.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Zonder `dir` leest het de projectroot. Elk onderdeel heeft een `path`, `language`, `framework`, `skill` (waarvan de `stack/` het beschrijft), `from` (de bestanden die het antwoord gaven) en `details` (versies en bibliotheken). Een map zonder eenduidig antwoord staat met de reden onder `unsure`, bijvoorbeeld wanneer `package.json` en `pyproject.toml` naast elkaar staan.

**Voorbeeld:**
```bash
oma stack detect --json
```

### verify

Verifieer subagentuitvoer aan de hand van de verwachte criteria.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Argumenten van `verify agent`:**

| Argument | Verplicht | Beschrijving |
|:---------|:---------|:-----------|
| `agent-type` | Ja | Een rol: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, of de volledige agentnaam (`db-engineer`) |

**Opties:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Te verifiëren workspacepad | Huidige map |
| `--session-id <id>` | Selecteer het sessieplan en de rapporten | |
| `--task-id <id>` | Selecteer de scope en het rapport van één taak; vereist een sessie- of run-ID | |
| `--run-id <id>` | Selecteer het exacte runrapport; leidt sessie/taak af uit de lokale receipt | |
| `--json` | Geef uitvoer als JSON | |
| `--output <format>` | Uitvoerformaat (`text` of `json`) | |

**Wat het doet:** voert de geconfigureerde controles voor het opgegeven agenttype uit, waaronder tests, statische inspecties en scopeconformiteit. Codecontroles van de workspace inspecteren de workspace ook wanneer een taak of run is geselecteerd.

Wanneer meerdere sessieplannen of runreceipts overeenkomen, faalt de verificatie en vraagt die om een expliciete identiteit, in plaats van een bestand op naam te kiezen. Een nieuwe run zonder rapport kan het rapport van een eerdere run niet hergebruiken. `--run-id` controleert de agent en workspace van de receipt voordat de sessie/taak ervan wordt gebruikt. Geef zonder lokale receipt alle drie de ID's op. Legacy TDD-rapporten zonder scope worden alleen geaccepteerd met het legacy-plan `.agents/plan.json`.

`verify judge` is de judge-gate van `/oma-mode`. Het leest alleen artefacten en eindigt met `0` wanneer `.agents/results/result-judge-{sessionId}-iter{N}.md` via inhoudshash is gebonden aan een afgeronde `judge`- (of `qa-reviewer`-)run-receipt in de sessie `{sessionId}-judge` waarvan de workspace-fingerprint nog overeenkomt, of wanneer het sessiebestand `judge-inline-fallback at iteration {N}` vermeldt. Het controleert de laatste iteratie tenzij `--iteration` er een aanwijst, en eindigt anders met `1` met de reden en een herstelactie — ook voor elke iteratie na de vijfde, de limiet van `/oma-mode` — waarbij een `gate.failed`-gebeurtenis aan de actieve sessie wordt toegevoegd tenzij `--no-emit` is opgegeven. Elke `warning:`-regel blokkeert niet: één meldt een inline judge, een andere een judge die leverancier en model deelt met de implementeerder.

`verify reviews` is de reviewcontrole van `/ultrawork`. Het leest `.agents/results/reviews-{sessionId}.json`, de vastlegging van de benodigde reviews, en de uitvoeringsbewijzen. Het eindigt alleen met `0` wanneer elke benodigde review (`plan`, `verify`, `refine`, `flow`, `release`) een voltooide `qa-reviewer`-run met die taak-id heeft in de sessie `{sessionId}-reviews`. `verify` is altijd nodig, elke review heeft een vermelding met reden nodig en de nieuwste run van een review telt. Een bewijs noemt geen agent, dus een agent die zelf meerdere runs begint en afrondt, wordt niet opgemerkt. Bij een mislukking wordt een `gate.failed`-gebeurtenis aan de actieve sessie toegevoegd, tenzij `--no-emit` is opgegeven.

Het geregistreerde pad is `verify agent`; de oude spelling op hoofdniveau `oma verify <agent-type>` wordt geweigerd met `Unexpected argument`.

**Gemeenschappelijke controles (alle agenttypen):**
- **Scopecontrole**: leest de taakscopes uit `.agents/results/plan-{sessionId}.json` in de projectroot, ook als `--workspace` een submap of een eigen worktree is. Faalt op een bestand uit `git diff`, of een nieuw niet-gevolgd bestand, buiten de scope van de agent. Bestanden van een andere taak uit het plan, nieuwe bestanden van vóór het plan en OMA's eigen bestanden tellen niet mee.
- **TDD-bewijs**: vereist dat het geselecteerde rapport van elke toepasselijke taak de exacte taak-ID en eigen, niet-lege `red:`- en `green:`-items bevat. Rapporten uit een andere sessie of nieuwe poging kunnen het geselecteerde rapport niet vervangen.
- **Hardcoded secrets**: scant `.py`-, `.ts`-, `.tsx`-, `.js`- en `.dart`-bestanden op patronen zoals `password = "..."` en `api_key = "..."` (test- en voorbeeldbestanden uitgesloten). Alleen bestanden die Git volgt of niet negeert worden gelezen.
- **Test Smells**: parset de testbestanden die de working tree ten opzichte van `HEAD` wijzigt (plus untracked bestanden) en faalt bij tests die slagen wat de code ook doet. Er wordt niets uitgevoerd. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) wordt geparset met `oxc-parser`: geen assertion (`JS001`), gefocuste test (`JS002`), overgeslagen test (`JS003`), dubbele titel (`JS004`), dubbele hook (`JS005`), zwevende promise (`JS006`), tautologische assertion (`JS007`). Python (`test_*.py`, `*_test.py`) wordt geparset met de `ast` uit de standaardbibliotheek via `uv run --no-project python`, met terugval op `python3`: geen assertion (`TS001`), assertions alleen onder `if`/`for`/`while`/`except` (`TS002`), ingeslikte uitzondering (`TS003`), onvoorwaardelijke skip of niet-strikte `xfail` (`TS004`), tautologie (`TS005`). Een test die alleen op een crash controleert, vermeldt dat in de titel of een commentaar (`smoke`, `does not throw`); elk ander bewust geval krijgt `test-smell: ignore[CODE] <reason>` in een commentaar op de gemelde regel of de regel erboven. Overgeslagen wanneer geen testbestand is gewijzigd; waarschuwt wanneer een gewijzigd testbestand niet kon worden geparset. `--json` vermeldt elke bevinding in `details`.
- **TODO/FIXME-commentaar**: telt commentaren met `TODO`, `FIXME`, `HACK` en `XXX` (waarschuwt als er een wordt gevonden).

**Agentspecifieke controles:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Agenttype | Aanvullende controles |
|:-----------|:-----------------|
| `backend` | Syntaxisvalidatie, zoeken naar mogelijke SQL-injectie (voor Python met ruff-regel `S608` via `uvx`, anders met tekstpatronen) en tests, allemaal via de `verify`-commando's in `.agents/skills/oma-backend/stack/stack.yaml` (geschreven door `/stack-set`). Overgeslagen als dat bestand ontbreekt |
| `frontend` | Syntaxisvalidatie en tests via de `verify`-commando's in `.agents/skills/oma-frontend/stack/stack.yaml` (of `.agents/skills/angular-developer/stack/stack.yaml` als die skill geïnstalleerd is); zonder dat bestand TypeScript-compilatie (`tsc --noEmit`) en frontendtests (`vitest`). Altijd: detectie van inline styles (`style={{`, alleen waarschuwing), gebruik van type `any` (faalt bij > 3) |
| `mobile` | Syntaxisvalidatie en tests via de `verify`-commando's in `.agents/skills/oma-mobile/stack/stack.yaml`; zonder dat bestand Flutter/Dart-analyse (`flutter analyze` of `dart analyze`) en Flutter-tests (`flutter test`) |
| `engineer` | De checks van `backend`, `frontend` en `mobile` voor elk domein dat de wijziging raakt: de domeinen waarvan de geplande taak de skills noemt (`oma-backend`, `oma-frontend`, `oma-mobile`), of zonder plan of zo’n naam de delen uit `oma stack detect` met gewijzigde bestanden. Elke check noemt zijn domein, en een domein zonder gewijzigd bestand vervalt |
| `qa` | Faalt als er voor de sessie geen QA-rapport (`.agents/results/result-qa-*.md`) is of als het geen oordeel noemt (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Voert Python- of frontendtests uit op basis van het gedetecteerde projecttype |
| `pm` | Valideert dat `.agents/results/plan-{sessionId}.json` bestaat en geldige JSON bevat |
| `refactor` | Waarschuwt wanneer een testbestand dat er al was, is gewijzigd of verwijderd |
| `db` | Faalt wanneer een nieuwe migratie van Alembic, Prisma Migrate, SQLx of sea-orm-migration geen weg terug en geen commentaar `irreversible: <reason>` heeft |
| `docs` | Faalt bij kapotte verwijzingen in de documenten die deze taak wijzigde, zoals `oma docs verify` ze vindt |
| `tf-infra` | `terraform fmt -check` op de gewijzigde bestanden en `terraform validate` op hun modules; overgeslagen als terraform of `terraform init` ontbreekt |
| `architecture` | Waarschuwt voor gewijzigde bestanden buiten `docs/decisions/` en `.agents/results/` |
| overige rollen | Alleen de gemeenschappelijke checks |
<!-- oma-docs:ignore-end -->

`stack.yaml` wordt uit de workspace gelezen, anders uit de projectroot. De commando's erin draaien in de map die dat `.agents/` bevat, of daaronder in `verify.cwd`, zoals een onderdeel van een monorepo.

De checks voor `engineer`, `refactor`, `db`, `docs`, `tf-infra` en `architecture` kijken naar wat die rol heeft gewijzigd sinds het plan is geschreven, commits inbegrepen, of zonder plan naar wat niet is gecommit. Bestanden in de scope van een andere taak blijven aan die taak.

**Uitvoerformaat:**
Elke controle meldt `PASS`, `FAIL`, `WARN` of `SKIP` met een detailbericht. Het totaalresultaat is alleen `ok: true` als geen enkele controle faalt.

**Voorbeelden:**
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

Stuur een vendor-hookevent door het enkele hookingangspunt van oma. Dit is de canonieke ABI die door de gegenereerde `oma-hook.sh`-wrapper van elke vendor wordt aangeroepen. Je kunt het ook rechtstreeks gebruiken om handlerketens geïsoleerd te debuggen of te testen.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Opties:**

| Vlag | Verplicht | Beschrijving |
|:-----|:---------|:-----------|
| `--vendor <v>` | Ja | Vendoridentiteit. Een van: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` of `qwen`. |
| `--event <e>` | Ja | Native hookeventnaam zoals geregistreerd in de vendorsettings (bijvoorbeeld `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Nee | Optionele toolnaam/matcher die vanuit de hookregistratie wordt doorgegeven (bijvoorbeeld `Bash`) |
| `--raw` | Nee | Drukt het resultaat van de handlers af als JSON. De in-process bridges gebruiken dit; `--vendor` accepteert dan ook `pi`, `opencode` en `kilo` |

**Stdin-/stdout-contract:**
- **stdin**: vendor-native JSON-payload (hetzelfde object dat de vendor aan hookprocessen doorgeeft).
- **stdout**: JSON in het vendordialect (of platte tekst voor kiro-prompts) wanneer een handler afgaat; leeg wanneer geen handler uitvoer produceert.
- **exitcode**: altijd `0` (fail-open — fouten worden naar stderr geschreven en de agent wordt nooit geblokkeerd).

**Gegevensstroom tijdens runtime:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Handlerketens geïsoleerd debuggen:**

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

Lege stdout betekent dat de keten voor dat event een no-op produceerde. Een eventnaam die niet in de routetabel van de vendor is geregistreerd (bijvoorbeeld `BeforeTool` voor `antigravity`), voert een lege keten uit en print niets. Een JSON-object op stdout is het vendordialect dat de agentsessie zou ontvangen.

**Notities over scope:**
- `statusLine`/hud-items worden niet via `oma hook run` gerouteerd (weergave op het hot path blijft via een direct `bun`-pad lopen).
- Als een projectinstallatie en een globale installatie hetzelfde event registreren, doet de globale niets in `oma hook run`; de projecthooks handelen het af.

Zie `apps/cli/commands/hook/command.ts` voor de routerimplementatie en `apps/cli/commands/hook/probe/` voor de compatibiliteitsmatrix per vendor.

**Voorbeelden:**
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

`oma hook script --vendor <v> --script <name>` voert één geïnstalleerde hookhandler uit via de memoryadapter van de CLI.

---

### hook probe

Controleer hookcompatibiliteit per vendor en print een dekkingsmatrix.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Opties:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--vendor <list>` | Kommagescheiden vendors om te controleren | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Uitvoerformaat: `text`, `md` of `json` | `text` |
| `--hooks-dir <dir>` | Overschrijf de map `.agents/hooks/core` | Automatisch gedetecteerd |

**Wat het controleert:** controleert per vendor of de core-hookscripts (`keyword-detector`, `persistent-mode` enzovoort) aanwezig zijn en of de variant-JSON events juist naar handlerketens mapt. Exitcode `1` als een vendor status `failed` meldt.

**Voorbeelden:**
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

Beheer API-sleutels en andere secrets in de OS-keychain (macOS Keychain, Linux Secret Service of Windows Credential Manager), met `@napi-rs/keyring` als backend. Waarden verschijnen nooit in shellgeschiedenis of omgevingsbestanden; alleen sleutelnamen worden bijgehouden in `~/.oma/state/vault-index.json`, zodat `oma vault list` ze kan opsommen zonder geheime waarden bloot te geven.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Subcommando's:**

| Subcommando | Beschrijving |
|:------------|:-----------|
| `store <name>` | Vraagt om een secretwaarde (verborgen invoer) en schrijft die onder `name` naar de OS-keychain. `--value <value>` accepteert de waarde inline voor niet-interactief gebruik (zichtbaar in shellgeschiedenis; gebruik bij voorkeur de prompt). |
| `get <name>` | Print de opgeslagen waarde zonder opmaak naar stdout zodat die in shells kan worden gebruikt: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Sluit af met code `2` als de sleutel niet bestaat. |
| `list` | Toont opgeslagen sleutelnamen met hun tijdstempels `createdAt`. Waarden worden nooit getoond. |
| `delete <name>` | Verwijdert het secret uit de keychain en de index. De oude schrijfwijze `vault rm` wordt geweigerd. |

**Regels voor sleutelnamen:** 1–64 tekens uit `[A-Za-z0-9._-]`. Voorbeelden: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Native afhankelijkheid:** de native module `@napi-rs/keyring` wordt lazy geladen; als dat mislukt (bijvoorbeeld headless Linux zonder `libsecret` of `gnome-keyring`), geeft het commando een expliciete fout met installatietip in plaats van stilzwijgend terug te vallen.

**Voorbeelden:**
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

Ruim verweesde subagentprocessen en tijdelijke bestanden op.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--dry-run` | Toon wat zou worden opgeschoond zonder wijzigingen aan te brengen |
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Wat het opschoont:**
- Verweesde `subagent-*.pid`-bestanden in de tijdelijke map van het OS (`os.tmpdir()`: meestal `/tmp` op Linux, `$TMPDIR` op macOS, `%TEMP%` op Windows).
- Verweesde `subagent-*.log`-bestanden in dezelfde map.

**Voorbeelden:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Zet `oma-code` klaar, het programma dat vragen van je agents over code beantwoordt, en controleer er een Dart-package mee.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Subcommando's:**

| Commando | Beschrijving |
|:--------|:-----------|
| `code install` | Haal de `oma-code` van deze OMA-versie op in `$OMA_HOME/tools/oma-code/` (standaard `~/.oma/tools/oma-code/`), gecontroleerd met de bijbehorende SHA-256. `oma install` en `oma update` doen hetzelfde. |
| `code check` | Analyseer een Dart-package met de Dart-SDK van het project, bijvoorbeeld in een Git-hook. `--project` is standaard `apps/mobile`; `--timeout` (standaard `60s`) geldt per vraag; `--staged` weigert invoer die afwijkt van de Git-index. |

Wat `oma-code` kan beantwoorden en voor welke talen: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Rangschikt de codebestanden die vaak veranderen en complex zijn: de eerste kandidaten voor een refactoring.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Argumenten:**

| Argument | Beschrijving | Standaard |
|:---------|:-----------|:--------|
| `path` | Map waarvan de bestanden worden gerangschikt | Huidige map |

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--limit <n>` | Aantal getoonde bestanden (standaard: `30`) |
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Wat het toont:** per bestand `changes` (commits van het afgelopen jaar), `complexity` (de cyclomatische complexiteit van alle functies samen) en `score` (het product van beide), de hoogste score eerst. Gemeten worden de 300 codebestanden die het vaakst zijn gewijzigd.

Vereist [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` of `pip install lizard`.

**Voorbeeld:**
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

Visualiseer de projectstructuur als afhankelijkheidsgraaf.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--focus <node-or-path>` | Selecteer alleen de verwijzingen die de node of het pad (transitief) nodig heeft |
| `--affected <paths...>` | Vind definities, workflows en controles die worden geraakt door wijzigingen in deze paden |
| `--json` | Geef uitvoer als JSON |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Wat het doet:** analyseert de projectstructuur en genereert een afhankelijkheidsgraaf die relaties tussen skills, agenten, workflows en gedeelde resources toont.

**Voorbeelden:**
```bash
oma visualize
oma visualize --json
```

### search

Mechanische zoekprimitieven voor fetch, metadata, RSS, media, code en trustscoring. De meeste subcommando's schrijven JSON naar stdout (mooi opgemaakt met `--pretty`); `rss google` print een URL.

```text
oma search <subcommand> ...
```

**Subcommando's:**

| Subcommando | Doel |
|:-----------|:--------|
| `fetch <url>` | Haal een URL op via een strategie-pipeline die automatisch opschaalt (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Haal op via de passende platform-API-handler (de eerste strategie die `fetch` probeert) |
| `api search <query>` | Zoek de trefwoorden uit over platforms die dit ondersteunen (`--platforms <list>`) |
| `meta <url>` | Haal OGP- / JSON-LD- / Schema.org-metadata op |
| `rss fetch <url>` | Ontdek en parse een RSS- / Atom-feed |
| `rss google <query>` | Bouw een Google News RSS-URL voor een query (`--locale`, standaard `en-US`) |
| `web <query>` | Zoek met de geselecteerde webprovider (`--provider`, `--limit`, `--timeout`) |
| `providers` | Toon geregistreerde providers zonder een netwerkverzoek te doen |
| `media <url>` | Haal mediametadata op via `yt-dlp` (1858 sites) |
| `archive <url>` | Haal op via AMP / archive.today / Wayback als fallback |
| `trust <domain>` | Bepaal het vertrouwensniveau en de score van een domein |
| `code <query>` | Zoek in code via `gh` (GitHub) of `glab` (GitLab) |
| `doctor` | Controleer afhankelijkheden (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Algemene opties voor URL-/query-subcommando's:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Time-out per strategie, bijvoorbeeld `15s` (niet geaccepteerd door `trust` of `code`) | `15s` (`30s` voor `media`) |
| `--locale <value>` | `Accept-Language`-header | `en-US,en;q=0.9` |
| `--pretty` | Maak JSON-uitvoer leesbaar op | `false` |

**Extra opties voor `fetch`:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--only <strategies>` | Kommagescheiden strategieën om uit te voeren (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Kommagescheiden strategieën om over te slaan |
| `--include-archive` | Voeg de archiefstrategie toe als laatste fallback |

**Extra opties voor `media`:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--subs` | Schrijf ondertitels |
| `--sub-lang <list>` | Ondertitelingstalen, kommagescheiden (standaard: `en`) |
| `--format <spec>` | yt-dlp-formaatspecificatie |

**Extra opties voor `code`:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Host | `github` |
| `--language <lang>` | Taalfilter | |
| `--repo <owner/repo>` | Beperk tot een repository | |
| `--limit <n>` | Maximaal aantal resultaten | `20` |

**Exitcodes:** `0` ok, `1` error, `2` blocked, `3` not-found, `4` invalid-input, `5` auth-required, `6` timeout.

**Voorbeelden:**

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

Het register biedt ook deze expliciete ontdekkingshelpers:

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

`search` geeft ook zonder `--json` JSON uit (behalve `rss google`, dat een URL print). `--pretty` verandert alleen de presentatie en niet het resultschema. `search web` accepteert `--provider`, `--limit`, `--timeout`, `--json` en `--pretty`. Als een strategie is geblokkeerd of een afhankelijkheid ontbreekt, gebruik dan de bovenstaande exitcodetabel en voer `oma search doctor` opnieuw uit voordat je strategieën wijzigt.

### image

AI-afbeeldingen genereren met de vendor waarbij je bent aangemeld, of met meerdere om ze te vergelijken.

```text
oma image <subcommand> ...
```

**Subcommando's:**

| Subcommando | Doel |
|:-----------|:--------|
| `generate <prompt...>` | Genereer afbeeldingen via `codex` (je ChatGPT-plan), `antigravity` (`agy`-CLI, gratis met aanmelding bij Gemini Code Assist) of `pollinations` (API-sleutel, betaald uit het pollen-tegoed) |
| `edit <picture> <change...>` | Eén ding in een afbeelding veranderen met `codex` of `antigravity`; het origineel blijft zoals het is |
| `doctor` | Toon per vendor of die klaarstaat, wat die kan en wat een afbeelding kost |
| `vendor list` | Toon geregistreerde vendors en ondersteunde modellen |

**Opties voor `image generate`:**

| Vlag | Beschrijving | Standaard |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (eerste beschikbare vendor) \| `codex` \| `antigravity` \| `pollinations` \| `all` (vergelijken) | `image.default_vendor`, anders `auto` |
| `--size <size>` | Elke `WxH` met randen deelbaar door 16, 16–3840 en beeldverhouding 1:3–3:1; `auto` is ook toegestaan. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Aantal afbeeldingen (1..5) | `1` |
| `--output-dir <path>` | Uitvoermap | `.agents/results/images/{timestamp}-{shortid}/` (achtervoegsel `-compare` bij `--vendor all`) |
| `--allow-external-output` | Sta uitvoerpaden buiten `$PWD` toe | `false` |
| `--model <name>` | Model van de vendor `pollinations`; `codex` en `antigravity` kiezen hun model zelf. | `flux` |
| `--timeout <duration>` | Time-out per afbeelding | `180s` |
| `-r, --reference <path>` | Referentieafbeelding(en); herhaalbaar of kommagescheiden. `codex` neemt er hoogstens 5, `antigravity` hoogstens 3, `pollinations` geen. Elke afbeelding ≤5MB PNG/JPEG/GIF/WebP (magic bytes gevalideerd). | |
| `-y, --yes` | Sla kostenbevestiging over | `false` |
| `--no-prompt-in-manifest` | Sla de SHA256 van de prompt op in plaats van de ruwe tekst | `false` |
| `--dry-run` | Print plan en kostenraming; voer niets uit | `false` |
| `--output <format>` | CLI-uitvoerformaat: `text` \| `json` | `text` |

Elke run schrijft naast de gegenereerde afbeeldingen een `manifest.json` met vendor, model, prompt (of hash), grootte, kwaliteit en kosten. Er wordt er geen vervangen: in een map die er al een heeft, schrijft hij `manifest-2.json`, `manifest-3.json`, enzovoort, en toont hij het pad.

**Opties van `image edit`:** `--vendor auto|codex|antigravity` (`auto` neemt `codex`, daarna `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` en `--output`, zoals bij `generate`. Het resultaat wordt opgeslagen als `<name>-edit.<ext>` zonder een bestand te vervangen; `pollinations` en `--vendor all` worden met exitcode 4 geweigerd. De vendor tekent de hele afbeelding opnieuw en kiest grootte en formaat; zie [Een afbeelding aanpassen](../guide/image-generation.md#editing-a-picture).

**Voorbeelden:**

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

# Eén ding in een afbeelding veranderen; cup.png blijft, out/cup-edit.png is nieuw
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Plan, schrijf en render korte uitleg- en demovideo's. `generate` maakt de brief, het script, de renderspecificatie en het runmanifest; voor een echte MP4 zijn eerst een compositie en werkende compositor nodig.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` accepteert `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` en `--capture-stop duration:<seconds>|selector:<css>`. Een demo gebruikt een opname die je aanlevert met `--capture`; `--source file` is de standaard, en `--source web --url <url>` voegt alleen de URL als context toe (de CLI opent geen browser en neemt er geen op). `--polish` leidt de opname door de `Demo`-compositie, waar persoonsgegevens worden gemaskeerd; zonder die optie is de uitvoer-MP4 de ruwe, ongemaskeerde opname. `--visual stock` selecteert de provider Pexels wanneer de sleutel is ingesteld, en voor een slide-visual moet `visual.ref` in het script naar een bestaande deckmap verwijzen. `--output-dir` kiest de runroot, `--allow-external-output` staat een pad buiten `$PWD` toe, `--max-usd` stelt een kostenplafond in, `-y, --yes` slaat de kostenbevestiging over, `--seed` stabiliseert planningsinvoer, `--timeout` begrenst elke aanroep van een visual- of muziekprovider, `--script` injecteert een door de agent geschreven `script.json` en `--no-brief-in-manifest` slaat een briefhash op in plaats van de tekst. `--dry-run` stopt na de planning. `--output text|json` bepaalt de CLI-envelop. `--force` maakt elke afbeelding opnieuw; zonder deze vlag blijven afbeeldingen van een eerdere run behouden als er niets aan de vraag is veranderd.

`doctor` controleert de gecachete HyperFrames/MPT-toolchain en accepteert `--install`, `--upgrade`, `--install-mpt` en `--install-strudel`. `provider list` rapporteert providerbeschikbaarheid en sleutelstatus. `compose` zet de runcompositie op of vernieuwt die en rapporteert het authoringcontract; `render` voert lint uit, rendert en controleert de uitvoer. Ontbrekende compositor-, compositie- of toolchaindependency's zijn fouten. Het alleen voor tests bedoelde pad `OMA_VIDEO_MOCK=1` is de enige placeholdermodus; een normale run vervangt een MP4 nooit door een tekst- of klein bestand.

Geslaagde JSON-uitvoer bevat `runDir`, `manifestPath`, `scriptPath` en `renderSpecPath`; het manifest legt geselecteerde providers, invoer en gegenereerde assets vast. Schrijf na `compose` de gegenereerde compositie volgens `AUTHORING.md` en voer daarna `render` opnieuw uit. Als een providersleutel niet beschikbaar is, voer `oma video doctor` uit; als een demo-run stopt met opname-instructies, lever de opname aan met `--capture`; als renderen mislukt, herstel eerst de compositiediagnostiek.

### voice

Zet tekst om in een WAV-bestand, of een audiobestand in een transcript, met de lokale Voicebox-app of een VoiceStudio-backend (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` accepteert `--profile`, `--output-file`, `--language`, `--engine`, `--force` en `--no-manifest`. Zonder `--profile` geldt `voice.asset_profile`; `--language` en `--engine` werken alleen met Voicebox, en er wordt niets afgespeeld. `transcribe` accepteert `--output-file`, `--language`, `--model` en `--force`. Zonder `--output-file` komt het resultaat in een nieuwe map onder `.agents/results/voice/`. Beide schrijven een `manifest.json` en laten een bestaand bestand staan zolang `--force` ontbreekt. Voicebox weigert als een model ontbreekt; VoiceStudio kan de gewichten van een spraakengine bij het eerste gebruik downloaden.

### star

Geef oh-my-agent een GitHub-star.

```text
oma star
```

Geen opties. Vereist een geïnstalleerde en geauthenticeerde `gh`-CLI. Geeft de repository `first-fluke/oh-my-agent` een star.

**Voorbeeld:**
```bash
oma star
```

### describe

Beschrijf CLI-commando's als JSON voor runtime-introspectie.

```text
oma describe [command-path]
```

**Argumenten:**

| Argument | Verplicht | Beschrijving |
|:---------|:---------|:-----------|
| `command-path` | Nee | Het te beschrijven commando. Zonder waarde wordt het hoofdprogramma beschreven. |

**Wat het doet:** geeft een JSON-object met de naam, beschrijving, argumenten, opties en subcommando's van het commando. AI-agents gebruiken dit om de beschikbare CLI-mogelijkheden te begrijpen. Paden gebruiken spaties, bijvoorbeeld `skill eval`; vormen met een dubbele punt en andere verwijderde schrijfwijzen geven `Unknown command` terug. `--json` wordt geaccepteerd en verandert niets, omdat het antwoord altijd JSON is.

**Voorbeelden:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Onderzoeks- en artefactcommando's

Deze families zijn nuttig wanneer de uitvoer een onderzoeksartefact, presentatie of rapport is. Ze zijn hier bewust kort gehouden; de gekoppelde gidsen leggen workflow en herstelkeuzes uit.

### intel suggest

Stel productwerk voor op basis van markt- en repositorysignalen:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` levert de volledige configuratie. Voor eenmalige runs selecteren `--topic`, `--target`, `--repos`, `--since` en `--last-commits` de invoer. `--output-dir` bepaalt lokale rapporten en `--fixture` levert een lokaal JSON-fixture voor deterministische review. `--create-issue` maakt voor geaccepteerde kandidaten een issue aan in GitHub en vereist een geconfigureerd doel plus bevestiging; combineer dit met `--base-repo <owner/name>` om de repository te kiezen en gebruik `--yes` alleen in een al goedgekeurde automatiseringscontext. `--dry-run` en `--json` zijn veilige inspectiepaden.

### market

De marketfamilie delegeert naar de opgeloste upstream-engine `last30days`. Begin met de gate en resolver:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` geeft exitcode 2 terug met een herformulering voor keyword traps of te brede onderwerpen; `--force` omzeilt die gate alleen wanneer de gebruiker expliciet wil doorgaan. `market resolve` accepteert `--refresh` en `--offline`, en `market update` installeert de versie van last30days die OMA heeft beoordeeld, of brengt een geïnstalleerde engine naar die versie. Het vraagt eerst toestemming; zonder terminal, of met `--json`, installeert het niets zonder `--yes`. `market run` geeft de resterende argumenten door aan de opgeloste Python-engine en voegt `--save-dir` uit `market.save_dir` toe wanneer een onderwerp is opgegeven. Lees [Marktonderzoek](../guide/market-research.md) voordat je upstreamvlaggen kiest; de `--help`-uitvoer hoort bij de beheerde engine en verandert per release.

### docs

Gebruik de docs-familie om documentatiedrift te inspecteren. De commando's zijn rapportgericht; `sync` geeft kandidaten aan de host-agent en bewerkt zelf geen bestanden.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` controleert lokale verwijzingen en genereert `docs/generated/doc-refs.json` opnieuw; `--urls-sync` wacht op de optionele `lychee`-URL-pass. `sync` gebruikt standaard eerst gestagede wijzigingen en daarna `HEAD~1..HEAD`, en geeft kandidaten `{doc, changedFiles, matchedRefs}` uit. `i18n` rapporteert structurele drift tussen brondocumenten en vertalingen, terwijl `lint` stijlproblemen in vertaalde documenten meldt (`cjk-em-dash`, `wrong-language`, `broken-bold`). Beide lezen `web/docs` en de Docusaurus-mappen in `web/i18n`; andere plaatsen geef je op met [`docs.i18n` in `oma-config.yaml`](../guide/configuration-reference.md). Een controle die geen document vindt, eindigt met een fout. Geen van deze subcommando's bewerkt docs automatisch.

### slide

`oma slide` werkt op een werkmap met HTML-slidefragmenten van 1920×1080. Een minimaal werkpad is:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

De kwaliteitsgate rapporteert bevindingen over overflow, overlap en lettergrootte. Gebruik `--slide <file>` voor controle van één slide en `--report-file <path>` met JSON-uitvoer. Exporteer pas na validatie:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

PPTX-export is experimenteel: de tekst staat in tekstvakken boven een afbeelding van elke dia, en met `--pictures-only` blijft alle tekst in de afbeeldingen. `slide import pptx <file>`, `slide asset fetch-video <url>` en `slide style list|preview|get <slug>` dekken invoerassets en stijldiscovery. Gebruik [oma-slide](../guide/content-and-research.md#slides-and-presentations) voor schrijfkeuzes en de beperkingen van het vaste podium.

### scholar

Zoek papers en werkmetadata en valideer sidecars voordat je ze deelt:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` kan OpenAlex-resultaten beperken met `--year-min` en Semantic Scholar toevoegen met `--always-fallback`. `get --section` accepteert `statements`, `evidence`, `relations`, `artifacts` of `citation`. `lint --lenient` verlaagt loshangende kruisrecordverwijzingen naar waarschuwingen; `--fail-on-warning` laat waarschuwingen in CI als fout gelden. De CLI zoekt tegelijk in Knows en OpenAlex, gebruikt Semantic Scholar wanneer OpenAlex niets vindt en toont een paper met dezelfde titel maar één keer; sidecars worden niet upstream ingediend. `cite` drukt voor een DOI of `arXiv:<id>` een BibTeX-, APA- of IEEE-referentie (`--style`) af uit het record van de DOI-registratie; een veld dat daar ontbreekt, wordt weggelaten.

### explain

`/explain` is de schrijfworkflow. De CLI rendert het concept dat de workflow schrijft en valideert het resultaat:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` zet een Markdown-concept (een bestand, of stdin met `-`) om in één zelfstandige HTML-pagina op `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; met `--output-file` kies je een ander pad. Het concept bevat alleen inhoud: één paneel per `## `-kop, met daarin componentblokken (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). De renderer berekent de diagramindeling, verdeelt de panelen over rijen en past het thema toe (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` bepaalt de tekstcontrole; bij `strict` mislukt het renderen al bij één waarschuwing. `components [name]` toont de syntaxis van een component. `patch` vervangt één paneel op basis van het concept dat in de pagina is ingesloten. `render --template sheet|doc` kiest tussen een raster van panelen en één kolom met inhoudsopgave. `lint` controleert alleen de tekst van een concept, zonder te renderen.

Geef een bestand of `--input-dir` op, niet beide. Validatie controleert het contract voor zelfstandig HTML en rapporteert machineleesbare fouten; de nauwkeurigheid van de uitleg wordt niet beoordeeld. Zie [Code-uitlegger](../guide/code-explainer.md).

## Inspectie van state, modellen en memory

De volgende families geven toegang tot persistente workflowstatus en model-/providerdiagnostiek. Geef bij opschoonachtige acties de voorkeur aan `--dry-run` en gebruik `--json` wanneer een ander programma het resultaat verwerkt.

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

`state verify --workflow <name>` noemt de beslissingen die een run van `work`, `ultrawork` of `oma-mode` had moeten vastleggen en niet heeft vastgelegd; de run-receipts laten zien welke nodig waren. Met `--checkpoint` en `--instance` controleert het commando één beslissing van een willekeurige workflow; toon de checkpoints van een workflow met `state decisions list <workflow>`. `state summary [session-id]` exporteert een sessiesamenvatting naar de coördinatieopslag.

`state emit` legt één [L1](../getting-started/glossary.md#l1-and-l2-memory)-event vast met expliciete categorie- en sessiemetadata. Een beslissing die een workflow vereist, wordt zonder `instanceId` geweigerd; dat veld zegt waarover de beslissing gaat. `state migrate` verplaatst legacy-sessies naar het geselecteerde profiel. `state repair` herstelt ongeldige statusbestanden. `state decisions list` en `state inject-log list|get` inspecteren verplichte beslissingen en injectie-auditregels. `state trajectory` koppelt de L1-events van een sessie aan de transcripten van de vendorsessies waarin die draaide. Het resultaat is één overzicht, beurt voor beurt, van prompts, modelantwoorden, toolaanroepen, duur en tokengebruik; `--open` toont het in het webdashboard op `/trajectory`. Transcripten worden gelezen uit de sessieopslag van elke vendor: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness en Cursor. `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` en `DSH_HOME` worden gerespecteerd. Kiro legt alleen bij prompts een tijdstip vast, en Cursor legt geen tijdstippen of toolresultaten vast; een Cursor-transcript wordt daarom volledig getoond in plaats van afgebakend tot de sessie. Een vendor zonder leesbaar transcript verschijnt alleen met zijn L1-events. `state activate`, `state archive` en `state purge` zijn expliciete acties; de oude booleaanse actievlaggen worden geweigerd. Archiveer of purge pas na controle van een dry-run, omdat deze commando's de lokale status wijzigen.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` vergelijkt het register met actuele vendorlijsten en kan nieuwe kandidaten testen. `model probe` test één slug tegen de CLI van de vendor. `model propose` geeft een `oma-config`-patch met `models:` uit; gebruik `--write` alleen wanneer je configuratie wilt wijzigen. Beschikbaarheid en quota van een vendor kunnen probes laten mislukken, ook wanneer een registervermelding geldig is.

### agent evidence commands

Native agentruns gebruiken een op bewijs gebaseerde reeks:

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

- `agent context`: laadt door de graaf geselecteerde context voor de rol.
- `agent begin`: start een run, print een gegenereerd run-ID en `claimPath` en waarschuwt wanneer er in deze checkout geen plan voor de sessie is.
- `agent verify`: voert de vastgezette controles uit (`--required`), beperkt ze met `--affected` of voert het commando na `--` uit. Stdout print alleen de JSON-receipts; controle-uitvoer gaat naar stderr.
- `agent finish`: legt de claim vast en voert vóór de beslissing ontbrekende of verouderde controles uit. Een bestand dat vóór `begin` is geschreven of het `claimPath` van een andere run wordt geweigerd, waarbij de run open blijft.
- `agent resume`: classificeert met `--dry-run` elke taak als `reused`, `ready` (met `due`: `recheck` of `agent`), `running` of `blocked`. Met `--no-agents` voert het verschuldigde hercontroles uit en beslist zonder agents te starten. `--rerun-failed` voert ook mislukte controles opnieuw uit, ook al is er geen bestand gewijzigd. `--max-attempts <n>` (standaard `3`) begrenst de door het plan toegestane herpogingen door agents.
- `agent restore <run-id> [files...]`: zet geleverde bestanden byte voor byte terug vanuit de bij `finish` bewaarde kopie, en bewaart een kopie van wat wordt vervangen. `--dry-run` print JSON op stdout en het diff op stderr zonder te schrijven. Een bestand waarvan de huidige inhoud door een andere geaccepteerde claim wordt vereist, blijft ongemoeid tenzij je het expliciet noemt.

Geef `--no-recheck` mee aan `agent finish`, `agent resume` of `agent spawn` om automatische controles over te slaan. Anders draaien ze met de rechten van de aanroeper: buiten de sandbox van de agent voor `spawn`, en erbinnen wanneer een native agent zelf `finish` aanroept. `agent verify`, `agent finish`, `agent restore` en `agent resume` accepteren `--project-root <path>` om een ander project aan te spreken.

Zie [Agentresultaten en hervatten](../guide/agent-results-and-resume.md) voor de vorm van plan en claim. Deze commando's zijn voor het OMA-uitvoeringscontract; voor gewoon gebruikerswerk kun je `agent spawn` of `agent review` gebruiken.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` accepteert `all` (standaard), `sessions` of `serena`. `--max-age <duration>` heeft een eenheid nodig, bijvoorbeeld `50d`; `0` schakelt opschonen op basis van leeftijd uit. Bij het opschonen van sessies verwijdert `memory gc` ook kopieën van geleverde bestanden en werkboom-snapshots die alleen door runs van verwijderde sessies worden genoemd (`prunedRunFiles` in de JSON); de runrecords zelf blijven behouden.

`memory keys` configureert Honcho-verbinding of embeddingcredentials; `--dry-run` toont bestemmingen zonder sleutels te lezen of schrijven. `memory setup` bereidt een AgentMemory-endpoint voor en kan dit optioneel `--install`eren of `--start`en. `memory daemon` en `memory service` beheren lokale processen of OS-service-integratie. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` en `memory gc` zijn onderhoudsacties; inspecteer hun JSON- of dry-run-uitvoer voordat je ze toepast. Een back-up kopieert `~/.agentmemory` en, als AgentMemory zijn opslag in een andere map bewaart, ook die map als `data-dir/`.

[Werk overdragen tussen apparaten](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) staat standaard uit. Bewaar de toegangsgegevens van elk apparaat buiten de repository. Met `oma memory hub scope --namespace <id>` bekijk je vooraf de koppeling met de huidige checkout, de exacte branch en eventueel `OMA_HANDOFF_WORK`. Start `oma memory hub serve` op de gatewayhost achter een privé-HTTPS-proxy in het tailnet. De gateway luistert alleen op de loopbackinterface. Voer `oma memory hub sync` uit voordat je de CLI van een andere leverancier opent om opgeschoonde samenvattingen uit te wisselen en ze als naslag in de lokale cache op te slaan.

## Skillbeheer

### Een skillcommando kiezen {#choosing-a-skill-command}

Begin met de offline commando's. Commando's die als **live** zijn gemarkeerd, roepen modellen aan via je geconfigureerde vendor-CLI's, wat quota of geld kost; de meeste printen een kostenpreview en vragen om bevestiging, tenzij je `--yes` meegeeft.

| Doel | Commando | Modelaanroepen | Schrijft | Voorwaarde |
|:-----|:--------|:------------|:-------|:-------------|
| Overlap tussen skillbeschrijvingen controleren | `oma skill audit` | Geen | Niets | Geïnstalleerde skills |
| SKILL.md-authoring linten | `oma skill lint [--skill <id>]` | Geen | Niets | Geïnstalleerde skills |
| Vastgelegde utilityverdicten opnieuw afspelen | `oma skill eval --skill <id>` (mock, de standaard) | Geen | Niets | Taakfixtures in `.agents/eval/<id>/` met vastgelegde `_rollouts/`; minstens 5 scorebare taken voor een beslissing |
| Skillutility meten | `oma skill eval --skill <id> --live [--record]` | **Live**: een baseline- en een treatment-arm per taak (herhaald met `--trials`), plus judge-aanroepen | `_rollouts/` alleen met `--record` | Taakfixtures |

Zie [Probleemoplossing](../guide/troubleshooting.md) voor resultaten als "no coverage" of "insufficient".

### skill audit {#skills-audit}

Controleer geïnstalleerde skills op overlappende beschrijvingen, black-hole-generalisme en routingverval door bibliotheekgrootte.

```text
oma skill audit [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--json` | Geef uitvoer als JSON voor CI/CD |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Wat het controleert:**
- **Paargewijze beschrijvingsovereenkomst**: TF-IDF-cosinusovereenkomst tussen elk paar geïnstalleerde skills. Waarschuwt vanaf ≥ 60% en faalt vanaf ≥ 75%.
- **Black-hole-detectie**: markeert elke skill waarvan de gemiddelde overeenkomst met alle andere een positieve uitschieter is (≥ gemiddelde + 1,5 × standaardafwijking), wat wijst op een te algemene beschrijving die routing kan kapen.
- **Verval door bibliotheekgrootte**: waarschuwt wanneer meer dan 60 skills zijn geïnstalleerd (routingnauwkeurigheid neemt logaritmisch af naarmate de bibliotheek groeit).
- **Focuscontrole**: waarschuwt wanneer een skill uitgroeit tot een bundel — meer dan 20 referencedocs (`.md`-bestanden naast `SKILL.md`, vendortrees uitgesloten) of een `SKILL.md`-body van meer dan 25.000 tekens. Gerichte skills presteren beter dan bundels (SkillsBench, arXiv:2602.12670); splitsen is de oplossing, verwijderen niet.

**Exitcodes:** `0` alle bevindingen in de waarschuwingszone of geen bevindingen; `1` minstens één paar in de foutzone.

**Voorbeelden:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Detecteer schrijfproblemen per skill: kwaliteitsgebreken binnen één `SKILL.md`, in tegenstelling tot `skill audit`, dat relaties *tussen* skills controleert. Gebaseerd op de skill-smell-taxonomie van arXiv:2607.01456 (meer dan 99% van de SKILL.md-bestanden uit het wild bevat minstens één smell).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--skill <id>` | Lint één skill |
| `--json` | Geef uitvoer als JSON voor CI/CD |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Smells:**

| Smell | Ernst | Betekenis |
|:------|:---------|:--------|
| `missing-name` | fail | frontmatter `name` ontbreekt of is leeg |
| `missing-description` | fail | frontmatter `description` ontbreekt of is leeg — routing is ervan afhankelijk |
| `weak-description` | warn | beschrijving korter dan 40 tekens — te dun als basis voor routing |
| `body-too-long` | warn | SKILL.md-body langer dan 500 regels — verplaats details naar `resources/` achter progressive disclosure |
| `template-placeholder` | warn | achtergebleven tekst `{Placeholder}` buiten codespans |
| `broken-reference` | fail | verwijst naar een niet-bestaand bestand in `resources/`, `config/`, `scripts/` of `assets/` |
| `verbose-description` | warn | beschrijving langer dan 350 tekens — houd routingtriggers en uitsluitingen erin en verplaats operationele details naar referenties |
| `malformed-frontmatter` | fail | SKILL.md begint niet met een geldige YAML-frontmattermapping |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | de met `--skill` geselecteerde skill is geen map, heeft geen SKILL.md of kan niet worden gelezen |

**Exitcodes:** `0` geen smells met ernst fail; `1` minstens één fail-smell.

**Voorbeelden:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Meet de bruikbaarheid per skill: verbetert het laden van een skill de resultaten op achtergehouden taken? Dit is de *utility*-tegenhanger van `skill audit` (die overlap tussen beschrijvingsgrenzen meet). Waar `audit` vraagt "zijn twee skills redundant?", vraagt `eval` "helpt deze skill?"

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Opties:**

| Vlag | Beschrijving |
|:-----|:-----------|
| `--skill <id>` | Te evalueren skill of workflow (eenvoudige naam, zonder padscheidingstekens). Standaard `_all`. |
| `--mock` | Speel vastgelegde rollouts uit `_rollouts/` opnieuw af (standaard; deterministisch, zonder LLM-dispatch). Veilig voor CI. |
| `--live` | Live agent-dispatch — voert per taak twee armen (baseline en treatment) uit via interne dispatch. Print een kostenpreview en vraagt om bevestiging, tenzij `--yes`. |
| `--against <path>` | Voer ook een andere `SKILL.md` uit, of een map met zo’n bestand, en vergelijk de teksten. Vereist `--live` en `--skill`. |
| `--record` | Schrijf vastgelegde live-rollouts (inclusief judgeverdicten) naar `_rollouts/` voor later afspelen met `--mock`. Alleen zinvol met `--live`. |
| `--yes` | Sla de bevestigingsvraag voor de kostenpreview over. Alleen zinvol met `--live`. |
| `--task-dir <path>` | Overschrijf de map met taakfixtures (moet binnen de workspaceroot liggen). Standaard: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Beperk het aantal geëvalueerde taken (toegepast in deterministische sorteervolgorde). |
| `--trials <n>` | Herhaal elke arm n keer in afwisselende volgorde (1–10; alleen met `--live`). |
| `--neg-transfer` | Neem ook buurtaken uit hetzelfde domein mee om negatieve transfer te detecteren (standaard uit). |
| `--routing` | Meet activatie: welke geïnstalleerde skill het model voor elke taak zou laden (`--live` meet; mock speelt de opname opnieuw af). |
| `--require-coverage` | Sluit af met een niet-nulcode wanneer minder dan 5 taken zijn gevonden (voorkomt stilgroen in CI). |
| `--json` | Geef uitvoer als JSON voor CI/CD |
| `--output <format>` | Uitvoerformaat (`text` of `json`) |

**Werking:**

Voor elke taakfixture in `.agents/eval/<skill>/`:
1. **Baseline-arm** — de taakprompt wordt verstuurd zonder de skill te laden.
2. **Treatment-arm** — `SKILL.md` wordt voor de prompt geplaatst en daarna verstuurd. De bestanden van de skill staan in een map die de prompt noemt.
3. Elke arm wordt door zijn checker gescoord (standaard judge; assert of regex voor deterministische opt-ins; command voor taken die een project wijzigen).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Beslissingen:**

| Beslissing | Voorwaarde |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` met minstens 2 proeven en een 95%-interval boven nul |
| `warn` | `utilityLift > 0%`, maar niet genoeg voor een `pass` |
| `fail` | `utilityLift ≤ 0%` (exitcode 1) |
| `insufficient` | Minder dan 5 scorebare taken (exitcode 1 alleen met `--require-coverage`) |

**Aanbevolen modus:** gebruik `--live` met judgecheckers om de werkelijke skillutility te meten. Gebruik `--mock` om vastgelegde judgeverdicten offline opnieuw af te spelen of deterministische `assert`/`regex`-contractcontroles uit te voeren.

**Modusselectie:** alleen de vlaggen bepalen de modus. Een run is alleen live wanneer `--live` wordt meegegeven; mock-replay is de standaard. Geen enkele omgevingsvariabele overschrijft dit, dus houd `--live` uit CI-commando's.

**Exitcodes:** `0` pass of warn; `1` fail of onvoldoende dekking met `--require-coverage`.

**Voorbeelden:**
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

Zie de [gids voor Skill Utility Eval](../guide/skill-eval.md) voor het fixtureformaat van `.agents/eval/` en de checkertypen.

---

### help

Toon helpinformatie.

```text
oma help
```

Toont de volledige helptekst met alle beschikbare commando's.

### version

Toon het versienummer.

```text
oma version
```

Geeft de huidige CLI-versie terug en sluit af.

---

## Probleemoplossing

| Symptoom | Oorzaak | Oplossing |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Een korte alias (`viz`, `s`, `img`), een schrijfwijze met dubbele punt (`agent:spawn`, `memory:init`) of een meervoudsvorm `skills audit` / `lint` / `eval` | Gebruik het canonieke pad uit [Aliassen en verwijderde schrijfwijzen](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Een hernoemd subcommando, zoals `vault rm`, `search api <url>` of `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (ook `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | De optie is hernoemd | Gebruik de schrijfwijze die de melding print: `--project-root`, `--session-id`, `--timeout`, `--expires-after` of `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Een duuroptie zoals `--expires-after` of `--max-age` kreeg een kaal getal | Voeg een eenheid toe, bijvoorbeeld `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | De waarde van `--every` is geen zuivere cronstap | Bekijk de preview met `--dry-run` en voeg daarna `--accept-rounded` toe of gebruik `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` is uitgevoerd zonder contract | Voeg `--gate`, `--budget-minutes`, `--end` of `--description` toe |

Zie de [gids voor probleemoplossing](../guide/troubleshooting.md) voor problemen met installatie, vendors, hooks en schedules.

---

## Omgevingsvariabelen

| Variabele | Beschrijving | Gebruikt door |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Stel in op `json` om JSON de standaarduitvoer te maken; een expliciete `--output text` heeft voorrang | Commando's die de gedeelde opties `--json` / `--output` gebruiken |
| `MEMORIES_DIR` | Overschrijf het pad naar de memorymap | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Verlaag het budget van 25 seconden voor de stop gate dat met `oma goal set --gate` is ingesteld | Stop-hook van de persistente modus |

`oma skill eval` heeft geen omgevingsoverschrijving voor de modus; alleen `--live` maakt een run live.

---

## Aliassen en verwijderde schrijfwijzen {#aliases}

`oma` is de enige alias: het is de korte binaire naam voor `oh-my-agent`, en beide worden met het pakket geïnstalleerd.

Oudere schrijfwijzen worden geweigerd met `Unknown command`, `Unexpected argument` of `Removed option`. Gebruik de canonieke vorm:

| Oude schrijfwijze | Gebruik |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Vormen met dubbele punt zoals `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Geen vervanging: het lezen van de Gemini CLI-geschiedenis is verwijderd; Antigravity heeft een eigen lezer (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Stel de URL rechtstreeks in de MCP-client in |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) of `--max-age <duration>` (`memory gc`) |

Wat oudere versies in schedulers, MCP-bestanden en Git-hooks hebben geschreven, blijft werken: `schedule:run`, `bridge`, `serena check`, `serena reap` en `serena daemon:gc` worden nog herkend.
