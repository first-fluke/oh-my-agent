---
title: "Gids: Agentresultaten en hervatten"
sidebar_label: Resultaten en hervatten
description: Leg agentwerk vast met verifieerbare claims, begrijp automatische hercontroles, herstel gewijzigde geleverde bestanden en hervat onvolledige sessies.
---

# Agentresultaten en hervatten

OMA behandelt een agentresultaat als een bewijsrecord, niet alleen als een exitcode van een proces. Een run-record bewaart de taak- en sessie-ID's, werkboom-hashes, controlebewijzen, gewijzigde bestanden, open punten (`unresolved`), notities (`notes`) en hashes van geleverde bestanden.

Gebruik deze levenscyclus rechtstreeks voor native agents. Workflows en `oma agent spawn` maken dezelfde records aan en laten de afronding over aan het bovenliggende proces. Zie voor definities [Run-record en claim](../getting-started/glossary.md#run-record-and-claim), [Hercontrole](../getting-started/glossary.md#recheck) en [Plan](../getting-started/glossary.md#plan) in de woordenlijst.

## Wanneer een taak niet wordt geaccepteerd {#when-a-task-is-not-accepted}

Voer eerst `oma agent resume SESSION_ID --dry-run` uit. Dit voert niets uit, wijzigt niets en geeft een status en reden voor elke taak van de sessie. Daaraan ziet u wat u hierna moet doen:

| Status en reden | Betekenis | Volgende stap |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Een controle is niet uitgevoerd, een bestand of afhankelijkheid is daarna gewijzigd, of de controle is alleen in de sessie van een agent mislukt | Voer `oma agent resume SESSION_ID --no-agents` uit. OMA voert de controles uit en de claim blijft geldig als ze slagen |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Een andere taak is niet af en heeft een bestand gewijzigd dat deze taak leverde | Voer `oma agent resume SESSION_ID` uit. Er start eerst een agent voor die taak. Deze taak geldt weer zodra de nieuwe claim het bestand noemt |
| `ready`, `due: "agent"` | Het werk is niet af: een controle faalt, `unresolved` noemt een open punt of de agent eindigde met een fout | Los het zelf op of voer `oma agent resume SESSION_ID` uit om een agent te starten |
| `ready` or `blocked`, `... If something else than the files is the reason, ...` | Een controle is mislukt en er is sindsdien niets gewijzigd. Het werk kan fout zijn, maar de oorzaak kan ook een sandbox, een oude aanmelding of een onbereikbare dienst zijn | Als het niet aan het werk ligt, los de oorzaak op en [voer de controle opnieuw uit](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | Het werk is niet af en OMA mag geen agent starten omdat het beleid `manual` (standaard) is. De rest van de reden noemt de oorzaak | Los het zelf op of begin een nieuwe run |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | De controles slagen, maar een geleverd bestand is gewijzigd en geen latere claim noemt het in deze staat | [Herstel het bestand of claim de nieuwe inhoud](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | De controles slagen, maar de claim mist een vereiste beslissing, een veld of een geleverd bestand | Begin één nieuwe run met een gecorrigeerde claim |
| `blocked`, `A dependency is blocked, failed or still running` | Deze taak wacht op een andere taak | Rond eerst die taak af |
| `blocked`, `TASK has to be settled first, because ...` | Die taak heeft een bestand gewijzigd dat deze taak leverde. Die taak is niet af en OMA mag er geen agent voor starten | [Rond eerst die taak af](#files-that-several-tasks-write). Herstel het bestand alleen als niemand ermee verdergaat |
| `blocked`, `Attempt limit reached` | De pogingen van het plan zijn op, dus een nieuwe run is niet mogelijk | Los het zelf op |
| `running`, maar niemand werkt eraan | Niemand heeft een native run afgerond | Rond die af met een claim met `partial` of `failed` |

**Om het zelf op te lossen**, wijzigt u de bestanden en voert u `oma agent resume SESSION_ID --no-agents` uit. OMA voert de controle opnieuw uit omdat een bestand is gewijzigd, en de oude claim blijft geldig als die slaagt. Dit vergt geen nieuwe claim, geen nieuwe run en geen poging, en werkt ook met `retry_policy: "manual"`.

**Voer een mislukte controle opnieuw uit** wanneer de bestanden kloppen en iets anders de oorzaak was, zoals een sandbox zonder netwerk of een onbereikbare dienst. Los dat op en voer vervolgens `oma agent resume SESSION_ID --no-agents --rerun-failed` uit. Ook dit vereist geen nieuwe claim, geen nieuwe run en geen poging.

**Begin een nieuwe run** wanneer geen van beide helpt. Een afgeronde run behoudt zijn claim. U hebt dus een nieuwe run nodig wanneer een open punt is opgelost of slechts een opmerking was (zet die dit keer in `notes`), of wanneer een vereiste beslissing ontbreekt.

Alleen een sessie met een plan kan worden hervat. Zonder plan staat de reden onder `unresolved` in de uitvoer van `finish`.

## Levenscyclus in één oogopslag

| Stap | Commando | Legt vast | Bewaren |
| --- | --- | --- | --- |
| 1. Contract | Bewerk `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` en `required_checks` van de taak | Sessie-ID, taak-ID |
| 2. Starten | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Run-record met status `running` | `runId`, `claimPath` |
| 3. Context (optioneel) | `oma agent context AGENT --difficulty Medium` | Niets | Promptcontext |
| 4. Verifiëren | `oma agent verify RUN_ID --required` | Eén bewijs per controle (JSON op stdout, controle-uitvoer op stderr) | Exitcode |
| 5. Claim | Schrijf JSON op `claimPath` | Claimbestand | Niets |
| 6. Afronden | `oma agent finish RUN_ID CLAIM_PATH` | De claim, daarna de ontbrekende of verouderde controles die OMA uitvoert, en daarna de eindstatus | `status` |
| 7. Herstellen | `oma agent resume SESSION_ID --dry-run`, `--no-agents` of zonder beide | Niets bij `--dry-run`; anders een voortgangsrapport en de beslissingen | Status per taak |

`oma agent spawn` voert stap 2 en 6 voor u uit: het bovenliggende proces start de run en rondt die af zodra het kindproces eindigt, inclusief eventuele hercontrole.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

Een claim kan ook rechtstreeks `partial`, `blocked` of `failed` melden. `finish` waardeert een claim nooit op, en een exitcode ongelijk aan 0 maakt elke run `failed`. Met `--no-recheck` eindigt een run zonder enig bewijs als `partial`. Een run met bewijzen eindigt als `failed` wanneer een vastgezette controle ontbreekt, is mislukt of ouder is dan een wijziging van de invoer. Een wijziging buiten de gedeclareerde `inputs` laat de run op `completed` met de melding `Nobody has checked this`.

## Een native run starten {#start-a-native-run}

Definieer eerst de taak, `acceptance_criteria` en `required_checks` in `.agents/results/plan-SESSION_ID.json`:

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Vervang taak, criterium en controle door het echte acceptatiecontract van het project. Het optionele veld `inputs` beperkt hashing tot gedeclareerde project-relatieve bestanden of mappen. Vermeld alles wat de controles lezen, ook tests, configuratie en afhankelijkheidsbestanden. Laat `inputs` bij twijfel weg; dan telt de hele werkboom mee. Wat Git negeert binnen een gedeclareerde map telt niet mee (zoals `__pycache__`), tenzij Git alles in die map negeert. Declareer een genegeerd bestand of een genegeerde map expliciet wanneer een controle ervan afhangt.

Start de run vanuit de projectroot:

```bash
oma agent begin docs docs demo-1 --workspace .
```

Het commando drukt JSON af met een gegenereerde UUID `runId` en `claimPath`:

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` maakt het run-record aan onder `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` en legt een momentopname van het taakcontract vast. Als een eerdere run al aan dezelfde taak heeft gewerkt, meldt `begin` op stderr wat die run nog open liet.

## Context laden en taak uitvoeren

Laad door de graaf geselecteerde referenties voordat u bewerkt:

```bash
oma agent context docs --difficulty Medium
```

De moeilijkheidsgraad moet `Simple`, `Medium` of `Complex` zijn. Als er geen graafcontext bestaat, herstel dan de taakdefinitie of ga verder via het gedocumenteerde native zoekpad van het project; verzin geen bewijs.

Voer de taak uit in de werkruimte die door `begin` is vastgelegd. Houd het sessieplan ongewijzigd terwijl de run actief is. Als de acceptatiecriteria of verplichte controles veranderen, werk dan het plan bij onder een nieuwe sessie-ID en start een nieuwe run.

## Verificatie vastleggen

Voer elke controle uit die aan het acceptatiecontract is vastgezet:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` drukt alleen JSON af op stdout: een array van bewijzen voor `--required` en `--affected`, en één enkel bewijs voor `-- <command>`. Wat de controles afdrukken gaat naar stderr, zodat `oma agent verify RUN_ID --required | jq` werkt.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place` noemt de agent in wiens sessie de controle draaide, met de kenmerken van zijn sandbox, bijvoorbeeld `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. Het bewijs van een controle die u in uw eigen terminal uitvoert heeft geen `place`.

U kunt ook elk afzonderlijk commando vastleggen:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Het telt alleen mee voor een criterium als het commando en de map overeenkomen met een vastgezette controle. Een ander commando dat op de huidige bestanden faalt, laat OMA de claim weigeren, zelfs als elke vastgezette controle is geslaagd.

Gebruik `--affected PATH...` alleen wanneer de graaf een volledige testselectie voor die paden heeft. Controles draaien serieel per run. Een exitcode ongelijk aan 0 is een mislukte controle. Wanneer een bestand tijdens of na een controle verandert, voert OMA de controle opnieuw uit voordat het de claim accepteert.

## De claim schrijven en afronden

Declareer voor taken die een architectuur-, API- of migratiebeslissing nemen waarvan later werk afhangt vóór verzending `required_decisions` in de taak:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Laat dit veld weg wanneer een taak een bestaande beslissing volgt. Bekijk voorgestelde onderwerpen met `oma state decisions list --agent db-engineer --json`.

Schrijf het claimbestand:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` is `completed`, `partial`, `blocked` of `failed`.
- `changedFiles` noemt elk bestand dat u hebt gewijzigd, verplaatst of verwijderd. OMA noteert de hashes, zodat het later weet welke run instaat voor [een bestand dat meerdere taken schrijven](#files-that-several-tasks-write).
- `unresolved` noemt wat de taak nog mist, zoals een niet-vervuld criterium of twijfel over uw eigen werk. Elke vermelding in `unresolved` blokkeert de claim; meld dan `partial`.
- `notes` noemt wat iemand verder moet weten, zoals een niet-gerelateerde fout op `main` of een wijziging die u niet hebt gemaakt. Notities blokkeren niets; `finish`, `resume` en `spawn` tonen ze.
- Als een verplichte controle niet kon draaien, of alleen mislukte door de plek waar u werkt (geen netwerk, een ontbrekend hulpmiddel, geen aanmelding), meld dan `completed` en zet dit in `notes`. OMA voert de controle zelf uit. Als `finish` in dezelfde sandbox draait, mislukt de controle daar ook en eindigt de run voorlopig als `failed`. De volgende beslissing [op een andere plek](#run-a-failed-check-again---rerun-failed) voert haar nog een keer uit. Een controle die mislukt door het werk is geen dergelijk geval.
- `artifacts` noemt reguliere bestanden met hun pad vanaf de projectroot. `finish` bewaart een kopie van elk geleverd bestand tot 10 MB naast de run-records.
- Gebruik `verificationSkipped` alleen voor een niet-uitvoerbare review; het overschrijft nooit een mislukte controle.

Neem inhoudelijke beslissingen op in de optionele array `decisions`:

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

Een ontbrekende vereiste beslissing houdt het resultaat op `partial`, zelfs wanneer controles slagen. Beslissingen uit een andere taak of poging tellen niet mee.

Rond een native run af na het schrijven van de claim:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

U kunt `claimPath` van `begin` gebruiken of een andere bestandsnaam die tijdens de run is geschreven. `finish` weigert twee soorten bestanden en laat de run open:

- een bestand dat vóór het begin van de run is geschreven, en
- het `claimPath` van een andere run.

`finish` legt eerst de claim vast en voert daarna ontbrekende of verouderde vastgezette controles uit. Als een tijdslimiet `finish` onderbreekt, blijft de claim vastgelegd en gaat het volgende `oma agent resume` daar verder. Terwijl OMA deze controles uitvoert, meldt `oma agent status` `running`. Wanneer een andere run in dezelfde map aan het werk is, laat `finish` wijzigingen buiten `inputs` over aan het volgende `resume`. Een run kan dan als `completed` eindigen terwijl `resume` toch `ready` meldt.

`finish` drukt het run-record af met `checksRun`, het aantal controles dat OMA zelf heeft uitgevoerd, en `changed`, de bestanden die zijn gewijzigd sinds de controles van de claim. Het bewijs van zo'n controle bevat `"recheck": true`. `recheck` in het record vermeldt wanneer OMA de claim accepteerde, wat openstond en welke bestanden waren gewijzigd:

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` eindigt alleen met `0` wanneer de run eindigt op `completed`.

`finish` weigert een beheerde run af te ronden die door `oma agent spawn` is gestart; het bovenliggende proces is daar eigenaar van.

## Gedrag bij spawn en native runs

`oma agent spawn` maakt een run aan, injecteert de run-identiteit en claiminstructies in de kindprompt, vangt de exitcode van het kind op en voert bij afloop ontbrekende of verouderde vastgezette controles uit. Een alleen-lezen kind eindigt zijn laatste bericht met één regel `OMA_RESULT_JSON: {...}`; het bovenliggende proces slaat die op en bewaart de rest als rapport in `.agents/results/`. Wanneer een gespawnde agent faalt, staat het einde van zijn uitvoer in `RUN_ID.output.txt` naast het run-record.

Leesbare rapporten in `.agents/results/` en notities in `.agents/state/memories/` helpen mensen de voortgang te volgen. Het run-record in `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` is het bewijs dat wordt gebruikt voor hergebruik en hervatten. Zie voor een zelf gestarte Codex-sessie [Codex-rechten](./codex-permissions.md) zodat agents onder `.agents/` kunnen schrijven.

## Een sessie inspecteren en hervatten

Inspecteer eerst wat OMA zou doen zonder iets uit te voeren:

```bash
oma agent resume demo-1 --dry-run
```

Elke taak wordt ingedeeld als `reused`, `ready`, `running` of `blocked`. Nadat er iets is uitgevoerd, antwoordt `resume` ook `completed` (zojuist geaccepteerd) en `failed` (ook de nieuwe agent bracht geen geldig bewijs). Voor een `ready`-taak geeft `due` aan of deze wacht op `recheck` of `agent`:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Belangrijke regels tijdens `resume`:

- **Hercontroles vereisen geen `retry_policy: "safe"` en verbruiken geen poging.** Een controle die door meerdere taken wordt gedeeld, draait eenmaal per bestandsstatus.
- **Wat een hercontrole triggert:** een vastgezette controle is nog niet uitgevoerd, is alleen op een andere plek mislukt, een gedeclareerde invoer is gewijzigd, een ander bestand in de werkboom is gewijzigd, of een bovenliggende taak heeft een nieuw agentresultaat. Een bovenliggende taak die haar eigen hercontrole heeft doorstaan, telt als actueel. Bestanden die OMA zelf schrijft tellen niet mee, evenmin als bestanden die controles bij elke run opnieuw schrijven, zoals een rapport.
- **Laatste controleronde:** nadat de laatste agent klaar is, voert OMA nog één hercontroleronde uit voor taken waarvan bestanden zijn gewijzigd en inspecteert daarna nog eenmaal zonder controles uit te voeren. Alleen een taak die nog steeds faalt, waarvan bestanden blijven veranderen of waarvan een geleverd bestand is gewijzigd zonder latere claim die het noemt, wordt `blocked`.
- **Bestanden die meerdere taken schrijven:** een geleverd bestand, zoals een changelog, telt niet als gewijzigd wanneer een latere geaccepteerde claim het in de huidige staat noemt. Als een onafgemaakte taak het gewijzigd heeft achtergelaten, gaat die taak eerst. Zie [hieronder](#files-that-several-tasks-write).
- **Automatische herhaling door een agent** vereist `retry_policy: "safe"`, een herhaalbare prompt en agent en resterende pogingen. Het standaardbeleid is `manual`. `max_attempts` van het plan is standaard `3`, inclusief de oorspronkelijke poging; `--max-attempts` kan dit verlagen, niet verhogen.
- **Exitcode:** `resume` eindigt alleen met `0` wanneer elke taak is geaccepteerd. `--dry-run` eindigt altijd met `0`.

### Hercontroleren zonder agents te starten (`--no-agents`)

Om 's ochtends te controleren of het werk van de nacht nog geldig is, voert u uit:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` voert elke verschuldigde hercontrole uit en beslist over elke taak, ook als de tijdslimiet van de sessie is verstreken, zonder een agent te starten:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

Om ook `ready`-taken (`due: "agent"`) in volgorde van afhankelijkheden uit te voeren:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA schrijft een voortgangsrapport naar `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` en houdt een sessie-lease vast zodat twee coördinatoren niet tegelijk dezelfde sessie kunnen hervatten. `resume` start een nieuwe poging; het herstelt geen onderbroken modelgesprek. Rond een onderbroken native run vóór het hervatten af met een claim die `partial` of `failed` meldt.

### Een mislukte controle opnieuw uitvoeren (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Een controle kan mislukken hoewel de bestanden kloppen: de sandbox van een agent heeft geen netwerk, een hulpmiddel ontbreekt, een aanmelding is te oud of een dienst was onbereikbaar. Dan helpt geen enkele bestandswijziging.

Het meest voorkomende geval lost OMA zelf op. Een controle die in de sessie van een agent is mislukt, draait nog een keer wanneer iemand op een andere plek beslist: bijvoorbeeld wanneer u `resume` in uw eigen terminal uitvoert, of wanneer het bovenliggende proces van een gestarte agent de run afrondt.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

Op dezelfde plek draait de controle niet opnieuw. Een fout buiten elke agent is overal het laatste woord, net als een fout die door een oudere versie is vastgelegd. Zo faalt een controle die echt onjuist is op elke plek hoogstens één keer, en telt een geslaagde controle overal.

In alle andere gevallen lost u de oorzaak op en vraagt u de controle opnieuw aan:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA voert dan de mislukte controles van elke claim opnieuw uit, ongeacht waar ze zijn mislukt. De claim blijft geldig als ze slagen, en het verslag vermeldt dat iemand erom heeft gevraagd. Voeg `--dry-run` toe om eerst te zien om welke controles het gaat. Deze optie gaat niet samen met `--no-recheck`.

De naam van de plek komt uit de omgeving van het commando. Deze variabelen geven een sandbox aan:

| Agent | Variabelen |
| --- | --- |
| Codex | `CODEX_SANDBOX` (alleen op macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Zonder zo'n variabele zijn de binnen- en buitenkant van een sandbox voor OMA één en dezelfde plek. Gebruik daar `--rerun-failed`. OMA accepteert een claim nooit vanwege zijn plek.

### Automatische hercontroles overslaan (`--no-recheck`)

Hercontroles draaien met de rechten van wie `finish`, `resume` of `spawn` uitvoert, op code die een agent heeft geschreven. Het bovenliggende proces van `oma agent spawn` voert ze uit buiten de sandbox van de agent; wanneer een native agent zelf `finish` aanroept, draaien ze in zijn sandbox. Zet alleen controles vast die veilig herhaalbaar zijn.

Geef `--no-recheck` mee aan `finish`, `resume` of `spawn` wanneer u niet wilt dat OMA controles automatisch uitvoert:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Met `--no-recheck` bepalen alleen de gedeclareerde `inputs` of het bewijs geldt, en de reden noemt eventuele bestanden buiten `inputs` die niemand heeft gecontroleerd:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## Een gewijzigd geleverd bestand herstellen {#restore-a-changed-delivered-file}

Wanneer een geleverd bestand (`artifacts`) afwijkt van wat was geclaimd, voert OMA eerst de controles uit die ontbreken of ouder zijn dan een wijziging. Als er één faalt, is het werk niet af en moet een agent of een persoon opnieuw aan de slag. Als ze allemaal slagen, markeert `resume` de taak als `blocked` met `WORKFLOW_EVIDENCE_FAILURE` en noemt het bestand en beide SHA-256-hashes. Er wordt geen agent gestart voor zo'n taak, zelfs niet met `retry_policy: "safe"`, zodat niemand overschrijft wat een persoon net heeft gewijzigd. Zolang er nog een controle openstaat, meldt `--dry-run` `ready` (`due: "recheck"`) en noemt de reden het bestand ook.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

Inspecteer eerst wat er is gewijzigd zonder iets te schrijven. De reden bevat het commando:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` drukt JSON af op stdout en een Git-diff op stderr:

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

Daarna hebt u twee uitwegen:

1. **De geclaimde inhoud was juist:** herstel het bestand byte voor byte vanuit de bij `finish` bewaarde kopie:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Of herstel alleen specifieke bestanden:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA bewaart een kopie van wat het heeft vervangen en drukt het pad af in `replaced`. Na herstel geldt de claim weer (`reused`). Als een andere geaccepteerde claim de huidige inhoud nodig heeft, laat `restore` het bestand met rust en eindigt met `1` tenzij u het expliciet noemt. OMA heeft geen kopie van bestanden boven 10 MB, van claims uit een oudere release of nadat `oma memory gc` ze heeft verwijderd; `restore` meldt dat en eindigt met `1`.
2. **De nieuwe inhoud is juist:** laat product en plan zoals ze zijn en claim het nieuwe bestand in een nieuwe run (`begin` / `spawn` met `verify --required`, en het bestand in `artifacts`, of in `changedFiles` wanneer het weg is). Deze run mag het bestand opnieuw schrijven. Hij eindigt als `failed` als hij iets anders wijzigt dat de controles dekken, en als `partial` als de claim het bestand weglaat. Hij telt als poging en OMA weigert een volgende run van dit type totdat opnieuw een claim van de taak is geaccepteerd.

### Bestanden die meerdere taken schrijven {#files-that-several-tasks-write}

Vaak is een latere taak de oorzaak van de wijziging, bijvoorbeeld wanneer drie taken achter elkaar elk een regel toevoegen aan `CHANGELOG.md`. Een geleverd bestand telt niet als gewijzigd wanneer OMA een latere claim heeft geaccepteerd die het in zijn huidige staat noemt, in `artifacts` of in `changedFiles`. Hetzelfde geldt wanneer die taak het bestand heeft verplaatst of verwijderd. De eerdere taak blijft geaccepteerd en de reden noemt de run die voor het bestand instaat:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Verdwenen regels beslissen niets. Bekijk ze echter wel wanneer de reden er noemt: de latere taak heeft mogelijk werk van de eerdere overschreven, en een controle merkt dat niet altijd op.

Als iemand het bestand wijzigt na de laatste van deze claims, worden al deze taken `blocked` en één beslissing lost ze allemaal op. Elke reden noemt de run met de laatste geaccepteerde versie. Herstel die versie of claim de nieuwe in een nieuwe run van een van deze taken.

De laatste van deze taken kan ook onafgemaakt zijn: de agent heeft een regel aan `CHANGELOG.md` toegevoegd en daarna eindigde de run als `partial` of viel de computer uit. Niemand staat in voor het bestand zoals het nu is, en alleen de volgende claim van die taak kan dat. Daarom laat `resume` die taak eerst gaan, zelfs vóór de taken waarop ze voortbouwt, zolang hun controles slagen. Die wachten als `ready` (`due: "recheck"`) en hun reden noemt de taak die eerst gaat.

De prompt van de nieuwe agent noemt de bestanden die de laatste run gewijzigd heeft achtergelaten, en `oma agent begin` drukt hetzelfde af op stderr. De nieuwe claim moet deze bestanden noemen, tenzij de agent de geclaimde inhoud terugbrengt. Doet hij geen van beide, dan eindigen de eerdere taken als `blocked`. Ze worden ook `blocked` wanneer OMA geen agent mag starten voor de onafgemaakte taak, bijvoorbeeld omdat die `manual` is. Rond die taak dan af en ze gelden weer.

Een rapport in `.agents/results/` hoort alleen bij zijn eigen run, dus een wijziging daar vereist altijd een beslissing.

## Herstelvoorbeelden

| Situatie | Actie | Verwacht resultaat |
| --- | --- | --- |
| Een verplichte controle is niet uitgevoerd of invoer is gewijzigd | Voer `oma agent finish` of `oma agent resume SESSION_ID --no-agents` uit. | OMA voert de ontbrekende of verouderde controles uit. Als ze slagen, blijft de claim geldig zonder een agent te starten. |
| Een verplichte controle is mislukt | Vóór `finish`: herstel de bestanden en voer `oma agent verify RUN_ID --required` opnieuw uit. Na `finish`: herstel de bestanden en voer `oma agent resume SESSION_ID --no-agents` uit. | OMA voert de controle opnieuw uit omdat een bestand is gewijzigd. De claim blijft geldig als die slaagt, zonder nieuwe claim of nieuwe run. |
| Een controle is mislukt door een sandbox, een oude aanmelding of een onbereikbare dienst | Los dat op en voer vervolgens `oma agent resume SESSION_ID --no-agents --rerun-failed` uit. | OMA voert de mislukte controles opnieuw uit op dezelfde bestanden. De claim blijft geldig als ze slagen, zonder nieuwe claim of nieuwe run. |
| Een geleverd bestand is na de claim gewijzigd | Voer het `oma agent restore`-commando uit de reden eerst met `--dry-run` uit, of claim de nieuwe inhoud in een nieuwe run. | Herstellen maakt de claim weer `reused`; een nieuwe run claimt de nieuwe inhoud. |
| Het proces stopte voordat een claim werd geschreven | Native run: rond af met een claim met `partial` of `failed`. Gespawnde run: niets te doen, `resume` ziet dat het proces weg is. Voer daarna `oma agent resume SESSION_ID --dry-run` uit. | Een `safe`-taak is `ready` (`due: "agent"`); een `manual`-taak is `blocked`. |
| Een afhankelijkheid heeft een nieuw agentresultaat | Voer `oma agent resume SESSION_ID --no-agents` (of zonder `--no-agents`) uit. | Afhankelijke taken worden eerst opnieuw gecontroleerd; een agent start alleen als een controle faalt. |
| Het plancontract is gewijzigd | Start een nieuwe sessie en run zodra het plan stabiel is. | De nieuwe run legt het nieuwe contract vast; oud bewijs wordt niet hergebruikt. |
| Een taak vereist een beslissing | Leg die vast als `blocked` of vermeld het open punt in `unresolved`. | Een `manual`-taak blijft `blocked`. Voor een `safe`-taak start `oma agent resume` een agent, dus beslis eerst of gebruik `--no-agents`. |

## Volgende stappen

- Foutmeldingen van `begin`, `verify`, `finish`, `restore` en `resume`: [Probleemoplossing](./troubleshooting.md#find-your-error)
- Parsefouten, ontbrekende vendor-tools, schema's en verouderde evaluatiegegevens: [Probleemoplossing](./troubleshooting.md)
- Plannen met taakcontracten definiëren: [Multi-agentprojecten](./multi-agent-project.md)
