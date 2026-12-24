---
title: Benchmarks
sidebar_label: Benchmarks
description: Cinq harnais Claude Code ont construit le même MVP de plateforme d'apprentissage 3D pour enfants à partir d'un prompt identique. L'essai montre comment ils travaillent et ce qu'ils coûtent, pas lequel est le meilleur.
---

# Benchmarks

Cinq harnais Claude Code ont construit le même MVP de plateforme créative d'apprentissage 3D pour enfants à partir d'un prompt brut identique. Une grille à 5 axes note les résultats (fonctionnel, spec, visuel, ingénierie et efficacité).

**C'est un essai, pas un classement.** Le tableau contient un build par harnais, et un nouveau build peut changer chaque score. On n'a pas encore mesuré si oh-my-agent donne de meilleurs résultats que Claude Code seul.

> Conditions d'exécution : `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth via le CLI `claude` connecté de l'utilisateur (sans `ANTHROPIC_API_KEY`).

---

## Harnais comparés {#harnesses-compared}

| Harnais | Mécanisme |
|---|---|
| `vanilla` | Claude Code utilisé seul, sans plugin ni compétence (référence) |
| `oma` | `oh-my-agent` initialisé depuis la source (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` via `--plugin-dir` |
| `ecc` | `everything-claude-code` installé dans `~/.claude/` |
| `superpowers` | `superpowers` via `--plugin-dir` |

---

## Scores {#scores}

| Harnais | **Total** | Func/35 | Spec/15 | Visuel/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Économie d'exécution {#run-economics}

| Harnais | Tours | Durée | Coût | Fichiers (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |

---

## Comparaison des landing pages {#landing-page-comparison}

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Les comparaisons complètes, écran par écran (world builder, panneau IA, galerie, état save→reload), sont disponibles dans le [rapport de benchmark GitHub](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).

---

## Comment les axes sont calculés {#how-the-axes-are-computed}

| Axe | Poids | Signaux clés | Outillage |
|---|---|---|---|
| **Fonctionnel** | 35 | code de sortie du build, démarrage du serveur de développement (HTTP 200 ≤45s), 5 vérifications de parcours utilisateur, lint, ts-clean | `pm install/build/lint`, curl, MCP chrome-devtools, `tsc --noEmit` |
| **Spec** | 15 | 13 livrables explicites du prompt, bonus pour une vraie API | juge LLM avec extracteur JSON équilibré sur les accolades |
| **Visuel** | 20 | anti-patterns, UX adaptée aux enfants, cohérence du design system, accessibilité | juge LLM sur les captures d'écran |
| **Ingénierie** | 20 | ampleur du code, TS strict, taille maximale des fichiers et profondeur des dossiers, marqueurs de stub différé, absence de clés codées en dur | analyse statique (jq + grep + find) |
| **Efficacité** | 10 | nombre de tours, durée d'horloge, coût par fichier | JSON de résultat de `claude -p` |

Les juges spec et visuel s'exécutent 3 fois par harnais via `judge-multi.sh` et les scores de chaque élément sont moyennés sur les tours. L'implémentation se trouve dans [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).

---

## Réserves {#caveats}

1. **Surcharge du prompt de superpowers** : elle était nécessaire pour que le harnais fonctionne en mode non interactif (sa compétence de brainstorming `<HARD-GATE>` bloque les exécutions en une seule passe). Le résultat indique donc ce que superpowers peut faire une fois cette barrière contournée, et non une comparaison parfaitement équivalente.
2. **Moyenne de plusieurs juges pour spec et visuel, parcours évalué une seule fois** : l'évaluation du parcours nécessite un serveur de développement actif et reste donc unique. Considérez comme du bruit les écarts de parcours inférieurs à environ 2 points. L'échantillon est d'un build par harnais et, pour oma, c'est le dernier de 4 : ils ont obtenu 88.0, 75.5, 77.1 et 80.0 points et coûté $6.57, $8.19, $6.24 et $4.04. Les compétences d'oma ont été modifiées entre ces builds, et un dégradé a été retiré à la main du titre principal avant la dernière notation (80.6).
3. **Normalisation du coût** : l'axe d'efficacité utilise le coût par fichier ; le coût absolu ($1.28–$4.04 dans le tableau) n'entre pas dans le score.
4. **Les points de lint d'oma ont été donnés sans contrôle** : son build contient un script `next lint` sans configuration, le lint n'a donc jamais tourné, et la notation accorde dans ce cas les 5 points. vanilla, ecc et superpowers ont reçu 0 parce que leur lint a tourné et échoué.

---

## Reproduire {#reproduce}

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

Le récit complet de chaque harnais, les scores bruts et les captures d'écran sont conservés dans [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md). Ce fichier est généré par `build-report.sh` à partir des `multiaxis/*.json` de chaque exécution ; il reste donc synchronisé avec les derniers artefacts de scoring.
