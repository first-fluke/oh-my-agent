# oh-my-agent

**Lever 400+ bijdragen per dag.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## Installatie

### Voor mensen

Voer dit uit in de root van je project.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### Voor AI-agenten

Plak dit in je coding agent:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

De [installatiegids voor agenten](./agent-install.md) behandelt niet-interactieve setup en verificatie. Ben je de agent, lees die gids dan en voer de installatie uit.

Open daarna je agent en typ `/oma-mode build a TODO app with login`.

oh-my-agent (`oma`) maakt van Claude Code, Codex CLI, Cursor en andere coding agents een team. Een planner deelt het werk op, engineers bouwen parallel, een reviewer controleert het resultaat en een debugger pakt de root cause aan.

## Begin met je taak

Kies een taak. Laad één skill in de agent die je al gebruikt, of installeer het hele team.

| Jouw taak | Begin hier | Eerste verzoek |
|---|---|---|
| [AI-geschreven code reviewen](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [Een adminscherm ontwerpen](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [Een falende test repareren](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| Systeemgrenzen reviewen | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| Het hele team laten draaien | [oma installeren](#install) | `/oma-mode add login to this app` |

Voer het `skills use`-commando uit in de terminal van je agent. Het laadt die ene skill. Voor het volledige team met workflows, [installeer oma](#install). Andere opties staan in [Een setup kiezen](../web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

Draai na de installatie `oma doctor`. [Je eerste 5 minuten](#your-first-5-minutes) begint met een alleen-lezen taak, vóór de teamworkflows.

## Wat je krijgt

**Workflows** zijn wat je typt (of gewoon zegt). Ze roepen **rollen** in, de specialisten. **Skills** zijn de knowhow: elke rol heeft zijn eigen skills, en je agent laadt de rest zodra een taak ze nodig heeft.

| | Wat het je geeft | Probeer het |
|---|---|---|
| **Specialistische rollen** | PM, architect, backend-, frontend-, mobile-, database- en infra-engineers, QA-reviewer, debugger, refactorer, docs-curator, researcher ([maak kennis](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflows** | Slash commands van `/brainstorm` en `/plan` tot `/review`, `/debug` en `/scm`. De persistente modi starten ook wanneer een gewoon verzoek ze bij naam noemt | "ultrawork: add rate limiting" |
| **Skills** | Domeinkennis die alleen laadt wanneer een taak die nodig heeft: UI, API's, schema's, Terraform, CI, beveiliging, git, observability | laadt vanzelf, bijv. "add a Terraform S3 bucket" |
| **Bestanden die je kunt openen** | Plannen, ontwerpdocumenten, API-contracten, ADR's, bugnotities, resultaten per agent, beveiligingsbewijs, HTML-uitleg, recaps | `ls .agents/results` |
| **Onderzoek en content** | Zoeken met bronvermelding, marktonderzoek, papers, slidedecks, MP4-video's, afbeeldingen, lokale spraak, PDF/HWP/Office naar Markdown | `/video`, `/convert` |
| **Eén map, veel runtimes** | Eén draagbare `.agents/`-map, weggeschreven naar de eigen configuratiebestanden van elke runtime | `oma link cursor` |

**[Installatie](#install)** · **[Eerste 5 minuten](#your-first-5-minutes)** · **[Het team](#meet-the-team)** · **[Welke workflow?](#how-the-team-works-together)** · **[Alles wat erin zit](#everything-in-the-box)** · **[Werkt met](#works-with)** · **[FAQ](#faq)** · **[Docs](https://firstfluke.com/oh-my-agent/)**

## Installatiedetails

Het script installeert [bun](https://bun.sh) als dat ontbreekt, installeert het `oma`-commando globaal (`bun install --global oh-my-agent`, overgeslagen als `oma` al in je PATH staat) en start daarna de interactieve setup. De hooks (keyworddetectie en de Stop-gate) en verschillende workflows roepen het globaal geïnstalleerde `oma`-commando aan. De hooks doen ongemerkt niets als ze het niet kunnen vinden. Sla je het script over, installeer het dan zelf met `bun install --global oh-my-agent` (`npm install --global oh-my-agent` of `brew install oh-my-agent` werken ook).

<details>
<summary>Windows, of zonder het installatiescript</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# Elk OS met bun geïnstalleerd: dezelfde setup, plus het globale `oma`-commando
bun install --global oh-my-agent
oma
```

Op Windows verbergt de installer Antigravity, Hermes en Kimi, en is de hook-wrapper een bash-script. De standaard browser-MCP Aside wordt via `bash` geïnstalleerd, dus deselecteer die als je geen bash hebt.

</details>

De setup behoudt je opgeslagen antwoordtaal of leidt die af uit het systeem. Hij vraagt welke agent-runtimes je wilt koppelen, capability-providers, een browser-MCP, een modelpreset en een skillpreset. **Kies `All` voor de skillreferenties die elke workflow gebruikt**: domeinpresets laten een deel van die skills weg. Beschikbaarheid van providers en verificatie van taken blijven aparte controles.

Kies een preset expliciet wanneer je de skills van een domein wilt:

```bash
oma install --preset frontend --yes
```

Dit selecteert de negen skills van de frontend-preset. De installer configureert nog steeds de runtime, de providers en de gedeelde workflowbestanden, en behoudt eerder geïnstalleerde skills. Een eigen selectie is beschikbaar in de interactieve installer. Zie [presetwaarden](../web/docs/getting-started/installation.md#presets) en [workflowafhankelijkheden](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>Wat de installer standaard nog meer doet</summary>

- Installeert **bun** (vereist). Probeert **uv** te installeren, dat de skills voor PDF, slides en markten nodig hebben, en haalt **`oma-code`** op in `~/.oma/tools/`, gecontroleerd met de bijbehorende SHA-256. Gaat met een waarschuwing verder als een daarvan mislukt.
- Selecteert in de interactieve setup vooraf de **Aside**-browser-MCP en installeert die alleen met `curl -fsSL https://releases.aside.com/install.sh | bash` als je hem geselecteerd laat. Deselecteer die in de browser-MCP-stap, of wijzig het later met `oma update mcp`.
- Gebruikt **AgentMemory** voor semantisch geheugen; dat voert `bun install -g @agentmemory/agentmemory` uit en registreert het als login-service (launchd, systemd-user-unit of geplande taak in Windows). Kies provider `none` of stel `OMA_NO_AGENTMEMORY=1` in om dit over te slaan.
- Vraagt het eerst voordat skills worden gelinkt in de map van Hermes in je homedirectory. In `$HOME` zonder `--global` vraagt het om bevestiging.
- Schrijft zonder te vragen enkele bestanden buiten het project: `~/.claude.json` (markeert het project als vertrouwde Claude Code-workspace), `~/.cursor/cli-config.json` (zet de commit-attributie van Cursor uit), `~/.grok/config.toml` (telemetrie) en `~/.gemini/antigravity-cli/` (HUD), elk alleen voor een vendor die je hebt geselecteerd.
- Schrijft **telemetrie-opt-outs** in de vendorinstellingen (Claude `DISABLE_TELEMETRY=1`, wat ook Claude Code Remote Control uitzet; gebruiksstatistieken van Gemini, Qwen, Codex en Grok). Stel `telemetry: true` in om de standaardinstellingen van de vendors te behouden.
- Zet **automatisch geheugen opslaan in Qwen Code** uit door `memory.enableManagedAutoMemory: false` toe te voegen wanneer de instelling ontbreekt. Expliciete voorkeuren `true` of `false` en andere geheugeninstellingen blijven behouden.
- Voegt niet-ingestelde Claude Code-instellingen toe aan `.claude/settings.json`, waaronder `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` en env-flags die auto memory, adaptive thinking, foutrapportage en de ingebouwde git-instructies uitzetten. Waarden die je al hebt ingesteld, blijven behouden.
- Laat Claude Code `git add`, `ls`, `oma` en de tools van `oma-code` uitvoeren **zonder te vragen** (`permissions.allow` in `.claude/settings.json`), en Qwen Code `ls` en `oma` (`.qwen/settings.json`). Wil je weer gevraagd worden, herhaal de regel dan onder `permissions.ask`; een regel die je alleen verwijdert, komt bij de volgende `oma update` terug.
- Voegt een **co-author-trailer** toe: de commit-attributie van Claude Code wordt `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` en PR's krijgen een regel "Generated with oh-my-agent". Stel `scm.co_author.enabled: false` in om dit uit te zetten.
- Installeert in `.githooks/` een **commit-msg-guard** die niet-vermelde `Co-authored-by`-adressen weigert. Alleen de eerste installatie van een project stelt `git config --local core.hooksPath .githooks` in, en alleen als niets anders de hooks beheert. Stel `scm.co_author.enforce_hook: false` in om je af te melden.
- `oma update` werkt de `oma`-CLI op de achtergrond bij (`auto_update_cli: false` of `OMA_SKIP_VERSION_CHECK=1` om dat te stoppen) en haalt de bijbehorende `oma-code` op. Als de CLI ouder is dan de assets van het project, werkt `oma update` de CLI bij en stopt, zodat je het opnieuw uitvoert; lukt dat niet, dan eindigt het zonder iets te wijzigen (`--allow-downgrade` heft dit op).
- Zijn de projectassets nieuwer dan de `oma`-CLI, dan meldt `oma hook` de agent één keer per sessie dat hooks kunnen worden overgeslagen tot de CLI is bijgewerkt, en werkt het, tenzij `auto_update_cli: false`, alleen de CLI op de achtergrond bij (hooguit eens per zes uur; het resultaat staat in `.agents/state/cli-self-update.json`). Een hook voert nooit `oma update` uit. `OMA_SKIP_VERSION_CHECK=1` zet de controle uit.
- Niet-interactieve runs (`-y`, `OMA_YES=1`, `CI=true`) gebruiken de skillpreset `All`, tenzij `--preset` een andere kiest, plus `model_preset: auto` en Python als backendtaal. Ze selecteren geen browser-MCP (en slaan het installatiescript van Aside over), tenzij `mcp.devtools_browsers` er al een bevat.

</details>

<details>
<summary>Skillpresets</summary>

| Preset | Skills |
|--------|--------|
| **All** | **Alle skills** (aanbevolen) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack zonder mobile en tf-infra |
| Fullstack Mobile | Fullstack zonder frontend en tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Kies skills één voor één |

Van de benoemde presets bevat alleen `All` docs, security, refactor, explanation, recap, video, slide en skill-creation (of kies ze onder `Custom`). Research en Content missen de skills achter `/plan`, `/review`, `/debug`, `/architecture` en `/brainstorm`. Zie [Workflows die skills buiten een preset nodig hebben](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

<a id="your-first-5-minutes"></a>
## Je eerste 5 minuten

1. **Kies je setup.** Voor de taak hieronder laad je `oma-scm` met `bunx skills use first-fluke/oh-my-agent@oma-scm`, of gebruik je het runtime-installatiecommando hierboven. [Een setup kiezen](../web/docs/getting-started/choose-setup.md) legt beide paden uit.
2. **Controleer bij een runtime-installatie de installatie:**

   ```bash
   oma doctor
   ```

   Het rapport toont de status van de CLI en de skillbestanden. De skilltellingen geven de aanwezige bestanden weer, inclusief behouden skills; ze kunnen afwijken van de selectie van de huidige preset. Wordt `oma` niet gevonden, open dan een nieuwe terminal of voer `bun install --global oh-my-agent` uit.
3. **Open een bestaande Git-repository en voer één alleen-lezen taak uit.** `oma-scm` zit in elke benoemde preset; neem het op bij een Custom-selectie.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Controleer het resultaat.** De gerapporteerde branch en wijzigingen moeten overeenkomen met de Git-uitvoer. Het laden van instructies of het afronden van de installatie bewijst niet dat deze taak heeft gedraaid.

Voor groter werk kies je een workflow waarvan de skills waarnaar die verwijst geïnstalleerd zijn. `/oma-mode` neemt een doel in gewone taal aan en kiest de workflow voor je; [Hoe het team samenwerkt](#how-the-team-works-together) vergelijkt de teamworkflows.

<a id="meet-the-team"></a>
## Maak kennis met het team

Je eigen agent leidt het team. In `/work` en `/ultrawork` geeft hij elke klus aan de juiste specialist, die als eigen subagent draait. `/plan`, `/architecture` en `/docs` draaien in je huidige sessie met de skill van die rol, en `/review` en `/debug` roepen bij een grote scope hun specialist in. Staat een rol op de CLI van een andere vendor, dan draait `oma agent spawn` hem daar. Binnen [Orca](https://github.com/stablyai/orca) draait elke specialist in plaats daarvan als Orca-worker, op de vendor waarvoor de rol is geconfigureerd.

| Je specialist | Heeft bij zich | Roep aan met | Laat achter |
|---|---|---|---|
| **Productmanager** (`pm-planner`) | oma-pm | `/plan` | Een plan-JSON en een tracker in `docs/plans/work/` voor Medium- en Complex-werk (Simple-verzoeken krijgen een direct advies) |
| **Architect** (`architecture-reviewer`) | oma-architecture | `/architecture` | Een ADR of advies in `.agents/results/architecture/` |
| **Backend-, frontend-, mobile-, database- en infra-engineers** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Code, tests en een `result-<agent>`-bestand per taak |
| **QA-reviewer** (`qa-reviewer`) | oma-qa | `/review` | Bevindingen gerangschikt van CRITICAL tot LOW, elk met file:line en fixcode |
| **Debugger** (`debug-investigator`) | oma-debug | `/debug` | Een minimale fix, een regressietest en een bugrapport in `.agents/results/bugs/` |

<details>
<summary>De andere rollen, en de skills zonder rol</summary>

| Je specialist | Heeft bij zich | Roep aan met | Laat achter |
|---|---|---|---|
| **Refactorer** (`refactor-engineer`) | oma-refactor | de REFINE-fase van `/ultrawork` | Gedragsbehoudende wijzigingen in kleine stappen en een `result-<agent>`-bestand per taak |
| **Docs-curator** (`docs-curator`) | oma-docs | `/docs`, of "verify docs" | `docs/generated/doc-refs.json` en de doc-patches die je goedkeurt |
| **Researcher** (`research-explorer`) | oma-search, oma-market, oma-scholar | een onderzoeksverzoek | Geciteerde bronnen met hun herkomst; marktbriefings in `.agents/results/market/` |
| **Engineer** (`engineer`) | de skills die de wijziging nodig heeft | `/oma-mode`, `/work` | Eén wijziging over meerdere skills, zoals een API met het bijbehorende scherm, en een `result-<agent>`-bestand |
| **Judge** (`judge`) | — | `/oma-mode` | Een oordeel per voltooiingscriterium, in `.agents/results/` |

De infra-engineer (`tf-infra-engineer`) heeft de instructie om het eerst te vragen vóór elke destructieve of productie-`apply` of -`destroy`. De overige skills (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, content en media) hebben geen eigen rol. Je agent laadt ze zelf, en voor de meeste stelt de skill-injector op basis van je prompt de juiste voor.

</details>

<a id="how-the-team-works-together"></a>
## Hoe het team samenwerkt

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Elke stap geeft een bestand door aan de volgende. `/brainstorm` slaat een ontwerp op dat `/plan` leest, en `/plan` schrijft een plan waarin elke taak een agent, afhankelijkheden, acceptatiecriteria en een controlecommando heeft. `/work` laadt een bestaande `plan-*.json` (of laat de PM er een maken als er geen is), start engineers niveau voor niveau parallel, verifieert de taken en draait QA-review- en fixlussen. `/ultrawork` voegt vijf fasen met gates toe, met geïsoleerde reviews, zoveel als de wijziging nodig heeft. Sla elke fase over die je niet nodig hebt; elke fase werkt ook op zichzelf.

**Welke workflow moet het team aansturen?**

| Je wilt | Draai | Hoe het eindigt |
|---|---|---|
| Een doel opgeven en oma laten sturen | `/oma-mode` | Kiest de route, voert die uit zonder te vragen welke het moet gebruiken, en gaat door totdat een judge met verse context elk voltooiingscriterium goedkeurt; stopt met een gedeeltelijk rapport wanneer criteria geblokkeerd zijn of na 5 iteraties |
| Alleen een plan | `/plan` | Een planbestand voor werk over meerdere gebieden, of een direct advies voor klein werk |
| Een feature over meerdere gebieden, of een bestaand `/plan`-bestand uitvoeren | `/work` | Laadt een bestaande `plan-*.json` of laat de PM er een maken, start engineers niveau voor niveau parallel, verifieert de checks van elke taak (maximaal 3 pogingen) en draait QA-review- en fixlussen (CRITICAL- en HIGH-bevindingen, maximaal 2 reviewrondes) |
| Dezelfde build met geïsoleerde reviews | `/ultrawork` | Vijf fasen met gates (PLAN, IMPL, VERIFY, REFINE, SHIP) en maximaal 10 reviews, zoveel als de wijziging nodig heeft, altijd in een verse reviewer-sessie |
| Het team op een timer | `oma schedule create qa-reviewer "review open PRs" --every 2h` | Eén Markdown-log per run in `~/.oma/schedule/runs/<id>/` |

Een slash command start een workflow: `/work` in de meeste runtimes, `/skill:work` in Kimi Code en Pi. OpenCode gebruikt `@work` en ZCode `$work`; in Codex noem je de workflow in je bericht ([details](./SUPPORTED_AGENTS.md#skills-and-workflows)). Een gewoon verzoek start er geen, maar krijgt op runtimes met een prompt-hook wel een skill-hint: meertalige keywordbanken matchen de prompt en wijzen je agent op de bijbehorende skills ("run a security audit" haalt `oma-qa` erbij). De hint is adviserend, en keywords binnen codeblokken worden genegeerd.

`/oma-mode`, `/work` en `/ultrawork` zijn **persistent** wanneer je ze bij naam aanroept, als slash command of in gewone tekst ("ultrawork: add rate limiting"). De agent wordt dan weer aan het werk gezet als hij te vroeg probeert te stoppen (maximaal 5 keer na elk bericht van jou), totdat je **"workflow done"** of gewoon "stop" zegt. Dit zijn de enige workflows die een gewone zin kan starten, en alleen bij naam.

**Nog niet gemeten.** Of oma betere resultaten geeft dan kale Claude Code is nog open. Een [proef met één prompt](../benchmarks/README.md) laat zien hoe het werkt en wat het kost: $4.04 tot $8.19 voor elk van de vier builds met oma, $2.37 voor de ene build met kale Claude Code. Met zo weinig builds valt er geen rangorde te maken.

<details>
<summary>Alle workflows</summary>

| Commando | Wat het doet |
|---------|--------------|
| `/architecture` | Weegt design-trade-offs af en levert een aanbeveling, review of ADR op |
| `/brainstorm` | Verkent ideeën en randvoorwaarden en levert een goedgekeurd ontwerp op vóór de planning |
| `/convert` | Converteert PDF/HWP/Office naar Markdown, of transcodeert afbeeldingen, video en audio met ffmpeg |
| `/debug` | Reproduceert een bug, fixt de root cause, schrijft een regressietest en zoekt naar vergelijkbare patronen |
| `/deepinit` | Schrijft de AGENTS.md die een bestaande codebase nodig heeft; andere documenten op verzoek |
| `/design` | Bakent een designtaak af en levert via oma-design bevindingen, DESIGN.md of tokens op |
| `/docs` | Vindt kapotte verwijzingen in docs en stelt patches voor voor docs die een diff heeft geraakt |
| `/explain` | Zet een diff, PR, branch of onderwerp om in een zelfstandige, interactieve HTML-uitleg |
| `/oma-mode` | Neemt een doel aan, kiest de route, voert die uit en gaat door tot het doel is gehaald of een limiet is bereikt (persistent) |
| `/plan` | Splitst een feature op in geprioriteerde taken met API-contracten |
| `/recap` | Vat je AI-gespreksgeschiedenis van een dag of periode samen |
| `/review` | Reviewt beveiliging (OWASP Top 10), performance, toegankelijkheid (WCAG 2.2 AA) en codekwaliteit |
| `/schedule` | Registreert een agent-job die met een terugkerend interval draait |
| `/scm` | Regelt branches, merges, conflicten, worktrees en Conventional Commits |
| `/security` | Scant broncode, agentskills en MCP-componenten, valideert bevindingen en zet CI-gates op |
| `/stack-set` | Detecteert je techstack en genereert stack-specifieke referenties voor domeinskills |
| `/ultrawork` | Vijf fasen (PLAN, IMPL, VERIFY, REFINE, SHIP), elke review in een verse reviewer-sessie (persistent) |
| `/video` | Zet een briefing om in een afgewerkte MP4 via een pijplijn die ook zonder sleutels werkt |
| `/work` | Canonieke multi-agent-teamworkflow: laadt of maakt een plan, laat specialisten parallel draaien, verifieert taken en voert een QA-review uit (persistent) |

Een test evalueert de detector tegen een gelabeld Engels en Koreaans corpus van 212 prompts. CI faalt boven 10% false fires of 20% missed fires. Laatste meting: **0% missed-fire, 0% false-fire**. Volledige referentie: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## Alles wat erin zit

<details>
<summary><strong>Plannen en ontwerpen</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Commando | Wat het doet | Schrijft |
|---|---|---|
| `/brainstorm` | Stelt telkens één verduidelijkende vraag, doet 2-3 voorstellen die elk anders werken en geeft daarna over aan `/plan`. Schrijft geen code | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Schat het werk in als Simple, Medium of Complex; splitst Medium- en Complex-werk op in taken, elk met een agent, afhankelijkheden, acceptatiecriteria en een controlecommando, en definieert API-contracten wanneer het werk een grens overschrijdt | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, contracten in `.agents/results/api-contracts/` wanneer nodig |
| `/architecture` | Leest eerst eerdere beslissingen, vergelijkt minstens 2 opties en markeert vervangen ADR's als superseded | Een ADR of advies in `.agents/results/architecture/` |
| `/design` | Stelt scope en context vast, kiest de designrichtlijnen voor de taak en levert daarna auditbevindingen, `DESIGN.md` of tokens op die aansluiten op het bestaande tokensysteem van het project | Bevindingen, `DESIGN.md`, designtokens |

</details>

<details>
<summary><strong>Bouwen</strong>: de domeinskills, plus <code>/stack-set</code> om ze op je stack af te stemmen</summary>

| Skill | Bouwt |
|---|---|
| oma-frontend | React/Next.js- of Angular-UI die je tokens, i18n- en toegankelijkheidsregels volgt |
| oma-backend | API's, auth en data-access, gelaagd als router → service → repository |
| oma-mobile | Flutter-, React Native- of Swift-apps |
| oma-db | Schema's, migraties, query-tuning, retrievalplannen voor vector/RAG |
| oma-tf-infra | Terraform voor elke cloud, waarbij risico's van drift, destructieve wijzigingen en kosten expliciet worden benoemd |
| oma-dev-workflow | mise-taken, lint/format/typecheck, commitlint, git hooks, CI/CD en releases |
| oma-observability | OpenTelemetry, SLO's, alerting en incident forensics |

`/stack-set` leest je manifests en schrijft stack-specifieke referenties voor de backend-, frontend- en mobile-skills. In een monorepo starten frontend-, backend- en mobile-engineers in de eerste gebruikelijke map die bestaat, zoals `apps/web` of `apps/api`; geef `-w` op voor elke andere map.

</details>

<details>
<summary><strong>Reviewen, fixen en opleveren</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| Commando of skill | Wat het doet | Schrijft |
|---|---|---|
| `/review` | Een dependency-audit, daarna OWASP Top 10, performance, WCAG 2.2 AA en codekwaliteit. Elke bevinding krijgt file:line en fixcode | Het rapport in de chat en in `.agents/results/result-review-<session>.md` |
| `/security` | Scant je broncode, agentskills en MCP-servers (Cisco Skill and MCP Scanner; Deepsec of Cloudflare `security-audit` op verzoek) en valideert de bevindingen. Pentests draaien alleen op uitdrukkelijk verzoek, tegen een runtimeplatform dat je zelf aanlevert en hebt beoordeeld. De workflow vereist dat een engine die niet kon draaien als gefaald wordt gemeld, niet als schoon | `.agents/results/security/<run-id>/` |
| `/debug` | Reproduceert de fout, fixt de root cause met een minimale wijziging, voegt een regressietest toe en zoekt elders naar hetzelfde patroon | De fix en de test, en een bugrapport in `.agents/results/bugs/` |
| oma-refactor | Verandert de structuur zonder het gedrag te veranderen: eerst karakterisatietests, daarna kleine refactor-only stappen | `.agents/results/refactor/` |
| `/scm` | Conventional Commits, opgesplitst per logische wijziging; branches, merges, rebases en worktrees | Commits en branches |

</details>

<details>
<summary><strong>Docs en kennis</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, vertaling</summary>

| Commando of skill | Wat het doet | Schrijft |
|---|---|---|
| `/deepinit` | Legt vast wat de code niet zegt, zodat agents goed werken in een bestaande repo | `AGENTS.md` |
| `/docs` | Vindt kapotte verwijzingen, patcht de docs die een diff heeft geraakt (alleen de patches die je goedkeurt) en spoort verouderde vertalingen op | `docs/generated/doc-refs.json`, gepatchte docs |
| `/explain` | Zet een PR, branch of gestagede wijziging om in een HTML-walkthrough met een quiz van 5 vragen, of een onderwerp in een visuele uitleg van één pagina | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Vat je AI-gesprekken over verschillende tools heen samen voor een dag of periode | `.agents/results/recap/<date>.md` |
| oma-translation | Vertalingen die natuurlijk lezen; placeholders, code en locale-keys blijven ongewijzigd | Vertaalde tekst |

</details>

<details>
<summary><strong>Onderzoek</strong>: zoeken, markt, papers, academisch schrijven</summary>

| Skill | Wat het doet | Schrijft |
|---|---|---|
| oma-search | Zoeken in docs, web en code, met vermelding van wat is gelezen en wat alleen als fragment is gezien | Resultaten met bronvermelding |
| oma-market | Pijnpunten, trends en concurrenten uit community-signalen, gestructureerd met SWOT, Porter's 5 Forces en PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Zoekt papers en leest daarbij een compact claimsbestand (Knows-formaat, ongeveer 700 tokens) in plaats van de volledige PDF (ongeveer 10K tokens) | `<paper>.knows.yaml` |
| oma-academic-writing | Schrijft en auditeert academisch proza aan de hand van een rubric | Je eigen bestand |

</details>

<details>
<summary><strong>Content en media</strong>: <code>/video</code>, <code>/convert</code>, slides, afbeeldingen, spraak</summary>

| Commando of skill | Wat het maakt | Schrijft |
|---|---|---|
| `/video` | Shorts, uitlegvideo's of demo's als afgewerkte MP4; providers die een sleutel vereisen hebben sleutelvrije fallbacks | `.agents/results/videos/<run>/` met een manifest |
| oma-slide | HTML-decks van 1920×1080, geëxporteerd naar PDF, PNG of PPTX | `.agents/results/slides/<session>/` |
| oma-image | Afbeeldingen via de vendor-CLI's waarbij je bent ingelogd, naast elkaar als je wilt vergelijken | `.agents/results/images/<run>/` |
| oma-voice | Lokale text-to-speech en transcriptie via de Voicebox-app | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP of Office naar Markdown; conversie van afbeeldingen, video en audio via ffmpeg | Naast het invoerbestand |

Deze pijplijnen melden een ontbrekende bron of vendor-sleutel in plaats van stilletjes een magerder resultaat terug te geven.

</details>

<details>
<summary><strong>Hooks die draaien zonder dat je erom vraagt</strong></summary>

| Hook | Wat het doet | Uitschakelen / limiet |
|---|---|---|
| Keyword-start | Start `/oma-mode`, `/work` of `/ultrawork` wanneer een gewoon verzoek die bij naam noemt | Vragen, zinnen die de naam alleen noemen, geplakte tekst en codeblokken worden overgeslagen |
| Skill-injector | Wijst je agent op de juiste skills voor de prompt | Gepauzeerd zolang een persistente workflow actief is |
| Stop-gate | Zet een persistente workflow weer aan het werk, behalve binnen Orca of zolang de subagents nog lopen; met `oma goal set --gate test` is stoppen toegestaan zodra dat script binnen 25 s met 0 eindigt | Zeg "workflow done"; hij stopt ook met blokkeren na 5 blokkades zonder bericht van jou |
| Refactor-guard | Markeert bij het stoppen bewerkte bestanden van meer dan 500 regels voor `refactor-engineer` | Opt-in: `refactor_guard.enabled` |
| Rol-guard | Voorkomt in Claude Code en Codex dat rollen die alleen reviewen of onderzoek doen het project bewerken, en dat welke rol dan ook `.agents/` bewerkt | `role_guard.enabled: false`; een wijziging via de shell wordt niet gezien |
| Secret-guard | Blokkeert `git add` van `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` en vergelijkbare bestanden | Zet `OMA_SCM_ALLOW_SECRETS=1` vóór dat ene commando |
| Code-search-guard | Blokkeert native recursief zoeken in het project, zodat de agent `oma-code`, Serena of Gortex gebruikt. Een commando dat ook ander werk doet wordt wel uitgevoerd, met een hint | `providers.code_intelligence_guard: off` |
| Testfilter | Houdt alleen fouten en samenvattingen uit de testuitvoer over, zodat er minder tokens worden verbruikt | `OMA_TEST_FILTER=0` |
| Sessiegeheugen | Wanneer je van sessie wisselt of een sessie hervat (of na compaction), injecteert het opnieuw de recente events van de actieve sessie plus AgentMemory-recall | Geheugenprovider `none` of `OMA_NO_AGENTMEMORY=1` schakelt de recall uit; de lokale event-snapshot blijft |

`oma hook probe` controleert of de prompt-hooks van oma de hook-input van elke runtime accepteren (het start de runtime zelf niet). Welke hooks elke runtime koppelt, staat in [Verschillen tussen hosts](#host-differences).

</details>

<details>
<summary><strong>Parallelle agents en sessies</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` voert een rol uit op Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi of Qwen Code, met `--isolation worktree` en `--fallback-vendors`. Deze dispatchdoelen zijn een deelverzameling van de installerintegraties.
- `oma run worktrees` geeft elke taak van een plan een eigen map. `oma run merge` vraagt je om toestemming, commit de voltooide taken, voegt ze samen en voert de controles van het plan uit op het resultaat.
- Voeg `--read-only` toe voor een review: de agent wijzigt geen bestand, en zijn antwoord wordt als rapport opgeslagen. Claude Code, Codex, Grok en Qwen Code starten zoals `oma agent review` ze start, en Pi start zonder `edit`, `write`, `bash` en `powershell`. Andere CLI's vereisen een expliciete `read_only_flag`; ontbrekende, lege of bekende conflicterende flags stoppen de dispatch. Eigen flags verklaren ondersteuning in je CLI of wrapper. De tooluitsluitingen van Pi beperken willekeurige extensie- of MCP-tools niet; OMA voegt geen sandbox op besturingssysteemniveau toe.
- `oma state list --all-projects` en `oma state get <sid>`: sessies en elk vastgelegd event.
- `oma stats get` (productiviteitsmetrics), `oma retro` (een git-retrospectief), `oma recap --window 7d` (wat je in verschillende AI-tools hebt gedaan).
- `oma visualize --affected <paths>`: welke skills, workflows, agents en checks afhangen van de `.agents/`-bestanden die je hebt gewijzigd.

</details>

<details>
<summary><strong>Code-intelligence, geheugen en MCP</strong></summary>

| Slot | Standaard | Alternatieven |
|---|---|---|
| Docs | Context7 | — |
| Web zoeken | Runtime-native zoekfunctie | Brave Search |
| Code-intelligence | `oma-code` | Serena, Gortex (experimenteel) |
| Semantisch geheugen | AgentMemory | Honcho (experimenteel), none |
| Browser-MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` is OMA's eigen programma voor vragen over code. Het doorzoekt elk bestand en vindt symbolen, definities, gebruik en fouten in TypeScript, JavaScript, Python en Dart. In ondersteunde hosts hoort de agent ook na elke bewerking en elk shellcommando welke fouten nieuw zijn. Een vraag start wat ze nodig heeft en beëindigt het weer, dus er blijft niets draaien. De providerkeuze staat los van de agentruntime; mogelijkheden verschillen per provider en host.

Op 883 nieuwe vragen over TypeScript-, Python- en Dart-code gaf `oma-code 0.3.1` 874 juiste antwoorden, Serena 869 en Gortex 677 van de 853 die het aanbiedt. `oma-code` ligt voor in TypeScript en JavaScript. Serena ligt voor in Dart en wanneer elk soort vraag zo vaak telt als agenten ze stellen. Over alle soorten samen kan het verschil tussen beide toeval zijn. We hebben de vragen zelf geschreven. Alle cijfers en wat daaraan niet eerlijk is: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

Agents coördineren via gewone bestanden in `.agents/state/`, zonder externe dienst. Details: [Capability-providers](./capability-providers.md).

</details>

<details>
<summary><strong>Steeds beter worden</strong></summary>

- `oma skill eval` meet de lift van een skill ten opzichte van een baseline op achtergehouden taken ([skill-eval-gids](../web/docs/guide/skill-eval.md)).
- `oma emit` exporteert de `.agents/`-bron als een Agent Skills-pakket, een Agent Plugins-pakket, een Claude Code-pluginmarketplace of `AGENTS.md`.

</details>

<details>
<summary><strong>Configuratie en vangrails</strong></summary>

- Eén `.agents/oma-config.yaml` die van jou is, blijft bij updates behouden (alleen `oma update --force` zet hem terug); privé-overlays in `.local.yaml` kunnen erbovenop liggen. `language` bepaalt de antwoordtaal.
- Projectregels (backend, commit, database, debug, design en meer) laden als native rules in Claude Code en Cursor, en worden geïndexeerd in het beheerde `AGENTS.md`-blok dat voor Codex, Qwen Code en Pi wordt geschreven.
- Updates bewaren back-ups van configuratie en migraties in `.agents/backup/`; meegeleverde skills en workflows worden ter plekke vervangen, dus houd lokale wijzigingen erbuiten. `oma uninstall --dry-run` toont wat er verwijderd zou worden. `first-fluke/oma-update-action@v1` draait `oma update` in CI en opent een PR.

</details>

<details>
<summary><strong>Alle skills</strong></summary>

| Skill | Wat het doet |
|---|---|
| **oma-academic-writing** | Schrijft, herziet en controleert academische teksten |
| **oma-architecture** | Weegt architectuurafwegingen af en bepaalt modulegrenzen met ADR/ATAM/CBAM-analyse |
| **oma-backend** | Bouwt API's, authenticatie en datatoegang in Python, Node.js of Rust |
| **oma-brainstorm** | Verkent ideeën samen met jou voordat je begint met bouwen |
| **oma-db** | Ontwerpt schema's, migraties, indexes en vector stores |
| **oma-debug** | Zoekt de root cause, lost de bug op en schrijft een regressietest |
| **oma-design** | Bouwt design systems met tokens, toegankelijkheid en responsive layouts |
| **oma-dev-workflow** | Automatiseert CI/CD, releases en monorepo-taken |
| **oma-docs** | Controleert docs op gebroken verwijzingen, houdt ze in sync met codewijzigingen en signaleert vertaaldrift |
| **oma-explanation** | Zet een diff, PR, branch of onderwerp om in een zelfstandige HTML-uitleg, met een quiz bij codewijzigingen |
| **oma-frontend** | Bouwt UI in React/Next.js of Angular |
| **oma-hwp** | Leest HWP-, HWPX-, HWPML-, Word-, Excel- en PowerPoint-bestanden als Markdown |
| **oma-image** | Genereert afbeeldingen en variaties op basis van referenties, verandert één ding in een afbeelding en kan AI-providers naast elkaar vergelijken |
| **oma-market** | Onderzoekt je markt op basis van community-signalen en structureert dit met SWOT, 5F en PESTEL |
| **oma-mobile** | Bouwt mobiele apps met Flutter, React Native of native Swift |
| **oma-observability** | Routeert observability-werk over metrics, logs, traces, SLO's en incident forensics |
| **oma-orchestration** | Draait meerdere agents parallel via de CLI |
| **oma-pdf** | Converteert PDF-bestanden naar Markdown |
| **oma-pm** | Plant taken, splitst requirements op en definieert API-contracten |
| **oma-qa** | Reviewt wijzigingen op correctheid, OWASP-beveiliging, performance en toegankelijkheid |
| **oma-recap** | Vat je gespreksgeschiedenis samen in thematische werkoverzichten |
| **oma-refactor** | Refactort zonder gedragsverandering, met hotspot-targeting, karakterisatietests en kleine refactor-only stappen |
| **oma-scholar** | Doorzoekt academische literatuur en maakt Knows-paper-sidecars voor claims, bewijs en peer review |
| **oma-scm** | Beheert branches, merges, worktrees en Conventional Commits |
| **oma-search** | Routeert elke zoekopdracht naar de beste bron en meldt waar elk resultaat vandaan komt en of het daadwerkelijk is gelezen |
| **oma-security** | Scant broncode, agentskills en MCP-componenten en valideert bevindingen; pentests draaien alleen op een door de gebruiker aangeleverd en beoordeeld platform |
| **oma-skill-creation** | Schrijft en auditeert nieuwe OMA-skills |
| **oma-slide** | Genereert HTML-presentatiedecks en exporteert ze naar PDF/PNG/PPTX |
| **oma-tf-infra** | Provisioneert multi-cloud infrastructuur met Terraform |
| **oma-translation** | Vertaalt zo dat het resultaat leest alsof een moedertaalspreker het schreef |
| **oma-unslop** | Controleert en verkort teksten op productschermen en landingspagina’s. |
| **oma-video** | Genereert korte video's, uitlegvideo's en demo's via een HyperFrames-pijplijn die ook zonder sleutels werkt |
| **oma-voice** | Genereert voice-overs en transcribeert audio op het apparaat zelf |

</details>

<a id="works-with"></a>
## Werkt met

Installatiedoelen: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode en ZCode. Koppel een runtime die je hebt overgeslagen met `oma link <vendor>`. Runtimes verschillen in de hooks die ze bieden; de volledige matrix staat in [Ondersteunde agents](./SUPPORTED_AGENTS.md).

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md) voegt een zijbalkpaneel en command-palette-acties toe (Orca 1.4.197+ met experimentele plugins).
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md) koppelt OMA-controles via een Cordis-plugin. Het heeft `oma` in je `PATH` nodig.

<details>
<summary>Runtime-logo's (installatiedoelen plus Amp en DeepSeek Harness)</summary>

native = oma schrijft de eigen configuratiebestanden van de runtime; adapter = oma voegt ook hook- of agent-shims toe. Amp leest `.agents/skills/` zelf en is geen installatiedoel.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>native SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>native dispatch</sub>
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
<sub>native compatibel</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>native compatibel</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>leest .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>native + adapter</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>native hooks</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>native hooks + agents</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& meer</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Verschillen tussen hosts: welke runtimes keyworddetectie en de Stop-gate krijgen</summary>

| Runtime | Keyworddetectie | Stop-gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | ja | ja |
| Cursor | ja | ja (komt terug als vervolgbericht) |
| Antigravity | ja | ja (draait handlers via bun, niet via de `oma`-wrapper) |
| OpenCode, Pi | ja | best-effort (Pi heeft een build met `agent_settled` nodig) |
| Kiro | ja | nee: Kiro negeert de uitvoer van de Stop-hook |
| CommandCode | geen prompt-hook | ja |
| GitHub Copilot | deels: Copilot negeert de tekst van de prompt-hook | ja |
| Hermes, ZCode | geen hooks | geen hooks |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Modellen per agent</summary>

`model_preset` in `.agents/oma-config.yaml` bepaalt welk model elke agentrol gebruikt. De standaardwaarde, `auto`, volgt de eigen agent- en modelinstellingen van de draaiende runtime.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` gebruikt Claude voor architecture, QA, PM en docs, en Codex `gpt-6.1-terra` voor implementatierollen, dus het heeft zowel Claude Code als Codex CLI nodig.
- `free` loopt via een FreeLLMAPI-gateway en heeft `FREELLM_API_KEY` plus een draaiende server nodig.
- `kiro` staat niet in het installermenu; stel het in het configuratiebestand in.
- `oma doctor --profile` print het opgeloste model voor elke rol.
- Volledige gids: [Modellen per agent](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>Heb ik elke skill nodig?</strong></summary>

Nee. Zie [Skillpresets](#install); `All` is de veilige standaardkeuze.

</details>

<details>
<summary><strong>Hoe weet ik of het werkt?</strong></summary>

`oma doctor` toont de geïnstalleerde skills en waarschuwt als hooks `oma` niet kunnen vinden. Tijdens een persistente workflow toont `oma state list` de actieve sessie en `oma state get <sid>` de gate-events daarvan. Het waarschuwt ook als de CLI ouder is dan de assets van het project.

</details>

<details>
<summary><strong>Kost het meer tokens?</strong></summary>

Meestal wel. Skills worden alleen geladen als een taak ze nodig heeft, maar multi-agent workflows en reviews in verse context kosten meer. In de [proef met één prompt](../benchmarks/README.md) kostte een build met oma 1.7x tot 3.5x zoveel als kale Claude Code.

</details>

<details>
<summary><strong>De Stop-hook blijft blokkeren. Hoe kom ik eruit?</strong></summary>

Stuur "stop", "cancel" of "workflow done" als volledig bericht (de andere ondersteunde talen werken ook), of verwijder `.agents/state/<workflow>-state-<sid>.json`. Doe je geen van beide, dan stopt hij vanzelf met blokkeren na 5 blokkades zonder bericht van jou en wordt de workflow als mislukt vastgelegd.

</details>

<details>
<summary><strong>Hoe update of verwijder ik het?</strong></summary>

`oma update` ververst skills, workflows en hooks en behoudt je configuratie (`--with-new-skills` voegt skills toe die nieuw zijn in de release; `oma update mcp` laat je de browser-MCP opnieuw kiezen). `oma uninstall --dry-run` toont wat er verwijderd zou worden; `oma uninstall` verwijdert het en behoudt `oma-config.yaml`, `mcp.json` en skills die je zelf hebt geschreven. Meer oplossingen: [Troubleshooting](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>Wat laat oh-my-agent over aan het model?</strong></summary>

Plannen en het kiezen van de volgende stap blijven bij het model van je agent; oma heeft geen vaste workflowgraaf. Wat oma buiten het model afdwingt: tool-guardrails (secret- en search-guards), budgetten, retry- en stoplimieten, een event log en, als je een gate instelt, een stop die wacht tot je eigen checks slagen.

</details>

## Meer informatie

- **[Docs-site](https://first-fluke.github.io/oh-my-agent/)**: gidsen, tutorials en CLI-referentie. Begin met [Snel starten](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) en [Installatie](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Waarom oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: wanneer je het kiest en welke trade-offs erbij horen
- **[Benchmarkrapport](../benchmarks/README.md)**: proefbuilds met oma, kale Claude Code, superpowers, ECC en oh-my-claudecode op één prompt, met methode, scores, screenshots en kanttekeningen
- **[Ondersteunde agents](./SUPPORTED_AGENTS.md)**: ondersteuningsmatrix over runtimes heen
- **[Uitgebreide documentatie](./AGENTS_SPEC.md)**: technische spec en architectuur
- **[Capability-providers](./capability-providers.md)**: `oma-code`, Serena, en experimentele configuratie, routing en beperkingen van Gortex en Honcho

> Geef het project een ster op GitHub.
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Startertemplate: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## Referenties

<details>
<summary>Onderzoek waarop dit voortbouwt (6 papers)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## Licentie

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
