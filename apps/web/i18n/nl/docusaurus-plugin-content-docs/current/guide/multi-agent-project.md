---
title: "Gids: Multi-agentprojecten"
sidebar_label: Multi-agentprojecten
description: Volledige gids voor het coördineren van meerdere domeinagents voor frontend, backend, database, mobile en QA, van planning tot merge.
---

# Gids: Multi-agentprojecten

## Wanneer gebruik je multi-agentcoördinatie?

Je feature beslaat meerdere domeinen: backend-API + frontend-UI + databaseschema + mobileclient + QA-review. Eén agent kan de volledige scope niet uitvoeren. De domeinen moeten parallel vooruitgaan zonder elkaars bestanden te overschrijven.

Multi-agentcoördinatie is de juiste keuze wanneer:

- De taak 2 of meer domeinen omvat (frontend, backend, mobile, db, QA, debug, pm).
- Er API-contracten tussen domeinen zijn (bijvoorbeeld een REST-endpoint dat zowel door web als mobile wordt gebruikt).
- Je parallelle uitvoering wilt gebruiken om de doorlooptijd te verkorten.
- Je na de implementatie een QA-review over alle domeinen nodig hebt.

Als je taak volledig binnen één domein past, gebruik je rechtstreeks de specifieke agent.

---

## De volledige reeks: van /plan tot /review

De aanbevolen multi-agentworkflow volgt een vaste pipeline met vier stappen.

```mermaid
flowchart LR
  plan["/plan"] --> planFile["plan-{sessionId}.json"]
  planFile -->|"loaded by"| work["/work"]
  work -.->|"no usable plan"| plan
  work --> spawn["Agents per priority tier (Orca workers, native subagents, or oma agent spawn)"]
  spawn --> review["/review (QA)"]
```

### Stap 1: /plan voor requirements en taakdecompositie

De workflow `/plan` draait inline (zonder subagenten te starten) en maakt een gestructureerd plan.

```text
/plan
```

Wat er gebeurt:

1. **Requirements verzamelen:** De PM-agent vraagt naar doelgebruikers, kernfeatures, beperkingen en deploymentdoelen.
2. **Technische haalbaarheid analyseren:** Gebruikt de geconfigureerde code-intelligenceprovider om herbruikbare code en architectuurpatronen in de bestaande codebase te vinden.
3. **API-contracten definiëren:** Ontwerpt endpointcontracten (methode, pad, request-/responseschema's, auth en foutresponses) en slaat ze op in `.agents/results/api-contracts/` (runartefacten). Duurzame specs worden gepromoveerd naar `docs/plans/contracts/` wanneer ze worden gecommit.
4. **Opsplitsen in taken:** Deelt het project op in uitvoerbare taken, elk met een toegewezen agent, titel, acceptatiecriteria, prioriteitstier (tier 1 draait als eerste) en afhankelijkheden.
5. **Plan tonen:** Presenteert taken, agenten, volgorde en afrondingscriteria en gaat dan verder. De workflow vraagt alleen iets als er een beslissing of autorisatie ontbreekt.
6. **Plan opslaan:** Schrijft het plan naar `.agents/results/plan-{sessionId}.json` en bij Medium- en Complex-werk een tracker naar `docs/plans/work/`.

De output `.agents/results/plan-{sessionId}.json` is de input voor `/work`.

### Stap 2: /work voor uitvoering

```text
/work
```

1. Laadt `.agents/results/plan-{sessionId}.json`, of een ander plan dat is genoemd of dat het doel van dit verzoek heeft, en zegt welk plan het is. Als er geen bruikbaar plan is, maakt het er een via `/plan` met dezelfde sessie-ID; dat plan krijg je te zien voordat een agent start.
2. Bepaalt de [sessie-ID](#session-id-strategy) van de run.
3. Selecteert de skillreferenties die elke taak nodig heeft en legt de taken vast: in `task-board-{sessionId}.md` in de geheugenmap, of als Orca Tasks met afhankelijkheden binnen een Orca-sessie. De geselecteerde referenties zijn notities van de coördinator; de launcher dwingt ze niet af.
4. Dispatcht agents per prioriteitsniveau (eerst niveau 1, dan niveau 2, enzovoort), met taken van hetzelfde niveau parallel. Elke agent krijgt zijn taakbeschrijving, de API-contracten, de context en de geselecteerde referenties. Binnen Orca is elke agent een Orca-worker; elders is het een native subagent wanneer de vendor overeenkomt, en anders `oma agent spawn`.
5. Wacht op de melding dat een agent klaar is. Binnen Orca beëindigt de coördinator zijn beurt en wekt Orca hem wanneer een worker rapporteert of een vraag stelt. Alleen als de host geen meldingen stuurt, vraagt hij `oma agent status` op met steeds langere tussenpozen.
6. Controleert elke voltooide taak: de receipt met de verplichte controles van het plan, `oma verify agent` voor scope, geheimen en rolspecifieke controles, en de API-contracten. Daarna voegt `oma run merge` het werk uit aparte worktrees samen, waarvoor je vóór de eerste worktree één keer toestemming wordt gevraagd, en één QA-agent beoordeelt het samengevoegde resultaat (OWASP Top 10, prestaties, toegankelijkheid, codekwaliteit). `WARNING` betekent alleen MEDIUM-bevindingen en geldt als geslaagd.
7. Stuurt CRITICAL- en HIGH-bevindingen terug naar de eigenaar van de code. Een taak krijgt in totaal 3 pogingen, waarbij de oorspronkelijke poging, herpogingen en verkenningshypothesen meetellen, en een wijziging krijgt 2 reviewrondes. Is de oorzaak onbekend, dan probeert een **Exploration Loop** twee aanpakken naast elkaar en houdt de betere. Bij een limiet wordt de taak gerapporteerd als `partial` of `failed`.
8. Verzamelt alle bestanden `result-{agentId}-{taskId}-{runId}-{sessionId}.md` en stelt een eindrapport samen.

`/work` is persistent: de sessie wordt weer aan het werk gezet wanneer ze te vroeg wil stoppen, totdat de run klaar is of je "workflow done" zegt. Zie [Binnen Orca](../core-concepts/parallel-execution.md#inside-orca) voor wat er verandert wanneer de sessie in Orca draait.

### Stap 3: agent spawn voor CLI-agentbeheer

Het commando `agent spawn` is het low-levelmechanisme dat workflows intern gebruiken. Je kunt het ook rechtstreeks gebruiken:

```bash
oma agent spawn backend "Implement user auth API with JWT" 20260324-143000 -w ./api
```

**Alle vlaggen** (`oma agent spawn --help`):

| Vlag | Beschrijving |
|:-----|:-------------|
| `--vendor <vendor>` | Overschrijving van de CLI-vendor (antigravity/claude/codex/cursor/opencode/qwen/grok/pi). Overschrijft de modelresolutie voor deze spawn. |
| `-w, --workspace <path>` | Werkmap voor de agent. Zonder waarde of met `.` de eerste gebruikelijke map van de rol die bestaat, zoals `apps/web`, en anders de huidige map. |
| `--task-id <id>` | Koppelt de spawn aan een taak in het sessieplan; standaard de agent-ID. |
| `--isolation worktree` | Maakt een git-worktree voor de spawn; standaard is er geen extra isolatie. |
| `--read-only` | Voor een reviewer: de agent wijzigt geen bestand, en zijn antwoord wordt als rapport opgeslagen. |
| `--resumed-from <run-id>` | Koppelt een retry aan de voorafgaande run. |
| `--fallback-vendors <vendors>` | Geordende, door komma's gescheiden keten van fallbackvendors voor deze spawn. |

**Volgorde voor vendorresolutie** (eerste match wint):

1. De `--vendor`-vlag op de commandoregel
2. De `agents:`-override in `oma-config.yaml` voor deze agent
3. De standaardagenten van de actieve `model_preset`

Zie [Modellen per agent](./per-agent-models.md) voor configuratiedetails.

**Standaardmap:** zonder `-w` start de agent in de eerste van zijn gebruikelijke mappen die bestaat, zoals `apps/web` of `frontend` voor de frontend-agent. Geef `-w` op voor elke andere map.

**Promptresolutie:** Het argument `<prompt>` kan inline tekst of een bestandspad zijn. Als het pad naar een bestaand bestand verwijst, worden de inhoud ervan als prompt gebruikt. Het uitvoeringsbeleid, het resultaatcontract en wat alleen die vendor nodig heeft worden automatisch toegevoegd.

### Stap 4: /review voor QA-verificatie

```text
/review
```

De reviewworkflow voert een volledige QA-pipeline uit:

1. **Scope bepalen:** Neemt de scope over uit het verzoek (specifieke bestanden, een featurebranch, een PR of het hele project). Als er geen scope is opgegeven, reviewt hij de huidige niet-gecommitte en branchwijzigingen en vermeldt hij die aanname; hij vraagt alleen door wanneer er niets is om op af te bakenen.
2. **Geautomatiseerde securitycontroles:** Voert `npm audit`, `bandit` of het equivalent uit.
3. **Handmatige review volgens OWASP Top 10:** Injection, broken auth, gevoelige data, toegangscontrole, misconfiguratie, onveilige deserialisatie, kwetsbare componenten en onvoldoende logging.
4. **Performanceanalyse:** N+1-queries, ontbrekende indexen, onbegrensde paginering, memory leaks, onnodige rerenders en bundelgroottes.
5. **Toegankelijkheid:** WCAG 2.2 AA, inclusief semantische HTML, ARIA, toetsenbordnavigatie, kleurcontrast en focusbeheer.
6. **Codekwaliteit:** Naamgeving, foutafhandeling, testdekking, TypeScript strict mode, ongebruikte imports en async/await-patronen.
7. **Rapport:** Bevindingen worden ingedeeld als CRITICAL / HIGH / MEDIUM / LOW met `file:line`, beschrijving en herstelcode.

Voor grote scopes delegeert de workflow aan de QA-agent. Met de optie `--fix` start een Fix-Verify Loop: domeinagents lossen CRITICAL/HIGH-problemen op, de review wordt opnieuw uitgevoerd, in maximaal 2 reviewrondes.

---

## Sessie-ID-strategie {#session-id-strategy}

Eén sessie-ID benoemt een hele run: de besluiten, notities, het plan, de agentruns en de rapporten. `/work`, `/ultrawork` en `/oma-mode` nemen de eerste die van toepassing is:

1. De ID die een aanroeper heeft doorgegeven.
2. De ID van de onderbroken run die ze voortzetten, na een compactie of in een nieuwe sessie.
3. De `sid` die de OMA-hook meldt voor de workflow van deze chat, bijvoorbeeld `2026-12-24_24b1HUqEpKUFGmAb`.
4. Zonder hook een nieuwe ID in de vorm `YYYYMMDD-HHmmss`, bijvoorbeeld `20260324-143052`.

Heeft een ander doel al een plan of notities onder de `sid` of de nieuwe ID, zoals na een tweede `/work` in dezelfde chat, dan voegt de run `-2` toe, daarna `-3`.

De sessie-ID wordt gebruikt voor:

- Het benoemen van memorybestanden (`session-work-{sessionId}.md`, `task-board-{sessionId}.md`)
- Het volgen van agentprocessen via PID-bestanden in de tijdelijke map van het OS (`$TMPDIR` op macOS, meestal `/tmp` op Linux, `%TEMP%` op Windows): `subagent-{session-id}-{agent-id}.pid`
- Het koppelen van logbestanden in dezelfde map: `subagent-{session-id}-{agent-id}.log`
- Het groeperen van resultaten in `.agents/results/parallel-{timestamp}/`

De sessie-ID wordt in stap 1 van `/work` bepaald en aan alle gestarte agenten doorgegeven. Zo kunnen alle agenten, logs en PID's van één run worden teruggevoerd naar die run.

---

## Workspace-toewijzing per domein

Elke agent wordt gestart in een geïsoleerde workspace om bestandsconflicten te voorkomen. De toewijzing volgt deze regels:

### Standaardmap

Zonder `-w` (of met `-w .`) gebruikt de CLI de eerste van deze mappen die bestaat:

- **frontend:** `apps/web`, `apps/frontend`, `apps/client`, `packages/web`, `packages/frontend`, `frontend`, `web`, `client`
- **backend:** `apps/api`, `apps/backend`, `apps/server`, `packages/api`, `packages/backend`, `backend`, `api`, `server`
- **mobile:** `apps/mobile`, `apps/app`, `packages/mobile`, `mobile`, `app`

Als niets matcht, draait de agent in de huidige directory (`.`).

### Expliciete override

Altijd beschikbaar:

```bash
oma agent spawn frontend "Build landing page" session-id -w ./packages/web-app
```

---

## Contract-first-regel

API-contracten zijn het synchronisatiemechanisme tussen agenten. De contract-first-regel betekent:

1. **Contracten worden gedefinieerd voordat de implementatie begint.** De `/plan`-workflow maakt API-contracten aan en slaat ze op in `.agents/results/api-contracts/` (of in `docs/plans/contracts/` voor duurzame specs).

2. **Elke agent ontvangt de relevante contracten als context.** Wanneer `/work` agenten start in stap 2, ontvangt elke agent de taakomschrijving, API-contracten en relevante context.

3. **Contracten definiëren de interfacegrens.** Een contract specificeert:
   - HTTP-methode en pad
   - Schema van de requestbody (met types)
   - Schema van de responsebody (met types)
   - Authenticatievereisten
   - Formaten van foutresponses

4. **Contractschendingen worden vóór het samenvoegen gevonden.** Stap 4 van `/work` gebruikt de geconfigureerde code-intelligenceprovider om te controleren of API-implementaties overeenkomen tussen agenten.

5. **QA controleert naleving van contracten.** De Alignment Review van de QA-agent (fase VERIFY in ultrawork) vergelijkt de implementatie systematisch met het plan, inclusief API-contracten.

Zonder contracten kan een backendagent `{ "user_id": 1 }` retourneren terwijl de frontend `{ "userId": 1 }` verwacht. De contract-first-regel voorkomt zulke integratiefouten.

---

## Merge-gates: 4 voorwaarden

Multi-agentwerk is pas klaar wanneer aan vier voorwaarden is voldaan:

### 1. Aangegeven controles slagen

Elk acceptatiecriterium heeft een passende controle en de controles uit het plan slagen. Een build wordt alleen meegenomen wanneer de projectgate dat vereist; het result contract legt de werkelijke argv en exitcode vast.

### 2. Tests slagen

De tests die het plan als controles noemt, slagen: bestaande die de wijziging kan breken en nieuwe voor nieuw gedrag. `/work` voert uit zichzelf geen andere tests uit. De QA-agent beoordeelt de testdekking als onderdeel van de Code Quality Review.

### 3. Alleen geplande bestanden gewijzigd

Agenten wijzigen geen bestanden buiten hun toegewezen scope. De verificatiestap controleert dat alleen bestanden die bij de taak horen zijn veranderd. Zo worden onbedoelde neveneffecten in gedeelde code voorkomen.

### 4. QA-review is schoon

Er blijven geen CRITICAL- of HIGH-bevindingen over uit de QA-review. MEDIUM- en LOW-bevindingen mogen voor toekomstige sprints worden gedocumenteerd, maar blockers moeten worden opgelost.

In de ultrawork-workflow worden deze voorwaarden expliciete fasegates (PLAN_GATE, IMPL_GATE, VERIFY_GATE, REFINE_GATE, SHIP_GATE) met checkboxcriteria die allemaal moeten slagen voordat je doorgaat.

---

## Spawnvoorbeelden

### Eén agent starten

```bash
# Spawn backend agent; the vendor comes from the resolution order above
oma agent spawn backend "Implement /api/users CRUD endpoint per API contract" 20260324-143000

# Spawn frontend agent with Claude, explicit workspace
oma agent spawn frontend "Build user dashboard with React" 20260324-143000 --vendor claude -w ./apps/web

# Spawn from a prompt file
oma agent spawn backend ./prompts/auth-api.md 20260324-143000 -w ./api
```

## Anti-patronen om te vermijden

### 1. Het plan klakkeloos goedkeuren

`/work` kan inline een plan maken via `/plan` wanneer er geen bruikbaar planbestand is. Dat inline plan krijg je te zien voordat een agent start, waarna de fan-out het plan volgt. Voor grote multi-domeinprojecten kun je `/plan` vooraf draaien om een duurzame tracker in `docs/plans/work/` te maken en de decompositie te verfijnen voordat agenten starten.

### 2. Overlappende workspaces

Twee agenten aan dezelfde workspacedirectory toewijzen. Dit veroorzaakt bestandsconflicten waarbij de wijzigingen van de ene agent die van de andere overschrijven. Gebruik altijd afzonderlijke workspaces.

### 3. API-contracten overslaan

Backend- en frontendagents starten zonder eerst contracten te definiëren. Ze maken dan incompatibele aannames over dataformaten, veldnamen en foutafhandeling.

### 4. QA-bevindingen negeren

QA-review als optioneel behandelen. CRITICAL- en HIGH-bevindingen wijzen op problemen die productie kunnen raken. De workflow blijft loopen totdat er geen blockers meer zijn.

### 5. Handmatige bestandscoördinatie

Agentresultaten handmatig proberen samen te voegen in plaats van de integratie door de verificatie- en QA-pipeline te laten controleren. Die pipeline voert integratiecontroles uit naast een handmatige review.

### 6. Te veel parallelliseren

Taken van tier 2 starten voordat taken van tier 1 klaar zijn. Prioriteitstiers bestaan omdat taken in latere tiers vaak afhankelijk zijn van de resultaten van eerdere tiers. De workflows handhaven automatisch de volgorde per tier.

### 7. Verificatie overslaan

`agent spawn` rechtstreeks gebruiken zonder daarna het result contract vast te leggen. Voer de vastgelegde controles voor de taak uit en sluit af met een gestructureerde claim; zie [Agentresultaten en hervatten](./agent-results-and-resume.md). De verificatiestap van de workflow vangt daarna mislukte controles en scope-afwijkingen op voordat resultaten opnieuw worden gebruikt.

---

## Cross-domeinintegratie valideren

Nadat alle agenten hun individuele taken hebben afgerond, moet de cross-domeinintegratie worden gevalideerd:

1. **Afstemming van API-contracten:** De geconfigureerde code-intelligenceprovider controleert of backendimplementaties overeenkomen met de contracten die frontend en mobile gebruiken.

2. **Typeconsistentie:** TypeScript-types, Python-dataclasses en Dart-modellen die tussen domeinen worden gedeeld, gebruiken consistente veldnamen en types.

3. **Authenticatiestroom:** Als de backend JWT-auth implementeert, moet de frontend tokens correct meesturen in headers en moet de mobileapp ze correct opslaan en vernieuwen.

4. **Foutafhandeling:** Alle API-consumers handelen de gedocumenteerde foutresponses af. Als de backend `{ "error": "unauthorized", "code": 401 }` teruggeeft, moeten alle clients dit formaat afhandelen.

5. **Afstemming met databaseschema:** Als de databaseagent migraties maakt, moeten de backend-ORM-modellen exact overeenkomen met het schema.

De Alignment Review van de QA-agent (fase VERIFY in ultrawork en stap 6 in work) voert deze cross-domeinvalidatie systematisch uit.

---

## Wanneer is het klaar?

Een multi-agentproject is klaar wanneer:

- Alle agenten in alle prioriteitstiers succesvol zijn afgerond.
- Elke voltooide taak de verplichte controles en `oma verify agent` heeft doorstaan.
- De QA-review nul CRITICAL- en nul HIGH-bevindingen meldt.
- De afstemming van cross-domein-API-contracten is bevestigd.
- Na werk in aparte worktrees de controles van het plan ook op het samengevoegde resultaat slagen.
- Het eindrapport in memory is geschreven en aan de gebruiker is gepresenteerd.

---

## Volgende stappen

- Resultaten controleren of hervatten: [Resultaten en hervatten](./agent-results-and-resume.md)
- Er ging iets mis: [Probleemoplossing](./troubleshooting.md)
- Vendors en modellen per agent vastzetten: [Modellen per agent](./per-agent-models.md)
- Termen zoals [plan](../getting-started/glossary.md#plan) en [persistente workflow](../getting-started/glossary.md#persistent-workflow): [Woordenlijst](../getting-started/glossary.md)
