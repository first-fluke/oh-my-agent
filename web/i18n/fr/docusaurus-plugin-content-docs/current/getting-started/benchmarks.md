---
title: Benchmarks
sidebar_label: Benchmarks
description: Bonnes réponses, temps et mémoire d'oma-code, Serena et Gortex sur 883 questions de code, et essai de construction d'un MVP avec 5 harnesses Claude Code.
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

---

## Intelligence de code (`oma-code`) {#code-intelligence-oma-code}

Il s'agit d'un test distinct. Le 27 décembre 2026, trois outils ont répondu aux mêmes 883 questions sur neuf dépôts publics en TypeScript ou JavaScript, Python et Dart : `oma-code 0.3.1`, Serena 2.1.0 et Gortex 0.64.14. Aucun outil n'avait déjà reçu l'une de ces questions. Chacun a été interrogé une fois, et sa première réponse compte. Serena a reçu les questions Python dans deux configurations, une fois chacune, et la meilleure compte.

### Bonnes réponses

| | Questions | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 sur 265 |
| **Total** | **883** | **874** | **869** | **677 sur 853** |
| Bonnes réponses, sans les 30 questions que Gortex ne propose pas | | 98.9% | 98.4% | 79.4% |
| Bonnes réponses, pondérées par la fréquence d'appel des agents | | 99.2% | **99.97%** | 91.6% |
| Fausses, ou incomplètes sans l'indiquer | | 9 | **7** | 98 |

`oma-code` est en tête en TypeScript et JavaScript, sur les usages et les définitions, où il a tout juste. Serena a tout juste en Python et en Dart, et il est en tête quand chaque type compte autant que les agents le demandent. Sur l'ensemble des types, les deux sont si proches que l'écart peut tenir au hasard. Sur 100 appels, 89 cherchent du texte, et là les deux ont tout juste. 4 demandent des fichiers par nom et 4 demandent des erreurs, et là seul Serena a tout juste. Les neuf mauvaises réponses d'`oma-code` sont huit listes de fichiers avec quelques fichiers en trop et une erreur que le compilateur du projet ne signale pas. `0.3.2` corrige les listes. `0.3.3` corrige cette erreur, qui venait d'une configuration dans un autre dossier.

### Temps et mémoire

La médiane pour une question à chaud, et entre parenthèses le seuil sous lequel restent 95 questions sur 100.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Recherche de texte | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Fichiers par nom | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Usages d'un symbole | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Définition | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Erreurs d'un fichier | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` lance un nouveau processus pour chaque question, n'a pas d'index et ne garde aucune mémoire entre deux appels. Les deux autres sont des serveurs dotés d'un index. Sur trois autres dépôts, Serena a donné sa première réponse après 5 à 22 s et Gortex après 16 à 47 s sans préparation préalable, contre 0.1 s pour `oma-code 0.3.0`. À la fin, les serveurs occupaient de 0.2 à 2.8 GB de mémoire.

### Entre les mains d'un agent

Ces questions montrent si une réponse est juste, pas si un agent travaille mieux avec elle. Un petit essai le 27 décembre 2026 a examiné ce point : Claude Code avec Sonnet 5.6 a effectué trois tâches dans trois projets publics, deux fois chacune avec la seule recherche de texte, avec `oma-code 0.3.1`, avec Serena 2.1.0 et avec Gortex 0.64.14. Les 24 exécutions ont toutes résolu leur tâche, donc l'essai ne dit rien sur l'outil qui aide à en résoudre davantage. Aucun outil n'a non plus réduit le prix du modèle. Ce prix vient de la quantité de texte que le modèle lit et écrit pendant une tâche, pas de la vitesse à laquelle un outil répond. Par rapport à la recherche de texte seule, il était 1.12 fois aussi élevé avec `oma-code`, 1.10 fois avec Serena et 1.63 fois avec Gortex. Pour `oma-code` et Serena, cela peut tenir au hasard. Gortex n'a presque jamais signalé d'erreur après une modification sur l'ordinateur Windows de l'essai, son chiffre peut donc différer ailleurs.

### Ce qui n'est pas équitable ou pas certain

- Nous avons écrit les questions et noté les réponses nous-mêmes. Les questions ne sont pas publiées, car des versions ultérieures y répondront de nouveau ; personne d'autre ne peut donc encore reproduire ce test.
- Serena et Gortex tournaient dans la meilleure de plusieurs configurations documentées, avec leur index prêt et des délais plus longs que ceux d'un utilisateur. Pour Python, Serena a été testé dans deux configurations : avec Pyright il a eu 297 bonnes réponses, avec `ty` 287. Les types de questions viennent d'agents qui utilisaient Serena comme outil.
- Les bonnes réponses pour les usages, les définitions et les erreurs viennent des mêmes moteurs que ceux employés par les outils. Pyright, `tsserver` et le serveur d'analyse Dart, exécutés par Serena, ont fourni la première liste. TypeScript 7 et `ty`, intégrés dans `oma-code`, l'ont vérifiée pour TypeScript et Python. Quand ils différaient, nous avons lu le code.
- `oma-code` avait été corrigé après un test précédent du même genre. Seuls les trois langages qu'il connaît ont été testés. Les deux autres en connaissent beaucoup plus, et savent aussi éditer, renommer et tracer les appels.
- Les trois outils n'ont pas été interrogés en alternance et la machine faisait autre chose en parallèle. Les petits écarts de temps ne signifient rien.

Tous les types de questions, le test précédent et les conditions : [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). Ce à quoi `oma-code` répond et comment le configurer : [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
