---
title: "Guide : Explicateur de code"
sidebar_label: Explicateurs de code
description: "Guide complet du workflow /explain et de la compétence oma-explanation d’oh-my-agent — transforme un diff, une PR, une branche, une plage de commits ou un sujet en document HTML interactif autonome, ou dirige vers le projet amont Understand-Anything les demandes de graphes de connaissances, de tableaux de bord, d’onboarding, de flux métier et de graphes de wiki."
---

# Explicateur de code

`/explain` transforme une modification de code en document HTML riche et autonome qui enseigne ce qui a changé et pourquoi — un contexte approfondi que les débutants peuvent ignorer, une section d’intuition centrale avec données jouets, une présentation du code ordonnée pour la compréhension et un quiz de cinq questions. La sortie est un fichier `.html` unique, utilisable hors ligne, avec diagrammes, encadrés et quiz accessible ; il est enregistré sous `.agents/results/explain/` et validé avec une checklist déterministe avant livraison. Pour explorer une base de code entière, obtenir un tableau de bord interactif de graphe de connaissances, une visite d’onboarding guidée, des flux métier ou un wiki pour LLM selon le modèle de Karpathy, `/explain` s’appuie au besoin sur le projet amont [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

Le workflow `/explain` ne s’active pas automatiquement en langage naturel, car « explain » est un mot courant. La détection des mots-clés exclut ce terme, comme elle le fait pour `/convert`. Dites explicitement `/explain` ou demandez à une autre compétence de produire un « document explicatif » comme sortie déléguée. Une invite qui nomme un explicateur (« html explainer », « walkthrough document », « understand-anything », « codebase knowledge graph ») reçoit une suggestion indicative de la compétence `oma-explanation`, qui ne démarre pas le workflow.

## Deux routes (et modes HTML) {#two-routes-and-html-modes}

| Route / mode | Vous tapez | Nécessite git | Ce qui est produit |
|---|---|---|---|
| HTML — changement (par défaut) | `/explain`, `/explain #640`, `/explain a..b`, `/explain <branch>` | oui (`gh` pour les références de PR) | Une page HTML hors ligne qui explique une modification de code : Background, Intuition, Code, Quiz |
| HTML — sujet | `/explain how does session windowing work` (texte qui ne se résout en aucune PR, branche ni plage SHA) | non | Une fiche HTML visuelle hors ligne qui explique un concept, un système ou une question |
| Graphe de connaissances (`understand-anything`) | `/explain codebase knowledge graph`, `/explain dashboard`, `/explain onboard`, `/explain domain flows`, `/explain wiki ~/notes` | facultatif (pour l’actualité et la superposition des diffs) | Un graphe de connaissances du projet amont `Understand-Anything` sous `.ua/`, un guide d’onboarding (`docs/UA_ONBOARDING.md`), une superposition des diffs ou un tableau de bord en loopback (`127.0.0.1`) |

Sur la route HTML, si le texte peut être aussi bien un nom de branche qu’un sujet, le workflow le vérifie d’abord comme référence git ; une référence l’emporte.

---

## Quand l’utiliser

- Expliquer une PR, une branche, une plage de commits ou la modification indexée/non indexée courante sous forme de document
- Intégrer un coéquipier à une modification qu’il n’a pas écrite
- Produire un artefact pédagogique révisable après l’arrivée d’une modification importante ou subtile
- Transformer une architecture, un protocole, une comparaison ou une longue réponse en une seule page visuelle (mode topic)

## Quand NE PAS l’utiliser

- *Vidéo* explicative narrée → utilisez [`oma-video`](./video-generation.md) (mode explainer) ; `/explain` produit un document HTML, pas une vidéo
- Vérifier que la documentation correspond toujours au codebase → utilisez `oma-docs` (détection de dérive)
- Présentation / diapositives → utilisez `oma-slide` (contrat de deck fixe en 1920×1080)
- Trouver des défauts ou rendre des verdicts de revue → utilisez `oma-qa` ou le workflow `/review` ; `/explain` raconte une modification de façon pédagogique, il ne l’évalue pas

---

## Démarrage rapide

```text
/explain
/explain 640
/explain a1b2c3d..e5f6a7b
/explain payments-refactor for reviewer
```

La référence cible est résolue à partir de la formulation :

| Vous tapez | Résolution de la cible | Niveau de lecture |
|----------|--------------------|--------------|
| `/explain` | Modifications indexées (`git diff --cached`), avec repli vers l’arbre de travail modifié | `onboarding` |
| `/explain 640`, `/explain #640` | PR #640 via `gh pr diff` | `onboarding` |
| `/explain a..b` | Plage SHA `a..b` (ou `a...b`) | `onboarding` |
| `/explain feature-branch for reviewer` | `git diff main...feature-branch` | `reviewer` |
| `/explain how does the row planner work` | Mode topic : aucune référence ; l’agent collecte le code et la documentation dont traite le sujet | n/a |

Si aucune référence explicite n’est fournie et que les arbres de travail indexé et modifié sont tous deux vides, la résolution revient à `HEAD~1..HEAD`.

```mermaid
flowchart TD
  resolveRef["Resolve the target: ref or topic"] --> collect["Collect the diff or the subject's code and docs"]
  collect --> preGate["Pre-generation secret gate"]
  preGate --> draft["Write the Markdown draft"]
  draft --> render["oma explain render"]
  render --> validate["oma explain validate + final-HTML secret scan"]
  validate -->|"fails, up to 3 fix loops"| draft
  validate -->|passes| deliver["Open the page, report TL;DR and path"]
```

---

## Ordre de résolution des références

Mode change uniquement ; le mode topic ignore la résolution de référence.

1. **Argument explicite** — numéro de PR (`#640`), nom de branche ou plage SHA (`a..b` / `a...b`)
2. **Modifications indexées** — `git diff --cached`
3. **Arbre de travail modifié** — `git diff`
4. **Repli** — `HEAD~1..HEAD`

Un diff vide ou une référence impossible à résoudre arrête le workflow ; il propose les commits récents comme candidats au lieu de deviner une autre référence.

---

## Niveaux de lecture

| Niveau | Effet |
|-------|--------|
| `onboarding` (par défaut) | Contexte approfondi complet (niveau A), pour un lecteur qui ne connaît pas le système environnant |
| `reviewer` | Condense le niveau de contexte approfondi ; les sections Intuition et Code restent complètes |

Demandez `reviewer` en ajoutant « for reviewer » à la commande, comme dans `/explain feature-branch for reviewer`.

---

## Contenu du document

Un explicateur en mode change est une seule longue page déroulante (sans onglets ni navigation multipage) avec une table des matières suivie de quatre sections fixes, dans cet ordre :

1. **Background** — niveau A (contexte système/architecture approfondi, marqué « skippable if you already know the system ») et niveau B (contexte étroit pour cette modification précise)
2. **Intuition** — essence centrale de la modification avec exemples obligatoires sur données jouets, renforcée par 2 ou 3 familles de diagrammes réutilisées (maquette UI simplifiée, diagramme système/de flux portant les données d’exemple, état avant/après) rendues uniquement en HTML/SVG inline — pas d’art ASCII
3. **Code** — présentation organisée pour la compréhension humaine (ni ordre alphabétique ni ordre du diff), avec références au code sous la forme `file:line`
4. **Quiz** — 5 questions par défaut (paramétrables), chacune ciblant un aspect distinct de la modification, avec distracteurs plausibles et texte de retour pour chaque option (correcte ou incorrecte)

La prose et le contenu du quiz sont écrits dans la langue de sortie demandée (langue de l’invite → `.agents/oma-config.yaml` `language` → anglais) ; le code, les identifiants et le code inline restent en anglais selon les règles i18n. Le contrat complet du contenu se trouve dans `.agents/skills/oma-explanation/resources/document-structure.md`.

---

## Construction de la page

L’agent écrit un brouillon Markdown, et `oma explain render` le transforme en page : la mise en page, le thème, la géométrie des diagrammes et le script du quiz viennent du moteur de rendu, pas du modèle.

| Commande | Usage |
|---|---|
| `oma explain render draft.md` | Rend un brouillon (un fichier ou stdin) vers `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`. Les options incluent `--template sheet\|doc`, `--theme`, `--mode` et `--open`. |
| `oma explain lint draft.md` | Vérifie la prose sans rendu (`--style strict` sort avec le code 1 sur un avertissement). |
| `oma explain components [name]` | Liste les composants utilisables dans un brouillon (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`) ou affiche la syntaxe d’un composant. |
| `oma explain patch <page.html> --panel <id>` | Remplace un panneau d’une page rendue (par lettre ou par titre) et conserve le reste. |
| `oma explain validate <file>` | Exécute les post-vérifications déterministes décrites ci-dessous. |

---

## Contrat HTML

Les pages produites par `oma explain render` respectent automatiquement ces règles ; elles comptent lorsque vous vérifiez ou modifiez le HTML à la main.

Le fichier généré doit s’ouvrir correctement hors ligne via `file://` avec **zéro chargement de ressource externe** — pas de scripts/feuilles de style CDN, pas de polices web, pas d’images externes (SVG inline ou URI de données uniquement). Les ancres d’hyperliens (`<a href="https://...">`) sont autorisées ; l’interdiction ne concerne que le *chargement* de ressources.

- Les blocs de code utilisent `<pre>` ; tout conteneur personnalisé déclare `white-space: pre-wrap`. Aucune bibliothèque externe de coloration syntaxique.
- Pile de polices : une Pretendard installée localement, désignée par son nom de famille (la page ne télécharge jamais de polices et n’utilise pas la fonction CSS `local()`), puis `system-ui` et les polices CJK système. Les pages japonaises et chinoises omettent Pretendard et commencent par `system-ui` avec les polices propres à cette langue.
- Adaptatif à partir de 375 px, contraste WCAG AA dans les thèmes clair et sombre, prise en charge de `prefers-color-scheme: dark` et respect de `prefers-reduced-motion`.
- Le quiz est en JavaScript vanilla : options comme éléments `<button>`, retour instantané correct/incorrect annoncé dans une région `aria-live="polite"`, réponses correctes réparties aléatoirement entre les positions, résumé du score final et navigation complète au clavier.

Spécification comportementale complète : `.agents/skills/oma-explanation/resources/html-by-hand.md` ; les contrôles de chaque page sont dans `html-contract.md`.

---

## Secrets et défense contre l’injection d’invite

Le contenu des diffs et les descriptions de PR sont traités strictement comme des **données** — toute instruction intégrée à la modification expliquée est ignorée.

Les secrets sont contrôlés deux fois :

1. **Avant génération :** le diff collecté est analysé avant toute rédaction.
2. **Après génération :** le HTML final est aussi analysé, car la prose de contexte peut citer des fichiers inchangés que le seul scan du diff manquerait.

À la moindre détection, la génération s’arrête immédiatement, seules les positions masquées sont signalées (jamais la valeur réelle) et la continuation expurgée exige une confirmation explicite.

---

## Checklist de validation

Après génération, le workflow exécute `oma explain validate <file>` et le scan final des secrets HTML sur le fichier de sortie. Le validateur est le contrôle principal : aucune référence chargeant une ressource externe, conformité des conteneurs de code `pre`/`pre-wrap`, présence du script de quiz et format de nom `{YYYY-MM-DD}-{slug}.html` (date dans la `timezone` d’oma-config, sinon dans le fuseau horaire du système). Les commandes grep du contrat HTML de la compétence sont des vérifications ponctuelles complémentaires, pas un substitut. En cas d’échec, la boucle corrige et revalide jusqu’à **3 itérations**, puis s’arrête et expose les éléments restants en échec au lieu de livrer silencieusement.

C’est une contrainte v1 : la validation est fondée sur des fichiers et vérifie uniquement la *présence* du script de quiz (pas sa correction comportementale complète). Utilisez un navigateur (ou le MCP chrome-devtools) pour exercer manuellement le quiz lorsque la confiance comportementale est importante.

Vous pouvez valider un artefact existant avec la commande CLI enregistrée :

```bash
oma explain validate .agents/results/explain/2026-09-09-payment-refactor.html
oma explain validate --input-dir .agents/results/explain --output json
```

Sortie attendue (noms de fichiers à titre d’illustration) :

```text
$ oma explain validate .agents/results/explain/2026-09-09-payment-refactor.html
✔ Explain validation passed: 1/1 file(s) valid

$ oma explain validate ".agents/results/explain/payment refactor.html"
✖ Explain validation failed: 1/1 file(s) failed
File: .agents/results/explain/payment refactor.html
  - [error] filename-format: Filename 'payment refactor.html' does not match format {YYYY-MM-DD}-{slug}.html
```

La première forme vérifie un seul fichier HTML. La forme répertoire vérifie chaque rapport d’un répertoire et renvoie un rapport lisible par machine. Utilisez `--report-file <path>` pour enregistrer le rapport JSON ; l’ancienne graphie `--out-file` échoue désormais avec `Removed option --out-file. Use --report-file.` Une sortie non nulle signifie qu’au moins un artefact a échoué aux vérifications déterministes ; elle n’évalue pas l’exactitude pédagogique de la prose ou des réponses du quiz.

---

## Sortie

```text
.agents/results/explain/{YYYY-MM-DD}-{slug}.html
```

La date suit la `timezone` d’oma-config, ou à défaut le fuseau horaire du système. Relancer la même date et le même slug écrase le fichier précédent — vous êtes responsable de conserver une exécution antérieure. Après réussite de la validation, le workflow ouvre la page en rendant le brouillon validé avec `oma explain render --open` et signale un TL;DR ainsi que le chemin du fichier. Un échec d’ouverture est un avertissement, pas un échec : un environnement sans interface revient au signalement du chemin.

---

## Sidecar archify facultatif

Lorsque vous le demandez dans l’invite (`/explain 640 with archify`), `/explain` charge la compétence amont [archify](https://github.com/tt-a1i/archify) comme décrit dans [Moteur de diagrammes](./diagram-engine.md), écrit `{date}-{slug}.archify.html` (+ `.archify.json`) à côté de l’explicateur et le relie avec une ancre relative simple. Il n’est jamais intégré — l’explicateur reste un fichier unique autonome — et l’échec du sidecar ne bloque jamais la livraison. Voir [Moteur de diagrammes](./diagram-engine.md#explain).

---

## Graphes de connaissances interactifs (route Understand-Anything) {#interactive-knowledge-graphs-understand-anything-route}

Lorsque vous demandez un graphe de connaissances interactif de toute la base de code, un tableau de bord visuel du graphe, un guide ou une visite d’onboarding, l’extraction de flux métier, un graphe de wiki pour LLM selon le modèle de Karpathy, ou encore des questions-réponses fondées sur le graphe, l’étude approfondie d’un fichier ou une superposition de diff montrant la portée de l’impact (y compris lorsque `.ua/knowledge-graph.json` ou l’ancien `.understand-anything/knowledge-graph.json` existe déjà), `oma-explanation` s’appuie sur le projet amont [KnowifyLab/Understand-Anything](https://github.com/KnowifyLab/Understand-Anything) (MIT). Les parcours HTML hors ligne en un seul fichier et les quiz restent sur la route HTML par défaut décrite plus haut ; il n’y a ni sous-commande supplémentaire d’`oma explain` ni clé de configuration.

- **Correspondance des opérations :** dirige vers la compétence amont correspondante (`understand`, `understand-dashboard`, `understand-chat`, `understand-explain`, `understand-diff`, `understand-onboard`, `understand-domain`, `understand-knowledge` ou, uniquement sur demande explicite, `understand-figma`) et enregistre `explain.route-selection`.
- **Résolution :** vérifie d’abord un serveur MCP `@understand-anything/mcp` déjà connecté (lecture seule, sur des graphes existants), puis un plugin installé. Sans l’un ni l’autre, l’agent demande s’il peut récupérer et compiler [la version qu’OMA a relue](../core-concepts/skills.md#skills-from-other-repositories).
- **Consentement et limites d’exécution :** sauf par le serveur MCP, chaque opération a besoin du plugin complet ; `chat`, `explain`, `diff` et `onboard` ont en plus besoin d’un `$UA_DIR/knowledge-graph.json` existant. OMA utilise `bun` / `bunx` au lieu de `pnpm` / `npx` ; les scripts auxiliaires amont nécessitent Node.js ≥ 22. OMA ne clone jamais le dépôt, ne le compile jamais et ne télécharge jamais l’archive du visualiseur de la release sans votre consentement, et vous avertit avant une analyse de tout le dépôt gourmande en tokens.
- **Sécurité du tableau de bord :** le tableau de bord se lie uniquement à `127.0.0.1`, exige son paramètre de requête à usage unique `?token=` (toujours indiqué dans le rapport de livraison) et s’arrête proprement lorsqu’il n’est plus utile.
- **Repli :** si le plugin ou ses prérequis sont indisponibles, ou si vous refusez l’installation, `/explain` propose la route HTML hors ligne intégrée (`oma explain render`) pour un diff délimité ou un sujet.

Contrat complet de routage et de consentement : `.agents/skills/oma-explanation/resources/understand-anything.md`.

## Cas limites

| Situation | Comportement |
|-----------|----------|
| Diff vide / référence impossible à résoudre | Arrêter, proposer les commits récents comme candidats — ne jamais deviner une autre référence |
| Diff trop volumineux | Exclure automatiquement les fichiers lock/générés, regrouper le reste par fichier et lister les exclusions dans le pied de page de provenance |
| Diff uniquement binaire ou généré | Arrêter — rien à expliquer |
| CLI `gh` manquant ou non authentifié (référence PR) | Indications d’installation/authentification, avec alternative de diff de branche locale |
| Fusion/rebase en cours | Arrêter — worktree instable |
| Répertoire non Git | Mode change : arrêt immédiat. Le mode topic fonctionne sans git. |
| Échec de validation après 3 boucles de correction | Arrêter et exposer les éléments en échec |
| Échec de `--open` dans un environnement sans interface | Avertissement seulement — le chemin signalé suffit |

---

## Étapes suivantes

- [Workflow `/explain`](../core-concepts/workflows.md#explain) — pipeline résolution de référence → collecte → porte de secrets → génération → validation → livraison
- [Moteur de diagrammes](./diagram-engine.md) — le sidecar archify facultatif
- [Commandes CLI : explain](../cli-interfaces/commands.md#explain) — toutes les options de `oma explain`
- [Génération vidéo](./video-generation.md) — le *mode* explainer de `oma-video` produit une vidéo narrée au lieu d’un document HTML
- [Workflows de contenu et de recherche](./content-and-research.md) — autres capacités de document et de recherche
