---
title: "Commandes CLI"
description: "Référence complète de chaque commande CLI oh-my-agent, avec syntaxe, options et exemples organisés par catégorie."
---

# Commandes CLI

Après une installation globale (`bun install --global oh-my-agent`), utilisez `oma` ou `oh-my-agent`. Pour une utilisation ponctuelle sans installation, lancez `npx oh-my-agent`.

La variable d’environnement `OH_MY_AG_OUTPUT_FORMAT` peut être définie à `json` pour faire du JSON la sortie par défaut des commandes qui utilisent les options partagées `--json` / `--output`. Une option `--output text` explicite reste prioritaire.

Si une commande échoue avec `Unknown command`, `Unexpected argument` ou `Removed option`, consultez [Formes supprimées](#aliases) sur cette page ; pour les problèmes d’installation, de hooks et d’exécution, consultez [Dépannage](../guide/troubleshooting.md).

## Commencer par une tâche {#start-with-a-task}

Choisissez la plus petite commande qui répond à votre question. Chaque commande ci-dessous affiche un chemin ou un rapport que vous pouvez examiner avant de passer à l’étape suivante.

| Tâche | Commencez ici | Résultat attendu |
|:-----|:-----------|:----------------|
| Installer ou réparer un projet | `oma install` puis `oma doctor` | Ressources installées et rapport d’état ; utilisez `oma doctor --profile` si le sujet est la résolution du modèle. |
| Trouver une commande ou une option depuis un agent | `oma describe` ou `oma describe "image generate"` | JSON décrivant les arguments, options et commandes imbriquées. |
| Générer une image | `oma image generate "<prompt>" --output json` | Chemins des images et manifeste dans `.agents/results/images/`. |
| Préparer ou produire une vidéo | `oma video generate "<brief>" --dry-run` | Répertoire d’exécution contenant les artefacts de planification ; ne composez et ne produisez qu’après avoir écrit la composition. |
| Générer de la parole ou transcrire de l’audio | `oma voice say "<text>" --profile <name>` ou `oma voice transcribe <file>` | Un fichier WAV ou une transcription Markdown, chacun avec un manifest, sous `.agents/results/voice/`. |
| Créer un explicateur de code interactif | `/explain` | Artefact HTML autonome validé sous `.agents/results/explain/`. |
| Valider un explicateur HTML | `oma explain validate <file>` | Contrôle déterministe du HTML autonome. |
| Rechercher des signaux communautaires | `oma market detect-trap "<topic>"` | Résultat de précontrôle ; poursuivez avec `oma market resolve --output json` et l’exécution amont uniquement si le contrôle réussit. |
| Convertir ou inspecter un article | `oma scholar search "<query>"` | Résultats de recherche issus de Knows, OpenAlex ou Semantic Scholar ; récupérez un sidecar avec `oma scholar get`. |
| Créer une présentation | `oma slide create --output-dir <dir>` | Répertoire de travail pouvant être écrit, validé, regroupé et exporté. |
| Examiner la dérive documentaire | `oma docs verify --json` | Rapport structuré des références rompues et index de références régénéré. |
| Planifier un agent récurrent | `oma schedule create backend "<task>" --every 2h --dry-run` | Expression cron résolue ; rien n’est enregistré tant que vous ne relancez pas la commande sans `--dry-run`. |
| Contrôler la qualité d’une compétence | `oma skill lint` ou `oma skill audit` | Rapports hors ligne ; consultez [Choisir une commande de compétence](#choosing-a-skill-command) avant toute commande qui appelle des modèles. |

Les noms canoniques ci-dessous proviennent de `oma describe`. Seuls ces chemins séparés par des espaces sont acceptés : les anciennes formes comme `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, les formes avec deux-points comme `agent:spawn` et les noms courts `viz`, `s` et `img` échouent avec `Unknown command` ou `Unexpected argument`. Voir [Alias et formes supprimées](#aliases).

## Surface actuelle des commandes {#current-command-surface}

Utilisez `--help` de chaque famille ou `oma describe <path>` pour connaître la grammaire exacte des arguments ; [Options CLI](./options.md) contient la matrice complète des options du registre.

| Famille | Chemins enregistrés |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

D’autres processus OMA appellent quelques points d’entrée internes (`hook script`, `hook cli-update`, `schedule inspect`). Ils fonctionnent toujours, mais l’aide et `oma describe` les masquent ; vous n’avez pas besoin de les lancer à la main.

Lorsqu’une commande délègue ses arguments restants à un autre outil, le registre laisse volontairement ses options ouvertes. Cela concerne `market run` et `profile run` ; consultez l’aide amont résolue avant d’exécuter une opération qui modifie des données ou utilise le réseau.

---

## Configuration et installation {#setup--installation}

### install

`oma` sans argument lance l’installateur interactif du runtime. `oma install` est la forme explicite et accepte un preset de compétences ainsi que des options de sélection des fournisseurs. Pour charger temporairement des instructions le temps d’une seule tâche, consultez [Choisir une configuration](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Option | Valeurs acceptées |
|:-------|:----------------|
| `--preset <name>` | Un preset d’installation par rôle (`all`, `engineer`, `researcher` ou `marketing`) ou un ancien preset de compétences uniquement (`frontend`, `research`, `fullstack` et les autres [presets de compétences nommés](../getting-started/installation.md#presets)). La sélection individuelle Custom passe par le menu interactif. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origine de l’API Honcho (valeur par défaut pour une nouvelle connexion : `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID de workspace Honcho (valeur par défaut pour une nouvelle connexion : `oma`) |

`--web-search`, `--code-intelligence` et `--semantic-memory` conservent le choix de fournisseur enregistré lorsqu’ils sont omis. `--honcho-url` et `--honcho-workspace` configurent une nouvelle connexion Honcho lorsque ce fournisseur est sélectionné. L’option racine `-y, --yes` ignore les invites et utilise les valeurs par défaut ; `--global` cible `$OMA_HOME/.agents/` (par défaut `~/.oma/.agents/`). L’installation de projet reste dans `<cwd>/.agents/` même lorsque `OMA_HOME` est défini.

`--preset` est prioritaire sur l’invite interactive des presets et sur la valeur par défaut `all` en mode non interactif. Les noms inconnus, valeurs vides et `custom` sont rejetés avant l’installation. Un bundle de rôle préremplit la liste des compétences, la sélection du serveur MCP de navigateur DevTools et le fournisseur d’intelligence de code, et est enregistré au niveau racine sous `preset:` dans `.agents/oma-config.yaml` ; chaque valeur préremplie peut encore être modifiée à sa propre invite. Un ancien nom de compétences uniquement sélectionne seulement le contenu des compétences. Aucune des deux couches ne filtre les fichiers partagés, les définitions de workflows ou d’agents ni les hooks, et toutes deux conservent les autres compétences installées. Les [dépendances de workflows](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) peuvent donc différer du bundle sélectionné.

**Ce que fait la commande :**
1. Exécute les migrations qui ne nécessitent pas de choisir un fournisseur.
2. En mode interactif, détecte les autres outils d’agents et propose de les désinstaller (par défaut : conserver). `--yes`, `OMA_YES` et les installations CI les conservent ; `oma update` ne propose pas de suppression.
3. Utilise `--preset` lorsqu’il est fourni ; sinon demande d’abord un preset d’installation en mode interactif (ses compétences préremplies peuvent être ajustées ou remplacées via la sélection Custom) et réutilise le `preset:` enregistré lors d’une réinstallation sans surveillance. Une nouvelle installation sans surveillance sans `--preset` installe toutes les compétences.
4. Si le backend est sélectionné, demande la variante de langage (Python, Node.js, Rust, Other).
5. Demande quels outils CLI configurer.
6. Télécharge la dernière archive depuis le registre.
7. Installe les ressources partagées, workflows, configurations et compétences sélectionnées.
8. Installe les adaptations de fournisseur pour les fournisseurs sélectionnés. Voir les [effets de l'installation](../getting-started/installation.md#what-the-installer-also-does-by-default) pour les changements au niveau du projet et de HOME.
9. Crée les liens symboliques CLI.
10. Propose une configuration git **globale** recommandée (confirmation facultative) :
    - `rerere.enabled=true` — réutilisation des conflits de fusion multi-agents
    - `init.defaultBranch=main` — branche par défaut cohérente pour les nouveaux dépôts
    - Entièrement ignorée avec `--yes` / CI (des indications de correction manuelle sont affichées à la place)
11. Propose de configurer MCP lorsque cela s’applique.
12. Demande une étoile GitHub si `gh` est authentifié.

Le résumé final liste les compétences sélectionnées et vérifie les manifestes de compétences référencés à partir des fichiers réellement présents, y compris les compétences conservées et les branches conditionnelles. Il signale les références de compétences de workflows ou d'agents manquantes ou illisibles et indique la commande doctor pour cette racine d'installation. Il s'agit d'une couverture statique des manifestes ; le contenu des ressources, les outils, les fournisseurs et l'exécution ne sont pas vérifiés.

**Exemple :**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Contrôle de santé des installations CLI, des configurations MCP et de l’état des compétences.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche la sortie au format JSON. La commande sort avec le code `1` lorsque le compteur `issues` du rapport est supérieur à zéro. |
| `--output <format>` | Format de sortie (`text` ou `json`) |
| `--profile` | Affiche la matrice de santé des profils. Elle indique le slug de modèle résolu, le CLI et l’état d’authentification de chaque agent selon le `model_preset` actif et les surcharges `agents:`. Voir [Modèles par agent](../guide/per-agent-models.md). |

**Contrôles effectués :**
- Installations CLI : `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` et `pi` (version et chemin). Une CLI absente ne compte comme problème que si `vendors:` dans `oma-config.yaml` la mentionne.
- État d’authentification de chaque CLI.
- Configuration MCP de chaque CLI installée : le premier fichier lu par l’hôte qui nomme un serveur, projet avant utilisateur.
- Compétences installées : compétences présentes et état de chacune.
- Répertoire du magasin de mémoire : existence de `.agents/state/memories/` et nombre de fichiers (les projets plus anciens utilisent en repli le chemin historique `.serena/memories/`).
- Marqueurs de double installation (projet et globale) et avertissements associés.
- Configuration git **globale** recommandée (`gitRecommended` dans le JSON) :
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Chaque divergence est comptée dans le total des problèmes (`issues` dans le JSON)
- Fichier de contexte des fournisseurs du projet (bloc OMA de `AGENTS.md` lorsque Codex, Qwen ou Claude Code ≥ 2.1.277 est installé).
- AgentMemory, état/santé des hooks, langages pour lesquels `oma-code` répond et compteurs d’incidents associés.
- Compétences et workflows des fournisseurs présents dans `vendors` (`hostSkills` en JSON) : ce qui manque dans le dossier que chacun lit, c’est-à-dire `.agents/skills` pour la plupart et un dossier propre pour Claude Code, Hermes et Kiro. Chaque dossier incomplet compte dans le total des incidents, et `oma link` le complète.
- Anciennes entrées dans les dossiers de fournisseurs : liens et fichiers écrits par oma, que le fournisseur soit sélectionné ou non. Celles dont le workflow ou la compétence n’existe plus dans `.agents/` (`danglingWrappers` en JSON) ouvrent un fichier manquant, et chacune compte dans le total des incidents. Celles qui affichent une compétence ou un workflow une deuxième fois (`secondEntries` en JSON) ne sont qu’un avis. `oma link` supprime les deux.
- Liens que Git a écrits comme fichiers texte (`linkTexts` en JSON), ce qu’il fait sous Windows sans le mode développeur : le fournisseur n’y trouve rien et OMA laisse le fichier tel quel. Le rapport les nomme avec les commandes utiles ; voir [Dépannage](../guide/troubleshooting.md#find-your-error). Tous ensemble comptent comme un seul incident.
- Compétences retirées (`retiredSkills` en JSON) : compétences installées par oma que cette version ne distribue plus. Elles sont conservées, car rien sur le disque n’indique si vous les avez modifiées, et le rapport affiche la commande qui supprime chacune. C’est un avis, non compté comme incident.
- Skills listés deux fois (`pluginDuplicates` en JSON) : le plugin oh-my-agent de Claude Code ou de Codex est actif alors que `oma install` a donné les mêmes skills au projet ou à vous. Le rapport nomme les skills et indique comment désactiver le plugin pour ce projet. Rien n’est désactivé, et cela ne compte pas comme un problème.
- Rapports dans Codex (`codexReports` en JSON) : le projet utilise Codex, mais votre configuration Codex garde `.agents/results` et `.agents/state` en lecture seule. Le rapport nomme la page du réglage, [Permissions de Codex](../guide/codex-permissions.md). Cela ne compte pas comme un problème.

**Réparation automatique :** si des compétences manquantes sont détectées, `doctor` propose de les installer de manière interactive. Si la configuration git recommandée est absente ou incorrecte, il propose les mêmes corrections globales facultatives que install/update. Sans terminal, ou avec `CI=true` ou `OMA_YES=1`, il ne pose aucune question et signale ces points avec la commande qui corrige chacun d’eux.

**Exemples :**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Met à jour les compétences vers la dernière version du registre.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `-f, --force` | Écrase les fichiers de configuration personnalisés (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Installe les compétences ajoutées dans cette version ; sans cette option, le preset d’installation enregistré décide (`all` conserve les nouvelles compétences, pas les bundles de rôles sélectionnés), sinon seules les compétences déjà installées sont actualisées. |
| `--ci` | Exécute en mode CI non interactif (ignore les invites, sortie en texte simple) |
| `-y, --yes` | Ignore les invites. La portée des fournisseurs reste inchangée : seuls les répertoires existants sont mis à jour, sauf avec `--all` ou `--vendor`. |
| `--allow-downgrade` | Remplace les assets installés plus récents par la version de cette CLI plus ancienne. Sans cette option, `oma update` met d'abord à jour la CLI puis s'arrête, ou se termine avec une erreur et la commande à exécuter, sans écrire d'assets (en mode interactif, il peut demander confirmation). |
| `--all` | Crée ou met à jour tous les fournisseurs pris en charge au niveau du projet. |
| `--vendor <vendors>` | Crée ou met à jour des fournisseurs précis. Accepte une liste séparée par des virgules, comme `claude,qwen`. |
| `--preset <name>` | Preset d’installation à réappliquer et enregistrer (`all`, `engineer`, `researcher` ou `marketing`). Sans cette option, le `preset:` enregistré décide de la politique pour les nouvelles compétences. Également accepté avec `oma update mcp --preset <name>`, où il réapplique la sélection de navigateur initiale du bundle. |

**Ce que fait la commande :**
1. Prend la version de la CLI en cours d’exécution comme release à installer (`bunx oh-my-agent@25.9.0 update` installe la 25.9.0).
2. Compare avec la version locale dans `.agents/skills/_version.json`.
3. Quitte si la version est déjà à jour.
4. Télécharge l’asset `agent-skills.tar.gz` de cette release et vérifie sa somme de contrôle avant de l’extraire. Une release sans cet asset interrompt l’exécution.
5. Préserve les fichiers personnalisés par l’utilisateur (sauf avec `--force`).
6. Copie les nouveaux fichiers dans `.agents/`.
7. Restaure les fichiers préservés.
8. Met à jour les adaptations de fournisseurs et actualise les liens symboliques. Par défaut, seuls les répertoires de fournisseurs déjà présents dans le projet sont touchés. La même étape supprime les wrappers d’oma dont le workflow ou la compétence n’existe plus dans `.agents/`, dans tous les dossiers de fournisseurs, y compris les fournisseurs non sélectionnés et le dossier retiré `.gemini/`. Ce nettoyage s’exécute aussi lorsque l’installation est déjà à jour.
9. Propose la configuration git **globale** recommandée (comme lors de l’installation : `rerere.enabled`, `init.defaultBranch`). Elle est ignorée avec `--yes` / `--ci` et en l’absence de terminal.

**Exemples :**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` possède ses propres options `--yes`, `--ci`, `--all`, `--vendor <vendors>` et `--preset <name>`. Elle sélectionne les serveurs MCP de navigateur pris en charge (Aside, Chrome DevTools ou Firefox DevTools), ou la CLI ego lite, pour les fournisseurs sélectionnés au niveau du projet. La commande synchronise aussi l’entrée MCP de `providers.code_intelligence`.

### uninstall

Prévisualise ou supprime les fichiers appartenant à OMA depuis la racine d’installation sélectionnée :

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` liste les suppressions sans modifier les fichiers. `--yes` ignore l’invite de confirmation. La commande préserve `oma-config.yaml`, `mcp.json` ainsi que les compétences, agents, workflows et règles que vous avez écrits.

Dans les dossiers hôtes, elle supprime les hooks, plugins, agents et règles générés par OMA, les entrées MCP qui démarrent `oma` et le bloc OMA dans `AGENTS.md`. Vos propres entrées dans les mêmes fichiers restent en place ; la prévisualisation marque ces fichiers avec `~`. Les autres réglages ajoutés par OMA, tels que les permissions, `env`, les serveurs MCP de navigateur, les lignes `.gitignore` et `.githooks/`, restent également en place.

Le service AgentMemory, `oma-code` et les minuteurs que les anciennes versions ont configurés pour Serena servent tous les projets de la machine ; seul `oma uninstall --global` les supprime donc.

Si la prévisualisation inclut un fichier dont vous avez encore besoin, arrêtez-vous et conservez la sortie dry-run pour examen.

### link

Régénère les fichiers natifs des fournisseurs à partir de la source de vérité `.agents/` sans réinstaller.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` prévisualise ce qui serait écrit sans modifier les fichiers.

**Exemples :**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Sans `--global`, link cible `<cwd>/.agents/` ; avec cette option, il cible `~/.oma/.agents/` (ou `$OMA_HOME/.agents/`). `OMA_HOME` ne modifie pas la cible du projet. Voir [Installation globale](../guide/global-install.md).

**Ce que fait la commande :**
1. Reconstruit les fichiers d’agents natifs des fournisseurs depuis `.agents/agents/`
2. Actualise les hooks et les paramètres locaux des fournisseurs sélectionnés
3. Régénère le bloc d’intégration `AGENTS.md` pour chaque fournisseur configuré, Claude Code compris. `CLAUDE.md` et `GEMINI.md` ne sont jamais créés ni dotés d’un bloc OMA. Claude Code ≥ 2.1.277 lit `AGENTS.md` nativement, mais l’ignore dès lors qu’un `CLAUDE.md` existe ; lorsqu’un `CLAUDE.md` appartenant à l’utilisateur est présent, link ajoute donc une seule ligne d’import `@AGENTS.md` ; `oma update` supprime aussi l’ancien bloc OMA de `CLAUDE.md` dès que cette version est détectée, ou lorsque `vendors` ne contient pas `claude`
4. Lie chaque workflow dans `.agents/skills`, le dossier que lisent la plupart des fournisseurs. Claude Code, Hermes et Kiro ne le lisent pas : la commande place donc des liens vers les compétences et les workflows dans leur propre dossier et le crée s’il manque. Celui de Hermes se trouve dans votre HOME et n’est créé que si Hermes figure dans `vendors`.
5. Supprime les anciennes entrées d’oma de tous les dossiers de fournisseurs, pas seulement des fournisseurs liés : liens et fichiers générés dont le workflow ou la compétence n’existe plus, et toutes les entrées lorsque le fournisseur lit lui-même `.agents/skills`. Un fichier que vous avez écrit ou modifié est conservé. S’il mène encore à un workflow qui n’existe plus, un avis le nomme. `--dry-run` liste ce qui serait supprimé.
6. Écrit chaque serveur doté d’une adresse (`url`) dans `.agents/mcp.json` dans le fichier MCP de chaque fournisseur, sous la forme attendue par celui-ci, et indique où s’y connecter. Un fournisseur conserve le serveur qu’il a déjà sous ce nom ; Cursor et Antigravity suivent le fichier partagé. Un serveur qu’OMA a copié vers Claude Code, Cursor ou Antigravity est retiré lorsqu’il quitte le fichier partagé, sauf si vous avez modifié son entrée. Un serveur dont les en-têtes ou l’adresse contiennent une clé ou une référence n’est transmis à aucun autre fournisseur ; link nomme ceux à qui il manque

Utilisez cette commande après avoir modifié `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` ou les définitions de hooks.

**Comportement des modèles :**
- La délégation native vers le même fournisseur utilise le modèle défini dans le fichier d’agent généré pour ce fournisseur.
- La délégation de repli externe utilise le `default_model` de chaque fournisseur dans `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Comportement de la délégation :**
- Si le fournisseur cible correspond à l’environnement d’exécution actuel et que cet environnement prend en charge les agents natifs par rôle, OMA utilise la délégation native.
- Sinon, OMA revient à `oma agent spawn`.

### Reconfigurer une installation existante {#setup-workflow}

Il n’existe pas de workflow `/setup`. Pour modifier un projet installé, relancez `oma install`, ou utilisez `oma update mcp` pour choisir les serveurs MCP de navigateur. Vérifiez la résolution des modèles par agent avec `oma doctor --profile` ; les modèles épinglés par agent se trouvent sous `agents:` dans `.agents/oma-config.yaml` ([Modèles par agent](../guide/per-agent-models.md)).

---

## Surveillance et métriques {#monitoring--metrics}

### stats

Affiche les métriques de productivité.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Métriques suivies :**
- Nombre de sessions
- Compétences utilisées (avec fréquence)
- Tâches terminées
- Durée totale des sessions
- Fichiers modifiés, lignes ajoutées, lignes supprimées
- Horodatage de la dernière mise à jour

**Télémétrie des coûts** (agrégée sur chaque fichier `session-cost-*.md` sous `.agents/state/memories/`) :
- Tokens enregistrés, en distinguant l’usage natif réel des estimations fondées sur la longueur du prompt
- Nombre total de délégations
- Délégations réservées et exécutions avec couverture partielle de l’usage natif
- Estimation en USD selon une table de tarifs par fournisseur ; cette estimation est distincte des décomptes réels de tokens
- Répartition par fournisseur (tokens · délégations · USD)

L’estimation en USD n’est pas un montant fidèle à la facturation. Configurez `session.quota_cap` dans `.agents/oma-config.yaml` pour bloquer la délégation suivante lorsque l’usage de tokens enregistré ou le nombre de délégations atteint une limite. L’usage natif manquant conserve une estimation explicite, et les processus enfants en cours ne sont pas interrompus. Voir [Plafonds de quota de session](../guide/configuration-reference.md#session-quota-caps).

Les métriques sont stockées dans `.agents/state/metrics.json` ; un ancien `.serena/metrics.json` est lu lorsqu’il existe. Les données sont collectées à partir des statistiques git et des fichiers de mémoire.

**Exemples :**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Récapitule l’historique des conversations des outils IA à travers les sessions Claude, Codex, Antigravity, Qwen, Cursor et Grok.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Options :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--window <period>` | Période : `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Date précise (`YYYY-MM-DD`) ; prioritaire sur `--window` | |
| `--since <date>` | Premier jour d’une période (`YYYY-MM-DD`) ; ne se combine pas avec `--window` ni `--date` | |
| `--until <date>` | Dernier jour de la période, inclus (`YYYY-MM-DD`) ; nécessite `--since` | aujourd’hui |
| `--tool <tools>` | Filtre séparé par des virgules : `grok,claude,codex,qwen,cursor,antigravity` | tous |
| `--top <n>` | Affiche les N premiers projets/sujets | |
| `--sort <metric>` | Trie selon `count` ou `duration` | `count` |
| `--mermaid` | Affiche un diagramme de Gantt Mermaid | |
| `--graph` | Ouvre un graphe interactif dans le navigateur | |
| `--json` / `--output <format>` | Sortie lisible par machine | `text` |

**Exemples :**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # 7 derniers jours
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Rétrospective d’ingénierie avec métriques et tendances.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Arguments :**

| Argument | Description | Valeur par défaut |
|:---------|:-----------|:--------|
| `window` | Période `<n>h`, `<n>d` ou `<n>w` (par exemple `24h`, `7d`, `2w`). Les mois ne sont pas acceptés ; utilisez `30d`. | 7 derniers jours |

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |
| `--compare` | Compare la période actuelle avec la période précédente de même durée |

**Contenu affiché :**
- Résumé publiable (métriques sur une ligne)
- Tableau récapitulatif (commits, fichiers modifiés, lignes ajoutées/supprimées, contributeurs)
- Tendances par rapport à la dernière rétrospective (si un instantané précédent existe)
- Classement des contributeurs
- Répartition horaire des commits (histogramme)
- Sessions de travail
- Répartition des types de commits (feat, fix, chore, etc.)
- Zones sensibles (fichiers les plus modifiés)

Dans un clone partiel (`git clone --filter=blob:none`), les nombres de lignes sont omis (`null` en JSON), car Git devrait télécharger d’anciens contenus de fichiers pour les calculer.

**Exemples :**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## Home global, sessions et profils locaux {#global-home-sessions-and-local-profiles}

### home migrate

Copie les définitions globales et les métadonnées d’exécution appartenant à OMA vers le home unifié :

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` sélectionne la racine de stockage globale, par défaut `~/.oma`. Les définitions utilisent son `.agents/` ; les planifications utilisent `schedule/` ; l’index des noms de clés du vault utilise `state/`. Le stockage des profils utilise `u/`, sauf si `OMA_STATE_HOME` sélectionne explicitement une autre racine de profils.

La migration préserve le contenu d’origine, ignore les copies identiques, fusionne les noms de clés du vault et signale les conflits de destination ou les données en cours d’utilisation. Les répertoires de compétences vérifiés comme appartenant à OMA peuvent être archivés sous `$OMA_HOME/backup/legacy-global-skills/` avant que leurs anciens chemins de découverte ne deviennent des liens gérés vers les copies migrées. Les compétences de l’utilisateur et les liens étrangers restent en place. La migration ne déplace ni l’authentification des fournisseurs, ni les secrets du Trousseau du système, ni les données de mémoire externes. L’installation et la mise à jour globales exécutent automatiquement cette migration. L’enregistrement des tâches système est distinct : lancez `oma schedule sync` après la migration lorsque des planifications existent.

### state list

Répertorie les sessions de workflow OMA du projet courant. La découverte globale explicite répertorie les sessions de tous les projets dans le profil local sélectionné :

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` est en lecture seule. Il ne peut pas être combiné avec l’activation ou la maintenance d’une session. Les lectures et écritures de sessions normales restent limitées au projet. Les sessions historiques d’autres dépôts doivent d’abord être migrées vers le stockage du home avant d’apparaître dans la liste agrégée.

### profile

Gère les profils de stockage locaux sous `~/.oma/u/<slot>/`. Les emplacements sont des entiers décimaux non négatifs ; ils sont distincts des presets de modèles et des comptes de connexion aux fournisseurs.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` affiche l’activation du shell ; son évaluation définit `OMA_PROFILE` dans le shell courant. Exécutée seule, elle ne modifie pas le shell parent, les applications déjà lancées ni un paramètre CLI distinct par défaut. Les commandes CLI et les hooks de fournisseurs lancés depuis le shell activé héritent du même profil. Le profil par défaut est `0` ; le stockage suit `OMA_HOME` (par défaut `~/.oma`). Un `OMA_STATE_HOME` explicite ne remplace que le stockage des profils.
`profile run <slot> -- <command> [args...]` sélectionne le profil uniquement pour cette commande et ses enfants. Le séparateur laisse les options enfants comme `--help` et `--json` attachées à la commande enfant.

---

## Gestion des agents {#agent-management}

### agent spawn

Lance un processus de sous-agent.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Arguments :**

| Argument | Obligatoire | Description |
|:---------|:---------|:-----------|
| `agent-id` | Oui | Type d’agent. L’un de : `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Oui | Description de la tâche. Peut être un texte inline ou un chemin de fichier. |
| `session-id` | Oui | Identifiant de session, par exemple `20260324-143000` ou le `sid` de l’exécution d’un workflow |

**Options :**

| Option | Description |
|:-----|:-----------|
| `--vendor <vendor>` | Surcharge du fournisseur CLI : `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Répertoire de travail de l'agent. Si l'option est omise ou vaut `.`, le premier dossier habituel du rôle qui existe, comme `apps/web`, sinon le répertoire courant. |
| `--resumed-from <run-id>` | Relie une nouvelle tentative à l’ID de l’exécution précédente. |
| `--task-id <id>` | ID de tâche issu du plan de session. Par défaut, l’ID de l’agent. |
| `--isolation <mode>` | Mode d’isolation par lancement. Prend actuellement en charge `worktree` : crée un worktree git à `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` sur la branche `oma/{sessionId}/{agentId}` et y exécute l’agent. Le worktree est conservé après la fin, avec les changements non commités de l’agent ; les commandes pour les relire, les commiter, les fusionner ou les supprimer sont affichées (aucune fusion automatique). |
| `--read-only` | Pour un relecteur : l’agent ne modifie aucun fichier, et son dernier message est enregistré comme rapport dans `.agents/results/`. `claude`, `codex`, `grok` et `qwen` démarrent avec les options de [`agent review`](#agent-review) ; cette section indique ce qu’un tel agent peut faire et la version qu’il lui faut. `pi` démarre sans ses outils d’édition et de shell. Tout autre fournisseur a besoin d’un `read_only_flag` dans sa configuration, sans quoi il est refusé. |
| `--fallback-vendors <vendors>` | Active une chaîne ordonnée, séparée par des virgules, d’au plus trois fournisseurs CLI configurés. La continuation exige un échec reconnu lié au quota, à la limitation de débit ou à une panne transitoire, ainsi qu’un nouveau point de contrôle de transmission sûre. |
| `--no-recheck` | Ignore l’exécution des vérifications manquantes ou obsolètes à la fin de l’exécution. Sans cette option, le parent les exécute avec vos permissions hors du bac à sable de l’agent. |

**Ordre de résolution du fournisseur :** option `--vendor` > surcharge `agents:` dans `oma-config.yaml` > valeurs par défaut des agents du `model_preset` actif.

**Résolution du prompt :** si l’argument du prompt est le chemin d’un fichier existant, son contenu est utilisé ; sinon l’argument est traité comme texte inline. La politique d’exécution, le contrat de résultat et ce dont seul ce fournisseur a besoin sont ajoutés automatiquement.

**Codes de sortie :**

| Code | Signification |
|:-----|:--------|
| `0` | L’enregistrement d’exécution s’est terminé avec l’état `completed`. |
| `3` | Le processus du fournisseur s’est terminé avec le code 0, mais l’exécution ne s’est pas terminée comme une exécution `completed` vérifiée (par exemple `partial`, `blocked` ou `failed`), et un événement `blocker.raised` avec le code `spawn.incomplete-result` est enregistré. Également renvoyé lorsqu’un successeur `--fallback-vendors` ne peut pas démarrer. Le lancement ne doit pas être considéré comme terminé. Les raisons et le chemin du fichier de résultat sont affichés. |
| `130` | Interrompu (Ctrl+C ou SIGTERM). |
| autre | Le processus du fournisseur lui-même a échoué ; son code de sortie est propagé. |

Voir [Résultats et reprise des agents](../guide/agent-results-and-resume.md) pour l’enregistrement d’exécution et la claim qui déterminent `completed`.

**Exemples :**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Bascule entre fournisseurs :** les candidats de repli doivent avoir une entrée dans la configuration CLI installée. Chaque tentative utilise la configuration de modèle de son fournisseur cible et passe par les contrôles de quota de session existants. Le proxy multi-fournisseurs `pi` est exclu de cette première fonction de repli. Aucun nouvel identifiant de fournisseur ni route d’API payante n’est créé.

Lorsque le repli est activé, la tâche reçoit l’instruction de préparer un enregistrement de transmission sûr, propre à l’exécution, sous `.agents/results/`. Un successeur lit cet enregistrement et vérifie l’espace de travail avant de poursuivre le travail restant. Un quota épuisé sans point de contrôle exploitable s’arrête avec un enregistrement needs-review. Une annulation, un échec ordinaire ou une exécution terminée ne déclenche pas de nouvelle tentative. `--read-only` ne dispense pas de cette exigence de point de contrôle.

Les événements de session enregistrent la raison de la transition ainsi que les fournisseurs source et cible ; chaque tentative possède sa propre identité d’exécution et renvoie vers son prédécesseur. Cela s’applique aux sous-processus lancés par `oma agent spawn` ; la commande ne change pas automatiquement une conversation interactive existante dans une application fournisseur. Omettre `--fallback-vendors` conserve l’exécution habituelle avec un seul fournisseur.

### agent status

Vérifie l’état d’un ou plusieurs sous-agents.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Arguments :**

| Argument | Obligatoire | Description |
|:---------|:---------|:-----------|
| `session-id` | Oui | Identifiant de session à vérifier |
| `agent-ids` | Non | Liste d’identifiants d’agents séparés par des espaces. Si elle est omise, aucune sortie n’est produite. |

**Options :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--project-root <path>` | Projet dont les enregistrements d’exécution, mémoires et fichiers PID sont vérifiés | Répertoire courant |

**Valeurs d’état :**
- `running`, `completed`, `partial`, `blocked`, `failed` : état du dernier enregistrement d’exécution de cet agent dans la session. `running` apparaît aussi pendant qu’OMA exécute les vérifications manquantes ou obsolètes d’une claim à la fin de `finish` et de `spawn`. Un enregistrement `running` dont le processus d’exécution a disparu est signalé comme `failed`. Le nom court et le nom long d’un rôle (`backend`, `backend-engineer`) trouvent les mêmes exécutions.
- `stale` : l’exécution est enregistrée comme `completed`, mais ses éléments de preuve ne sont plus valides.
- `legacy-<status>`, `unverified`, `legacy-completed` : lus depuis un ancien fichier `result-<agent>.md` ou un fichier d’état temporaire lorsqu’aucun enregistrement d’exécution n’existe.
- `running` / `crashed` depuis un fichier PID : le processus est actif, ou il a disparu.
- `not-found` : aucun enregistrement d’exécution, fichier de résultat, fichier d’état ni fichier PID n’a été trouvé.

**Format de sortie :** une ligne par agent : `{agent-id}:{status}`

**Exemples :**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

Effectue une revue de code avec un CLI IA externe (codex, claude, qwen ou grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--vendor <vendor>` | Fournisseur CLI : `codex`, `claude`, `qwen` ou `grok`. Par défaut, `codex` lorsque le fournisseur résolu n’est pas pris en charge. |
| `-p, --prompt <prompt>` | Prompt de revue personnalisé. Sans cette option, un prompt de revue par défaut est utilisé. |
| `-w, --workspace <path>` | Chemin à examiner. Par défaut, le répertoire courant. |
| `--no-uncommitted` | Examine uniquement les modifications commitées : les commits absents de la branche par défaut ou, s’il n’y en a pas, le dernier commit. |

**Ce que fait la commande :**
- S’exécute dans une nouvelle session, ou dans celle indiquée avec `--session-id`.
- Pour `codex`, utilise la sous-commande native `codex review`.
- Pour `claude`, `qwen` et `grok`, construit une demande de revue fondée sur un prompt et lance le CLI avec le prompt de revue.
- Par défaut, examine les modifications non commitées dans le répertoire de travail, y compris les fichiers que Git ne suit pas encore.
- Avec `--no-uncommitted`, examine les commits créés depuis que la branche a quitté la branche par défaut (`origin/HEAD`, sinon `main` ou `master`). S’il n’y en a pas, par exemple sur la branche par défaut après un push, examine le dernier commit. Les modifications non commitées sont laissées de côté.

**Ce qu’un relecteur peut faire :**

Une revue ne modifie aucun fichier. Chaque CLI démarre dans le mode le plus restreint où il lit encore tout le dépôt et exécute `git diff`, `git show`, `git log` et `git status` sans confirmation. Le `auto_approve_flag` du fournisseur n’est jamais utilisé. Une version plus ancienne que celle du tableau est refusée avec une erreur.

| Fournisseur | À partir de la version | Ce qui empêche l’écriture |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | Le sandbox en lecture seule, quels que soient les réglages de Codex. Les apps et les plugins sont désactivés. |
| `claude` | 2.1.323 | Il n’y a pas d’outils d’édition. Les commandes s’exécutent dans le sandbox de Claude Code, où le dépôt est en lecture seule et le réseau fermé. |
| `qwen` | 0.21.5 | Le mode plan sans outils d’édition, où seules les commandes de lecture s’exécutent. |
| `grok` | 1.0.114 | Le sandbox en lecture seule. Il n’y a pas d’outils d’édition. C’est la version de npm, que le Grok de l’installateur affiche comme `public`. |

- Le relecteur n’a accès qu’aux outils MCP en lecture seule d’`oma-code`. Avec `gortex` ou `serena`, il utilise `rg`, `grep` et `find` pour ses recherches.
- Sous Linux, le sandbox de `claude` a besoin de `bubblewrap` et de `socat`, celui de `grok` de `bubblewrap`. Sans `bubblewrap`, Grok ne démarre pas. Claude Code signale que son sandbox est désactivé, puis n’exécute que les commandes de lecture et celles que les réglages de l’utilisateur autorisent.
- Sous Windows, `claude` et `grok` n’ont pas de tel sandbox : une commande que les réglages de l’utilisateur autorisent peut encore modifier des fichiers. OMA le signale au démarrage de la revue.
- Il reste deux lacunes. Claude Code exécute une commande hors de son sandbox lorsque les réglages de l’utilisateur la nomment dans `sandbox.excludedCommands` et qu’une règle l’autorise. Sous Linux, une commande de Grok peut encore changer les droits d’accès d’un fichier.
- Grok met fin à la revue à la première commande qui demande une confirmation, par exemple une commande qui écrit dans un fichier avec `>`. OMA indique alors que la revue est incomplète et se termine avec le code de sortie 1.

**Exemples :**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set {#goal-set}

Associe un contrat d’objectif à un workflow persistant actif (oma-mode, ultrawork, work). Le contrat est appliqué mécaniquement par le hook Stop du mode persistant : la fin ne dépend plus du seul jugement du modèle.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Passez au moins l’une des options `--gate`, `--budget-minutes`, `--end` ou `--description` ; sinon, la commande échoue avec `Nothing to set`. Voir [Workflow persistant](../getting-started/glossary.md#persistent-workflow) et [Porte d’arrêt](../getting-started/glossary.md#stop-gate) dans le glossaire.

**Options :**

| Option | Description |
|:-----|:-----------|
| `--gate <keyword>` | Porte d’arrêt déterministe : `typecheck`, `test` ou `lint`. Se mappe vers le script de même nom dans package.json, exécuté comme tableau argv sans shell. Tant qu’elle est définie, le hook Stop n’autorise la fin du workflow **que si ce script réussit** ; en cas d’échec, il bloque avec la fin de la sortie pour que l’agent sache quoi corriger. Les commandes libres sont refusées — la valeur de la garde réside dans un fichier d’état modifiable par l’agent, et exécuter des chaînes arbitraires depuis ce fichier contournerait la couche d’autorisation. |
| `--budget-minutes <n>` | Budget en temps réel mesuré depuis l’activation du workflow. Une fois dépassé, le hook Stop désactive le workflow et autorise un arrêt honnête et partiel (verdict machine enregistré comme `gate.failed` avec `gate: "budget"` dans la trace des événements de session). |
| `--end <status>`, `--reason <text>` | Termine une exécution incomplète avec `partial` ou `failed` et indique ce qui l’a interrompue. Le prochain arrêt termine le workflow sans exécuter de garde, y compris dans Orca, et l’enregistre comme échoué avec ce motif. Une exécution complète se prouve avec `--gate`. |
| `--description <text>` | Description humaine de l’objectif. Informatif uniquement. |
| `--workflow <name>` | Workflow ciblé lorsque plusieurs workflows persistants sont actifs. |
| `--session-id <id>` | L’exécution visée : son ID de session, ou le suffixe d’ID de session fournisseur du fichier d’état. Nécessaire avec `--end` et lorsque plusieurs workflows persistants sont actifs. |

**Notes de comportement :**
- Garde réussie → le workflow est désactivé, `gate.passed` est émis et l’arrêt est autorisé.
- Chaque exécution de la garde dispose d’un budget de 25 secondes (`OMA_GATE_TIMEOUT_MS` peut seulement le réduire). Échec de la garde et dépassement du délai comptent tous deux dans la limite de renforcement (5) ; une garde durablement en échec ne peut donc pas bloquer les arrêts indéfiniment. Ne préférez `--gate test` que si le script `test` se termine largement dans ce budget.
- Tant que la session attend ses sous-agents ou ses commandes en arrière-plan, et toujours [dans Orca](../core-concepts/parallel-execution.md#inside-orca), l’arrêt est autorisé et la garde ne s’exécute pas. `--budget-minutes` continue de compter.
- Avant qu’une garde réussie ou `--end` ne termine le workflow, le hook Stop demande une fois les décisions obligatoires que l’exécution n’a pas enregistrées. [`state verify`](#state) affiche la même liste.
- Sans contrat d’objectif, le mode persistant se comporte exactement comme auparavant (seuls les prompts de renforcement s’appliquent) : le contrat est entièrement facultatif.

**Exemples :**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle {#goal-cycle}

Indique si une revue peut avoir lieu encore une fois. Un changement a droit à deux tours de revue, et une correction a besoin du second. La réponse vient des reçus d’exécution de cette revue : personne n’a à compter, et poser la question ne change rien. `/work`, `/ultrawork` et `/review` la posent avant de faire corriger un constat.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--session-id <id>` | Session dans laquelle la revue s’exécute ; pour `/ultrawork` et `/review`, c’est `{sessionId}-reviews`. Obligatoire. |
| `--task-id <id>` | ID de tâche de la revue. Obligatoire. |
| `--max <n>` | Tours de revue auxquels le changement a droit. Par défaut : `2`. |

**Notes de comportement :**
- Chaque exécution terminée de la revue est un tour. Une exécution interrompue n’en est pas un, mais après 3 tentatives (ou `max_attempts` du plan), il ne reste plus de tour non plus.
- Une nouvelle session qui poursuit le plan (`lineage_id`) ne remet pas le compte à zéro.

**Codes de sortie :** `0` si un autre tour peut commencer ; `3` s’il ne reste aucun tour ; `1` s’il n’y a pas de réponse, par exemple parce que le plan ne contient pas cette tâche.

**Exemple :**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees {#run-worktrees}

Donne à chaque tâche d’un plan son propre dossier et sa propre branche, afin que les agents puissent travailler en même temps sans toucher aux fichiers des autres. Chaque tâche qui peut commencer maintenant en reçoit un. Relancez la commande après chaque `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--session-id <id>` | Session du plan `.agents/results/plan-{sessionId}.json`. Obligatoire. |
| `--task-id <ids...>` | Ces tâches uniquement, même si leur travail est déjà fusionné et demande une correction. |

**Notes de comportement :**
- Le dossier se trouve à côté du dépôt, `{repository}-{sessionId}-{taskId}`, sur la branche `oma/{sessionId}/{taskId}`, et part du dernier commit de votre branche. Il ne contient pas les changements non commités ; la commande les nomme.
- Il contient le plan et ce que Git ignore dans `docs/plans/` et `.agents/results/api-contracts/`, mais ni paquets installés ni fichier `.env`.
- Les rôles `qa`, `design`, `judge` et `explore` ne modifient aucun fichier et ne reçoivent pas de dossier. Une tâche en échec garde son dossier pour la tentative suivante.

### run merge {#run-merge}

Commite ce que les tâches terminées ont laissé dans leurs dossiers, les fusionne dans votre branche actuelle dans l’ordre de leurs dépendances et exécute les vérifications du plan sur le résultat.

```text
oma run merge --session-id <id> [--yes]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--session-id <id>` | Session du plan. Obligatoire. |
| `-y, --yes` | Écrit les commits sans poser de question. Un agent ne peut utiliser cette option que si vous avez donné votre accord. Sans elle, la commande montre ce qu’elle ferait et vous interroge ; sans terminal, elle ne change rien et se termine avec `1`. |

**Notes de comportement :**
- Les worktrees créés par `oma agent spawn --isolation worktree`, Claude Code ou Orca sont fusionnés aussi : l’exécution d’une tâche indique où elle a travaillé.
- Le titre de la tâche devient le message du commit. Les commits portent votre identité Git, passent par les hooks Git du projet et par `scm.merge_invariants`, et ne reçoivent une ligne de coauteur que si `scm.co_author` la demande. Aucun push n’est effectué.
- La commande s’arrête avant le premier commit et nomme les fichiers lorsque vos propres changements ne sont pas commités, lorsqu’un nouveau fichier existe des deux côtés ou lorsqu’une tâche a laissé un secret probable ou un fichier hors de son `scope`.
- Un conflit reste ouvert dans votre dossier. Résolvez-le, commitez-le, puis relancez la commande : elle continue avec les tâches restantes. Ou annulez la fusion avec `git merge --abort`.
- Les rapports, plans et contrats écrits par les agents sont copiés dans le projet. Après la fusion, un dossier créé par `oma run worktrees` est supprimé, sauf si un fichier ignoré n’existe que là.

**Codes de sortie :** `0` si tout le travail terminé est fusionné et que chaque vérification passe ; `1` s’il reste quelque chose d’ouvert, comme une tâche inachevée, un conflit ou une vérification en échec.

**Exemple :**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Agents planifiés {#scheduled-agents}

### Cycle de vie d’une planification {#schedule-lifecycle}

Une tâche planifiée passe par les commandes ci-dessous. C’est le planificateur du système, et non un processus `oma` en cours d’exécution, qui déclenche chaque exécution.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Étape | Déclenchée par | Ce qui se passe | Enregistrée dans |
|:------|:-------------|:-------------|:------------|
| Aperçu | `schedule create ... --dry-run` | Résout l’expression cron et affiche l’éventuelle note d’arrondi de `--every` | stdout uniquement |
| Enregistrement | `schedule create` | Écrit le fichier `--env` lorsqu’il est demandé, enregistre la tâche système, puis écrit l’entrée du manifeste | Planificateur du système ; `~/.oma/schedule/schedules.json` ; `~/.oma/schedule/env/<id>` |
| Déclenchement | Planificateur du système | Lance `oma schedule run <id>` ; une tâche récurrente qui a dépassé son âge `--expires-after` est supprimée au lieu d’être exécutée | — |
| Exécution | `schedule run` | Lance `oma agent spawn` pour la tâche avec un délai d’une heure | `~/.oma/schedule/runs/<id>/` |
| Enregistrement du résultat | `schedule run` | Met à jour `lastFiredAt` ; supprime une tâche `--once` uniquement après une exécution sortie avec le code 0 | manifeste |
| Inspection et réparation | `schedule list`, `schedule sync` | Compare le manifeste au planificateur du système et répare la dérive | — |
| Suppression | `schedule delete <id>` | Supprime la tâche du manifeste et du planificateur du système | — |

`~/.oma` est la valeur par défaut de `OMA_HOME`. Pour des symptômes comme une tâche qui ne se déclenche jamais, consultez [Dépannage](../guide/troubleshooting.md).

### schedule create

Enregistre une tâche d’agent planifiée. Exactement une des options `--cron` et `--every` est obligatoire.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Arguments :**

| Argument | Obligatoire | Description |
|:---------|:---------|:-----------|
| `agent-id` | Oui | ID d’agent transmis à `oma agent spawn` au moment du déclenchement, par exemple `backend`, `frontend`, `qa` ou un alias de fichier d’agent comme `qa-reviewer`. Il n’est validé qu’au déclenchement de la tâche. |
| `prompt` | Oui | Description de la tâche transmise à l’agent au moment du déclenchement |

**Options :**

| Option | Description |
|:-----|:-----------|
| `--cron "<expr>"` | Expression cron à 5 champs (par exemple `"0 9 * * *"`). Mutuellement exclusive avec `--every`. |
| `--every "<phrase>"` | Intervalle en langage naturel : `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Une valeur qui ne correspond pas à un pas cron exact (par exemple `7m`) est arrondie, et la tâche n’est **pas** enregistrée sans l’ajout de `--accept-rounded`. Mutuellement exclusive avec `--cron`. |
| `--vendor <vendor>` | Surcharge du fournisseur CLI transmise à `oma agent spawn` : `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Détection automatique par défaut. |
| `-w, --workspace <path>` | Répertoire de travail de l’agent. Par défaut, le répertoire courant au moment de l’enregistrement. |
| `--once` | Mode à exécution unique : se déclenche une fois, puis se supprime après une exécution réussie. |
| `--expires-after <duration>` | Supprime une tâche récurrente lors de son premier déclenchement après cet âge. Indiquez des jours entiers avec l’unité `d`, par exemple `30d` ; `0` signifie jamais. Un nombre nu comme `30` et des valeurs comme `12h` ou `2w` sont refusés. |
| `--env <KEY1,KEY2>` | Capture les variables d’environnement nommées dans `~/.oma/schedule/env/<id>` (0600) pour injection à l’exécution. Seules les clés listées sont capturées, jamais tout l’environnement. |
| `--dry-run` | Affiche le cron résolu et l’éventuelle note d’arrondi sans créer de tâche système, d’entrée de manifeste ni de fichier d’environnement. |
| `--accept-rounded` | Enregistre un intervalle arrondi par `--every`, après examen de l’aperçu. |

**Ce que fait la commande :**
1. Analyse et valide l’expression cron (ou convertit la phrase `--every` en cron). Avec `--dry-run`, elle s’arrête ici.
2. Avec `--env`, écrit les variables listées dans `~/.oma/schedule/env/<id>`.
3. Enregistre la tâche auprès du planificateur du système : launchd sur macOS ; sur Linux, un minuteur systemd `--user`, ou la crontab de l’utilisateur lorsque systemd n’est pas disponible ; le Planificateur de tâches (`schtasks`) sur Windows ; crontab sur les autres systèmes POSIX. La tâche système appelle `oma schedule run <id>` à l’intervalle configuré.
4. Écrit la tâche dans `~/.oma/schedule/schedules.json` (manifeste global, permissions 0600).

**Exemples :**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

L’aperçu pour `--every 7m` affiche :

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Voir le [guide des agents planifiés](../guide/scheduled-agents.md) pour le parcours complet.

### schedule list

Liste toutes les tâches planifiées de tous les projets, regroupées par projet, avec l’état de dérive du système d’exploitation.

```text
oma schedule list [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**États de dérive :**

| État | Signification | Réparation |
|:------|:--------|:-------|
| `synced` | L’entrée du manifeste et la tâche système concordent | — |
| `stale` | L’enregistrement système invoque une commande que le CLI actuel n’accepte plus | `oma schedule sync` (`oma update` le fait aussi) |
| `missing-in-os` | Une entrée du manifeste n’a pas de tâche système | `oma schedule sync` |
| `orphan-in-os` | Le système possède une tâche absente du manifeste | `oma schedule sync --prune` |

**Exemples :**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Supprime une tâche planifiée du manifeste et du planificateur du système.

```text
oma schedule delete <id>
```

**Arguments :**

| Argument | Obligatoire | Description |
|:---------|:---------|:-----------|
| `id` | Oui | Identifiant de tâche fourni par `schedule list` (format : `sch_` suivi de 12 caractères parmi `a-z` et `2-7`) |

**Exemple :**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Exécute une tâche planifiée par identifiant. C’est le point d’entrée appelé par le planificateur du système au moment du déclenchement. Cette commande n’est normalement pas lancée à la main, mais elle permet de déboguer une tâche.

```text
oma schedule run <id>
```

**Ce que fait la commande :**
1. Recherche `<id>` dans le manifeste (sort avec un code non nul s’il est introuvable).
2. Supprime une tâche récurrente dont l’âge `--expires-after` est dépassé, au lieu de l’exécuter.
3. Charge les variables d’environnement capturées depuis `~/.oma/schedule/env/<id>` et les injecte.
4. Appelle `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` avec un délai d’une heure. `--vendor` n’est transmis que si la tâche en définit un.
5. Écrit le résultat dans `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Met à jour `lastFiredAt` dans le manifeste. Une tâche `--once` n’est supprimée qu’après une exécution sortie avec le code 0 ; une tâche unique en échec se déclenche de nouveau à sa prochaine échéance.
7. Échoue explicitement en cas d’expiration de l’authentification : sort avec un code non nul et affiche `re-auth required: <vendor>` sur stderr. Les autres échecs sortent aussi avec un code non nul. Ne réussit jamais silencieusement.

**Exemple :**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Ressynchronise le manifeste avec le planificateur du système. Répare les dérives après une migration du système ou une réinitialisation du planificateur.

```text
oma schedule sync [--prune]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--prune` | Supprime également les tâches système absentes du manifeste (orphan-in-os). Sans `--prune`, les tâches orphelines sont signalées mais conservées. |

**Exemples :**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Gestion de la mémoire {#memory-management}

### memory init

Initialise le schéma du magasin de mémoire de coordination.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |
| `--force` | Écrase les fichiers de schéma vides ou existants |

**Ce que fait la commande :** crée la structure de répertoires `.agents/state/memories/` et les fichiers de schéma initiaux utilisés par les agents et les workflows pour lire et écrire l’état de coordination.

**Exemples :**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Intégrations et utilitaires {#integration--utilities}

### auth status

Vérifie l’état d’authentification de tous les CLI pris en charge.

```text
oma auth status [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Contrôles :** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi et OpenCode CLI. `--json` affiche un booléen par clé, par exemple `{ "github": true, "claude": true, "codex": false, ... }`.

**Exemples :**
```bash
oma auth status
oma auth status --json
```

### stack detect

Liste, à partir des manifestes, les parties backend, frontend et mobile d’un projet. La commande ne fait que lire : les fichiers que Git suit ou n’ignore pas, sans les dossiers de dépendances et de build. `/stack-set` commence par elle.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Sans `dir`, elle lit la racine du projet. Chaque partie a ses `path`, `language`, `framework`, `skill` (dont le `stack/` la décrit), `from` (les fichiers qui ont donné la réponse) et `details` (versions et bibliothèques). Un dossier sans réponse claire figure sous `unsure` avec la raison, par exemple quand `package.json` et `pyproject.toml` se trouvent côte à côte.

**Exemple :**
```bash
oma stack detect --json
```

### verify

Vérifie la sortie d’un sous-agent selon les critères attendus.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Arguments de `verify agent` :**

| Argument | Obligatoire | Description |
|:---------|:---------|:-----------|
| `agent-type` | Oui | Un rôle : `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, ou le nom complet de l’agent (`db-engineer`) |

**Options :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Espace de travail à vérifier | Répertoire courant |
| `--session-id <id>` | Sélectionne le plan de session et les rapports | |
| `--task-id <id>` | Sélectionne la portée et le rapport d’une tâche ; nécessite un ID de session ou d’exécution | |
| `--run-id <id>` | Sélectionne le rapport exact d’une exécution ; déduit la session et la tâche de son reçu local | |
| `--json` | Affiche au format JSON | |
| `--output <format>` | Format de sortie (`text` ou `json`) | |

**Ce que fait la commande :** exécute les contrôles configurés pour le type d’agent indiqué, y compris les tests, les inspections statiques et le respect de la portée. Les contrôles de code du workspace inspectent toujours le workspace lorsqu’une tâche ou une exécution est sélectionnée.

Lorsque plusieurs plans de session ou reçus d’exécution correspondent, la vérification échoue et demande une identité explicite au lieu de choisir un fichier par son nom. Une nouvelle exécution sans rapport ne peut pas réutiliser le rapport d’une exécution antérieure. `--run-id` vérifie l’agent et le workspace du reçu avant d’utiliser sa session et sa tâche. Sans reçu local, fournissez les trois ID. Les anciens rapports TDD sans portée ne sont acceptés qu’avec l’ancien plan `.agents/plan.json`.

`verify judge` est le contrôle du juge de `/oma-mode`. Il lit uniquement des artefacts et se termine avec `0` lorsque `.agents/results/result-judge-{sessionId}-iter{N}.md` est lié, par hachage de contenu, à un reçu d’exécution `judge` (ou `qa-reviewer`) terminé dans la session `{sessionId}-judge` dont l’empreinte du workspace correspond toujours, ou lorsque le fichier de session consigne `judge-inline-fallback at iteration {N}`. Il vérifie la dernière itération sauf si `--iteration` en nomme une, et se termine sinon avec `1` en indiquant la raison et une remédiation — ainsi que pour toute itération au-delà de la cinquième, la limite de `/oma-mode` — en ajoutant un événement `gate.failed` à la session active sauf si `--no-emit` est défini. Chaque ligne `warning:` est non bloquante : l’une signale un juge en ligne, une autre un juge qui partage son fournisseur et son modèle avec l’implémenteur.

`verify reviews` est le contrôle des revues de `/ultrawork`. Il lit `.agents/results/reviews-{sessionId}.json`, le relevé des revues dues, et les reçus d’exécution. Il ne sort avec `0` que si chaque revue due (`plan`, `verify`, `refine`, `flow`, `release`) a une exécution `qa-reviewer` terminée avec cet identifiant de tâche dans la session `{sessionId}-reviews`. `verify` est toujours due, chaque revue a besoin de son entrée et d’un motif, et l’exécution la plus récente d’une revue compte. Un reçu ne nomme aucun agent : un agent qui commence et termine lui-même plusieurs exécutions n’est donc pas détecté. En cas d’échec, un événement `gate.failed` est ajouté à la session active, sauf avec `--no-emit`.

Le chemin enregistré est `verify agent` ; l’ancienne forme au niveau racine `oma verify <agent-type>` est refusée avec `Unexpected argument`.

**Contrôles communs (tous les types d’agents) :**
- **Contrôle de portée** : lit les portées de tâche dans `.agents/results/plan-{sessionId}.json` à la racine du projet, même lorsque `--workspace` est un sous-dossier ou un worktree séparé. Échoue sur un fichier affiché par `git diff`, ou un nouveau fichier non suivi, hors de la portée de l’agent. Les fichiers d’une autre tâche du plan, les nouveaux fichiers antérieurs au plan et les fichiers propres à OMA ne comptent pas.
- **Éléments de preuve TDD** : exige que le rapport sélectionné de chaque tâche concernée contienne l’ID exact de la tâche ainsi que ses propres entrées `red:` et `green:` non vides. Les rapports d’une autre session ou d’une nouvelle tentative ne peuvent pas remplacer le rapport sélectionné.
- **Secrets codés en dur** : analyse les fichiers `.py`, `.ts`, `.tsx`, `.js`, `.dart` à la recherche de motifs comme `password = "..."` et `api_key = "..."` (les fichiers de test et d’exemple sont exclus). Seuls les fichiers que Git suit ou n’ignore pas sont lus.
- **Test Smells** : analyse les fichiers de test que l’arbre de travail modifie par rapport à `HEAD` (plus les fichiers non suivis) et échoue sur les tests qui passent quel que soit le code. Rien n’est exécuté. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) est analysé avec `oxc-parser` : aucune assertion (`JS001`), test ciblé (`JS002`), test ignoré (`JS003`), titre dupliqué (`JS004`), hook dupliqué (`JS005`), promesse flottante (`JS006`), assertion tautologique (`JS007`). Python (`test_*.py`, `*_test.py`) est analysé avec le `ast` de la bibliothèque standard via `uv run --no-project python`, avec repli sur `python3` : aucune assertion (`TS001`), assertions uniquement sous `if`/`for`/`while`/`except` (`TS002`), exception avalée (`TS003`), saut inconditionnel ou `xfail` non strict (`TS004`), tautologie (`TS005`). Un test qui vérifie uniquement l’absence de plantage le précise dans son titre ou un commentaire (`smoke`, `does not throw`) ; tout autre cas délibéré porte `test-smell: ignore[CODE] <reason>` dans un commentaire sur la ligne signalée ou la ligne au-dessus. Ignoré si aucun fichier de test n’a changé ; avertit si un fichier de test modifié n’a pas pu être analysé. `--json` liste chaque constat dans `details`.
- **Commentaires TODO/FIXME** : compte les commentaires `TODO`, `FIXME`, `HACK` et `XXX` (avertit si l’un d’eux est trouvé).

**Contrôles propres à chaque agent :**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Type d’agent | Contrôles supplémentaires |
|:-----------|:-----------------|
| `backend` | Validation de syntaxe, recherche d’injections SQL possibles (pour Python avec la règle `S608` de ruff via `uvx`, sinon avec des motifs de texte) et tests, à partir des commandes `verify` de `.agents/skills/oma-backend/stack/stack.yaml` (écrit par `/stack-set`). Ignorés si ce fichier est absent |
| `frontend` | Validation de syntaxe et tests à partir des commandes `verify` de `.agents/skills/oma-frontend/stack/stack.yaml` (ou de `.agents/skills/angular-developer/stack/stack.yaml` si cette compétence est installée) ; sans ce fichier, compilation TypeScript (`tsc --noEmit`) et tests frontend (`vitest`). Toujours : détection des styles inline (`style={{`, avertissement seulement), usage du type `any` (échec au-delà de 3) |
| `mobile` | Validation de syntaxe et tests à partir des commandes `verify` de `.agents/skills/oma-mobile/stack/stack.yaml` ; sans ce fichier, analyse Flutter/Dart (`flutter analyze` ou `dart analyze`) et tests Flutter (`flutter test`) |
| `engineer` | Les vérifications `backend`, `frontend` et `mobile` de chaque domaine que la modification touche : les domaines dont la tâche du plan nomme les skills (`oma-backend`, `oma-frontend`, `oma-mobile`) ou, sans plan ou sans ce nom, les parties de `oma stack detect` qui contiennent des fichiers modifiés. Chaque vérification indique son domaine, et un domaine sans fichier modifié est laissé de côté |
| `qa` | Échoue s’il n’y a pas de rapport QA (`.agents/results/result-qa-*.md`) pour la session ou s’il n’indique aucun verdict (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Exécute les tests Python ou frontend selon le type de projet détecté |
| `pm` | Vérifie que `.agents/results/plan-{sessionId}.json` existe et contient un JSON valide |
| `refactor` | Avertit lorsqu’un fichier de test déjà présent a été modifié ou supprimé |
| `db` | Échoue lorsqu’une nouvelle migration Alembic, Prisma Migrate, SQLx ou sea-orm-migration n’a ni retour arrière ni commentaire `irreversible: <reason>` |
| `docs` | Échoue sur les références cassées des documents modifiés par cette tâche, telles que `oma docs verify` les trouve |
| `tf-infra` | `terraform fmt -check` sur les fichiers modifiés et `terraform validate` sur leurs modules ; ignoré si terraform ou `terraform init` manque |
| `architecture` | Avertit des fichiers modifiés en dehors de `docs/decisions/` et `.agents/results/` |
| autres rôles | Uniquement les vérifications communes |
<!-- oma-docs:ignore-end -->

`stack.yaml` est lu dans le workspace, sinon à la racine du projet. Ses commandes s’exécutent dans le dossier qui contient ce `.agents/`, ou dans `verify.cwd` en dessous, par exemple une partie d’un monorepo.

Les vérifications de `engineer`, `refactor`, `db`, `docs`, `tf-infra` et `architecture` portent sur ce que ce rôle a modifié depuis l’écriture du plan, commits compris, ou, sans plan, sur ce qui n’est pas commité. Les fichiers du périmètre d’une autre tâche lui sont laissés.

**Format de sortie :**
Chaque contrôle signale `PASS`, `FAIL`, `WARN` ou `SKIP` avec un message détaillé. Le résultat global est `ok: true` uniquement si aucun contrôle n’échoue.

**Exemples :**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Distribue un événement de hook fournisseur via le point d’entrée unique des hooks oma. C’est l’ABI canonique appelée par l’enveloppe `oma-hook.sh` générée pour chaque fournisseur. La commande peut aussi servir à déboguer ou tester isolément des chaînes de gestionnaires.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Options :**

| Option | Obligatoire | Description |
|:-----|:---------|:-----------|
| `--vendor <v>` | Oui | Identité du fournisseur. L’un de : `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` ou `qwen`. |
| `--event <e>` | Oui | Nom de l’événement de hook natif enregistré dans les paramètres du fournisseur (par exemple `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Non | Nom d’outil ou matcher facultatif transmis par l’enregistrement du hook (par exemple `Bash`) |
| `--raw` | Non | Affiche le résultat des handlers en JSON. Les ponts in-process l’utilisent ; `--vendor` accepte alors aussi `pi`, `opencode` et `kilo` |

**Contrat stdin / stdout :**
- **stdin** : payload JSON natif du fournisseur (le même objet que celui transmis aux processus de hook).
- **stdout** : JSON dans le dialecte du fournisseur (ou texte brut pour les prompts kiro) lorsqu’un gestionnaire s’active ; vide lorsqu’aucun gestionnaire ne produit de sortie.
- **code de sortie** : toujours `0` (tolérance aux pannes — les erreurs sont écrites sur stderr et l’agent n’est jamais bloqué).

**Flux des données à l’exécution :**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Déboguer des chaînes de gestionnaires isolément :**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Une sortie stdout vide signifie que la chaîne n’a rien fait pour cet événement. Un nom d’événement que la table de routage du fournisseur n’enregistre pas (par exemple `BeforeTool` pour `antigravity`) exécute une chaîne vide et n’affiche rien. Un objet JSON sur stdout est le dialecte du fournisseur que recevrait la session d’agent.

**Notes de portée :**
- Les entrées `statusLine`/hud ne passent pas par `oma hook run` (l’affichage du chemin critique reste sur un chemin `bun` direct).
- Quand une installation de projet et une installation globale enregistrent le même événement, la globale ne fait rien dans `oma hook run` ; les hooks du projet s’en chargent.

Voir `apps/cli/commands/hook/command.ts` pour l’implémentation du routeur et `apps/cli/commands/hook/probe/` pour la matrice de compatibilité par fournisseur.

**Exemples :**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` exécute un gestionnaire de hook installé via l’adaptateur de mémoire du CLI.

---

### hook probe

Sonde la compatibilité des hooks par fournisseur et affiche une matrice de couverture.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Options :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--vendor <list>` | Fournisseurs à sonder, séparés par des virgules | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Format de sortie : `text`, `md` ou `json` | `text` |
| `--hooks-dir <dir>` | Remplace le répertoire `.agents/hooks/core` | Détecté automatiquement |

**Ce que la commande contrôle :** pour chaque fournisseur, vérifie si les scripts de hook fondamentaux (`keyword-detector`, `persistent-mode`, etc.) sont présents et si le JSON de variante mappe correctement les événements vers les chaînes de gestionnaires. Le code de sortie vaut `1` si un fournisseur signale l’état `failed`.

**Exemples :**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

Gère les clés API et autres secrets dans le trousseau du système (Trousseau macOS, Secret Service Linux ou Gestionnaire d’identifiants Windows), avec l’appui de `@napi-rs/keyring`. Les valeurs n’apparaissent jamais dans l’historique shell ni dans les fichiers d’environnement ; seuls les noms de clés sont suivis dans `~/.oma/state/vault-index.json` afin que `oma vault list` puisse les énumérer sans exposer les secrets.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Sous-commandes :**

| Sous-commande | Description |
|:------------|:-----------|
| `store <name>` | Demande une valeur secrète (saisie masquée) et l’écrit sous `name` dans le trousseau système. `--value <value>` accepte une valeur inline pour un usage non interactif (visible dans l’historique shell ; préférez l’invite). |
| `get <name>` | Affiche la valeur stockée sur stdout sans décoration afin de pouvoir l’utiliser dans les shells : `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Sort avec le code `2` si la clé n’existe pas. |
| `list` | Liste les noms de clés stockés avec leur horodatage `createdAt`. Les valeurs ne sont jamais affichées. |
| `delete <name>` | Supprime le secret du trousseau et de l’index. L’ancienne forme `vault rm` est refusée. |

**Règles des noms de clés :** 1 à 64 caractères parmi `[A-Za-z0-9._-]`. Exemples : `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Dépendance native :** le module natif `@napi-rs/keyring` est chargé à la demande ; s’il ne peut pas être chargé (par exemple sur Linux sans interface graphique avec `libsecret` ou `gnome-keyring`), la commande affiche une erreur explicite avec une indication d’installation au lieu d’un repli silencieux.

**Exemples :**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

Nettoie les processus de sous-agents orphelins et les fichiers temporaires.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--dry-run` | Affiche ce qui serait nettoyé sans modifier les fichiers |
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Ce que la commande nettoie :**
- Fichiers `subagent-*.pid` orphelins dans le répertoire temporaire du système (`os.tmpdir()` : généralement `/tmp` sur Linux, `$TMPDIR` sur macOS, `%TEMP%` sur Windows).
- Fichiers `subagent-*.log` orphelins dans le même répertoire.

**Exemples :**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Installe `oma-code`, le programme qui répond aux questions de vos agents sur le code, et l’utilise pour vérifier un package Dart.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Sous-commandes :**

| Commande | Description |
|:--------|:-----------|
| `code install` | Télécharge le `oma-code` de cette version d’OMA dans `$OMA_HOME/tools/oma-code/` (par défaut `~/.oma/tools/oma-code/`), vérifié avec son SHA-256. `oma install` et `oma update` font de même. |
| `code check` | Analyse un package Dart avec le SDK Dart du projet, par exemple dans un hook Git. `--project` vaut par défaut `apps/mobile` ; `--timeout` (par défaut `60s`) s’applique à chaque question ; `--staged` refuse les entrées qui diffèrent de l’index Git. |

Ce à quoi `oma-code` peut répondre, et pour quels langages : [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Classe les fichiers de code qui changent souvent et sont complexes : les premiers candidats à un refactoring.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Arguments :**

| Argument | Description | Valeur par défaut |
|:---------|:-----------|:--------|
| `path` | Dossier dont les fichiers sont classés | Répertoire courant |

**Options :**

| Option | Description |
|:-----|:-----------|
| `--limit <n>` | Nombre de fichiers affichés (par défaut : `30`) |
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Contenu affiché :** pour chaque fichier, `changes` (commits de l’année écoulée), `complexity` (la complexité cyclomatique de toutes ses fonctions réunies) et `score` (le produit des deux), du plus élevé au plus bas. La mesure porte sur les 300 fichiers de code les plus modifiés.

Nécessite [lizard](https://github.com/terryyin/lizard) : `uv tool install lizard` ou `pip install lizard`.

**Exemple :**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize

Visualise la structure du projet sous forme de graphe de dépendances.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--focus <node-or-path>` | Sélectionne uniquement les références requises (transitivement) par le nœud ou le chemin |
| `--affected <paths...>` | Trouve les définitions, workflows et contrôles touchés par les modifications de ces chemins |
| `--json` | Affiche au format JSON |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Ce que fait la commande :** analyse la structure du projet et génère un graphe de dépendances montrant les relations entre compétences, agents, workflows et ressources partagées.

**Exemples :**
```bash
oma visualize
oma visualize --json
```

### search

Primitives de recherche mécaniques couvrant la récupération, les métadonnées, RSS, les médias, le code et l’évaluation de confiance. La plupart des sous-commandes écrivent du JSON sur stdout (mis en forme avec `--pretty`) ; `rss google` affiche une URL.

```text
oma search <subcommand> ...
```

**Sous-commandes :**

| Sous-commande | Rôle |
|:-----------|:--------|
| `fetch <url>` | Récupère une URL via un pipeline à escalade automatique (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Récupère via le gestionnaire d’API de plateforme correspondant (la première stratégie essayée par `fetch`) |
| `api search <query>` | Diffuse une recherche par mots-clés vers les plateformes compatibles (`--platforms <list>`) |
| `meta <url>` | Extrait les métadonnées OGP / JSON-LD / Schema.org |
| `rss fetch <url>` | Découvre et analyse un flux RSS / Atom |
| `rss google <query>` | Construit une URL RSS Google News pour une requête (`--locale`, par défaut `en-US`) |
| `web <query>` | Recherche avec le fournisseur web sélectionné (`--provider`, `--limit`, `--timeout`) |
| `providers` | Liste les fournisseurs enregistrés sans requête réseau |
| `media <url>` | Extrait les métadonnées multimédias via `yt-dlp` (1858 sites) |
| `archive <url>` | Récupère via le repli AMP / archive.today / Wayback |
| `trust <domain>` | Résout le niveau ou score de confiance d’un domaine |
| `code <query>` | Recherche du code via `gh` (GitHub) ou `glab` (GitLab) |
| `doctor` | Vérifie les dépendances (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Options communes des sous-commandes URL/requête :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Délai par stratégie, par exemple `15s` (non accepté par `trust` ni `code`) | `15s` (`30s` pour `media`) |
| `--locale <value>` | En-tête `Accept-Language` | `en-US,en;q=0.9` |
| `--pretty` | Met en forme la sortie JSON | `false` |

**Options supplémentaires de `fetch` :**

| Option | Description |
|:-----|:-----------|
| `--only <strategies>` | Stratégies à exécuter, séparées par des virgules (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Stratégies à ignorer, séparées par des virgules |
| `--include-archive` | Ajoute la stratégie d’archive comme dernier repli |

**Options supplémentaires de `media` :**

| Option | Description |
|:-----|:-----------|
| `--subs` | Écrit les sous-titres |
| `--sub-lang <list>` | Langues des sous-titres, séparées par des virgules (par défaut : `en`) |
| `--format <spec>` | Spécification de format yt-dlp |

**Options supplémentaires de `code` :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Hôte | `github` |
| `--language <lang>` | Filtre de langage | |
| `--repo <owner/repo>` | Limite à un dépôt | |
| `--limit <n>` | Nombre maximal de résultats | `20` |

**Codes de sortie :** `0` OK, `1` erreur, `2` bloqué, `3` introuvable, `4` entrée invalide, `5` authentification requise, `6` délai dépassé.

**Exemples :**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

Le registre expose aussi les assistants explicites de découverte suivants :

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` émet du JSON même sans `--json` (sauf `rss google`, qui affiche une URL). `--pretty` ne modifie que la présentation ; il ne modifie pas le schéma du résultat. `search web` accepte `--provider`, `--limit`, `--timeout`, `--json` et `--pretty`. Si une stratégie est bloquée ou qu’une dépendance manque, utilisez le tableau des codes de sortie ci-dessus et relancez `oma search doctor` avant de changer de stratégie.

### image

Génère des images IA avec le fournisseur auquel vous êtes connecté, ou avec plusieurs pour les comparer.

```text
oma image <subcommand> ...
```

**Sous-commandes :**

| Sous-commande | Rôle |
|:-----------|:--------|
| `generate <prompt...>` | Génère des images via `codex` (votre forfait ChatGPT), `antigravity` (CLI `agy`, gratuit avec une connexion Gemini Code Assist) ou `pollinations` (clé API, payé sur son solde de pollen) |
| `edit <picture> <change...>` | Modifier un élément d'une image avec `codex` ou `antigravity` ; l'original reste tel quel |
| `doctor` | Indiquer pour chaque fournisseur s'il est prêt, ce qu'il sait faire et ce que coûte une image |
| `vendor list` | Liste les fournisseurs enregistrés et les modèles pris en charge |

**Options de `image generate` :**

| Option | Description | Valeur par défaut |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (premier fournisseur prêt) \| `codex` \| `antigravity` \| `pollinations` \| `all` (comparaison) | `image.default_vendor`, sinon `auto` |
| `--size <size>` | Toute valeur `WxH` dont les bords sont divisibles par 16, de 16 à 3840, et le rapport d’aspect de 1:3 à 3:1 ; `auto` est aussi accepté. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Nombre d’images (1..5) | `1` |
| `--output-dir <path>` | Répertoire de sortie | `.agents/results/images/{timestamp}-{shortid}/` (suffixe `-compare` avec `--vendor all`) |
| `--allow-external-output` | Autorise les chemins de sortie hors de `$PWD` | `false` |
| `--model <name>` | Modèle du fournisseur `pollinations` ; `codex` et `antigravity` choisissent eux-mêmes le leur. | `flux` |
| `--timeout <duration>` | Délai par image | `180s` |
| `-r, --reference <path>` | Image(s) de référence ; répétable ou séparée par des virgules. `codex` en prend jusqu'à 5, `antigravity` jusqu'à 3, `pollinations` aucune. Chaque fichier ≤5 Mo en PNG/JPEG/GIF/WebP (validation des octets magiques). | |
| `-y, --yes` | Ignore la confirmation de coût | `false` |
| `--no-prompt-in-manifest` | Stocke le SHA256 du prompt au lieu du texte brut | `false` |
| `--dry-run` | Affiche le plan et l’estimation du coût ; n’exécute rien | `false` |
| `--output <format>` | Format de sortie CLI : `text` \| `json` | `text` |

Chaque exécution écrit un `manifest.json` à côté des images générées ; il enregistre le fournisseur, le modèle, le prompt (ou son hash), la taille, la qualité et le coût. Aucun n’est remplacé : dans un dossier qui en a déjà un, elle écrit `manifest-2.json`, `manifest-3.json`, etc., et affiche le chemin.

**Options de `image edit` :** `--vendor auto|codex|antigravity` (`auto` prend `codex`, puis `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` et `--output`, comme pour `generate`. Le résultat est enregistré sous `<name>-edit.<ext>` sans remplacer de fichier ; `pollinations` et `--vendor all` sont refusés avec le code de sortie 4. Le fournisseur redessine toute l'image et choisit la taille et le format ; voir [Modifier une image](../guide/image-generation.md#editing-a-picture).

**Exemples :**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Modifier un élément d'une image ; cup.png reste, out/cup-edit.png est nouveau
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Planifie, écrit et produit des vidéos courtes, explicatives et de démonstration. `generate` crée le brief, le script, la spécification de rendu et le manifeste d’exécution ; une composition et un compositeur fonctionnel sont nécessaires avant de produire un véritable MP4.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` accepte `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` et `--capture-stop duration:<seconds>|selector:<css>`. Une démonstration utilise un enregistrement que vous fournissez avec `--capture` ; `--source file` est la valeur par défaut, et `--source web --url <url>` ajoute seulement l’URL comme contexte (le CLI n’ouvre ni n’enregistre de navigateur). `--polish` fait passer la capture par la composition `Demo`, où les informations personnelles sont masquées ; sans cette option, le MP4 de sortie est la capture brute, non masquée. `--visual stock` sélectionne le fournisseur Pexels lorsque sa clé est définie, et un visuel de type slide nécessite que `visual.ref` dans le script pointe vers un répertoire de deck existant. `--output-dir` choisit la racine d’exécution, `--allow-external-output` autorise un chemin hors de `$PWD`, `--max-usd` fixe un plafond de coût, `-y, --yes` ignore la confirmation du coût, `--seed` stabilise les entrées de planification, `--timeout` limite chaque appel à un fournisseur visuel ou musical, `--script` injecte un `script.json` rédigé par l’agent et `--no-brief-in-manifest` stocke un hash du brief au lieu de son texte. `--dry-run` s’arrête après la planification. `--output text|json` contrôle l’enveloppe CLI. `--force` recrée chaque image ; sans ce drapeau, les images d’une exécution précédente sont conservées quand rien de ce qui était demandé n’a changé.

`doctor` vérifie la chaîne d’outils HyperFrames/MPT en cache et accepte `--install`, `--upgrade`, `--install-mpt` et `--install-strudel`. `provider list` indique la disponibilité des fournisseurs et l’état des clés. `compose` crée ou actualise la composition d’exécution et affiche le contrat d’écriture ; `render` exécute le lint, produit le rendu et sonde la sortie. L’absence du compositeur, de la composition ou d’une dépendance de la chaîne d’outils est une erreur. Le chemin réservé aux tests `OMA_VIDEO_MOCK=1` est le seul mode de remplacement ; une exécution normale ne substitue jamais un MP4 texte ou minuscule.

Une sortie JSON réussie contient `runDir`, `manifestPath`, `scriptPath` et `renderSpecPath` ; le manifeste enregistre les fournisseurs sélectionnés, les entrées et les ressources générées. Après `compose`, écrivez la composition générée selon son `AUTHORING.md`, puis relancez `render`. Si une clé fournisseur est indisponible, lancez `oma video doctor` ; si une exécution de démonstration s’arrête avec des instructions d’enregistrement, fournissez l’enregistrement avec `--capture` ; si le rendu échoue, corrigez les diagnostics de composition avant de réessayer.

### voice

Transformer un texte en fichier WAV, ou un fichier audio en transcription, avec l’application locale Voicebox ou un backend VoiceStudio (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` accepte `--profile`, `--output-file`, `--language`, `--engine`, `--force` et `--no-manifest`. Sans `--profile`, il prend `voice.asset_profile` ; `--language` et `--engine` ne valent qu’avec Voicebox, et rien n’est lu à voix haute. `transcribe` accepte `--output-file`, `--language`, `--model` et `--force`. Sans `--output-file`, le résultat va dans un nouveau dossier sous `.agents/results/voice/`. Les deux écrivent un `manifest.json` et conservent un fichier existant tant que `--force` n’est pas passé. Voicebox refuse quand un modèle manque ; VoiceStudio peut télécharger les poids d’un moteur de parole à sa première utilisation.

### star

Ajoute une étoile à oh-my-agent sur GitHub.

```text
oma star
```

Aucune option. Le CLI `gh` doit être installé et authentifié. La commande ajoute une étoile au dépôt `first-fluke/oh-my-agent`.

**Exemple :**
```bash
oma star
```

### describe

Décrit les commandes CLI au format JSON pour l’introspection à l’exécution.

```text
oma describe [command-path]
```

**Arguments :**

| Argument | Obligatoire | Description |
|:---------|:---------|:-----------|
| `command-path` | Non | Commande à décrire. Si omis, décrit le programme racine. |

**Ce que fait la commande :** affiche un objet JSON contenant le nom, la description, les arguments, les options et les sous-commandes de la commande. Les agents IA l’utilisent pour comprendre les capacités CLI disponibles. Les chemins utilisent des espaces, par exemple `skill eval` ; les formes avec deux-points et les autres formes supprimées renvoient `Unknown command`. `--json` est accepté et ne change rien, car la réponse est toujours en JSON.

**Exemples :**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Commandes de recherche et d’artefacts {#research-and-artifact-commands}

Ces familles sont utiles lorsque la sortie est un artefact de recherche, une présentation ou un rapport. Elles restent volontairement courtes ici ; les guides liés expliquent le workflow et les choix de récupération.

### intel suggest

Propose du travail produit à partir de signaux du marché et du dépôt :

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` fournit la configuration complète. Pour une exécution ponctuelle, `--topic`, `--target`, `--repos`, `--since` et `--last-commits` choisissent les entrées. `--output-dir` contrôle les rapports locaux et `--fixture` fournit un jeu JSON local pour une revue déterministe. `--create-issue` crée les candidats acceptés dans GitHub et exige une cible configurée ainsi qu’une confirmation ; associez `--base-repo <owner/name>` pour sélectionner le dépôt et n’utilisez `--yes` que dans un contexte d’automatisation déjà approuvé. `--dry-run` et `--json` sont des chemins d’inspection sûrs.

### market

La famille market délègue au moteur amont `last30days` résolu. Commencez par la garde et le résolveur :

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` renvoie le code 2 avec une reformulation pour les sujets piégés par les mots-clés ou trop larges ; `--force` contourne cette garde uniquement si l’utilisateur veut explicitement poursuivre. `market resolve` accepte `--refresh` et `--offline`, tandis que `market update` installe la version de last30days qu’OMA a relue, ou y amène celle qui est installée. Elle demande d’abord confirmation ; sans terminal, ou avec `--json`, elle n’installe rien sans `--yes`. `market run` transmet ses arguments restants au moteur Python résolu et ajoute `--save-dir` depuis `market.save_dir` lorsqu’un sujet est fourni. Lisez [Recherche de marché](../guide/market-research.md) avant de choisir les options amont ; sa sortie `--help` appartient au moteur géré et évolue avec la version.

### docs

Utilisez la famille docs pour examiner la dérive documentaire. Les commandes produisent des rapports ; `sync` liste les candidats pour l’agent hôte et ne modifie pas les fichiers.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` contrôle les références locales et régénère `docs/generated/doc-refs.json` ; `--urls-sync` attend le passage URL facultatif de `lychee`. `sync` utilise par défaut les modifications indexées, puis `HEAD~1..HEAD`, et émet des candidats `{doc, changedFiles, matchedRefs}`. `i18n` signale la dérive structurelle entre les documents sources et leurs traductions, tandis que `lint` signale les problèmes de style des documents traduits (`cjk-em-dash`, `wrong-language`, `broken-bold`). Les deux lisent `web/docs` et les dossiers Docusaurus de `web/i18n` ; [`docs.i18n` dans `oma-config.yaml`](../guide/configuration-reference.md) indique d’autres emplacements. Un contrôle qui ne trouve aucun document se termine par une erreur. Aucune de ces sous-commandes ne modifie automatiquement la documentation.

### slide

`oma slide` travaille sur un répertoire de fragments HTML de diapositives en 1920×1080. Le plus petit parcours fonctionnel est :

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

La porte de qualité signale les débordements, chevauchements et problèmes de taille de police. Utilisez `--slide <file>` pour une vérification sur une seule diapositive et `--report-file <path>` avec la sortie JSON. N’exportez qu’après validation :

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

L’export PPTX est expérimental : le texte se trouve dans des zones de texte au-dessus d’une image de chaque diapositive, et `--pictures-only` laisse tout le texte dans les images. `slide import pptx <file>`, `slide asset fetch-video <url>` et `slide style list|preview|get <slug>` couvrent les ressources d’entrée et la découverte de styles. Utilisez [oma-slide](../guide/content-and-research.md#slides-and-presentations) pour les choix d’écriture et les contraintes de scène fixe.

### scholar

Recherche des articles et des métadonnées de travaux, puis valide les sidecars avant partage :

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` peut limiter les résultats OpenAlex avec `--year-min` et ajouter Semantic Scholar avec `--always-fallback`. `get --section` accepte `statements`, `evidence`, `relations`, `artifacts` ou `citation`. `lint --lenient` transforme les références croisées pendantes en avertissements ; `--fail-on-warning` fait échouer la CI en cas d’avertissement. Le CLI interroge Knows et OpenAlex ensemble, se tourne vers Semantic Scholar quand OpenAlex n’a aucun résultat et ne liste qu’une fois un article de même titre ; il n’envoie pas les sidecars en amont. `cite` produit une référence BibTeX, APA ou IEEE (`--style`) pour un DOI ou `arXiv:<id>` à partir de la notice de son agence DOI ; un champ absent de la notice est omis.

### explain

`/explain` est le workflow de rédaction. La CLI effectue le rendu du brouillon écrit par le workflow et valide le résultat :

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` transforme un brouillon Markdown (un fichier, ou stdin avec `-`) en une page HTML autonome enregistrée dans `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` ; `--output-file` indique un autre chemin. Le brouillon ne contient que le contenu : un panneau par titre `## `, plus des blocs de composants (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). Le moteur de rendu calcule la disposition des diagrammes, répartit les panneaux en lignes et applique le thème (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` règle la vérification du texte ; avec `strict`, un seul avertissement fait échouer le rendu. `components [name]` affiche la syntaxe d’un composant. `patch` remplace un seul panneau à partir du brouillon intégré à la page. `render --template sheet|doc` choisit entre une grille de panneaux et une colonne avec sommaire. `lint` vérifie le texte d’un brouillon sans en effectuer le rendu.

Passez un fichier ou `--input-dir`, jamais les deux. La validation couvre le contrat HTML autonome et signale les échecs lisibles par machine ; elle n’évalue pas l’exactitude de l’explication. Voir [Explicateur de code](../guide/code-explainer.md).

## Inspection de l’état, des modèles et de la mémoire {#state-model-and-memory-inspection}

Les familles suivantes exposent l’état durable des workflows ainsi que les diagnostics des modèles et fournisseurs. Préférez `--dry-run` pour les actions de type nettoyage et `--json` lorsqu’un autre programme consommera le résultat.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` indique les décisions qu’une exécution de `work`, `ultrawork` ou `oma-mode` aurait dû enregistrer et n’a pas enregistrées ; ses reçus d’exécution montrent lesquelles étaient attendues. Avec `--checkpoint` et `--instance`, la commande vérifie une seule décision de n’importe quel workflow ; listez les points de contrôle d’un workflow avec `state decisions list <workflow>`. `state summary [session-id]` exporte un résumé de session vers le magasin de coordination.

`state emit` enregistre un événement [L1](../getting-started/glossary.md#l1-and-l2-memory) avec une catégorie et des métadonnées de session explicites. La commande refuse une décision qu’un workflow exige si elle n’a pas de `instanceId`, qui indique sur quoi elle porte. `state migrate` déplace les sessions historiques vers le profil sélectionné. `state repair` répare les fichiers d’état malformés. `state decisions list` et `state inject-log list|get` inspectent les décisions obligatoires et les entrées d’audit des injections. `state trajectory` associe les événements L1 d’une session aux transcriptions des sessions des fournisseurs dans lesquelles elle s’est exécutée. Le résultat est un journal unique, tour par tour, des prompts, des réponses du modèle, des appels d’outils, des durées et de l’utilisation des tokens ; `--open` l’affiche dans le tableau de bord web, à l’adresse `/trajectory`. Les transcriptions sont lues dans le stockage de sessions de chaque fournisseur : Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness et Cursor. `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` et `DSH_HOME` sont pris en compte. Kiro n’horodate que les prompts, et Cursor n’enregistre ni horodatage ni résultat d’outil ; une transcription Cursor est donc affichée en entier au lieu d’être limitée à la session. Un fournisseur sans transcription lisible n’apparaît qu’avec ses événements L1. `state activate`, `state archive` et `state purge` sont des actions explicites ; les anciens indicateurs booléens sont rejetés. N’archivez ou ne purgez qu’après examen d’un dry-run, car ces commandes modifient l’état local.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` compare le registre aux listes de fournisseurs en direct et peut sonder les nouveaux candidats. `model probe` teste un slug auprès du CLI de son fournisseur. `model propose` produit un correctif `models:` pour `oma-config` ; utilisez `--write` uniquement si vous voulez modifier la configuration. La disponibilité du fournisseur et le quota peuvent faire échouer les sondes même lorsqu’une entrée du registre est valide.

### agent evidence commands

Les exécutions natives d’agents suivent une séquence appuyée par des éléments de preuve :

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context` : charge le contexte sélectionné par le graphe pour le rôle.
- `agent begin` : démarre une exécution, affiche un ID d’exécution généré ainsi que `claimPath`, et avertit s’il ne trouve aucun plan pour la session dans ce checkout.
- `agent verify` : exécute les vérifications épinglées (`--required`), les restreint avec `--affected` ou exécute la commande placée après `--`. Stdout n’imprime que les reçus en JSON ; la sortie des vérifications va sur stderr.
- `agent finish` : enregistre la claim et exécute les vérifications manquantes ou obsolètes avant de trancher. Il refuse un fichier écrit avant `begin` ou le `claimPath` d’une autre exécution, en laissant l’exécution ouverte.
- `agent resume` : avec `--dry-run`, classe chaque tâche en `reused`, `ready` (avec `due` : `recheck` ou `agent`), `running` ou `blocked`. Avec `--no-agents`, exécute les revérifications dues et tranche sans démarrer d’agents. `--rerun-failed` relance aussi les vérifications échouées même si aucun fichier n’a changé. `--max-attempts <n>` (par défaut `3`) plafonne les relances d’agent autorisées par le plan.
- `agent restore <run-id> [files...]` : rétablit les fichiers livrés octet par octet depuis la copie sauvegardée lors de `finish`, tout en conservant une copie de ce qu’il remplace. `--dry-run` imprime du JSON sur stdout et le diff sur stderr sans rien écrire. Un fichier dont le contenu actuel est requis par une autre claim acceptée est laissé intact sauf si vous le nommez explicitement.

Passez `--no-recheck` à `agent finish`, `agent resume` ou `agent spawn` pour ignorer les vérifications automatiques. Sinon elles s’exécutent avec les permissions de l’appelant : hors du bac à sable de l’agent pour `spawn`, et à l’intérieur lorsqu’un agent natif appelle `finish` lui-même. `agent verify`, `agent finish`, `agent restore` et `agent resume` acceptent `--project-root <path>` pour cibler un autre projet.

Voir [Résultats d'agent et reprise](../guide/agent-results-and-resume.md) pour la forme du plan et de la claim. Ces commandes appartiennent au contrat d’exécution OMA ; le travail utilisateur ordinaire peut utiliser `agent spawn` ou `agent review`.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` accepte `all` (par défaut), `sessions` ou `serena`. `--max-age <duration>` nécessite une unité, par exemple `50d` ; `0` désactive l’élagage fondé sur l’âge. Lors de l’élagage des sessions, `memory gc` supprime aussi les copies de fichiers livrés et les instantanés de l’arbre de travail nommés uniquement par les exécutions de sessions supprimées (`prunedRunFiles` dans le JSON) ; les enregistrements d’exécution restent intacts.

`memory keys` configure les identifiants de connexion Honcho ou d’embedding ; `--dry-run` prévisualise les destinations sans lire ni écrire de clés. `memory setup` prépare un endpoint AgentMemory et peut éventuellement l’installer ou le démarrer avec `--install` ou `--start`. `memory daemon` et `memory service` gèrent l’intégration avec un processus local ou un service système. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` et `memory gc` sont des actions de maintenance ; inspectez leur sortie JSON ou dry-run avant de les appliquer. Une sauvegarde copie `~/.agentmemory` et, si AgentMemory conserve ses données dans un autre dossier, ce dossier sous `data-dir/`.

La [reprise du travail sur un autre appareil](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) est désactivée par défaut. Conservez les identifiants de chaque appareil hors du dépôt. `oma memory hub scope --namespace <id>` affiche la liaison prévue avec la copie de travail actuelle, la branche exacte et la valeur éventuelle de `OMA_HANDOFF_WORK`. Sur le serveur, lancez `oma memory hub serve` derrière un accès HTTPS privé du tailnet. La passerelle écoute uniquement sur l’interface de bouclage. Avant d’ouvrir la CLI d’un autre fournisseur, lancez `oma memory hub sync` pour échanger les résumés expurgés et les mettre en cache localement à titre indicatif.

## Gestion des compétences {#skill-management}

### Choisir une commande de compétence {#choosing-a-skill-command}

Commencez par les commandes hors ligne. Les commandes marquées **direct** appellent des modèles via les CLI de fournisseurs configurés, ce qui consomme du quota ou de l’argent ; la plupart affichent un aperçu du coût et demandent confirmation, sauf si vous passez `--yes`.

| Objectif | Commande | Appels de modèle | Écritures | Prérequis |
|:-----|:--------|:------------|:-------|:-------------|
| Contrôler le chevauchement des descriptions entre compétences | `oma skill audit` | Aucun | Rien | Compétences installées |
| Vérifier l’écriture de SKILL.md | `oma skill lint [--skill <id>]` | Aucun | Rien | Compétences installées |
| Rejouer les verdicts d’utilité enregistrés | `oma skill eval --skill <id>` (simulé, par défaut) | Aucun | Rien | Fixtures de tâches dans `.agents/eval/<id>/` avec des `_rollouts/` enregistrés ; au moins 5 tâches notables pour une décision |
| Mesurer l’utilité d’une compétence | `oma skill eval --skill <id> --live [--record]` | **Direct** : un bras de référence et un bras de traitement par tâche (répétés avec `--trials`), plus des appels au juge | `_rollouts/` uniquement avec `--record` | Fixtures de tâches |

Pour les résultats « no coverage » ou « insufficient », consultez [Dépannage](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Contrôle les compétences installées à la recherche de descriptions qui se chevauchent, de généralités qui capturent tout et de dégradation du routage liée à la taille de la bibliothèque.

```text
oma skill audit [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--json` | Affiche du JSON pour la CI/CD |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Contrôles effectués :**
- **Similarité par paire des descriptions** : similarité cosinus TF-IDF entre chaque paire de compétences installées. Avertit à ≥ 60 %, échoue à ≥ 75 %.
- **Détection des généralités attrape-tout** : signale toute compétence dont la similarité moyenne avec les autres est une valeur aberrante positive (≥ moyenne + 1,5 × écart-type), ce qui indique une description trop générique susceptible de détourner le routage.
- **Dégradation liée à la taille de la bibliothèque** : avertit lorsque plus de 60 compétences sont installées (la précision du routage diminue logarithmiquement à mesure que la bibliothèque grandit).
- **Contrôle du périmètre** : avertit lorsqu’une compétence s’étend en bundle — plus de 20 documents de référence (fichiers `.md` autres que `SKILL.md`, arbres vendus exclus) ou un corps de `SKILL.md` de plus de 25 000 caractères. Les compétences ciblées sont plus efficaces que les bundles (SkillsBench, arXiv:2602.12670) ; la correction consiste à scinder, pas à supprimer.

**Codes de sortie :** `0` si tous les résultats sont dans la zone d’avertissement ou s’il n’y en a aucun ; `1` si au moins une paire est dans la zone d’échec.

**Exemples :**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Détecte les défauts d’écriture propres à une compétence : des défauts de qualité dans un unique `SKILL.md`, contrairement à `skill audit` qui contrôle les relations *entre* compétences. La vérification s’appuie sur la taxonomie des défauts de compétence d’arXiv:2607.01456 (plus de 99 % des fichiers SKILL.md observés dans la nature présentent au moins un défaut).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--skill <id>` | Vérifie une seule compétence |
| `--json` | Affiche du JSON pour la CI/CD |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Défauts :**

| Défaut | Gravité | Signification |
|:------|:---------|:--------|
| `missing-name` | fail | Nom `name` absent ou vide dans le frontmatter |
| `missing-description` | fail | Description `description` absente ou vide dans le frontmatter — le routage en dépend |
| `weak-description` | warn | Description de moins de 40 caractères — trop mince pour router |
| `body-too-long` | warn | Corps de SKILL.md de plus de 500 lignes — déplacer le détail dans `resources/` avec divulgation progressive |
| `template-placeholder` | warn | Texte `{Placeholder}` résiduel hors des spans de code |
| `broken-reference` | fail | Référence vers un fichier `resources/`, `config/`, `scripts/` ou `assets/` inexistant |
| `verbose-description` | warn | Description de plus de 350 caractères — y garder les déclencheurs et exclusions de routage, et déplacer les détails opérationnels dans les références |
| `malformed-frontmatter` | fail | SKILL.md ne commence pas par un mapping de frontmatter YAML valide |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | La compétence sélectionnée avec `--skill` n’est pas un répertoire, n’a pas de SKILL.md ou ne peut pas être lue |

**Codes de sortie :** `0` en l’absence de défaut de gravité fail ; `1` si au moins un défaut fail est présent.

**Exemples :**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Mesure l’utilité d’une compétence : son chargement améliore-t-il réellement les résultats de tâches conservées ? C’est le pendant *utilité* de `skill audit` (qui mesure le chevauchement des limites de description). Là où `audit` demande « deux compétences sont-elles redondantes ? », `eval` demande « cette compétence aide-t-elle ? ».

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Options :**

| Option | Description |
|:-----|:-----------|
| `--skill <id>` | Compétence ou workflow à évaluer (nom simple, sans séparateurs de chemin). Par défaut : `_all`. |
| `--mock` | Rejoue les exécutions enregistrées depuis `_rollouts/` (par défaut ; déterministe, sans délégation LLM). Sûr pour la CI. |
| `--live` | Délégation d’agent en direct — lance deux bras (référence et traitement) par tâche via la délégation interne. Affiche un aperçu du coût et demande confirmation sans `--yes`. |
| `--against <path>` | Exécute aussi un autre `SKILL.md`, ou un dossier qui en contient un, et compare les textes. Exige `--live` et `--skill`. |
| `--record` | Écrit les exécutions directes capturées (y compris les verdicts du juge) dans `_rollouts/` pour un futur rejeu `--mock`. Pertinent uniquement avec `--live`. |
| `--yes` | Ignore la confirmation de l’aperçu du coût. Pertinent uniquement avec `--live`. |
| `--task-dir <path>` | Remplace le répertoire des fixtures de tâches (il doit se trouver dans la racine du workspace). Par défaut : `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Plafonne le nombre de tâches évaluées (dans l’ordre de tri déterministe). |
| `--trials <n>` | Répète chaque bras n fois en ordre alterné (1–10 ; uniquement avec `--live`). |
| `--neg-transfer` | Échantillonne aussi des tâches voisines du même domaine pour détecter un transfert négatif (désactivé par défaut). |
| `--routing` | Mesure l’activation : quelle compétence installée le modèle chargerait pour chaque tâche (`--live` mesure ; le mode simulé rejoue l’enregistrement). |
| `--require-coverage` | Sort avec un code non nul lorsque moins de 5 tâches sont trouvées (évite un succès silencieux en CI). |
| `--json` | Affiche du JSON pour la CI/CD |
| `--output <format>` | Format de sortie (`text` ou `json`) |

**Fonctionnement :**

Pour chaque fixture de tâche dans `.agents/eval/<skill>/` :
1. **Bras de référence** — le prompt de tâche est délégué sans charger la compétence.
2. **Bras de traitement** — `SKILL.md` est ajouté au début du prompt, puis celui-ci est délégué. Les fichiers de la compétence se trouvent dans un dossier que l’invite nomme.
3. Chaque bras est noté par son vérificateur (juge par défaut ; assert ou regex pour les activations déterministes ; command pour les tâches qui modifient un projet).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Décisions :**

| Décision | Condition |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` avec au moins 2 essais et un intervalle à 95 % au-dessus de zéro |
| `warn` | `utilityLift > 0%`, mais pas assez pour un `pass` |
| `fail` | `utilityLift ≤ 0%` (code de sortie 1) |
| `insufficient` | Moins de 5 tâches notables (code de sortie 1 uniquement avec `--require-coverage`) |

**Mode recommandé :** utilisez `--live` avec les vérificateurs juge pour mesurer l’utilité réelle d’une compétence. Utilisez `--mock` pour rejouer hors ligne des verdicts de juge enregistrés ou pour exécuter des contrôles de contrat déterministes `assert`/`regex`.

**Sélection du mode :** seuls les indicateurs choisissent le mode. Une exécution n’est directe que si `--live` est passé ; le rejeu simulé est la valeur par défaut. Aucune variable d’environnement ne remplace ce comportement ; n’utilisez donc pas `--live` dans les commandes de CI.

**Codes de sortie :** `0` pour pass ou warn ; `1` pour fail ou insufficient avec `--require-coverage`.

**Exemples :**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

Voir le [guide d’évaluation de l’utilité des compétences](../guide/skill-eval.md) pour le format des fixtures `.agents/eval/` et les types de vérificateurs.

---

### help

Affiche les informations d’aide.

```text
oma help
```

Affiche le texte d’aide complet avec toutes les commandes disponibles.

### version

Affiche le numéro de version.

```text
oma version
```

Affiche la version CLI actuelle et quitte.

---

## Dépannage {#troubleshooting}

| Symptôme | Cause | Correction |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Un alias court (`viz`, `s`, `img`), une forme avec deux-points (`agent:spawn`, `memory:init`) ou un pluriel `skills audit` / `lint` / `eval` | Utilisez le chemin canonique indiqué dans [Alias et formes supprimées](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Une sous-commande renommée, comme `vault rm`, `search api <url>` ou `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (également `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | L’option a été renommée | Utilisez la forme affichée par le message : `--project-root`, `--session-id`, `--timeout`, `--expires-after` ou `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Une option de durée comme `--expires-after` ou `--max-age` a reçu un nombre nu | Ajoutez une unité, par exemple `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | La valeur `--every` ne correspond pas à un pas cron exact | Prévisualisez avec `--dry-run`, puis ajoutez `--accept-rounded` ou utilisez `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` a été lancé sans contrat | Ajoutez `--gate`, `--budget-minutes`, `--end` ou `--description` |

Pour les problèmes d’installation, de fournisseurs, de hooks et de planification, consultez le [guide de dépannage](../guide/troubleshooting.md).

---

## Variables d’environnement {#environment-variables}

| Variable | Description | Utilisée par |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Définie à `json` pour faire du JSON la sortie par défaut ; une option `--output text` explicite reste prioritaire | Commandes qui utilisent les options partagées `--json` / `--output` |
| `MEMORIES_DIR` | Remplace le chemin du répertoire de mémoires | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Réduit le budget de 25 secondes de la porte d’arrêt définie par `oma goal set --gate` | Hook Stop du mode persistant |

`oma skill eval` n’a aucune surcharge d’environnement pour son mode ; seul `--live` rend une exécution directe.

---

## Alias et formes supprimées {#aliases}

`oma` est le seul alias : c’est le nom court du binaire `oh-my-agent`, et les deux sont installés avec le package.

Les anciennes formes sont refusées avec `Unknown command`, `Unexpected argument` ou `Removed option`. Utilisez la forme canonique :

| Ancienne forme | Utiliser |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Formes avec deux-points comme `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Aucun remplacement : la lecture de l'historique de Gemini CLI a été supprimée ; Antigravity a la sienne (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Indiquez l'URL directement dans le client MCP |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) ou `--max-age <duration>` (`memory gc`) |

Ce que des versions antérieures ont écrit dans les planificateurs, les fichiers MCP et les hooks Git continue de fonctionner : `schedule:run`, `bridge`, `serena check`, `serena reap` et `serena daemon:gc` sont toujours résolus.
