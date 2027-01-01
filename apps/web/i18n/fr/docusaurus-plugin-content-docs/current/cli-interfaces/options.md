---
title: "Options CLI"
description: "Référence des options du CLI oma : indicateurs globaux, contrôle de sortie, graphies renommées, options par commande, codes de sortie et registre généré depuis oma describe."
---

# Options CLI

## Référence rapide {#quick-reference}

| Je veux... | Utiliser |
|:-------------|:----|
| Exécuter sans invites | `-y` / `--yes` (aussi pris en compte : `OMA_YES=1`, `CI=true`) ; `oma update --ci` pour une sortie simple et non interactive |
| Obtenir du JSON | `--json`, `--output json` ou `OH_MY_AG_OUTPUT_FORMAT=json`. Voir [Options de sortie](#output-options) pour les exceptions |
| Cibler l’installation globale | `-g` / `--global`, ou `OMA_INSTALL_GLOBAL=1` ; `OMA_HOME` déplace la racine de stockage globale |
| Prévisualiser avant toute modification | `--dry-run` lorsqu’une commande le propose. Voir [Commandes prenant en charge JSON](#commands-supporting-json-output) |
| Voir les indicateurs d’une commande | `oma <command> --help`, `oma describe "<command>"` ou le [registre](#complete-public-option-registry) à la fin de cette page |
| Corriger un script cassé après une mise à niveau | [Commandes et options renommées](#renamed-commands-and-options) |
| Réagir aux échecs dans un script | [Codes de sortie](#exit-codes) |

---

## Options globales {#global-options}

Ces options sont disponibles sur la commande racine `oma` / `oh-my-agent` :

| Option | Description |
|:-----|:-----------|
| `-g, --global` | Agit sur l’installation globale OMA (`~/.oma/.agents/`, ou `$OMA_HOME/.agents/`) au lieu de `<cwd>/.agents/` |
| `-y, --yes` | Ignore les invites lorsque la commande sélectionnée prend en charge la confirmation ; les contrôles de sécurité propres à la commande restent appliqués. Prend aussi en compte `OMA_YES=1` et `CI=true` |
| `-V, --version` | Affiche le numéro de version puis quitte |
| `-h, --help` | Affiche l’aide de la commande |

Toutes les sous-commandes prennent aussi en charge `-h, --help` pour afficher leur aide spécifique.

`--global` définit la racine d’installation pour tout le processus : `install`, `update`, `link` et `uninstall` résolvent donc vers l’installation globale, quel que soit le répertoire courant :

| Mode | Comment le sélectionner | Emplacement de `.agents/` |
|:-----|:-----------------|:--------------------|
| Projet (par défaut) | rien | `<cwd>/.agents/` |
| Global | `--global` ou `OMA_INSTALL_GLOBAL=1` | `$OMA_HOME/.agents/` (par défaut `~/.oma/.agents/`) |

`OMA_HOME=<abs-path>` change la racine de stockage globale ; il doit s’agir d’un chemin absolu. Les installations de projet utilisent toujours cwd. Lancez `oma home --json` pour afficher les emplacements résolus, et `oma home migrate --dry-run` pour prévisualiser une migration des anciennes données. Voir [Installation globale](../guide/global-install.md).

---

## Commandes et options renommées {#renamed-commands-and-options}

Les chemins de commande utilisent des espaces, et non des deux-points, et plusieurs commandes et options ont été renommées. Les anciennes graphies sont rejetées, et non conservées comme alias :

- Une ancienne commande échoue avec `Unknown command: ... Use oma --help.` ou `Unexpected argument for oma <group>. Use oma <replacement>.`
- Les noms de groupe seuls `state` et `stats` affichent désormais l’aide du groupe au lieu de s’exécuter.
- Une ancienne option échoue avec `Removed option <old>. Use <new>.` ; les indicateurs d’action supprimés de `state` et `stats` échouent avec `Removed option <old>. Use an explicit action; see oma --help.`

Ce que des versions antérieures ont écrit dans les planificateurs, les fichiers MCP et les hooks Git continue de fonctionner : `schedule:run`, `bridge`, `serena check`, `serena reap` et `serena daemon:gc` sont toujours résolus.

| Ancienne commande | À utiliser désormais |
|:------------|:--------|
| tout chemin à deux-points `a:b` (`agent:spawn`, `state:emit`, ...) | le chemin séparé par des espaces (`agent spawn`, `state emit`) |
| `hook --vendor ...` | `hook run --vendor ...` |
| `intel run` | `intel suggest` |
| `state`, `state:get <id>` | `state list`, `state get <id>` |
| `state --activate` / `--archive` / `--purge` | `state activate` / `state archive` / `state purge` |
| `state:required-decisions` | `state decisions list` |
| `state:inject-log ... --entry <file>` | `state inject-log list`, `state inject-log get <session-id> <file>` |
| `stats`, `stats --reset` | `stats get`, `stats reset` |
| `memory:retry-drain` | `memory retry drain` |
| `vault rm` | `vault delete` |
| `search api <url>`, `search rss <url>` | `search api fetch <url>`, `search rss fetch <url>` |
| `search api:search`, `search rss:google` | `search api search`, `search rss google` |
| `skills audit` / `lint` / `eval` | `skill ...` (singulier) |
| `slide new`, `slide viewer` | `slide create`, `slide preview` |
| `slide pdf` / `png` / `pptx` | `slide export pdf` / `png` / `pptx` |
| `slide import-pptx`, `slide fetch-video`, `slide styles ...` | `slide import pptx`, `slide asset fetch-video`, `slide style ...` |
| `image list-vendors`, `video list-providers` | `image vendor list`, `video provider list` |
| `schedule:add`, `schedule:remove` | `schedule create`, `schedule delete` |
| `verify <agent-type>` | `verify agent <agent-type>` |

| Ancienne option | À utiliser désormais |
|:-----------|:--------|
| `-m, --model <vendor>` | `--vendor <vendor>` |
| `-r, --root <path>` | `--project-root <path>` |
| `--sid`, `--session` | `--session-id <id>` |
| `--format <fmt>` | `--output <format>` (`search media --format` est inchangé) |
| `--out <dir>`, `--out-dir` | `--output-dir <path>` |
| `--out <file>`, `--out-file` | `--output-file <path>` ; `--report-file <path>` sur `slide validate` et `explain validate` |
| `--dir` | `--workspace <path>` sur les commandes `slide`, `--output-dir <path>` sur `slide create`, `--input-dir <path>` sur `explain validate` |
| `--max` | `--limit <n>` sur `scholar search` |
| `--allow-external-out` | `--allow-external-output` |
| `--timeout <seconds>`, `--timeout <ms>`, `--timeout-minutes` | `--timeout <duration>` (`30s`, `2m`). Une unité est obligatoire là où l’ancienne valeur était en millisecondes ou en minutes |
| `--max-age-days` | `--max-age <duration>` ; `--expires-after <duration>` sur `schedule create` |

---

## Options de sortie {#output-options}

De nombreuses commandes prennent en charge une sortie lisible par machine pour les pipelines CI/CD et l’automatisation. Il existe trois manières de demander une sortie JSON.

### 1. Indicateur --json {#1---json-flag}

```bash
oma stats get --json
oma doctor --json
oma cleanup --json
```

L’indicateur `--json` est disponible uniquement sur les chemins qui l’annoncent. Ne déduisez pas sa prise en charge à partir d’une famille de commandes : par exemple, les feuilles `image`, `video` et `slide` exposent `--output` lorsque le registre le liste, tandis que `search` affiche toujours du JSON.

### 2. Indicateur --output {#2---output-flag}

```bash
oma stats get --output json
oma doctor --output text
```

Sur la plupart des commandes, `--output` accepte `text` ou `json`. Il offre la même fonction que `--json` tout en permettant de demander explicitement une sortie texte, ce qui est utile lorsque la variable d’environnement vaut `json`.

**Validation :** si un format invalide est fourni, le CLI lève : `Invalid output format: {value}. Expected one of text, json`.

### 3. Variable d’environnement OH_MY_AG_OUTPUT_FORMAT {#3-oh_my_ag_output_format-environment-variable}

```bash
export OH_MY_AG_OUTPUT_FORMAT=json
oma stats get # outputs JSON
oma doctor # outputs JSON
oma retro # outputs JSON
```

Définissez cette variable d’environnement à `json` pour faire du JSON la sortie par défaut sur les commandes qui la prennent en charge. Seule la valeur `json` est reconnue ; toute autre valeur est ignorée et la sortie reste en texte.

### Comment le format est choisi {#how-the-format-is-chosen}

Un indicateur sur la ligne de commande l’emporte sur la variable d’environnement. Passer à la fois `--json` et un `--output` non JSON est une erreur, et non une règle de priorité.

| Vous passez | Variable non définie | `OH_MY_AG_OUTPUT_FORMAT=json` |
|:---------|:---------------|:------------------------------|
| rien | texte | JSON |
| `--json` ou `--output json` | JSON | JSON |
| `--output text` | texte | texte |
| `--json --output text` | erreur : `--json conflicts with --output. Choose one output format.` | même erreur |

Certaines commandes utilisent leurs propres valeurs de format :

| Commandes | Contrôle du format |
|:---------|:---------------|
| `search ...` | Toujours JSON ; `--pretty` ne fait qu’indenter. `search providers` et `search web` acceptent aussi `--json` |
| `describe` | Toujours JSON |
| `image ...`, `video ...` | `--output text\|json` (par défaut `text`) |
| `slide validate` | `--output json\|concise` (par défaut `concise`) |
| `explain validate` | `--output concise\|json` (par défaut `concise`) ou `--json` |
| `hook probe` | `--output text\|md\|json` |

### Commandes prenant en charge JSON {#commands-supporting-json-output}

Chaque commande qui accepte `--json` ou `--output` signale `supportsJsonOutput: true` dans `oma describe`, et le [registre](#complete-public-option-registry) à la fin de cette page liste les indicateurs de chaque chemin. Les commandes qui affichent toujours du JSON sans indicateur (la plupart des sous-commandes `search`) ne sont pas marquées ; `describe` accepte `--json` et est marquée. Pour lister les chemins depuis le CLI :

```bash
oma describe | jq -r '.. | objects | select(.supportsJsonOutput? == true) | .path'
```

Utilisez `select(.supportsDryRun? == true)` de la même manière pour trouver les commandes dotées de `--dry-run`.

---

## Options par commande {#per-command-options}

### install

```text
oma install [--preset <name>] [--web-search <provider>] [--code-intelligence <provider>] [--semantic-memory <provider>] [--honcho-url <url>] [--honcho-workspace <id>]
```

`--preset` sélectionne un preset d’installation parmi [Presets](../getting-started/installation.md#presets) : un bundle de rôle (`all`, `engineer`, `researcher`, `marketing`) ou un nom hérité limité aux compétences (`fullstack`, `frontend`, `research`, `content`, etc.). Il remplace l’invite interactive des presets ainsi que la valeur par défaut `all` en mode non interactif. Les bundles de rôle préremplissent les compétences, la sélection du navigateur DevTools et le fournisseur d’intelligence de code (`oma-code`), et sont enregistrés comme clé de premier niveau `preset:` dans `.agents/oma-config.yaml` pour que `oma update` les réapplique ; les noms hérités ne sélectionnent que les compétences et ne sont pas enregistrés comme `preset:`. Les noms inconnus, les valeurs vides et `custom` échouent avant l’installation ; la sélection individuelle passe par le menu interactif Custom. Les deux conservent les fichiers partagés du runtime, les définitions de workflows et d’agents, les hooks et les compétences déjà installées. Voir [Choisir une configuration](../getting-started/choose-setup.md) pour le chargement temporaire des instructions d’une seule compétence.

L’installateur interactif écrit les paramètres de fournisseur sélectionnés dans `.agents/oma-config.yaml`. La sélection DevTools du navigateur et la référence de coffre de `oma memory keys` suivent la même règle ; la sélection des fournisseurs CLI et `oma model propose --write` la suivent lorsqu’il n’existe pas de `oma-config.yaml`. Les indicateurs de fournisseur sélectionnent les intégrations de recherche web, d’intelligence de code et de mémoire sémantique ; `--honcho-url` et `--honcho-workspace` configurent le service de mémoire Honcho lorsque ce fournisseur est sélectionné. L’indicateur racine `-y, --yes` s’applique lorsqu’un flux d’installation demande une confirmation.

### doctor

```text
oma doctor [--json] [--output <format>] [--profile]
```

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--json` | Émet du JSON au lieu d’un texte mis en forme. | `false` |
| `--output <format>` | Format de sortie explicite (`text` ou `json`). Voir [Options de sortie](#output-options). | `text` |
| `--profile` | Affiche la matrice de santé du profil (slug de modèle résolu, CLI et état d’authentification par agent depuis le `model_preset` actif et les surcharges `agents:`). Voir [Modèles par agent](../guide/per-agent-models.md). | `false` |

Avec `--json`, le rapport contient les champs de premier niveau `ok` et `issues`, et `doctor` quitte avec le code `1` lorsque `issues` est supérieur à zéro.

### update

```text
oma update [-f | --force] [--with-new-skills] [--ci] [-y | --yes] [--all] [--vendor <vendors>] [--preset <name>]
oma update mcp [-y | --yes] [--ci] [--all] [--vendor <vendors>] [--preset <name>]
```

| Option | Court | Description | Valeur par défaut |
|:-----|:------|:-----------|:--------|
| `--force` | `-f` | Écrase les fichiers de configuration personnalisés pendant la mise à jour. Concerne `oma-config.yaml` et `mcp.json`. Sans cette option, ces fichiers restent tels quels. Les répertoires `stack/` sont conservés avec ou sans elle. | `false` |
| `--with-new-skills` | | Installe les compétences ajoutées au registre depuis l’installation actuelle. En son absence, le preset d’installation enregistré décide (`all` conserve les nouvelles compétences ; les bundles de rôle sélectionnés non). | `false` sauf si le preset enregistré est `all` |
| `--ci` | | Exécute en mode CI non interactif. Ignore toutes les confirmations et utilise une sortie console simple au lieu des spinners et animations. Obligatoire pour les pipelines CI/CD sans stdin. | `false` |
| `--yes` | `-y` | Ignore les invites. Ne crée pas les répertoires de fournisseurs absents sauf avec `--all` ou `--vendor`. | `false` |
| `--allow-downgrade` | | Remplace les assets installés plus récents par la version de cette CLI plus ancienne. Sans cette option, `oma update` met d'abord à jour la CLI puis s'arrête, ou se termine avec une erreur et la commande à exécuter, sans écrire d'assets (en mode interactif, il peut demander confirmation). | `false` |
| `--all` | | Crée ou met à jour tous les fournisseurs pris en charge au niveau du projet. | `false` |
| `--vendor <vendors>` | | Crée ou met à jour une liste de fournisseurs séparés par des virgules, par exemple `claude,qwen`. | Répertoires de fournisseurs existants uniquement |
| `--preset <name>` | | Preset d’installation à réappliquer et à persister : `all`, `engineer`, `researcher` ou `marketing`. Sans lui, `oma update` relit le `preset:` enregistré pour sa règle sur les nouvelles compétences et `oma update mcp` réapplique son navigateur initial lorsqu’aucune sélection de navigateur n’est enregistrée. Les noms hérités limités aux compétences ne sont pas acceptés ici. | `preset:` enregistré (aucun si non défini) |

`oma update mcp` utilise les mêmes contrôles `--yes`, `--ci`, `--all`, `--vendor` et `--preset` pour choisir les serveurs MCP du navigateur. Il n’utilise ni `--force` ni `--with-new-skills`. La commande synchronise aussi l’entrée MCP de `providers.code_intelligence`.

Un bundle de rôle enregistré (ou nouvellement passé) décide aussi de la règle sur les nouvelles compétences lors de `oma update` quand `--with-new-skills` est absent : `all` conserve les compétences ajoutées dans la version, tandis que les bundles sélectionnés (`engineer`, `researcher`, `marketing`) ne les ajoutent pas. Un `--with-new-skills` explicite installe les nouvelles compétences de la version pour tout bundle.

**Comportement avec --force :**
- `oma-config.yaml` est remplacé par la valeur par défaut du registre.
- `mcp.json` est remplacé par la valeur par défaut du registre.
- Le répertoire backend `stack/` (ressources propres au langage) est remplacé.
- Tous les autres fichiers sont toujours mis à jour, quelle que soit cette option.

**Comportement avec --ci :**
- Aucun `console.clear()` au démarrage.
- `@clack/prompts` est remplacé par `console.log` simple.
- Les invites de détection des concurrents sont ignorées.
- Les erreurs sont levées au lieu d’appeler `process.exit(1)`.

**Portée des fournisseurs :**
- `oma update` ne met à jour que les répertoires de fournisseurs déjà présents.
- `oma update --yes` utilise la même portée sans invites.
- `oma update --all` crée ou met à jour tous les fournisseurs pris en charge au niveau du projet.
- `oma update --vendor claude,qwen` crée ou met à jour uniquement les fournisseurs listés.

### stats

```text
oma stats get [--json | --output <format>]
oma stats reset [--json | --output <format>]
```

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--json` | Émet du JSON. `stats get` affiche l’objet des métriques ; `stats reset` affiche `{"reset":true}`. | `false` |
| `--output <format>` | Émet `text` ou `json`. | `text` |

`oma stats reset` est la commande de réinitialisation ; `oma stats get --reset` échoue avec `Removed option --reset`.

:::note
`stats get` n’est pas en lecture seule. Chaque appel compte comme une session et ajoute le diff des 10 derniers commits aux compteurs cumulés de fichiers et de lignes dans `.agents/state/metrics.json` : ne l’interrogez donc pas en boucle.
:::

### retro

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--compare` | Compare la période actuelle avec la période précédente de même durée. Affiche les écarts (par exemple commits +12, lignes ajoutées -340). | `false` |

**Format de l’argument window :** un nombre suivi de `h`, `d` ou `w`.
- `24h` : 24 heures
- `7d` : 7 jours
- `2w` : 2 semaines
- Omettre pour la valeur par défaut (7 jours)

Les mois ne sont pas pris en charge : `oma retro 1m` échoue avec `Invalid window: 1m. Use: 24h, 7d, 14d, 30d, 2w`.

### cleanup

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

| Option | Court | Description | Valeur par défaut |
|:-----|:------|:-----------|:--------|
| `--dry-run` | | Mode prévisualisation. Liste tous les éléments qui seraient nettoyés sans rien modifier. Le code de sortie vaut 0 quelles que soient les constatations. | `false` |

**Ce qui est nettoyé :**
1. Fichiers PID orphelins : `/tmp/subagent-*.pid` lorsque le processus référencé ne tourne plus.
2. Fichiers journaux orphelins : `/tmp/subagent-*.log` correspondant à des PID morts.

### agent spawn

```text
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

| Option | Court | Description | Valeur par défaut |
|:-----|:------|:-----------|:--------|
| `--resumed-from` | — | Lie une nouvelle tentative à l’identifiant d’exécution qui la précède. | |
| `--fallback-vendors` | — | Chaîne explicite et ordonnée de fournisseurs de repli, séparés par des virgules. | |
| `--task-id` | — | Identifiant de tâche issu du plan de session. | Identifiant de l’agent |
| `--vendor` | — | Surcharge du fournisseur CLI. `--help` liste `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` et `pi`. | Résolu depuis la configuration |
| `--workspace` | `-w` | Répertoire de travail de l'agent. Si l'option est omise ou vaut `.`, le premier dossier habituel du rôle qui existe, comme `apps/web`, sinon le répertoire courant. | Détecté automatiquement ou `.` |
| `--isolation` | — | Mode d’isolation : `worktree` crée un worktree git par lancement ; la valeur par défaut est `none`. | `none` |
| `--read-only` | — | Pour un relecteur : l’agent ne modifie aucun fichier, et sa réponse est enregistrée comme rapport. Voir [`agent spawn`](./commands.md#agent-spawn). | `false` |

**Validation :**
- `agent-id` et `session-id` ne doivent pas contenir `..`, `?`, `#`, `%` ni de caractères de contrôle. `agent spawn` n’a pas de liste fixe d’identifiants d’agent ; le routage des modèles et des fournisseurs reconnaît `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` et `explore`, ainsi que des alias tels que `backend-engineer`, `qa-reviewer` et `research-explorer`.
- `--vendor` doit être un identifiant de fournisseur oma : `antigravity`, `claude`, `codex`, `commandcode`, `copilot`, `cursor`, `grok`, `hermes`, `kimi`, `kiro`, `opencode`, `pi`, `qwen` ou `zcode`. Le tableau ci-dessous couvre les huit fournisseurs que `--help` nomme.

**Comportement propre à chaque fournisseur :**

| Fournisseur | Commande | Indicateur d’auto-approbation | Indicateur de prompt |
|:-------|:--------|:-----------------|:-----------|
| antigravity | `agy` | `--dangerously-skip-permissions` | `-p` |
| claude | `claude` | (aucun) | `-p` |
| codex | `codex` | `--sandbox workspace-write` | (aucun ; le prompt est positionnel) |
| cursor | `cursor agent`, `cursor-agent` | propre au fournisseur | `-p` |
| opencode | `opencode` | propre au fournisseur | `-p` |
| qwen | `qwen` | `--yolo` | `-p` |
| grok | `grok` | propre au fournisseur | `-p` |
| pi | `pi` | supprimé en mode `--read-only` | le prompt est positionnel |

Ces valeurs par défaut peuvent être remplacées dans `.agents/skills/oma-orchestration/config/cli-config.yaml`.

Codex conserve son sandbox workspace-write. oma active l’accès réseau et ajoute la racine du projet, le répertoire d’état OMA (`~/.oma`) et les caches de gestionnaires de paquets existants comme répertoires accessibles en écriture. Codex garde `.agents/` en lecture seule ; oma n’y ouvre donc que `.agents/results` et `.agents/state`, où un agent écrit son rapport et ses notes. `oma update` remplace `cli-config.yaml` ; pour définir un mode durable, utilisez donc `OMA_CODEX_SANDBOX` : `read-only`, `workspace-write` (par défaut) ou `danger-full-access` (aucun sandbox et aucune approbation).

### agent status

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--project-root <path>` | Projet dont le registre des exécutions d’agents et les fichiers `.agents/state/memories/result-{agent}.md` sont lus. `-r` et `--root` ont été supprimés et échouent avec `Removed option -r. Use --project-root.` | Répertoire de travail courant |

La commande affiche une ligne `{agent-id}:{status}` par agent demandé. Pour chaque agent, elle utilise la première source qui existe :

```mermaid
flowchart TD
  start["agent status SESSION AGENT"] --> reg{"Run for this session and agent in the agent-run registry?"}
  reg -->|yes| regStatus["Registry status, downgraded to failed or stale"]
  reg -->|no| result{"result-AGENT.md exists?"}
  result -->|yes| legacy["legacy-STATUS, or unverified without a header"]
  result -->|no| statusFile{"subagent-SESSION-AGENT.status in the OS temp dir?"}
  statusFile -->|yes| exited["legacy-completed, or the status in the file"]
  statusFile -->|no| pidFile{"subagent-SESSION-AGENT.pid in the OS temp dir?"}
  pidFile -->|no| notFound["not-found"]
  pidFile -->|yes| alive{"Process alive?"}
  alive -->|yes| running["running"]
  alive -->|no| crashed["crashed"]
```

| État | Signification |
|:-------|:--------|
| `running`, `completed`, `partial`, `blocked`, `failed` | État enregistré dans le registre des exécutions d’agents |
| `failed` | Également signalé lorsqu’une exécution enregistrée est `running` mais que son processus d’exécution a disparu |
| `stale` | L’exécution enregistrée est `completed`, mais ses éléments de preuve de résultat ne sont plus valides |
| `legacy-<status>` | Aucune exécution enregistrée ; `result-{agent}.md` contient un en-tête `## Status: <status>` |
| `unverified` | Aucune exécution enregistrée ; `result-{agent}.md` n’a pas d’en-tête d’état |
| `legacy-completed` | Aucune exécution ni fichier de résultat ; le fichier `.status` de la session indique `completed` (toute autre valeur est affichée telle quelle) |
| `crashed` | L’ancien fichier PID pointe vers un processus arrêté |
| `not-found` | Aucune exécution, aucun fichier de résultat, d’état ou PID |

Consultez [Résultats d’agents et reprise](../guide/agent-results-and-resume.md) pour savoir comment les exécutions sont enregistrées.

### recap

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--window <period>` | Période au format `<n>h`, `<n>d` ou `<n>w` (par exemple `1d`, `3d`, `7d`, `2w`, `30d`). Les valeurs supérieures à 30 jours sont plafonnées à 30 jours avec un avertissement. Ignorée lorsque `--date` est défini. | `1d` |
| `--date <date>` | Date précise (`YYYY-MM-DD`). Prioritaire sur `--window`. | |
| `--since <date>` | Premier jour d’une période (`YYYY-MM-DD`) ; ne se combine pas avec `--window` ni `--date` | |
| `--until <date>` | Dernier jour de la période, inclus (`YYYY-MM-DD`) ; nécessite `--since` | aujourd’hui |
| `--tool <tools>` | Filtre les sessions par outil. Liste séparée par des virgules : `antigravity`, `claude`, `codex`, `cursor`, `grok`, `qwen`. | tous les outils |
| `--top <n>` | Affiche uniquement les N premiers projets/sujets du résumé. | sans limite |
| `--sort <metric>` | Trie les sessions par `count` ou `duration`. | `count` |
| `--mermaid` | Affiche un diagramme de Gantt Mermaid au lieu du résumé par défaut. `--json` est prioritaire. | `false` |
| `--graph` | Ouvre le graphe interactif dans le tableau de bord web (`/recap`). Prioritaire sur `--mermaid` et `--json`. | `false` |

### search

```text
oma search <subcommand> [...]
```

Chaque sous-commande `search` écrit du JSON sur stdout sans aucun indicateur ; `providers` et `web` acceptent aussi `--json`. Aucune n’accepte `--output`. `--pretty` ne modifie que l’indentation.

| Sous-commande | Options importantes |
|:-----------|:---------------|
| `providers` | `--json`, `--pretty` |
| `web <query>` | `--provider <id>`, `--limit <n>` (par défaut `10`), `--timeout <duration>` (par défaut `15s`), `--json`, `--pretty` |
| `fetch <url>` | `--only`, `--skip`, `--include-archive`, `--timeout <duration>` (par défaut `15s`), `--locale`, `--pretty` |
| `meta <url>` / `archive <url>` / `api fetch <url>` / `rss fetch <url>` | `--timeout <duration>` (par défaut `15s`), `--locale` (par défaut `en-US,en;q=0.9`), `--pretty` |
| `api search <query>` | `--platforms <list>`, `--timeout <duration>`, `--locale`, `--pretty` |
| `rss google <query>` | `--locale` (par défaut `en-US`) |
| `media <url>` | `--subs`, `--sub-lang <list>` (par défaut `en`), `--format <spec>`, `--timeout <duration>` (par défaut `30s`), `--pretty` |
| `code <query>` | `--host <github\|gitlab>` (par défaut `github`), `--language`, `--repo`, `--limit` (par défaut `20`), `--pretty` |
| `trust <domain>` | `--pretty` |
| `doctor` | aucune (exécute les contrôles binaires de Chrome / `python3 curl_cffi` / `yt-dlp` / `gh`) |

`search` utilise l’échelle de codes de sortie partagée ; voir [Codes de sortie](#exit-codes).

### image

```text
oma image <subcommand> [...]
```

Le format de sortie est contrôlé par chaque sous-commande via `--output <text|json>`.

`image generate` accepte :

| Option | Court | Description | Valeur par défaut |
|:-----|:------|:-----------|:--------|
| `--vendor <name>` | | `auto` \| `codex` \| `antigravity` \| `pollinations` \| `all`. `auto` utilise le premier fournisseur prêt, `all` les compare. | `image.default_vendor`, sinon `auto` |
| `--size <size>` | | `WxH` avec deux bords divisibles par 16, de 16 à 3840, rapport d’aspect 1:3–3:1, ou `auto`. | `image.default_size`, sinon `1024x1024` |
| `--quality <level>` | | `low` \| `medium` \| `high` \| `auto`. | `image.default_quality`, sinon `auto` |
| `--count <n>` | `-n` | Nombre d’images, 1..5. | `1` |
| `--output-dir <dir>` | | Répertoire de sortie. Doit se trouver dans `$PWD` sauf si `--allow-external-output` est défini. | `.agents/results/images/{timestamp}/` |
| `--allow-external-output` | | Autorise les chemins `--output-dir` hors de `$PWD`. | `false` |
| `--model <name>` | | Modèle du fournisseur `pollinations` ; `codex` et `antigravity` choisissent eux-mêmes le leur. | `flux` |
| `--timeout <duration>` | | Délai par image sous forme de durée. | `image.default_timeout_sec`, sinon `180` |
| `--reference <path>` | `-r` | Image de référence pour le transfert de style/sujet. Répétable (`-r a.png -r b.png`) ou séparée par des virgules. Validée selon la taille (≤5 Mo), le format (PNG/JPEG/GIF/WebP via octets magiques) et la quantité : `codex` en prend jusqu'à 5, `antigravity` jusqu'à 3. Davantage, ou une seule avec `pollinations`, est refusé avec le code de sortie 4. | |
| `--yes` | `-y` | Ignore l’invite de confirmation du coût. | `false` |
| `--no-prompt-in-manifest` | | Stocke le SHA256 du prompt au lieu du texte brut dans `manifest.json`. | `false` |
| `--dry-run` | | Affiche le plan et l’estimation du coût ; n’exécute rien. | `false` |
| `--output <format>` | | `text` \| `json`. | `text` |

`image edit <picture> <change...>` accepte `--vendor auto|codex|antigravity`, `--output-dir`, `--allow-external-output`, `--timeout`, `--yes`, `--no-prompt-in-manifest`, `--dry-run` et `--output` ; voir [Modifier une image](../guide/image-generation.md#editing-a-picture).

`image doctor` et `image vendor list` acceptent `--output <text|json>`. Utilisez `image vendor list` pour découvrir les fournisseurs ; l’ancienne graphie `image list-vendors` échoue.

### video

```text
oma video generate <brief...> [options]
oma video doctor [--output <format>] [--install|--upgrade|--install-mpt|--install-strudel]
oma video compose <run-dir> [--output <format>] [--refresh] [--offline]
oma video render <run-dir> [--output <format>]
oma video provider list [--output <format>]
```

`video generate` accepte les contrôles de planification et de capture `--mode`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor`, `--capture`, `--source`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` et `--capture-stop`. Il accepte aussi `--output-dir`, `--allow-external-output`, `--max-usd`, `--seed`, `--timeout`, `--script`, `--dry-run`, `--force`, `--yes`, `--output` et `--no-brief-in-manifest`. Une démonstration utilise un enregistrement fourni avec `--capture` ; `file` est la source par défaut, et `--source web --url <url>` ajoute seulement l’URL comme contexte. `--polish` fait passer la capture par la composition `Demo`, où les informations personnelles sont masquées ; sans cette option, le MP4 de sortie est la capture brute. Un rendu normal nécessite une composition écrite et un compositeur fonctionnel ; les remplacements sont limités au chemin de test `OMA_VIDEO_MOCK=1`.

`video doctor` signale ou installe la chaîne d’outils HyperFrames/MPT/Strudel. `compose` prépare le contrat de composition de l’exécution et `render` exécute le lint, produit le rendu et sonde la sortie. `provider list` signale l’état du fournisseur et de la clé. Consultez [Génération vidéo](../guide/video-generation.md) pour le manifeste d’exécution et la séquence de récupération.

### memory init

```text
oma memory init [--json] [--output <format>] [--force]
```

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--force` | Écrase les fichiers de schéma vides ou existants dans `.agents/state/memories/`. Sans cette option, les fichiers existants ne sont pas touchés. | `false` |

### verify

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

| Option | Court | Description | Valeur par défaut |
|:-----|:------|:-----------|:--------|
| `--workspace` | `-w` | Chemin vers le répertoire workspace à vérifier. | Répertoire de travail courant |
| `--session-id <id>` | | Sélectionne le plan de session et les rapports. Obligatoire lorsque plusieurs plans existent, sauf si un reçu d’exécution identifie la session. | |
| `--task-id <id>` | | Sélectionne la portée et le rapport d’une tâche. Nécessite `--session-id` ou `--run-id`. | |
| `--run-id <id>` | | Sélectionne le rapport d’exécution exact. Déduit la session et la tâche du reçu local ; en son absence, fournissez explicitement les deux identifiants. | |

**Types d’agents :** `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, ou le nom complet de l’agent (`db-engineer`).

`verify judge` vérifie que le rapport du juge `/oma-mode` pour `--session-id` est lié à un reçu d’exécution `judge` (ou `qa-reviewer`) indépendant ou à un repli inline consigné. Toute itération au-delà de la cinquième échoue. `--iteration <n>` sélectionne une itération du juge au lieu de la plus récente, et `--no-emit` supprime l’événement `gate.failed` en cas d’échec.

`verify reviews` vérifie que chaque revue que `.agents/results/reviews-{sessionId}.json` enregistre comme due a sa propre exécution de relecteur terminée. `--no-emit` supprime l’événement `gate.failed` en cas d’échec.

L’ancienne forme `oma verify <agent-type>` échoue ; utilisez `verify agent <agent-type>`.

---

## Codes de sortie {#exit-codes}

**Échelle partagée (`image`, `video`, `search`) :**

| Code | Signification |
|:-----|:--------|
| `0` | succès |
| `1` | erreur générique |
| `2` | bloqué, ou refus de sécurité du fournisseur |
| `3` | introuvable |
| `4` | entrée invalide |
| `5` | authentification requise, ou binaire du fournisseur non installé |
| `6` | délai dépassé |

**Propres à une commande :**

| Commande | Codes |
|:--------|:------|
| `doctor --json` | `0` aucun problème, `1` un ou plusieurs problèmes |
| `verify agent` | `0` tous les contrôles réussissent, `1` un contrôle a échoué ou le type d’agent est invalide, `2` workspace introuvable |
| `verify judge` | `0` rapport du juge lié à une exécution indépendante ou à un repli inline consigné, `1` non vérifié |
| `verify reviews` | `0` chaque revue due a sa propre exécution terminée, `1` non vérifié |
| `docs verify` | `1` références rompues trouvées |
| `vault get` | `1` nom de clé invalide, `2` entrée inexistante |

---

## Exemples pratiques {#practical-examples}

### Pipeline CI : mise à jour et vérification {#ci-pipeline-update-and-verify}

```bash
# Update in CI mode, then fail the job when doctor reports any issue
oma update --ci
oma doctor --json | jq -e '.ok' > /dev/null
```

### Exécution batch d’agents avec surveillance de l’état {#batch-agent-execution-with-status-monitoring}

```bash
# Choose the session ID first and pass it to both commands
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent spawn backend "Implement the auth API" "$SESSION_ID" -w ./apps/api &
oma agent spawn frontend "Build the login form" "$SESSION_ID" -w ./apps/web &
oma agent spawn mobile "Build the auth screens" "$SESSION_ID" -w ./apps/mobile &

# Check status every 5 seconds
watch -n 5 "oma agent status $SESSION_ID backend frontend mobile"
# Without `watch` (stock macOS), loop instead:
# while sleep 5; do oma agent status "$SESSION_ID" backend frontend mobile; done
```

### Nettoyage en CI après les tests {#cleanup-in-ci-after-tests}

```bash
# Clean up all orphaned processes without prompts
oma cleanup --json
```

### Vérification selon le workspace {#workspace-aware-verification}

```bash
# Verify each domain in its workspace
oma verify agent backend -w ./apps/api
oma verify agent frontend -w ./apps/web
oma verify agent mobile -w ./apps/mobile
```

### Retro avec comparaison pour les revues de sprint {#retro-with-comparison-for-sprint-reviews}

```bash
# Two-week sprint retro with comparison to previous sprint
oma retro 2w --compare
```

### Script complet de contrôle de santé {#full-health-check-script}

```bash
#!/usr/bin/env bash
set -euo pipefail

echo "=== oh-my-agent Health Check ==="

report="$(mktemp)"
# doctor exits 1 when it finds issues; keep the report and continue
oma doctor --json > "$report" || true

# Check CLI installations
jq -r '.clis[] | "\(.name): \(if .installed then "OK (\(.version // "unknown"))" else "MISSING" end)"' "$report"
jq -r '"Issues: \(.issues)"' "$report"

# Check auth status (an object of booleans keyed by github and each vendor ID)
oma auth status --json | jq -r 'to_entries[] | "\(.key): \(if .value then "authenticated" else "not authenticated" end)"'

echo "=== Done ==="
```

### Describe pour l’introspection des agents {#describe-for-agent-introspection}

```bash
# An AI agent can discover available commands
oma describe | jq '.command.subcommands[] | {name, description}'

# Get details about a specific command
oma describe "agent spawn" | jq '.command.options[] | {flags, description}'
```

---

## Registre public complet des options {#complete-public-option-registry}

Chaque ligne est un chemin de commande qui s’exécute seul ; les groupes qui ne font qu’afficher l’aide sont omis, et les indicateurs racine partagés sont décrits dans [Options globales](#global-options). Les valeurs par défaut figurent à côté de leur option. Lancez `oma describe "<path>"` pour obtenir le JSON complet d’un chemin.

:::note
Ce tableau est généré depuis `oma describe`. Ne le modifiez pas à la main : lancez `node apps/cli/scripts/generate-cli-reference.mjs` pour le régénérer, ou ajoutez `--check` pour échouer lorsqu’il est obsolète.
:::

<!-- oma:generated cli-registry:start -->

| Command | Arguments | Options | Description |
|:--|:--|:--|:--|
| `agent batch` | `<agent-id> <prompt-template>` | `--items <file>`, `--check <command>`, `--vendor <vendor>`, `--fallback-vendors <vendors>`, `--model-id <id>`, `--edit-only`, `--concurrency <count>` (default: `3`), `--max-attempts <count>` (default: `2`), `--session-id <id>`, `-w, --workspace <path>`, `--dry-run`, `--timeout-seconds <seconds>`, `--deadline <timestamp>` | Run one bounded agent session per worklist item until each item's check passes |
| `agent begin` | `<agent-id> <task-id> <session-id>` | `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--project-root <path>`, `-w, --workspace <path>` | Start an evidence-backed native agent run |
| `agent board` | `<action> [values...]` | `--board <name>`, `--actor <label>`, `--owner <label>`, `--note <text>`, `--json` | Use an available Qwen Agent Board alongside OMA run receipts |
| `agent context` | `<agent-id>` | `--project-root <path>`, `--difficulty <level>` (default: `Medium`) | Load graph-selected context for a native dispatch prompt |
| `agent finish` | `<run-id> <result-file>` | `--project-root <path>`, `--no-recheck` | Record a claim and decide about it: checks that are missing or out of date run first, so this can take as long as they do |
| `agent restore` | `<run-id> [files...]` | `--project-root <path>`, `--dry-run` | Bring delivered files back as the run claimed them, byte for byte: these files, or all of the run except those whose present content another accepted claim needs (JSON on stdout) |
| `agent resume` | `<session-id>` | `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--project-root <path>`, `--dry-run`, `--no-agents`, `--no-recheck`, `--rerun-failed`, `--max-attempts <count>` (default: `3`) | Decide about the tasks of a session: reuse current evidence, run the checks that are missing or out of date, and start an agent only for the rest |
| `agent review` | — | `--session-id <id>`, `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--vendor <vendor>`, `-p, --prompt <prompt>`, `-w, --workspace <path>`, `--no-uncommitted` | Run code review using external CLI (codex/claude/qwen/grok) |
| `agent spawn` | `<agent-id> <prompt> <session-id>` | `--resumed-from <run-id>`, `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--fallback-vendors <vendors>`, `--task-id <id>`, `--vendor <vendor>`, `-w, --workspace <path>`, `--isolation <mode>`, `--read-only`, `--edit-only`, `--model-id <id>`, `--no-recheck` | Spawn a subagent (prompt can be inline text or a file path) |
| `agent status` | `<session-id> [agent-ids...]` | `--project-root <path>` (default: current directory) | Check status of subagents |
| `agent verify` | `<run-id> [command...]` | `--timeout-seconds <seconds>`, `--deadline <timestamp>`, `--project-root <path>`, `--required`, `--affected <paths...>` | Execute verification argv after -- and record its real exit code (receipts as JSON on stdout, output of the checks on stderr) |
| `auth status` | — | `--json`, `--output <format>` | Check authentication status of all supported CLIs |
| `cleanup` | — | `--dry-run`, `--json`, `--output <format>` | Clean up orphaned subagent processes and temp files |
| `code check` | — | `--project <path>` (default: `apps/mobile`), `--dart-sdk <path>`, `--timeout <duration>` (default: `60s`), `--staged` | Analyze a Dart package with the project's Dart SDK |
| `code hotspots` | `[path]` | `--limit <n>` (default: `30`), `--json`, `--output <format>` | Rank the code files that change often and are complex |
| `code install` | — | — | Fetch the oma-code of this OMA version |
| `describe` | `[command-path]` | `--json` | Describe CLI commands as JSON for runtime introspection |
| `docs i18n` | — | `--json`, `--min-severity <level>` (default: `MEDIUM`) | Detect drift between source docs and their translations (web/docs and web/i18n/{lang}/... unless docs.i18n in oma-config.yaml names other places). Emits structural signals (line count, heading count, last-commit timestamp) per pair so the host LLM can decide which translations need a diff-sync patch. The CLI never edits translations. Exit code: 1 when there was nothing to compare. |
| `docs lint` | — | `--json`, `--locales <list>` | Lint translated docs for content-level anti-patterns (em-dashes in CJK targets, etc.). Complements `oma docs i18n` (structural drift) with style/anti-pattern checks per the oma-translation language profiles. The CLI never auto-fixes — it only reports issues for the host LLM to restructure. Reads the same translations as `oma docs i18n`. Exit code: 1 when there was nothing to check. |
| `docs migrate` | — | `--dry-run`, `--json` | Consolidate engineering decisions and result reports into their canonical directories |
| `docs sync` | `[diff-range]` | `--json` | Given a git diff, list docs that reference changed files. The host LLM (skill runtime) is expected to read this list plus the diff and propose patches per the SKILL.md contract — the CLI never auto-edits docs. Default diff-range: --cached (staged changes), fallback to HEAD~1..HEAD. |
| `docs verify` | `[path]` | `--json`, `--report-file <path>`, `--no-urls`, `--urls-sync` | Extract file, link, and script references from docs and report broken targets. Regenerates docs/generated/doc-refs.json as a side effect. Exit code: 0 = clean, 1 = broken refs found or nothing to check. URL link checking is delegated to `lychee` (install: brew install lychee). |
| `doctor` | — | `--profile`, `--json`, `--output <format>` | Check CLI installations, MCP configs, and skill status |
| `emit` | — | `--target <target>` (default: `all`), `--output-dir <path>` (default: `.`), `--json`, `--output <format>` | Emit standards-conformant artifacts from the .agents/ SSOT (Agent Skills spec, Agent Plugins package, Claude Code plugin marketplace, Pi package, Antigravity/Grok/ZCode/Kimi plugin manifests, AGENTS.md, apps/cli/AGENTS.md) |
| `explain components` | `[name]` | `--json`, `--output <format>` | List the components a draft can use, or print one component's syntax |
| `explain lint` | `[file]` | `--style <level>`, `--lang <code>`, `--json`, `--output <format>` | Check the prose of a draft (file or stdin) without rendering |
| `explain patch` | `<html> [file]` | `--panel <id>`, `--open`, `--json`, `--output <format>` | Replace one panel of a rendered page from its embedded draft (new panel from file or stdin) |
| `explain render` | `[file]` | `--output-file <path>`, `--template <name>`, `--theme <name>`, `--mode <mode>`, `--style <level>`, `--lang <code>`, `--open`, `--json`, `--output <format>` | Render a Markdown draft (file or stdin) into one self-contained HTML explanation |
| `explain validate` | `[file]` | `--input-dir <path>`, `--output <format>` (default: `concise`), `--report-file <path>`, `--json` | Validate self-contained explain HTML report artifacts |
| `goal cycle` | — | `--session-id <id>`, `--task-id <id>`, `--max <n>` (default: `2`), `--json`, `--output <format>` | Tell whether a review round is left, counted from the run receipts of that review |
| `goal set` | — | `--workflow <name>`, `--session-id <id>`, `--gate <keyword>`, `--budget-minutes <n>`, `--end <status>`, `--reason <text>`, `--description <text>`, `--json`, `--output <format>` | Attach a goal contract (deterministic stop gate / wall-clock budget) to an active persistent workflow |
| `goal status` | — | `--workflow <name>`, `--session-id <id>`, `--check-fresh`, `--json`, `--output <format>` | Show the latest gate pass for an OMA session |
| `help` | — | — | Show help information |
| `home` | — | `--json`, `--output <format>` | Inspect and migrate OMA global storage |
| `home migrate` | — | `--dry-run`, `--json`, `--output <format>` | Copy legacy OMA global files; preserve originals |
| `hook probe` | — | `--vendor <list>`, `--output <format>` (default: `text`), `--hooks-dir <dir>` | Probe per-vendor L1 hook compatibility and print a matrix |
| `hook run` | — | `--vendor <v>`, `--event <e>`, `--matcher <m>`, `--background`, `--raw` | Dispatch a vendor hook event through the centralised oma hook router |
| `image doctor` | — | `--output <format>` (default: `text`) | Show per vendor whether it is ready, what it can do and what a picture costs |
| `image edit` | `<picture> <change...>` | `--vendor <name>`, `--output-dir <path>`, `--allow-external-output`, `--timeout <duration>`, `-y, --yes`, `--no-prompt-in-manifest`, `--dry-run`, `--output <format>` (default: `text`) | Change one thing in a picture with codex or antigravity; the original stays as it is |
| `image generate` | `<prompt...>` | `--vendor <name>`, `--size <size>`, `--quality <level>`, `-n, --count <n>`, `--output-dir <path>`, `--allow-external-output`, `--model <name>`, `--timeout <duration>`, `-r, --reference <path>`, `-y, --yes`, `--no-prompt-in-manifest`, `--dry-run`, `--output <format>` (default: `text`) | Generate images via codex (your ChatGPT plan), antigravity (`agy` CLI, free with Gemini Code Assist sign-in), or pollinations (API key, paid from its pollen balance) |
| `image vendor list` | — | `--output <format>` (default: `text`) | List registered vendors and supported models |
| `install` | — | `--target <name>`, `--workflows-dir <path>`, `--preset <name>`, `--web-search <provider>`, `--code-intelligence <provider>`, `--semantic-memory <provider>`, `--honcho-url <url>`, `--honcho-workspace <id>` | Install oh-my-agent skills and configurations |
| `intel suggest` | — | `--config <path>`, `--topic <topic>`, `--target <target>`, `--repos <repos>`, `--since <window>`, `--last-commits <n>`, `--output-dir <path>`, `--dry-run`, `--fixture <path>`, `--create-issue`, `--base-repo <owner/name>`, `--yes`, `--json`, `--output <format>` | Suggest high-value product work from market/code intelligence |
| `link` | `[vendors...]` | `--dry-run` | Regenerate vendor files (.claude/, .cursor/, etc.) from .agents/ SSOT |
| `market detect-trap` | `<topic>` | `--force` | Preflight check that refuses keyword-trap queries |
| `market resolve` | — | `--refresh`, `--offline`, `--json`, `--output <format>` | Report the installed last30days engine oma will run (pin or skills-CLI install) and the Python it uses |
| `market run` | `[args...]` | — | Run the last30days engine (scripts/last30days.py) with the given arguments; --save-dir defaults to market.save_dir |
| `market update` | — | `-y, --yes`, `--json`, `--output <format>` | Install the last30days version that OMA has reviewed, or move an installed one to it (bunx skills add) |
| `memory daemon restart` | — | `--port <port>` (default: `3111`), `--dry-run`, `--json`, `--output <format>` | Restart the OMA-owned AgentMemory daemon |
| `memory daemon start` | — | `--port <port>` (default: `3111`), `--dry-run`, `--json`, `--output <format>` | Start AgentMemory in the background |
| `memory daemon status` | — | `--json`, `--output <format>` | Show daemon status |
| `memory daemon stop` | — | `--dry-run`, `--json`, `--output <format>` | Stop the OMA-owned AgentMemory daemon |
| `memory gc` | — | `--scope <scope>` (default: `all`), `--keep <count>`, `--max-age <duration>`, `--dry-run`, `--json`, `--output <format>` | Garbage-collect project-local memory: prune old L1 sessions, the file copies and snapshots of their agent runs, and ephemeral Serena files |
| `memory hub scope` | — | `--namespace <id>`, `--json`, `--output <format>` | Preview an exact local binding and its shared work scope |
| `memory hub serve` | — | — | Run the private handoff gateway on loopback |
| `memory hub sync` | — | `--target <id>`, `--recover`, `--confirm-close <revision>`, `--json`, `--output <format>` | Exchange queued summaries and refresh the advisory cache |
| `memory import` | — | `--source <source>` (default: `all`), `--since <since>` (default: `30d`), `--dry-run`, `--force-partial`, `--json`, `--output <format>` | Import vendor conversation history into AgentMemory |
| `memory init` | — | `--force`, `--json`, `--output <format>` | Initialize the coordination store in .agents/state/memories |
| `memory keys` | — | `--kind <kind>` (default: `connection`), `--profile <name>` (default: `oma`), `--key-env <name>` (default: `LLM_OPENAI_API_KEY`), `--from-env <name>`, `--dry-run`, `--json`, `--output <format>` | Configure Honcho connection or local embedding credentials |
| `memory maintain` | `<action>` | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Maintain AgentMemory local storage: backup, prune, vacuum |
| `memory maintain backup` | — | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Back up AgentMemory local storage |
| `memory maintain prune` | — | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Delete AgentMemory backups beyond --keep |
| `memory maintain vacuum` | — | `--keep <count>` (default: `5`), `--dry-run`, `--json`, `--output <format>` | Run SQLite VACUUM on AgentMemory storage |
| `memory retry drain` | — | `--dry-run`, `--json`, `--output <format>` | Drain queued semantic-memory deliveries |
| `memory service install` | — | `--port <port>` (default: `3111`), `--dry-run`, `--json`, `--output <format>` | Install AgentMemory launchd/systemd service integration |
| `memory service uninstall` | — | `--dry-run`, `--json`, `--output <format>` | Uninstall AgentMemory launchd/systemd service integration |
| `memory setup` | — | `--endpoint <url>`, `--port <port>`, `--install`, `--start`, `--dry-run`, `--json`, `--output <format>` | Prepare AgentMemory endpoint configuration |
| `memory status` | — | `--json`, `--output <format>` | Show selected semantic-memory provider health |
| `memory upgrade` | — | `--port <port>`, `--dry-run`, `--json`, `--output <format>` | Stop, backup, upgrade, restart, and health-check AgentMemory |
| `model check` | — | `--json`, `--fail-on-drift`, `--owner <name>`, `--probe` | Check model registry against live vendor model lists |
| `model probe` | `<slug>` | `--json`, `--timeout <duration>` | Probe a model slug against its vendor CLI to verify it is accepted |
| `model propose` | — | `--json`, `--owner <name>`, `--write`, `--timeout <duration>` | Run model:check --probe internally and generate an oma-config `models:` patch for accepted candidates |
| `profile create` | `<slot>` | `--json`, `--output <format>` | Create a local profile |
| `profile list` | — | `--json`, `--output <format>` | List local profiles |
| `profile run` | `<slot> <command> [args...]` | — | Run one command with OMA_PROFILE set for the child process |
| `profile show` | `[slot]` | `--json`, `--output <format>` | Show a local profile |
| `profile use` | `<slot>` | `--shell <shell>`, `--json`, `--output <format>` | Print shell code to activate an existing profile |
| `recap` | — | `--window <period>`, `--date <date>`, `--since <date>`, `--until <date>`, `--tool <tools>`, `--top <n>`, `--sort <metric>` (default: `count`), `--mermaid`, `--graph`, `--json`, `--output <format>` | Recap AI tool conversation history |
| `retro` | `[window]` | `--compare`, `--json`, `--output <format>` | Engineering retrospective with metrics & trends |
| `run merge` | — | `--session-id <id>`, `-y, --yes`, `--json`, `--output <format>` | Commit and merge the finished tasks of a plan into the current branch, then run its checks |
| `run worktrees` | — | `--session-id <id>`, `--task-id <ids...>`, `--json`, `--output <format>` | Give each task of a plan that can start a folder and a branch of its own |
| `schedule create` | `<agent-id> <prompt>` | `--cron <expr>`, `--every <phrase>`, `--vendor <vendor>`, `-w, --workspace <path>`, `--once`, `--expires-after <duration>`, `--env <keys>`, `--dry-run`, `--accept-rounded` | Register a scheduled agent job |
| `schedule delete` | `<id>` | — | Remove a scheduled job from manifest and OS scheduler |
| `schedule list` | — | `--json`, `--output <format>` | List scheduled jobs with OS drift state (synced/stale/missing-in-os/orphan-in-os), grouped by project |
| `schedule run` | `<id>` | `--oma-home <path>`, `--oma-state-home <path>`, `--registration <identity>` | Execute a scheduled job by id (invoked by OS scheduler; not normally called directly) |
| `schedule sync` | — | `--prune` | Re-sync manifest → OS scheduler (registers missing jobs, rewrites stale commands). Use --prune to remove orphan OS jobs. |
| `scholar cite` | `<id>` | `--style <style>` (default: `bibtex`) | Reference entry for a DOI or arXiv:&lt;id&gt;, from the record doi.org holds |
| `scholar get` | `<id>` | `--section <name>` | Fetch a sidecar (knows record_id) or work metadata (W-id, DOI, arXiv:&lt;id&gt;, CorpusId:&lt;n&gt;, S2 paperId) |
| `scholar lint` | `<file>` | `--lenient`, `--fail-on-warning` | Validate a .knows.yaml or .knows.json sidecar (v0.9.0) |
| `scholar resolve` | `<query...>` | — | Find best paper match across knows.academy, OpenAlex, Semantic Scholar |
| `scholar search` | `<query...>` | `--limit <n>` (default: `10`), `--year-min <year>`, `--always-fallback` | Search papers (knows.academy + OpenAlex; Semantic Scholar when OpenAlex has none) |
| `search api fetch` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fetch a URL through its matched platform API |
| `search api search` | `<query>` | `--platforms <list>`, `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fan-out keyword search across platforms that support it |
| `search archive` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fetch via AMP / archive.today / Wayback |
| `search code` | `<query>` | `--host <github\|gitlab>` (default: `github`), `--language <lang>`, `--repo <owner/repo>`, `--limit <n>` (default: `20`), `--pretty` | Search code via gh / glab |
| `search doctor` | — | — | Check dependencies (Chrome, python3 curl_cffi, yt-dlp, gh) |
| `search fetch` | `<url>` | `--only <strategies>`, `--skip <strategies>`, `--include-archive`, `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Fetch URL via auto-escalating strategy pipeline |
| `search media` | `<url>` | `--subs`, `--sub-lang <list>` (default: `en`), `--format <spec>`, `--timeout <duration>` (default: `30s`), `--pretty` | Extract media metadata via yt-dlp (1858 sites) |
| `search meta` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Extract OGP / JSON-LD / Schema.org from URL |
| `search providers` | — | `--json`, `--pretty` | List registered search providers and inspect selection without network calls |
| `search rss fetch` | `<url>` | `--timeout <duration>` (default: `15s`), `--locale <value>` (default: `en-US,en;q=0.9`), `--pretty` | Discover and parse RSS/Atom feed for a URL |
| `search rss google` | `<query>` | `--locale <value>` (default: `en-US`) | Build Google News RSS URL for a query |
| `search trust` | `<domain>` | `--pretty` | Resolve trust level / score for a domain |
| `search web` | `<query>` | `--provider <id>`, `--limit <n>` (default: `10`), `--timeout <duration>` (default: `15s`), `--json`, `--pretty` | Search with the selected web provider (Brave and Exa have CLI adapters) |
| `skill audit` | — | `--json`, `--output <format>` | Check frontmatter description similarity between installed skills |
| `skill eval` | — | `--skill <id>`, `--mock`, `--live`, `--against <path>`, `--record`, `--yes`, `--task-dir <path>`, `--max-tasks <n>`, `--trials <n>`, `--require-coverage`, `--neg-transfer`, `--routing`, `--json`, `--output <format>` | Measure per-skill utility lift (treatment vs baseline on held-out tasks) |
| `skill lint` | — | `--skill <id>`, `--json`, `--output <format>` | Detect per-skill authoring smells (frontmatter, structure, broken refs) |
| `slide asset fetch-video` | `<url>` | `--workspace <path>`, `--output-name <name>` | Download video via yt-dlp into ./assets/ and print local ref |
| `slide bundle` | — | `--workspace <path>`, `--output-file <path>`, `--inline-fonts` | Merge per-slide files into a single self-contained .html deliverable |
| `slide create` | — | `--output-dir <path>` (default: `my-deck`), `--force` | Scaffold a new slide working directory with starter HTML, assets/, and meta.json |
| `slide doctor` | — | — | Probe required deps (chrome, puppeteer-core) and optional deps (yt-dlp, pptxgenjs) |
| `slide edit` | — | `--workspace <path>`, `--port <n>` (default: `0`) | Open browser bbox editor (node:http server at 127.0.0.1, dispatches to oma agent runner) |
| `slide export pdf` | — | `--workspace <path>`, `--output-file <path>` | Export slides to PDF via puppeteer-core |
| `slide export png` | — | `--workspace <path>`, `--output-dir <path>`, `--resolution <res>` (default: `1080p`) | Export each slide as a PNG image via puppeteer-core |
| `slide export pptx` | — | `--workspace <path>`, `--output-file <path>`, `--pictures-only` | [EXPERIMENTAL] Export to PPTX: text that can be edited above a picture of each slide |
| `slide import pptx` | `<file>` | `--workspace <path>` | Import a .pptx file into slide fragments via officeparser (bunx, best-effort) |
| `slide preview` | — | `--workspace <path>` | Build viewer.html (deck-stage web component + speaker-notes panel, toggle with `n`) |
| `slide style get` | `<slug>` | `--refresh` | Print one style: a vendored preset, or a bold template's design.md at its pinned commit (cached for offline use) |
| `slide style list` | — | — | Print every style on one line: color scheme, mood, what it suits and what it does not |
| `slide style preview` | `<slug>` | — | Print the colors and fonts of a style |
| `slide validate` | — | `--workspace <path>`, `--output <format>` (default: `concise`), `--slide <file>`, `--report-file <path>` | Geometric quality gate — renders slides via puppeteer-core and checks overflow/overlap/font-size |
| `stack detect` | `[dir]` | `--json`, `--output <format>` | List the backend, frontend and mobile parts of a project from its manifests; reads only |
| `star` | — | — | Star oh-my-agent on GitHub |
| `state activate` | `<session-id>` | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Set the active session for a category |
| `state archive` | — | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Move inactive terminal sessions to the state archive |
| `state decisions list` | `[workflow]` | `--agent <id>`, `--json`, `--output <format>` | List workflow checkpoints or available agent decision subjects |
| `state emit` | `<kind> [payload]` | `--session-id <id>`, `--category <category>` (default: `main`), `--vendor <vendor>`, `--vendor-sid <vendorSid>`, `--parent-event-id <eventId>`, `--causality-key <key>`, `--ts <iso>`, `--no-mirror`, `--json`, `--output <format>` | Append an OMA L1 workflow event |
| `state get` | `<sid>` | `--json`, `--output <format>` | Inspect one OMA L1 session by ID |
| `state inject-log get` | `<session-id> <file>` | `--json`, `--output <format>` | Print one inject audit log entry for a session |
| `state inject-log list` | `<sid>` | `--entry <file>`, `--json`, `--output <format>` | List or view per-boundary inject audit logs |
| `state list` | — | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Inspect OMA L1 workflow state |
| `state migrate` | — | `--runtime`, `--include-active`, `--dry-run`, `--json`, `--output <format>` | Migrate project state to the home profile |
| `state purge` | — | `--category <category>` (default: `main`), `--archived`, `--all-projects`, `--project <project>`, `--search <text>`, `--older-than <duration>` (default: `90d`), `--dry-run`, `--json`, `--output <format>` | Delete inactive sessions older than --older-than |
| `state repair` | — | `--dry-run`, `--json`, `--output <format>` | Repair OMA L1 workflow state files |
| `state summary` | `[sid]` | `--category <category>` (default: `main`), `--json`, `--output <format>` | Export a session summary to the coordination store |
| `state sync-views` | — | `--session-id <id>`, `--json`, `--output <format>` | Project L1 workflow events and agent-run receipts into coordination Markdown views |
| `state trajectory` | `[sid]` | `--category <category>` (default: `main`), `--open`, `--width <columns>`, `--sequence`, `--ascii`, `--json`, `--output <format>` | Show a session trajectory: L1 events joined with vendor transcripts |
| `state verify` | — | `--workflow <workflow>`, `--checkpoint <checkpoint>`, `--instance <id>`, `--session-id <id>`, `--category <category>` (default: `main`), `--no-emit-missing`, `--json`, `--output <format>` | Verify that a workflow checkpoint, or a whole run, has its decisions |
| `stats get` | — | `--json`, `--output <format>` | View productivity metrics |
| `stats reset` | — | `--json`, `--output <format>` | Reset productivity metrics data |
| `test-smells` | `[files...]` | `--base <ref>`, `--project-root <path>` (default: `.`), `--options <json>`, `--explain [smells...]`, `--json`, `--output <format>` | Find test smells in Vitest, pytest and Dart tests with oma-code |
| `uninstall` | — | `--target <name>`, `--workflows-dir <path>`, `--dry-run`, `-y, --yes` | Remove oh-my-agent's owned files (preserves oma-config.yaml, mcp.json, and user-authored skills) |
| `update` | — | `-f, --force`, `--with-new-skills`, `--ci`, `-y, --yes`, `--allow-downgrade`, `--all`, `--vendor <vendors>`, `--preset <name>` | Update skills to latest version from registry |
| `update mcp` | — | `-y, --yes`, `--ci`, `--all`, `--vendor <vendors>`, `--preset <name>` | Choose browsers and sync the configured code-intelligence MCP server |
| `vault delete` | `<name>` | — | Remove a secret from the keychain and the index |
| `vault get` | `<name>` | — | Print stored value to stdout (for: export KEY=$(oma vault get &lt;name&gt;)) |
| `vault list` | — | `--json` | List stored secret names (values never displayed) |
| `vault store` | `<name>` | `--value <value>` | Store a secret under &lt;name&gt; (interactive password prompt) |
| `verify agent` | `<agent-type>` | `-w, --workspace <path>` (default: current directory), `--session-id <id>`, `--task-id <id>`, `--run-id <id>`, `--json`, `--output <format>` | Run the check battery on one agent's output. Roles: architecture, design, qa, judge, pm, engineer, backend, frontend, mobile, db, debug, refactor, docs, tf-infra, explore (or the full agent name, such as db-engineer) |
| `verify judge` | — | `--session-id <id>`, `--iteration <n>`, `--no-emit`, `--json`, `--output <format>` | Check that the /oma-mode judge report is bound to an independent judge run |
| `verify reviews` | — | `--session-id <id>`, `--no-emit`, `--json`, `--output <format>` | Check that each due /ultrawork review has a reviewer run of its own |
| `version` | — | — | Show version number |
| `video compose` | `<runDir>` | `--output <format>` (default: `text`), `--refresh`, `--offline` | Scaffold the run's Hyperframes project on the latest toolchain + heygen-com/hyperframes; prints the authoring contract |
| `video doctor` | — | `--output <format>` (default: `text`), `--install`, `--upgrade`, `--install-mpt`, `--install-strudel` | Check video provider and compositor readiness |
| `video generate` | `<brief...>` | `--mode <mode>`, `--aspect <aspect>`, `--locale <lang>`, `--captions <style>`, `--visual <mode>`, `--voice <profile>`, `--music <mode>`, `--duration <sec>`, `--compositor <name>`, `--capture <path>`, `--source <kind>` (default: `file`), `--url <url>`, `--device <name>`, `--ready-selector <css>`, `--show-cursor`, `--polish`, `--capture-timeout <sec>`, `--capture-stop <mode>`, `--output-dir <path>`, `--allow-external-output`, `--max-usd <n>`, `--seed <n>`, `--timeout <duration>`, `-y, --yes`, `--force`, `--dry-run`, `--script <path>`, `--output <format>` (default: `text`), `--no-brief-in-manifest` | Generate a video run directory from a brief |
| `video provider list` | — | `--output <format>` (default: `text`) | List video providers and availability |
| `video render` | `<runDir>` | `--output <format>` (default: `text`) | Re-render a run directory from render-spec.json |
| `visualize` | — | `--focus <node-or-path>`, `--affected <paths...>`, `--json`, `--output <format>` | Visualize project structure as a dependency graph |
| `voice say` | `<text...>` | `--profile <name>`, `--output-file <file>`, `--language <code>`, `--engine <engine>`, `--force`, `--no-manifest` | Write the text as speech to a WAV file; plays nothing |
| `voice transcribe` | `<file>` | `--output-file <file>`, `--language <code>`, `--model <size>`, `--force` | Write what is said in an audio file to a Markdown file |

<!-- oma:generated cli-registry:end -->

---

## Voir aussi {#see-also}

- [Commandes CLI](./commands.md) : comportement et exemples par commande.
- Les fichiers de règles des fournisseurs (`.cursor/rules`, ...) sont régénérés par [`oma link <vendor>`](./commands.md#link), et non par une commande `export` distincte.
- [Référence de configuration](../guide/configuration-reference.md) : les clés de configuration que ces indicateurs remplacent.
- [Mises à jour automatisées](../guide/automated-updates.md) : exécuter `oma update` depuis la GitHub Action.
- [Installation globale](../guide/global-install.md) : racines d’installation du projet et globale.
- [Dépannage](../guide/troubleshooting.md)
