---
title: "Guide : Évaluation de l’utilité des compétences"
sidebar_label: Évaluation des compétences
description: Comment écrire des fixtures de tâches d’évaluation pour oma skill eval, la convention du répertoire .agents/eval/, les types de vérificateurs, les modes d’exécution mock/live et les correctifs des erreurs courantes.
---

# Évaluation de l’utilité des compétences

`oma skill eval` mesure si le chargement d’une compétence améliore réellement les résultats des tâches d’un agent. Il répond à une question différente de `oma skill audit` (qui demande « deux compétences sont-elles redondantes ? ») : il demande « cette compétence aide-t-elle ? ».

La conception suit un résultat de SkillLens (arXiv:2605.23899) : l’utilité d’une compétence est indépendante de la singularité de sa description. Une compétence distincte peut rester inutile et une compétence qui se chevauche peut rester utile.

---

## Fonctionnement

Pour chaque fixture de tâche, la commande exécute deux bras :

1. **Bras de référence** — l’invite de tâche est envoyée à un agent sans la compétence.
2. **Bras de traitement** — `SKILL.md` est ajouté au début de l’invite, puis la même tâche est envoyée. Les fichiers de la compétence se trouvent dans un dossier que l’invite nomme.

Les deux bras peuvent ouvrir les fichiers de leur propre dossier. [`--against`](#compare-two-texts) ajoute un troisième bras avec un autre texte de la compétence.

Chaque bras reçoit un score (0 = échec, 1 = réussite) par le vérificateur de la tâche. La métrique principale est :

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Une compétence réussit lorsque `utilityLift ≥ 5%`, que chaque bras a été exécuté au moins deux fois (`--trials`) et que l’intervalle à 95 % du gain reste au-dessus de zéro. S’il manque l’une de ces conditions, elle reçoit un avertissement ; sans gain, elle échoue. Au moins 5 tâches évaluables sont requises pour rendre un verdict.

---

## Démarrage rapide {#a-minimal-working-fixture-set}

Cinq fixtures sont requises pour un verdict (`MIN_TASKS = 5`). Voici un jeu minimal pour une compétence imaginaire `oma-scholar`. Quatre utilisent le juge par défaut ; `structured-output` utilise un vérificateur `assert` déterministe.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Lancez ensuite :

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

L’exécution live affiche un aperçu avant la répartition. Avec ces cinq fixtures, il indique deux bras par tâche plus deux appels de juge par tâche judge (le fournisseur dépend de votre configuration) :

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Une seule exécution par tâche donne au mieux `[WARN]`. Ajoutez `--trials 3` pour un verdict qui peut réussir.

Lisez ensuite le résultat comme décrit dans [Lire le rapport](#reading-the-report). Les sections suivantes constituent la documentation de référence.

---

## Convention `.agents/eval/<skill>/`

Placez les fixtures de tâches sous `.agents/eval/<skill>/`. Ce chemin se trouve dans `.agents/` mais en dehors du répertoire de la compétence lui-même ; il survit donc à `oma update` sans écraser les évaluations écrites par l’utilisateur.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

Les fichiers dont le nom commence par `_` sont ignorés lors du chargement des fixtures de tâches. Le sous-répertoire `_rollouts/` contient les sorties enregistrées des exécutions `--live --record` précédentes.

---

## Schéma d’une fixture de tâche

Chaque fixture est un fichier YAML avec les champs suivants :

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Champ | Requis | Description |
|:------|:---------|:-----------|
| `id` | Oui | Identifiant unique de cette tâche (utilisé dans les noms de fichiers de rollout et les rapports) |
| `skill` | Oui | Compétence évaluée (correspond au nom du répertoire parent) |
| `domain` | Oui | Étiquette de domaine utilisée pour le regroupement et la sélection des tâches voisines de transfert négatif |
| `prompt` | Oui | Invite de tâche envoyée aux deux bras |
| `project` | Non | Dossier contenant un petit projet que les deux bras modifient (voir [command](#command)) |
| `replace_in_skill` | Non | Mots de la compétence, chacun avec un mot inventé qui le remplace pendant l’exécution. Pour les noms que les modèles connaissent par cœur grâce à un dépôt public : seul un agent qui a lu la compétence peut donner le nom inventé. |
| `checker` | Non | Méthode de scoring de la sortie du bras. Par défaut, `{ type: judge }` lorsqu’il est omis. |
| `weight` | Oui | Poids relatif pour la moyenne pondérée (utilisez `1` sauf si les tâches ont une importance différente) |

### Types de vérificateurs

#### judge (par défaut) {#judge-default}

Un [juge](../getting-started/glossary.md#judge) LLM évalue la sortie du bras selon une grille et renvoie PASS ou FAIL. C’est le comportement par défaut lorsque `checker` est omis ou lorsque `checker.type` est absent.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

Le champ `rubric` est facultatif ; s’il est omis, la grille par défaut est utilisée : « Does the answer correctly and completely satisfy the task prompt? »

Vous pouvez aussi écrire la grille au niveau supérieur pour raccourcir la fixture :

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Important :** en mode `--mock`, les tâches judge exigent un verdict précédemment enregistré dans `_rollouts/`. Si aucun verdict enregistré n’existe pour une tâche, celle-ci est exclue du rapport avec un avertissement. Lancez `--live --record` pour alimenter les rollouts en premier.

La même règle vaut pour tout type de vérificateur lorsqu’un bras manque entièrement : la tâche est exclue au lieu d’être notée 0. Une donnée absente n’est pas une réponse échouée — la noter ferait passer les deux bras à 0 et un lift nul se lirait comme `decision: "fail"`. Les exclusions qui font passer le nombre de tâches notées sous `MIN_TASKS` remontent `coverage: "insufficient"`.

#### assert (facultatif)

Vérification déterministe d’une sous-chaîne. À utiliser pour vérifier un contrat, un format ou un appel d’outil lorsque la sortie attendue est exacte.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

La vérification réussit lorsque chaque chaîne de `expect_contains` est présente dans la sortie du bras.

#### regex (facultatif)

Correspondance d’une expression régulière déterministe. À utiliser lorsqu’un motif est nécessaire plutôt qu’une chaîne exacte.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Les motifs de plus de 200 caractères reçoivent le score 0 (mesure de protection temporaire contre ReDoS). La sortie est tronquée à 10 000 caractères avant la correspondance.

#### command (tâches avec un projet) {#command}

Note un travail plutôt qu’une réponse. L’agent modifie une copie d’un petit projet, puis une commande vérifie le résultat. Le code de sortie 0 vaut réussite.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

L’agent peut modifier des fichiers et exécuter des commandes dans sa copie. Claude exécute les commandes dans son [bac à sable](https://code.claude.com/docs/en/sandboxing) (macOS, Linux et WSL2), Codex en `workspace-write`. Les autres CLI ne peuvent pas exécuter ces tâches. La vérification s’exécute ensuite sur votre ordinateur sans bac à sable ; elle exécute donc du code écrit par l’agent. Elle trouve la réponse de l’agent dans `hidden/answer.md`.

Un vérificateur `judge` fonctionne aussi avec un projet. Le juge voit alors également les modifications.

---

## Modes d’exécution

### --mock (par défaut)

Rejoue les rollouts enregistrés depuis `_rollouts/`. Le mode est entièrement déterministe et hors ligne : aucun LLM n’est appelé.

- Pour les vérificateurs `assert`/`regex` : les scores sont calculés à partir des chaînes de sortie enregistrées.
- Pour les vérificateurs `judge` : le champ `score` enregistré par `--live --record` est rejoué.

Si une tâche judge n’a aucun score enregistré dans `_rollouts/`, elle est exclue du rapport (avec un avertissement dans la console). Le mode mock reste ainsi strictement hors ligne.

Les enregistrements sont également vérifiés pour détecter l’obsolescence avant leur utilisation. Une modification des fichiers de la compétence, des invites, des contrats de tâche et de vérificateur, des grilles de juge effectives ou d’une révision du protocole de l’évaluateur invalide les entrées concernées. Les entrées sans provenance sont également supprimées avec un avertissement nommant le fichier et le nombre d’entrées. Lorsqu’il reste moins de `MIN_TASKS` tâches évaluables, l’exécution signale `coverage: "insufficient"` au lieu d’un verdict.

Ce mode est sûr pour la CI.

```bash
oma skill eval --skill oma-scholar
```

### --live

Répartit chaque bras en lecture seule vers la CLI du rôle d’agent `eval` (voir [Choisir le modèle d’évaluation](#choose-the-evaluation-model)). Dans un [projet](#command), un bras peut aussi modifier des fichiers. Chaque bras de tâche s’exécute dans son propre espace de travail temporaire, de sorte que les fichiers produits par un bras n’affectent pas un autre. Les échecs de processus, les enveloppes d’erreur d’API et les échecs du juge excluent cet essai de la tâche du scoring et de l’enregistrement, pour tous les bras ; la sortie partielle est une donnée de diagnostic.

Avant la répartition, la commande affiche un aperçu du coût indiquant le nombre de tâches, de répartitions de bras, de répartitions de juges, ainsi que le fournisseur et le modèle résolus. Confirmez avec `y` ou passez outre avec `--yes`.

Les autres contrôles sont utiles dans la CI et pour les analyses de couverture :

| Option | Effet |
| --- | --- |
| `--against <path>` | Exécute aussi un autre texte de la compétence et le compare au texte installé (voir [Comparer deux textes](#compare-two-texts)). |
| `--task-dir <path>` | Évalue les fixtures depuis un répertoire autre que `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Limite le nombre de fixtures pour une exécution live bornée. |
| `--trials <n>` | Répète chaque bras `n` fois (1 à 10). Le bras démarré en premier alterne entre les essais, les scores par tâche sont moyennés et le rapport ajoute la variance intra-tâche. Les tâches voisines de `--neg-transfer` ne s’exécutent qu’une fois. Un `pass` en demande au moins 2. |
| `--neg-transfer` | Mesure la compétence candidate sur des tâches du même domaine appartenant à d’autres compétences ; désactivé par défaut. |
| `--routing` | Mesure l’activation : pour chaque tâche, demande quelle compétence installée serait chargée d’après la `description` de chaque compétence. En live, mesure (une répartition supplémentaire par tâche) ; en mock, rejoue un enregistrement d’acheminement réalisé avec le même catalogue. |
| `--require-coverage` | Retourne un code non nul lorsqu’il reste moins de cinq tâches appariées évaluables, ou lorsqu’une vérification demandée du transfert négatif est incomplète. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Choisir le modèle d’évaluation {#choose-the-evaluation-model}

Les bras de tâches, les juges et les sondes d’acheminement résolvent le rôle d’agent `eval`. Fixez-le dans `.agents/oma-config.yaml` :

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Sans `agents.eval`, le rôle `eval` suit le `model_preset` actif, ou `agents.default.cli` sous `model_preset: auto`. Seul le profil protégé Claude fournit `isolation: enforced` (voir [Isolation de la compétence](#skill-isolation-keeping-the-baseline-honest)).

#### Comparer deux textes {#compare-two-texts}

`--against <path>` exécute chaque tâche une troisième fois avec un autre texte de la compétence : un fichier à la place de `SKILL.md`, ou un dossier avec son propre `SKILL.md` et ses fichiers. L’option exige `--live` et `--skill`. Le rapport montre alors ce que chaque texte a atteint et ce qu’il a coûté :

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Les tâches de plusieurs domaines ont une colonne par domaine. Le rapport ne choisit aucun texte : un intervalle qui contient zéro signifie que ces tâches ne montrent aucune différence. `No room left` signifie que toutes les tâches réussissent avec la compétence. Un meilleur texte ne peut pas s’y distinguer ; ajoutez donc des tâches plus difficiles.

#### Mesurer un workflow {#measure-a-workflow}

`--skill` accepte aussi le nom d’un workflow, par exemple `review`. Ses tâches se trouvent dans `.agents/eval/<workflow>/`. Le bras de traitement reçoit le texte du workflow et une copie de toutes les compétences, de tous les workflows et de tous les rôles installés. Le bras de référence est un seul agent sans eux.

Dans un [projet](#command), le workflow peut aussi démarrer les rôles de `.agents/agents/`, tous avec le modèle que vous mesurez. Il faut pour cela un modèle Claude et `oma` dans le `PATH`.

Ici, `--against` prend un fichier, pas un dossier. `--routing` ne s’applique pas, car un workflow est lancé par son nom.

#### Mesure du transfert négatif

Avec `--neg-transfer`, chaque tâche voisine sélectionnée s’exécute deux fois : une référence neuve sans le candidat, puis un traitement avec le corps candidat exact injecté. Les tâches voisines sont les tâches d’autres compétences du même `domain`, sauf celles qui ont besoin d’un `project` ou de `replace_in_skill`. Lorsqu’aucune autre compétence ne partage le domaine, un échantillon borné inter-domaines (jusqu’à six tâches, réparties entre les autres compétences) est utilisé à la place et `negativeTransferCoverage.scope` indique `cross-domain` ; l’interférence d’un corps injecté ne se limite pas à son propre domaine, et un domaine unique ne doit pas rendre la vérification impossible. Les deux bras utilisent le même évaluateur et des espaces de travail distincts. Le delta est le score du traitement moins le score de la référence ; une valeur négative signifie que le candidat a nui à cette tâche voisine. L’aperçu live inclut ces répartitions supplémentaires de bras et de juge. `--max-tasks` plafonne aussi l’échantillon de tâches voisines, avec un avertissement lorsque des tâches sont omises.

Utilisez `--live --neg-transfer --record` pour enregistrer des comparaisons propres au candidat sous `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. Le rejeu mock exige que l’identité du candidat, le hachage du corps et le hachage complet de la tâche et du vérificateur correspondent, et que les deux bras partagent un même ID de comparaison. Les enregistrements d’évaluation ordinaires d’une tâche voisine ne peuvent pas se substituer à cette mesure.

Chaque entrée `negativeTransfer` porte `trials` (les comparaisons appariées derrière `delta`). `oma skill eval --neg-transfer` rapporte la comparaison unique. Le rapport inclut `negativeTransferCoverage` avec `status`, `expected` et `scored`. `status` vaut `not-requested` lorsque l’option est absente, `measured` lorsque chaque tâche voisine sélectionnée a un résultat apparié valide et que l’échantillon n’est pas vide, et `insufficient` pour zéro tâche voisine ou toute comparaison manquante. Un tableau `negativeTransfer` vide n’établit donc pas l’absence de régressions. Le `ok` du JSON est faux lorsque la couverture demandée du transfert négatif est insuffisante.

#### Isolation de la compétence (garder la référence honnête) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` n’est pertinent que si le **bras de référence s’exécute sans la compétence cible**. Un agent distribué charge automatiquement toutes les compétences installées dans son environnement d’exécution. Le bras de référence chargerait donc encore la compétence mesurée, ce qui contaminerait la comparaison (référence ≈ traitement, lift ≈ 0).

Pour l’éviter, `--live` exécute **les deux bras dans des espaces de travail temporaires distincts**. Le profil protégé Claude désactive la découverte automatique des compétences et des instructions, et ses outils de fichiers n’ouvrent rien en dehors du dossier de l’exécution. Le traitement reçoit la cible **uniquement** via le `SKILL.md` injecté et les fichiers copiés à côté. Les profils exploratoires utilisent un répertoire de compétences filtré sans la cible, mais cela seul ne prouve pas l’isolation.

Un répertoire de travail propre masque la découverte de compétences locale au projet, mais l’isolation à l’exécution dépend aussi du profil du fournisseur. Le rapport déclare le niveau vérifié via `isolation` :

| État | Signification |
|---|---|
| `enforced` | Claude protégé avec un ID de cible valide et sans copie HOME. |
| `best-effort` | Un environnement d’exécution sans profil de texte protégé, un ID de cible invalide ou une copie HOME de Claude ; l’isolation n’est pas vérifiée. |
| `unavailable` | **hermes**, qui lit ses compétences dans HOME (`~/.hermes/skills/oma`) ; un répertoire de travail propre ne peut pas les masquer. Un avertissement est affiché et le résultat est signalé à faible confiance. |
| n/a | Mode mock — aucune répartition live. |

D’autres profils d’exécution restent disponibles pour l’évaluation exploratoire. Le fournisseur d’évaluation suit le rôle d’agent `eval`. Codex s’exécute via `codex exec` dans son bac à sable en lecture seule, avec votre connexion, votre modèle et votre fournisseur. Il charge toujours les instructions et compétences de HOME ; son statut est donc `best-effort`.

Les juges s’exécutent dans de nouveaux répertoires temporaires, avec AgentMemory désactivé. Ils utilisent le même transport que les bras d’évaluation. La configuration du fournisseur du juge est figée pour l’exécution.

### --live --record

Lance les bras live et écrit les sorties capturées (y compris les verdicts des juges pour les tâches vérifiées par judge) dans `_rollouts/<hash>.json`. Le nom de fichier est un hachage SHA-256 déterministe de l’ensemble des ID de tâches, et non une valeur fondée sur la date ou le hasard.

Utilisez cette option pour amorcer les exécutions `--mock` sur votre machine afin que les relances restent hors ligne.

Chaque entrée porte une provenance pour qu’une reprise ultérieure puisse déterminer si elle s’applique encore :

| Champ | Enregistré sur | Comparé à |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | SKILL.md et les fichiers qui l’accompagnent |
| `promptHash` | les deux bras | le `prompt` courant de la fixture |
| `taskHash` | les deux bras | la tâche complète, le vérificateur effectif ou la grille de juge par défaut, et `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | les deux bras | la CLI et le modèle du rôle `eval` ; une différence est signalée, mais l’entrée reste valable |
| `trial` | les deux bras (`--trials` > 1) | apparie la référence et le traitement d’une même répétition ; absent pour un essai unique |
| `judgeResponse` | tâches judge | le texte du verdict du juge, extrait de l’enveloppe (borné), conservé afin qu’un `score` stocké puisse être audité |

Les sorties des bras sont enregistrées sous forme de texte de réponse. Lorsqu’une CLI de fournisseur renvoie une enveloppe de résultat JSON, le champ `result` est stocké et noté ; les métadonnées de l’enveloppe ne sont jamais mises en correspondance par les vérificateurs `assert`/`regex` ni lues par l’analyseur du juge.

Le bras de référence ne reçoit pas la compétence, donc la seule modification de SKILL.md n’invalide pas son enregistrement. Les modifications du contrat de tâche ou d’évaluateur invalident les deux bras. L’enregistrement live exécute à nouveau les deux bras.

Les enregistrements antérieurs à la provenance complète de la tâche et de l’évaluateur doivent être régénérés avec `--live --record` (et `--neg-transfer` pour les comparaisons de tâches voisines) ; ajouter de nouveaux hachages à d’anciens scores ne permet pas de les vérifier. Maintenez `SKILL_EVAL_PROTOCOL_REVISION` en l’incrémentant lorsque le comportement de notation, les invites du juge ou l’analyse des verdicts, ou tout autre comportement implicite de l’évaluateur change.

:::caution `_rollouts/` est local uniquement — ne le commitez pas
Un enregistrement ne se rejoue que pour les fichiers exacts de la compétence qui l’ont produit. Modifiez une compétence et ses enregistrements de traitement sont supprimés lors de la prochaine exécution `--mock` ; un enregistrement commité deviendrait obsolète à la prochaine modification de SKILL.md et afficherait des avertissements pour toute personne qui le récupère. Le répertoire est ignoré par Git ; enregistrez localement.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

Après une exécution live réussie, le rapport contient les comptes de référence et de traitement, `utilityLift`, `coverage: "ok"`, l’état d’isolation et une décision pass/warn/fail. Une exécution mock ultérieure ne réutilise que les enregistrements dont les invites de tâche et les fichiers de la compétence de traitement correspondent encore.

---

### Concurrence et délais d’expiration des répartitions

Les bras live, les bras de tâches voisines, les appels de juge et les sondes d’acheminement partagent un même pool de sous-processus dont la taille est fixée par `OMA_SKILL_EVAL_CONCURRENCY` (4 par défaut, 16 au maximum). Les deux bras d’un essai démarrent l’un à la suite de l’autre dans des répertoires distincts, le bras démarré en premier alternant entre les essais, et les résultats conservent l’ordre des tâches ; les enregistrements et les scores sont donc identiques à ceux d’une exécution en série. Définissez la variable à 1 pour exécuter en série.

Chaque bras live et chaque appel de juge est arrêté de force après `OMA_SKILL_EVAL_TIMEOUT_MS` (180000 par défaut). Une répartition ayant dépassé son délai est relancée une fois avant que l’essai soit exclu du rapport, car une réponse lente est une défaillance de transport plutôt qu’une réponse ; un second dépassement exclut l’essai. Augmentez la limite pour les fixtures qui nécessitent légitimement de longues réponses. Une exécution dans un projet dispose de 900000, avec un workflow de 3600000, et d’aucun second essai, car le premier a déjà modifié le projet.

## Acheminement : la compétence est-elle sélectionnée ?

Le lift d’utilité mesure ce que fait le corps une fois chargé. Les fournisseurs décident de charger ou non une compétence d’après la `description` de son frontmatter ; un meilleur corps qui n’est jamais sélectionné n’est donc pas une amélioration. `--routing` envoie l’invite de chaque tâche, avec le nom et la description de chaque compétence installée, au même modèle protégé et lui demande l’unique compétence qu’il chargerait (ou `NONE`). Le choix de la cible est une activation ; le choix d’une autre compétence est une erreur d’acheminement ; `NONE` est une absence de sélection.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

Le rapport JSON porte `routing` avec `status`, les comptes, `activationRate`, `misroutedTo` et `catalogSize` ; chaque constat porte `routing: target | other | none | unparsed`. Avec `--record`, les choix sont enregistrés dans `_rollouts/<hash>.routing.json` avec un hachage du catalogue. Un `--mock --routing` ultérieur ne les rejoue que tant que chaque description et chaque tâche restent inchangées ; sinon `status` vaut `stale` et rien n’est compté.

Cela mesure la description par rapport au catalogue via le transport protégé. Cela n’exerce pas le mécanisme de découverte propre au fournisseur, que le profil protégé désactive délibérément, et ne mesure pas si la procédure de la compétence chargée est suivie ; cela relève toujours de la mesure d’utilité.

---

## Lire le rapport {#reading-the-report}

**Sortie texte :**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**Sortie JSON** (via `--json`) :

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` énumère chaque texte avec ses réussites et ses exécutions (également par domaine), sa taille en jetons (de quatre octets), ainsi que le coût et la durée moyens d’une exécution. Avec `--against`, `draft` contient l’écart pondéré par rapport au texte installé et son intervalle à 95 %.

`models` nomme la CLI et le modèle des bras notés : le modèle que le fournisseur a rapporté, sinon celui de la configuration.

`usage` additionne ce que le fournisseur a rapporté pour les bras notés et, séparément, pour leurs appels de juge : nombre de répartitions, tokens d’entrée et de sortie (lectures et écritures de cache comprises) et coût en USD. `status` vaut `actual` lorsque chaque répartition a rapporté sa consommation, `partial` lorsque certaines ne l’ont pas fait, et `unknown` lorsqu’aucune ne l’a fait (un transport texte seul tel que Codex ne rapporte rien). Les rollouts enregistrés portent `usage` et `judgeUsage` par entrée ; un rejeu mock rapporte donc le coût de l’enregistrement qu’il réutilise plutôt que zéro.

`repeatability` sépare la variation entre tâches de la variation d’une nouvelle exécution à l’autre. `liftCi95` est un intervalle t apparié à 95 % sur les lifts par tâche, pondéré comme le lift lui-même (null en dessous de deux tâches notées). Avec `--trials` égal ou supérieur à deux, `withinTaskStdDev` est l’écart-type moyen par tâche du lift par essai, et `status` vaut `stable` uniquement lorsque l’intervalle exclut zéro du côté du lift ; sinon il vaut `unstable`. Une exécution à essai unique rapporte `single-trial` : elle peut montrer un lift, mais pas que ce lift se reproduit. Seul un lift `stable` peut donner `pass` ; tout autre donne au mieux `warn`.

`ok` vaut `true` uniquement lorsque `coverage === "ok"`, `decision === "pass"` et que toute vérification demandée du transfert négatif a une couverture suffisante. Le champ `isolation` indique si le bras de référence a réellement été exécuté sans la compétence cible (voir [Isolation de la compétence](#skill-isolation-keeping-the-baseline-honest)) ; `isolation` vaut `"n/a"` en mode `--mock`.

---

## Intégration CI

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Codes de sortie :
- `0` — réussite ou avertissement
- `1` — échec, ou couverture insuffisante des tâches ou du transfert négatif avec `--require-coverage`

---

## Choisir le mode live ou mock

Utilisez `--live` avec des vérificateurs judge pour mesurer l’utilité réelle sur des tâches ouvertes. Utilisez `--mock` pour rejouer hors ligne des verdicts judge enregistrés ou exécuter des vérifications de contrat déterministes `assert`/`regex`.

Le déterminisme mock est conservé en enregistrant le verdict binaire du juge (PASS/FAIL) dans l’entrée de rollout pendant `--live --record`, puis en rejouant ce score enregistré lors des exécutions `--mock` suivantes — aucun nouvel appel de LLM.

**Sortie des données :** pendant `--live`, la répartition du juge envoie la sortie du bras candidat au fournisseur configuré pour l’évaluation. Un avertissement unique est affiché au début de chaque exécution live.

Si une exécution mock signale une couverture insuffisante, examinez l’avertissement pour repérer les entrées `_rollouts` supprimées ou manquantes, puis lancez une passe d’enregistrement live après avoir corrigé la fixture ou la compétence.

---

## Publier des tâches d’évaluation avec une compétence

Les compétences peuvent inclure un jeu de tâches d’évaluation en plaçant les fixtures dans `.agents/eval/<skill>/`. Ce sont des fichiers écrits par l’utilisateur en dehors du répertoire de la compétence ; ils survivent donc à `oma update`. Lors de la création d’une nouvelle compétence avec `oma-skill-creation`, ajoutez un jeu de fixtures `eval/` correspondant afin de donner aux futurs auteurs un moyen de vérifier l’effet de la compétence. Consultez `.agents/skills/oma-skill-creation/SKILL.md` pour le workflow d’écriture de compétences.

---

## Dépannage {#troubleshooting}

Ces messages proviennent de `oma skill eval`.

| Message ou symptôme | Cause | Correctif |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | Une fixture n’a pas de `id`, `skill`, `domain`, `prompt` ou de `weight` numérique. Ou bien `checker.type` n’est ni `judge`, ni `assert`, ni `regex`, ni `command`, ou il manque `expect_contains` ou `pattern`. | Ajoutez ou corrigez le champ, par exemple `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | La compétence ne contient plus ces mots. | Corrigez `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | Le rôle `eval` aboutit à une CLI qui ne maintient pas l’agent dans son dossier. | Définissez `agents.eval` sur un modèle Claude ou Codex. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Un processus, un appel d’API, un juge ou une vérification a échoué. | Lisez la raison. Les autres essais de la tâche comptent toujours. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | Le corps de la compétence, l’invite, le vérificateur ou le protocole de l’évaluateur a changé depuis l’enregistrement. | Relancez `--live --record`. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Moins de cinq tâches ont été notées après les omissions et exclusions. | Corrigez les avertissements affichés au-dessus, puis enregistrez à nouveau. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | Le rôle `eval` se résout vers un fournisseur sans profil protégé. | Définissez `agents.eval` sur un modèle Claude (voir [Choisir le modèle d’évaluation](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Un bras ou un appel de juge a dépassé `OMA_SKILL_EVAL_TIMEOUT_MS`. | Augmentez `OMA_SKILL_EVAL_TIMEOUT_MS` pour les fixtures qui nécessitent de longues réponses. |
| `[oma skill eval] recorded with <modèle>; the eval role now runs <modèle>.` | `agents.eval` ou le preset a changé depuis l’enregistrement. | Relancez `--live --record` avant de comparer des scores. |
| `Choose either --live or --mock` | Les deux options ont été passées. | Passez l’une des deux. |
