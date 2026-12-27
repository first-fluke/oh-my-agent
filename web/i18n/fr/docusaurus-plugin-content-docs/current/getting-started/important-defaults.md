---
title: Valeurs par défaut importantes
description: Les valeurs par défaut d’oh-my-agent qui influencent le routage, la sélection des modèles, les fournisseurs, les mises à jour, la télémétrie, le MCP du navigateur, l’intelligence du code et la récupération des workflows.
---

# Valeurs par défaut importantes

Ces valeurs par défaut s’appliquent à l’environnement d’exécution OMA installé. Charger une seule compétence avec `skills use` fournit des instructions sans configurer les hooks, les fournisseurs ni les services du projet. Commencez par [Choisir une configuration](./choose-setup.md) pour sélectionner ce parcours de tâche ou une installation de l’environnement d’exécution.

Les valeurs par défaut sont choisies pour rendre un premier projet utilisable tout en stabilisant la configuration appartenant à l’utilisateur. Elles sont résolues à l’exécution : une clé omise peut donc se comporter différemment d’une valeur vide explicitement définie. Commencez ici lorsque le harnais fonctionne mais se comporte autrement que prévu.

## Valeurs par défaut qui influencent le premier lancement

| Domaine | Valeur par défaut | Conséquence | Remplacement |
|---|---|---|---|
| Langue des réponses | Langue enregistrée, sinon langue du système ; repli `en` | L’installation détecte la langue sans invite. Les locales régionales sont ramenées à une langue de base prise en charge, par exemple `ko_KR.UTF-8` → `ko` ; les locales non prises en charge utilisent `en`. La langue du prompt de l’utilisateur est prioritaire sur ce réglage. | `language` dans `.agents/oma-config.yaml` |
| Routage des modèles ([preset de modèles](./glossary.md#model-preset)) | `auto` | La configuration native des agents de l’environnement d’exécution courant est utilisée. Les environnements inconnus reviennent à `agents.default.cli` lorsqu’il est défini. | `model_preset`, `agents.default.cli` ou `agents.<id>` |
| Contenu des compétences ([preset de compétences](./glossary.md#skill-preset)) | Sélection interactive ; `all` pour une installation non interactive, sauf si `--preset` est fourni | Un preset sélectionne les compétences. Les fichiers partagés, toutes les définitions de workflows et d’agents, les hooks et la configuration des fournisseurs restent dans l’installation de l’environnement d’exécution ; les autres compétences déjà présentes sont conservées. | `oma install --preset <name>` ; voir [limites des presets](./installation.md#presets) |
| Intelligence du code ([fournisseur de capacité](./glossary.md#capability-provider)) | `oma-code` | L’installation et la mise à jour téléchargent `oma-code` et l’ajoutent à la configuration MCP de chaque hôte. Les symboles, les utilisations et les erreurs couvrent TypeScript, JavaScript, Python et Dart ; les autres langages ont la recherche de texte et les listes de fichiers. | `providers.code_intelligence: gortex` ou `providers.code_intelligence: serena` |
| Garde de recherche de code | `block` | Tant qu’un fournisseur d’intelligence du code est configuré, un hook PreToolUse refuse les outils natifs `Grep`/`Glob` ainsi que la recherche récursive dans le shell (`rg`, `grep -r`, `find -name`), et oriente l’agent vers les outils du fournisseur. Les recherches limitées à des exclusions confirmées ou à des chemins situés hors du projet sont autorisées. Le hook ne mentionne aucun contournement pour le code source du projet. | `providers.code_intelligence_guard: off` |
| Garde des rôles | activé | Dans Claude Code et Codex, un hook PreToolUse refuse les modifications du projet par les rôles qui ne font que relire ou rechercher, et celles de `.agents/` par tous les rôles. Leurs fichiers de résultat sont autorisés. Une modification faite par une commande shell n’est pas vue. | `role_guard.enabled: false` |
| Mémoire sémantique | `agentmemory` | L’installation et la mise à jour réutilisent un endpoint AgentMemory sain, ou installent et démarrent le service local géré. Si l'installation, le démarrage ou le contrôle de santé d'AgentMemory échoue, `oma install` et `oma update` affichent un avertissement et se terminent quand même ; exécutez `oma memory status` et `oma memory setup --start` pour le réparer. Les endpoints personnalisés explicites sont vérifiés sans être remplacés. | `providers.semantic_memory: honcho` ou `none` ; `OMA_NO_AGENTMEMORY=1` ignore la configuration d’AgentMemory. |
| Recherche web | `native` | La recherche utilise le canal web natif de l’environnement, sauf si un fournisseur est sélectionné. | `providers.web` |
| Fournisseur de documentation | `context7` | La recherche documentaire utilise le fournisseur Context7 lorsqu’une compétence le demande. | `providers.docs` |
| Télémétrie | désactivée | OMA écrit des réglages de désinscription des fournisseurs lors de la liaison. | `telemetry: true` |
| Mise à jour automatique du CLI | activée | Le CLI recherche les mises à jour, sauf désactivation. Si les ressources du projet sont plus récentes que le CLI, les hooks le signalent à l'agent et mettent à jour le CLI seul en arrière-plan. | `auto_update_cli: false` |
| Format de date | `ISO` | Les dates utilisent un format de style ISO lorsqu’aucun format n’est défini par le projet. | `date_format: US` ou `EU` |
| Fuseau horaire | fuseau horaire du système | Les heures planifiées et rapportées suivent l’hôte lorsque `timezone` est omis. | `timezone: Australia/Sydney` (ou un autre nom IANA) |
| MCP DevTools du navigateur | non défini | Les entrées de navigateur existantes sont conservées ; une nouvelle installation interactive propose `aside`. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` ou `[]` |

Les noms et valeurs par défaut des fournisseurs proviennent des chargeurs d’exécution et des invites de l’installateur. Le fichier de configuration généré par l’installateur contient des commentaires pour les sections disponibles ; utilisez ces commentaires comme guide du schéma propre à la version.

## Priorité de configuration

OMA charge les valeurs globales par défaut depuis `$OMA_HOME/.agents/` (par défaut `~/.oma/.agents/`), puis superpose la configuration partagée du répertoire `.agents/` de projet le plus proche et son fichier local. Les racines de projets ancêtres différentes ne sont pas fusionnées. `OMA_MODEL_PRESET` remplace `model_preset` après le chargement des fichiers. Une configuration locale invalide interrompt le chargement. Dans chaque périmètre, `oma-config.local.yaml` prime sur `oma-config.yaml`.

Le routage des modèles comporte deux cas particuliers avant l’ordre des presets fixes :

- Avec `model_preset: auto`, la configuration native de l’agent et du modèle de l’environnement courant est utilisée. Les remplacements explicites `agents.<id>` restent prioritaires ; un environnement inconnu peut utiliser `agents.default.cli`.
- Avec `model_preset: free` (ou tout autre fournisseur LLM `providers.<name>`), les créations d’enfants utilisent cette passerelle. `providers.free.default_model` sélectionne le modèle de la passerelle et remplace les modèles épinglés par agent ; lorsqu’il est omis, `FREELLM_MODEL` ou le repli du fournisseur `auto` est utilisé.

Pour un preset fixe, l’ordre effectif est :

1. Remplacement explicite `agents.<id>`.
2. Entrée du preset intégré pour le rôle. Un rôle que le preset ne liste pas suit le runtime, comme avec `auto`.

`agents.default.cli` n’est lu que par `oma agent spawn` : il désigne le fournisseur à lancer lorsque le runtime est inconnu. `custom_presets` et `agents.orchestrator` ne sont plus lus ; `oma doctor` les signale lorsqu’un fichier de configuration les contient encore.

Le preset `free` fournit des valeurs par défaut pour les trois réglages du fournisseur : `base_url` vaut `http://127.0.0.1:31415/v1`, `api_key_env` vaut `FREELLM_API_KEY` (`FREELLMAPI_API_KEY` étant accepté comme alias de compatibilité) et `model` vaut `auto`. Une clé API utilisable dans la variable d’environnement sélectionnée reste requise ; aucun repli de fournisseur n’existe. Définissez ces valeurs dans `oma-config.local.yaml` lorsqu’elles doivent rester propres à la machine, ou utilisez `FREELLM_BASE_URL` et `FREELLM_MODEL` pour des remplacements au niveau du processus.

## Valeurs par défaut aux conséquences surprenantes

Une clé `mcp.devtools_browsers` omise signifie « laisser les entrées de navigateur actuelles inchangées ». Une liste vide explicitement définie supprime les entrées de navigateur lors de la réconciliation. Les processus MCP du navigateur s’exécutent par session d’agent ; activez-les uniquement lorsqu’une tâche pilote un navigateur.

`oma-code` ne laisse rien tourner : une question démarre ce dont elle a besoin et l’arrête avec la réponse ([Benchmarks](./benchmarks.md#code-intelligence-oma-code)). Il remplace Serena. Le premier `oma update` depuis une version avec Serena remplace les entrées MCP écrites par OMA, arrête les serveurs Serena partagés d’OMA dès qu’aucune session ne les utilise et supprime leurs minuteurs. Vos dossiers `.serena/`, l’outil `serena-agent` et un Serena que vous avez configuré vous-même restent en place. La migration 046 remplace une seule fois l’ancienne valeur par défaut par `oma-code`. Pour réutiliser Serena, exécutez `oma install --code-intelligence serena`.

Le réglage de télémétrie par défaut est une désinscription. Définir `telemetry: true` supprime les entrées de désinscription des fournisseurs OMA lors de la prochaine liaison ou mise à jour, ce qui peut réactiver des fonctions de fournisseur dépendant de la télémétrie. Ce réglage contrôle les changements d’intégration des fournisseurs ; il ne modifie pas les fichiers de coût de session qu’OMA écrit pour sa propre comptabilité.

## Chemins de récupération

| Symptôme | Première vérification | Récupération |
|---|---|---|
| Les fichiers du fournisseur sont obsolètes | `oma doctor` et `oma link --dry-run` | Lancez `oma link <vendor>` après avoir modifié `.agents/` ; gardez le SSOT comme source. |
| Un modèle n’est pas accepté | `oma doctor --profile` | Passez à `auto`, utilisez un preset intégré ou définissez un slug de modèle sous `models:`. |
| Les outils `oma-code` manquent ou ne répondent pas | `oma doctor`, section « Capability providers » | Lancez `oma code install`, puis démarrez une nouvelle session. |
| Un [workflow persistant](./glossary.md#persistent-workflow) ne s’arrête pas | `.agents/state/*-state.json` | Dites `workflow done` ; n’examinez le fichier d’état que si le workflow n’a pas nettoyé. |
| La configuration locale empêche le démarrage | Chemin d’erreur de `oma doctor` | Corrigez ou supprimez la superposition locale . |

Poursuivez avec [Installation](./installation.md), [Modèles par agent](../guide/per-agent-models.md) ou [Sémantique de la configuration OMA](../guide/oma-config-semantics.md). Pour les problèmes non listés ici, consultez [Dépannage](../guide/troubleshooting.md).
