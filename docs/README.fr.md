# oh-my-agent

**Livre plus de 400 contributions par jour.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## Installation

### Pour les humains

Lance ceci depuis la racine de ton projet.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### Pour les agents IA

Colle ceci dans ton agent de code :

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

Le [guide d'installation pour agent](./agent-install.md) couvre la configuration non interactive et la vérification. Si tu es l'agent, lis ce guide et fais l'installation.

Ouvre ensuite ton agent et tape `/oma-mode build a TODO app with login`.

oh-my-agent (`oma`) transforme Claude Code, Codex CLI, Cursor et d'autres agents de code en une équipe. Un planificateur découpe le travail, des ingénieurs construisent en parallèle, un relecteur vérifie le résultat et un débogueur corrige la cause racine.

<a id="start-with-your-task"></a>
## Commence par ta tâche

Choisis une tâche. Charge un skill dans l'agent que tu utilises déjà, ou installe toute l'équipe.

| Ta tâche | Point de départ | Première demande |
|---|---|---|
| [Relire du code écrit par une IA](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | « Relis ce diff pour les bugs et les contrôles manquants. Cite les lignes concernées. » |
| [Concevoir un écran d'administration](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | « Relis la hiérarchie et la densité du tableau de notre page d'administration. » |
| [Corriger un test en échec](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | « Reproduis cet échec de test, corrige sa cause et lance les contrôles concernés. » |
| Relire les frontières du système | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | « Relis la frontière entre notre API et le worker. » |
| Faire tourner toute l'équipe | [Installer oma](#install) | `/oma-mode add login to this app` |

Lance la commande `skills use` dans le terminal de ton agent. Elle charge ce seul skill. Pour l'équipe complète avec les workflows, [installe oma](#install). Les autres options sont dans [Choisir une configuration](../web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

Après l'installation, lance `oma doctor`. [Tes 5 premières minutes](#your-first-5-minutes) commencent par une tâche en lecture seule, avant les workflows d'équipe.

## Ce que tu obtiens

Les **workflows**, c'est ce que tu tapes (ou que tu dis, tout simplement). Ils font appel aux **rôles**, les spécialistes. Les **skills**, c'est le savoir-faire : chaque rôle porte les siens, et ton agent charge les autres dès qu'une tâche en a besoin.

| | Ce que ça t'apporte | À essayer |
|---|---|---|
| **Rôles spécialisés** | PM, architecte, ingénieurs backend, frontend, mobile, base de données et infra, relecteur QA, débogueur, refactoriseur, curateur de docs, chercheur ([fais-leur connaissance](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflows** | Des slash commands, de `/brainstorm` et `/plan` à `/review`, `/debug` et `/scm`. Les modes persistants se lancent aussi quand une simple demande les nomme | « ultrawork: add rate limiting » |
| **Skills** | Du savoir-faire métier qui ne se charge que lorsqu'une tâche en a besoin : UI, APIs, schémas, Terraform, CI, sécurité, git, observabilité | se charge tout seul, p. ex. « add a Terraform S3 bucket » |
| **Des fichiers que tu peux ouvrir** | Plans, documents de conception, contrats d'API, ADR, notes de bug, résultats par agent, preuves de sécurité, explicateurs HTML, récapitulatifs | `ls .agents/results` |
| **Recherche et contenu** | Recherche sourcée, études de marché, articles scientifiques, decks de slides, vidéos MP4, images, voix en local, PDF/HWP/Office vers Markdown | `/video`, `/convert` |
| **Un dossier, de nombreux runtimes** | Un seul répertoire `.agents/` portable, écrit dans les fichiers de configuration propres à chaque runtime | `oma link cursor` |

**[Installation](#install)** · **[5 premières minutes](#your-first-5-minutes)** · **[L'équipe](#meet-the-team)** · **[Quel workflow ?](#how-the-team-works-together)** · **[Tout ce qu'il contient](#everything-in-the-box)** · **[Compatibilité](#works-with)** · **[FAQ](#faq)** · **[Docs](https://firstfluke.com/oh-my-agent/)**

<a id="installation-details"></a>
## Détails d'installation

Le script installe [bun](https://bun.sh) s'il manque, installe la commande `oma` globalement (`bun install --global oh-my-agent`, étape sautée si `oma` est déjà dans ton PATH), puis lance la configuration interactive. Les hooks (détection de mots-clés et le Stop gate) et plusieurs workflows appellent la commande `oma` installée globalement. Les hooks ne font silencieusement rien s'ils ne la trouvent pas. Si tu te passes du script, installe-la toi-même avec `bun install --global oh-my-agent` (`npm install --global oh-my-agent` ou `brew install oh-my-agent` fonctionnent aussi).

<details>
<summary>Windows, ou sans le script d'installation</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# Tout OS avec bun installé : la même installation, plus la commande globale `oma`
bun install --global oh-my-agent
oma
```

Sous Windows, l'installateur masque Antigravity, Hermes et Kimi, et le wrapper des hooks est un script bash. Le MCP navigateur Aside, sélectionné par défaut, s'installe via `bash` : désélectionne-le si tu n'as pas bash.

</details>

La configuration conserve ta langue de réponse enregistrée ou la détecte depuis le système. Elle demande quels runtimes d'agents brancher, les fournisseurs de capacités, un MCP navigateur, un preset de modèles et un preset de skills. **Choisis `All` pour les références de skills utilisées par tous les workflows** : les presets de domaine en omettent certains. La disponibilité des fournisseurs et la vérification des tâches restent des contrôles distincts.

Choisis un preset explicitement quand tu veux les skills d'un domaine :

```bash
oma install --preset frontend --yes
```

Cela sélectionne les neuf skills du preset frontend. L'installateur configure quand même le runtime, les fournisseurs et les fichiers de workflows partagés, et conserve les skills déjà installés. La sélection personnalisée est disponible dans l'installateur interactif. Voir les [valeurs de presets](../web/docs/getting-started/installation.md#presets) et les [dépendances des workflows](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>Ce que fait aussi l'installateur par défaut</summary>

- Installe **bun** (obligatoire). Tente d'installer **uv**, dont ont besoin les skills pour les PDF, les diapositives et les marchés, et télécharge **`oma-code`** dans `~/.oma/tools/`, vérifié avec son SHA-256. Continue avec un avertissement si l'un d'eux échoue.
- Présélectionne le MCP navigateur **Aside** dans la configuration interactive, et ne l'installe avec `curl -fsSL https://releases.aside.com/install.sh | bash` que si tu le laisses sélectionné. Désélectionne-le à l'étape du MCP navigateur, ou change-le plus tard avec `oma update mcp`.
- Utilise **AgentMemory** pour la mémoire sémantique, ce qui exécute `bun install -g @agentmemory/agentmemory` et l'enregistre comme service de connexion (launchd, unité utilisateur systemd ou tâche planifiée Windows). Choisis le fournisseur `none` ou définis `OMA_NO_AGENTMEMORY=1` pour t'en passer.
- Demande avant de lier des skills dans le dossier de Hermes de ton répertoire personnel. Dans `$HOME` sans `--global`, il demande une confirmation.
- Écrit certains fichiers hors du projet sans demander : `~/.claude.json` (marque le projet comme espace de travail Claude Code de confiance), `~/.cursor/cli-config.json` (désactive l'attribution des commits de Cursor), `~/.grok/config.toml` (télémétrie) et `~/.gemini/antigravity-cli/` (HUD), chacun uniquement pour un vendor que tu as sélectionné.
- Écrit des **désactivations de télémétrie** dans les paramètres des vendors (Claude `DISABLE_TELEMETRY=1`, qui désactive aussi Claude Code Remote Control ; statistiques d'utilisation de Gemini, Qwen, Codex et Grok). Définis `telemetry: true` pour garder les valeurs par défaut des vendors.
- Désactive la **sauvegarde automatique de mémoire de Qwen Code** en ajoutant `memory.enableManagedAutoMemory: false` lorsque le réglage est absent. Les préférences explicites `true` ou `false` et les autres réglages de mémoire sont conservés.
- Ajoute à `.claude/settings.json` les paramètres Claude Code non définis, dont `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` et des flags env qui désactivent l'auto memory, l'adaptive thinking, le signalement d'erreurs et les instructions git intégrées. Les valeurs que tu as déjà définies sont conservées.
- Laisse Claude Code exécuter `git add`, `ls`, `oma` et les outils de `oma-code` **sans demander** (`permissions.allow` dans `.claude/settings.json`), et Qwen Code `ls` et `oma` (`.qwen/settings.json`). Pour que la question soit de nouveau posée, répète l'entrée sous `permissions.ask` ; une entrée que tu supprimes seulement revient au prochain `oma update`.
- Ajoute un **trailer de co-auteur** : l'attribution des commits de Claude Code devient `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` et les PR reçoivent une ligne "Generated with oh-my-agent". Définis `scm.co_author.enabled: false` pour le désactiver.
- Installe dans `.githooks/` un **garde commit-msg** qui rejette les adresses `Co-authored-by` non listées. Seule la première installation d'un projet définit `git config --local core.hooksPath .githooks`, et seulement si rien d'autre ne gère les hooks. Définis `scm.co_author.enforce_hook: false` pour t'en dispenser.
- `oma update` met à jour la CLI `oma` en arrière-plan (`auto_update_cli: false` ou `OMA_SKIP_VERSION_CHECK=1` pour l'arrêter) et télécharge le `oma-code` correspondant. Si la CLI est plus ancienne que les assets du projet, `oma update` met à jour la CLI puis s'arrête pour que vous le relanciez ; s'il ne peut pas, il se termine sans rien modifier (`--allow-downgrade` permet de passer outre).
- Si les ressources du projet sont plus récentes que la CLI `oma`, `oma hook` signale à l'agent une fois par session que des hooks peuvent être ignorés jusqu'à la mise à jour de la CLI et, sauf `auto_update_cli: false`, met à jour la CLI seule en arrière-plan (au plus toutes les six heures ; le résultat est conservé dans `.agents/state/cli-self-update.json`). Un hook n'exécute jamais `oma update`. `OMA_SKIP_VERSION_CHECK=1` désactive la vérification.
- Les exécutions non interactives (`-y`, `OMA_YES=1`, `CI=true`) utilisent le preset de skills `All`, sauf si `--preset` en choisit un autre, plus `model_preset: auto` et Python comme langage backend. Elles ne sélectionnent aucun MCP navigateur (et sautent le script d'installation d'Aside), sauf si `mcp.devtools_browsers` en liste déjà un.

</details>

<details>
<summary>Presets de skills</summary>

| Preset | Skills |
|--------|--------|
| **All** | **Tous les skills** (recommandé) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack sans mobile ni tf-infra |
| Fullstack Mobile | Fullstack sans frontend ni tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Choisis les skills un par un |

Parmi les presets nommés, seul `All` inclut docs, security, refactor, explanation, recap, video, slide et skill-creation (ou choisis-les dans `Custom`). Research et Content n'ont pas les skills sur lesquels reposent `/plan`, `/review`, `/debug`, `/architecture` et `/brainstorm`. Voir [Workflows qui ont besoin de skills hors d'un preset](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

<a id="your-first-5-minutes"></a>
## Tes 5 premières minutes

1. **Choisis ta configuration.** Pour la tâche ci-dessous, charge `oma-scm` avec `bunx skills use first-fluke/oh-my-agent@oma-scm`, ou utilise la commande d'installation du runtime ci-dessus. [Choisir une configuration](../web/docs/getting-started/choose-setup.md) explique les deux chemins.
2. **Pour une installation du runtime, vérifie l'installation :**

   ```bash
   oma doctor
   ```

   Le rapport montre l'état de la CLI et des fichiers de skills. Ses comptes de skills reflètent les fichiers présents, y compris les skills conservés ; ils peuvent différer de la sélection du preset courant. Si `oma` est introuvable, ouvre un nouveau terminal ou lance `bun install --global oh-my-agent`.
3. **Ouvre un dépôt Git existant et lance une tâche en lecture seule.** `oma-scm` est inclus dans chaque preset nommé ; inclus-le quand tu utilises la sélection Custom.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Vérifie le résultat.** La branche et les changements rapportés doivent correspondre à la sortie Git. Charger des instructions ou terminer l'installation n'établit pas que cette tâche a tourné.

Pour un travail plus large, choisis un workflow dont les skills référencés sont installés. `/oma-mode` prend un objectif formulé simplement et choisit le workflow à ta place ; [Comment l'équipe travaille ensemble](#how-the-team-works-together) compare les workflows d'équipe.

<a id="meet-the-team"></a>
## Fais connaissance avec l'équipe

Ton propre agent dirige l'équipe. Dans `/work` et `/ultrawork`, il confie chaque tâche au bon spécialiste, qui s'exécute comme son propre sous-agent. `/plan`, `/architecture` et `/docs` s'exécutent dans ta session courante avec le skill du rôle concerné, et `/review` et `/debug` font appel à leur spécialiste quand le périmètre est large. Quand un rôle tourne sur la CLI d'un autre vendor, `oma agent spawn` l'y exécute. Dans [Orca](https://github.com/stablyai/orca), chaque spécialiste tourne à la place comme worker Orca, sur le vendor pour lequel le rôle est configuré.

| Ton spécialiste | Porte | Pour l'appeler | Ce qu'il laisse |
|---|---|---|---|
| **Product manager** (`pm-planner`) | oma-pm | `/plan` | Un JSON de plan et un tracker dans `docs/plans/work/` pour le travail Medium et Complex (les demandes Simple reçoivent une recommandation directe) |
| **Architecte** (`architecture-reviewer`) | oma-architecture | `/architecture` | Un ADR ou une recommandation dans `.agents/results/architecture/` |
| **Ingénieurs backend, frontend, mobile, base de données et infra** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Du code, des tests et un fichier `result-<agent>` par tâche |
| **Relecteur QA** (`qa-reviewer`) | oma-qa | `/review` | Des constats classés de CRITICAL à LOW, chacun avec file:line et du code de correction |
| **Débogueur** (`debug-investigator`) | oma-debug | `/debug` | Un correctif minimal, un test de régression et un rapport de bug dans `.agents/results/bugs/` |

<details>
<summary>Les autres rôles, et les skills sans rôle</summary>

| Ton spécialiste | Porte | Pour l'appeler | Ce qu'il laisse |
|---|---|---|---|
| **Refactoriseur** (`refactor-engineer`) | oma-refactor | la phase REFINE de `/ultrawork` | Des changements par petites étapes qui préservent le comportement et un fichier `result-<agent>` par tâche |
| **Curateur de docs** (`docs-curator`) | oma-docs | `/docs`, ou « verify docs » | `docs/generated/doc-refs.json` et les patchs de doc que tu approuves |
| **Chercheur** (`research-explorer`) | oma-search, oma-market, oma-scholar | une demande de recherche | Des sources citées avec leur provenance ; des briefs de marché dans `.agents/results/market/` |
| **Ingénieur** (`engineer`) | les compétences que demande la modification | `/oma-mode`, `/work` | Une modification à cheval sur plusieurs compétences, comme une API avec son écran, et un fichier `result-<agent>` |
| **Juge** (`judge`) | — | `/oma-mode` | Un verdict pour chaque critère de fin, dans `.agents/results/` |

L'ingénieur infra (`tf-infra-engineer`) a pour consigne de demander avant tout `apply` ou `destroy` destructif ou en production. Les autres skills (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, contenu et médias) n'ont pas de rôle dédié. Ton agent les charge lui-même et, pour la plupart, l'injecteur de skills suggère le bon à partir de ton prompt.

</details>

<a id="how-the-team-works-together"></a>
## Comment l'équipe travaille ensemble

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Chaque étape passe un fichier à la suivante. `/brainstorm` enregistre une conception que `/plan` lit, et `/plan` écrit un plan dans lequel chaque tâche a un agent, des dépendances, des critères d'acceptation et une commande de vérification. `/work` charge un `plan-*.json` existant (ou en fait créer un par le PM s'il n'y en a pas), lance les ingénieurs en parallèle niveau par niveau, vérifie les tâches et enchaîne les boucles de revue et de correction QA. `/ultrawork` ajoute cinq phases à portes avec des revues isolées, autant que le changement en demande. Saute les étapes dont tu n'as pas besoin ; chaque étape fonctionne aussi seule.

**Quel workflow doit piloter l'équipe ?**

| Tu veux | Lance | Comment ça se termine |
|---|---|---|
| Énoncer un objectif et laisser oma piloter | `/oma-mode` | Choisit la route, l'exécute sans te demander laquelle utiliser, et continue jusqu'à ce qu'un juge en contexte neuf valide chaque critère de fin ; s'arrête avec un rapport partiel quand des critères sont bloqués ou après 5 itérations |
| Juste un plan | `/plan` | Un fichier de plan pour un travail multi-domaines, ou une recommandation directe pour un petit travail |
| Une fonctionnalité qui couvre plusieurs domaines, ou exécuter un fichier `/plan` existant | `/work` | Charge un `plan-*.json` existant ou en fait créer un par le PM, lance les ingénieurs en parallèle niveau par niveau, vérifie les contrôles de chaque tâche (jusqu'à 3 tentatives) et enchaîne les boucles de revue et de correction QA (constats CRITICAL et HIGH, jusqu'à 2 tours de revue) |
| Le même build, avec des revues isolées | `/ultrawork` | Cinq phases à gates (PLAN, IMPL, VERIFY, REFINE, SHIP) avec jusqu'à 10 revues, autant que le changement en demande, toujours dans une session de relecteur neuve |
| L'équipe sur minuterie | `oma schedule create qa-reviewer "review open PRs" --every 2h` | Un log Markdown par exécution dans `~/.oma/schedule/runs/<id>/` |

Une slash command lance un workflow : `/work` dans la plupart des runtimes, `/skill:work` dans Kimi Code et Pi. OpenCode utilise `@work` et ZCode `$work` ; dans Codex, nomme le workflow dans ton message ([détails](./SUPPORTED_AGENTS.md#skills-and-workflows)). Une simple demande n'en lance pas, mais sur les runtimes dotés d'un prompt hook, elle reçoit quand même une suggestion de skill : des banques de mots-clés multilingues analysent le prompt et orientent ton agent vers les skills correspondants (« run a security audit » fait intervenir `oma-qa`). La suggestion est indicative, et les mots-clés à l'intérieur des blocs de code sont ignorés.

`/oma-mode`, `/work` et `/ultrawork` sont **persistants** quand tu les invoques par leur nom, en slash command ou en texte libre (« ultrawork: add rate limiting »). L'agent est alors renvoyé au travail quand il essaie de s'arrêter trop tôt (jusqu'à 5 fois après chacun de tes messages), jusqu'à ce que tu dises **« workflow done »** ou simplement « stop ». Ces workflows sont les seuls qu'une simple phrase peut lancer, et uniquement par leur nom.

**Pas encore mesuré.** On ne sait pas encore si oma donne de meilleurs résultats que Claude Code seul. Un [essai sur un seul prompt](../benchmarks/README.md) montre comment il travaille et ce qu'il coûte : de 4,04 $ à 8,19 $ pour chacun des quatre builds avec oma, 2,37 $ pour l'unique build avec Claude Code seul. Si peu de builds ne permettent pas de classer les outils.

<details>
<summary>Tous les workflows</summary>

| Commande | Ce qu'elle fait |
|---------|--------------|
| `/architecture` | Pèse les arbitrages de conception et produit une recommandation, une revue ou un ADR |
| `/brainstorm` | Explore idées et contraintes, et produit une conception validée avant la planification |
| `/convert` | Convertit des PDF/HWP/Office en Markdown, ou transcode images, vidéo et audio avec ffmpeg |
| `/debug` | Reproduit un bug, corrige la cause racine, écrit un test de régression et cherche des motifs similaires |
| `/deepinit` | Rédige l’AGENTS.md dont une base de code existante a besoin ; les autres documents sur demande |
| `/design` | Cadre une tâche de design et livre des constats, DESIGN.md ou des tokens via oma-design |
| `/docs` | Trouve les références de doc cassées et propose des patchs pour les docs touchées par un diff |
| `/explain` | Transforme un diff, une PR, une branche ou un sujet en explicateur HTML interactif autonome |
| `/oma-mode` | Prend un objectif, choisit la route, l'exécute et continue jusqu'à atteindre l'objectif ou une limite (persistant) |
| `/plan` | Découpe une feature en tâches priorisées avec des contrats d'API |
| `/recap` | Résume ton historique de conversations IA sur une journée ou une période |
| `/review` | Passe en revue la sécurité (OWASP Top 10), la performance, l'accessibilité (WCAG 2.2 AA) et la qualité du code |
| `/schedule` | Enregistre une tâche d'agent qui s'exécute à intervalle récurrent |
| `/scm` | Gère branches, merges, conflits, worktrees et Conventional Commits |
| `/security` | Scanne le code source, les skills d'agents et les composants MCP, valide les constats et met en place des gates CI |
| `/stack-set` | Détecte ta stack technique et génère des références spécifiques pour les skills de domaine |
| `/ultrawork` | Cinq phases (PLAN, IMPL, VERIFY, REFINE, SHIP), chaque revue dans une session de relecteur neuve (persistant) |
| `/video` | Transforme un brief en MP4 fini via un pipeline utilisable sans clés |
| `/work` | Workflow d'équipe multi-agents canonique : charge ou crée un plan, fait tourner les spécialistes en parallèle, vérifie les tâches et lance la revue QA (persistant) |

Un test évalue la précision du déclenchement sur un corpus annoté de 212 prompts en anglais et en coréen. La CI échoue si le taux de false-fire dépasse 10 % ou si celui de missed-fire dépasse 20 %. Lors de la dernière mesure, ces taux étaient de **0 % de missed-fire et 0 % de false-fire**. Référence complète : [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## Tout ce qu'il contient

<details>
<summary><strong>Planifier et concevoir</strong> : <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Commande | Ce qu'elle fait | Écrit |
|---|---|---|
| `/brainstorm` | Pose une question de clarification à la fois et propose 2-3 approches qui fonctionnent différemment, puis passe la main à `/plan`. N'écrit pas de code | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Classe le travail en Simple, Medium ou Complex ; pour le travail Medium et Complex, le découpe en tâches, chacune avec un agent, des dépendances, des critères d'acceptation et une commande de vérification, et définit des contrats d'API quand le travail franchit une frontière | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, des contrats dans `.agents/results/api-contracts/` si nécessaire |
| `/architecture` | Lit d'abord les décisions antérieures, compare au moins 2 options et marque les ADR remplacés comme superseded | Un ADR ou une recommandation dans `.agents/results/architecture/` |
| `/design` | Établit le périmètre et le contexte, sélectionne les consignes de design adaptées à la tâche, puis livre des constats d'audit, `DESIGN.md` ou des tokens alignés sur le système de tokens existant du projet | Constats, `DESIGN.md`, tokens de design |

</details>

<details>
<summary><strong>Construire</strong> : les skills de domaine, plus <code>/stack-set</code> pour les adapter à ta stack</summary>

| Skill | Construit |
|---|---|
| oma-frontend | Des UI React/Next.js ou Angular qui suivent tes tokens et tes règles d'i18n et d'accessibilité |
| oma-backend | APIs, auth et accès aux données, en couches router → service → repository |
| oma-mobile | Des apps Flutter, React Native ou Swift |
| oma-db | Schémas, migrations, optimisation de requêtes, plans de récupération vectorielle/RAG |
| oma-tf-infra | Du Terraform pour n'importe quel cloud, avec les risques de drift, de changements destructifs et de coût signalés |
| oma-dev-workflow | Tâches mise, lint/format/typecheck, commitlint, hooks git, CI/CD et releases |
| oma-observability | OpenTelemetry, SLOs, alerting et forensique d'incidents |

`/stack-set` lit tes manifestes et écrit des références spécifiques à ta stack pour les skills backend, frontend et mobile. Dans un monorepo, les ingénieurs frontend, backend et mobile démarrent dans le premier dossier habituel qui existe, comme `apps/web` ou `apps/api` ; utilise `-w` pour tout autre dossier.

</details>

<details>
<summary><strong>Relire, corriger et livrer</strong> : <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| Commande ou skill | Ce qu'elle fait | Écrit |
|---|---|---|
| `/review` | Un audit des dépendances, puis OWASP Top 10, performance, WCAG 2.2 AA et qualité du code. Chaque constat reçoit file:line et du code de correction | Le rapport dans le chat et dans `.agents/results/result-review-<session>.md` |
| `/security` | Scanne ton code source, tes skills d'agents et tes serveurs MCP (Cisco Skill and MCP Scanner ; Deepsec ou Cloudflare `security-audit` sur demande) et valide les constats. Les tests d'intrusion ne s'exécutent que sur demande explicite, contre une plateforme d'exécution que tu fournis et que tu as vérifiée. Le workflow exige qu'un moteur qui n'a pas pu s'exécuter soit signalé en échec, et non comme propre | `.agents/results/security/<run-id>/` |
| `/debug` | Reproduit l'échec, corrige la cause racine avec un changement minimal, ajoute un test de régression et cherche le même motif ailleurs | Le correctif et le test, et un rapport de bug dans `.agents/results/bugs/` |
| oma-refactor | Change la structure sans changer le comportement : d'abord des tests de caractérisation, puis de petites étapes de refactor uniquement | `.agents/results/refactor/` |
| `/scm` | Conventional Commits découpés par changement logique ; branches, merges, rebases et worktrees | Commits et branches |

</details>

<details>
<summary><strong>Docs et connaissances</strong> : <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, translation</summary>

| Commande ou skill | Ce qu'elle fait | Écrit |
|---|---|---|
| `/deepinit` | Note ce que le code ne dit pas, pour que les agents travaillent correctement dans un repo existant | `AGENTS.md` |
| `/docs` | Trouve les références cassées, patche les docs touchées par un diff (uniquement les patchs que tu approuves) et repère les traductions obsolètes | `docs/generated/doc-refs.json`, docs patchées |
| `/explain` | Transforme une PR, une branche ou un changement indexé en walkthrough HTML avec un quiz de 5 questions, ou un sujet en explicateur visuel d'une page | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Résume tes conversations IA, tous outils confondus, sur une journée ou une période | `.agents/results/recap/<date>.md` |
| oma-translation | Une traduction qui se lit comme un texte natif ; placeholders, code et clés de locale restent inchangés | Texte traduit |

</details>

<details>
<summary><strong>Recherche</strong> : recherche, marché, articles, rédaction académique</summary>

| Skill | Ce qu'il fait | Écrit |
|---|---|---|
| oma-search | Recherche dans les docs, le web et le code, en précisant ce qui a été lu et ce qui n'a été consulté que par extraits | Résultats sourcés |
| oma-market | Pain points, tendances et concurrents à partir de signaux communautaires, structurés avec SWOT, les 5 forces de Porter et PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Recherche d'articles qui lit un fichier compact d'affirmations (format Knows, environ 700 tokens) au lieu du PDF complet (environ 10K tokens) | `<paper>.knows.yaml` |
| oma-academic-writing | Rédige et audite de la prose académique selon une grille d'évaluation | Ton fichier |

</details>

<details>
<summary><strong>Contenu et médias</strong> : <code>/video</code>, <code>/convert</code>, slides, images, voix</summary>

| Commande ou skill | Ce qu'elle produit | Écrit |
|---|---|---|
| `/video` | Shorts, vidéos explicatives ou démos en MP4 fini ; les fournisseurs à clé ont des solutions de repli sans clé | `.agents/results/videos/<run>/` avec un manifeste |
| oma-slide | Decks HTML en 1920×1080, exportés en PDF, PNG ou PPTX | `.agents/results/slides/<session>/` |
| oma-image | Des images via les CLI de vendors auxquelles tu es connecté, côte à côte si tu veux comparer | `.agents/results/images/<run>/` |
| oma-voice | Synthèse vocale et transcription en local via l'app Voicebox | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP ou Office vers Markdown ; conversion d'images, de vidéo et d'audio via ffmpeg | À côté du fichier d'entrée |

Ces pipelines signalent une source ou une clé vendor manquante au lieu de renvoyer en silence un résultat appauvri.

</details>

<details>
<summary><strong>Des hooks qui s'exécutent sans qu'on les appelle</strong></summary>

| Hook | Ce qu'il fait | Désactivation / limite |
|---|---|---|
| Lancement par mot-clé | Lance `/oma-mode`, `/work` ou `/ultrawork` quand une simple demande le nomme | Les questions, les phrases qui ne font que mentionner le nom, le texte collé et les blocs de code sont ignorés |
| Injecteur de skills | Oriente ton agent vers les bons skills pour le prompt | En pause tant qu'un workflow persistant est actif |
| Stop gate | Renvoie un workflow persistant au travail, sauf dans Orca ou tant que ses sous-agents tournent ; avec `oma goal set --gate test`, l'arrêt est autorisé quand ce script sort avec le code 0 en moins de 25 s | Dis « workflow done » ; le blocage se lève aussi après 5 blocages sans message de ta part |
| Garde refactor | À l'arrêt, signale à `refactor-engineer` les fichiers modifiés de plus de 500 lignes | Opt-in : `refactor_guard.enabled` |
| Garde des rôles | Dans Claude Code et Codex, empêche les rôles qui ne font que relire ou rechercher de modifier le projet, et tous les rôles de modifier `.agents/` | `role_guard.enabled: false` ; une modification faite par le shell n'est pas vue |
| Garde secrets | Bloque `git add` de `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` et fichiers similaires | Préfixe cette seule commande par `OMA_SCM_ALLOW_SECRETS=1` |
| Garde recherche de code | Bloque la recherche récursive native dans le projet pour que l'agent utilise `oma-code`, Serena ou Gortex. Une commande qui fait aussi autre chose s'exécute, avec un indice | `providers.code_intelligence_guard: off` |
| Filtre de tests | Ne garde que les échecs et les résumés de la sortie des tests, pour dépenser moins de tokens | `OMA_TEST_FILTER=0` |
| Mémoire de session | Quand tu changes de session ou en reprends une (ou après une compaction), réinjecte les événements récents de la session active, plus le rappel AgentMemory | Le fournisseur de mémoire `none` ou `OMA_NO_AGENTMEMORY=1` désactive le rappel ; le snapshot local des événements reste |

`oma hook probe` vérifie que les prompt hooks d'oma acceptent l'entrée de hook de chaque runtime (il ne lance pas le runtime). Les hooks branchés par chaque runtime figurent dans [Différences entre hôtes](#host-differences).

</details>

<details>
<summary><strong>Agents parallèles et sessions</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` exécute un rôle sur Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi ou Qwen Code, avec `--isolation worktree` et `--fallback-vendors`. Ces cibles de dispatch font partie des intégrations de l’installateur.
- `oma run worktrees` donne à chaque tâche d’un plan son propre dossier. `oma run merge` vous demande votre accord, commite et fusionne les tâches terminées, puis exécute les vérifications du plan sur le résultat.
- Ajoute `--read-only` pour une revue : l'agent ne modifie aucun fichier, et sa réponse est enregistrée comme rapport. Claude Code, Codex, Grok et Qwen Code démarrent comme avec `oma agent review`, et Pi démarre sans `edit`, `write`, `bash` ni `powershell`. Les autres CLI exigent un `read_only_flag` explicite ; un flag absent, vide ou connu comme conflictuel arrête le dispatch. Les flags personnalisés déclarent leur prise en charge dans ta CLI ou ton wrapper. Les exclusions d'outils de Pi ne restreignent pas les outils d'extension ou MCP arbitraires ; OMA n'ajoute pas de bac à sable du système d'exploitation.
- `oma state list --all-projects` et `oma state get <sid>` : les sessions et chaque événement enregistré.
- `oma stats get` (métriques de productivité), `oma retro` (une rétrospective git), `oma recap --window 7d` (ce que tu as fait dans tes outils IA).
- `oma visualize --affected <paths>` : quels skills, workflows, agents et vérifications dépendent des fichiers `.agents/` que tu as modifiés.

</details>

<details>
<summary><strong>Intelligence de code, mémoire et MCP</strong></summary>

| Emplacement | Par défaut | Alternatives |
|---|---|---|
| Docs | Context7 | — |
| Recherche Web | Recherche native du runtime | Brave Search |
| Intelligence de code | `oma-code` | Serena, Gortex (expérimental) |
| Mémoire sémantique | AgentMemory | Honcho (expérimental), none |
| MCP navigateur | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` est le programme propre à OMA pour les questions sur le code. Il cherche dans tous les fichiers et trouve les symboles, les définitions, les utilisations et les erreurs en TypeScript, JavaScript, Python et Dart. Dans les hôtes pris en charge, l’agent apprend aussi après chaque modification et chaque commande shell quelles erreurs sont nouvelles. Une question démarre ce dont elle a besoin puis l’arrête : rien ne continue de tourner. Le choix du fournisseur est indépendant du runtime de l’agent ; les capacités varient selon le fournisseur et l’hôte.

Sur 883 nouvelles questions sur du code TypeScript, Python et Dart, `oma-code 0.3.1` a donné 874 bonnes réponses, Serena 869 et Gortex 677 sur les 853 qu’il propose. `oma-code` est en tête en TypeScript et JavaScript. Serena est en tête en Dart, ainsi que lorsque chaque type de question compte à la fréquence où les agents le posent. Sur l’ensemble des types, la différence entre les deux peut tenir au hasard. Nous avons écrit les questions nous-mêmes. Tous les chiffres, et ce qui n’y est pas équitable : [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

Les agents se coordonnent via de simples fichiers dans `.agents/state/`, sans service externe. Détails : [Fournisseurs de capacités](./capability-providers.md).

</details>

<details>
<summary><strong>S'améliorer avec le temps</strong></summary>

- `oma skill eval` mesure le gain d'un skill par rapport à une baseline sur des tâches mises de côté (held-out) ([guide skill-eval](../web/docs/guide/skill-eval.md)).
- `oma emit` exporte la source `.agents/` en package Agent Skills, en package Agent Plugins, en marketplace de plugins Claude Code ou en `AGENTS.md`.

</details>

<details>
<summary><strong>Configuration et garde-fous</strong></summary>

- Un unique `.agents/oma-config.yaml`, qui t'appartient, survit aux mises à jour (seul `oma update --force` le réinitialise) ; des overlays privés `.local.yaml` peuvent s'y superposer. `language` définit la langue de réponse.
- Les règles de projet (backend, commit, database, debug, design, etc.) se chargent comme règles natives dans Claude Code et Cursor, et sont indexées dans le bloc `AGENTS.md` géré, écrit pour Codex, Qwen Code et Pi.
- Les mises à jour conservent des sauvegardes de configuration et de migration dans `.agents/backup/` ; les skills et workflows livrés sont remplacés sur place, alors garde tes modifications locales en dehors. `oma uninstall --dry-run` montre ce qui serait supprimé. `first-fluke/oma-update-action@v1` lance `oma update` en CI et ouvre une PR.

</details>

<details>
<summary><strong>Tous les skills</strong></summary>

| Skill | Ce qu'il fait |
|---|---|
| **oma-academic-writing** | Rédige, révise et audite la prose académique |
| **oma-architecture** | Évalue les arbitrages d'architecture et trace les frontières de modules avec une analyse ADR/ATAM/CBAM |
| **oma-backend** | Construit des APIs, l'authentification et l'accès aux données en Python, Node.js ou Rust |
| **oma-brainstorm** | Explore les idées avec toi avant que tu te lances dans la construction |
| **oma-db** | Conçoit schémas, migrations, index et vector stores |
| **oma-debug** | Identifie la cause racine, corrige le bug et écrit un test de régression |
| **oma-design** | Construit des systèmes de design avec tokens, accessibilité et layouts responsive |
| **oma-dev-workflow** | Automatise le CI/CD, les releases et les tâches monorepo |
| **oma-docs** | Vérifie les références cassées dans la doc, la synchronise avec les changements de code et signale les dérives de traduction |
| **oma-explanation** | Transforme un diff, une PR, une branche ou un sujet en explicateur HTML autonome, avec un quiz pour les changements de code |
| **oma-frontend** | Construit l'UI en React/Next.js ou Angular |
| **oma-hwp** | Lit les fichiers HWP, HWPX, HWPML, Word, Excel et PowerPoint en Markdown |
| **oma-image** | Génère des images et des variations à partir de références, modifie un élément d'une image et peut comparer les fournisseurs d'IA côte à côte |
| **oma-market** | Étudie ton marché à partir de signaux communautaires et le structure avec SWOT, 5F et PESTEL |
| **oma-mobile** | Construit des apps mobiles avec Flutter, React Native ou Swift natif |
| **oma-observability** | Route les tâches d'observabilité entre métriques, logs, traces, SLOs et forensique d'incidents |
| **oma-orchestration** | Lance plusieurs agents en parallèle depuis la CLI |
| **oma-pdf** | Convertit les fichiers PDF en Markdown |
| **oma-pm** | Planifie les tâches, découpe les exigences et définit les contrats d'API |
| **oma-qa** | Revoit les changements sous l'angle de l'exactitude, de la sécurité OWASP, des performances et de l'accessibilité |
| **oma-recap** | Résume ton historique de conversations en synthèses de travail organisées par thème |
| **oma-refactor** | Refactorise sans changer le comportement, grâce au ciblage des hotspots, aux tests de caractérisation et aux petites étapes dédiées au refactor |
| **oma-scholar** | Explore la littérature académique et crée des sidecars d'articles Knows pour les affirmations, les preuves et l'évaluation par les pairs |
| **oma-scm** | Gère branches, merges, worktrees et Conventional Commits |
| **oma-search** | Route chaque requête vers la meilleure source et indique d'où vient chaque résultat et s'il a réellement été lu |
| **oma-security** | Scanne le code source, les skills d'agents et les composants MCP et valide les constats ; les tests d'intrusion ne s'exécutent que sur une plateforme fournie et vérifiée par l'utilisateur |
| **oma-skill-creation** | Rédige et audite de nouveaux skills OMA |
| **oma-slide** | Génère des decks de présentation HTML et les exporte en PDF/PNG/PPTX |
| **oma-tf-infra** | Provisionne une infrastructure multi-cloud avec Terraform |
| **oma-translation** | Traduit pour que le résultat semble écrit par un locuteur natif |
| **oma-unslop** | Relit et simplifie les textes des interfaces et des pages de destination. |
| **oma-video** | Génère des vidéos courtes, explicatives et de démo via un pipeline HyperFrames utilisable sans clés |
| **oma-voice** | Génère des voix off et transcrit l'audio directement sur l'appareil |

</details>

<a id="works-with"></a>
## Compatibilité

Cibles d'installation : Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode et ZCode. Connecte un runtime laissé de côté à l'installation avec `oma link <vendor>`. Les runtimes n'offrent pas tous les mêmes hooks ; la matrice complète se trouve dans [Agents supportés](./SUPPORTED_AGENTS.md).

- **Orca IDE :** [OMA for Orca](../integrations/orca/README.md) ajoute un panneau latéral et des actions dans la palette de commandes (Orca 1.4.197+ avec les plugins expérimentaux).
- **DeepSeek Harness :** [OMA for DeepSeek Harness](../integrations/dsh/README.md) branche les vérifications OMA via un plugin Cordis. Il faut que `oma` soit dans ton `PATH`.

<details>
<summary>Logos des runtimes (cibles d'installation, plus Amp et DeepSeek Harness)</summary>

natif = oma écrit les fichiers de configuration propres au runtime ; adaptateur = oma ajoute aussi des shims de hooks ou d'agents. Amp lit `.agents/skills/` de lui-même et n'est pas une cible d'installation.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>natif + adaptateur</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>natif + adaptateur</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>SSOT natif</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>natif + adaptateur</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>dispatch natif</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>compatible nativement</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>compatible nativement</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>lit .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>natif + adaptateur</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>hooks natifs</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>hooks natifs + agents</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& plus</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Différences entre hôtes : quels runtimes ont la détection de mots-clés et le Stop gate</summary>

| Runtime | Détection de mots-clés | Stop gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | oui | oui |
| Cursor | oui | oui (revient sous forme de message de suivi) |
| Antigravity | oui | oui (exécute les handlers via bun, pas via le wrapper `oma`) |
| OpenCode, Pi | oui | au mieux (Pi nécessite un build avec `agent_settled`) |
| Kiro | oui | non : Kiro ignore la sortie du Stop hook |
| CommandCode | pas de prompt hook | oui |
| GitHub Copilot | en partie : Copilot ignore le texte du prompt hook | oui |
| Hermes, ZCode | pas de hooks | pas de hooks |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Modèles par agent</summary>

`model_preset` dans `.agents/oma-config.yaml` choisit le modèle utilisé par chaque rôle d'agent. La valeur par défaut, `auto`, suit les réglages d'agent et de modèle propres au runtime en cours d'exécution.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` utilise Claude pour l'architecture, la QA, le PM et les docs, et Codex `gpt-6.1-terra` pour les rôles d'implémentation ; il faut donc Claude Code et Codex CLI.
- `free` passe par une passerelle FreeLLMAPI et nécessite `FREELLM_API_KEY` ainsi qu'un serveur en marche.
- `kiro` ne figure pas dans le menu de l'installateur ; définis-le dans le fichier de configuration.
- `oma doctor --profile` affiche le modèle résolu pour chaque rôle.
- Guide complet : [Modèles par agent](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>Ai-je besoin de tous les skills ?</strong></summary>

Non. Voir [Presets de skills](#install) ; `All` est le choix par défaut sans risque.

</details>

<details>
<summary><strong>Comment savoir si ça fonctionne ?</strong></summary>

`oma doctor` affiche les skills installés et avertit quand les hooks ne trouvent pas `oma`. Pendant un workflow persistant, `oma state list` affiche la session active et `oma state get <sid>` ses événements de gate. Il avertit aussi lorsque la CLI est plus ancienne que les assets du projet.

</details>

<details>
<summary><strong>Est-ce que ça consomme plus de tokens ?</strong></summary>

En général, oui. Les skills ne se chargent que lorsqu'une tâche en a besoin, mais les workflows multi-agents et les revues en contexte neuf consomment davantage. Dans l'[essai sur un seul prompt](../benchmarks/README.md), un build avec oma a coûté 1,7 à 3,5 fois le prix de Claude Code seul.

</details>

<details>
<summary><strong>Le Stop hook bloque sans arrêt. Comment en sortir ?</strong></summary>

Envoie « stop », « cancel » ou « workflow done » comme message entier (les autres langues prises en charge fonctionnent aussi), ou supprime `.agents/state/<workflow>-state-<sid>.json`. Si tu ne fais ni l'un ni l'autre, le blocage se lève tout seul après 5 blocages sans message de ta part, et le workflow est enregistré comme échoué.

</details>

<details>
<summary><strong>Comment mettre à jour ou désinstaller ?</strong></summary>

`oma update` actualise les skills, les workflows et les hooks, et conserve ta configuration (`--with-new-skills` ajoute les skills apparus dans la release ; `oma update mcp` permet de rechoisir le MCP navigateur). `oma uninstall --dry-run` montre ce qui serait supprimé ; `oma uninstall` le supprime et conserve `oma-config.yaml`, `mcp.json` et les skills que tu as écrits. Autres solutions : [Dépannage](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>Qu'est-ce qu'oh-my-agent laisse au modèle ?</strong></summary>

La planification et le choix de la prochaine étape restent au modèle de ton agent ; oma n'a pas de graphe de workflow figé. Ce qu'oma impose en dehors du modèle : des garde-fous sur les outils (gardes secrets et recherche), des budgets, des limites de retry et d'arrêt, un event log et, quand tu définis un gate, un arrêt qui attend que tes propres vérifications passent.

</details>

## En savoir plus

- **[Site de documentation](https://first-fluke.github.io/oh-my-agent/)** : guides, tutoriels et référence CLI. Commence par le [Démarrage rapide](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) et l'[Installation](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Pourquoi oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)** : quand le choisir et quels compromis il implique
- **[Rapport de benchmark](../benchmarks/README.md)** : builds d'essai avec oma, Claude Code seul, superpowers, ECC et oh-my-claudecode sur un prompt, avec méthode, scores, captures et limites
- **[Agents supportés](./SUPPORTED_AGENTS.md)** : matrice de support entre runtimes
- **[Documentation détaillée](./AGENTS_SPEC.md)** : spec technique et architecture
- **[Fournisseurs de capacités](./capability-providers.md)** : `oma-code`, Serena, ainsi que configuration, routage et limites expérimentaux de Gortex et Honcho

> Ajouter une étoile au projet sur GitHub :
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Template starter : [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## Références

<details>
<summary>Travaux de recherche sur lesquels il s'appuie (6 articles)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## Licence

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
