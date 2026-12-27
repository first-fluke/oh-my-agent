---
title: Introductie
description: Een uitgebreid overzicht van oh-my-agent, het multi-agent-orchestratieframework dat AI-codeerassistenten omzet in gespecialiseerde engineeringteams met skillpakketten, subagentdefinities, progressief laden van skills en portabiliteit tussen IDE's.
---

# Introductie

oh-my-agent is een multi-agent-orchestratieframework voor AI-aangedreven IDE's en CLI-tools. In plaats van voor alles op één AI-assistent te vertrouwen, routeert oh-my-agent werk langs skillpakketten en canonieke dispatchrollen. Ingecheckte subagentdefinitiebestanden, één per rol, leveren herbruikbare persona's voor implementatie, review, planning, debugging, documentatie, onderzoek en infrastructuur. `research-explorer.md` wordt gekoppeld aan de canonieke rol `explore`.

OMA biedt mechanische controles wanneer je ze aanroept of een workflow selecteert die ze bevat. `oma verify agent <agent-type>` voert de controles uit voor het geselecteerde agenttype; `/oma-mode` voegt een [judge](./glossary.md#judge)-lus over voltooiingscriteria toe; ingeschakelde Stop-hooks van vendors (de [stop gate](./glossary.md#stop-gate)) kunnen een workflow openhouden terwijl de geconfigureerde controles draaien. Alleen skills laden stelt geen acceptatie vast en een gewone prompt voert niet automatisch elke workflowgate uit. Gebruik de acceptatiecriteria van de workflow en de resulterende bestanden om te bepalen wat voltooid is.

Het volledige systeem staat in een draagbare `.agents/`-directory binnen je project. Schakel tussen Claude Code, Codex CLI, Antigravity CLI of IDE, Cursor, OpenCode en andere ondersteunde tools; je agentconfiguratie reist met je code mee.

Begin met [Een setup kiezen](./choose-setup.md): laad één skill voor een taak in je huidige agent, kies een runtime-skillpreset voor hooks en workflows, of installeer de Claude Code-plugin. Tijdelijk laden van een skill levert instructies en ondersteuningsbestanden; afhankelijkheden van de CLI, projectregels en externe services blijven expliciet. Een runtime-installatie maakt de [SSOT](./glossary.md#ssot) en vendorintegraties aan.

Gebruik [Snel starten](./quick-start.md) voor een eerste taak en de waargenomen controles. `oma doctor` controleert een runtime-installatie; [Belangrijke standaardinstellingen](./important-defaults.md) legt de providers en configuratie uit. Ga naar `/work` wanneer coördinatie nodig is en de skills waarnaar het verwijst zijn geïnstalleerd.

---

## Het multi-agentparadigma

Traditionele AI-codeerassistenten behandelen frontend, backend, database, beveiliging en infrastructuur vaak vanuit één promptcontext. Dat kan leiden tot:

- **Contextverdunning**: kennis voor elk domein laden verspilt contextvensterruimte
- **Onduidelijk eigenaarschap**: een taak over meerdere domeinen heeft geen expliciete grens voor elk onderdeel
- **Handmatige coördinatie**: voor complexe features over meerdere domeinen moeten de host of de gebruiker handoffs kiezen

OMA wijst domeinen toe aan skills en routeert taakwerk naar agenten:

1. **Elke skill heeft een primair domein.** De frontend-skill kent React/Next.js, shadcn/ui, TailwindCSS v4 en FSD-lite-architectuur. De backend-skill kent het Repository-Service-Router-patroon, geparametriseerde queries en JWT-authenticatie. Domeinen kunnen elkaar aan grenzen overlappen; gebruik daarom de acceptatiecriteria van de taak om te bepalen wanneer een tweede skill of een coördinerende workflow nodig is.

2. **Agenten kunnen parallel draaien.** Terwijl een backend-agent een API bouwt, kan een frontend-agent in zijn eigen workspace werken. De orchestrator coördineert via duurzame bestanden en receipts die aan een run zijn gekoppeld.

3. **Kwaliteitsrichtlijnen zijn ingebouwd.** Skills bevatten domeinchecklists, foutoplossingshandleidingen en [charter](./glossary.md#charter)-regels. Charter preflight beperkt de scope voordat code wordt geschreven; QA-review draait wanneer de geselecteerde workflow die bevat of wanneer je erom vraagt.

---

## De huidige catalogus: skills, definities, workflows

De catalogus scheidt drie zaken die gemakkelijk door elkaar raken:

- **[Skills](./glossary.md#skill)** zijn de domeinkennis-pakketten onder `.agents/skills/*/SKILL.md`. Ze routeren vanuit natuurlijke taal en laden hun resources progressief.
- **[Agentdefinities](./glossary.md#agent-definition)** zijn de bestanden onder `.agents/agents/`. Ze leveren vendor-native subagentpersona's en verwijzen naar één of meer skills.
- **[Workflows](./glossary.md#workflow)** zijn de procesdefinities onder `.agents/skills/<name>/SKILL.md` (`metadata.oma-kind: workflow`). `oma-mode`, `work` en `ultrawork` zijn [persistent](./glossary.md#persistent-workflow); de overige draaien tot een rapport en houden geen persistente modus actief.

De onderstaande secties behouden de gedetailleerde skillcatalogus. Wanneer een naam of beschrijving verandert, is de live frontmatter van `SKILL.md` leidend.

De ingecheckte definitiebestanden dekken de runtime-rollen, één bestand per rol: `research-explorer.md` wordt gekoppeld aan `explore`, en de andere definitiebestanden worden gekoppeld aan de benoemde rollen in [Agenten](../core-concepts/agents.md).

### Ideevorming, architectuur en planning

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-brainstorm** | Ideevorming met design als uitgangspunt | Verkent gebruikersintentie, stelt 2-3 benaderingen met afwegingsanalyse voor en maakt ontwerpdocumenten voordat code wordt geschreven. De workflow `/brainstorm` doorloopt 7 stappen: Context, Vragen, Benaderingen, Ontwerp, Blinde review, Documentatie (`docs/decisions/`), Overgang naar `/plan`. |
| **oma-architecture** | Specialist in systeemarchitectuur | Grenzen tussen modules, services en eigenaarschap, afwegingsanalyse en synthese van stakeholders. Methodes: diagnostische routering, design-twice-vergelijking, risicoanalyse in ATAM-stijl, prioritering in CBAM-stijl en beslisrecords in ADR-stijl. Standaard kostenbewust. |
| **oma-pm** | Productmanager | Ontleedt requirements in geprioriteerde taken met afhankelijkheden. Definieert API-contracten. Levert `.agents/results/plan-{sessionId}.json` op als overdracht voor de orchestrator; de orchestrator maakt het taakbord aan en beheert het. Ondersteunt ISO 21500-concepten, ISO 31000-risicokaders en ISO 38500-governance. |

### Implementatie

| Agent | Rol | Techstack en resources |
|-------|------|----------------------|
| **oma-frontend** | UI/UX-specialist | React, Next.js, TypeScript, TailwindCSS v4, shadcn/ui en FSD-lite-architectuur. Libraries: luxon (datums), ahooks of @mantine/hooks (hooks), es-toolkit (utils), Jotai/Zustand (clientstate), TanStack Query via door orval gegenereerde hooks (serverstate), @tanstack/react-form + Zod (formulieren), better-auth (auth) en nuqs (URL-state). Resources: `execution-protocol.md`, `tech-stack.md`, `tailwind-rules.md`, `snippets.md`, `angular-rules.md`, `error-playbook.md` en `checklist.md`. |
| **oma-backend** | API- en serverspecialist | Clean architecture (Router-Service-Repository-Models). Stack-onafhankelijk; detecteert Python/Node.js/Rust/Go/Java/Elixir/Ruby/.NET uit projectmanifesten. JWT + Argon2id voor auth. Meegeleverde presets: Python (Litestar met SQLAlchemy 2 (async) via Advanced Alchemy, msgspec-modellen, ingebouwde JWT-auth), Node.js (NestJS + Prisma, getest met Vitest) en Rust (Axum + SQLx); een project dat met de eerdere FastAPI-preset is geïnstalleerd behoudt FastAPI. Resources: `execution-protocol.md`, `orm-reference.md`, `checklist.md`, `error-playbook.md`, plus de stackreferentie (`stack/` indien aanwezig, anders de bijbehorende `variants/<language>/`). Ondersteunt `/stack-set` voor het genereren van taalspecifieke `stack/`-referenties. |
| **oma-mobile** | Cross-platform mobile | Flutter, Dart, Riverpod/Bloc voor state management, Dio met interceptors voor API-aanroepen en GoRouter voor navigatie. Clean architecture: domain-data-presentation. Material Design 3 (Android) + iOS HIG. Doel: 60fps. Ondersteunt ook React Native, native Swift iOS (SwiftUI + `@Observable` op iOS 17+, Apple's `swift-openapi-generator` voor API-clients, projectindeling `App/Core/Features/Shared`) en native Kotlin Android (Jetpack Compose, Hilt, gegenereerde `*Api`-clients via Ktor). Resources: `execution-protocol.md`, `tech-stack.md`, `checklist.md`, `error-playbook.md`; de `stack.yaml`, `tech-stack.md` en `snippets.md` (scherm-, state-, datalaag- en API-patronen) van elk platform staan in `variants/<platform>/`. De skill leest `stack/` wanneer `/stack-set` dit heeft gegenereerd, en anders de bijbehorende variant. |
| **oma-db** | Databasearchitectuur | Modellering van SQL-, NoSQL- en vectordatabases. Schemaontwerp (standaard 3NF), normalisatie, indexering, transacties, capaciteitsplanning en back-upstrategie. Ondersteunt ontwerp met aandacht voor ISO 27001/27002/22301. Resources: `execution-protocol.md`, `document-templates.md`, `anti-patterns.md`, `vector-db.md`, `migration-playbook.md`, `query-tuning.md`, `iso-controls.md`, `checklist.md`, `error-playbook.md` en `examples.md`. |

### Design

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-design** | Visueel systeem en ontwerprichting | Definieert of beoordeelt een visueel systeem, `DESIGN.md` of een redesignrichting: beslissingen over typografie, layout, kleur, motion en interactie. Bepaalt de ontwerpintentie van het project en laadt één externe designskill per bewerking (Interface Design voor productinterfaces, Impeccable voor kritiek, audit en polish, Taste voor overige web-artdirection); taken die uitsluitend over documentatie en tokencontracten gaan blijven lokaal. Behoudt het bestaande merk, de stack en de CJK-lettertypedekking, met WCAG AA als standaarddoel voor toegankelijkheid. Vraagt alleen naar een wezenlijke openstaande keuze en presenteert alternatieve richtingen alleen wanneer een keuze nog openstaat. Schrijft geen implementatiecode; draagt over aan `oma-frontend` of `oma-mobile`. Optionele Stitch- en getdesign-invoer. Resources: `execution-protocol.md`, `external-design-skills.md`, `product-interface-review.md`, `redesign-protocol.md`, `design-md-spec.md`, `design-tokens.md`, `data-grid.md`, `asset-strategy.md`, `getdesign-fetcher.md`, `stitch-integration.md`, `checklist.md` en `error-playbook.md`. |

### Infrastructuur, DevOps en observability

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-tf-infra** | Infrastructure-as-code | Multi-cloud Terraform (AWS, GCP, Azure, Oracle Cloud). OIDC-first-auth, least-privilege-IAM, policy-as-code (OPA/Sentinel) en kostenoptimalisatie. Ondersteunt ISO/IEC 42001 AI-controls, ISO 22301-continuïteit en ISO/IEC/IEEE 42010-architectuurdocumentatie. Resources: `multi-cloud-examples.md`, `cost-optimization.md`, `policy-testing-examples.md`, `iso-42001-infra.md` en `checklist.md`. |
| **oma-dev-workflow** | Taakautomatisering voor monorepo's | mise task runner, CI/CD-pipelines, databasemigraties, releasecoördinatie, git hooks en pre-commitvalidatie. Configureert ook taalspecifieke tools voor linten, formatteren en typechecken, plus commitlint. Resources: `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md` (migraties, generatie van API-clients, i18n-builds), `release-coordination.md` en `troubleshooting.md`. |
| **oma-observability** | Intentgebaseerde observability-router | MELT+P-signaaldekking (metrics/logs/traces/profiles/cost/audit/privacy), transporttuning (UDP/MTU, OTLP gRPC versus HTTP, Collector-topologie en sampling), W3C Trace Context-propagatie, SLO-beheer en burn-rate-alerts, incidentforensiek (lokalisatie in 6 dimensies) en meta-observability (self-health, kloksynchronisatie, cardinaliteit en retentie). Resources laden op basis van hun triggers; Fluentd, Fluent Bit of de OTel Collector wordt gekozen op basis van workload-, plugin- en operationele vereisten. |

### Kwaliteit en debugging

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-qa** | Quality assurance | Security-audit (OWASP Top 10), prestatieanalyse, toegankelijkheid (WCAG 2.2 AA) en codekwaliteitsreview. Ernst: CRITICAL/HIGH/MEDIUM/LOW met bestand:regel en remediatiecode. Ondersteunt ISO/IEC 25010-kwaliteitskenmerken en ISO/IEC 29119-testuitlijning. Scannergestuurde scans en penetratietests behoren toe aan `oma-security`. Resources: `execution-protocol.md`, `iso-quality.md`, `checklist.md` en `error-playbook.md`. |
| **oma-debug** | Bugdiagnose en -oplossing | Reproduce-first-methodologie. Oorzaakanalyse, minimale fixes, verplichte regressietests en zoeken naar vergelijkbare patronen. Gebruikt code-intelligence-MCP-tools (`oma-code`, Serena of Gortex) voor het traceren van symbolen. Resources: `execution-protocol.md`, `bug-report-template.md` en `error-playbook.md`. |
| **oma-refactor** | Gedragsbehoudende refactoring | Veilige, stapsgewijze herstructurering met karakteriseringstests als vangnet. Hotspots selecteren (complexiteit × churn), code smells/SATD selecteren, terugvallen via de Mikado-methode bij fouten, expand-contract voor stateful wijzigingen en kleine refactor-only stappen (geen gedragswijzigingen combineren). Engine-first-transformaties (IDE rename, jscodeshift/ast-grep), metrics via een geïnstalleerde `lizard` / `radon`. Leesbaarheid is het succescriterium; metrics zijn proxy's. |

### Lokalisatie, coördinatie en git

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-translation** | Contextbewuste vertaling | De vertaalmethode heeft vier stappen: betekenis en beschermde syntax lezen, register kiezen, in de doeltaal reconstrueren en de auteursstijl behouden waar die thuishoort. Profielen per doeltaal (`resources/lang/{code}.md`) bevatten register- en typografieregels. Resources: `translation-rubric.md`, `anti-ai-patterns.md`, `style-skills.md` en `lang/{ko,ja,zh,en}.md`. |
| **oma-orchestration** | Geautomatiseerde multi-agentcoördinator | Start CLI-subagenten parallel, coördineert via duurzame sessie-, taakbord-, voortgangs- en resultaatbestanden en bewaakt verificatielussen. Limieten: 3 agenten tegelijk, 3 pogingen per taak (de oorspronkelijke, herpogingen en verkenningshypothesen samen) en 2 reviewrondes per wijziging. Selecteert skillverwijzingen per taak en legt die vast als coördinatornotities. Bevat een agent-naar-agent-reviewlus en optionele sessie-evidence. Resources: `subagent-prompt-template.md`. |
| **oma-scm** | Software configuration management (SCM) + Git | Begeleidt branchingstrategieën, merge/rebase/conflict-workflows, worktrees, baselines en release-status. Geeft ook richtlijnen voor Conventional Commit-berichten met veilig stagen; co-author-trailers komen uit de effectieve `scm.co_author`-configuratie wanneer die is ingeschakeld. |

### Zoeken, retrospectief en documentverwerking

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-search** | Zoekrouter voor externe bronnen | Kiest één primaire route per verzoek: `docs` (Context7, indien nodig ontdekking van de officiële site), `web` (de geconfigureerde provider `native`, `brave` of `exa`), `code` (`oma search code` via `gh`/`glab`) of `fetch` (een bekende URL). Geeft bronnen terug met de route, de werkelijke provider, status van het lezen van de inhoud, ondersteunend bewijs en beperkingen; kent geen numerieke vertrouwensscores toe. Een andere route wordt alleen toegevoegd wanneer een lacune in het bewijs dat vereist, en een mislukte expliciete provider wordt gerapporteerd, niet stilzwijgend vervangen. Vlaggen: `--docs`, `--code`, `--web`, `--strict`, `--wide`, `--gitlab`. Lokale codenavigatie gebruikt de geconfigureerde codetools. |
| **oma-recap** | Tooloverkoepelend werkretrospectief | Analyseert conversatiegeschiedenissen van Grok, Claude, Codex, Qwen, Cursor en Antigravity. Lost natuurlijke-taalinvoer voor datum/venster op, groepeert op werkinhoud (per project bij vensters van 3 dagen of meer), extraheert thema's, rendert dagelijkse/periode-samenvattingen en registreert wanneer de CLI een gevraagd venster tot 30 dagen beperkt. |
| **oma-hwp** | HWP en Office → Markdown | Conversie van HWP/HWPX/HWPML, DOCX, XLSX en PPTX via `bunx kordoc@latest`. Behoudt koppen, tabellen (ook geneste), voetnoten, hyperlinks en afbeeldingen. Schrijft tabellen als GFM-pipe-tabellen. Alleen lezen. |
| **oma-pdf** | PDF → Markdown | Conversie van PDF-documenten via `uvx opendataloader-pdf`. Behoudt koppen, tabellen, lijsten en afbeeldingen; Koreaanse en Engelse scans met `kordoc`, andere schriften in de hybride OCR-modus; vereist Java 11+. |

### Academisch en onderzoeksgericht schrijven

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-academic-writing** | Publicatieklare academische proza | Schrijft, herziet en controleert essays, rapporten, abstracts, executive summaries, conclusies en literatuurreviews. Past richtlijnen toe voor zinsstructuur (ritme, openers, alineacohesie), werkwoordkeuze (`academic-verb-guide.md`: exacte betekenis en bewijskracht), hedging afgestemd op het bewijs en de anti-AI-proza-audit. Citeert aangeleverde rubric-eisen vóór een oordeel en gebruikt een Claim-Evidence Map en reverse outlining. Modi: `draft` / `revise` / `review`. |
| **oma-scholar** | Sidecar voor onderzoekspapers | Zoekt, genereert, valideert, reviewt en vergelijkt academische papers via de Knows `.knows.yaml`-sidecarspecificatie (v0.9.0 / `paper@1`). Tokenzuinige toegang tot claims/evidence/relations (~700 tokens alleen voor claims tegenover ~10K voor de volledige PDF). `oma scholar search/resolve/get/lint` via knows.academy en OpenAlex, met Semantic Scholar wanneer OpenAlex niets heeft. Anti-fabrication: onbekende velden worden weggelaten in plaats van ingevuld. |

### Beveiliging

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-security** | Securityscans en validatie | Scant applicatiebroncode, agent-skills en MCP-componenten, valideert bevindingen en configureert scan-gates. Standaard leest de agent applicatiebroncode of diffs zelf (Cloudflare `security-audit`, Deepsec of Cisco AI Deep SAST wanneer de gebruiker er een noemt of met de kosten instemt), Cisco Skill Scanner controleert agent-skillpakketten en Cisco MCP Scanner MCP-componenten. Runtime-penetratietests hebben geen standaardengine: een penetratietest van een afgebakende web-testdeployment draait alleen op expliciet ARTEX-verzoek, op een door de gebruiker aangeleverd en beoordeeld ARTEX-platform. Gebruik `oma-qa` voor brede kwaliteitsreviews en domeinskills voor herstel. |

### Documentatie en metatooling

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-docs** | Detector voor documentatiedrift | `verify`-modus controleert `docs/**/*.md` deterministisch op gebroken verwijzingen (bestandspaden en scripts) en eindigt met 0/1; `sync`-modus koppelt een git-diff aan kandidaatdocumenten en stelt host-LLM-patches voor die per document worden bevestigd (nooit automatisch toegepast). URL-controle wordt gedelegeerd aan `lychee`; de CLI geeft gestructureerde JSON uit en de host-LLM doet alle synthese (zonder vendor-SDK-aanroepen). Wijzigt `.agents/` nooit. |
| **oma-skill-creation** | Specialist in skillauthoring | Maakt, werkt bij en controleert OMA-skills. Schrijft alleen wat een model niet uit zichzelf kan weten, als één procedure met echte commando's en bestanden, en noemt de aangrenzende skill die het overneemt. Voert `oma skill lint` en `oma skill audit` uit om kapotte verwijzingen en botsingen tussen beschrijvingen te detecteren (waarschuwing ≥ 60%, fout ≥ 75% TF-IDF-cosinus). Verplaatst lange variantdetails naar `resources/`. |
| **oma-explanation** | Uitlegger van wijzigingen en onderwerpen | Zet een diff, PR, branch of commitbereik om in een zelfstandige offline HTML-uitleg met secties Background, Intuition, Code en Quiz, of legt een onderwerp uit als een visueel overzicht van één pagina. Het model schrijft een concept, `oma explain render` schrijft de pagina onder `.agents/results/explain/`, `oma explain validate` controleert die en `oma explain render --open` opent de pagina. |

### Marktonderzoek

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-market** | Inlichtingen uit communitysignalen | Voert de upstream `last30days`-engine uit (Reddit met echte upvotes en comments, X, YouTube-transcripten, TikTok, HN, Polymarket, GitHub, arXiv, Techmeme, Bluesky, web en meer) via `oma market run`; de engine wordt via de skills-CLI geïnstalleerd (`oma market update`), en oma gate elke run met `detect-trap`, classificeert intentie (pijn / trend / concurrent / discovery) en voegt SWOT-, Porter's 5F- en PESTEL-secties toe. Schrijft één LAW-conforme briefing naar `.agents/results/market/{slug}-{YYYYMMDD}.md`. |

### Media en contentgeneratie

| Agent | Rol | Belangrijkste mogelijkheden |
|-------|------|-----------------|
| **oma-image** | Multi-vendor-router voor afbeeldingen | Gebruikt de eerste beschikbare vendor of vergelijkt ze allemaal: Codex (via ChatGPT OAuth, CLI-first), Antigravity (via de `agy` CLI + Gemini Code Assist) en Pollinations (API-key, afbeeldingen betaald uit het pollen-tegoed). Vult de briefing aan vanuit aangeleverde details en redelijke standaarden en vraagt alleen naar een wezenlijke ontbrekende keuze, maximaal 5 referentiebeelden met Codex en 3 met Antigravity, kostenbeveiliging (bevestiging vanaf ≥ $0.20), `manifest.json` voor reproduceerbaarheid. Instellingen staan onder `image:` in `.agents/oma-config.yaml`. CLI: `oma image generate`, `oma image edit` (één beschreven wijziging in een afbeelding, met Codex of Antigravity), `oma image doctor` en `oma image vendor list`. |
| **oma-slide** | Generator voor animatierijke HTML-decks | Genereert onderscheidende, anti-"AI slop"-presentatiedecks op een vast 1920×1080-podium, valideert deterministisch geometrie, bundelt naar één HTML-bestand en exporteert via de `oma slide`-CLI naar PDF/PNG/PPTX. Stijlpresets + vette templates, een font per CJK-taal, zichtbare focus vereist, maximaal 3 automatische validatie-fixes. Delegeert afbeeldingen aan `oma-image`; optionele Canva-MCP-export/import. CLI: `oma slide create`, `oma slide style get`, `oma slide asset fetch-video`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`. |
| **oma-video** | Router voor shorts, explainers en demo's | Maakt shorts/reels (9:16), explainers (16:9) en door mensen opgenomen demo's (16:9) via de `oma video`-CLI. De deterministische asset-bus (`script.json` → `timing.json` → `render-spec.json`) voedt een beheerde HyperFrames-compositor; assetproviders mogen lokale fallbacks gebruiken, maar een ontbrekende compositie/toolchain of renderfout laat de run mislukken. Stockbeelden zijn bereikbaar met `--visual stock`; een slide-visual vereist dat `visual.ref` naar een bestaand deck verwijst. Een demo vereist `--polish` om een gemaskeerde, opleverbare video te produceren; zonder die vlag is de uitvoer de ruwe opname. Bij menselijke capture worden credentials nooit geautomatiseerd. Instellingen staan onder `video:` in `.agents/oma-config.yaml`. |
| **oma-voice** | Lokale TTS en STT | Gebruikt een lokale Voicebox of VoiceStudio via `oma voice` voor spraakbestanden en transcripties, en Voicebox MCP voor gesproken notificaties, zonder cloudcalls of kosten per call. TTS gebruikt standaard WAV en kan lokaal naar MP3 worden getranscodeerd. Voicebox splitst lange TTS-teksten zelf (tot 50.000 tekens) en STT-input is beperkt tot 30 minuten; spraakbestanden en transcripties schrijven een manifest. |

---

## Model voor progressieve onthulling

oh-my-agent gebruikt een skillarchitectuur met twee lagen om uitputting van het contextvenster te voorkomen:

**Laag 1: SKILL.md (geladen wanneer de skill wordt gerouteerd)**
Bevat de identiteit van de agent, routeringsvoorwaarden, kernregels en richtlijnen voor "when to use / when NOT to use". Dit is alles wat wordt geladen wanneer de agent niet actief werkt.

**Laag 2: resources/ (on demand geladen)**
Bevat uitvoeringsprotocollen, techstackreferenties, codefragmenten, foutoplossingshandleidingen, checklists en voorbeelden. Deze worden alleen geladen wanneer de agent wordt aangeroepen, en dan alleen de resources die relevant zijn voor het specifieke taaktype (`context-loading.md` zegt wanneer elk wordt gelezen).

Hoeveel context dit bespaart, hangt af van de skills en de taak, dus meet het in plaats van een getal aan te nemen. Zie [de tokenbesparingsberekening](../core-concepts/skills.md#token-savings-math) voor het script en wat de schattingen dekken.

---

## .agents/: de single Source of Truth (SSOT)

Alles wat oh-my-agent nodig heeft, staat in de directory `.agents/`:

```text
.agents/
├── oma-config.yaml   # Shared preferences and provider/model settings
├── mcp.json          # MCP server configuration
├── skills/           # Skill and workflow directories + _shared resources
│   ├── _shared/      # Core resources used by all agents
│   ├── oma-{skill}/  # Per-skill SKILL.md + resources/variants
│   └── {workflow}/   # Workflow SKILL.md (metadata.oma-kind: workflow)
├── agents/           # Subagent definitions
├── hooks/            # Hook sources, including core/triggers.json
├── rules/            # Project rules projected into vendor files
├── results/          # Plans (plan-{sessionId}.json) and agent results
└── state/            # Active workflow state files
```

De directory `.claude/` bestaat alleen als IDE-integratielaag. Deze bevat symlinks terug naar `.agents/` en hooks voor trefwoorddetectie en de HUD-statusregel. De directory `.agents/state/memories/` bevat runtime-coördinatiestatus tijdens orchestratiesessies (oudere projecten vallen terug op het legacy-pad `.serena/memories/`).

Dat betekent dat je agentconfiguratie:
- **Draagbaar** is: wissel van IDE zonder opnieuw te configureren
- **Versiebeheerd** is: commit `.agents/` samen met je code
- **Deelbaar** is: teamleden krijgen dezelfde agentconfiguratie

---

## Ondersteunde IDE's en CLI-tools

oh-my-agent werkt met de geselecteerde AI-aangedreven IDE's en CLI's via hun native skill-/prompt-loading of gegenereerde integratiebestanden:

| Tool | Integratiemethode | Parallelle agenten |
|------|-------------------|-------------------|
| **Claude Code** | Native skills + Agent-tool | Agent-tool voor echt parallelisme |
| **Antigravity CLI/IDE** | Skills automatisch geladen; MCP-instellingen geprojecteerd voor `agy` | `oma agent spawn` |
| **Codex CLI** | Skills automatisch geladen | Door het model gemedieerde parallelle verzoeken |
| **Cursor** | Skills automatisch geladen; regels, hooks en agenten in `.cursor/` | `Task` (`/agent-name`) + `oma agent spawn` |
| **OpenCode** | Skills + in-process plugin bridge + gegenereerde subagenten (`.opencode/agents/`) | `oma agent spawn --vendor opencode` |
| **Kimi Code CLI** | Skills automatisch geladen; hooks in `~/.kimi-code/`; projectgebonden `oma-code`-MCP | `oma agent spawn --vendor kimi` |

Agent-spawning past zich aan elke geselecteerde vendor aan via vendordetectie en de actieve configuratie. Runtimes van dezelfde vendor kunnen native subagenten gebruiken; cross-vendor werk valt terug op `oma agent spawn`. Zie [Parallelle uitvoering](../core-concepts/parallel-execution.md) voor de dispatchregels.

---

## Hoe een verzoek verloopt

De keyword-hook, de skill-injector en de Stop-hook draaien alleen op hosts waarvan de hookintegratie is ingeschakeld. De keyword-hook en de skill-injector draaien na elkaar op dezelfde prompt, en hun geïnjecteerde context wordt gecombineerd.

```mermaid
flowchart TD
  P["User prompt"] --> SL{"Starts with a /command?"}
  SL -->|yes| WF["Workflow: .agents/skills/name/SKILL.md"]
  SL -->|no| KD["Keyword hook checks triggers.json"]
  KD -->|"explicit name of oma-mode, ultrawork, or work"| CTX["Inject OMA WORKFLOW context"]
  CTX --> WF
  KD -->|"then, unless a persistent workflow is active"| SI["Skill injector adds up to 3 skill hints"]
  SI --> HOST["Host picks skills by name, most hosts also by description"]
  WF --> SK["Skills: .agents/skills/*/SKILL.md"]
  HOST --> SK
  WF --> AG["Agents: native subagent or oma agent spawn"]
  AG --> GATE["Workflow gates: verify script, QA review, oma-mode judge"]
  GATE --> STOP["Stop hook keeps a persistent workflow open until done or 'workflow done'"]
```

Bronnen: `.agents/hooks/core/keyword-detector.ts` (overslaan van slashcommando's, expliciete matching op modusnaam), `.agents/hooks/core/skill-injector.ts`, `.agents/hooks/core/persistent-mode.ts` en de workflowbestanden onder `.agents/skills/*/SKILL.md`. Niet elke workflow heeft elke gate: `/work` draait het verify-script, `/review` draait QA-review en `/oma-mode` voegt de [judge](./glossary.md#judge) toe.

---

## Het skillrouteringssysteem

De host kiest een skill op basis van de namen van de geïnstalleerde skills en, bij de meeste hosts, ook hun beschrijvingen. De routeringskaart van OMA (`.agents/skills/_shared/core/skill-routing.md`) legt vast welke skill eigenaar is van welk resultaat; routeer op het gevraagde resultaat en de afhankelijkheden ervan, niet op alleen een trefwoord. Een skill kiezen start geen workflow en geeft geen toestemming voor delegatie.

| Gevraagd resultaat | Eigenaar-skill |
|---|---|
| Applicatie-API, serverauth, service-/datatoegangslogica | oma-backend |
| Schema, migratieontwerp, indexering, querytuning, databasebeheer | oma-db |
| Webcomponenten, pagina's, formulieren, clientstate | oma-frontend |
| Mobiele schermen, widgets, platformintegratie | oma-mobile |
| Systeemgrenzen, architectuurafwegingen, ADR | oma-architecture |
| Onjuist gedrag diagnosticeren en oplossen | oma-debug |
| Correctheid, beveiliging, toegankelijkheid en prestaties reviewen | oma-qa |
| Visueel systeem, DESIGN.md, redesignrichting | oma-design |
| Gevraagde ideevorming of verkenning van alternatieven | oma-brainstorm |
| Requirements, afhankelijkheden, acceptatiecriteria | oma-pm |
| Gevraagde parallelle uitvoering door specialisten | oma-orchestration |
| Git-branches, commits, merges, repositorygeschiedenis | oma-scm |

Voor andere domeinen kiest de host uit de geïnstalleerde skills. Werk over meerdere domeinen heeft geen vaste keten: een onbesliste architectuur- of productbeslissing wordt eerst opgelost, en backend- en clientwerk kunnen parallel verlopen zodra hun gedeelde API-contract bruikbaar is.

---

## HUD-statusregel

Wanneer je Claude Code gebruikt, toont oh-my-agent een permanente statusindicator `[OMA]` in de statusbalk met:
- De modelnaam (bijvoorbeeld Opus, Sonnet)
- Contextgebruik met kleurcodering (groen < 70%, geel 70-85%, rood > 85%)
- De actieve workflowstatus (als een persistente workflow draait)

De HUD wordt aangedreven door `.agents/hooks/core/hud.ts` met de `statusLine`-hookfunctie van Claude Code.

### Command Code

Command Code heeft geen vrij `statusLine`-commando: de balk onder het invoerveld is een gestructureerd `statusline`-object in `~/.commandcode/settings.json`, dat je instelt met `/statusline`. Wanneer OMA Command Code installeert of koppelt, vult het **eenmalig** een standaardindeling in, alleen als je nog geen eigen `statusline` hebt. Het schakelt de ingebouwde onderdelen in die overeenkomen met de OMA-HUD: model, contextgebruik, Git-branch en de badges voor achtergrondtaken, permissiemodus, IDE, pull request, taste en sneltoetshints, plus het rechts vastgepinde fasemodel en de groep `legacy-mods`. Een bestaande `statusline` wordt nooit overschreven, andere instellingssleutels blijven staan en `oma uninstall` verwijdert de sleutel alleen als die nog exact gelijk is aan de OMA-basis; alles wat je zelf hebt ingesteld of met `/statusline` hebt aangepast blijft ongemoeid.

Velden die de ingebouwde onderdelen niet kunnen tonen (sessiekosten, de 5h/7d-limieten, toegevoegde en verwijderde regels, subagent- en wachtrijstatus, de actieve OMA-workflow, tokens en het label `[OMA]`) vereisen een Command Code-modsegment via `cmd.ui.setStatus`. OMA levert dat segment nog niet mee: de statusbalkgegevens van de leverancier met kosten en limieten worden niet aan mods doorgegeven, en de mod `oh-my-agent-commandcode` wordt apart geïnstalleerd met `cmd mods add`. De vooraf ingevulde groep `legacy-mods` staat aan, zodat een toekomstig modsegment zonder aanpassing van de instellingen verschijnt.

---

## Automatische detectie

Een slashcommando start een workflow. Bij een gewone aanvraag scant het hooksysteem van oh-my-agent de invoer tegen de trefwoordtabellen in `.agents/hooks/core/triggers.json` (ingebouwd in de `oma`-binary en gedeeld door elke vendor), met ondersteuning voor Engels, Koreaans, Japans, Chinees, Spaans, Frans, Duits, Portugees, Russisch, Nederlands en Pools.

- **Skillhints** (bijvoorbeeld "run a security audit") → de skill-injector noemt maximaal drie bijpassende skills; de notitie is adviserend en start geen workflow
- **Persistente workflows** (`oma-mode`, `work`, `ultrawork`) → starten vanuit gewone tekst alleen wanneer de prompt de expliciete naam van de workflow gebruikt (bijvoorbeeld `ultrawork: add rate limiting`)
- **Elke andere workflow** → start alleen vanaf het bijbehorende `/command`
- **Informatieve invoer** (bijvoorbeeld "what is ultrawork?") → wordt eruit gefilterd; er wordt geen workflow geactiveerd
- **Expliciete `/command`** → de hook slaat detectie over om dubbele activatie te voorkomen
- **Actieve persistente workflows** zetten de agent weer aan het werk wanneer hij te vroeg probeert te stoppen, totdat je "workflow done" zegt

Elk hookevent wordt afgeleverd via de canonieke `oma hook run`-ABI: de vendor roept `oma-hook.sh --vendor <v> --event <nativeEvent>` aan, waarna de in-process-handlerketen wordt uitgevoerd en de vendorspecifieke dialectvorm naar stdout wordt geschreven (altijd exit 0, fail-open).

---

## Cross-vendorondersteuning

oh-my-agent is niet beperkt tot Claude Code. Vendors met hooks delen dezelfde `oma hook run`-ABI, terwijl extension-vendors hun in-process bridge gebruiken:

| Vendor | Hookaflevering | StatusLine |
|---------|--------------|------------|
| **Claude Code** | `oma-hook.sh --vendor claude --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun .agents/hooks/core/hud.ts` (direct, ongewijzigd) |
| **Codex CLI** | `oma-hook.sh --vendor codex --event UserPromptSubmit` / `PreToolUse` / `Stop` | — |
| **Qwen Code** | `oma-hook.sh --vendor qwen --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun`-pad via `ui.statusLine` |
| **Cursor** | `oma-hook.sh --vendor cursor --event beforeSubmitPrompt` / `preToolUse` / `stop`; het nieuwe terminalprogramma (Grok Build 2): zoals Grok | — |
| **Grok** | `oma-hook.sh --vendor grok --event UserPromptSubmit` / `PreToolUse` / `Stop` | — |
| **Kiro** | `oma-hook.sh --vendor kiro --event userPromptSubmit` / `preToolUse` / `stop` | — |
| **Kimi Code** | `oma-hook.sh --vendor kimi --event UserPromptSubmit` / `PreToolUse` / `Stop` (alleen globale TOML `[[hooks]]` in `~/.kimi-code/config.toml`) | — |
| **Antigravity** | `.agents/hooks.json` → `oma hook script --vendor antigravity` (`PreInvocation` / `PreToolUse` / `PostToolUse` / `Stop`) | `statusLine` → `~/.gemini/antigravity-cli/settings.json` |
| **CommandCode** | `oma-hook.sh --vendor commandcode --event SessionStart` / `PostToolUse` / `Stop` | gestructureerde `statusline`-basis → `~/.commandcode/settings.json` (ingebouwde onderdelen; geen vrij commando) |
| **OpenCode** | In-process bridge (`installOpencodePlugin`) → `oma hook run --raw` | — |
| **pi** | In-process bridge (`installPiExtension`) → `oma hook run --raw` | — |

De directory `.agents/` blijft de bron van waarheid. De installatie linkt of projecteert de skills, workflows, hooks en agentdefinities ervan naar de vendors die je hebt geselecteerd; mogelijkheden verschillen per vendor. Zowel native subagenten van dezelfde vendor als cross-vendoragenten die via de CLI worden gestart lezen uit die bron.

---

## Wat volgt

- **[Installatie](./installation.md)**: drie installatiemethoden, presets, CLI-setup en verificatie
- **[Agenten](/docs/core-concepts/agents)**: uitgebreide uitleg van de skills, dispatchrollen en het autorisatie- en verduidelijkingsbeleid
- **[Skills](/docs/core-concepts/skills)**: uitleg van de architectuur met twee lagen
- **[Workflows](/docs/core-concepts/workflows)**: alle workflows met triggers en fasen
- **[Gebruiksgids](/docs/guide/usage)**: praktijkvoorbeelden van enkele taken tot volledige orchestratie
