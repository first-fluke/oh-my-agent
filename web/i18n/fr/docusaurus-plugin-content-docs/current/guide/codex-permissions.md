---
title: "Guide : permissions de Codex"
sidebar_label: Permissions de Codex
description: Pourquoi les agents ne peuvent pas enregistrer leurs rapports dans une session Codex que vous démarrez vous-même, le réglage qui le permet et ce que ce réglage change d’autre.
---

# Guide : permissions de Codex

Un agent écrit son rapport dans `.agents/results`, et ses notes et verrous dans `.agents/state`. Codex garde `.agents` en lecture seule. Dans une session Codex que vous démarrez vous-même, seul un réglage de votre propre configuration Codex ouvre ces deux dossiers. oh-my-agent n’écrit pas ce réglage, car il donne plus de droits à Codex dans tous les projets.

Les agents que démarre oh-my-agent, par exemple avec `oma agent spawn`, n’ont besoin d’aucun réglage : oh-my-agent ouvre les deux dossiers pour chacun d’eux.

---

## Ce que Codex protège

Dans un projet auquel vous faites confiance, les agents peuvent modifier le projet et les dossiers temporaires, et leurs commandes n’ont pas de réseau. `.agents`, `.codex`, `.git` et `.aws` restent en lecture seule, avec tout leur contenu. La documentation de Codex le décrit sous [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Sans le réglage, voici ce qui se passe quand un agent enregistre son rapport :

| Session Codex | Résultat |
|:--------------|:---------|
| Interactive | Codex vous demande votre accord avant que l’agent modifie un fichier à cet endroit. Une commande shell qui y écrit est refusée |
| Sans questions : `codex exec` ou `approval_policy = "never"` | L’écriture échoue, et le rapport se trouve seulement dans la réponse de l’agent |

---

## Le réglage

Ajoutez ces lignes à `~/.codex/config.toml`, ou à `$CODEX_HOME/config.toml` si vous définissez `CODEX_HOME`. `default_permissions` doit se trouver au-dessus de la première `[table]` du fichier.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

Dès la session suivante, les agents écrivent dans les deux dossiers sans question. Le reste de `.agents` reste en lecture seule, tout comme `.codex`, `.git` et `.aws`. Les commandes n’ont toujours pas de réseau.

Ces lignes forment un [profil de permissions](https://learn.chatgpt.com/docs/permissions). Codex présente les profils comme une fonction bêta : ils peuvent changer.

---

## Ce que le réglage change d’autre

Le réglage vaut dans tous les projets, pas seulement dans ceux qui utilisent oh-my-agent :

- **Les projets pour lesquels vous n’avez rien décidé.** Sans le réglage, Codex garde un tel projet en lecture seule. Avec lui, les agents peuvent modifier tout le projet et les dossiers temporaires, sauf les dossiers protégés. Le Codex interactif demande d’abord si vous faites confiance au dossier. `codex exec` ne demande rien.
- **Les projets marqués `trust_level = "untrusted"`.** Codex demande toujours votre accord avant chaque commande. Une commande que vous autorisez peut alors écrire aussi dans les deux dossiers.
- **Vos anciens réglages de sandbox.** Codex utilise soit un profil, soit les anciens réglages, jamais les deux. Supprimez `sandbox_mode` et `[sandbox_workspace_write]` de votre fichier, et reportez dans le profil vos propres dossiers et l’accès au réseau :

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Quand le réglage n’agit pas

- **Le projet choisit l’ancienne sandbox.** `sandbox_mode` dans le `.codex/config.toml` d’un projet de confiance désactive le profil, tout comme `--sandbox` sur la ligne de commande.
- **Un dossier manque sous Linux.** Codex n’y ouvre un dossier que s’il existe avant le démarrage d’une commande. `oma install`, `oma update` et `oma link` créent les deux dossiers dans un projet. Git les ignore : lancez donc `oma link` après un nouveau clone. Si vous n’avez qu’une installation globale, créez-les vous-même : `mkdir -p .agents/results .agents/state`.

`oma doctor` affiche une remarque tant qu’un projet utilise Codex et que les deux dossiers ne sont pas ouverts. La remarque ne change pas le résultat de la commande.

## Voir aussi

- [Confiance des hooks Codex](./codex-hook-trust.md) : l’autre approbation que Codex attend de vous
- [Résultats et reprise](./agent-results-and-resume.md) : ce que les agents enregistrent dans les deux dossiers
