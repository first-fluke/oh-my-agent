---
title: Workflows
description: Volledige referentie voor de oh-my-agent-workflows, met slashcommando's, persistente en niet-persistente modi, meertalige trigger-keywords, fasen en stappen, gelezen en geschreven bestanden, autodetectie via triggers.json en keyword-detector.ts, filtering van informatieve patronen en statebeheer voor persistente modi.
---

# Workflows

Workflows zijn processen met meerdere stappen die door slashcommando's worden gestart; de persistente modi starten ook wanneer een gewoon verzoek ze bij naam noemt. Ze beschrijven hoe agenten taken uitvoeren, van eenstapstaken tot kwaliteitsworkflows met vijf fasen.

Sommige workflows zijn [persistent](../getting-started/glossary.md#persistent-workflow): ze houden status bij en kunnen niet per ongeluk worden onderbroken. De tabel geeft aan welke.

## Workflows in één oogopslag

| Workflow | Gebruik voor | Persistent |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Autonome modus: geef een doel op en de modus kiest de route, voert die uit en gaat door tot het doel is gehaald | Ja |
| [`/work`](#work) | Een build over meerdere domeinen in één run: laadt een plan of laat de PM er een schrijven, parallelle implementatie met controles per taak, QA-review, fixlus | Ja |
| [`/ultrawork`](#ultrawork) | De kwaliteitsworkflow met 5 fasen en maximaal 10 geïsoleerde reviews, zoveel als de wijziging nodig heeft | Ja |
| [`/plan`](#plan) | PM-taakopdeling met afhankelijkheden en API-contracten | Nee |
| [`/brainstorm`](#brainstorm) | Design-first ideevorming vóór de planning | Nee |
| [`/architecture`](#architecture) | Architectuurbeslissingen, reviews en ADR's | Nee |
| [`/deepinit`](#deepinit) | AGENTS.md schrijven voor een bestaande codebase; andere harnessdocumenten op verzoek | Nee |
| [`/review`](#review) | QA-review: security, prestaties, toegankelijkheid, codekwaliteit | Nee |
| [`/security`](#security) | Securityscans van broncode, agentskills en MCP-componenten; validatie van bevindingen; CI-gates | Nee |
| [`/debug`](#debug) | Bugdiagnose en -fix met een regressietest | Nee |
| [`/design`](#design) | Designbevindingen, DESIGN.md, een herontwerprichting of designtokens | Nee |
| [`/scm`](#scm) | Git-bewerkingen en Conventional Commits | Nee |
| [`/convert`](#convert) | Documenten en media tussen formaten converteren | Nee |
| [`/docs`](#docs) | Documentatiedrift detecteren en synchroniseren | Nee |
| [`/recap`](#recap) | Dagelijkse of periodieke werkrecap over AI-tools heen | Nee |
| [`/stack-set`](#stack-set) | Stackspecifieke referenties voor een domeinskill | Nee |
| [`/video`](#video) | MP4-generatie via de skill `oma-video` | Nee |
| [`/schedule`](#schedule) | Terugkerende, tijdgebonden agentjobs | Nee |
| [`/unslop`](#unslop) | Teksten van een UI, landingspagina of concept beoordelen of herschrijven | Nee |
| [`/explain`](#explain) | Een interactieve HTML-uitleg van een codewijziging of een onderwerp | Nee |

De tabel toont de vorm die de meeste hosts gebruiken. Kimi Code en Pi gebruiken `/skill:work`, OpenCode gebruikt `@work` en ZCode `$work`. In Codex noem je de workflow in je bericht: "Voer de workflow work uit". Zie [Vendorcapabilities](../guide/vendor-capabilities.md) voor elke host.

---

## Een skill of workflow kiezen {#choosing-a-skill-or-workflow}

Kies op basis van de coördinatie en verificatie die de taak nodig heeft. Heb je al een workflow gekozen, volg die dan; ga door met een actieve workflow totdat je die expliciet annuleert of wijzigt. Gebruik voor een nieuwe taak zonder gekozen workflow deze gids:

| Wat de taak nodig heeft | Kies | Voorbeeld |
|---|---|---|
| Eén domein zonder agentcoördinatie | [Single skill](/docs/guide/single-skill) | Een API-endpoint toevoegen en de validatie testen |
| Een doel dat je tot het einde wilt laten uitvoeren zonder een workflow te kiezen | `/oma-mode` | Login aan deze app toevoegen en doorgaan tot de checks slagen |
| Meerdere domeinen, in één run gepland, geïmplementeerd en gereviewd | `/work` | Een API-wijziging coördineren met web- en mobileclients |
| Expliciet gevraagde uitgebreide kwaliteitsaanpak | `/ultrawork` | Volledige reviews voor planning, implementatie, verificatie, verfijning en releasegereedheid uitvoeren |

`/work` voert onafhankelijke taken parallel uit. Het laadt een bruikbaar plan, of laat de PM er via `/plan` een maken als er geen is, dus je hoeft `/plan` niet eerst te draaien. Het bevriest dat plan bij de eerste dispatch, verifieert elke taak afzonderlijk, laat QA het resultaat reviewen en stuurt CRITICAL- en HIGH-bevindingen een fixlus in; een taak waarvan de pogingen op zijn, wordt gemeld als partial of failed. Begin bij twijfel met `/oma-mode`: dat kiest voor je tussen deze routes.

Acceptatiecriteria en tests horen ook bij single-skilltaken. `/oma-mode` legt ze vast als voltooiingscriteria en laat een onafhankelijke judge elk criterium na elke iteratie opnieuw controleren. De modus kan met onvolledig of geblokkeerd werk stoppen wanneer zijn limieten gelden.

Deze tabel is advies voor selectie en geen automatische router. De hostagent kan een passende aanpak adviseren; een workflow aanbevelen of uitleggen start hem niet. Een slashcommando selecteert er expliciet één. Wanneer de keyword-detection-hook aanstaat, kunnen overeenkomende geconfigureerde keywords of patronen er ook één activeren, onder voorbehoud van de filters voor informatieve vragen. De detector classificeert niet hoeveel domeinen een verzoek heeft, controleert niet of een plan klaar is en gebruikt de tabel niet als prioriteitsalgoritme.

Planreview hergebruikt de autorisatie die al voor de taak is gegeven. Agenten vragen alleen naar een materiële ontbrekende beslissing of een actie buiten die scope. Een release-readinessreview geeft op zichzelf geen toestemming om te publiceren of te deployen.

---

## Persistente workflows {#persistent-workflows}

Persistente workflows blijven lopen totdat alle taken klaar zijn. Ze bewaren state in `.agents/state/`, en de Stop-hook zet de agent weer aan het werk wanneer hij te vroeg probeert te stoppen.

De persistente modus start alleen bij een **expliciete aanroep**: het slashcommando van de workflow (`/ultrawork`, of een vorm met namespace zoals `/oma:ultrawork`), of een zin die de workflow bij zijn eigen naam aanroept: "oma-mode", "ultrawork"/"ulw", "work mode"/"work workflow" (ook "work 모드", "oma 모드", "울트라워크"). Een zin die de naam alleen noemt ("Add a work mode toggle", "Delete the oma-mode state file") start niets, en elke andere zin ook niet.

### /oma-mode

**Beschrijving:** Autonome modus. Je geeft een doel op; de modus kiest de route, voert die uit zonder te vragen welke workflow moet worden gebruikt, en gaat door totdat een onafhankelijke judge elk voltooiingscriterium goedkeurt of een limiet is bereikt.

**Persistent:** Ja. Statusbestand: `.agents/state/oma-mode-state-{sessionId}.json`.

**Trigger-keywords:**
| Taal | Keywords |
|----------|----------|
| Explicit (persistent) | "oma-mode", "oma mode", "oma 모드" |

**Stappen:**
1. **Stap 1, Het doel lezen:** Bepaal het resultaat, elke expliciete keuze of limiet en de eindvoorwaarde, uitgeschreven als voltooiingscriteria die elk een verificatie bevatten die een judge kan uitvoeren (de check die je hebt genoemd, anders checks afgeleid uit het gedrag dat je hebt beschreven). De criteria worden vastgelegd voordat de eerste route draait.
2. **Stap 2, De route kiezen:** De eerste rij die past, wint: een genoemde workflow of skill; een alleen-lezen antwoord op een vraag; `/debug` bij onjuist gedrag; `/review` voor een review; `/plan` voor alleen een plan; een andere workflow die verantwoordelijk is voor het resultaat; `/ultrawork` alleen op expliciet verzoek; **Open-ended** (`open-ended-protocol.md`) voor een grote, zeer onzekere of domeinoverstijgende wijziging waarvan de onbekenden een betrouwbaar plan vooraf verhinderen (meest risicovolle onbekenden eerst, verificatieharnas eerst, atomaire afzonderlijk opleverbare eenheden); `/work` voor een wijziging waarvoor het verzoek om een team of een parallelle uitvoering vraagt, of die één agent niet kan afronden: te groot voor zijn context, of met behoefte aan afzonderlijke eigenaren die parallel werken; één eigenaar voor elke andere wijziging: de specialistische subagent wiens rol alle verantwoordelijke skills heeft, anders `engineer`, en deze sessie voor een wijziging die het verzoek volledig beschrijft of wanneer er geen subagent kan worden gestart. Is `/work` niet beschikbaar, dan gaat de wijziging naar de verantwoordelijke skill.
3. **Stap 3, Melden en vastleggen:** Print één `Route:`-regel en leg de keuze vast als routingbeslissing. De modus wacht niet op bevestiging.
4. **Stap 4, Uitvoeren:** Volg de gekozen workflow, open-ended-reeks of skill ongewijzigd. Routeer opnieuw met een nieuwe `Route:`-regel wanneer het werk bij een andere rij blijkt te horen. Elke stap of eenheid van de route wordt met zijn naam naar de takenlijst gekopieerd en als voltooid gemarkeerd, of als overgeslagen met de reden.
5. **Stap 5, Beoordelen en doorgaan:** Een apart gedispatchte judge met verse context voert de verificatie van elk criterium uit en legt PASS, FAIL, REGRESSED of BLOCKED vast. Als alles PASS is, eindigt de run; bij een FAIL- of REGRESSED-criterium start de volgende iteratie alleen voor het resterende werk. De run stopt na 5 iteraties (`oma verify judge` keurt een latere af), of wanneer een route zijn eigen pogingenbudget, kostenplafond of deadline bereikt; de modus start nooit een andere route om die limiet te omzeilen. Na elke beoordeling controleert `oma verify judge` de artefacten: het rapport moet gebonden zijn aan een afgeronde `judge`-run-receipt waarvan het bewijs nog overeenkomt met de workspace, of de inline fallback moet zijn vastgelegd. Een iteratie die deze controle niet doorstaat, geldt niet als beoordeeld.
6. **Stap 6, Rapporteren:** Gevolgde routes, wijzigingen, de eindstatus van elk criterium met het bewijs van de judge, en wat er overblijft, nagekeken op `anti-ai-prose.md` voor directe tekst zonder opvulling. Daarna beëindigt de modus de persistente modus, zodat de sessie kan stoppen. Het rapport neemt elke waarschuwing van een laatste `oma verify judge`-run over, ook die voor een judge die leverancier en model deelt met de implementeerder.

**Wanneer gebruiken:** Wanneer je een doel wilt overdragen in plaats van een workflow te kiezen. Op hosts met een native `/goal`-lus (zoals Claude Code en Codex CLI) kun je buitenste retries met `/goal` aansturen door de stopvoorwaarde in te stellen op een `/oma-mode`-judgerapport waarin elk criterium slaagt. Publiceren, deployen, destructieve acties, uitgaven boven een opgegeven budget en builds vereisen nog steeds jouw autorisatie.

---

### /work

**Beschrijving:** De teamworkflow voor werk over meerdere domeinen. Hij laadt een bruikbaar plan of laat de PM er een maken, dispatcht specialisten per prioriteitsniveau, verifieert elke taak, voert een QA-review uit en itereert op de bevindingen.

**Persistent:** Ja. Statusbestand: `.agents/state/work-state-{sessionId}.json`.

**Trigger-keywords:**
| Taal | Keywords |
|----------|----------|
| Explicit (persistent) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

Het losse woord "work" is geen trigger — het is gewone woordenschat ("Does this work on Windows?"). Ook "step by step" en de vertalingen daarvan starten deze workflow niet.

**Stappen:**
1. **Stap 0, Is er een team nodig?** Kan één agent de wijziging afmaken en is er niet om een team gevraagd, dan doet de verantwoordelijke skill of rol het. Er komen geen sessie, plan of notities.
2. **Stap 1, Plan:** Bepaal de ene [sessie-ID](../guide/multi-agent-project.md#session-id-strategy) van de run: die van de aanroeper, die van een onderbroken run, de `sid` van de hook of een nieuwe. Neem `.agents/results/plan-{sessionId}.json`, en een ander plan alleen als het is genoemd of als het doel gelijk is aan dat van dit verzoek. Maak er anders een via `/plan`. Elke taak heeft een agent, een prioriteitstier, afhankelijkheden en acceptatiecriteria nodig. Het plan wordt getoond; alleen ontbrekende beslissingen of rechten worden gevraagd.
3. **Stap 2, Starten:** Kies de skillverwijzingen van elke taak, leg de taken vast in `task-board-{sessionId}.md` of als Orca Tasks, en start elke taak waarvan de afhankelijkheden klaar zijn: als Orca-worker binnen Orca, als native subagent wanneer deze sessie er een voor de CLI van de rol kan starten, en anders met `oma agent spawn`.
4. **Stap 3, Wachten:** Wacht op de melding dat een agent klaar is. Alleen als de host er geen stuurt, vraag `oma agent status` op met steeds langere tussenpozen.
5. **Stap 4, Controleren:** Voor elke voltooide taak: de receipt met de verplichte controles van het plan, `oma verify agent` voor scope, geheimen en rolspecifieke controles, en de API-contracten die de taak deelt.
6. **Stap 5, Samenvoegen:** `oma run merge` voegt werk uit aparte worktrees samen in de volgorde van de afhankelijkheden en controleert het één keer als geheel. Omdat dit commits in je branch schrijft, wordt het je één keer gevraagd, vóór de eerste worktree. De volgende tier start vanaf die commit.
7. **Stap 6, Review:** Eén QA-agent beoordeelt het samengevoegde resultaat op beveiliging (OWASP), prestaties, toegankelijkheid en codekwaliteit. `WARNING` betekent alleen MEDIUM-bevindingen en geldt als geslaagd; de bevindingen komen in het rapport.
8. **Stap 7, Herstellen:** Leg voor elke CRITICAL- en HIGH-bevinding een beslissing vast en stuur de reparatie naar de eigenaar van de code. Een taak krijgt in totaal 3 pogingen (of `max_attempts`) en een wijziging 2 reviewrondes. `session.quota_cap` telt alleen runs van `oma agent spawn`, geen Orca-workers.
9. **Stap 8, Rapport:** Werk de tracker in `docs/plans/work/` bij, controleer eventueel de documentatie (`docs.auto_verify`) en vermeld wat voltooid, gedeeltelijk en mislukt is.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**Binnen Orca:** wanneer de sessie in [Orca](https://github.com/stablyai/orca) draait (de omgeving bevat `ORCA_CLI_COMMAND` of `ORCA_TERMINAL_HANDLE`), is elke agent een Orca-worker die wordt gestart met `orca orchestration worker-start --agent <vendor>`, op elke vendor die Orca heeft geïnstalleerd. Elke worker legt zijn eigen `oma agent begin`/`verify`/`finish`-bon vast, en QA-workers zijn via instructie alleen-lezen. Zie [Parallelle uitvoering](./parallel-execution.md#inside-orca).

**Bestanden gelezen:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, rungebonden voortgangs- en resultaatbestanden en gestructureerde runreceipts.
**Bestanden geschreven:** rungebonden sessie- en task-board-state in de geconfigureerde geheugenopslag, gestructureerde receipts en claims en het eindrapport.

**Wanneer gebruiken:** Features die meerdere domeinen overspannen, of het uitvoeren van een plan dat `/plan` al heeft geschreven: de workflow plant waar nodig, bouwt parallel, verifieert elke taak en reviewt het resultaat in één run.

---

### /ultrawork

**Beschrijving:** De kwaliteitsgerichte workflow: `/work` plus maximaal tien geïsoleerde reviews, zoveel als de wijziging nodig heeft. Hij heeft 5 fasen. Elke fase heeft een gate die moet slagen vóór de volgende begint.

**Persistent:** Ja. Statusbestand: `.agents/state/ultrawork-state-{sessionId}.json`.

**Trigger-keywords:**
| Taal | Keywords |
|----------|----------|
| Explicit (persistent) | "ultrawork", "ulw", "울트라워크" |

**Fasen en reviews:**

| Fase | Reviews | Nodig wanneer |
|---|---|---|
| **PLAN** | Volledigheid, eenvoud | Het plan heeft meer dan één taak voor het werk |
| **IMPL** | Geen; de dev-agents werken parallel | – |
| **VERIFY** | Afstemming, veiligheid (OWASP), regressie | Altijd |
| **REFINE** | Hergebruik, consistentie, kwaliteit (lint, types, coverage); daarna ruimt de refactor-agent op | Meer dan 50 regels gewijzigd |
| **SHIP** | Gebruikersflows | De wijziging raakt schermen, routes of teksten die een gebruiker ziet |
| **SHIP** | Release | De wijziging raakt migraties, secrets of de deployment |

Eén eigen reviewer-subagent met verse context doet de reviews van één rij ([Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` zegt voor elke rij of die nodig is, en waarom. De PM-agent reviewt zijn eigen plan niet inline. De reviewers voeren zelf geen checks uit. Vóór elke fase draait de sessie één keer wat ze nodig hebben (tests en audit, later lint, typecheck en coverage) en geeft ze hun de output. Vóór SHIP_GATE controleert `oma verify reviews` of elke benodigde review een eigen voltooide run heeft.

**Gatedefinities:**
- **PLAN_GATE:** Plan gedocumenteerd, aannames opgesomd, alternatieven bekeken, over-engineering uitgesloten en scope geautoriseerd.
- **IMPL_GATE:** Toepasselijke checks en tests zonder emit slagen, alleen geplande bestanden gewijzigd en baseline-evidence vastgelegd voor daadwerkelijke experimenten. Buildchecks alleen als die expliciet zijn gevraagd.
- **VERIFY_GATE:** Implementatie voldoet aan requirements, nul CRITICAL, nul HIGH, geen regressies, toepasselijke meetdoelen van het project gehaald.
- **REFINE_GATE:** Onderhoudbaarheidsregels van het project gevolgd, integratiekansen vastgelegd, bijwerkingen geverifieerd, code opgeruimd, geen onopgeloste regressie.
- **SHIP_GATE:** Kwaliteitschecks slagen, UX geverifieerd, gerelateerde issues opgelost, deploymentchecklist voltooid, toepasselijke meetdoelen van het project gehaald met actuele evidence. Hergebruik bestaande autorisatie; publiceren of deployen vereist autorisatie voor die actie.

**Gedrag bij falende gate:**
- Ga terug naar de relevante stap en herstel de oorzaak: één nieuwe poging met de bevindingen als de oorzaak bekend is, anders twee verschillende hypothesen naast elkaar.
- Limieten: na een PLAN-fout kan het plan alleen vóór de eerste taakdispatch nog veranderen (daarna is het onveranderlijk). In elke fase krijgt een taak in totaal 3 pogingen (of `max_attempts`) en een wijziging 2 reviewrondes. `session.quota_cap` telt alleen runs van `oma agent spawn`. Bij een limiet stopt de workflow, bewaart hij de resultaten en meldt hij `partial` met de checks die nog falen.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**Conditionele uitbreidingen:** Vergelijkingen op gedefinieerde metrics, experimentbeslissingen en evidence, hypothese-exploratie binnen een budget en lessons die door herbruikbare oorzaken worden onderbouwd.

**Wanneer gebruiken:** Een volledig reviewproces uitvoeren voordat je beslist of het resultaat klaar is voor release. De workflow registreert checks en bevindingen; hij beslist niet zelf of iets productiegereed is.

---

## Niet-persistente workflows

### /plan

**Beschrijving:** PM-gestuurde taakdecompositie. Analyseert requirements, selecteert de tech stack, splitst op in geprioriteerde taken met afhankelijkheden en definieert API-contracten.

**Trigger-keywords:** Geen. Start de workflow met `/plan`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Requirements verzamelen -> technische haalbaarheid analyseren (MCP-codeanalyse) -> complexiteit inschatten (Simple/Medium/Complex) -> API-contracten definiëren (bij werk over grenzen) -> taken opsplitsen -> plan tonen -> planartefacten opslaan (machineleesbare JSON + mensleesbare tracker voor Medium/Complex).

**Uitvoer:** `.agents/results/plan-{sessionId}.json` en (Medium/Complex) `docs/plans/work/{NNN}-{name}.md` met taakentabel, beslislog en voortgangsnotities. De levenscyclus wordt gevolgd via het veld `Status` in de Markdown-header (`Active` -> `Completed`); plannen worden niet tussen mappen verplaatst. Benaderingen die via `/brainstorm` zijn gekozen, worden opgeslagen in `docs/decisions/{NNN}-{name}.md`.

**Uitvoering:** Inline (zonder subagenten te spawnen). `/work` gebruikt het resultaat en werkt de tracker één keer bij, aan het einde van een run.

---

### /brainstorm

**Beschrijving:** Design-first ideevorming. Verheldert intent en constraints, stelt benaderingen voor en maakt vóór planning een goedgekeurd ontwerpdocument.

**Trigger-keywords:** Geen. Start de workflow met `/brainstorm`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Projectcontext verkennen (MCP-analyse) -> verduidelijkingsvragen stellen (één tegelijk) -> 2-3 benaderingen met afwegingen voorstellen -> ontwerp sectie voor sectie presenteren (met gebruikersgoedkeuring per stap) -> blinde reviewronde -> de gekozen benadering opslaan in `docs/decisions/{NNN}-{name}.md` en `docs/decisions/index.md` bijwerken -> overgang: `/plan` voorstellen.

**Regels:** Geen implementatie of planning vóór ontwerpgoedkeuring. Geen code-output. YAGNI.

---

### /architecture

**Beschrijving:** Softwarearchitectuurworkflow die architectuurproblemen diagnosticeert, de juiste analysemethode kiest (diagnostic routing / design-twice / ATAM / CBAM / ADR), opties vergelijkt, stakeholderinput samenbrengt en een aanbeveling, review of ADR produceert.

**Trigger-keywords:** Geen. Start de workflow met `/architecture`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Beslissing kaderen (nieuwe architectuur/review/afwegingsanalyse/investeringsprioritering/ADR) -> methode kiezen via diagnostische routering -> huidige architectuur analyseren via `oma-code` (`code_symbols`, `code_definition`, `code_references`) -> stakeholderinput synthetiseren (alleen wanneer de beslissing transversaal genoeg is om de kosten te rechtvaardigen) -> aanbeveling met expliciete aannames, afwegingen, risico's en validatiestappen maken -> bij implementatie doorgeven aan `/plan`.

**Regels:** Schrijf in deze workflow GEEN implementatiecode of taakplannen. Geef na de architectuurbeslissing door aan `/plan`. Gebruik MCP-tools overal; vervang ze niet door ruwe file reads of grep.

**Wanneer gebruiken:** Keuzes voor systeemarchitectuur, grenzen van modules/services/eigenaarschap, refactorprioritering, ADR-auteurschap en onderzoek naar architectuurpijn (change amplification, verborgen afhankelijkheden en onhandige API's).

---

### /deepinit

**Beschrijving:** Schrijft de AGENTS.md die een bestaande codebase nodig heeft: commando's, beslissingen met hun redenen en wat verboden is. Andere documenten, zoals ARCHITECTURE.md of een `docs/`-kennisbasis, komen er als je erom vraagt.

**Trigger-keywords:** Geen. Start de workflow met `/deepinit`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Preparation -> uitzoeken wat de code niet zegt (commando's, beslissingen en hun redenen, verboden patronen, verschillen met de gewoontes van het framework) -> AGENTS.md schrijven (onder 100 regels) -> gevraagde andere documenten schrijven (ARCHITECTURE.md, boundary-AGENTS.md, `docs/`) -> controleren en rapporteren (geen dode links, regellimieten).

**Uitvoer:** AGENTS.md. Op verzoek: ARCHITECTURE.md, AGENTS.md-bestanden voor monorepo-pakketten en documenten onder `docs/`, zoals beslissingen, plannen en CODE-REVIEW.md.

---

### /review

**Beschrijving:** Volledige QA-reviewpipeline. Beveiligingsaudit (OWASP Top 10), prestatieanalyse, toegankelijkheidscheck (WCAG 2.2 AA) en codekwaliteitsreview.

**Trigger-keywords:** Geen. Start de workflow met `/review`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Reviewscope bepalen -> geautomatiseerde securitychecks (`npm audit`, `bandit` of het equivalent voor de stack) -> handmatige securityreview (OWASP Top 10) -> prestatieanalyse -> toegankelijkheidsreview (WCAG 2.2 AA) -> codekwaliteitsreview -> QA-rapport naar `.agents/results/result-review-{sessionId}.md` schrijven.

**Scope:** De scope komt uit het verzoek: specifieke bestanden, een featurebranch, een PR of het hele project. Een PR of branch wordt gedifft tegen de basisbranch. Zonder opgegeven scope reviewt de workflow de huidige ongecommitte wijzigingen en branchwijzigingen en vermeldt hij die aanname; hij vraagt alleen wanneer er niets is om de scope uit af te leiden.

**Optionele fix-verificatielus** (met `--fix`): na het QA-rapport domeinagenten spawnen om CRITICAL/HIGH-issues te herstellen, QA opnieuw draaien, in maximaal 2 reviewrondes.

**Delegatie:** Bij grote scopes delegeert de workflow de review aan een gespawnde QA-subagent.

---

### /security

**Beschrijving:** Voer de `oma-security`-skill uit voor broncode, agentskills of MCP-componenten. De workflow kiest de relevante engine, legt dekking en bewijs vast, valideert bevindingen en past de ingestelde CI-gate toe. Een pentest van een afgebakende webtestdeployment draait alleen op een uitdrukkelijk ARTEX-verzoek, tegen een ARTEX-platform dat je zelf aanlevert en dat is beoordeeld.

**Startpunt:** `/security`. De keyword-hook opent deze workflow niet vanuit een zin. Binnen de workflow bepalen doel en intentie hoe er wordt gecontroleerd. Een repositoryscan selecteert alleen broncode; skill-, MCP- en runtimescans worden niet impliciet toegevoegd.

**Doelen en engines:**

| Doel | Engine |
|--------|--------|
| Broncode | Standaard leest de agent de code; Cloudflare `security-audit`, Vercel Deepsec of Cisco AI Deep SAST wanneer de gebruiker er een noemt of met de kosten instemt |
| Agentskillpakket | Cisco Skill Scanner |
| MCP-component of -server | Cisco MCP Scanner |
| Webtestdeployment (runtime-pentest) | Standaard geen. ARTEX alleen op uitdrukkelijk verzoek, op een door de gebruiker aangeleverd en beoordeeld ARTEX-platform, binnen de toegestane doel- en uitvoeringsscope |

Runtimetests hebben geen meegeleverde engine: de skill installeert, bouwt of deployt geen ARTEX-platform. Zonder een uitdrukkelijk ARTEX-verzoek, een concrete webtestdeployment en een beoordeeld platform vermeldt de workflow de ontbrekende voorwaarde, legt hij de runtimefase vast als `skipped` en gaat hij door met de andere geselecteerde operaties.

De skill `security-audit` van Cloudflare is een opt-in engine op één beoordeelde commit; [oma-security](./agents.md#oma-security) legt uit waarom scanners hem markeren. Lokale reproductie draait in een sandbox volgens de regels van `oma-security`.

**Stappen:**

1. Lees `.agents/skills/oma-security/SKILL.md` en alleen de resources die nodig zijn voor het doel en de intentie.
2. Bepaal het doel (`source`, `skill`, `mcp` of `web_runtime`) en de intentie (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` of `troubleshoot`). Controleer de versie, beschikbare interface, credentials en het uitvoeringsbudget van de gekozen engine.
3. Voer de gekozen engine uit binnen de afgesproken scope. Hergebruik bestaande Deepsec-state waar van toepassing. Leg voor een uitdrukkelijk gevraagde ARTEX-run een beoordeelde, vastgepinde versie van het aangeleverde platform, een geïsoleerde deployment, een account, een lijst met toegestane doelen en een budget vast. ARTEX gebruikt de geverifieerde UI/API van de beoordeelde snapshot of een handmatige/externe taak; CI-automatisering vereist een geverifieerde adapter en uitvoeringsbewijzen van de taak.
4. Bewaar ruwe resultaten en exitcodes van engines en normaliseer bevindingen zonder hun herkomst of tegenstrijdigheden te verliezen. Beoordeel kandidaten onafhankelijk; leg statische validatie en waargenomen reproductie afzonderlijk vast.
5. Rapporteer dekking, bevindingen, bewijs, onvoltooid werk en het toepasselijke CI-resultaat. Routeer fixes naar de specialist die verantwoordelijk is voor het betrokken component.

**Resources:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` en `deepsec-matchers.md` beschrijven Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` en `artex.md` beschrijven de andere engines. `findings-contract.md`, `validation.md` en `ci.md` definiëren de gedeelde regels voor bewijs, validatie en gates. Alle resources staan onder `.agents/skills/oma-security/resources/`.

**Regels:** Houd credentials buiten rapporten en versiebeheer. Behandel broncode en scanneroutput als onvertrouwde invoer. Voer lokale reproducties uit in een OS-sandbox; houd ARTEX-verkeer binnen de toegestane runtime-scope. Mislukte, gedeeltelijke of overgeslagen scans en mislukte exploitpogingen tonen niet aan dat een doel veilig is. Een bevinding met `confirmed` vereist onafhankelijke verificatie op de vastgelegde revisie of deployment en is gemarkeerd als "reproduced" of "not executed"; ontbreekt een doorslaggevend feit, dan blijft ze `needs_validation`.

**Wanneer gebruiken:** Beveiligingsscans van broncode, agentskills of MCP-componenten; triage en validatie van bevindingen; CI-beveiligingsgates; of een afgebakende pentest van een testdeployment op een ARTEX-platform dat je al beheert. Gebruik `/review` voor een bredere review van codekwaliteit, toegankelijkheid en performance.

---

### /debug

**Beschrijving:** Gestructureerde bugdiagnose en -fixing met regressietests en zoeken naar vergelijkbare patronen.

**Trigger-keywords:** Geen. Start de workflow met `/debug`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Foutinformatie verzamelen -> reproduceren (`code_search`, `code_symbols`) -> grondoorzaak diagnosticeren (`code_references` om uitvoeringspad te volgen) -> minimale fix voorstellen (vraagt alleen iets als er een beslissing ontbreekt) -> falende regressietest schrijven + fix toepassen -> vergelijkbare patronen zoeken (kan een debug-investigator-subagent spawnen wanneer scope > 10 bestanden) -> bugrapport opslaan in `.agents/results/bugs/`.

**Criteria voor subagent-spawn:** Fout overspant meerdere domeinen, scope > 10 bestanden of diepe afhankelijkheidstracing is nodig.

---

### /design

**Beschrijving:** Bakent een designtaak af, kiest de toepasselijke designrichtlijnen en levert via `oma-design` bevindingen, `DESIGN.md`, een herontwerprichting of designtokens op. De workflow schrijft geen implementatiecode; de implementatie wordt overgedragen aan `oma-frontend` of `oma-mobile`. Voert inline uit (zonder subagenten te spawnen).

**Trigger-keywords:** Geen. Start de workflow met `/design`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:**

1. **De skill laden:** Lees `.agents/skills/oma-design/SKILL.md` en `resources/execution-protocol.md`. De skill is verantwoordelijk voor de leverancierselectie, het designcontract van het project en het opleveringsbewijs; de workflow bepaalt de volgorde van de operaties en voegt zelf geen visuele regels toe.
2. **Scope en context vaststellen:** Classificeer het gevraagde resultaat: bevindingen (een audit), een designsysteemdocument, een herontwerprichting of tokens. Lees het verzoek, de bestaande `DESIGN.md`, `.design-context.md` wanneer die bestaat, merkmateriaal, ondersteunde talen en de betrokken UI. Laad voor een bestaande site of applicatie `redesign-protocol.md` en stel Preserve of Overhaul vast voordat je wijzigingen voorstelt. De workflow vraagt alleen naar een keuze die het resultaat wezenlijk verandert en die het verzoek, de artefacten en de codebase niet beantwoorden. `.design-context.md` wordt alleen aangemaakt of bijgewerkt wanneer een inhoudelijke verkenningsronde de beslissing heeft onderbouwd.
3. **Richtlijnen kiezen en referenties verzamelen:** Kies via `external-design-skills.md` één leverancier voor de operatie (Interface Design, Taste of Impeccable). Een taak met alleen documentatie of een tokencontract blijft lokaal. Optionele inputs worden alleen geladen wanneer de taak erom vraagt: een gevraagde vendor-seed (`getdesign-fetcher.md`), een gevraagde Stitch-operatie (`stitch-integration.md`), beeldmateriaal en placeholders (`asset-strategy.md`) of een oppervlak dat rond een datatabel of grid is gebouwd (`data-grid.md`). Een niet-beschikbare integratie wordt gemeld als bewijsbeperking en niet stilzwijgend vervangen.
4. **De richting bepalen:** Pas de gekozen richtlijnen toe op het projectbewijs. Alternatieve richtingen worden alleen gepresenteerd wanneer een onopgeloste keuze het resultaat wezenlijk beïnvloedt; een bestaande richting en autorisatie volstaan wanneer ze die keuze beantwoorden.
5. **Het artefact maken:** Een designsysteem maakt `DESIGN.md` aan of werkt die bij volgens `design-md-spec.md`: design tokens in de front matter (het DESIGN.md-formaat van Google), daarna de secties en de Agent Prompt Guide. Tokens volgen `design-tokens.md` en mappen semantische rollen op het bestaande tokensysteem en themaformaat van het project. Een audit levert bevindingen op met de geïnspecteerde locatie, het bewijs, het effect en de aanbeveling, en wijzigt niets.
6. **Verifiëren en overdragen:** Voer de toepasselijke controles uit `checklist.md` uit en benoem wat is geïnspecteerd. Rapporteer de opgeleverde artefacten, de gekozen route en de herkomst ervan, de verificatieresultaten en de resterende beperkingen, en draag de implementatie daarna over aan `oma-frontend` (web) of `oma-mobile` (native).

**Beperkingen:** Elke richting blijft binnen het merk van het project, de CJK-fontdekking waar die talen worden ondersteund, de bestaande implementatiestack, responsive gedrag vanaf de kleinste ondersteunde viewport en WCAG AA, tenzij het project een strenger doel stelt. Controles die een gerenderde implementatie nodig hebben, worden gespecificeerd maar blijven niet-uitgevoerd bij werk dat alleen uit documenten bestaat.

---

### /scm

**Beschrijving:** Conventional Commits genereren met automatische splitsing per feature.

**Trigger-keywords:** Geen (uitgesloten van autodetectie).

**Stappen:** Wijzigingen analyseren (git status, git diff) -> features scheiden (bij > 5 bestanden over verschillende scopes/typen) -> type bepalen (feat/fix/refactor/docs/test/chore/style/perf) -> scope bepalen (gewijzigde module) -> beschrijving schrijven (imperatief, < 72 tekens) -> commit direct uitvoeren (geen bevestigingsprompt).

**Regels:** Gebruik nooit `git add -A`. Commit geen secrets. Gebruik HEREDOC voor meerregelige berichten. Voeg alleen een co-author-trailer toe wanneer de effectieve `scm.co_author`-configuratie die inschakelt en beide waarden levert.

---

### /convert

**Beschrijving:** Een bestand van het ene formaat naar het andere converteren, gerouteerd op mediacategorie. **Documenten** (PDF via `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML/DOCX/XLSX/PPTX via `kordoc`/`oma-hwp`) worden naar Markdown geëxtraheerd. **Afbeeldingen**, **video** en **audio** worden met `ffmpeg` naar een doelindeling getranscodeerd (al beschikbaar voor `oma-video`).

**Trigger-keywords:** Geen (wordt expliciet met een invoerpad aangeroepen).

**Stappen:** Invoer valideren en routeren op categorie (document `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; afbeelding `.jpg`/`.png`/`.webp`/…; video `.mp4`/`.mov`/…; audio `.mp3`/`.wav`/…) -> doelindeling oplossen (documentstandaard = Markdown; media = expliciete `--to`) -> converteren (PDF: `uvx opendataloader-pdf`, gescande PDF's gebruiken kordoc of hybride OCR; HWP/Office: `bunx kordoc@latest --table-format gfm`; media: `ffmpeg`) -> verifiëren (Markdown lezen / media met `ffprobe`) -> bron→doelindeling en kwaliteits-/codeckeuzes rapporteren.

**Regels:** Routeer op categorie; draai nooit een documentconverter op media of omgekeerd. De standaardoutput staat in dezelfde map als de invoer. Rapporteer kwaliteits-/codeckeuzes voor media (transcoding is niet lossless). Sla geen stappen over. De responstaal volgt `.agents/oma-config.yaml`.

**Wanneer gebruiken:** PDF-, HWP- of Office-documenten naar Markdown converteren voor LLM/RAG-inname, of afbeeldingen (jpg→webp/png), video (mov→mp4, mp4→gif) en audio (wav→mp3) transcoderen.

---

### /docs

**Beschrijving:** Documentatiedrift en sync via `oma-docs`. Verify vindt kapotte refs in alle repo-Markdown (standaardglob `**/*.{md,mdx}`); sync stelt per document patches voor die door een git-diff zijn geraakt. De modus `i18n` toont verouderde of ontbrekende vertalingen, en de modus `lint` controleert de stijl van vertaalde docs. Voert inline uit (zonder subagenten); alle vendors roepen `oma docs` direct aan.

**Trigger-keywords:** Geen. Start de workflow met `/docs`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Modus detecteren (`verify` standaard; `sync` wanneer de prompt sync noemt of een git-diffbereik levert; `i18n` voor verouderde of ontbrekende vertalingen; `lint` voor de stijl van vertaalde docs) -> preflight (`command -v oma`; bij sync bruikbare diff bevestigen, terugvallen op `HEAD~1..HEAD`) -> Verify: `oma docs verify --json` (exit `0` schoon, `1` kapotte refs), Sync: `oma docs sync --json` op het bereik, i18n: `oma docs i18n --json` of lint: `oma docs lint --json` -> bevindingen synthetiseren volgens het host-LLM-contract (verify: groeperen op CRITICAL/HIGH/MEDIUM/LOW met concrete fixes; sync: minimale unified-diff-patches opstellen) -> eerst over elke sync-patch beslissen: een verzoek om de docs bij te werken dekt de patches binnen zijn bereik; bij alle andere en bij open keuzes vragen (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> één beslissing voor de hele run vastleggen, de patches toepassen en de index eenmaal regenereren via `oma docs verify --json` -> modus, aantallen per type en verwijzingen naar `docs/generated/doc-refs.json` / `url-drift.json` rapporteren.

**Regels:** Pas een sync-patch alleen toe als het verzoek die dekt of de gebruiker ermee instemt. De modi `i18n` en `lint` rapporteren alleen: `oma-translation` corrigeert vertalingen, en alleen als de wijzigingen zijn toegestaan. Wijzig `.agents/` nooit (SSOT). Ontbreekt `oma docs`, toon dan een installatiehint en stop — val niet terug op handmatige greps.

**Bestanden gelezen:** doel-Markdown (`**/*.{md,mdx}` of gevraagde glob), `git diff` voor sync-`changedFiles`.
**Bestanden geschreven:** `docs/generated/doc-refs.json` (altijd opnieuw gegenereerd door verify), `docs/generated/url-drift.json` (wanneer URL-check draait), goedgekeurde doc-patches (bij sync).

**Wanneer gebruiken:** Controleren of docs bij de codebase passen (kapotte bestandspaden, CLI-commando's, configkeys, env-vars), of patches voorstellen na een codewijziging.

---

### /recap

**Beschrijving:** Dagelijkse of periodieke werkrecap via `oma-recap`. Lost datum of venster op uit natural language, roept `oma recap --json` aan over geschiedenissen van meerdere AI-tools (Grok, Claude, Codex, Qwen, Cursor, Antigravity), delegeert thema-analyse en Markdown-opmaak aan de skill en meldt een TL;DR plus opslagpad. Voert inline uit (zonder subagenten); alle vendors roepen `oma recap` direct aan.

**Trigger-keywords:** Geen. Start de workflow met `/recap`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:** Modus detecteren en venster oplossen (`daily` standaard met vandaag; `period` voor een kalenderperiode zoals "this week" of een rollende zoals "지난 7일") -> `--tool`-filter alleen ophalen als gebruiker tools expliciet noemt (`grok, claude, codex, qwen, cursor, antigravity`) -> `oma recap --json` draaien (daily: `--date YYYY-MM-DD`; kalenderperiode of datumbereik: `--since` / `--until`; rollende periode: `--window 7d` / `30d`) -> synthese volgens skillcontract opslaan (15-minutendrempel voor thema's, dag- versus meerdagensjabloon) -> 3-bullet TL;DR en opslagpad rapporteren.

**Regels:** Wijzig `.agents/` nooit (SSOT). Vertaal technische termen (projectnamen, toolnamen, CLI-vlaggen) in de opgeslagen recap nooit automatisch. Verzin geen recap als geen bron beschikbaar is.

**Bestanden gelezen:** Conversatiegeschiedenissen van AI-tools (via `oma recap`).
**Bestanden geschreven:** `.agents/results/recap/{date}.md` of `.agents/results/recap/{start}~{end}.md`.

**Wanneer gebruiken:** Werk over AI-tools heen van een dag of periode samenvatten (week/maand), eventueel gefilterd op specifieke tools.

---

### /stack-set

**Beschrijving:** Projecttechstack automatisch detecteren en taalspecifieke referenties genereren voor de opgeloste domeinskill. Backendmanifesten routeren naar `oma-backend`; mobile stacks (Swift/iOS via `Package.swift`/`.xcodeproj`, Kotlin/Android via `settings.gradle.kts`, Flutter via `pubspec.yaml`, React Native via `package.json` + react-native) routeren naar `oma-mobile`; frontendmanifesten (Angular, Next.js, React, Vue, Svelte) routeren naar `oma-frontend`. Wanneer meer dan één domein wordt gedetecteerd en het verzoek er geen noemt, vraagt de workflow welk domein moet worden geconfigureerd.

**Trigger-keywords:** Geen (uitgesloten van autodetectie).

<!-- oma-docs:ignore-start -->
**Stappen:** Detecteren (`oma stack detect --json` leest de manifesten van elke map) -> Tonen (elk onderdeel tonen en alleen naar onduidelijkheden vragen) -> Genereren (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` met 8 verplichte patronen, en voor backend `stack/api-template.*`; een mobile stack bewaart het snippet voor de API-service of repository in `stack/snippets.md`) -> Verifiëren.
<!-- oma-docs:ignore-end -->

**Uitvoer:** Bestanden in de `stack/`-map van de opgeloste domeinskill (bijvoorbeeld `.agents/skills/oma-backend/stack/` of `.agents/skills/oma-mobile/stack/`). Wijzigt SKILL.md of `resources/` niet.

---

### /video

**Beschrijving:** De `oma-video`-skill end-to-end aansturen: briefing -> script -> narratie -> visuals -> captions -> render-spec -> beheerde HyperFrames (of MoneyPrinterTurbo)-compositor. De workflow maakt een reproduceerbare runmap en levert pas na compositor- en ffprobe-checks een echte `.mp4`. Providerconfiguratie is optioneel voor ondersteunde asset-fallbacks; een fout in compositor of toolchain blijft een mislukte run. Voert inline uit (zonder subagenten te spawnen).

**Trigger-keywords:** Geen. Start de workflow met `/video`. De keyword-hook opent deze workflow niet vanuit een zin.

**Stappen:**
1. **Briefing en modus oplossen:** Kies `shorts` (9:16), `explainer` (16:9) of `demo` (een door een mens gemaakte schermopname, aangeleverd met `--capture`); pas modusdefaults toe, overschrijfbaar met vlaggen.
2. **Script samenstellen:** De agent schrijft de scènes en de narratie en geeft ze door met `--script <path>`. Zonder dat bestand bouwt de CLI een deterministische outline uit de briefing. De CLI roept geen LLM aan.
3. **Assets synthetiseren:** Narratie via `oma-voice`, visuals standaard via `oma-image`, key-free captionalignment en voor `demo` de ingelezen opname van de mens. Een `oma-slide`-frame wordt alleen gebruikt voor een scène waarvan `visual.ref` een bestaande deckmap noemt; stockvisuals (Pexels) worden bereikt met `--visual stock` wanneer hun key is ingesteld. `--source web --url` voegt alleen URL-context toe; de CLI opent geen browser en neemt er geen op. Elke provider valt terug op een deterministische fallback.
4. **Render-spec bouwen:** Schrijf `render-spec.json` (de determinismegrens) plus assets in de runmap.
5. **Renderen:** Spawn het beheerde HyperFrames-project (of MoneyPrinterTurbo) als subprocess. Een normale compositor- of toolchainfout laat de run falen; de deterministische placeholder is alleen beschikbaar via het expliciete mock/testpad (`OMA_VIDEO_MOCK=1`). Een `demo`-run heeft `--polish` nodig om de opname door de `Demo`-compositie te leiden, waar persoonsgegevens worden gemaskeerd; zonder die optie is de uitvoer-MP4 de ruwe, ongemaskeerde opname.

**Uitvoer:** Een runmap in `.agents/results/videos/{timestamp}-{shortid}-{mode}/` met `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4` en `manifest.json`. Zie de [Video Generation guide](../guide/video-generation.md).

---

### /schedule

**Beschrijving:** Tijdgebonden agentjobs registreren en beheren via `oma schedule <action>`. Jobs staan in een globale registry (`~/.oma/schedule/`) en draaien via de native OS-scheduler (launchd op macOS, systemd user timers op Linux, schtasks op Windows, crontab als POSIX-fallback); elke run stapt opnieuw de harness binnen via `oma agent spawn`.

**Trigger-keywords:** Geen (slash-aangeroepen workflow voor tijdgebonden jobs met `oma schedule <action>`).

**Stappen:** Intent oplossen (add / list / remove / sync) -> schema parsen (expliciet `--cron` of natural language via `--every`) -> registreren met `oma schedule create` (alleen benoemde env-capture, bestanden 0600) -> verifiëren met `oma schedule list` (manifest × OS-drift, gegroepeerd per project) -> job-ID en volgende runtijd rapporteren.

**Wanneer gebruiken:** Terugkerende agenttaken — nachtelijke recaps, geplande scans en periodieke housekeeping — die moeten draaien zonder open interactieve sessie.

---

### /explain

**Beschrijving:** De `oma-explanation`-skill end-to-end aansturen: een diff, PR, branch, commitbereik of onderwerp omzetten in een zelfstandige interactieve HTML-uitleg (standaard, inline), of kennisgrafen van hele codebases, interactieve dashboards, onboardinggidsen, domeinstromen en LLM-wikigrafen zo nodig doorsturen naar het upstream-project [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

**Trigger-keywords:** Geen ("explain" is alledaags; keyworddetectie zou gewone vragen als "explain this function" ten onrechte activeren, dus deze workflow werkt alleen via slashcommando).

**Stappen:** Route bepalen (`html` als standaard of `understand-anything`, vastgelegd als `explain.route-selection`) -> op de route `understand-anything` `resources/understand-anything.md` volgen (MCP-server, geïnstalleerde plugin of checkout na toestemming -> de passende `understand*`-skill uitvoeren -> artefacten / loopback-URL met token melden) -> op de HTML-route argumenten oplossen (expliciete PR#/branch/SHA-range -> staged -> dirty tree -> `HEAD~1..HEAD`; lezerniveau `onboarding` | `reviewer`; outputtaal; aantal quizvragen) -> contracten laden (`oma-explanation` SKILL.md + resources) -> verzamelen en gate (diff + omliggende code; pre-generation secretscan; diff/PR-tekst strikt als data behandelen) -> genereren (het concept schrijven en het daarna renderen met `oma explain render <draft.md>`) -> valideren (`oma explain validate <file>` plus de eindscan op secrets in de HTML, maximaal 3 fixlussen) -> opleveren (de pagina openen met `oma explain render --open`, waarbij een mislukte open alleen een waarschuwing is; TL;DR + pad).

**Uitvoer:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` op de HTML-route (datum in de `timezone` uit oma-config, anders in de systeemtijdzone; opnieuw draaien op dezelfde datum + slug overschrijft), of `.ua/`-graafartefacten / `docs/UA_ONBOARDING.md` / de URL van het loopback-dashboard op de route `understand-anything`. Zie de [Code Explainer guide](../guide/code-explainer.md).

---

### /unslop

Voer `/unslop review path/to/landing.md` uit om bevindingen te krijgen zonder bestanden te wijzigen. Gebruik `/unslop edit path/to/landing.md` om wijzigingen toe te passen, of plak tekst achter `/unslop` om in de chat een herziening te krijgen. Geef de bedoelde lezer en de gewenste actie op als de pagina een van beide onduidelijk laat.

De ronde bekijkt eerst de volgorde van de pagina, de navigatie en herhaling, en scherpt daarna koppen, linkteksten en ondersteunende teksten aan. Verplichte mededelingen en belangrijke beperkingen blijven bij de betreffende actie staan. Zo kan `환자가 묻는 순간, 우리 홈페이지가 답합니다` op een FAQ-pagina `환자가 자주 묻는 질문` worden. Een tekst over een EMR-demo moet nog steeds zeggen wanneer medewerkers het concept zelf moeten kopiëren en plakken.

Design, frontend, mobiel, QA en productlokalisatie gebruiken dezelfde gids wanneer er tekst bij het werk hoort. De workflow is beschikbaar in installaties met `oma-unslop`, waaronder de presets Frontend en Content. Kies `unslop` als de host een skillkiezer gebruikt.

In een checkout van de OMA-broncode draait `oma skill eval --skill oma-unslop --live` de synthetische tekstcases met een ingestelde evaluatie-agent. CI controleert de scoring van de fixtures en de ontdekking van de workflow zonder een model aan te roepen.

---

## Skills versus workflows

| Aspect | Skills | Workflows |
|--------|--------|-----------|
| **Wat het zijn** | Agentexpertise (wat een agent weet) | Georchestreerde processen (hoe agenten samenwerken) |
| **Locatie** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Activatie** | De host matcht de naam van de skill en, bij de meeste hosts, de beschrijving; de skill-injector kan hints toevoegen | Slashcommando. `oma-mode`, `ultrawork` en `work` starten ook wanneer een zin de modus bij naam aanroept |
| **Scope** | Uitvoering binnen één domein | Proces met meerdere stappen, vaak met meerdere agenten |
| **Voorbeelden** | "Build a React component" | "Plan the feature -> build -> review -> commit" |

---

## Autodetectie: hoe het werkt

### Het hook-systeem

oh-my-agent gebruikt een `UserPromptSubmit`-hook die draait voordat elk gebruikersbericht wordt verwerkt. De settings van de vendor registreren één `<hookDir>/oma-hook.sh --vendor <v> --event <e>`-entry die naar `oma hook run` routeert; de handlerketen draait in-process. De keten bestaat uit:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, inline in de `oma`-binary): de tabel `workflows` routeert via keywords alleen `oma-mode`, `ultrawork` en `work`, en alleen op de expliciete naam van elke modus. Keywordhints voor skills staan in hetzelfde bestand.
2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): TypeScriptlogica die gebruikersinvoer op die namen scant en workflowactivatiecontext injecteert. `workflow-call.ts` ernaast onderscheidt een aanroep van een modus van een vermelding van de naam.
3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): draait bij `Stop` en dwingt persistente workflowuitvoering af: zolang er een statusbestand actief is, zet hij de agent weer aan het werk.

### Detectiestroom

1. De gebruiker typt een prompt.
2. De hook controleert of de prompt met een `/command` begint (zo ja, keywordinjectie overslaan; het commando laadt de workflow). Een persistent slashcommando schrijft nog steeds het statusbestand van die modus.
3. De hook saneert de invoer (codeblokken, geciteerde strings en geplakte system-echo-blokken strippen) en scant daarna de keywordlijsten onder `workflows` in `.agents/hooks/core/triggers.json`. Die lijsten bevatten alleen de expliciete namen van `oma-mode`, `ultrawork` en `work`.
4. Als er een match is, controleer je of de invoer bij informatieve patronen past.
5. Is de vraag informatief (bijvoorbeeld "what is ultrawork?"), filter die dan weg (geen workflowtrigger).
6. Roept de zin de modus aan ("use ultrawork for this", "work 모드로 고쳐줘"), injecteer dan `[OMA WORKFLOW: {workflow-name}]` en draag de agent op die workflow direct te starten. Een zin die de naam alleen noemt ("ultrawork is slow", "Add a work mode toggle") triggert niets. Als meerdere namen worden aangeroepen, wint de langste en daarna de eerst genoemde.
7. Dezelfde aanroep schrijft het statusbestand van de persistente modus. De modus noemen binnen een korte vraag start hem nog steeds (`ultrawork로 해줄래?`). Een vraag over de modus (`What is ultrawork?`) doet dat niet.
8. De agent leest de geïnjecteerde tag en laadt het bijbehorende workflowbestand uit `.agents/skills/{name}/SKILL.md`.

### Taalsectieconventie

`.agents/hooks/core/triggers.json` gebruikt voor `keywords` en `informationalPatterns` een structuur per taal:

| Sectie | Gedrag |
|---------|---------|
| `*` | Universal. Gebruik voor Engelse inhoud (lingua franca) en echt cross-language tokens (zoals workflownaam `"ultrawork"`). |
| `en` | Engels. Functioneel gelijk aan `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Taalspecifieke formuleringen. |

Elke sectie wordt altijd geladen: gebruikers typen hun prompt in de taal waarin ze denken, en de instelling `language` in `.agents/oma-config.yaml` bepaalt alleen de antwoordtaal. Een keyword in één taal kan alleen matchen met een prompt die dat schrift bevat, dus het samenvoegen van alle secties kan niet afgaan op niet-gerelateerde prompts.

Woordgrenzen hangen alleen af van het keyword zelf, nooit van `language`: ASCII-keywords matchen alleen hele woorden (dus "work" matcht niet met "network" en "ulw" niet met een langere identifier), terwijl keywords met niet-ASCII-tekst als substrings matchen, omdat CJK-partikels direct aan het woord vastzitten ("디버그해줘"). Begint zo'n keyword met een ASCII-woord, dan houdt die kant zijn grens: "work 모드" wordt niet gevonden in "network 모드".

### Filtering van informatieve patronen

De sectie `informationalPatterns` in `.agents/hooks/core/triggers.json` bevat zinnen die op vragen in plaats van commando's wijzen. Rond elke mogelijke workflowmatch wordt in een venster van 60 tekens gecontroleerd:

| Sectie | Voorbeelden van patronen |
|---------|----------------------|
| `*` (universeel Engels) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Als de invoer zowel een expliciete modusnaam als een informatief patroon matcht, wint het informatieve patroon en wordt geen workflow gestart. Dat blokkeert prompts zoals:
- `"what is ultrawork?"`: `what is` in `*` blokkeert het keyword `ultrawork`
- `"ultrawork 트리거 해주면 되나요?"`: `트리거` in `ko` blokkeert het keyword `ultrawork`

### Workflows die de keyword-hook niet opent {#workflows-the-keyword-hook-does-not-open}

Elke workflow behalve `oma-mode`, `ultrawork` en `work` start vanuit zijn slashcommando. Het procedurebestand staat op `.agents/skills/{name}/SKILL.md` (met `disable-model-invocation: true` en `metadata.oma-kind: workflow`). `/explain` blijft slash-only omdat "explain" alledaagse taal is. Keywordhints voor skills in hetzelfde bestand staan daar los van en injecteren nog steeds skillcontext.

---

## Mechaniek van de persistente modus {#persistent-mode-mechanics}

### Statusbestanden

Persistente workflows (oma-mode, ultrawork, work) maken statusbestanden in `.agents/state/` wanneer ze expliciet worden aangeroepen (zie [Persistente workflows](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` is de sessie-ID van de host, zodat gelijktijdige sessies geen bestand delen. Een bestand legt de workflownaam, sessie-ID, activatietijd, laatste activiteit en het reinforcementaantal vast, plus na `oma goal set` het goal contract. Fasevoortgang wordt bijgehouden in geheugenbestanden zoals `session-ultrawork-*.md`, niet hier.

### Reinforcement

Zolang een persistente workflow actief is, blokkeert de `persistent-mode.ts`-hook een stop en antwoordt hij met `[OMA PERSISTENT MODE: {workflow-name}]`: lees de workflow opnieuw en ga verder bij de eerste stap zonder resultaat. Na 5 blokkades zonder bericht van jou laat hij de sessie stoppen en legt hij de workflow als mislukt vast.

Hij blokkeert en telt niet zolang de sessie wacht: haar subagenten of achtergrondcommando's draaien nog, ze heeft voor zichzelf een eenmalige wekker gezet, je hebt haar gevraagd te wachten, of ze draait [binnen Orca](./parallel-execution.md#inside-orca), waar workers eigen sessies zijn.

### Goal contract (optionele stop gate + budget)

`oma goal set` koppelt een mechanisch voltooiingscontract aan een actieve persistente workflow:

- `--gate typecheck|test|lint`: de Stop-hook laat de sessie **alleen eindigen wanneer dat `package.json`-script slaagt** (als argv-array uitgevoerd, zonder shell; vrije commando's worden bewust geweigerd). Bij falen blokkeert de hook met de staart van de output; fouten en time-outs tellen mee voor de reinforcementlimiet zodat een rode gate niet eeuwig blokkeert. Een gate die slaagt beëindigt de workflow, waar die ook staat; stel hem dus pas tegen het einde in. `/work` en `/ultrawork` doen dat in hun laatste stap, met `typecheck` of `lint`, als het project zo'n script heeft en het slaagt.
- `--budget-minutes <n>`: wall-clockbudget vanaf activatie. Bij overschrijding wordt de workflow gedeactiveerd en kan een eerlijke gedeeltelijke stop worden gemaakt, vastgelegd in het eventlog van de sessie.
- `--end partial|failed --reason <text>`: beëindigt een run die door een limiet of een ontbrekende toestemming is gestopt voordat hij klaar was. De volgende stop beëindigt de workflow zonder gaterun en legt hem met de reden vast als mislukt. `/work` en `/ultrawork` doen dat in hun laatste stap.

Voordat een geslaagde gate of `--end` de workflow beëindigt, vraagt de hook één keer naar de beslissingen die de run niet heeft vastgelegd, zoals het oordeel van een reviewronde. De run-receipts laten zien welke nodig waren. Wat bij de volgende stop nog ontbreekt, komt als `decision.missing` in het eventlog van de sessie.

Zonder contract werkt de persistente modus zoals hierboven beschreven — het contract is opt-in. Zie `goal set` in de [CLI-commandoreferentie](../cli-interfaces/commands.md#goal-set).

### Deactivering

Om een persistente workflow te deactiveren, stuurt de gebruiker "stop", "cancel", "workflow done" of hetzelfde in een ondersteunde taal, los of gevolgd door een laatste stap ("stop and commit"). "Stop the dev server" vraagt om iets anders en laat de workflow actief. "Wait", "hold on" of "pause" houdt hem alleen tot het volgende bericht tegen. Het deactiveren:
1. verwijdert het statusbestand uit `.agents/state/`;
2. laat de sessie weer stoppen;
3. keert terug naar de normale werking.

De workflow kan ook natuurlijk eindigen wanneer alle stappen klaar zijn en de laatste gate slaagt. Met een geconfigureerde `goal set`-gate deactiveert een geslaagde gate de workflow automatisch.

---

## Typische workflowsequenties

| Doel | Sequentie |
|------|----------|
| Feature binnen één domein | Taak beschrijven → relevante skill → implementeren → gerichte verificatie |
| Een doel dat je van begin tot eind overdraagt | `/oma-mode` → route kiezen → doorgaan tot aan de eindvoorwaarde is voldaan → rapport |
| Complex multi-domeinproject | `/work` → PM plant → review binnen geautoriseerde scope → agenten spawnen → QA reviewt → issues herstellen → rapport |
| Een vaststaand plan uitvoeren | `/plan` → taakopdeling → `/work` → afhankelijkheden oplossen → onafhankelijke taken spawnen → elke taak verifiëren → rapport |
| Oplevering met maximale kwaliteit | `/ultrawork` → PLAN (plan + 2 reviews) → IMPL → VERIFY (3 reviews) → REFINE (3 reviews + opruimen) → SHIP (2 reviews); alleen de reviews die de wijziging nodig heeft |
| Bugonderzoek | `/debug` → reproduceren → grondoorzaak → minimale fix → regressietest → scan op vergelijkbare patronen |
| Van design naar implementatie | `/brainstorm` → ontwerpdocument → `/plan` → taakopdeling → `/work` → parallelle implementatie → `/review` → `/scm` |
| Nieuwe codebase instellen | `/deepinit` → AGENTS.md |

---

## Zie ook

- [Parallelle uitvoering](./parallel-execution.md): `oma agent spawn` en monitoring
- [Projectstructuur](./project-structure.md): waar workflowstate en geheugenbestanden staan
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): stop gate en budget voor persistente workflows
- [Gids voor multi-agentprojecten](../guide/multi-agent-project.md)
- [Probleemoplossing](../guide/troubleshooting.md)
- [Woordenlijst](../getting-started/glossary.md)
