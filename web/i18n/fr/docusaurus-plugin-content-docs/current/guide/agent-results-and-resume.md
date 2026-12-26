---
title: "Guide : Résultats d'agent et reprise"
sidebar_label: Résultats et reprise
description: Consignez le travail des agents avec des déclarations vérifiables, comprenez les revérifications automatiques, restaurez des fichiers livrés modifiés et reprenez les sessions incomplètes.
---

# Résultats d'agent et reprise

OMA traite le résultat d'un agent comme un enregistrement de preuves, et non comme un simple code de sortie de processus. Un enregistrement d'exécution conserve les identifiants de tâche et de session, les empreintes de l'arbre de travail, les reçus de vérification, les fichiers modifiés, les points ouverts (`unresolved`), les notes (`notes`) et les empreintes des fichiers livrés.

Utilisez ce cycle de vie directement pour les agents natifs. Les workflows et `oma agent spawn` créent les mêmes enregistrements et laissent l'étape finale au processus parent. Pour les définitions, consultez [Enregistrement d'exécution et déclaration](../getting-started/glossary.md#run-record-and-claim), [Revérification](../getting-started/glossary.md#recheck) et [Plan](../getting-started/glossary.md#plan) dans le glossaire.

## Lorsqu'une tâche n'est pas acceptée {#when-a-task-is-not-accepted}

Commencez par exécuter `oma agent resume SESSION_ID --dry-run`. La commande n'exécute rien, ne modifie rien et affiche un statut ainsi qu'une raison pour chaque tâche de la session. Ils indiquent la suite à donner :

| Statut et raison | Signification | Étape suivante |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Une vérification n'a pas été exécutée, un fichier ou une dépendance a changé depuis, ou elle n'a échoué que dans la session d'un agent | Exécutez `oma agent resume SESSION_ID --no-agents`. OMA lance les vérifications et la déclaration reste valable si elles réussissent |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Une autre tâche n'est pas terminée et a modifié un fichier livré par celle-ci | Exécutez `oma agent resume SESSION_ID`. Un agent démarre d'abord pour cette tâche. Celle-ci redevient valable dès que la nouvelle déclaration nomme le fichier |
| `ready`, `due: "agent"` | Le travail n'est pas terminé : une vérification échoue, `unresolved` mentionne un point ouvert ou l'agent s'est terminé en erreur | Corrigez vous-même ou exécutez `oma agent resume SESSION_ID` pour démarrer un agent |
| `ready` or `blocked`, `... If something else than the files is the reason, ...` | Une vérification a échoué et rien n'a changé depuis. Le travail peut être erroné, mais la cause peut aussi être un bac à sable, une ancienne connexion ou un service indisponible | Si ce n'est pas le travail, réglez la cause et [relancez la vérification](#run-a-failed-check-again---rerun-failed) : `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | Le travail n'est pas terminé et OMA ne peut pas démarrer d'agent car la politique est `manual` (par défaut). Le reste de la raison indique la cause | Corrigez vous-même ou lancez une nouvelle exécution |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | Les vérifications réussissent, mais un fichier livré a changé et aucune déclaration ultérieure ne le mentionne dans son état actuel | [Restaurez le fichier ou déclarez son nouveau contenu](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | Les vérifications réussissent, mais il manque à la déclaration une décision requise, un champ ou un fichier livré | Lancez une nouvelle exécution avec une déclaration corrigée |
| `blocked`, `A dependency is blocked, failed or still running` | Cette tâche attend une autre tâche | Réglez d'abord cette tâche |
| `blocked`, `TASK has to be settled first, because ...` | Cette autre tâche a modifié un fichier livré par celle-ci. Elle n'est pas terminée et OMA ne peut pas démarrer d'agent pour elle | [Réglez d'abord cette tâche](#files-that-several-tasks-write). Ne restaurez le fichier que si personne ne la poursuit |
| `blocked`, `Attempt limit reached` | Les tentatives du plan sont épuisées ; aucune nouvelle exécution n'est possible | Corrigez vous-même |
| `running`, mais personne ne travaille dessus | Personne n'a terminé une exécution native | Terminez-la avec une déclaration indiquant `partial` ou `failed` |

**Pour corriger vous-même**, modifiez les fichiers puis exécutez `oma agent resume SESSION_ID --no-agents`. OMA relance la vérification parce qu'un fichier a changé, et l'ancienne déclaration reste valable si elle réussit. Cela ne demande ni nouvelle déclaration, ni nouvelle exécution, ni tentative, et fonctionne aussi avec `retry_policy: "manual"`.

**Relancez une vérification échouée** lorsque les fichiers sont bons et que la cause était ailleurs, comme un bac à sable sans réseau ou un service indisponible. Réglez ce problème, puis exécutez `oma agent resume SESSION_ID --no-agents --rerun-failed`. Cela ne demande pas non plus de nouvelle déclaration, de nouvelle exécution ni de tentative supplémentaire.

**Lancez une nouvelle exécution** lorsqu'aucune de ces deux options ne suffit. Une exécution terminée conserve sa déclaration. Il faut donc une nouvelle exécution lorsqu'un point ouvert est réglé ou n'était qu'une remarque (placez-la dans `notes` cette fois), ou lorsqu'une décision requise manque.

Seule une session dotée d'un plan peut être reprise. Sans plan, la raison figure dans `unresolved` dans la sortie de `finish`.

## Vue d'ensemble du cycle de vie

| Étape | Commande | Enregistre | À conserver |
| --- | --- | --- | --- |
| 1. Contrat | Modifier `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` et `required_checks` de la tâche | ID de session, ID de tâche |
| 2. Démarrage | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Enregistrement d'exécution au statut `running` | `runId`, `claimPath` |
| 3. Contexte (optionnel) | `oma agent context AGENT --difficulty Medium` | Rien | Contexte de prompt |
| 4. Vérification | `oma agent verify RUN_ID --required` | Un reçu par vérification (JSON sur stdout, sortie des vérifications sur stderr) | Code de sortie |
| 5. Déclaration | Écrire le JSON dans `claimPath` | Fichier de déclaration | Rien |
| 6. Fin | `oma agent finish RUN_ID CLAIM_PATH` | La déclaration, puis les vérifications manquantes ou obsolètes exécutées par OMA, puis le statut final | `status` |
| 7. Reprise | `oma agent resume SESSION_ID --dry-run`, `--no-agents` ou sans option | Rien avec `--dry-run` ; sinon un rapport d'avancement et les décisions | Statut par tâche |

`oma agent spawn` effectue les étapes 2 et 6 pour vous : le processus parent démarre l'exécution et la finalise à la sortie de l'enfant, revérification comprise.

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

Une déclaration peut aussi indiquer directement `partial`, `blocked` ou `failed`. `finish` ne relève jamais le statut d'une déclaration, et un code de sortie non nul rend toute exécution `failed`. Avec `--no-recheck`, une exécution sans aucun reçu se termine en `partial`. Une exécution avec des reçus se termine en `failed` si une vérification épinglée manque, a échoué ou précède une modification des entrées. Une modification hors des `inputs` déclarés la laisse en `completed`, avec le message `Nobody has checked this`.

## Démarrer une exécution native {#start-a-native-run}

Définissez d'abord la tâche, ses `acceptance_criteria` et ses `required_checks` dans `.agents/results/plan-SESSION_ID.json` :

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

Remplacez la tâche, le critère et la vérification par le véritable contrat d'acceptation du projet. Le champ optionnel `inputs` restreint le hachage aux fichiers ou dossiers déclarés relativement au projet. Listez tout ce que lisent les vérifications, y compris les tests, la configuration et les fichiers de dépendances. En cas de doute, omettez `inputs` : tout l'arbre compte alors. Ce que Git ignore dans un dossier déclaré ne compte pas (comme `__pycache__`), sauf si Git ignore tout ce qu'il contient. Déclarez explicitement un fichier ou un dossier ignoré lorsqu'une vérification en dépend.

Depuis la racine du projet, démarrez l'exécution :

```bash
oma agent begin docs docs demo-1 --workspace .
```

La commande affiche un JSON contenant un UUID `runId` généré et `claimPath` :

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

`begin` crée l'enregistrement d'exécution sous `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` et fige un instantané du contrat de tâche. Si une exécution précédente a déjà travaillé sur la même tâche, `begin` indique sur stderr ce qu'elle a laissé à faire.

## Charger le contexte et exécuter la tâche

Chargez les références sélectionnées par le graphe avant d'éditer :

```bash
oma agent context docs --difficulty Medium
```

La difficulté doit être `Simple`, `Medium` ou `Complex`. S'il n'existe pas de contexte issu du graphe, corrigez la définition de tâche ou suivez le chemin de recherche natif documenté du projet ; ne fabriquez pas de reçu.

Exécutez la tâche dans l'espace de travail enregistré par `begin`. Gardez le plan de session inchangé pendant l'exécution. Si les critères d'acceptation ou les vérifications requises changent, mettez le plan à jour sous un nouvel ID de session et démarrez une nouvelle exécution.

## Enregistrer la vérification

Exécutez toutes les vérifications épinglées au contrat d'acceptation :

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` imprime uniquement du JSON sur stdout : un tableau de reçus pour `--required` et `--affected`, un seul reçu pour `-- <command>`. La sortie des vérifications va sur stderr, si bien que `oma agent verify RUN_ID --required | jq` fonctionne.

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

`place` indique l'agent dans la session duquel la vérification a tourné, avec les signes de son bac à sable, par exemple `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. Le reçu d'une vérification lancée dans votre propre terminal n'a pas de `place`.

Vous pouvez aussi enregistrer n'importe quelle commande unique :

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Elle ne compte pour un critère que si sa commande et son dossier correspondent à une vérification épinglée. Une autre commande qui échoue sur les fichiers actuels amène OMA à refuser la déclaration, même si toutes les vérifications épinglées ont réussi.

N'utilisez `--affected PATH...` que lorsque le graphe dispose d'une sélection complète de tests pour ces chemins. Les vérifications s'exécutent en série par exécution. Un code de sortie non nul correspond à une vérification échouée. Si un fichier change pendant ou après une vérification, OMA relance celle-ci avant d'accepter la déclaration.

## Écrire et finaliser la déclaration

Pour les tâches qui prennent une décision d'architecture, d'API ou de migration dont dépend la suite, déclarez `required_decisions` dans la tâche avant son lancement :

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Omettez ce champ lorsqu'une tâche suit une décision existante. Listez les sujets suggérés avec `oma state decisions list --agent db-engineer --json`.

Écrivez le fichier de déclaration :

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` vaut `completed`, `partial`, `blocked` ou `failed`.
- `changedFiles` liste chaque fichier modifié, déplacé ou supprimé. OMA note leurs empreintes afin de savoir ensuite quelle exécution répond d'[un fichier écrit par plusieurs tâches](#files-that-several-tasks-write).
- `unresolved` liste ce qui manque encore à la tâche, comme un critère non rempli ou un doute sur votre propre travail. Toute entrée dans `unresolved` bloque la déclaration : déclarez alors `partial`.
- `notes` liste ce qu'une personne doit savoir par ailleurs, comme un échec préexistant sur `main` ou une modification qui ne vient pas de vous. Les notes ne bloquent rien ; `finish`, `resume` et `spawn` les affichent.
- Si une vérification requise n'a pas pu s'exécuter, ou n'a échoué qu'à cause de l'endroit où vous travaillez (pas de réseau, outil manquant, pas de connexion), déclarez `completed` et indiquez-le dans `notes`. OMA exécute la vérification lui-même. Si `finish` tourne dans le même bac à sable, la vérification y échoue aussi et l'exécution se termine en `failed` pour l'instant. La décision suivante [à un autre endroit](#run-a-failed-check-again---rerun-failed) la relance une fois de plus. Une vérification qui échoue à cause du travail ne relève pas de ce cas.
- `artifacts` liste les fichiers réguliers par leur chemin depuis la racine du projet. `finish` conserve une copie de chaque fichier livré jusqu'à 10 Mo à côté des enregistrements d'exécution.
- N'utilisez `verificationSkipped` que pour une revue non exécutable ; cela n'annule jamais une vérification échouée.

Incluez les décisions importantes dans le tableau optionnel `decisions` :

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

Une décision requise manquante laisse le résultat à `partial` même si les vérifications réussissent. Les décisions d'une autre tâche ou d'une autre tentative ne comptent pas.

Finalisez une exécution native après avoir écrit la déclaration :

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Vous pouvez utiliser `claimPath` renvoyé par `begin` ou un autre nom de fichier écrit pendant l'exécution. `finish` refuse deux types de fichiers et laisse l'exécution ouverte :

- un fichier écrit avant le début de l'exécution, et
- le `claimPath` d'une autre exécution.

`finish` enregistre d'abord la déclaration, puis exécute les vérifications épinglées manquantes ou obsolètes. Si une limite de temps interrompt `finish`, la déclaration reste enregistrée et le prochain `oma agent resume` reprend à partir de là. Pendant qu'OMA exécute ces vérifications, `oma agent status` indique `running`. Lorsqu'une autre exécution travaille dans le même dossier, `finish` laisse les modifications hors `inputs` au prochain `resume`. Une exécution peut alors se terminer en `completed` tout en obtenant `ready` lors de `resume`.

`finish` affiche l'enregistrement d'exécution avec `checksRun`, le nombre de vérifications exécutées par OMA lui-même, et `changed`, les fichiers modifiés depuis les vérifications de la déclaration. Le reçu d'une telle vérification porte `"recheck": true`. Le bloc `recheck` indique quand OMA a accepté la déclaration, ce qui manquait et quels fichiers avaient changé :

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

`finish` retourne `0` uniquement lorsque l'exécution se termine en `completed`.

`finish` refuse de finaliser une exécution gérée lancée par `oma agent spawn` ; le processus parent en est propriétaire.

## Comportement en spawn et en exécution native

`oma agent spawn` crée une exécution, injecte l'identité d'exécution et les consignes de déclaration dans le prompt de l'enfant, capture le code de sortie de l'enfant et exécute les vérifications épinglées manquantes ou obsolètes à sa sortie. Un enfant en lecture seule termine son dernier message par une ligne `OMA_RESULT_JSON: {...}` ; le parent l'enregistre et sauvegarde le reste comme rapport dans `.agents/results/`. Lorsqu'un agent lancé échoue, la fin de sa sortie est enregistrée dans `RUN_ID.output.txt` à côté de l'enregistrement d'exécution.

Les rapports lisibles dans `.agents/results/` et les notes dans `.agents/state/memories/` aident à suivre l'avancement. L'enregistrement d'exécution dans `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` constitue la preuve utilisée pour la réutilisation et la reprise. Dans une session Codex que vous lancez vous-même, consultez [Permissions Codex](./codex-permissions.md) afin que les agents puissent écrire dans `.agents/`.

## Inspecter et reprendre une session

Inspectez d'abord ce que ferait OMA sans rien exécuter :

```bash
oma agent resume demo-1 --dry-run
```

Chaque tâche est classée en `reused`, `ready`, `running` ou `blocked`. Après avoir exécuté quelque chose, `resume` répond aussi `completed` (acceptée à l'instant) et `failed` (le nouvel agent n'a pas non plus produit de preuve valide). Pour une tâche `ready`, `due` indique si elle attend un `recheck` ou un `agent` :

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

Règles clés pendant `resume` :

- **Les revérifications n'exigent pas `retry_policy: "safe"` et ne consomment aucune tentative.** Une vérification partagée par plusieurs tâches ne s'exécute qu'une fois par état des fichiers.
- **Ce qui déclenche une revérification :** une vérification épinglée n'a pas été exécutée, elle n'a échoué qu'à un autre endroit, une entrée déclarée a changé, un autre fichier de l'arbre de travail a changé ou une tâche parente a un nouveau résultat d'agent. Un parent ayant réussi sa propre revérification compte comme à jour. Les fichiers écrits par OMA ne comptent pas, ni ceux que les vérifications réécrivent à chaque exécution, comme un rapport.
- **Dernier tour de vérification :** après la fin du dernier agent, OMA lance un tour supplémentaire de revérifications pour les tâches dont des fichiers ont changé, puis inspecte encore une fois sans lancer de vérification. Seule une tâche qui échoue encore, dont les fichiers continuent de changer ou dont un fichier livré a changé sans déclaration ultérieure le mentionnant devient `blocked`.
- **Fichiers écrits par plusieurs tâches :** un fichier livré, tel qu'un changelog, ne compte pas comme modifié lorsqu'une déclaration ultérieure acceptée le mentionne dans son état actuel. Si une tâche inachevée l'a laissé modifié, cette tâche passe d'abord. Voir [ci-dessous](#files-that-several-tasks-write).
- **La relance automatique d'agent** exige `retry_policy: "safe"`, un prompt et un agent rejouables ainsi que des tentatives restantes. La politique par défaut est `manual`. `max_attempts` du plan vaut `3` par défaut, tentative initiale incluse ; `--max-attempts` peut le réduire, mais pas l'augmenter.
- **Code de sortie :** `resume` retourne `0` uniquement lorsque chaque tâche est acceptée. `--dry-run` retourne toujours `0`.

### Revérifier sans démarrer d'agents (`--no-agents`)

Pour vérifier le matin si le travail de la nuit tient toujours, exécutez :

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` exécute toutes les revérifications attendues et tranche pour chaque tâche, même si le délai de la session est dépassé, sans démarrer aucun agent :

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

Pour exécuter également les tâches `ready` (`due: "agent"`) dans l'ordre des dépendances :

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA écrit un rapport d'avancement dans `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` et détient un bail de session pour éviter que deux coordinateurs reprennent la même session simultanément. `resume` lance une nouvelle tentative ; il ne restaure pas une conversation de modèle interrompue. Terminez une exécution native interrompue avec une déclaration `partial` ou `failed` avant de reprendre.

### Relancer une vérification échouée (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Une vérification peut échouer alors que les fichiers sont bons : le bac à sable d'un agent n'a pas de réseau, un outil manque, une connexion a expiré ou un service était indisponible. Dans ce cas, aucune modification de fichier n'aide.

OMA règle lui-même le cas le plus courant. Une vérification qui a échoué dans la session d'un agent s'exécute une fois de plus lorsque quelqu'un tranche depuis un autre endroit : lorsque vous exécutez `resume` dans votre terminal, par exemple, ou lorsque le parent d'un agent lancé finalise l'exécution.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

Au même endroit, la vérification ne se relance pas. Un échec en dehors de tout agent fait foi partout, tout comme un échec enregistré par une ancienne version. Ainsi, une vérification vraiment erronée échoue au plus une fois à chaque endroit, et une vérification réussie compte partout.

Dans tous les autres cas, réglez la cause et demandez la vérification de nouveau :

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA relance alors les vérifications échouées de chaque déclaration, quel que soit l'endroit où elles ont échoué. La déclaration tient si elles réussissent, et le journal indique que quelqu'un l'a demandé. Ajoutez `--dry-run` pour voir d'abord de quelles vérifications il s'agit. Cette option ne va pas avec `--no-recheck`.

Le nom de l'endroit provient de l'environnement de la commande. Ces variables signalent un bac à sable :

| Agent | Variables |
| --- | --- |
| Codex | `CODEX_SANDBOX` (uniquement sur macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Sans une telle variable, l'intérieur et l'extérieur d'un bac à sable forment un seul endroit pour OMA. Utilisez `--rerun-failed` dans ce cas. OMA n'accepte jamais une déclaration à cause de son endroit.

### Ignorer les revérifications automatiques (`--no-recheck`)

Les revérifications s'exécutent avec les permissions de la personne ou du processus qui lance `finish`, `resume` ou `spawn`, sur du code écrit par un agent. Le parent de `oma agent spawn` les exécute hors du bac à sable de l'agent ; lorsqu'un agent natif appelle `finish` lui-même, elles s'exécutent dans son bac à sable. N'épinglez que des vérifications sûres à répéter.

Passez `--no-recheck` à `finish`, `resume` ou `spawn` lorsque vous ne souhaitez pas qu'OMA exécute automatiquement les vérifications :

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Avec `--no-recheck`, seules les `inputs` déclarées décident si les preuves tiennent, et la raison liste les fichiers hors `inputs` que personne n'a vérifiés :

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

## Restaurer un fichier livré modifié {#restore-a-changed-delivered-file}

Lorsqu'un fichier livré (`artifacts`) diffère de ce qui a été déclaré, OMA exécute d'abord les vérifications manquantes ou antérieures à une modification. Si l'une échoue, le travail n'est pas terminé et un agent ou une personne doit reprendre le travail. Si toutes réussissent, `resume` marque la tâche `blocked` avec `WORKFLOW_EVIDENCE_FAILURE` et nomme le fichier ainsi que les deux empreintes SHA-256. Aucun agent n'est démarré pour cette tâche, même avec `retry_policy: "safe"`, afin de ne pas écraser une modification manuelle. Tant qu'une vérification reste due, `--dry-run` affiche `ready` (`due: "recheck"`) et la raison nomme aussi le fichier.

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

Inspectez d'abord ce qui a changé sans rien écrire. La raison contient la commande :

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` imprime du JSON sur stdout et un diff au format Git sur stderr :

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

Vous avez ensuite deux issues :

1. **Le contenu déclaré était le bon :** restaurez le fichier octet par octet depuis la copie sauvegardée lors de `finish` :
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Ou restaurez uniquement certains fichiers :
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA sauvegarde une copie de ce qu'il a remplacé et affiche son chemin dans `replaced`. Après restauration, la déclaration est de nouveau valable (`reused`). Si une autre déclaration acceptée a besoin du contenu actuel, `restore` laisse le fichier intact et retourne `1` sauf si vous le nommez explicitement. OMA ne conserve pas de copie pour un fichier de plus de 10 Mo, une déclaration d'une version antérieure ou après suppression par `oma memory gc` ; `restore` l'indique et retourne `1`.
2. **Le nouveau contenu est le bon :** laissez le produit et le plan tels quels et déclarez le nouveau fichier dans une nouvelle exécution (`begin` / `spawn` avec `verify --required`, et le fichier dans `artifacts`, ou dans `changedFiles` s'il a disparu). Cette exécution peut réécrire le fichier. Elle se termine en `failed` si elle modifie autre chose couvert par les vérifications, et en `partial` si sa déclaration omet le fichier. Elle compte comme une tentative, et OMA refuse une autre exécution de ce type tant qu'une déclaration de la tâche n'a pas été acceptée de nouveau.

### Fichiers écrits par plusieurs tâches {#files-that-several-tasks-write}

Souvent, une tâche ultérieure explique la modification, par exemple lorsque trois tâches ajoutent chacune une ligne à `CHANGELOG.md`. Un fichier livré ne compte pas comme modifié lorsqu'OMA a accepté une déclaration ultérieure qui le mentionne dans son état actuel, dans `artifacts` ou dans `changedFiles`. Il en va de même si cette tâche a déplacé ou supprimé le fichier. La tâche précédente reste acceptée et la raison indique l'exécution qui répond du fichier :

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Les lignes disparues ne tranchent rien. Vérifiez-les toutefois lorsque la raison en signale : la tâche ultérieure a peut-être écrasé le travail de la précédente, et une vérification ne le détecte pas toujours.

Si quelqu'un modifie le fichier après la dernière de ces déclarations, toutes ces tâches deviennent `blocked` et une seule décision les règle toutes. Chaque raison nomme l'exécution portant la dernière version acceptée. Restaurez cette version ou déclarez la nouvelle dans une nouvelle exécution de l'une de ces tâches.

La dernière de ces tâches peut aussi être inachevée : son agent a ajouté une ligne à `CHANGELOG.md`, puis l'exécution s'est terminée en `partial` ou la machine s'est éteinte. Personne ne répond du fichier dans son état actuel, et seule la prochaine déclaration de cette tâche peut le faire. `resume` la fait donc passer en premier, même avant les tâches sur lesquelles elle s'appuie, tant que leurs vérifications réussissent. Elles attendent en `ready` (`due: "recheck"`), et leur raison nomme la tâche prioritaire.

Le prompt du nouvel agent nomme les fichiers que la dernière exécution a laissés modifiés, et `oma agent begin` imprime la même chose sur stderr. La nouvelle déclaration doit nommer ces fichiers, sauf si l'agent rétablit le contenu déclaré. S'il ne fait ni l'un ni l'autre, les tâches précédentes finissent en `blocked`. Elles sont aussi `blocked` lorsqu'OMA ne peut pas démarrer d'agent pour la tâche inachevée, par exemple parce qu'elle est en `manual`. Réglez alors cette tâche, et elles redeviennent valables.

Un rapport dans `.agents/results/` appartient uniquement à son exécution ; une modification à cet endroit exige donc toujours une décision.

## Exemples de reprise

| Situation | Action | Résultat attendu |
| --- | --- | --- |
| Une vérification requise n'a pas été exécutée ou des entrées ont changé | Exécutez `oma agent finish` ou `oma agent resume SESSION_ID --no-agents`. | OMA exécute les vérifications manquantes ou obsolètes. Si elles réussissent, la déclaration tient sans démarrer d'agent. |
| Une vérification requise a échoué | Avant `finish` : corrigez les fichiers et relancez `oma agent verify RUN_ID --required`. Après `finish` : corrigez les fichiers et exécutez `oma agent resume SESSION_ID --no-agents`. | OMA relance la vérification parce qu'un fichier a changé. La déclaration tient si elle réussit, sans nouvelle déclaration ni nouvelle exécution. |
| Une vérification a échoué à cause d'un bac à sable, d'une ancienne connexion ou d'un service indisponible | Réglez ce problème, puis exécutez `oma agent resume SESSION_ID --no-agents --rerun-failed`. | OMA relance les vérifications échouées sur les mêmes fichiers. La déclaration tient si elles réussissent, sans nouvelle déclaration ni nouvelle exécution. |
| Un fichier livré a changé après la déclaration | Exécutez la commande `oma agent restore` indiquée dans la raison, d'abord avec `--dry-run`, ou déclarez le nouveau contenu dans une nouvelle exécution. | La restauration remet la déclaration à `reused` ; une nouvelle exécution déclare le nouveau contenu. |
| Le processus s'est arrêté avant d'écrire une déclaration | Exécution native : terminez-la avec une déclaration `partial` ou `failed`. Exécution lancée : rien à faire, `resume` voit que le processus a disparu. Exécutez ensuite `oma agent resume SESSION_ID --dry-run`. | Une tâche `safe` est `ready` (`due: "agent"`) ; une tâche `manual` est `blocked`. |
| Une dépendance a un nouveau résultat d'agent | Exécutez `oma agent resume SESSION_ID --no-agents` (ou sans `--no-agents`). | Les tâches dépendantes sont revérifiées d'abord ; un agent ne démarre qu'en cas d'échec d'une vérification. |
| Le contrat du plan a changé | Démarrez une nouvelle session et une nouvelle exécution une fois le plan stable. | La nouvelle exécution fige le nouveau contrat ; les anciennes preuves ne sont pas réutilisées. |
| Une tâche attend une décision | Enregistrez-la en `blocked` ou indiquez le point ouvert dans `unresolved`. | Une tâche `manual` reste `blocked`. Pour une tâche `safe`, `oma agent resume` démarre un agent : décidez donc d'abord ou utilisez `--no-agents`. |

## Étapes suivantes

- Messages d'erreur de `begin`, `verify`, `finish`, `restore` et `resume` : [Dépannage](./troubleshooting.md#find-your-error)
- Erreurs d'analyse, outils fournisseur manquants, planifications et données d'évaluation obsolètes : [Dépannage](./troubleshooting.md)
- Définir des plans avec des contrats de tâches : [Projets multi-agents](./multi-agent-project.md)
