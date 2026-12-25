---
title: "Guide : sémantique de oma-config.yaml"
sidebar_label: Chargement de la configuration
description: Comment OMA charge les réglages YAML globaux et ceux du projet et applique les réglages locaux.
---

## Vue d'ensemble

OMA lit les valeurs par défaut globales depuis `$OMA_HOME/.agents/` (par défaut `~/.oma/.agents/`),
puis superpose le répertoire `.agents/` de projet le plus proche trouvé au-dessus du répertoire de travail.
Chaque portée peut comporter ces couches :

- **Partagée**: `oma-config.yaml`.
- **Locale**: `oma-config.local.yaml`.

Les paramètres partagés et locaux du projet remplacent les paramètres globaux. Des racines
de projet ancêtres différentes ne sont jamais fusionnées ; un `.agents/` le plus proche vide reste une frontière
de projet. Les valeurs par défaut globales ne changent pas l'identité du projet. Consultez la
[référence de configuration](/docs/guide/configuration-reference) pour connaître les clés et valeurs par défaut prises en charge.

## Flux de résolution

OMA exécute les mêmes étapes pour la portée globale et pour la portée de projet la plus proche, puis fusionne les deux résultats :

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Lorsqu'aucun `.agents/` de projet n'est trouvé, ou que la remontée atteint le répertoire `.agents/` global lui-même, seul le résultat global est utilisé.

## Table de précédence {#precedence-table}

Les lignes suivantes l'emportent. Les maps simples sont fusionnées récursivement ; les tableaux, scalaires et `null` remplacent la valeur précédente.

| Ordre | Couche | Règle |
|:-----:|-------|------|
| 1 | `oma-config.yaml` global| OMA lit la configuration partagée dans `.agents/oma-config.yaml`. |
| 2 | `oma-config.local.yaml` global| Un fichier local invalide interrompt le chargement de la configuration. |
| 3 | `oma-config.yaml` du projet | `.agents/` de projet le plus proche, au niveau du répertoire de travail ou au-dessus. |
| 4 | `oma-config.local.yaml` du projet| Un fichier local invalide interrompt le chargement de la configuration. |
| 5 | `OMA_MODEL_PRESET` | Une valeur non vide remplace `model_preset` pour ce processus. Une valeur vide est une erreur. |

:::tip[Quel fichier modifier ?]
OMA lit la configuration partagée dans `.agents/oma-config.yaml`. Dans chaque périmètre, `oma-config.local.yaml` prime sur `oma-config.yaml`. `oma doctor --profile` liste les fichiers chargés sous **Configuration sources**.
:::

Pour une surcharge propre au projet, placez uniquement les feuilles modifiées dans le fichier local. Par exemple, un choix de modèle local peut rester en dehors du fichier partagé :

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Exécutez la commande depuis le projet afin que le répertoire `.agents/` le plus proche soit sélectionné. Un fichier local mal formé provoque une erreur explicite ; corrigez-le ou supprimez-le avant de réessayer.

## Vérifier votre configuration

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Exécutez `oma update` pour migrer une ancienne configuration CUE. OMA sauvegarde les fichiers d’origine et convertit les réglages modifiés si `cue` est disponible. Si la conversion échoue, OMA conserve le fichier d’origine. Reportez ses réglages dans le fichier YAML partagé ou local correspondant.

| Symptôme ou message | Cause | Correction |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | La variable est exportée mais vide | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Faute de frappe, ou nom défini sous la clé supprimée `custom_presets` | Utilisez un preset cité dans le message d'erreur |
| `Legacy preset name "..." is no longer valid` | Une clé antérieure au renommage, comme `claude-only` | Renommez-la comme l'indique le message, ou exécutez `oma update` |
| `[model-registry] User inline model "..." failed validation` | Une entrée `models:` incomplète ou invalide | Consultez [Intégrer des slugs de modèle](/docs/guide/per-agent-models#inlining-model-slugs) |

## Valeurs par défaut

| Clé | Valeur par défaut | Quand elle s'applique |
|-----|-------------------|-----------------------|
| `auto_update_cli` | `true` | Les deux fichiers sont absents ou la clé manque |
| `serena.mode` | `bridge` | Les deux fichiers sont absents ou la clé manque |
| `serena.auto_update` | `true` | Les deux fichiers sont absents ou la clé manque |
| `telemetry` | `false` | Les deux fichiers sont absents ou la clé manque |
| `vendor_auto_update` | non défini | Les deux fichiers sont absents ou la clé manque ; les réglages de mise à jour des fournisseurs restent alors intacts |
| `language` | `en` | Les deux fichiers sont absents ou la clé manque |
| `model_preset` | Requis | Le modèle de projet fourni utilise `auto` ; le schéma exige une valeur non vide. |
| `translation_voice` | `balanced` | Les deux fichiers sont absents ou la clé manque |
| `timezone` | Fuseau système | Les deux fichiers sont absents ou la clé manque |

## Justification de l'ordre de lecture

Modifiez `~/.oma/.agents/oma-config.yaml` (avec `OMA_HOME` défini : `<OMA_HOME>/.agents/oma-config.yaml`)
pour les valeurs par défaut à l'échelle de l'utilisateur. Les fichiers partagés et locaux du projet remplacent ces valeurs par défaut
sans hériter de projets ancêtres sans rapport. Une sélection `none` dans un projet
pour la mémoire sémantique remplace la sélection globale d'AgentMemory.

## Notes {#notes}

- `language` dans `oma-config.yaml` contrôle la langue des réponses des agents. L'installation conserve une valeur enregistrée, en mode interactif comme non interactif. Les nouvelles installations lisent `LC_ALL`, `LC_MESSAGES`, puis `LANG`, et reviennent à la locale de l'environnement d'exécution si aucune n'est définie. Les suffixes de région, d'écriture et d'encodage sont ramenés à une langue de base prise en charge ; les locales non prises en charge, `C` et `POSIX` utilisent `en`. Il n'y a pas d'invite de langue. Les messages d'avertissement d'installation et de mise à jour utilisent la locale système (`$LANG`).
- `auto_update_cli` consulte les surcharges du projet avant les valeurs par défaut globales et vaut « activé » par défaut lorsqu'aucune des deux portées ne le définit.
- `telemetry` (valeur par défaut `false`) correspond au mécanisme de désactivation propre à chaque fournisseur, écrit par `oma install` / `oma update` / `oma link` : Claude `DISABLE_TELEMETRY` + `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen `privacy.usageStatisticsEnabled`, Codex `analytics.enabled` + `feedback.enabled`, Grok `[features] telemetry` et Antigravity (agy) `enableTelemetry` dans `~/.gemini/antigravity-cli/settings.json`. Définir `telemetry: true` réactive la télémétrie en supprimant la désactivation d'oma pour le fournisseur concerné.
- `vendor_auto_update` n'est pas défini par défaut, et oma laisse alors intacts les réglages de mise à jour de chaque fournisseur. `false` écrit, lors de `oma install` / `oma update` / `oma link`, la désactivation propre à chaque fournisseur : Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` et Qwen `general.enableAutoUpdate` dans la configuration du projet ; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` et Copilot `autoUpdate` dans la configuration utilisateur de chaque CLI, une fois que ce CLI a créé son répertoire de configuration. `true` retire les désactivations écrites par oma. Antigravity, Cursor, pi, Command Code, ZCode et Hermes n'ont pas de désactivation dans un fichier de configuration et ne sont pas modifiés.
- `diagram` est retirée et ignorée : `archify` et `stack-diagram` sont désormais résolus directement comme compétences d’agent amont, sans commande CLI dédiée ni section de configuration. Consultez [Moteur de diagrammes](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` limite la fréquence des contrôles de dernière version pour la toolchain HyperFrames de chaque exécution (`oma video compose`, `oma update`) ; les compétences heygen-com/hyperframes sont des installations de la CLI skills.
- `market` (`path|python|save_dir`) configure le moteur `last30days` installé derrière `oma market` ; `managed|channel|check_interval_min` sont obsolètes et ignorés. Consultez [Étude de marché](/docs/guide/market-research).
- Le schéma de runtime typé couvre `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` et les sections sparse de compétences. Les modèles fournis contiennent aussi des blocs appartenant à leurs consommateurs, comme `scm`, `memory`, `serena_reaper` et `mcp` ; leurs consommateurs sont propriétaires de leurs clés imbriquées. Ne déduisez pas une clé à partir de cette liste : utilisez la [référence de configuration](/docs/guide/configuration-reference) et le guide de la fonctionnalité pour ce bloc.
- Modifier directement `oma-config.yaml` est sûr. `oma install` et `oma update` remplacent les champs au niveau des expressions régulières et préservent les clés modifiées par l'utilisateur qu'ils ne gèrent pas (par exemple les surcharges `agents:` personnalisées et `session.quota_cap`).
- `oma update` ajoute en plus les clés de premier niveau définies par le modèle fourni mais absentes de votre fichier (avec les valeurs par défaut du modèle), sous un marqueur `# Added by oma update`. Les clés déjà présentes ne sont jamais modifiées : le contenu existant reste identique octet par octet. Les clés supprimées volontairement réapparaîtront avec la valeur par défaut du modèle ; définissez explicitement la valeur au lieu de supprimer la clé pour refuser cette réapparition.
