---
title: Installation
sidebar_label: Installation
description: Installez oh-my-agent, choisissez les compétences et les fournisseurs, comprenez les fichiers générés dans le projet, configurez les modèles et les valeurs d'exécution par défaut, puis vérifiez la configuration avec oma doctor.
---

# Installation

Pour une seule tâche, commencez par [une compétence unique](./choose-setup.md#load-one-skill). Pour les hooks de projet et les workflows d'équipe, utilisez l'installation du runtime ci-dessous. Le [guide de configuration](./choose-setup.md) distingue le chargement d'instructions, les presets de compétences et l'installation depuis le marketplace Claude Code.

Pour Grok Bot, consultez la [page d'installation de Grok Bot](/grok-bot/). Le lien natif **Add to Grok Bot** exige une fiche approuvée sur Cursor Marketplace ; il n'est pas disponible tant que l'enregistrement est en attente. Le [guide d'installation manuel](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md) distinct explique `oma install --target grok-bot` pour la machine Bot. L'intégration runtime de Grok Build ci-dessous est une cible d'installation différente.

## Installer avec un agent IA {#install-with-an-ai-agent}

Collez ceci dans votre agent de codage :

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

Le [guide d'installation par agent](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) couvre la préparation de la CLI, la configuration non interactive du projet et la vérification avec `oma doctor`.

## Prérequis {#prerequisites}

- **Un IDE ou une CLI propulsé par l'IA** : au moins un hôte pris en charge, par exemple Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot ou Hermes
- **bun** : runtime JavaScript et gestionnaire de paquets (installé automatiquement par le script d'installation s'il est absent)
- **uv** : gestionnaire de paquets Python (le script d'amorçage propose de l'installer s'il est absent)
- **Fournisseur d'intelligence du code** : `oma-code` est le fournisseur par défaut. L'installateur télécharge `oma-code` ; en cas d'échec, il continue avec un avertissement, et `oma code install` réessaie. Lorsque Gortex est sélectionné, `oma install` et `oma update` en mode projet enregistrent le projet auprès du daemon Gortex (`gortex track`) s'il n'est pas encore suivi, et ajoutent les répertoires générés par OMA à la liste d'exclusion de ce projet via la CLI Gortex ; rien n'est écrit dans l'arborescence du projet. Gortex lui-même doit être installé séparément.
- Si vous choisissez Serena, installez-le séparément et vérifiez que `serena` figure dans le `PATH` de l’hôte MCP. Sélectionnez Serena avec `oma install --code-intelligence serena`. OMA enregistre Serena via stdio sans télécharger `oma-code` ni démarrer de service en arrière-plan.

L'installateur regroupe les intégrations par capacité. Les fournisseurs de hooks incluent Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro et Qwen ; OpenCode et pi utilisent des ponts d'extension ; Hermes reçoit des liens vers les compétences ; ZCode reçoit des serveurs MCP. Vous pouvez sélectionner plusieurs fournisseurs, mais la première tâche n'a besoin que de l'hôte que vous prévoyez d'utiliser.

---

## Méthode 1 : installation en une commande {#method-1-one-liner-install-full-harness}

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

Les deux scripts d'amorçage fonctionnent de la même manière :
1. Ils détectent votre plateforme (macOS, Linux ou Windows)
2. Ils vérifient la présence de bun et uv, puis les installent s'ils manquent
3. Ils installent la commande `oma` globalement avec `bun install --global oh-my-agent`, sauf si `oma` est déjà dans votre PATH (les hooks et les workflows l'appellent)
4. Ils lancent l'installateur interactif avec la sélection du preset et des fournisseurs
5. Ils créent `.agents/` avec les compétences et la configuration choisies
6. Ils configurent les couches d'intégration du runtime (hooks, symlinks et paramètres des fournisseurs détectés)
7. Ils configurent les serveurs MCP d'intelligence du code et de mémoire

L'amorçage continue après l'échec d'une dépendance facultative et affiche les commandes à exécuter ensuite. AgentMemory est le fournisseur de mémoire sémantique par défaut. Si l'installation, le démarrage ou le contrôle de santé d'AgentMemory échoue, `oma install` et `oma update` affichent un avertissement et se terminent quand même ; exécutez `oma memory status` et `oma memory setup --start` pour le réparer. Sélectionner `providers.semantic_memory: none` ou `honcho`, ou définir `OMA_NO_AGENTMEMORY=1`, désactive la préparation automatique d'AgentMemory. Lancez `oma doctor` une fois l'installateur terminé.

### Ce que fait aussi l'installateur par défaut {#what-the-installer-also-does-by-default}

- **MCP navigateur Aside** : présélectionné dans la configuration interactive et, s'il est absent, installé avec `curl -fsSL https://releases.aside.com/install.sh | bash`, uniquement si vous le laissez sélectionné. Désélectionnez-le à l'étape du MCP navigateur ou plus tard avec `oma update mcp`.
- **Service AgentMemory** : `bun install -g @agentmemory/agentmemory`, enregistré comme service de connexion (launchd, unité utilisateur systemd ou tâche planifiée Windows).
- **Écritures hors du projet** : `~/.claude.json` (marque le projet comme espace de travail Claude Code de confiance), `~/.cursor/cli-config.json` (désactive l'attribution des commits de Cursor), `~/.grok/config.toml` (télémétrie) et `~/.gemini/antigravity-cli/` (HUD), chacun uniquement pour un fournisseur sélectionné. Lier des compétences dans les dossiers des fournisseurs du répertoire personnel (Antigravity, Hermes, Kimi) demande d'abord une confirmation.
- **Désactivations de télémétrie** : Claude `DISABLE_TELEMETRY=1` (ce qui désactive aussi Claude Code Remote Control) et les statistiques d'utilisation de Gemini, Qwen, Codex et Grok. Définissez `telemetry: true` pour conserver les valeurs par défaut des fournisseurs.
- **Paramètres Claude Code** : les clés non définies de `.claude/settings.json` sont complétées, dont `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` et des flags env qui désactivent l'auto memory, l'adaptive thinking, le signalement d'erreurs et les instructions git intégrées. Les valeurs que vous avez déjà définies sont conservées.
- **Commandes exécutées sans demander** : `git add`, `ls`, `oma` et les outils de `oma-code` dans Claude Code (`permissions.allow` dans `.claude/settings.json`), `ls` et `oma` dans Qwen Code (`.qwen/settings.json`). Pour que la question soit de nouveau posée, répétez l'entrée sous `permissions.ask` ; une entrée que vous supprimez seulement revient au prochain `oma update`.
- **Trailer de co-auteur** : l'attribution des commits de Claude Code devient `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, et les PR reçoivent une ligne "Generated with oh-my-agent". Définissez `scm.co_author.enabled: false` pour le désactiver. Le trailer et la ligne de PR propres à Claude Code restent alors eux aussi désactivés : si vous n'avez pas défini votre propre texte, oma écrit `attribution.commit: ""` et `attribution.pr: ""` dans `.claude/settings.json` (dans `~/.claude/settings.json` pour une installation globale). Si vous le réactivez, supprimez aussi ces deux clés, car oma ne remplace pas un texte vide.
- **Trailers de commit natifs désactivés** : quel que soit le réglage de `scm.co_author`, `.github/copilot/settings.json` reçoit `includeCoAuthoredBy: false` pour Copilot CLI et `.commandcode/settings.json` reçoit `attribution.commit: ""` afin que Command Code n'ajoute plus `Co-authored-by: CommandCodeBot`. Une installation globale écrit le réglage Command Code dans `~/.commandcode/settings.json` ; le réglage Copilot est uniquement par projet.
- **Garde commit-msg** : `.githooks/commit-msg` rejette les adresses `Co-authored-by` absentes de `.githooks/co-authors.allow` et de `scm.co_author.email`. Seule la première installation d'un projet définit `git config --local core.hooksPath .githooks`, et seulement si la valeur n'est pas définie et que rien d'autre ne gère les hooks (hk, husky, lefthook, pre-commit ou des fichiers dans `.git/hooks`) ; sinon, oma indique comment activer le garde. Si une version antérieure a défini la valeur et que vos propres hooks ne s'exécutent plus, lancez `git config --unset core.hooksPath`. Définissez `scm.co_author.enforce_hook: false` pour vous en dispenser.
- **Mises à jour en arrière-plan** : `oma update` met à jour la CLI `oma` en arrière-plan (`auto_update_cli: false` ou `OMA_SKIP_VERSION_CHECK=1` pour l'arrêter) et télécharge le `oma-code` correspondant.
- **Les exécutions non interactives** (`-y`, `OMA_YES=1`, `CI=true`) utilisent le preset d'installation enregistré lors d'une réinstallation, ou toutes les compétences sinon, sauf si `--preset` choisit un autre preset (un bundle de rôle ou un ancien preset de compétences uniquement), plus `model_preset: auto` et Python comme langage backend. Elles ne sélectionnent aucun MCP navigateur (et sautent le script d'installation d'Aside), sauf si une entrée enregistrée dans `mcp.devtools_browsers` ou un bundle de rôle comme `marketing` en sélectionne déjà un. Une nouvelle exécution sans surveillance sans `--preset` installe toutes les compétences mais n'écrit aucun `preset:` enregistré ; passez `--preset all` pour enregistrer ce choix.

---

## Méthode 2 : installation manuelle avec bunx {#method-2-manual-install-via-bunx}

```bash
bunx oh-my-agent@latest
```

Cette commande lance l'installateur interactif sans amorçage des dépendances. bun doit déjà être installé.

L'installateur demande d'abord un preset d'installation, puis vous laisse ajuster chaque valeur préremplie. Les bundles de rôle sont définis dans `apps/cli/platform/install-presets.ts` ; les anciens presets de compétences uniquement sont définis dans `PRESETS` dans `apps/cli/constants/skill-data.ts`. Les deux couches ne partagent qu'un seul nom de `--preset`, `all`, qui désigne la même liste complète de compétences dans les deux :

### Presets {#presets}

Choisissez le preset qui correspond au travail dont le dépôt a besoin. Les noms de compétences ci-dessous omettent le préfixe `oma-`.

**Les presets d'installation par rôle** répondent à plusieurs invites à la fois : ils préremplissent la liste des compétences, la sélection du serveur MCP de navigateur DevTools et le fournisseur d'intelligence de code, et portent la politique de nouvelles compétences que `oma update` applique ensuite. Chaque valeur préremplie reste modifiable séparément à sa propre invite (ou avec son option de fournisseur) en mode interactif ; un choix de fournisseur ou de navigateur déjà enregistré reste prioritaire lors d'une réinstallation.

| Preset | Choisissez-le lorsque le projet est | Compétences incluses | Sélection initiale de MCP navigateur | Intelligence de code | Nouvelles compétences à la mise à jour |
|--------|-------------------------------------|----------------------|--------------------------------------|----------------------|----------------------------------------|
| **all** | N'importe quel projet, ou lorsque vous voulez que chaque workflow fonctionne d'emblée | Toutes les compétences du registre (33) | Invite par défaut (Aside présélectionné en mode interactif ; aucun en mode sans surveillance sauf enregistré) | `oma-code` | Conservées (comportement de `--with-new-skills`) |
| **engineer** | Un dépôt logiciel : implémentation, revue, débogage, infrastructure et workflow de dépôt | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Invite par défaut | `oma-code` | Non installées automatiquement ; passez `--with-new-skills` pour les ajouter |
| **researcher** | Recherche bibliographique, de marché ou documentaire et rédaction académique | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | Aucune présélection (une sélection enregistrée reste prioritaire) | `oma-code` | Non installées automatiquement ; passez `--with-new-skills` pour les ajouter |
| **marketing** | Études de marché, design visuel, production de contenu et présentations | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Chrome DevTools présélectionné (une sélection enregistrée reste prioritaire) | `oma-code` | Non installées automatiquement ; passez `--with-new-skills` pour les ajouter |

Un bundle de rôle choisi dans l'invite interactive ou avec `--preset all|engineer|researcher|marketing` est enregistré au niveau racine sous `preset:` dans `.agents/oma-config.yaml`. Il est réappliqué par `oma update` (qui lit sa politique de nouvelles compétences) et par `oma update mcp` (qui réapplique sa présélection de navigateur lorsqu'aucune sélection enregistrée n'existe) ; passez `--preset <name>` à `oma update` ou `oma update mcp` pour remplacer et enregistrer un autre bundle. Lors d'une réinstallation non interactive, le bundle enregistré est réutilisé. Une nouvelle exécution non interactive sans bundle enregistré installe toutes les compétences mais n'écrit pas `preset:` ; passez `--preset all` pour l'enregistrer.

**Les anciens presets de compétences uniquement** restent acceptés par `--preset` pour les scripts existants. Ils ne sélectionnent que l'axe des compétences : ils ne préremplissent ni serveur MCP navigateur, ni fournisseur d'intelligence de code, ni politique de nouvelles compétences, et ne sont pas enregistrés sous `preset:`. Les fichiers partagés, agents, workflows, hooks et la configuration des fournisseurs continuent par ailleurs de suivre l'installateur du runtime, et une réinstallation avec un preset plus restreint conserve les compétences précédemment installées.

| Preset | Choisissez-le lorsque le projet est | Compétences incluses | Nombre |
|--------|-------------------------------------|----------------------|--------|
| **fullstack** | Des clients web et mobile avec un backend et une infrastructure Terraform | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | Un frontend web avec un backend et une base de données | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | Une application mobile avec un backend et une base de données | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Une interface web uniquement | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | Une API ou un service avec une base de données | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Une application mobile uniquement | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Du travail d'infrastructure, de CI/CD et d'observabilité | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | De l'analyse de sécurité, de la revue de code et de la remédiation | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Des articles, des études de marché et la conversion PDF/HWP/Office | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Des ressources de design, des images, de la voix et du contenu rédigé | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Les presets sont des ensembles de compétences ; ils ne créent pas une définition de sous-agent par compétence. Le preset `all` est développé à partir du registre de compétences actif, de sorte que la liste peut s'allonger avec le dépôt. Les bundles de rôle sélectionnés et les anciens presets de domaine ne contiennent que les compétences de leur spécialité.

Choisissez un preset depuis la ligne de commande :

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` utilise les noms de bundles de rôle et les anciens noms des tableaux ci-dessus et est prioritaire sur les invites interactives de preset et de compétences ainsi que sur la valeur par défaut `all` en mode non interactif. Un nom inconnu est rejeté avant le début de l'installation. Omettre l'option demande un preset en mode interactif et conserve le parcours de sélection existant en mode sans surveillance. La sélection personnalisée n'est disponible que via le menu interactif ; `custom` et les valeurs vides ne sont pas acceptés par `--preset`. En mode interactif, les compétences préremplies d'un bundle de rôle peuvent encore être ajustées lorsque l'installateur demande si vous souhaitez les personnaliser.

Après l'installation, consultez la liste des compétences sélectionnées et le rapport de disponibilité des workflows. Un workflow n'est exposé que lorsque les manifestes des compétences requises portent des noms et des descriptions valides. Des compétences conservées existantes peuvent satisfaire ces exigences. Les références conditionnelles sont signalées séparément et n'élargissent pas le preset sélectionné. Ce contrôle porte sur les manifestes ; les outils, fournisseurs, identifiants et l'exécution nécessitent toujours leurs propres vérifications.

### Workflows nécessitant des compétences hors d'un preset {#workflows-that-need-skills-outside-a-preset}

Chaque preset copie les définitions de workflows et d'agents. Les commandes et invites ne sont exposées que pour les workflows dont les compétences requises sont disponibles. Par exemple, une installation frontend neuve laisse `/docs` indisponible faute d'`oma-docs`, tandis que `/work` et `/ultrawork` sont disponibles : les compétences PM, QA et orchestration du preset satisfont leurs exigences d'entrée. Les bundles de rôle suivent la même règle : une installation neuve d'`engineer` satisfait `/docs`, `/explain` et `/security`, une installation neuve de `researcher` satisfait `/explain` mais ni `/plan` ni `/review` (elle n'a ni PM ni QA), et une installation neuve de `marketing` satisfait `/video` et `/plan` mais pas `/review`. L'installateur signale la compétence manquante sans basculer vers `all`.

| Workflow | Compétences d'entrée requises | Presets qui les incluent |
|----------|-------------------------------|------------------------|
| `/oma-mode` | aucune | tous les presets |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all, engineer |
| `/explain` | oma-explanation | all, engineer, researcher |
| `/security` | oma-security | all, engineer, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all, marketing |
| `/design` | oma-design | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/scm` | oma-scm | tous les presets |

Les références propres à certaines branches restent informatives. Par exemple, `/convert` choisit des outils PDF, HWP ou vidéo après examen de son entrée ; `/oma-mode` et `/ultrawork` peuvent nécessiter `oma-refactor` sur une branche de refactorisation. Ces références ne sont pas des exigences d'entrée inconditionnelles.

Exécutez `oma doctor` pour diagnostiquer les manifestes manquants ou invalides. Pour ajouter une compétence manquante, exécutez `oma install` et choisissez **Select individually**. Après avoir réparé un manifeste, exécutez `oma link` pour actualiser l'exposition des workflows ; une réinstallation l'actualise aussi. Utilisez le périmètre `--global` correspondant pour une installation globale OMA. Les commandes utilisateur existantes sont conservées lorsque les commandes OMA indisponibles sont supprimées.

### Plugins de domaine {#domain-plugins}

Les utilisateurs du marketplace Claude Code peuvent choisir une entrée de domaine après avoir ajouté le marketplace `oh-my-agent` :

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

Les entrées de domaine contiennent les compétences frontend, sécurité ou recherche ainsi qu'une sélection d'agents natifs correspondante. Chacune a aussi une commande pour chaque workflow que ces compétences peuvent exécuter, par exemple `/oma-security:security`. Leur amorçage de session transmet ce preset à l'installateur du runtime. La configuration partagée du runtime et les compétences déjà installées suivent le comportement de l'installateur décrit ci-dessus. L'entrée `oma` conserve le plugin complet. Les mêmes racines de domaine sont déclarées dans le catalogue du marketplace Codex généré ainsi que dans les catalogues Grok Build et ZCode. Antigravity CLI (`agy plugin install ./antigravity-plugin` sur l'arborescence émise ou l'archive de release `oma-antigravity-plugin.tar.gz`), Grok Build CLI, ZCode et Kimi Code (`/plugins install`) lisent chacun leur propre manifeste généré ; consultez [Hôtes de plugins compatibles Claude](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts) pour les étapes exactes par hôte.

Les jobs CI épinglés des hôtes enregistrent le marketplace local sur des runners neufs, installent les entrées de domaine et inspectent l'inventaire résultant. Ces vérifications s'exécutent sans appels de modèle. Les identifiants d'exécution, les fournisseurs externes et la réussite d'une première tâche nécessitent toujours leur propre vérification. Les contrôles de release exigent aussi que les deux manifestes de chaque racine de domaine correspondent à la version de la CLI et disposent d'un outil de mise à jour Release Please.

Les ressources partagées (`_shared/`) sont toujours installées, quel que soit le preset. Elles comprennent le routage central, le chargement du contexte, le contrat de résultat et le protocole de mémoire.

### Fichiers créés {#what-gets-created}

Après l'installation, votre projet contient :

```text
.agents/
├── oma-config.yaml          # Your preferences
├── mcp.json                 # MCP server configuration
├── skills/
│   ├── _shared/             # Shared resources (always installed)
│   │   ├── core/            # skill-routing, context-loading, etc.
│   │   ├── runtime/         # memory-protocol, result-contract
│   │   └── conditional/     # experiments, diagram-engine, etc.
│   ├── oma-frontend/        # Per preset
│   │   ├── SKILL.md
│   │   └── resources/
│   └── ...                  # Other selected skills
├── workflows/               # Workflow definitions (all 20, every preset)
├── agents/                  # Subagent definitions (all 12, every preset)
├── hooks/                   # Hook sources (core/, variants/)
├── rules/                   # Project rules
├── results/                 # Plans and agent results (populated by workflows)
└── state/                   # Persistent workflow and coordination state
    └── memories/            # Runtime coordination state

.claude/
├── settings.json            # Vendor settings, when Claude Code is selected
├── hooks/
│   ├── oma-hook.sh          # Generated wrapper for the in-process hook chain
│   └── hud.ts               # Optional [OMA] statusline indicator
├── skills/                  # Symlinks → .agents/skills/
└── agents/                  # Generated native subagent files, when supported
```

L'installateur ne crée les répertoires de fournisseurs que pour les hôtes que vous sélectionnez. Le code source des hooks reste dans `.agents/hooks/core/` ; les fichiers générés par fournisseur sont des sorties d'intégration.

---

## Méthode 3 : installation globale {#method-3-global-install}

Pour utiliser la CLI au niveau global (lancement d'agents, diagnostics), installez oh-my-agent globalement :

:::note
Cette section installe la commande `oma`. Ce n'est pas la même chose que `oma install --global`, qui installe les compétences, les workflows et les règles dans le répertoire global d'OMA (`~/.oma/.agents/`) pour tous les projets. Voir [Installation globale](../guide/global-install.md).
:::

### Homebrew (macOS/Linux) {#homebrew-macoslinux}

```bash
brew install oh-my-agent
```

### npm / bun global {#npm--bun-global}

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

Cette installation fournit la commande `oma` globalement et vous donne accès à toutes les commandes CLI depuis n'importe quel répertoire :

```bash
oma doctor # Health check
oma doctor --profile # Show resolved model/CLI per dispatch role
oma agent spawn # Spawn agents from terminal
oma agent status # Check agent status
oma agent review # Code review via an external CLI
oma docs verify # Check documentation references
oma skill audit # Audit skill routing descriptions
oma stats get # Session statistics
oma recap # Conversation history recap across AI tools
oma link # Regenerate vendor-native files from `.agents/` SSOT
oma update # Update installed skills from the registry
oma verify agent <agent-type> # Verify agent output (build/test/scope/secrets)
oma describe # Introspect CLI commands as JSON
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` est l'abréviation de `oh-my-agent`. Les deux noms peuvent être utilisés comme commandes CLI.

---

## Installation des outils CLI IA {#ai-cli-tool-installation}

Vous devez avoir installé au moins un outil CLI IA. oh-my-agent prend en charge plusieurs fournisseurs ; vous pouvez les combiner en utilisant différents CLI pour différents agents via le mapping agent-CLI.

### Claude Code {#claude-code}

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

L'authentification est automatique au premier lancement. Claude Code utilise `.claude/` pour les hooks et les paramètres, avec des compétences liées depuis `.agents/skills/`.

### Codex CLI {#codex-cli}

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

Après l'installation, exécutez `codex login` pour vous authentifier.

### Qwen CLI {#qwen-cli}

```bash
bun install --global @qwen-code/qwen-code
```

Après l'installation, exécutez `/auth` dans la CLI pour vous authentifier.

### Antigravity CLI (`agy`) {#antigravity-cli-agy}

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

`agy` gère l'authentification lors du premier lancement. Le binaire s'appelle `agy`. Dans les environnements sans interface, définissez plutôt la variable d'environnement `ANTIGRAVITY_API_KEY`. `oma doctor` indique l'état de l'authentification via `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml {#oma-configyaml}

La commande `oma install` crée `.agents/oma-config.yaml`. Il s'agit du fichier de configuration central de tout le comportement d'oh-my-agent :

```yaml
# Required
language: en
model_preset: auto          # follows the current runtime's native model settings

# Optional — date/time preferences
date_format: ISO
timezone: Australia/Sydney  # omit to use the system timezone

# Optional — auto-update the CLI in background
auto_update_cli: true
telemetry: false

# Optional — capability providers (defaults are context7/native/oma-code/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: oma-code
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while the provider is available (off to disable)
#   semantic_memory: agentmemory

# Optional — browser DevTools MCP. Omit to preserve the current setup.
# mcp:
#   devtools_browsers: [aside]

# Optional — partial override per agent (object-only, shallow merge)
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
  qa:      { model: anthropic/claude-sonnet-5-6 }

# Optional — user-defined model slugs
# models:
#   my-fast:
#     cli: antigravity
#     cli_model: "Gemini 3.8 Flash (Medium)"
#     supports: { thinking: true }
```

### Référence des champs {#field-reference}

| Champ | Type | Obligatoire | Description |
|-------|------|-------------|-------------|
| `language` | string | Oui | Code de langue des réponses. Prend en charge en, ko, ja, zh, es, fr, de, pt, ru, nl et pl. |
| `model_preset` | string | Oui | Clé du [preset de modèles](./glossary.md#model-preset) actif. `auto` suit le runtime courant ; les clés fixes comprennent `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` et `mixed`. Voir [Modèles par agent](../guide/per-agent-models.md). |
| `preset` | string | Non | Preset d'installation par rôle enregistré (`all`, `engineer`, `researcher` ou `marketing`) choisi à l'installation. `oma update` réapplique sa politique de nouvelles compétences et `oma update mcp` sa présélection de navigateur ; passez `--preset` à l'une ou l'autre commande pour remplacer et enregistrer un nouveau bundle. Voir [Presets](#presets). Distinct de `model_preset`. |
| `agents` | map | Non | Surcharges de modèle par rôle ; `agents.default` contient `cli` (lu uniquement par `oma agent spawn` : le fournisseur à lancer lorsque le runtime est inconnu) ainsi que les valeurs par défaut `effort`, `thinking` et `memory`. |
| `providers` | map | Non | Fournisseurs de capacités : `code_intelligence` (`oma-code`, `gortex` ou `serena`), `code_intelligence_guard` (`block` ou `off`), `docs` (`context7`), `web` (`native` ou `brave`) et `semantic_memory` (`agentmemory`, `honcho` ou `none`) ; leurs sections d'identifiants (`brave`, `exa`, `honcho`) ; et des fournisseurs LLM nommés tels que `free` (la passerelle FreeLLMAPI utilisée par `model_preset: free`). Gardez les clés API dans des variables d'environnement. |
| `date_format` | string | Non | Format des horodatages (`ISO`, `US`, `EU`). Valeur par défaut : `ISO`. |
| `timezone` | string | Non | Identifiant de fuseau horaire (par exemple `Asia/Seoul`). Une valeur omise utilise le fuseau horaire du système hôte. |
| `auto_update_cli` | boolean | Non | Indique si `oma update` met aussi à jour la CLI. La commande attend le gestionnaire de paquets et vérifie quelle version PATH sélectionne. Valeur par défaut : `true` (désactivez avec `false`). Si la CLI est plus ancienne que les assets du projet, `oma update` met d'abord à jour la CLI et demande de le relancer ; s'il ne peut pas, il s'arrête sans modifier les assets. |
| `telemetry` | boolean | Non | Activation de la télémétrie du fournisseur. Valeur par défaut : `false`. |
| `agents` | map | Non | Surcharges partielles par agent (objet `AgentSpec` uniquement), fusionnées superficiellement avec les valeurs par défaut du preset. |
| `models` | map | Non | Slugs de modèles définis par l'utilisateur, auparavant stockés dans `models.yaml`. |
| `mcp.devtools_browsers` | list | Non | Navigateurs pour DevTools MCP : `aside`, `chrome`, `ego` ou `firefox`. Une valeur omise conserve la configuration existante ; `[]` désactive explicitement le serveur de navigateur. |

> **Format de configuration :** OMA lit la configuration partagée dans `.agents/oma-config.yaml`. Utilisez `.agents/oma-config.local.yaml` pour les réglages de votre machine. Les commandes d’installation, de liaison et de mise à jour ajoutent ce fichier à `.gitignore`. Un fichier local invalide interrompt le chargement de la configuration. `OMA_MODEL_PRESET` remplace la valeur du fichier pour le processus courant.

### Résolution du fournisseur {#vendor-resolution}

Lorsqu'un agent est lancé, la CLI résout ses paramètres en deux étapes : `agents.<id>`, puis le runtime (`model_preset: auto`) ou l'entrée du preset intégré sélectionné pour le rôle. Un rôle que le preset ne liste pas suit le runtime. Avec `model_preset: auto`, la configuration native du runtime courant fournit le modèle ; un runtime inconnu utilise `agents.default.cli`. Voir [Modèles par agent](../guide/per-agent-models.md) pour la matrice complète.

---

## Vérification : `oma doctor` {#verification-oma-doctor}

Après l'installation et la configuration, vérifiez que tout fonctionne :

```bash
oma doctor
```

Cette commande vérifie :
- l'installation et l'accessibilité de la CLI de l'hôte sélectionné ; les outils facultatifs sont signalés séparément ;
- la validité des entrées des serveurs MCP configurés (par exemple `oma-code`, Gortex, Serena, Context7 ou DevTools) ;
- la présence des fichiers de compétences et la validité de leur frontmatter SKILL.md ;
- la validité des symlinks et des scripts de hooks ;
- la bonne configuration des hooks dans les fichiers de paramètres des fournisseurs ;
- l'accessibilité des fournisseurs sélectionnés pour l'intelligence du code et la mémoire (avec Gortex, aussi l'appartenance du projet courant à l'ensemble suivi par le daemon) ;
- Pour Serena, `oma doctor` vérifie le `PATH` et l’entrée MCP.
- la validité de `oma-config.yaml` et la présence des champs requis.

En cas de problème, `oma doctor` identifie l'élément manquant ou invalide et distingue les blocages de la première tâche des avertissements concernant les intégrations facultatives.

Pour inspecter le modèle et la CLI résolus pour chaque agent, exécutez :

```bash
oma doctor --profile
```

Voir [Modèles par agent](../guide/per-agent-models.md) pour la matrice complète et les détails de migration.

---

## Mise à jour {#updating}

### Mise à jour de la CLI {#cli-update}

```bash
oma update
```

Cette commande met à jour la CLI globale oh-my-agent vers la dernière version.

### Mise à jour des compétences du projet {#project-skills-update}

Les compétences et workflows d'un projet peuvent être mis à jour via la GitHub Action (`apps/update-action/`) pour les mises à jour automatisées, ou manuellement en relançant l'installateur :

```bash
bunx oh-my-agent@latest
```

L'installateur détecte les installations existantes et propose une mise à jour tout en conservant votre `oma-config.yaml` et votre configuration personnalisée.

---

## Et ensuite {#what-is-next}

Ouvrez votre projet dans l'IDE ou la CLI IA sélectionné et commencez à utiliser oh-my-agent. Le routage des compétences dépend de l'hôte ; les hooks activés peuvent détecter les workflows. Essayez :

```text
"Build a login form with email validation using Tailwind CSS"
```

Vous pouvez aussi utiliser une commande de workflow :

```text
/plan authentication feature with JWT and refresh tokens
```

Consultez le [Guide d'utilisation](/docs/guide/usage) pour des exemples détaillés, ou découvrez les [Agents](/docs/core-concepts/agents) pour comprendre le rôle de chaque spécialiste. Si l'installation ou un hook ne se comporte pas comme prévu, consultez [Dépannage](../guide/troubleshooting.md).
