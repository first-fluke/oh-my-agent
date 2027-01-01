---
title: Projectstructuur
description: Een lezersgerichte kaart van een oh-my-agent-installatie met de SSOT onder .agents/, representatieve skillresources, workflows, ingecheckte agentdefinities, runtimestatus, integratielagen voor vendors en de structuur van de bronrepository.
---

# Projectstructuur

Na de installatie van oh-my-agent krijgt je project twee kernbomen: `.agents/` (de single source of truth, inclusief de coördinatiestore `.agents/state/memories/`) en runtime-integratielagen (zoals `.claude/`, `.cursor/` en `.codex/`).

---

## Representatieve directorystructuur

De boom hieronder toont de gedeelde resources en representatieve domeinskills in detail. Weggelaten skills volgen hetzelfde patroon met `SKILL.md` plus optionele `resources/`, `stack/` of een skillspecifieke directory. Beschouw de live `.agents/`-boom als leidend wanneer een gegenereerd of optioneel bestand ontbreekt.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: de Source of Truth {#agents-the-source-of-truth}

Dit is de kernmap. Alles wat agenten nodig hebben, staat hier. Het is de enige map die ertoe doet voor het gedrag van agenten. Alle andere mappen worden hiervan afgeleid.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: centraal configuratiebestand met:
- `language`: code voor de antwoordtaal (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: tijdstempelformaat (`ISO`, `US` of `EU`; standaard `ISO`)
- `timezone`: IANA-tijdzone-identificator; weggelaten waarden gebruiken de tijdzone van het systeem
- `model_preset`: actieve sleutel voor de modelpreset (`auto` als standaard, of een vaste ingebouwde preset)
- `providers`: capability-providers voor docs, web, code-intelligence en semantic memory
- `auto_update_cli`: CLI automatisch op de achtergrond bijwerken (standaard `true`, uitschakelen met `false`)
- `telemetry`: opt-in voor telemetrie van vendors (standaard `false`)
- `mcp.devtools_browsers`: optionele browserlijst; als de sleutel ontbreekt, blijven bestaande vermeldingen behouden
- `agents`: gedeeltelijke overschrijvingen per agent (alleen objecten van het type `AgentSpec`)
- `models`: door de gebruiker gedefinieerde modelslugs

Deze lijst behandelt de meest gebruikte sleutels. Zie de [configuratiereferentie](../guide/configuration-reference.md) voor de ondersteunde sleutels, hun types en standaardwaarden, en [oma-config-semantiek](../guide/oma-config-semantics.md) voor hoe de bestanden `oma-config.yaml` en de lokale overlay worden gecombineerd.

### skills/

Hier staat de skillkennis. Hier staan de skilldirectories plus gedeelde `_shared`-resources; de preset `all` wordt afgeleid van de live skillboom.

**`_shared/`**: resources die alle agenten gebruiken:
- `core/`: uitvoeringsbeleid, regels voor code-intelligence, routering, context loading, clarification protocol, testaanpak en API-contracttemplates
- `runtime/`: memoryprotocol, event-specificatie en result contract
- `conditional/`: experimenten en lessen en diagram-engine (alleen geladen wanneer geactiveerd)

**`oma-{skill}/`**: elke directory per skill bevat:
- `SKILL.md`: Laag 1, geladen wanneer de skill wordt gerouteerd. Bevat identiteit, routering en kernregels.
- `resources/`: Laag 2, on demand geladen. Bevat uitvoeringsprotocollen, voorbeelden, checklists, foutoplossingshandleidingen, techstacks, snippets en templates.
- Sommige skills hebben extra subdirectories: `stack/` (de backendvariant die bij de installatie is gekozen, of referenties die `/stack-set` genereert), `variants/` (de meegeleverde stackreferenties; een skill die zonder gekozen variant is geïnstalleerd, behoudt zijn `variants/`-map en leest de bijbehorende variant) en skillspecifieke scripts/configuratie.

**`{workflow}/`**: Eén map per OMA-workflow (`SKILL.md` met `disable-model-invocation: true` en `metadata.oma-kind: workflow`, plus optioneel `resources/` voor `oma-mode` en `ultrawork`). Omdat `SKILL.md` een echt bestand is, toont elke host, inclusief Codex en Antigravity, de workflow natief zonder duplicaten. OMA telt workflowmappen niet mee als skills.

### workflows/ (optioneel, eigen workflows) {#workflows}

OMA levert zijn ingebouwde workflows onder `.agents/skills/{workflow}/SKILL.md`. Als je eigen projectworkflows als losse Markdown-bestanden in `.agents/workflows/{name}.md` bewaart, blijft `oma link` ze koppelen naar `.agents/skills/{name}/SKILL.md` en blijven ze behouden bij updates en de-installaties.

Persistente workflows: `oma-mode`, `work` en `ultrawork`.
Niet-persistente workflows omvatten `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` en `video`.

### agents/

De subagentdefinitiebestanden worden gebruikt bij het spawnen via de Agent-tool van Claude Code of via de CLI, plus instellingen per vendor in `variants/`. Elk bestand bevat:
- Frontmatter: `name`, `description`, `skills` (welke skill moet worden geladen)
- Verwijzing naar het uitvoeringsprotocol (result contract en rungebonden resultaatbestand)
- Architectuuroverzicht
- Genummerde domeinspecifieke regels
- De verklaring: "Never modify `.agents/` files"

### plan-\{sessionId\}.json

Wordt gegenereerd door de workflow `/plan` en bevat het gestructureerde plan met taken, agenttoewijzingen, prioriteiten, afhankelijkheden en acceptatiecriteria. `/work` gebruikt dit plan. Het bijbehorende leesbare overzicht staat in `docs/plans/work/{NNN}-{name}.md` (levenscyclus via het veld `Status`). Bewaarde voorstellen voor een aanpak en beslissingen staan in `docs/decisions/{NNN}-{name}.md`.

### state/

Actieve statusbestanden voor persistente workflows. Deze JSON-bestanden bestaan alleen zolang een persistente workflow draait. Als je ze verwijdert (of "workflow done" zegt), deactiveer je de workflow.

De subdirectory `state/memories/` is de canonieke store voor coördinatiegeheugen: sessiestatus van de orchestrator, taakbord, voortgangs- en resultaatbestanden per agent, sessiemetrics en kostentelemetrie. De CLI zoekt hier eerst (oudere projecten vallen terug op de legacy-directory `.serena/memories/`). Zie [.agents/state/memories/: runtimestatus](#agentsstatememories-runtime-state) hieronder.

### results/

Agentresultaatbestanden. Voltooide agenten maken ze aan met status (completed/failed), samenvatting, gewijzigde bestanden en een checklist met acceptatiecriteria. De orchestrator leest ze tijdens het verzamelen.

### mcp.json

MCP-serverconfiguratie met:
- Serverdefinities (`oma-code` enzovoort)
- Geheugenconfiguratie: `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (namen van lees-, schrijf- en edit-tools)

---

## .claude/: IDE-integratie

Deze directory verbindt oh-my-agent met Claude Code en andere IDE's.

### settings.json

Registreert hooks en permissies voor Claude Code. Elke hookgebeurtenis gebruikt nu de canonieke ABI `oma hook run`:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

De entry `statusLine` blijft op een direct `bun`-pad staan (hot-path voor rendering) en wordt niet via `oma hook run` gerouteerd.

### hooks/

De directory `hooks/` van een vendor bevat **alleen de bestanden die daar tijdens runtime iets uitvoert of leest**. De handlerketen zelf (keyword detection, persistent mode, skill injection, …) draait in-process in het `oma`-binary via `oma hook run`; handlerbestanden met extensie `.ts` worden tijdens het bouwen in de CLI gebundeld en worden NIET naar vendor-directories gematerialiseerd.

**`oma-hook.sh`**: gegenereerd wrapper-script dat door `oma link`/`oma install`/`oma update` wordt geschreven. Elk hookevent van een vendor gaat via dit bestand. De resolutievolgorde tijdens runtime is: `$OMA_BIN` (expliciete override) → `command -v oma` (PATH) → bekende installatiedirectories zoals `$HOME/.bun/bin` en `$HOME/.local/share/mise/shims` (agenten die via een GUI starten erven een minimale PATH) → `exit 0` (fail-open, blokkeert de agent nooit). Er worden geen machinespecifieke waarden in het script geschreven, dus het bestand is byte-identiek voor elke ontwikkelaar en veilig om te committen. Het geeft `"$@"` ongewijzigd door, zodat de argumenten `--vendor`, `--event` en `--matcher` onveranderd bij `oma hook run` aankomen.

**`hud.ts`**: rendert de `[OMA]`-indicator in de statusbalk met modelnaam, contextgebruik (kleurgecodeerd: groen/geel/rood) en actieve workflowstatus. Wordt rechtstreeks onder `statusLine` geregistreerd (niet via `oma hook run`) om de renderlatentie op het hot path laag te houden.

**`filter-test-output.sh`**: Shellfilter dat ruisrijke testrunner-uitvoer inkort. De in-process test-filterhandler herschrijft herkende Bash-testcommando's zodat ze door de kopie in `.agents/hooks/core/` van het project lopen, of van de globale installatie (`~/.oma`) wanneer het project er geen heeft. Het opencode-npm-pakket en de Command Code-mod gebruiken de kopie die ze zelf meeleveren.

#### Waar de handlerlogica werkelijk staat

De handlerbronnen zijn de SSOT in `.agents/hooks/core/` en draaien in-process via `oma hook run`:

**`keyword-detector.ts`**: pure handler (`run(input, ctx): HandlerResult | null`) voor keyword detection. De logica:
1. Saniteert de invoer (verwijdert codeblokken, geciteerde strings en geplakte system-echo-blokken)
2. Vergelijkt de opgeschoonde invoer met trigger-`keywords`
3. Controleert informatieve patronen in een venster van 60 tekens rond elke match, en of de zin de workflow aanroept (`workflow-call.ts`)
4. Geeft een `context`-resultaat terug dat `[OMA WORKFLOW: ...]` injecteert


**`persistent-mode.ts`**: pure handler (`run()`) die actieve statusbestanden in `.agents/state/` controleert en persistente workflowuitvoering opnieuw afdwingt. Wordt bij `Stop`-events in-process aangeroepen via `oma hook run`.

**`scm-guard.ts`**: Pure handler (`run()`) op `PreToolUse` (Bash-/shelltools) die `git add`, `git stage` en `git commit -a` weigert wanneer ze een vermoedelijk geheim bestand zouden stagen. Handhaaft `scm.forbidden_patterns` minus `scm.allowed_exceptions` uit `.agents/oma-config.yaml` (ingebouwde standaardwaarden wanneer ze ontbreken); `*.env.schema` (Varlock) is altijd toegestaan. Draait vóór `test-filter` in de keten voor claude, codex, cursor, grok, kimi, kiro en qwen, en in de opencode-bridge (`tool.execute.before` gooit een fout om te blokkeren) en pi-bridge (`tool_call` retourneert `{ block: true, reason }`); een commando met het voorvoegsel `OMA_SCM_ALLOW_SECRETS=1` omzeilt de guard na uitdrukkelijke goedkeuring van de gebruiker. Breed stagen (`git add -A`, `git add .`, `git add <folder>`) wordt niet geblokkeerd omdat het breed is, want die regel hangt af van toestemming die de hook niet kan waarnemen. De guard vraagt Git welke nieuwe of gewijzigde bestanden zouden worden gestaged en blokkeert alleen als een daarvan overeenkomt. Een zoekopdracht, een `echo` of een commitbericht dat zo'n commando alleen citeert blijft ongemoeid. Dezelfde handler weigert `git commit` zolang een subagent van de sessie nog draait, omdat een pre-commit-hook die niet-gestagede wijzigingen stasht de lopende bewerkingen van de subagent kan weggooien. Open subagents komen uit de `SubagentStart`- / `SubagentStop`-hooks van de host (Claude Code, Codex, Copilot) en staan per bestand onder `.agents/state/open-subagents/`; een start zonder stop verloopt na twee uur, en twee soorten agenten worden genegeerd: de ingebouwde alleen-lezen `Explore` en `Plan`, en in Claude Code een subagent van de sessie waarvan de definitie `Write`, `Edit`, `NotebookEdit` en `Agent` wegneemt (de reviewers). Een commit met het voorvoegsel `OMA_SCM_ALLOW_BUSY=1` omzeilt de controle nadat de gebruiker heeft bevestigd dat de agenten de werkboom niet bewerken.

**`code-intelligence-guard.ts`**: Pure handler (`run()`) op `PreToolUse` die de regel "Code Search" mechanisch afdwingt. Zolang `providers.code_intelligence` oplost naar `oma-code`, `gortex` of `serena` en `providers.code_intelligence_guard` niet `off` is, weigert deze native zoektools (`Grep`, `Glob` in Claude Code) en shellcommando's die het project alleen doorzoeken (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), en noemt de weigeringsreden de providertool die in plaats daarvan gebruikt moet worden (voor `oma-code`: `code_search`, `code_files` of `code_symbols`). Wanneer een commando ook ander werk doet, zoals `npm test && grep -rn total src`, zou een weigering dat werk kosten. Daarom wordt het commando uitgevoerd en krijgt de agent een korte hint met de tool voor de volgende zoekopdracht. Een bestand lezen telt als ander werk; `cd`, `echo` of `| head` niet. De guard leest de volledige commandoregel, inclusief lussen, groepen, `$(…)` en `bash -c '…'`. Niet-recursieve `grep` (pipefilters, losse bestanden), `rg` dat een pipe filtert, een zoekopdracht in alleen met naam genoemde bestanden, een zoekopdracht waarvan de uitvoer naar een ander programma of een bestand gaat (`| xargs sed -i`, `> list.txt`), `find` zonder naampredicaat en leesacties blijven altijd ongemoeid. Geregistreerd direct na `scm-guard` voor claude, codex, cursor, grok, kimi, kiro en qwen; het installatieprogramma voegt de matchers van de keten samen, zodat Claude's `PreToolUse`-vermelding `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell` wordt.

**`role-guard.ts`**: pure handler (`run()`) op `PreToolUse` die een subagent binnen de grenzen van zijn rol houdt, op de hosts die de rol in het event noemen (Claude Code en Codex). De handler weigert wijzigingen aan het project door `qa-reviewer`, `design-reviewer`, `judge` en `research-explorer`, en wijzigingen aan `.agents/` door elke rol die de installatie definieert. `.agents/results/`, `.agents/state/`, de notitiemap uit `.agents/mcp.json` en bestanden buiten het project blijven toegestaan. Waar `.agents/` de bron is en niet is geïnstalleerd (`_version.json` heeft geen `mode`), mag het worden bewerkt. De guard leest de paden van de bewerkingstools en van `apply_patch`; een bestand dat een shellcommando schrijft, wordt niet gezien. `role_guard.enabled: false` zet de guard uit.

**`triggers.json`**: de mapping van keywords naar workflows, statisch ingebouwd in het `oma`-binary tijdens het bouwen (bron: `.agents/hooks/core/triggers.json`). Definieert:
- `workflows`: map van workflownaam naar `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` bevat de namen die de workflow starten.
- `informationalPatterns`: frases die vragen aanduiden (worden uitgefilterd bij automatische detectie)

Taalonderdelen in `keywords` en `informationalPatterns` volgen deze conventie:
- `*`: universeel/Engels.
- `en`: functioneel gelijk aan `*`.
- `ko`/`ja`/`zh`/enzovoort: taalspecifieke formuleringen.

Elke sectie wordt altijd geladen; de instelling `language` in `.agents/oma-config.yaml` bepaalt alleen de antwoordtaal. Woordgrenzen hangen af van het keyword zelf: ASCII-keywords matchen hele woorden, keywords met niet-ASCII-tekst matchen als substrings.

#### Een handlerketen afzonderlijk debuggen

Je kunt elke handlerketen met een echte payload uitvoeren zonder de live agentsessie te starten:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` eindigt altijd met 0 (fail-open). Lege stdout betekent dat de keten voor dat event niets deed. De JSON in het vendordialect (of gewone tekst voor kiro-prompts) wordt naar stdout geschreven wanneer een handler wordt geactiveerd.

#### Installaties ouder dan oma 8.43.0 upgraden {#migration-from-pre-019-installs}

Installaties ouder dan oma 8.43.0 met oude entries als `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` worden automatisch gemigreerd wanneer je opnieuw `oma install`, `oma update` of `oma link` uitvoert. De installer gebruikt vervanging op basis van markers: alleen door OMA beheerde hookgroepen (herkend aan hun `name`/`command`-patronen) worden vervangen; hookgroepen die je zelf hebt toegevoegd blijven in hun oorspronkelijke volgorde behouden. Het `statusLine`/HUD-pad verandert niet. De in-process bridge van pi wordt niet beïnvloed. Zie `apps/cli/commands/hook/command.ts` voor de routerimplementatie en `apps/cli/platform/hooks-composer/` voor de materialisatielogica per vendor.

### skills/

Symlinks naar elke skill en beschikbare workflow in `.agents/skills/`. Claude Code leest alleen deze map; `.agents/` blijft de enige bron van waarheid. De meeste andere tools lezen `.agents/skills/` zelf en hebben zo'n map niet nodig.

### agents/

Subagentdefinities in het formaat voor de Agent-tool van Claude Code, gegenereerd uit `.agents/agents/`. Ze verwijzen naar de skillbestanden.

---

## .agents/state/memories/: runtimestatus {#agentsstatememories-runtime-state}

Hier schrijven agenten hun voortgang tijdens orchestratiesessies. Dit is de canonieke store voor coördinatiegeheugen; de CLI zoekt hier eerst en valt terug op de legacy-directory `.serena/memories/` voor projecten die vóór de verhuizing zijn gemaakt. Sessies en taakborden bevatten de sessie-ID; voortgangs- en resultaatbestanden bevatten agent, taak, run en sessie-ID.

| Bestand | Eigenaar | Doel |
|------|-------|---------|
| `task-board-{sessionId}.md` | Orchestrator | Taaktoewijzingen: agent, taak, prioriteit, status, afhankelijkheden |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Die run | Een regel wanneer er iets is veranderd: een voltooid deel, een blokkade, een andere aanpak |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Die run | Einduitvoer: voltooiingsstatus, samenvatting, gewijzigde bestanden, acceptatiecriteria |
| `session-metrics.md` | Orchestrator | Wezenlijke correcties en experiment-evidence |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Regels met evidence voor daadwerkelijke experimenten |
| `lessons-{sessionId}.md` | Orchestrator | Lessen onderbouwd met experiment-evidence (conditioneel) |
| `session-work-{sessionId}.md` | Work-workflow | Sessiestatus voor Work |
| `session-ultrawork-{sessionId}.md` | Ultrawork-workflow | Fasebewaking voor Ultrawork |
| `session-oma-mode-{sessionId}.md` | oma-mode-workflow | Criteria, iteratieverslagen en judge-resultaten voor één run |
| `session-cost-{sessionId}.md` | Systeem | Kostenregistratie voor spawns in de sessie |
| `archive/metrics-{date}.md` | Systeem | Gearchiveerde sessiemetrics (bewaartermijn 30 dagen) |

Paden naar memorybestanden en toolnamen kun je configureren in `.agents/mcp.json` via `memoryConfig`.

---

## Structuur van de oh-my-agent-bronrepository

Werk je aan oh-my-agent zelf (en gebruik je het niet alleen), dan is de repository een monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

In de bronrepository mogen `.agents/`-wijzigingen worden aangebracht (dit is de SSOT-uitzondering voor de bronrepository zelf). De regels van `.agents/` die verbieden deze directory te wijzigen, gelden voor consumentenprojecten en niet voor de oh-my-agent-repository.

Ontwikkelcommando's (uitvoeren vanuit de repositoryroot):
- `bun run test`: CLI-tests (vitest)
- `bun run lint`: lint de CLI- en web-workspaces
- `bun run build`: CLI-build
- `bun run typecheck`: typecheck de CLI en web
- Commits moeten het conventionele commitformaat volgen (afgedwongen door commitlint)

---

## Zie ook

- [Workflows](./workflows.md): wat elke workflow onder `.agents/skills/` doet
- [Parallelle uitvoering](./parallel-execution.md): hoe rungebonden geheugenbestanden ontstaan
- [Globale installatie](../guide/global-install.md): projectmodus en globale modus
- [Configuratiereferentie](../guide/configuration-reference.md)
- [oma-config-semantiek](../guide/oma-config-semantics.md)
- [Probleemoplossing](../guide/troubleshooting.md)
- [Woordenlijst](../getting-started/glossary.md)
