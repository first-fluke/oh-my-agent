---
title: Exécution parallèle
description: Exécuter plusieurs rôles de dispatch OMA en parallèle avec la syntaxe CLI actuelle, les fichiers de tâches, le mode inline, l’isolation des workspaces, la résolution du modèle et du fournisseur, la surveillance, les identifiants de session et les stratégies de récupération.
---

# Exécution parallèle

oh-my-agent permet d’exécuter plusieurs agents spécialisés simultanément. Pendant qu’un agent backend implémente une API, un agent frontend crée l’interface et un agent mobile construit les écrans de l’application ; l’orchestrateur coordonne leur travail à l’aide d’un état d’exécution et de reçus durables.

---

## oma agent spawn : lancer un agent {#agentspawn-single-agent-spawning}

### Syntaxe de base

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Paramètres

| Paramètre | Requis | Description |
|-----------|--------|-------------|
| `agent-id` | Oui | Rôle de dispatch canonique : `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` ou `explore` |
| `prompt` | Oui | Description de la tâche (chaîne entre guillemets ou chemin vers un fichier de prompt) |
| `session-id` | Oui | Regroupe les agents qui travaillent sur une même fonctionnalité. Format : `YYYYMMDD-HHmmss` ou toute chaîne unique. |
| `options` | Non | Voir la table des options ci-dessous |

### Options

| Option | Court | Description |
|--------|-------|-------------|
| `--workspace <path>` | `-w` | Répertoire de travail de l’agent. L’agent ne modifie que les fichiers de ce répertoire. |
| `--vendor <vendor>` | | Remplace le fournisseur CLI pour ce lancement (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` ou `pi`). |
| `--resumed-from <run-id>` | | Lie une reprise au run précédent étayé par des preuves. |
| `--fallback-vendors <vendors>` | | Fournisseurs de repli dans l’ordre lorsque le fournisseur principal ne peut pas s’exécuter. |
| `--task-id <id>` | | Lie le lancement à une tâche du plan de session. |
| `--isolation <mode>` | | `worktree` crée un worktree Git séparé dans le répertoire temporaire des worktrees OMA. Le worktree reste disponible, avec les changements non commités de l’agent, pour les relire, les commiter et les fusionner ou les supprimer. |
| `--read-only` | | Pour un relecteur : l'agent ne modifie aucun fichier et sa réponse est enregistrée comme rapport. |
| `--edit-only` | | Approuve les modifications de fichiers et rien d'autre. L'agent n'exécute aucune commande ; le parent lance donc les vérifications. Un fournisseur dépourvu d'un tel mode refuse le lancement. |
| `--model-id <id>` | | Exécute sur ce modèle, écrit tel que la CLI cible l'attend. Remplace le plan configuré pour ce lancement, y compris son niveau d'effort et sa route de fournisseur. |

`--read-only`, `--edit-only` et aucun des deux sont les trois niveaux de permissions d'un lancement. Sans aucun des deux, l'agent tourne avec l'option d'approbation automatique du fournisseur.

| Fournisseur | `--edit-only` transmet | Effet |
|-------------|------------------------|-------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Les modifications s'appliquent ; le shell est indisponible |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Les modifications s'appliquent ; le shell est refusé |
| Antigravity | `--mode accept-edits` | Les modifications s'appliquent ; le shell est refusé |
| Qwen Code | `--approval-mode auto-edit` | Les modifications s'appliquent ; le shell est indisponible. Qwen réinitialise le mode dans un dossier auquel il ne fait pas confiance |
| Kiro | `--trust-tools=fs_read,fs_write` | Les modifications s'appliquent ; le shell est refusé |
| Codex | `--sandbox workspace-write` | Codex n'a pas de règle par outil : le shell tourne dans le bac à sable, les écritures restent dans le workspace et le réseau est coupé |
| pi | `--exclude-tools bash,powershell` | Les outils shell sont retirés |
| Cursor, OpenCode, Kilo, Kimi | (aucun) | Refusé sauf si `vendors.<id>.edit_only_flag` indique une restriction |

Les six premières lignes ont été testées sur les CLI installées le 2026-11-16 (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor est refusé car son outil shell s'est exécuté sans `--force`, avec comme sans `--sandbox enabled`. Les règles d'autorisation utilisateur propres au fournisseur continuent de s'appliquer en plus de ces options.

### Exemples

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## Lancement parallèle avec des processus en arrière-plan

Pour exécuter plusieurs agents simultanément, utilisez des processus shell en arrière-plan :

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

Le `&` lance chaque agent en arrière-plan. `wait` bloque jusqu’à la fin de tous les processus.

### Motif tenant compte des workspaces {#workspace-aware-pattern}

Attribuez toujours des workspaces séparés aux agents parallèles afin d’éviter les conflits de fichiers :

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch : une session par élément de la liste {#agentbatch-worklist}

Utilisez un lot lorsque de nombreux éléments ont la même forme, comme des fichiers à traduire ou des modules à migrer. Chaque élément est terminé lorsqu'une commande le dit, pas lorsqu'un agent le dit.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` est un fichier contenant un élément par ligne (`-` lit stdin). Les lignes vides et les commentaires `#` sont ignorés, et les doublons sont supprimés.
- `--check` est une commande qui se termine avec 0 lorsqu'un élément est prêt. `{item}` est remplacé par l'élément dans chaque argument ; la commande s'exécute sans shell.
- `<prompt-template>` est un fichier contenant `{item}`. Chaque session reçoit le modèle rendu, la commande de vérification et la sortie actuelle de la vérification.

Le lot exécute d'abord la vérification pour chaque élément et ignore ceux qui réussissent. Chaque élément restant reçoit une session d'agent par tentative, et le parent relance la vérification après la session. Une sortie propre de l'agent ne compte pas : seule la vérification compte. Relancer la même commande reprend le lot, car la vérification décide ce qu'il reste à faire.

| Option | Description |
|--------|-------------|
| `--vendor <vendor>` | Fournisseur CLI pour tous les éléments |
| `--fallback-vendors <vendors>` | Fournisseurs vers lesquels basculer, dans l'ordre, lorsque le fournisseur courant échoue à répétition |
| `--model-id <id>` | Modèle pour le fournisseur principal ; les fournisseurs de repli utilisent leur propre configuration |
| `--edit-only` | Approuver les modifications de fichiers et rien d'autre |
| `--concurrency <count>` | Sessions simultanées (par défaut 3) |
| `--max-attempts <count>` | Sessions par élément avant de le signaler en échec (par défaut 2) |
| `--dry-run` | Exécuter les vérifications et indiquer ce qui serait lancé |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Même sens que pour `oma agent spawn` |

Une panne fournisseur est un lancement qui se termine avec un code autre que 0 ou 3, ce qui signifie que la CLI du fournisseur elle-même a échoué (quota, authentification, plantage). Elle ne consomme pas de tentative. Après deux pannes fournisseur consécutives, le lot passe au fournisseur de repli suivant ; s'il n'en reste plus, il s'arrête et signale les éléments restants comme `not-run`, afin de ne pas envoyer le reste de la liste à un fournisseur épuisé.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

Le rapport est écrit dans `.agents/results/batch-<timestamp>/report.json` avec une entrée par élément : `already-passing`, `fixed`, `failed` ou `not-run`. La commande se termine avec 1 si au moins un élément est `failed` ou `not-run`.

---

## Configuration multi-CLI

oh-my-agent route chaque agent vers le CLI approprié via `model_preset` dans `.agents/oma-config.yaml`. Choisissez un preset intégré pour votre fournisseur et, si nécessaire, surchargez individuellement les agents.

### Exemple de configuration

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Presets intégrés : `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` et `mixed`. Voir [Modèles par agent](../guide/per-agent-models.md) pour la configuration.

### Résolution du fournisseur

Lorsque `oma agent spawn` détermine le CLI à utiliser :

| Priorité | Source | Exemple |
|----------|--------|---------|
| 1 (la plus haute) | flag `--vendor` | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | surcharge `agents:` dans `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | valeurs par défaut des agents du `model_preset` actif | recherche du preset pour le rôle |

Le flag `--vendor` est toujours prioritaire. En son absence, le système vérifie les surcharges `agents:`, puis les valeurs du preset, puis le CLI de repli configuré. Avec `model_preset: auto`, les réglages natifs du runtime courant fournissent le modèle.

---

## Dans Orca {#inside-orca}

Dans [Orca](https://github.com/stablyai/orca), oma conserve le contenu d’une exécution (rôles, plans, règles de revue et de juge, reçus de preuve) et Orca exécute les workers. Une session compte comme session Orca lorsque son environnement contient `ORCA_CLI_COMMAND` ou `ORCA_TERMINAL_HANDLE`, qu’Orca définit pour chaque agent qu’il lance. Aucune clé de configuration oma ne sélectionne ce chemin.

| Quoi | Hors d’Orca | Dans Orca |
|---|---|---|
| Dispatch | Sous-agent natif quand le fournisseur correspond, sinon `oma agent spawn` | Chaque agent est un worker Orca : `orca orchestration worker-start --agent <vendor>`, avec `--model` et `--effort` quand la configuration fixe un modèle. Tout fournisseur installé dans Orca peut exécuter un rôle |
| État des tâches | Fichiers `task-board-*.md` et `progress-*.md` | Tâches Orca créées avec `orca orchestration task-create --deps` |
| Attente | Notifications de fin, ou interrogation de `oma agent status` et des fichiers de progression | Le coordinateur termine son tour ; Orca le réveille quand un worker envoie `worker_done` ou pose une question. Aucune interrogation |
| Arrêts prématurés | Le hook Stop renvoie un workflow persistant au travail | Le hook Stop n’intervient pas, car il ne voit pas les workers. Si le coordinateur s’arrête trop tôt, dites-lui de continuer |
| Preuves | Reçus `oma agent begin`/`verify`/`finish` | Inchangé. Chaque worker exécute lui-même ces commandes, et le reçu enregistre le fournisseur du worker |
| Relecteurs en lecture seule | `oma agent spawn --read-only` | Par consigne uniquement : la spécification du worker indique « do not edit files » |
| Plafonds de coût et de temps | `session.quota_cap`, `session.execution` | Non appliqués. Les deux ne comptent que les exécutions `oma agent spawn` |
| Planifications | `oma schedule` | `orca automations` ; `oma schedule` affiche une indication qui y renvoie |

Deux choses restent sur `oma agent spawn` dans Orca : les listes de travail `oma agent batch` et les agents sous `model_preset: free`, car le routage FreeLLMAPI n’existe que dans le chemin de spawn.

L’agent lit la procédure des workers depuis `orca skills get orchestration` à l’exécution ; il suit donc la version d’Orca installée. La règle elle-même se trouve dans `.agents/skills/_shared/core/dispatch.md`.

---

## Méthodes de lancement propres aux fournisseurs

Le mécanisme de lancement dépend de l’IDE ou du CLI :

| Fournisseur | Lancement des agents | Gestion du résultat |
|-------------|----------------------|---------------------|
| **Claude Code** | Les tâches du même fournisseur utilisent l’outil Agent avec `.claude/agents/{name}.md` ; les tâches inter-fournisseurs utilisent `oma agent spawn`. | Une notification par agent |
| **Codex CLI** | Les tâches du même fournisseur utilisent les agents personnalisés natifs de `.codex/agents/{name}.toml` ; les tâches inter-fournisseurs utilisent `oma agent spawn`. | Sortie JSON |
| **Antigravity CLI/IDE** | `oma agent spawn` passe par le runtime `agy` ; les sous-agents natifs personnalisés ne sont pas nécessaires. | Reçu durable et lecture du fichier de résultat |
| **Cursor** | Utilise l’intégration Cursor générée lorsqu’elle existe ; sinon `oma agent spawn`. | Lecture du fichier de résultat |
| **OpenCode / pi** | Utilise le pont d’extension en processus lorsqu’il est sélectionné ; les tâches inter-fournisseurs utilisent `oma agent spawn`. | Lecture du fichier de résultat |
| **CLI Fallback** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Lecture du résultat étayé par des preuves |

Dans Claude Code, le workflow utilise directement l’outil `Agent` :

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Plusieurs appels à l’outil Agent dans un même message s’exécutent réellement en parallèle, sans attente séquentielle.

La même règle de dispatch s’applique à tous les fournisseurs :

1. Résoudre `target_vendor_for_agent` depuis `.agents/oma-config.yaml`
2. S’il correspond au fournisseur du runtime courant, utiliser le fichier d’agent natif de ce fournisseur
3. Sinon, utiliser `oma agent spawn` uniquement pour cet agent

---

## Surveiller les agents

### Vérifier l’état d’un agent

```bash
oma agent status <session-id> <agent-id>
```

Affiche `{agent-id}:{status}`, par exemple `backend:running`.

---

## Stratégie des identifiants de session

Les identifiants de session regroupent les agents qui travaillent sur une même fonctionnalité. Bonnes pratiques :

- **Une session par fonctionnalité :** tous les agents qui travaillent sur « user authentication » partagent `session-auth-01`.
- **Format :** utiliser des identifiants descriptifs : `session-auth-01`, `session-payment-v2`, `20260324-143000`.
- **Génération automatique :** `/work` prend le `sid` du hook ou, sans hook, un identifiant au format `YYYYMMDD-HHmmss`.
- **Réutilisation pour une itération :** conserver le même identifiant lors du relancement d’agents avec des corrections.

Les identifiants de session déterminent :
- les fichiers mémoire propres au run que les agents lisent et écrivent (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`) ;
- la façon dont les résultats sont regroupés dans le rapport final.

---

## Conseils pour l’exécution parallèle

### À faire

1. **Verrouiller d’abord les contrats d’API.** Exécuter `/plan` avant de lancer les agents d’implémentation afin que frontend et backend partagent les endpoints, les schémas request/response et les formats d’erreur.

2. **Utiliser un identifiant de session par fonctionnalité.** Les sorties restent regroupées.

3. **Attribuer des workspaces séparés.** Utiliser `-w` pour isoler les agents :
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Surveiller activement.** Consulter `oma agent status` pour détecter tôt les problèmes. Un agent en échec consomme des tours si personne ne le voit.

5. **Lancer la QA après l’implémentation.** Lancer l’agent QA séquentiellement lorsque tous les agents d’implémentation ont terminé :
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Itérer avec des relancements.** Si la sortie d’un agent doit être affinée, le relancer avec la tâche d’origine et le contexte de correction. Ne pas créer une nouvelle session.

7. **Commencer par `/oma-mode` en cas de doute.** Il choisit la route à partir de votre objectif. Choisissez `/work` si vous voulez le déroulement mené par le PM, avec un seul passage QA sur l’ensemble du résultat.

### À éviter

1. **Ne pas laisser deux agents modifier les mêmes fichiers.** Ils écrasent le travail l’un de l’autre. Donnez à chaque agent ses propres fichiers, ou son propre worktree : `--isolation worktree` pour un seul lancement, [`oma run worktrees` et `oma run merge`](../cli-interfaces/commands.md#run-worktrees) pour les tâches d’un plan.

2. **Ne pas lancer plus de 3 agents en même temps.** Plus d’agents simultanés n’accélère pas toujours le résultat. Chaque agent consomme des ressources mémoire et CPU ; la valeur 3 convient à la plupart des systèmes.

3. **Ne pas sauter l’étape de planification.** Lancer des agents sans plan produit des implémentations désalignées : le frontend et le backend peuvent viser des formes d’API différentes.

4. **Ne pas ignorer un agent en échec.** Consulter sa claim structurée ou son fichier de résultat propre au run, corriger le prompt et relancer.

5. **Ne pas mélanger les identifiants de session d’un même travail.** Les agents backend et frontend qui travaillent sur la même fonctionnalité doivent partager un identifiant pour que l’orchestrateur les coordonne.

---

## Exemple de bout en bout

Voici un workflow parallèle complet pour construire une fonctionnalité d’authentification utilisateur :

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## Voir aussi

- [Résultats et reprise des agents](../guide/agent-results-and-resume.md) : reçus de run, claims et `oma agent resume`
- [Guide de projet multi-agents](../guide/multi-agent-project.md)
- [Modèles par agent](../guide/per-agent-models.md)
- [Le workflow /work](./workflows.md#work)
- [Référence des commandes CLI](../cli-interfaces/commands.md)
