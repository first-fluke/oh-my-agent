---
title: "Guide : Étude de marché (moteur last30days)"
sidebar_label: Étude de marché
description: Comment la compétence oma-market d’oh-my-agent mène une recherche de signaux communautaires sur le moteur amont mvanhorn/last30days, installé comme compétence via le CLI skills — section de configuration market, oma market resolve / update / run, porte detect-trap, correspondance intention-cadre et modes d’échec.
---

# Étude de marché

`oma-market` répond à « que disent vraiment les gens de X au cours des N derniers jours » : points de douleur, tendances, sentiment envers les concurrents, découverte. Il s’appuie sur des sources communautaires avec de vrais chiffres d’engagement : Reddit (upvotes et commentaires principaux), X, transcriptions YouTube, TikTok, Instagram, Hacker News, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, le web, et d’autres.

La recherche elle-même s’exécute sur le moteur amont [**last30days**](https://github.com/mvanhorn/last30days-skill) (MIT, Python 3.12+). oh-my-agent ne le fork pas : le moteur est installé comme compétence d’agent via le [CLI skills](https://github.com/vercel-labs/skills), et oh-my-agent contrôle chaque exécution puis ajoute une couche de cadres stratégiques. La cadence des versions, le nombre d’étoiles et la couverture des fournisseurs appartiennent au projet amont et peuvent changer.

---

## Démarrage rapide

Formulez votre demande à l’agent en langage courant. Des expressions comme « étude de marché », « points de douleur », « analyse concurrentielle », « voix du client » ou « détection de tendances » activent la compétence `oma-market` :

```text
Trouve les principaux points de douleur signalés par les développeurs à propos des conteneurs distants de VS Code au cours des 30 derniers jours.
Compare le sentiment de la communauté entre Cursor et Windsurf sur les 90 derniers jours, frameworks swot,5f.
```

| Orienter avec | Effet |
|---|---|
| « A vs B », ou `--vs B` | Intention concurrent : flux de comparaison amont + SWOT + 5F de Porter |
| `--days 7`, `30`, `90` ou `180` | Fenêtre de recherche |
| `--intent pain`, `trend`, `competitor` ou `discovery` | Remplace la classification automatique de l’intention |
| `--frameworks none`, ou une liste comme `swot,5f,pestel` | Désactive les sections de cadres, ou les sélectionne |

Le résultat est un seul brief dans `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`. Sa première ligne est le badge du moteur (`🌐 last30days · <topic> · <window> · v<version>`), suivi du résumé rédigé par le moteur avec ses liens dans le texte, des sections de cadres et du pied de page du moteur qui liste les sources ignorées.

| Fonctionne sans clés | Nécessite l’assistant de configuration amont (clés ou cookies) |
|---|---|
| Reddit, Hacker News, GitHub, Polymarket, web ; arXiv, Techmeme et Digg une fois leurs CLI auxiliaires installées (l’assistant de configuration s’en charge) | X, transcriptions YouTube, TikTok, Instagram et autres sources à clé ; les sources ignorées sont listées dans le pied de page |

---

## Installer le moteur (Python 3.12+ requis) {#always-the-latest-engine--nothing-to-install}

```bash
oma market update   # asks, then installs the version that OMA has reviewed, or moves an installed one to it
```

```bash
# Illustrative output; the version, install path, and Python version vary.
oma market resolve
# engine:   last30days
# reason:   last30days 3.21.1 via home:~/.agents/skills
# root:     ~/.agents/skills/last30days
# skill:    ~/.agents/skills/last30days/SKILL.md
# version:  3.21.1
# python:   python3.14 (3.14.7, PATH)
# save_dir: <workspace>/.agents/results/market/raw
```

- `resolve` lit uniquement les répertoires de compétences installés et ne touche jamais au réseau. Lorsque rien n’est installé, le statut n’est pas ok et `oma market update` est indiqué.
- `oma market update` demande confirmation avant d’installer, car le moteur est le programme d’un autre auteur. Sous un agent, et avec `--json`, personne ne peut répondre : la commande n’installe rien et le dit. L’agent vous pose alors la question, puis exécute `oma market update --yes`.
- `oma update` ne touche pas au moteur. Lancez ensuite `oma market update` : une nouvelle version d’OMA peut apporter [une version relue plus récente](../core-concepts/skills.md#skills-from-other-repositories).
- Python : `LAST30DAYS_PYTHON` → `market.python` → `python3.14`, `python3.13`, `python3.12`, `python3`, `python` dans le PATH (doit être ≥ 3.12) → `uv python find '>=3.12'`. Si rien n’est trouvé, `resolve` n’est pas ok et affiche l’indication d’installation ; la compétence s’arrête au lieu de dégrader vers une recherche limitée au web.
- La configuration du moteur et les clés API résident dans `~/.config/last30days/` (écrites par l’assistant de configuration amont avec votre accord) ; elles survivent aux mises à jour du moteur.

Ordre de résolution (le premier résultat l’emporte) : `market.path` → `LAST30DAYS_HOME` → répertoires de compétences installés (`.agents|.claude|.codex|.cursor|.qwen|.kiro|.gemini|.copilot/skills/last30days` dans le projet, puis sous `~`, puis `~/.config/agents/skills/last30days` et le cache du plugin Claude Code). Une installation via plugin Claude Code se met à jour avec `/plugin`, et non avec `oma market update`.

```bash
oma market run -- --help     # the engine's own flags (without `--`, oma prints its own help)
```

Les versions précédentes conservaient leur propre copie sous `~/.cache/oma-market/`. Elle n’est plus lue ; vous pouvez la supprimer.

---

## Configuration

```yaml
market:
  path: null                      # explicit engine dir (pin)
  python: null                    # interpreter override
  save_dir: .agents/results/market/raw
```

`managed`, `channel` et `check_interval_min` sont obsolètes : ils restent validés mais sont ignorés, et `resolve` affiche un avertissement tant qu’ils sont définis.

---

## Fonctionnement d’une exécution

```mermaid
flowchart TD
  trap["oma market detect-trap"] -->|"exit 2: refused"| reframe["Show the reframe; engine not run"]
  trap -->|ok| resolve["oma market resolve --json"]
  resolve -->|"ok: false"| stopNode["Stop with the update or Python hint"]
  resolve -->|"ok: true"| contract["Read the engine SKILL.md"]
  contract --> run["oma market run (same args as upstream)"]
  run --> synth["Synthesize per OUTPUT CONTRACT + frameworks"]
  synth --> check["Write the brief, then self-check the written file"]
```

1. `oma market detect-trap "<topic>"` — refuse les sujets pièges par mots-clés et de shopping démographique (sortie 2) avec une suggestion de reformulation. Un sujet vide ou de plus de 200 caractères termine avec le code de sortie 4.
2. `oma market resolve --json` — moteur + Python ; s’arrête avec `ok: false`.
3. L’agent lit de haut en bas le `SKILL.md` du moteur résolu et le suit : assistant de configuration de première exécution, résolution préalable des handles / subreddits / hashtags de recherche (lorsque WebSearch est disponible), planification des requêtes et porte de précondition.
4. `oma market run "<topic>" <flags> --emit=compact` — arguments identiques à l’appel amont `python3 scripts/last30days.py` ; `--save-dir` est ajouté depuis `market.save_dir`.
5. La synthèse suit le OUTPUT CONTRACT amont (badge en première ligne, gabarit en prose du moteur, ses LAWs numérotées), puis oma ajoute des sections de cadres, placées entre le corps du moteur et le pied de page du moteur, qui ne citent que les groupes du moteur :

| Intention | Mise en forme moteur | Cadres |
|---|---|---|
| douleur | sujet formulé comme plainte, `--days 30`, `--deep` lorsque les résultats sont maigres | SWOT |
| tendance | `--days 7/30/90/180` ; « qu’est-ce qui est tendance ? » passe par la découverte | SWOT |
| concurrent | `"A vs B"` → flux de comparaison amont | SWOT + 5F de Porter |
| découverte | `--discover`, puis suivis `--drill` | SWOT + PESTEL |

6. Écrire `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`, puis exécuter l’auto-vérification sur le fichier écrit ; corriger et revérifier avant de livrer le brief.

---

## Modes d’échec

| Situation | Résultat |
|---|---|
| Sujet refusé par detect-trap | Reformulation affichée ; le moteur ne s’exécute pas. `--force` uniquement après reconfirmation explicite de l’utilisateur |
| Moteur non installé | `ok: false` ; l’agent vous pose la question, puis exécute `oma market update --yes` (l’installe avec le CLI skills) |
| Aucun Python 3.12+ | `ok: false` avec indication d’installation (brew / apt / `uv python install 3.12`), ou définissez `LAST30DAYS_PYTHON` / `market.python` ; aucun substitut limité à la recherche web |
| `oma market update` échoue | L’erreur du CLI skills est affichée ; une installation existante continue de fonctionner |
| Sources sans clés | Ignorées dans le moteur et listées dans le pied de page ; activez-les via l’assistant de configuration amont |

---

## Étapes suivantes

- [Workflows de contenu et de recherche](./content-and-research.md) — choisir la bonne capacité pour les autres tâches de recherche et de documents
- [Compétences d’autres dépôts](../core-concepts/skills.md#skills-from-other-repositories) — quelle version d’une compétence externe vous obtenez
- [Sémantique de oma-config.yaml](./oma-config-semantics.md) — comment la section `market:` est fusionnée
- [Commandes CLI : market](../cli-interfaces/commands.md#market) — liste complète des options
- Amont : [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill)
