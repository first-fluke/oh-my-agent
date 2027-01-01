---
title: Structure du projet
sidebar_label: Structure du projet
description: Carte destinée aux lecteurs d'une installation oh-my-agent, couvrant la SSOT sous .agents/, les ressources représentatives des compétences, les workflows, les définitions d'agents versionnées, l'état du runtime, les couches d'intégration des fournisseurs et la structure du dépôt source.
---

# Structure du projet

Après l'installation d'oh-my-agent, votre projet comprend deux arborescences principales : `.agents/` (la source unique de vérité, y compris le magasin de coordination `.agents/state/memories/`) et les couches d'intégration du runtime (par exemple `.claude/`, `.cursor/`, `.codex/`).

---

## Arborescence représentative {#representative-directory-tree}

Les compétences omises suivent le même modèle `SKILL.md` avec des répertoires facultatifs `resources/`, `stack/` ou propres à la compétence. Considérez l'arborescence `.agents/` active comme l'autorité lorsqu'un fichier généré ou facultatif est absent.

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

## .agents/ : la source de vérité {#agents-the-source-of-truth}

C'est le répertoire central. Tout ce dont les agents ont besoin s'y trouve. C'est le seul répertoire qui compte pour le comportement des agents ; tous les autres sont dérivés de celui-ci.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`** : fichier de configuration central contenant :
- `language` : code de langue des réponses (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format` : chaîne de format des horodatages (`ISO`, `US` ou `EU` ; valeur par défaut `ISO`)
- `timezone` : identifiant de fuseau horaire IANA ; une valeur omise utilise le fuseau horaire du système
- `model_preset` : clé du preset de modèles actif (`auto` par défaut, ou un preset intégré fixe)
- `providers` : fournisseurs de capacités pour la documentation, le web, l'intelligence du code et la mémoire sémantique
- `auto_update_cli` : vérification des mises à jour en arrière-plan (valeur par défaut `true`, désactivez avec `false`)
- `telemetry` : activation de la télémétrie du fournisseur (valeur par défaut `false`)
- `mcp.devtools_browsers` : liste facultative de navigateurs ; une valeur absente conserve les entrées existantes
- `agents` : surcharges facultatives par agent (objet `AgentSpec` uniquement)
- `models` : slugs de modèles facultatifs définis par l'utilisateur

Cette liste couvre les clés les plus courantes. Consultez la [référence de configuration](../guide/configuration-reference.md) pour les clés prises en charge, leurs types et leurs valeurs par défaut, et la page [sémantique d'oma-config](../guide/oma-config-semantics.md) pour la façon dont se combinent les fichiers `oma-config.yaml` et les surcouches locales.

### skills/ {#skills}

C'est ici que se trouve l'expertise des compétences. Il contient les répertoires de compétences et les ressources `_shared` ; le preset `all` est dérivé de cette arborescence active.

**`_shared/`** : ressources utilisées par tous les agents :
- `core/` : politique d'exécution, règles d'intelligence du code, routage, chargement du contexte, protocole de clarification, approche de test et modèles de contrats d'API
- `runtime/` : protocole de mémoire, spécification d'événements et contrat de résultat
- `conditional/` : expériences et leçons apprises et moteur de diagrammes (chargés uniquement lorsqu'ils sont déclenchés)

**`oma-{skill}/`** : répertoires propres aux compétences. Chacun contient :
- `SKILL.md` : couche 1, chargée lorsque la compétence est routée ; identité, routage et règles fondamentales
- `resources/` : couche 2, chargée à la demande ; protocoles d'exécution, exemples, checklists, guides de résolution d'erreurs, stacks techniques, extraits et modèles
- Certaines compétences ont d'autres sous-répertoires : `stack/` (la variante backend choisie à l'installation, ou les références générées par `/stack-set`), `variants/` (les références de stack livrées ; une compétence installée sans variante choisie conserve son répertoire `variants/` et lit celle qui correspond) et des scripts ou configurations propres à la compétence.

**`{workflow}/`** : Un dossier par workflow OMA (`SKILL.md` avec `disable-model-invocation: true` et `metadata.oma-kind: workflow`, plus un dossier `resources/` optionnel pour `oma-mode` et `ultrawork`). Comme `SKILL.md` est un vrai fichier, chaque hôte, y compris Codex et Antigravity, liste nativement le workflow sans doublon. OMA ne compte pas les dossiers de workflows comme des compétences.

### workflows/ (optionnel, workflows personnalisés) {#workflows}

OMA fournit ses workflows intégrés dans `.agents/skills/{workflow}/SKILL.md`. Si vous conservez des workflows personnalisés de projet sous forme de fichiers Markdown autonomes dans `.agents/workflows/{name}.md`, `oma link` les lie toujours dans `.agents/skills/{name}/SKILL.md` et les préserve lors des mises à jour et désinstallations.

Workflows persistants : `oma-mode`, `work` et `ultrawork`.
Les workflows non persistants incluent `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` et `video`.

### agents/ {#agents}

Fichiers de définition de sous-agents utilisés lors du lancement d'agents avec l'outil Agent (Claude Code) ou la CLI, ainsi que des réglages par fournisseur dans `variants/`. Chaque fichier définit :
- le frontmatter : `name`, `description`, `skills` (compétence à charger)
- une référence au protocole d'exécution (contrat de résultat et fichier de résultat propre au run)
- un résumé de l'architecture
- des règles numérotées propres au domaine
- la déclaration « Never modify `.agents/` files »

### plan-\{sessionId\}.json {#plan-sessionidjson}

Généré par le workflow `/plan`. Contient le découpage structuré de la tâche avec les affectations d'agents, les priorités, les dépendances et les critères d'acceptation. Consommé par `/work`. Le suivi permanent lisible par les humains se trouve dans `docs/plans/work/{NNN}-{name}.md` (son cycle de vie est suivi par le champ `Status`). Les propositions d'approche retenues et les décisions sont conservées dans `docs/decisions/{NNN}-{name}.md`.

### state/ {#state}

Fichiers d'état des workflows persistants. Ces fichiers JSON n'existent que pendant l'exécution d'un workflow persistant. Les supprimer (ou dire « workflow done ») désactive le workflow.

Le sous-répertoire `state/memories/` est le magasin canonique de mémoire de coordination : état de session de l'orchestrateur, tableau de tâches, progression et résultats par agent, métriques de session et télémétrie des coûts. C'est le chemin résolu en premier par la CLI (les anciens projets utilisent en repli l'emplacement historique `.serena/memories/`). Voir [`.agents/state/memories/` : état du runtime](#agentsstatememories-runtime-state) ci-dessous.

### results/ {#results}

Fichiers de résultats des agents. Les agents terminés les créent avec un statut (completed/failed), un résumé, les fichiers modifiés et la checklist des critères d'acceptation. L'orchestrateur les lit lors de la collecte.

### mcp.json {#mcpjson}

Configuration des serveurs MCP, notamment :
- les définitions des serveurs (`oma-code`, etc.)
- la configuration de la mémoire : `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (noms des outils de lecture/écriture/édition)

---

## .claude/ : intégration IDE {#.claude-ide-integration}

Ce répertoire relie oh-my-agent à Claude Code et aux autres IDE.

### settings.json {#settingsjson}

Enregistre les hooks et les permissions pour Claude Code. Chaque entrée de hook utilise désormais l'ABI canonique `oma hook run` :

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

L'entrée `statusLine` conserve un chemin `bun` direct (affichage sur le chemin critique, non routé par `oma hook run`).

### hooks/ {#hooks}

Le répertoire `hooks/` d'un fournisseur contient **uniquement les fichiers exécutés ou lus par quelque chose dans ce répertoire au runtime**. La chaîne de handlers elle-même (détection des mots-clés, mode persistant, injection de compétences, …) s'exécute in-process dans le binaire `oma` via `oma hook run` ; les fichiers handler `.ts` sont intégrés à la CLI lors du build et ne sont PAS matérialisés dans les répertoires des fournisseurs.

**`oma-hook.sh`** : script wrapper généré par `oma link`/`oma install`/`oma update`. Chaque événement de hook fournisseur passe par ce fichier. Ordre de résolution au runtime : `$OMA_BIN` (surcharge explicite) → `command -v oma` (PATH) → répertoires d'installation connus tels que `$HOME/.bun/bin` et `$HOME/.local/share/mise/shims` (les agents lancés par une interface graphique héritent d'un PATH minimal) → `exit 0` (fail-open, ne bloque jamais l'agent). Le script ne contient aucune donnée propre à la machine ; il est donc identique octet par octet pour tous les développeurs et peut être versionné sans risque. Il transmet `"$@"` tel quel afin que les arguments `--vendor`, `--event` et `--matcher` atteignent `oma hook run` sans modification.

**`hud.ts`** : affiche l'indicateur `[OMA]` dans la barre d'état avec le nom du modèle, l'utilisation du contexte (couleurs vert/jaune/rouge) et l'état du workflow actif. Enregistré directement sous `statusLine` (et non routé par `oma hook run`) afin de préserver la latence d'affichage du chemin critique.

**`filter-test-output.sh`** : Filtre shell qui élague les sorties verbeuses des lanceurs de tests. Le gestionnaire interne test-filter réécrit les commandes de test Bash détectées pour les faire passer par la copie dans `.agents/hooks/core/` du projet, ou de l’installation globale (`~/.oma`) lorsque le projet n’en a pas. Le paquet npm opencode et le mod Command Code utilisent la copie qu’ils livrent.

#### Où réside réellement la logique des handlers {#where-the-handler-logic-actually-lives}

Les sources des handlers sont la SSOT dans `.agents/hooks/core/` et s'exécutent in-process via `oma hook run` :

**`keyword-detector.ts`** : handler pur (`run(input, ctx): HandlerResult | null`) pour la détection de mots-clés. Logique :
1. Nettoie l'entrée (retire les blocs de code, les chaînes entre guillemets et les blocs d'écho système collés)
2. Analyse l'entrée nettoyée avec les `keywords` des déclencheurs
3. Vérifie les patterns informationnels dans une fenêtre de 60 caractères autour de chaque correspondance, et si la phrase appelle le workflow (`workflow-call.ts`)
4. Renvoie un résultat `context` injectant `[OMA WORKFLOW: ...]`


**`persistent-mode.ts`** : handler pur (`run()`) qui vérifie les fichiers d'état actifs dans `.agents/state/` et renforce l'exécution des workflows persistants. Appelé in-process par `oma hook run` lors des événements `Stop`.

**`scm-guard.ts`** : Gestionnaire pur (`run()`) sur `PreToolUse` (outils Bash/shell) qui refuse `git add`, `git stage` et `git commit -a` lorsqu’ils indexeraient un fichier contenant probablement des secrets. Il applique `scm.forbidden_patterns` moins `scm.allowed_exceptions` depuis `.agents/oma-config.yaml` (valeurs par défaut intégrées lorsqu’elles sont absentes) ; `*.env.schema` (Varlock) est toujours autorisé. Il s’exécute avant `test-filter` dans la chaîne pour claude, codex, cursor, grok, kimi, kiro et qwen, ainsi que dans le pont opencode (`tool.execute.before` lève une exception pour bloquer) et le pont pi (`tool_call` renvoie `{ block: true, reason }`) ; une commande préfixée par `OMA_SCM_ALLOW_SECRETS=1` contourne la garde après approbation explicite de l’utilisateur. L’indexation large (`git add -A`, `git add .`, `git add <folder>`) n’est pas bloquée du seul fait de son étendue, car cette règle dépend d’un consentement utilisateur que le hook ne peut pas observer. La garde demande à Git quels fichiers nouveaux ou modifiés seraient indexés et ne bloque que si l’un d’eux correspond. Une recherche, un `echo` ou un message de commit qui ne fait que citer une telle commande reste intact. Le même gestionnaire refuse `git commit` tant qu’un sous-agent de la session tourne encore, car un hook pre-commit qui met de côté les modifications non indexées peut faire perdre les éditions en cours du sous-agent. Les sous-agents ouverts proviennent des hooks `SubagentStart` / `SubagentStop` de l’hôte (Claude Code, Codex, Copilot), enregistrés à raison d’un fichier chacun sous `.agents/state/open-subagents/` ; un démarrage sans arrêt expire après deux heures, et deux types d’agents sont ignorés : les agents intégrés en lecture seule `Explore` et `Plan`, et sur Claude Code un sous-agent de la session dont la définition retire `Write`, `Edit`, `NotebookEdit` et `Agent` (les relecteurs). Un commit préfixé par `OMA_SCM_ALLOW_BUSY=1` contourne la vérification une fois que l’utilisateur confirme que les agents ne modifient pas l’arborescence.

**`code-intelligence-guard.ts`** : Gestionnaire pur (`run()`) sur `PreToolUse` qui applique mécaniquement la règle « Code Search ». Tant que `providers.code_intelligence` pointe vers `oma-code`, `gortex` ou `serena` et que `providers.code_intelligence_guard` n’est pas `off`, il refuse les outils de recherche natifs (`Grep`, `Glob` sur Claude Code) ainsi que les commandes shell qui se bornent à chercher dans le projet (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), et le motif de refus indique l’outil du fournisseur à utiliser (pour `oma-code` : `code_search`, `code_files` ou `code_symbols`). Lorsqu’une commande fait aussi autre chose, comme `npm test && grep -rn total src`, un refus ferait perdre ce travail. La commande s’exécute donc, et l’agent reçoit un bref indice nommant l’outil pour la prochaine recherche. Lire un fichier compte comme un autre travail ; `cd`, `echo` ou `| head` non. La garde lit toute la ligne de commande, avec ses boucles, groupes, `$(…)` et `bash -c '…'`. Un `grep` non récursif (filtres de tube, fichiers individuels), `rg` filtrant un tube, une recherche portant uniquement sur des fichiers nommés, une recherche dont la sortie va vers un autre programme ou un fichier (`| xargs sed -i`, `> list.txt`), `find` sans prédicat de nom et les lectures ne sont jamais touchés. Enregistré juste après `scm-guard` pour claude, codex, cursor, grok, kimi, kiro et qwen ; l’installateur fusionne les matchers de la chaîne, de sorte que l’entrée `PreToolUse` de Claude devient `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`.

**`role-guard.ts`** : handler pur (`run()`) sur `PreToolUse` qui maintient un sous-agent dans les limites de son rôle, sur les hôtes qui nomment le rôle dans l'événement (Claude Code et Codex). Il refuse les modifications du projet par `qa-reviewer`, `design-reviewer`, `judge` et `research-explorer`, et celles de `.agents/` par tout rôle que l'installation définit. `.agents/results/`, `.agents/state/`, le dossier de notes défini par `.agents/mcp.json` et les fichiers hors du projet restent autorisés. Là où `.agents/` est la source et n'a pas été installé (`_version.json` n'a pas de `mode`), il peut être modifié. Le garde lit les chemins des outils d'édition et de `apply_patch` ; un fichier écrit par une commande shell n'est pas vu. `role_guard.enabled: false` le désactive.

**`triggers.json`** : mapping mot-clé→workflow, intégré statiquement au binaire `oma` lors du build (source : `.agents/hooks/core/triggers.json`). Il définit :
- `workflows` : map du nom du workflow vers `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` liste les noms qui lancent le workflow.
- `informationalPatterns` : phrases qui indiquent une question (filtrées de la détection automatique)

Les sections de langue de `keywords` et `informationalPatterns` suivent cette convention :
- `*` : universel/anglais.
- `en` : fonctionnellement équivalent à `*`.
- `ko`/`ja`/`zh`/etc. : formulations propres à une langue.

Toutes les sections sont toujours chargées ; le réglage `language` dans `.agents/oma-config.yaml` ne contrôle que la langue des réponses. Les limites de mots dépendent du mot-clé lui-même : les mots-clés ASCII ne correspondent qu'à des mots entiers, tandis que les mots-clés contenant du texte non ASCII correspondent comme sous-chaînes.

#### Déboguer une chaîne de handlers isolément {#debugging-a-handler-chain-in-isolation}

Vous pouvez exécuter n'importe quelle chaîne de handlers sur une charge utile réelle sans déclencher la session de l'agent actif :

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

`oma hook run` se termine toujours avec le code 0 (fail-open). Une sortie standard vide signifie que la chaîne n'a rien fait pour cet événement. Le JSON au format du fournisseur (ou le texte brut pour les prompts kiro) est écrit sur la sortie standard lorsqu'un handler se déclenche.

#### Mettre à niveau les installations antérieures à oma 8.43.0 {#migration-from-pre-019-installs}

Les installations antérieures à oma 8.43.0 qui contiennent les anciennes entrées `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` sont migrées automatiquement lors de la prochaine exécution de `oma install`, `oma update` ou `oma link`. L'installateur utilise un remplacement fondé sur des marqueurs : seuls les groupes de hooks gérés par OMA (identifiés par leurs patterns `name`/`command`) sont remplacés ; les groupes de hooks que vous avez ajoutés vous-même conservent leur ordre d'origine. Le chemin `statusLine`/HUD ne change pas. Le pont pi in-process n'est pas concerné. Voir `apps/cli/commands/hook/command.ts` pour l'implémentation du routeur et `apps/cli/platform/hooks-composer/` pour la logique de matérialisation propre à chaque fournisseur.

### skills/ {#skills-1}

Liens symboliques vers chaque compétence et workflow disponible dans `.agents/skills/`. Claude Code ne lit que ce dossier ; `.agents/` reste la source unique de vérité. La plupart des autres outils lisent directement `.agents/skills/` et n’ont pas besoin de ce dossier.

### agents/ {#agents-1}

Définitions de sous-agents au format de l'outil Agent de Claude Code, générées depuis `.agents/agents/`. Elles référencent les fichiers de compétences.

---

## .agents/state/memories/ : état du runtime {#agentsstatememories-runtime-state}

Les agents y écrivent leur progression pendant les sessions d'orchestration. Il s'agit du magasin canonique de mémoire de coordination ; la CLI le résout en premier et utilise en repli le répertoire historique `.serena/memories/` pour les projets créés avant son déplacement. Les fichiers de session et de tableau de tâches incluent l'identifiant de session ; les fichiers de progression et de résultat incluent les identifiants de l'agent, de la tâche, de l'exécution et de la session.

| Fichier | Propriétaire | Rôle |
|------|-------|------|
| `task-board-{sessionId}.md` | Orchestrator | Affectations : agent, tâche, priorité, statut, dépendances |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Cette exécution | Une entrée quand quelque chose a changé : une partie terminée, un blocage, une autre approche |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Cette exécution | Résultat final : statut, résumé, fichiers modifiés, critères d'acceptation |
| `session-metrics.md` | Orchestrator | Corrections importantes et preuves d'expérience |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Lignes de preuve pour de véritables expériences |
| `lessons-{sessionId}.md` | Orchestrator | Leçons étayées par des preuves d'expérience (conditionnel) |
| `session-work-{sessionId}.md` | Workflow Work | État de session propre à Work |
| `session-ultrawork-{sessionId}.md` | Workflow Ultrawork | Suivi des phases propre à Ultrawork |
| `session-oma-mode-{sessionId}.md` | Workflow oma-mode | Critères, historique des itérations et résultats du juge pour un run |
| `session-cost-{sessionId}.md` | Système | Télémétrie des coûts par session |
| `archive/metrics-{date}.md` | Système | Métriques archivées (rétention de 30 jours) |

Les chemins des fichiers de mémoire et les noms des outils sont configurables dans `.agents/mcp.json` avec `memoryConfig`.

---

## Structure du dépôt source oh-my-agent {#oh-my-agent-source-repository-structure}

Si vous travaillez sur oh-my-agent lui-même (et pas seulement sur son utilisation), le dépôt est un monorepo :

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

Dans le dépôt source, les modifications de `.agents/` sont autorisées (il s'agit de l'exception SSOT pour le dépôt source lui-même). La règle `.agents/` qui interdit de modifier ce répertoire s'applique aux projets consommateurs, et non au dépôt oh-my-agent.

Commandes de développement (à exécuter depuis la racine du dépôt) :
- `bun run test` : tests de la CLI (vitest)
- `bun run lint` : lint des workspaces CLI et web
- `bun run build` : build de la CLI
- `bun run typecheck` : vérification de types de la CLI et du web
- Les commits doivent respecter le format Conventional Commits (imposé par commitlint)

---

## Voir aussi

- [Workflows](./workflows.md) : le rôle de chaque workflow sous `.agents/skills/`
- [Exécution parallèle](./parallel-execution.md) : comment sont produits les fichiers mémoire propres à un run
- [Installation globale](../guide/global-install.md) : mode projet et mode global
- [Référence de configuration](../guide/configuration-reference.md)
- [Sémantique d'oma-config](../guide/oma-config-semantics.md)
- [Dépannage](../guide/troubleshooting.md)
- [Glossaire](../getting-started/glossary.md)
