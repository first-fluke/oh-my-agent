---
title: Installatie
description: Installeer oh-my-agent, kies skills en providers, bekijk de gegenereerde projectbestanden, configureer model- en runtime-defaults en controleer de setup met oma doctor.
---

# Installatie

Begin voor één taak met [een enkele skill](./choose-setup.md#load-one-skill). Gebruik voor projecthooks en teamworkflows de runtime-installatie hieronder. De [setupgids](./choose-setup.md) maakt onderscheid tussen het laden van instructies, skillpresets en de Claude Code Marketplace-installatie.

Gebruik voor Grok Bot de [installatiepagina voor Grok Bot](/grok-bot/). De native link **Add to Grok Bot** vereist een goedgekeurde Cursor Marketplace-vermelding; deze is niet beschikbaar zolang registratie in behandeling is. De afzonderlijke [handmatige installatiegids](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md) legt `oma install --target grok-bot` uit voor de Bot-computer. De runtime-integratie van Grok Build hieronder is een ander installatiedoel.

## Installeren met een AI-agent

Plak dit in je coding-agent:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

De [installatiegids voor agenten](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) behandelt CLI-voorbereiding, niet-interactieve projectsetup en verificatie met `oma doctor`.

## Vereisten {#prerequisites}

- **Een AI-aangedreven IDE of CLI**: minstens één ondersteunde host, zoals Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot of Hermes
- **bun**: JavaScript-runtime en pakketbeheerder (wordt automatisch door het installatiescript geïnstalleerd als deze ontbreekt)
- **uv**: Python-pakketbeheerder (het bootstrap-script biedt installatie aan als deze ontbreekt)
- **Code-intelligenceprovider**: `oma-code` is de standaardprovider. De installer haalt `oma-code` op; als dat mislukt, gaat hij met een waarschuwing verder en probeert `oma code install` het opnieuw. Bij een geselecteerde Gortex registreren `oma install` en `oma update` in projectmodus het project bij de Gortex-daemon (`gortex track`) wanneer het nog niet wordt getrackt, en voegen ze de door OMA gegenereerde mappen via de Gortex-CLI toe aan de uitsluitlijst van dat project; er wordt niets in de projectmap geschreven. Gortex zelf moet apart worden geïnstalleerd.
- Als je Serena kiest, installeer het dan apart en zorg dat `serena` in het `PATH` van de MCP-host staat. Selecteer Serena met `oma install --code-intelligence serena`. OMA registreert Serena via stdio zonder `oma-code` te downloaden of een achtergrondservice te starten.

De installer groepeert integraties op basis van capability. Hook-vendors zijn Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro en Qwen; OpenCode en pi gebruiken extension bridges; Hermes krijgt skill-links; en ZCode krijgt MCP-servers. Je kunt meer dan één vendor selecteren, maar voor je eerste taak heb je alleen de host nodig die je wilt gebruiken.

---

## Methode 1: installatie met één regel {#method-1-one-liner-install}

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

Beide bootstrap-scripts werken hetzelfde:
1. Detecteert je platform (macOS, Linux of Windows)
2. Controleert op bun en uv en installeert ze als ze ontbreken
3. Installeert het `oma`-commando globaal met `bun install --global oh-my-agent`, tenzij `oma` al in je PATH staat (hooks en workflows roepen het aan)
4. Start de interactieve installer met selectie van preset en provider
5. Maakt `.agents/` aan met de door jou geselecteerde skills en configuratie
6. Stelt runtime-integratielagen in (hooks, symlinks en instellingen voor gedetecteerde vendors)
7. Configureert code-intelligence- en memory-MCP-servers

De bootstrap gaat door na fouten met optionele dependencies en geeft vervolgcommando's. AgentMemory is de standaardprovider voor semantisch geheugen. Als de installatie, het opstarten of de health check van AgentMemory mislukt, geven `oma install` en `oma update` een waarschuwing en worden ze toch voltooid; voer `oma memory status` en `oma memory setup --start` uit om dit te herstellen. Kies `providers.semantic_memory: none` of `honcho`, of zet `OMA_NO_AGENTMEMORY=1`, om de automatische voorbereiding van AgentMemory over te slaan. Voer `oma doctor` uit nadat de installer klaar is.

### Wat de installer standaard nog meer doet {#what-the-installer-also-does-by-default}

- **Aside-browser-MCP**: vooraf geselecteerd in de interactieve setup en, als hij ontbreekt, geïnstalleerd met `curl -fsSL https://releases.aside.com/install.sh | bash`, maar alleen als je hem geselecteerd laat. Deselecteer hem in de browser-MCP-stap of later met `oma update mcp`.
- **AgentMemory-service**: `bun install -g @agentmemory/agentmemory`, geregistreerd als login-service (launchd, systemd-user-unit of geplande taak in Windows).
- **Schrijft buiten het project**: `~/.claude.json` (markeert het project als vertrouwde Claude Code-workspace), `~/.cursor/cli-config.json` (zet de commit-attributie van Cursor uit), `~/.grok/config.toml` (telemetrie) en `~/.gemini/antigravity-cli/` (HUD), elk alleen voor een geselecteerde vendor. Voordat skills worden gelinkt in vendormappen in je homedirectory (Antigravity, Hermes, Kimi), wordt eerst gevraagd.
- **Telemetrie-opt-outs**: Claude `DISABLE_TELEMETRY=1` (dit zet ook Claude Code Remote Control uit) en de gebruiksstatistieken van Gemini, Qwen, Codex en Grok. Stel `telemetry: true` in om de standaardinstellingen van de vendors te behouden.
- **Claude Code-instellingen**: niet-ingestelde sleutels in `.claude/settings.json` worden aangevuld, waaronder `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` en env-flags die auto memory, adaptive thinking, foutrapportage en de ingebouwde git-instructies uitzetten. Waarden die je al hebt ingesteld, blijven behouden.
- **Commando's die zonder te vragen worden uitgevoerd**: `git add`, `ls`, `oma` en de tools van `oma-code` in Claude Code (`permissions.allow` in `.claude/settings.json`), `ls` en `oma` in Qwen Code (`.qwen/settings.json`). Wil je weer gevraagd worden, herhaal de regel dan onder `permissions.ask`; een regel die je alleen verwijdert, komt bij de volgende `oma update` terug.
- **Co-author-trailer**: de commit-attributie van Claude Code wordt `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, en PR's krijgen een regel "Generated with oh-my-agent". Stel `scm.co_author.enabled: false` in om dit uit te zetten. De eigen trailer en PR-regel van Claude Code blijven dan ook uit: als je zelf geen tekst hebt ingesteld, schrijft oma `attribution.commit: ""` en `attribution.pr: ""` naar `.claude/settings.json` (bij een globale installatie naar `~/.claude/settings.json`). Zet je de trailer weer aan, verwijder dan ook deze twee sleutels, want oma vervangt een lege tekst niet.
- **Native commit-trailers uit**: ongeacht wat `scm.co_author` zegt krijgt `.github/copilot/settings.json` de instelling `includeCoAuthoredBy: false` voor Copilot CLI, en krijgt `.commandcode/settings.json` de instelling `attribution.commit: ""` zodat Command Code geen `Co-authored-by: CommandCodeBot` meer toevoegt. Een globale installatie schrijft de Command Code-instelling naar `~/.commandcode/settings.json`; de Copilot-instelling geldt alleen per project.
- **commit-msg-guard**: `.githooks/commit-msg` weigert `Co-authored-by`-adressen die niet in `.githooks/co-authors.allow` of `scm.co_author.email` staan. Alleen de eerste installatie van een project stelt `git config --local core.hooksPath .githooks` in, en alleen zolang de waarde niet is ingesteld en niets anders de hooks beheert (hk, husky, lefthook, pre-commit of bestanden in `.git/hooks`); anders toont oma hoe je de guard inschakelt. Heeft een eerdere release de waarde ingesteld en draaien je eigen hooks niet meer, voer dan `git config --unset core.hooksPath` uit. Stel `scm.co_author.enforce_hook: false` in om je af te melden.
- **Updates op de achtergrond**: `oma update` werkt de `oma`-CLI op de achtergrond bij (`auto_update_cli: false` of `OMA_SKIP_VERSION_CHECK=1` om dat te stoppen) en haalt de bijbehorende `oma-code` op.
- **Niet-interactieve runs** (`-y`, `OMA_YES=1`, `CI=true`) gebruiken de opgeslagen installatiepreset bij herinstallatie, of anders elke skill, tenzij `--preset` een andere preset kiest (een rolbundel of een oudere skillpreset), plus `model_preset: auto` en Python als backendtaal. Ze selecteren geen browser-MCP (en slaan het installatiescript van Aside over), tenzij een opgeslagen vermelding in `mcp.devtools_browsers` of een rolbundel zoals `marketing` er al een kiest. Een nieuwe onbeheerde run zonder `--preset` installeert elke skill maar schrijft geen opgeslagen `preset:`; geef `--preset all` mee om die keuze op te slaan.

---

## Methode 2: handmatige installatie via bunx {#method-2-manual-install-via-bunx}

```bash
bunx oh-my-agent@latest
```

Dit start de interactieve installer zonder de dependency-bootstrap. bun moet al geïnstalleerd zijn.

De installer vraagt eerst om een installatiepreset en laat je daarna elke vooraf ingevulde waarde aanpassen. Rolbundels staan in `apps/cli/platform/install-presets.ts`; de oudere presets met alleen skills staan in `PRESETS` in `apps/cli/constants/skill-data.ts`. De twee lagen delen slechts één `--preset`-naam, `all`, die in beide lagen dezelfde lijst met alle skills aanduidt:

### Presets

Kies de preset die past bij het werk dat de repository nodig heeft. In de onderstaande skillnamen is het voorvoegsel `oma-` weggelaten.

**Rol-installatiepresets** beantwoorden meerdere vragen tegelijk: ze vullen de skilllijst, de selectie voor de DevTools-browser-MCP en de code-intelligence-provider vooraf in en bevatten het beleid voor nieuwe skills dat `oma update` later toepast. Elke vooraf ingevulde waarde blijft in interactieve modus afzonderlijk aanpasbaar bij de eigen prompt (of met de bijbehorende providervlag); een opgeslagen provider- of browserkeuze blijft bij herinstallatie voorrang houden.

| Preset | Kies deze voor | Inbegrepen skills | Browser-MCP-voorinstelling | Code-intelligence | Nieuwe skills bij update |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | Elk project, of wanneer je wilt dat elke workflow direct werkt | Elke skill in het register (33) | Standaardprompt (Aside voorgeselecteerd in interactieve modus; geen bij onbeheerde run tenzij opgeslagen) | `oma-code` | Behouden (gedrag van `--with-new-skills`) |
| **engineer** | Een softwarerepository: implementatie, review, debuggen, infrastructuur en repo-workflow | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Standaardprompt | `oma-code` | Niet automatisch geïnstalleerd; geef `--with-new-skills` mee om ze toe te voegen |
| **researcher** | Literatuur-, markt- of documentonderzoek en academisch schrijven | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | Geen voorinstelling (een opgeslagen keuze blijft leidend) | `oma-code` | Niet automatisch geïnstalleerd; geef `--with-new-skills` mee om ze toe te voegen |
| **marketing** | Marktonderzoek, visueel ontwerp, contentproductie en presentaties | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Chrome DevTools voorgeselecteerd (een opgeslagen keuze blijft leidend) | `oma-code` | Niet automatisch geïnstalleerd; geef `--with-new-skills` mee om ze toe te voegen |

Een rolbundel gekozen in de interactieve prompt of met `--preset all|engineer|researcher|marketing` wordt op het hoogste niveau opgeslagen als `preset:` in `.agents/oma-config.yaml`. Hij wordt opnieuw toegepast door `oma update` (dat het beleid voor nieuwe skills leest) en door `oma update mcp` (dat de browser-voorinstelling opnieuw toepast wanneer er geen opgeslagen browserkeuze bestaat); geef `--preset <name>` mee aan `oma update` of `oma update mcp` om een andere bundel in te stellen en op te slaan. Bij een niet-interactieve herinstallatie wordt de opgeslagen bundel hergebruikt. Een nieuwe niet-interactieve run zonder opgeslagen bundel installeert elke skill maar schrijft geen `preset:`; geef `--preset all` mee om die op te slaan.

**Oudere presets met alleen skills** blijven geaccepteerd door `--preset` voor bestaande scripts. Ze kiezen alleen de skill-as: ze vullen geen browser-MCP, geen code-intelligence-provider en geen beleid voor nieuwe skills vooraf in, en worden niet opgeslagen als `preset:`. Gedeelde bestanden, agenten, workflows, hooks en providerconfiguratie volgen verder nog steeds de runtime-installer, en opnieuw installeren met een kleinere preset behoudt eerder geïnstalleerde skills.

| Preset | Kies deze voor | Inbegrepen skills | Aantal |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | Web- en mobiele clients met een backend en Terraform-infrastructuur | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | Een webfrontend met een backend en database | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | Een mobiele app met een backend en database | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Alleen een web-UI | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | Een API of service met een database | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Alleen een mobiele app | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Werk aan infrastructuur, CI/CD en observability | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Securityscans, code review en remediatie | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Papers, marktonderzoek en PDF/HWP/Office-conversie | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Design-assets, afbeeldingen, voice en geschreven content | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Presets zijn bundels van skills; ze maken niet voor elke skill één subagentdefinitie aan. De `all`-preset wordt opgebouwd uit het live skillregister, dus de lijst kan meegroeien met de repository. De gecureerde rolbundels en de oudere domeinpresets bevatten alleen de skills voor hun focus.

Kies een preset vanaf de opdrachtregel:

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` gebruikt de namen van rolbundels en oudere presets uit de tabellen hierboven en heeft voorrang boven de interactieve preset- en skillprompts en de niet-interactieve standaardwaarde `all`. Een onbekende naam wordt afgewezen voordat de installatie begint. Als je de optie weglaat, vraagt de installer interactief om een preset en blijft de bestaande keuzeflow onbeheerd behouden. Aangepaste selectie is alleen beschikbaar via het interactieve menu; `custom` en lege waarden worden door `--preset` niet geaccepteerd. In de interactieve modus kunnen de vooraf ingevulde skills van een rolbundel nog worden bijgesteld wanneer de installer vraagt of je ze wilt aanpassen.

Lees na de installatie de lijst met geselecteerde skills en het rapport over workflowbeschikbaarheid. Een workflow wordt alleen blootgesteld wanneer de vereiste skillmanifesten geldige namen en beschrijvingen hebben. Bestaande behouden skills kunnen aan die vereisten voldoen. Voorwaardelijke verwijzingen worden afzonderlijk gerapporteerd en breiden de geselecteerde preset niet uit. Deze controle omvat manifesten; tools, providers, credentials en uitvoering hebben nog steeds hun eigen controles nodig.

### Workflows die skills buiten een preset nodig hebben {#workflows-that-need-skills-outside-a-preset}

Elke preset kopieert de workflow- en agentdefinities. Commando's en prompts worden alleen blootgesteld voor workflows waarvan de vereiste skills beschikbaar zijn. Een nieuwe frontend-installatie laat bijvoorbeeld `/docs` onbeschikbaar omdat `oma-docs` ontbreekt, terwijl `/work` en `/ultrawork` wel beschikbaar zijn: de PM-, QA- en orchestration-skills van de preset voldoen aan hun invoervereisten. De rolbundels volgen dezelfde regel: een nieuwe `engineer`-installatie voldoet aan `/docs`, `/explain` en `/security`, een nieuwe `researcher`-installatie voldoet aan `/explain` maar niet aan `/plan` of `/review` (ze heeft noch PM noch QA), en een nieuwe `marketing`-installatie voldoet aan `/video` en `/plan` maar niet aan `/review`. De installer meldt de ontbrekende skill zonder over te schakelen naar `all`.

| Workflow | Vereiste invoerskills | Presets die deze bevatten |
|----------|-----------------------|-------------------------|
| `/oma-mode` | geen | elke preset |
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
| `/scm` | oma-scm | elke preset |

Takspecifieke verwijzingen blijven adviserend. Zo kiest `/convert` PDF-, HWP- of videotools na inspectie van de invoer; `/oma-mode` en `/ultrawork` kunnen `oma-refactor` nodig hebben voor een refactoring-branch. Deze verwijzingen zijn geen onvoorwaardelijke invoervereisten.

Voer `oma doctor` uit om ontbrekende of ongeldige manifesten te diagnosticeren. Om een ontbrekende skill toe te voegen, voer je `oma install` uit en kies je **Select individually**. Voer na het herstellen van een manifest `oma link` uit om de blootstelling van workflows te vernieuwen; opnieuw installeren vernieuwt die ook. Gebruik dezelfde `--global`-scope voor een globale OMA-installatie. Bestaande gebruikerscommando's blijven behouden wanneer niet-beschikbare OMA-commando's worden verwijderd.

### Domeinplugins

Gebruikers van Claude Code Marketplace kunnen een domeinitem kiezen na het toevoegen van de `oh-my-agent`-marketplace:

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

De domeinitems bevatten de frontend-, security- of researchskills en een bijbehorende native agentselectie. Elk heeft ook een commando voor elke workflow die die skills kunnen uitvoeren, zoals `/oma-security:security`. Hun sessie-bootstrap geeft die preset door aan de runtime-installer. Gedeelde runtime-setup en eerder geïnstalleerde skills volgen het hierboven beschreven gedrag van de installer. Het `oma`-item behoudt de volledige plugin. Dezelfde domeinroots zijn gedeclareerd in de gegenereerde Codex-marketplacecatalogus en in de catalogi van Grok Build en ZCode. Antigravity CLI (`agy plugin install ./antigravity-plugin` op de gegenereerde tree of het release-asset `oma-antigravity-plugin.tar.gz`), Grok Build CLI, ZCode en Kimi Code (`/plugins install`) lezen elk hun eigen gegenereerde manifest; zie [Claude-compatibele pluginhosts](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts) voor de exacte stappen per host.

De vastgezette host-CI-jobs registreren de lokale marketplace op schone runners, installeren domeinitems en inspecteren de resulterende inventaris. Deze controles draaien zonder modelaanroepen. Runtime-credentials, externe providers en een geslaagde eerste taak hebben nog steeds hun eigen verificatie nodig. Releasecontroles vereisen ook dat beide manifesten in elke domeinroot overeenkomen met de CLI-versie en een Release Please-versieupdater hebben.

De gedeelde resources (`_shared/`) worden altijd geïnstalleerd, ongeacht de preset. Dit omvat core-routing, context loading, het result contract en het memoryprotocol.

### Wat wordt aangemaakt {#what-gets-created}

Na de installatie bevat je project:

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

De installer maakt alleen vendor-directories aan voor de hosts die je selecteert. De hookbron blijft in `.agents/hooks/core/`; gegenereerde vendorbestanden zijn integratie-output.

---

## Methode 3: globale installatie {#method-3-global-install}

Voor gebruik op CLI-niveau (agent-spawning en diagnostiek) installeer je oh-my-agent globaal:

:::note
Deze sectie installeert het `oma`-commando. Dat is niet hetzelfde als `oma install --global`, dat skills, workflows en regels voor elk project installeert in de globale OMA-home (`~/.oma/.agents/`). Zie [Globale installatie](../guide/global-install.md).
:::

### Homebrew (macOS/Linux)

```bash
brew install oh-my-agent
```

### npm / bun global

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

Hiermee installeer je het `oma`-commando globaal, zodat je vanuit elke directory toegang hebt tot alle CLI-commando's:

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

`oma` is kort voor `oh-my-agent`. Beide werken als CLI-commando's.

---

## Installatie van AI CLI-tools {#ai-cli-tool-installation}

Je hebt minstens één AI CLI-tool nodig. oh-my-agent ondersteunt meerdere vendors. Je kunt ze combineren door verschillende CLI's voor verschillende agenten te gebruiken via de agent-CLI-mapping.

### Claude Code

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

Authenticatie gebeurt automatisch bij de eerste run. Claude Code gebruikt `.claude/` voor hooks en instellingen, met skills die vanuit `.agents/skills/` zijn gesymlinkt.

### Codex CLI

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

Voer na installatie `codex login` uit om te authenticeren.

### Qwen CLI

```bash
bun install --global @qwen-code/qwen-code
```

Voer na installatie `/auth` uit in de CLI om te authenticeren.

### Antigravity CLI (`agy`)

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

Authenticatie wordt bij de eerste run door `agy` afgehandeld. Het binaire bestand heet `agy`. Stel voor headless omgevingen de omgevingsvariabele `ANTIGRAVITY_API_KEY` in. `oma doctor` rapporteert de authenticatiestatus via `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml

Het commando `oma install` maakt `.agents/oma-config.yaml` aan. Dit is het centrale configuratiebestand voor al het gedrag van oh-my-agent:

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

### Veldreferentie {#field-reference}

| Veld | Type | Verplicht | Beschrijving |
|-------|------|----------|-------------|
| `language` | string | Ja | Code voor de antwoordtaal. Ondersteunt en, ko, ja, zh, es, fr, de, pt, ru, nl en pl. |
| `model_preset` | string | Ja | Sleutel van de actieve [modelpreset](./glossary.md#model-preset). `auto` volgt de huidige runtime; vaste sleutels zijn onder meer `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` en `mixed`. Zie [Modellen per agent](../guide/per-agent-models.md). |
| `preset` | string | Nee | Opgeslagen rol-installatiepreset (`all`, `engineer`, `researcher` of `marketing`) gekozen bij de installatie. `oma update` past het beleid voor nieuwe skills opnieuw toe en `oma update mcp` de browser-voorinstelling; geef `--preset` mee aan een van beide commando's om een nieuwe bundel in te stellen en op te slaan. Zie [Presets](#presets). Dit staat los van `model_preset`. |
| `agents` | map | Nee | Modeloverschrijvingen per rol; `agents.default` bevat `cli` (alleen gelezen door `oma agent spawn`: de vendor die wordt gespawnd wanneer de runtime onbekend is) plus standaard `effort`, `thinking` en `memory`. |
| `providers` | map | Nee | Capability-providers: `code_intelligence` (`oma-code`, `gortex` of `serena`), `code_intelligence_guard` (`block` of `off`), `docs` (`context7`), `web` (`native` of `brave`) en `semantic_memory` (`agentmemory`, `honcho` of `none`); hun credentialsecties (`brave`, `exa`, `honcho`); en benoemde LLM-providers zoals `free` (de FreeLLMAPI-gateway die door `model_preset: free` wordt gebruikt). Bewaar API-sleutels in omgevingsvariabelen. |
| `date_format` | string | Nee | Tijdstempelformaat (`ISO`, `US`, `EU`). Standaard: `ISO`. |
| `timezone` | string | Nee | Tijdzone-identificator (bijvoorbeeld `Asia/Seoul`). Weggelaten waarden gebruiken de tijdzone van het hostsysteem. |
| `auto_update_cli` | boolean | Nee | Of `oma update` ook de CLI bijwerkt. Het commando wacht op de pakketbeheerder en controleert welke versie PATH kiest. Standaard: `true` (uitschakelen met `false`). Als de CLI ouder is dan de assets van het project, werkt `oma update` eerst de CLI bij en vraagt het je opnieuw te draaien; lukt dat niet, dan stopt het zonder de assets te wijzigen. |
| `telemetry` | boolean | Nee | Opt-in voor telemetrie van vendors. Standaard: `false`. |
| `agents` | map | Nee | Gedeeltelijke overschrijvingen per agent (alleen object-`AgentSpec`). Worden ondiep samengevoegd met de standaardwaarden van de preset. |
| `models` | map | Nee | Door de gebruiker gedefinieerde modelslugs, voorheen in `models.yaml`. |
| `mcp.devtools_browsers` | list | Nee | Browsers voor DevTools MCP: `aside`, `chrome`, `ego` of `firefox`. Weggelaten betekent dat de bestaande setup behouden blijft; `[]` schakelt de browserserver expliciet uit. |

> **Configuratieformaat:** OMA leest de gedeelde configuratie uit `.agents/oma-config.yaml`. Gebruik `.agents/oma-config.local.yaml` voor instellingen op je machine. Install, link en update voegen dit bestand toe aan `.gitignore`. Een ongeldig lokaal bestand stopt het laden van de configuratie. `OMA_MODEL_PRESET` overschrijft de bestandswaarde voor het huidige proces.

### Vendorresolutie {#vendor-resolution}

Bij het spawnen van een agent lost de CLI de instellingen op in twee stappen: `agents.<id>`, daarna de runtime (`model_preset: auto`) of het item van de geselecteerde ingebouwde preset voor de rol. Een rol die de preset niet noemt, volgt de runtime. Met `model_preset: auto` levert de native configuratie van de huidige runtime het model; een onbekende runtime valt terug op `agents.default.cli`. Zie [Modellen per agent](../guide/per-agent-models.md) voor de volledige matrix.

---

## Verificatie: `oma doctor` {#verification-oma-doctor}

Controleer na installatie en setup of alles werkt:

```bash
oma doctor
```

Dit commando controleert:
- Of de geselecteerde host-CLI is geïnstalleerd en bereikbaar is; optionele tools worden apart gerapporteerd
- Of geconfigureerde MCP-serververmeldingen geldig zijn (bijvoorbeeld `oma-code`, Gortex, Serena, Context7 of DevTools)
- Of skillbestanden bestaan met geldige SKILL.md-frontmatter
- Of symlinks en hookscripts naar geldige doelen wijzen
- Of hooks correct zijn geconfigureerd in de instellingenbestanden van de vendor
- Of de geselecteerde code-intelligence- en memoryproviders bereikbaar zijn (bij Gortex ook of het huidige project zich in de getrackte set van de daemon bevindt)
- Bij Serena controleert `oma doctor` het `PATH` en de MCP-vermelding.
- Of `oma-config.yaml` geldig is en de vereiste velden bevat

Als er iets mis is, identificeert `oma doctor` het ontbrekende of ongeldige onderdeel en maakt het onderscheid tussen blokkades voor de eerste taak en waarschuwingen over optionele integraties.

Voer het volgende uit om het opgeloste model en de CLI voor elke agent te bekijken:

```bash
oma doctor --profile
```

Zie [Modellen per agent](../guide/per-agent-models.md) voor de volledige matrix en migratiedetails.

---

## Bijwerken {#updating}

### CLI bijwerken {#cli-update}

```bash
oma update
```

Hiermee werk je de globale oh-my-agent-CLI bij naar de nieuwste versie.

### Projectskills bijwerken {#project-skills-update}

Skills en workflows in een project kunnen via de GitHub Action (`apps/update-action/`) automatisch worden bijgewerkt, of handmatig door de installer opnieuw uit te voeren:

```bash
bunx oh-my-agent@latest
```

De installer detecteert bestaande installaties en biedt aan deze bij te werken, terwijl je `oma-config.yaml` en aangepaste configuratie behouden blijven.

---

## Wat volgt {#what-is-next}

Open je project in de geselecteerde AI-IDE of CLI en begin oh-my-agent te gebruiken. Skill-routing is afhankelijk van de host; ingeschakelde hooks kunnen workflows detecteren. Probeer:

```text
"Build a login form with email validation using Tailwind CSS"
```

Of gebruik een workflowcommando:

```text
/plan authentication feature with JWT and refresh tokens
```

Zie de [Gebruiksgids](/docs/guide/usage) voor gedetailleerde voorbeelden, of lees over [Agenten](/docs/core-concepts/agents) om te begrijpen wat elke specialist doet. Als de installatie of een hook zich niet gedraagt zoals verwacht, zie dan [Probleemoplossing](../guide/troubleshooting.md).
