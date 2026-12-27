---
title: "Guide : intégrer un projet existant"
sidebar_label: Projets existants
description: "Guide complet pour ajouter oh-my-agent à un projet existant : voie CLI, voie manuelle, vérification, structure des liens symboliques SSOT et fonctionnement interne de l'installateur."
---

# Guide : intégrer un projet existant

## Deux voies d'intégration

Deux méthodes permettent d'ajouter oh-my-agent à un projet existant :

1. **Voie CLI** : exécutez `oma` (ou `npx oh-my-agent`) et suivez les invites interactives. C'est la méthode recommandée dans la plupart des cas.
2. **Voie manuelle** : copiez les fichiers et configurez vous-même les liens symboliques. Cette méthode convient aux environnements restreints ou aux installations personnalisées.

Les deux méthodes produisent le même résultat : un répertoire `.agents/` (la SSOT) et des fichiers natifs générés pour les fournisseurs, comme `.claude/agents/`, `.codex/agents/` et `.qwen/agents/`.

---

## Voie CLI : étape par étape

### 1. Installer la CLI

```bash
# Global install (recommended)
bun install --global oh-my-agent

# Or use npx for one-time runs
npx oh-my-agent
```

Après l'installation globale, la commande `oma` (ou `oh-my-agent`) est disponible.

### 2. Accéder à la racine du projet

```bash
cd /path/to/your/project
```

Exécutez l'installateur depuis le répertoire du projet à configurer. OMA écrit la SSOT relativement à sa racine d'installation ; un dépôt Git est recommandé pour faciliter la revue et le retour arrière, mais l'installateur ne l'exige pas.

### 3. Exécuter l'installateur

```bash
oma
```

La commande par défaut (sans sous-commande) lance l'installateur interactif.

### 4. Choisir le type de projet

L'installateur demande **What type of project?** et propose un [preset de compétences](../getting-started/glossary.md#skill-preset) : All, Fullstack, Fullstack Web, Fullstack Mobile, Frontend, Backend, Mobile, DevOps, Research, Content ou Custom (choix de compétences individuelles). Les exécutions non interactives utilisent All. Les compétences de chaque preset sont listées dans [Installation → Presets](../getting-started/installation.md#presets).

### 5. Choisir le langage backend (si nécessaire)

Si vous sélectionnez un preset qui inclut la compétence backend, l'installateur vous demande de choisir une variante de langage :

- **Python** : Litestar/SQLAlchemy (par défaut)
- **Node.js** : NestJS + Prisma
- **Rust** : Axum/Actix-web
- **Other / Auto-detect** : configurez-le ensuite avec `/stack-set`

### 6. Configurer vos outils

L'installateur demande **CLI tools to configure (deselect all to skip):** et propose Claude Code, Codex, Command Code, GitHub Copilot, Cursor, Grok, Kiro CLI, OpenCode, pi (Earendil), Antigravity CLI (agy), Hermes Agent, Kimi Code CLI, Qwen Code et ZCode. Antigravity CLI, Hermes Agent et Kimi Code CLI ne sont pas proposés sous Windows ni lorsque `CI` est défini.

Pour chaque outil sélectionné, il génère les fichiers d'agent natifs, hooks, réglages et fichiers d'intégration du fournisseur. pi et OpenCode sont des chemins d'extension. **ZCode** ne reçoit que des serveurs MCP.

La plupart des outils lisent eux-mêmes les compétences et les workflows de `.agents/skills/`. Claude Code, Hermes Agent et Kiro CLI reçoivent des liens symboliques dans un dossier qui leur est propre, par exemple `.claude/skills/`.

### 7. Configuration git globale recommandée

Vers la fin de `oma install` et `oma update`, la CLI inspecte deux réglages **globaux** de git utiles aux workflows multi-agents :

| Clé | Valeur souhaitée | Pourquoi |
|:----|:-----------------|:---------|
| `rerere.enabled` | `true` | Réutiliser les résolutions enregistrées : les fusions multi-agents rencontrent souvent les mêmes conflits et rerere rejoue votre correction précédente |
| `init.defaultBranch` | `main` | Utiliser un nom de branche par défaut cohérent pour les nouveaux dépôts |

Si une valeur manque ou diffère, la CLI propose une confirmation interactive (réponse par défaut **oui**) :

```text
Enable git rerere? (Recommended for multi-agent merge conflict reuse) (unset)
Set git init.defaultBranch to main? (Recommended global default) (currently "master")
```

L'acceptation exécute l'équivalent de :

```bash
git config --global rerere.enabled true
git config --global init.defaultBranch main
```

Les chemins **non interactifs** (`--yes`, `--ci`, `CI=true` et `oma update` sans terminal) n'écrivent jamais la configuration globale de git. Ils affichent seulement une note indiquant les commandes de correction manuelle.

`oma doctor` rapporte ces mêmes contrôles sous **Git Config**, compte les écarts comme des problèmes, les expose sous `gitRecommended` dans la sortie `--json` et peut appliquer les corrections de manière interactive. Sans terminal, il ne pose aucune question et se contente de les signaler.

### 8. Configuration MCP

Il n'y a pas d'invite MCP distincte. Lorsque `oma-code` est le fournisseur d'intelligence du code (par défaut), l'installation et la mise à jour écrivent son entrée MCP pour les fournisseurs sélectionnés. Dans une installation de projet, l'entrée se présente ainsi :

```json
{
  "mcpServers": {
    "oma-code": {
      "command": "oma-code",
      "args": ["mcp"]
    }
  }
}
```

`oma-code` est une commande du package `oh-my-agent`. Elle démarre le programme que `oma install` a téléchargé pour cette version. Si le programme manque, le serveur indique la commande qui le télécharge.

### 9. Terminer

L'installateur affiche un récapitulatif de tout ce qui a été installé :

- Liste des compétences installées
- Emplacement du répertoire des compétences
- Liens symboliques créés
- Éléments ignorés, le cas échéant

L’installation et la mise à jour migrent aussi les emplacements de documents hérités vers la [disposition des artefacts](./artifact-layout.md). Les fichiers existants sont préservés en cas de collision de noms, et les rapports liés à des preuves d’exécution restent à leur emplacement d’origine. Prévisualisez les changements avant la mise à niveau :

```bash
oma docs migrate --dry-run
```

Voir [Migrer un projet existant](./artifact-layout.md#migrate-an-existing-project) pour les chemins source, la gestion des conflits et la commande manuelle.

---

## Voie manuelle

Cette méthode convient aux environnements où l'installateur interactif ne peut pas s'exécuter (pipelines CI, shells restreints ou machines d'entreprise). La CLI `oma` reste nécessaire pour `oma link` et `oma memory init` ; seuls le téléchargement de la release et les invites sont manuels.

### Étape 1 : télécharger et extraire

```bash
# Download the tarball of the latest published release
VERSION=$(npm view oh-my-agent version)
curl -L "https://github.com/first-fluke/oh-my-agent/releases/download/cli-v${VERSION}/agent-skills.tar.gz" -o agent-skills.tar.gz

# Verify checksum
curl -L "https://github.com/first-fluke/oh-my-agent/releases/download/cli-v${VERSION}/agent-skills.tar.gz.sha256" -o agent-skills.tar.gz.sha256
sha256sum -c agent-skills.tar.gz.sha256

# Extract
tar -xzf agent-skills.tar.gz
```

### Étape 2 : copier les fichiers dans le projet

```bash
# Copy the contents of the core .agents/ directory (works whether or not the target exists)
mkdir -p /path/to/your/project/.agents
cp -R .agents/. /path/to/your/project/.agents/

# Regenerate vendor-native files from the SSOT
cd /path/to/your/project
oma link
```

`oma link` régénère `.claude/`, `.codex/`, `.qwen/` et les autres fichiers natifs des fournisseurs à partir de `.agents/` : agents, hooks, compétences et commandes de workflow. Sans liste `vendors` dans `.agents/oma-config.yaml`, il le fait pour tous les outils pris en charge ; nommez ceux que vous utilisez pour le limiter, par exemple `oma link claude codex`. À l'exécution, OMA utilise le dispatch natif uniquement lorsque le fournisseur du runtime actuel correspond au fournisseur cible de l'agent. Les configurations multi-fournisseurs restent fonctionnelles, mais les agents qui ne correspondent pas passent par un `oma agent spawn` externe.

Pour Qwen Code, les définitions Markdown générées se trouvent dans `.qwen/agents/`. Sélectionnez un rôle OMA via le `subagent_type` de l'outil Agent, par exemple `backend-engineer`. Vérifiez les définitions disponibles avec `/agents manage` dans Qwen Code. Les agents natifs suivent le même [cycle de vie des résultats](./agent-results-and-resume.md) que les lancements CLI : `oma agent begin`, `oma agent verify` et `oma agent finish`. Avec `model_preset: free`, utilisez `oma agent spawn` afin que le processus enfant reçoive la configuration de la passerelle.

Qwen Code utilise le même `code-intelligence-primer` que les autres fournisseurs. Comme Claude Code, il enregistre l'amorce partagée sur `SessionStart` et `UserPromptSubmit` : les consignes sont injectées une fois par session, puis de nouveau après un compactage. L'amorce suit le fournisseur configuré (`oma-code`, Serena ou Gortex), inclut des consignes sur les outils différés et autorise le repli natif lorsque le fournisseur est indisponible ou expire. Qwen n'ajoute ni blocage distinct de la recherche de code ni suivi des résultats du fournisseur.

Après la mise à jour de la CLI, exécutez `oma link qwen` pour régénérer les paramètres de hooks et le wrapper, puis démarrez une nouvelle session Qwen. Qwen Code n'exécute les hooks du projet qu'après approbation de cette configuration exacte (`~/.qwen/hookApprovals.json`) ; `oma link` enregistre cette approbation pour les hooks qu'il a écrits afin que ni la première session interactive ni `qwen -p` ne les bloquent. Il n'approuve jamais les hooks qu'oma n'a pas écrits et n'écrase jamais un refus enregistré dans Qwen. Les tests de sortie des hooks vérifient le contrat d'intégration ; ils ne garantissent pas quel outil un modèle choisira.

### Étape 3 : configurer les préférences utilisateur

```bash
mkdir -p /path/to/your/project/.agents
cat > /path/to/your/project/.agents/oma-config.yaml << 'EOF'
language: en
date_format: ISO
timezone: UTC
model_preset: auto
EOF
```

### Étape 4 : initialiser le répertoire mémoire

```bash
oma memory init
# Or manually:
mkdir -p /path/to/your/project/.agents/state/memories
```

---

## Liste de vérification

Après l'installation, par l'une ou l'autre méthode, vérifiez que tout est correctement configuré :

```bash
# Run the doctor command for a full health check
oma doctor

# Check output format for CI
oma doctor --json
```

La commande doctor vérifie, entre autres :

| Contrôle | Ce qui est vérifié |
|:---------|:-------------------|
| **CLI installations** | agy, claude, codex, qwen (version et disponibilité) |
| **Authentication** | État de la clé API ou d'OAuth pour chaque CLI |
| **MCP configuration** | Configuration du serveur MCP `oma-code` pour chaque environnement CLI |
| **Skill status** | Compétences installées et état de leur actualisation |

Commandes de vérification manuelle :

```bash
# Verify .agents/ directory exists
ls -la .agents/

# Verify skills are installed
ls .agents/skills/

# Verify symlinks point to correct targets
ls -la .claude/skills/

ls .agents/oma-config.yaml

# Verify memory directory
ls .agents/state/memories/ 2>/dev/null || echo "Memory not initialized"

# Check version
cat .agents/skills/_version.json 2>/dev/null
```

---

## Structure des liens symboliques multi-IDE (concept SSOT)

oh-my-agent utilise une architecture de source unique de vérité (SSOT). Le répertoire `.agents/` est le seul emplacement où résident les compétences, workflows, configurations et définitions d'agents. Les répertoires propres aux IDE contiennent uniquement des liens symboliques vers `.agents/`.

### Organisation des répertoires

```text
your-project/
  .agents/                          # SSOT — the real files live here
    agents/                         # Agent definition files
      backend-engineer.md
      frontend-engineer.md
      qa-reviewer.md
      ...
    config/                         # Shipped auxiliary config files
      ...
    oma-config.yaml                 # User-owned project configuration
    mcp.json                        # MCP server configuration
    skills/                         # Installed skills
      _shared/                      # Shared resources across all skills
        core/                       # Core protocols and references
        runtime/                    # Runtime execution protocols
        conditional/                # Conditionally-loaded resources
      oma-frontend/                 # Frontend skill
      oma-backend/                  # Backend skill
      oma-qa/                       # QA skill
      ...
      work/                         # One folder per workflow (metadata.oma-kind: workflow)
        SKILL.md
      ...
    state/                          # Runtime coordination state
      memories/                     # Session, progress, task-board, lessons, experiments
      agent-runs/                   # Structured receipts, claims, verification evidence
      agent-plans/                  # Frozen execution plans
    results/                        # Human-readable result-*.md and domain reports
      plan-{sessionId}.json         # Current plan (generated by /plan)
  docs/
    decisions/                      # Approach proposals and ADRs (draft/accepted/superseded)
    plans/
      work/                         # Work plans and technical debt tracker
      contracts/                    # Adopted API contracts
  DESIGN.md                         # UI design system
  .claude/                          # Claude Code — skill symlinks + generated files
    skills/                         # -> .agents/skills/* (skills and available workflows)
    agents/                         # generated from .agents/agents/*
  .codex/                           # Codex — generated files; it reads .agents/skills/ itself
    agents/                         # generated from .agents/agents/*
```

### Pourquoi des liens symboliques ?

Lorsque `oma update` actualise `.agents/`, chaque IDE qui pointe dessus récupère la modification. Les compétences ne sont stockées qu'une fois au lieu d'être copiées pour chaque IDE. Supprimer `.claude/` ne supprime pas les compétences : la SSOT dans `.agents/` reste intacte. Les liens symboliques sont également légers et produisent des diffs propres dans git.

---

## Conseils de sécurité et stratégie de retour arrière

### Avant l'installation

1. **Validez votre travail actuel.** L'installateur crée de nouveaux répertoires et fichiers. Un état git propre permet d'utiliser `git checkout .` pour tout annuler.
2. **Vérifiez l'existence de `.agents/`.** S'il provient d'un autre outil, sauvegardez-le d'abord. L'installateur l'écrasera.

### Après l'installation

1. **Examinez ce qui a été créé.** Exécutez `git status` pour voir les nouveaux fichiers. L'installateur ne crée des fichiers que dans `.agents/`, `.claude/` et, éventuellement, `.github/`.
2. **Vérifiez `.gitignore`.** Dans un dépôt git, install/update/link ajoutent automatiquement les entrées d'exécution à la racine `.gitignore` (`.antigravitycli/`, `.agents/results/`, `.agents/state/`, `.agents/backup/`, `docs/plans/`) — vérifiez qu'elles ont bien été ajoutées. La plupart des équipes versionnent `.agents/` et `.claude/` pour partager la configuration.

### Retour arrière

Prévisualisez et supprimez d'abord les fichiers gérés par OMA avec le désinstallateur :

```bash
oma uninstall --dry-run
oma uninstall
```

Il conserve `oma-config.yaml`, `mcp.json` et les compétences qu'il n'a pas installées. Pour supprimer le reste manuellement :

```bash
# Remove the SSOT directory
rm -rf .agents/

# Remove IDE symlinks
rm -rf .claude/skills/ .claude/agents/
rm -rf .kiro/skills/  # if created
```

Vous pouvez aussi simplement revenir en arrière avec git :

```bash
git checkout -- .agents/ .claude/
git clean -fd .agents/ .claude/
```

---

## Ce que fait l'installateur en coulisses

Lorsque vous exécutez `oma` (la commande d'installation), voici précisément ce qui se passe :

### 1. Migration héritée

L'installateur recherche l'ancien répertoire `.agent/` (au singulier) et le migre vers `.agents/` (au pluriel) s'il le trouve. Il applique aussi la [migration de la disposition des artefacts](./artifact-layout.md#migrate-an-existing-project), qui regroupe les documents de décision et les rapports de résultats lisibles. La mise à jour utilise la même migration. La relancer laisse intact un projet déjà migré.

### 2. Détection des concurrents

L'installation interactive détecte les autres outils d'agents et demande s'il faut les désinstaller. Le comportement par défaut consiste à les conserver, y compris les répertoires `.omc` et `.omx` locaux au projet. La suppression exige une confirmation explicite ; `--yes`, `OMA_YES` et les installations CI conservent les autres outils. `oma update` ne propose pas de les désinstaller.

### 3. Téléchargement de l'archive

L'installateur télécharge la dernière archive de publication depuis les releases GitHub d'oh-my-agent. Cette archive contient le répertoire `.agents/` complet, avec toutes les compétences, ressources partagées, workflows, configurations et définitions d'agents.

### 4. Installation des ressources partagées

`installShared()` copie le répertoire `_shared/` vers `.agents/skills/_shared/`. Il contient :

- `core/` : routage des compétences, chargement du contexte et contrats d'API.
- `runtime/` : protocole mémoire.
- `conditional/` : ressources chargées uniquement lorsque certaines conditions sont réunies (expériences et leçons apprises, moteur de diagrammes).

### 5. Installation des workflows

`installWorkflows()` copie chaque dossier de workflow OMA dans `.agents/skills/{workflow}/` (tels que `/work`, `/ultrawork` et `/plan`), en supprimant d'abord les anciens liens symboliques de workflows afin que les copies n'écrivent jamais à travers d'anciens liens. Consultez [Workflows](../core-concepts/workflows.md) pour la liste complète. En parallèle, `installHooks()`, `installAgents()` et `installRules()` copient les sources des hooks, des définitions d'agents et des règles dans `.agents/`.

### 6. Installation de la configuration

`installConfigs()` crée `.agents/mcp.json` et initialise la configuration appartenant à l'utilisateur `.agents/oma-config.yaml`. Les fichiers utilisateur existants sont conservés sauf avec `--force` ; `oma update` conserve également la configuration utilisateur et ajoute, si nécessaire, les nouvelles clés de premier niveau du modèle.

### 7. Installation des compétences

Pour chaque compétence sélectionnée, `installSkill()` copie le répertoire de la compétence vers `.agents/skills/{skill-name}/`. Si une variante est choisie (par exemple Python pour le backend), il copie aussi cette variante dans le répertoire `stack/` de la compétence et supprime le répertoire `variants/` devenu redondant. Une compétence installée sans variante, comme oma-mobile, conserve son répertoire `variants/`, que son SKILL.md lit directement.

### 8. Adaptations par fournisseur

`installVendorAdaptations()` installe les fichiers propres aux IDE pour les fournisseurs pris en charge :

- Définitions d'agents (`.claude/agents/*.md`, `.codex/agents/*.toml`, `.qwen/agents/*.md`)
- Configurations des hooks (`.claude/hooks/`, `.codex/hooks.json`)
- Fichiers de réglages et document d'intégration partagé des fournisseurs (`AGENTS.md` uniquement, Claude Code ≥ 2.1.277 compris). `CLAUDE.md` et `GEMINI.md` ne reçoivent jamais de bloc OMA ; un `CLAUDE.md` existant appartenant à l'utilisateur ne reçoit qu'une ligne d'import `@AGENTS.md`, afin que Claude Code n'ignore pas `AGENTS.md`

Codex protège ses hooks derrière une étape de confiance unique : `.codex/hooks.json` ne s'exécute pas tant que vous ne l'avez pas examiné une fois via le navigateur `/hooks` de Codex. Consultez [Confiance accordée aux hooks Codex](/docs/guide/codex-hook-trust) pour plus de détails.

### 9. Liens symboliques de la CLI

`linkSharedWorkflows()` expose les workflows dans le dossier partagé des compétences : dans un projet, les workflows OMA résident déjà directement sous `.agents/skills/{workflow}/SKILL.md` comme de vrais fichiers (et tout `.agents/workflows/{name}.md` créé par l'utilisateur est lié dans `.agents/skills/{name}/SKILL.md`) ; dans une installation globale, `~/.agents/skills/{workflow}` est un lien de répertoire vers `~/.oma/.agents/skills/{workflow}`.

`createVendorSymlinks()` et `createVendorWorkflowSymlinks()` créent des liens symboliques de répertoire pour les outils qui ne lisent que leur propre dossier (`.claude/skills/`, `.kiro/skills/`, `~/.hermes/skills/oma/`) :

- `.claude/skills/{skill}` -> `../../.agents/skills/{skill}`
- `.claude/skills/{workflow}` -> `../../.agents/skills/{workflow}`

Les entrées qu'OMA a créées dans le dossier de tout autre outil sont supprimées. Vos propres fichiers y restent.

Les fichiers d'agents natifs sont générés à partir de `.agents/agents/` par `oma link`, `oma install` ou `oma update`, plutôt que d'être directement liés.

### 10. Configuration git recommandée et MCP

Comme indiqué dans la voie CLI, install/update peuvent configurer les réglages **globaux** recommandés de git (`rerere.enabled`, `init.defaultBranch`) après consentement interactif, et peuvent configurer les réglages MCP lorsque cela s'applique.

---

## Voir aussi

- [Installation globale](./global-install.md) : installer une fois pour tous les projets
- [Chargement de la configuration](./oma-config-semantics.md)
- [Configuration des modèles par agent](./per-agent-models.md) : choisir le modèle et la CLI de chaque agent
- [Confiance accordée aux hooks Codex](./codex-hook-trust.md) : l'étape `/hooks` unique pour Codex
- [Permissions de Codex](./codex-permissions.md) : le réglage pour les rapports des agents dans une session Codex que vous démarrez vous-même
- [Mises à jour automatisées](./automated-updates.md) : maintenir l'installation à jour depuis la CI
- [Disposition des artefacts](./artifact-layout.md) : emplacements des documents, promotion et migration
