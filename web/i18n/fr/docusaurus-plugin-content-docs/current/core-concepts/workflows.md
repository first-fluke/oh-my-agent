---
title: Workflows
description: "Référence complète des workflows d’oh-my-agent : commandes slash, modes persistant et non persistant, mots-clés de déclenchement multilingues, phases et étapes, fichiers lus et écrits, détection automatique via triggers.json et keyword-detector.ts, filtrage des questions informatives et gestion de l’état du mode persistant."
---

# Workflows

Les workflows sont des processus structurés en plusieurs étapes, lancés par des commandes slash ; les modes persistants démarrent aussi lorsqu’une simple demande les nomme. Ils définissent la collaboration des agents, depuis les utilitaires en une phase jusqu’aux portes qualité complexes en cinq phases.

Certains workflows sont [persistants](../getting-started/glossary.md#persistent-workflow) : ils conservent leur état et ne peuvent pas être interrompus par inadvertance. Le tableau les signale.

## Les workflows en un coup d’œil {#workflows-at-a-glance}

| Workflow | Usage | Persistant |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Mode autonome : énoncez un objectif ; il choisit la route, l’exécute et continue jusqu’à ce que l’objectif soit atteint | Oui |
| [`/work`](#work) | Une réalisation multi-domaines en une seule exécution : charge un plan ou en fait rédiger un par le PM, implémentation parallèle avec contrôles par tâche, revue QA, boucle de correction | Oui |
| [`/ultrawork`](#ultrawork) | Le workflow qualité en 5 phases avec jusqu’à 10 revues isolées, autant que le changement en demande | Oui |
| [`/plan`](#plan) | Découpage des tâches par le PM, avec dépendances et contrats d’API | Non |
| [`/brainstorm`](#brainstorm) | Idéation orientée design avant la planification | Non |
| [`/architecture`](#architecture) | Décisions d’architecture, revues et ADR | Non |
| [`/deepinit`](#deepinit) | Rédiger AGENTS.md pour un code source existant ; les autres documents du harnais sur demande | Non |
| [`/review`](#review) | Revue QA : sécurité, performance, accessibilité, qualité du code | Non |
| [`/security`](#security) | Scans de sécurité du code source, des compétences d’agents et des composants MCP ; validation des constats ; portes CI | Non |
| [`/debug`](#debug) | Diagnostic et correction de bugs avec un test de régression | Non |
| [`/design`](#design) | Constats de design, DESIGN.md, direction de refonte ou tokens de design | Non |
| [`/scm`](#scm) | Opérations Git et Conventional Commits | Non |
| [`/convert`](#convert) | Conversion de documents et de médias entre formats | Non |
| [`/docs`](#docs) | Détection des écarts de documentation et synchronisation | Non |
| [`/recap`](#recap) | Récapitulatif du travail quotidien ou sur une période, tous outils d’IA confondus | Non |
| [`/stack-set`](#stack-set) | Références propres à une stack pour une compétence de domaine | Non |
| [`/video`](#video) | Génération de MP4 via la compétence `oma-video` | Non |
| [`/schedule`](#schedule) | Tâches d’agent récurrentes et planifiées dans le temps | Non |
| [`/unslop`](#unslop) | Relire ou réécrire les textes d’une interface, d’une page de destination ou d’un brouillon | Non |
| [`/explain`](#explain) | Une explication HTML interactive d’une modification de code ou d’un sujet | Non |

Le tableau montre la forme que la plupart des hôtes utilisent. Kimi Code et Pi utilisent `/skill:work`, OpenCode `@work` et ZCode `$work`. Dans Codex, nommez le workflow dans votre message : « Exécute le workflow work ». Voir [Capacités des fournisseurs](../guide/vendor-capabilities.md) pour chaque hôte.

---

## Choisir une compétence ou un workflow {#choosing-a-skill-or-workflow}

Choisissez selon le niveau de coordination et de vérification dont la tâche a besoin. Si un workflow est déjà sélectionné, suivez-le et poursuivez le workflow actif jusqu’à son annulation ou son changement explicite. Pour une nouvelle tâche sans workflow sélectionné, utilisez ce guide :

| Besoin de la tâche | Choisir | Exemple |
|---|---|---|
| Un seul domaine sans coordination d’agents | [Compétence unique](/docs/guide/single-skill) | Ajouter un endpoint API et tester sa validation |
| Un objectif à mener à terme sans choisir de workflow | `/oma-mode` | Ajouter la connexion à cette application et continuer jusqu’à ce que les contrôles passent |
| Plusieurs domaines, planifiés, implémentés et revus en une seule exécution | `/work` | Coordonner une modification d’API avec ses clients web et mobile |
| Processus qualité complet explicitement demandé | `/ultrawork` | Exécuter la planification, l’implémentation, la vérification, le raffinement et les revues de préparation à la livraison |

`/work` exécute en parallèle des tâches indépendantes. Il charge un plan exploitable, ou en fait créer un par le PM via `/plan` lorsqu’il n’en existe aucun ; vous n’avez donc pas besoin de lancer `/plan` au préalable. Il gèle ce plan au premier dispatch, vérifie chaque tâche séparément, fait revoir le résultat par la QA et envoie les constats CRITICAL et HIGH dans une boucle de correction ; une tâche qui épuise ses tentatives est signalée comme partial ou failed. En cas de doute, commencez par `/oma-mode` : il choisit entre ces routes pour vous.

Les critères d’acceptation et les tests appartiennent aussi aux tâches single-skill. `/oma-mode` les consigne comme critères de fin et fait revérifier chaque critère par un juge indépendant après chaque itération. Il peut s’arrêter avec un travail incomplet ou bloqué lorsque ses limites s’appliquent.

Cette table conseille une sélection ; elle ne constitue pas un routeur automatique. L’agent hôte peut recommander une approche, mais recommander ou expliquer un workflow ne le démarre pas. Une commande slash sélectionne explicitement le workflow. Lorsque le hook de détection par mots-clés est activé, des mots-clés ou motifs configurés peuvent aussi l’activer, sous réserve du filtrage des questions informatives. Le détecteur ne classe pas le nombre de domaines, ne vérifie pas la maturité du plan et n’applique pas la table comme un algorithme de priorité.

La revue du plan réutilise l’autorisation déjà accordée pour la tâche. Les agents ne demandent qu’une décision importante manquante ou une action hors périmètre. Une revue de préparation à la livraison n’autorise pas à elle seule la publication ou le déploiement.

---

## Workflows persistants {#persistent-workflows}

Les workflows persistants continuent jusqu’à la fin de toutes les tâches. Ils conservent leur état dans `.agents/state/`, et le hook Stop renvoie l’agent au travail quand il essaie de s’arrêter trop tôt.

Le mode persistant ne démarre que sur une **invocation explicite** : la commande slash du workflow (`/ultrawork`, ou une forme avec espace de noms comme `/oma:ultrawork`), ou une phrase qui appelle le workflow par son propre nom : « oma-mode », « ultrawork »/« ulw », « work mode »/« work workflow » (aussi « work 모드 », « oma 모드 », « 울트라워크 »). Une phrase qui ne fait que mentionner le nom (« Add a work mode toggle », « Delete the oma-mode state file ») ne démarre rien, et aucune autre phrase non plus.

### /oma-mode

**Description :** Mode autonome. Vous énoncez un objectif ; il sélectionne la route, l’exécute sans demander quel workflow utiliser, et continue jusqu’à ce qu’un juge indépendant valide chaque critère de fin ou qu’une limite soit atteinte.

**Persistant :** Oui. Fichier d’état : `.agents/state/oma-mode-state-{sessionId}.json`.

**Mots-clés de déclenchement :**
| Langue | Mots-clés |
|---------|-----------|
| Explicite (persistant) | "oma-mode", "oma mode", "oma 모드" |

**Étapes :**
1. **Step 1, Lire l’objectif :** identifier le résultat attendu, tout choix ou toute limite explicite, et la condition de fin, rédigée sous forme de critères de fin portant chacun une vérification exécutable par un juge (le contrôle que vous avez nommé, sinon des contrôles dérivés du comportement que vous avez décrit). Les critères sont fixés avant l’exécution de la première route.
2. **Step 2, Sélectionner la route :** la première ligne qui correspond l’emporte : un workflow ou une compétence nommés ; une réponse en lecture seule pour une question ; `/debug` pour un comportement incorrect ; `/review` pour une revue ; `/plan` pour un plan seul ; un autre workflow dont relève le résultat ; `/ultrawork` uniquement sur demande explicite ; **Open-ended** (`open-ended-protocol.md`) pour une modification vaste, très incertaine ou transversale dont les inconnues empêchent un plan fiable à l’avance (inconnues les plus risquées en premier, harnais de vérification d’abord, unités atomiques livrables séparément) ; `/work` pour une modification pour laquelle la demande veut une équipe ou une exécution en parallèle, ou qu’un seul agent ne peut pas terminer : trop vaste pour son contexte, ou qui exige des responsables distincts travaillant en parallèle ; un seul responsable pour toute autre modification : le sous-agent spécialiste dont le rôle a toutes les compétences responsables, sinon `engineer`, et cette session pour une modification que la demande décrit entièrement ou quand aucun sous-agent ne peut être lancé. Lorsque `/work` est indisponible, la modification part vers la compétence responsable.
3. **Step 3, Annoncer et consigner :** afficher une ligne `Route:` et consigner la sélection comme décision de routage. Le mode n’attend pas de confirmation.
4. **Step 4, Exécuter :** suivre le workflow, la séquence open-ended ou la compétence sélectionnés sans les modifier. Rerouter avec une nouvelle ligne `Route:` lorsque le travail s’avère relever d’une autre ligne. Chaque étape ou unité de la route est copiée sous son nom dans la liste de tâches et marquée comme terminée, ou comme ignorée avec la raison.
5. **Step 5, Juger et continuer :** un juge lancé séparément, avec un contexte neuf, exécute la vérification de chaque critère et consigne PASS, FAIL, REGRESSED ou BLOCKED. Si tous les critères sont PASS, l’exécution s’achève ; un critère FAIL ou REGRESSED lance l’itération suivante uniquement sur le travail restant. L’exécution s’arrête après 5 itérations (`oma verify judge` refuse la suivante), ou lorsqu’une route atteint son propre budget de tentatives, son plafond de coût ou son échéance ; le mode ne lance jamais une autre route pour contourner cette limite. Après chaque jugement, `oma verify judge` vérifie les artefacts : le rapport doit être lié à un reçu d’exécution `judge` terminé dont les preuves correspondent toujours au workspace, ou le repli inline doit être consigné. Une itération qui échoue à ce contrôle n’est pas considérée comme jugée.
6. **Step 6, Rapport :** routes empruntées, modifications, état final de chaque critère accompagné des preuves du juge, et ce qui reste à faire, relu selon `anti-ai-prose.md` pour une prose directe et sans remplissage. Le mode met ensuite fin au mode persistant pour que la session puisse s’arrêter. Le rapport reprend chaque avertissement d’une dernière exécution de `oma verify judge`, y compris celui d’un juge qui partage son fournisseur et son modèle avec l’implémenteur.

**Quand l’utiliser :** lorsque vous voulez confier un objectif au lieu de choisir un workflow. Sur les hôtes dotés d’une boucle `/goal` native (comme Claude Code et Codex CLI), vous pouvez piloter les reprises externes avec `/goal` en fixant comme condition d’arrêt un rapport du juge `/oma-mode` où tous les critères passent. La publication, le déploiement, les actions destructrices, les dépenses au-delà d’un budget annoncé et les builds nécessitent toujours votre autorisation.

---

### /work

**Description :** Le workflow d’équipe pour le travail multi-domaines. Il charge un plan exploitable ou en fait créer un par le PM, dispatche les spécialistes par niveau de priorité, vérifie chaque tâche, lance la revue QA et itère sur les constats.

**Persistant :** Oui. Fichier d’état : `.agents/state/work-state-{sessionId}.json`.

**Mots-clés de déclenchement :**
| Langue | Mots-clés |
|---------|-----------|
| Explicite (persistant) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

Le simple mot « work » n’est pas un déclencheur — c’est du vocabulaire ordinaire (« Does this work on Windows? »). « step by step » et ses traductions ne démarrent pas non plus ce workflow.

**Étapes :**
1. **Step 0, Faut-il une équipe ?** Si un seul agent peut terminer le changement et que vous n’avez pas demandé d’équipe, la compétence ou le rôle responsable s’en charge. Aucune session, aucun plan ni aucune note n’est créé.
2. **Step 1, Plan :** Fixer l’unique [identifiant de session](../guide/multi-agent-project.md#session-id-strategy) de l’exécution : celui de l’appelant, celui d’une exécution interrompue, le `sid` du hook ou un nouveau. Prendre `.agents/results/plan-{sessionId}.json`, et un autre plan seulement si vous l’avez nommé ou si son but est celui de cette demande. Sinon, en créer un via `/plan`. Chaque tâche doit avoir un agent, un niveau de priorité, ses dépendances et des critères d’acceptation. Le plan est affiché ; seules les décisions ou autorisations manquantes sont demandées.
3. **Step 2, Lancer :** Choisir les références de compétences de chaque tâche, enregistrer les tâches dans `task-board-{sessionId}.md` ou comme Orca Tasks, puis lancer chaque tâche dont les dépendances sont terminées : comme worker Orca dans Orca, comme sous-agent natif quand cette session peut en lancer un pour la CLI du rôle, sinon avec `oma agent spawn`.
4. **Step 3, Attendre :** Attendre le message indiquant qu’un agent a terminé. Seulement si l’hôte n’en envoie pas, interroger `oma agent status` à intervalles croissants.
5. **Step 4, Contrôler :** Pour chaque tâche terminée : son reçu avec les vérifications obligatoires du plan, `oma verify agent` pour le périmètre, les secrets et les vérifications du rôle, et les contrats d’API qu’elle partage.
6. **Step 5, Fusionner :** `oma run merge` fusionne le travail de worktrees séparés dans l’ordre des dépendances et le vérifie une fois dans son ensemble. Comme cela écrit des commits dans votre branche, la question vous est posée une fois, avant le premier worktree. Le niveau suivant part de ce commit.
7. **Step 6, Revue :** Un agent QA examine le résultat fusionné : sécurité (OWASP), performance, accessibilité et qualité du code. `WARNING` signifie qu’il n’y a que des constats MEDIUM et vaut réussite ; les constats figurent dans le rapport.
8. **Step 7, Corriger :** Enregistrer une décision pour chaque constat CRITICAL et HIGH et envoyer la correction au responsable du code. Une tâche a 3 tentatives au total (ou `max_attempts`) et un changement 2 tours de revue. `session.quota_cap` ne compte que les exécutions `oma agent spawn`, pas les workers Orca.
9. **Step 8, Rapport :** Mettre à jour le suivi dans `docs/plans/work/`, vérifier éventuellement la documentation (`docs.auto_verify`) et indiquer ce qui est terminé, partiel et en échec.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**Dans Orca :** lorsque la session s’exécute dans [Orca](https://github.com/stablyai/orca) (l’environnement contient `ORCA_CLI_COMMAND` ou `ORCA_TERMINAL_HANDLE`), chaque agent est un worker Orca démarré avec `orca orchestration worker-start --agent <vendor>`, sur n’importe quel fournisseur installé dans Orca. Chaque worker enregistre son propre reçu `oma agent begin`/`verify`/`finish`, et les workers QA sont en lecture seule par consigne. Voir [Exécution parallèle](./parallel-execution.md#inside-orca).

**Fichiers lus :** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, fichiers de progression/résultat propres aux runs et reçus structurés.
**Fichiers écrits :** état de session/task board propre aux runs dans le magasin mémoire configuré, reçus et claims structurés, rapport final.

**Quand l’utiliser :** fonctionnalités qui couvrent plusieurs domaines, ou exécution d’un plan déjà rédigé par `/plan` : il planifie si nécessaire, construit en parallèle, vérifie chaque tâche et revoit le résultat en une seule exécution.

---

### /ultrawork

**Description :** Workflow axé sur la qualité : `/work` plus jusqu’à dix revues isolées, autant que le changement en demande. Il comprend 5 phases. Chaque phase possède une porte qui doit passer avant la suite.

**Persistant :** Oui. Fichier d’état : `.agents/state/ultrawork-state-{sessionId}.json`.

**Mots-clés de déclenchement :**
| Langue | Mots-clés |
|---------|-----------|
| Explicite (persistant) | "ultrawork", "ulw", "울트라워크" |

**Phases et revues :**

| Phase | Revues | Prévues quand |
|---|---|---|
| **PLAN** | Exhaustivité, simplicité | Le plan compte plus d’une tâche pour le travail |
| **IMPL** | Aucune ; les agents de développement travaillent en parallèle | – |
| **VERIFY** | Alignement, sécurité (OWASP), régressions | Toujours |
| **REFINE** | Réutilisation, cohérence, qualité (lint, types, coverage) ; puis l’agent de refactoring nettoie le code | Plus de 50 lignes modifiées |
| **SHIP** | Parcours utilisateur | Le changement touche des écrans, des routes ou des textes que voit l’utilisateur |
| **SHIP** | Mise en production | Le changement touche des migrations, des secrets ou le déploiement |

Un sous-agent reviewer distinct, au contexte neuf, fait les revues d’une ligne ([revue en contexte croisé](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` indique pour chaque ligne si elle est prévue, et pourquoi. L’agent PM ne relit pas son propre plan inline. Les reviewers ne lancent aucun contrôle eux-mêmes. Avant chaque phase, la session exécute une fois ce dont ils ont besoin (tests et audit, puis lint, types et coverage) et leur remet la sortie. Avant SHIP_GATE, `oma verify reviews` vérifie que chaque revue due a sa propre exécution terminée.

**Définition des portes :**
- **PLAN_GATE :** plan documenté, hypothèses listées, alternatives examinées, sur-ingénierie écartée, périmètre autorisé.
- **IMPL_GATE :** contrôles et tests applicables qui n’émettent pas d’artefact passent, seuls les fichiers planifiés sont modifiés, preuves de baseline enregistrées pour de véritables expériences. Les contrôles de build ne sont lancés que sur demande explicite.
- **VERIFY_GATE :** implémentation conforme aux exigences, zéro CRITICAL, zéro HIGH, aucune régression, objectifs de mesure du projet applicables atteints.
- **REFINE_GATE :** règles de maintenabilité du projet respectées, opportunités d’intégration capturées, effets de bord vérifiés, code nettoyé, aucune régression non résolue.
- **SHIP_GATE :** contrôles qualité passés, UX vérifiée, problèmes liés résolus, checklist de déploiement complète, objectifs de mesure du projet applicables atteints avec des preuves à jour. Réutiliser l’autorisation existante ; publier ou déployer exige une autorisation pour cette action.

**Comportement en cas d’échec :**
- Revenir à l’étape concernée et corriger la cause : une nouvelle tentative avec les constats si la cause est connue, sinon deux hypothèses différentes en parallèle.
- Limites : après un échec de PLAN, le plan ne peut changer qu’avant le premier dispatch de tâche (il est ensuite immuable). Dans chaque phase, une tâche a 3 tentatives au total (ou `max_attempts`) et un changement 2 tours de revue. `session.quota_cap` ne compte que les exécutions `oma agent spawn`. À une limite, le workflow s’arrête, conserve les résultats et signale `partial` avec les contrôles qui échouent encore.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**Améliorations conditionnelles :** comparaisons de métriques définies, décisions et preuves d’expérience, exploration d’hypothèses budgétée et leçons appuyées par des causes réutilisables.

**Quand l’utiliser :** processus complet de revue avant de décider si le résultat est prêt pour la livraison. Le workflow consigne contrôles et constats ; il ne décide pas à votre place si le résultat est prêt pour la production.

---

## Workflows non persistants

### /plan

**Description :** Découpage de tâches piloté par le PM. Analyse les exigences, sélectionne la stack technique, décompose en tâches priorisées avec dépendances et définit les contrats d’API.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/plan`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** recueillir les exigences -> analyser la faisabilité technique (analyse du code MCP) -> évaluer la difficulté (Simple/Medium/Complex) -> définir les contrats d’API si la tâche traverse des frontières -> décomposer en tâches -> montrer le plan -> enregistrer les artefacts du plan (JSON lisible par machine + tracker Markdown lisible par humain pour Medium/Complex).

**Sortie :** `.agents/results/plan-{sessionId}.json` et, pour Medium/Complex, `docs/plans/work/{NNN}-{name}.md` avec table des tâches, journal de décisions et notes de progression. Le cycle de vie est suivi par le champ `Status` de l’en-tête (`Active` -> `Completed`) ; les plans ne changent pas de dossier. Les approches retenues via `/brainstorm` sont enregistrées dans `docs/decisions/{NNN}-{name}.md`.

**Exécution :** inline (aucun lancement de sous-agent). `/work` consomme le plan et met à jour le tracker une fois, à la fin de l’exécution.

---

### /brainstorm

**Description :** Idéation centrée sur le design. Explore l’intention, clarifie les contraintes, propose des approches et produit un document de design approuvé avant la planification.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/brainstorm`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** explorer le contexte du projet (analyse MCP) -> poser des questions de clarification (une à la fois) -> proposer 2 ou 3 approches avec compromis -> présenter le design section par section (confirmation de l’utilisateur à chaque étape) -> tour de revue à l’aveugle -> enregistrer l’approche retenue dans `docs/decisions/{NNN}-{name}.md` et mettre à jour `docs/decisions/index.md` -> transition : suggérer `/plan`.

**Règles :** aucune implémentation ni planification avant l’approbation du design. Aucun code produit. YAGNI.

---

### /architecture

**Description :** Workflow d’architecture logicielle qui diagnostique les problèmes, sélectionne la bonne méthode (routage diagnostique / design-twice / ATAM / CBAM / ADR), compare les options, synthétise l’avis des parties prenantes et produit une recommandation, une revue ou un ADR.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/architecture`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** cadrer la décision (nouvelle architecture / revue / analyse de compromis / priorisation d’investissement / rédaction d’ADR) -> sélectionner la méthode par routage diagnostique -> analyser l’architecture actuelle avec `oma-code` (`code_symbols`, `code_definition`, `code_references`) -> synthétiser l’avis des parties prenantes lorsque le caractère transversal justifie le coût -> produire une recommandation avec hypothèses, compromis, risques et étapes de validation explicites -> transmettre à `/plan` lorsqu’une implémentation est nécessaire.

**Règles :** ne pas écrire de code d’implémentation ni de plan de tâches dans ce workflow. Passer à `/plan` après la décision d’architecture. Utiliser les outils MCP tout au long du workflow ; ne pas les remplacer par des lectures brutes ou grep.

**Quand l’utiliser :** choix d’architecture système, décisions de frontière module/service/propriété, priorisation de refactoring, rédaction d’ADR, investigation de problèmes architecturaux (amplification des changements, dépendances cachées, APIs maladroites).

---

### /deepinit

**Description :** Rédige l’AGENTS.md dont un code existant a besoin : les commandes, les décisions avec leurs raisons et ce qui est interdit. Les autres documents, comme ARCHITECTURE.md ou une base de connaissances `docs/`, sont rédigés à votre demande.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/deepinit`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** préparation -> chercher ce que le code ne dit pas (commandes, décisions et leurs raisons, motifs interdits, écarts avec les usages du framework) -> rédiger AGENTS.md (moins de 100 lignes) -> rédiger les autres documents demandés (ARCHITECTURE.md, AGENTS.md de frontière, `docs/`) -> vérifier et rendre compte (aucun lien mort, limites de lignes).

**Sortie :** AGENTS.md. Sur demande : ARCHITECTURE.md, des fichiers AGENTS.md pour les packages du monorepo et des documents dans `docs/`, comme les décisions, les plans et CODE-REVIEW.md.

---

### /review

**Description :** Pipeline de revue QA complet : audit sécurité (OWASP Top 10), analyse de performance, contrôle d’accessibilité (WCAG 2.2 AA) et revue de qualité du code.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/review`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** définir le périmètre -> contrôles de sécurité automatisés (`npm audit`, `bandit` ou l’équivalent de la stack) -> revue de sécurité manuelle (OWASP Top 10) -> analyse de performance -> revue d’accessibilité (WCAG 2.2 AA) -> revue de qualité du code -> écrire le rapport QA dans `.agents/results/result-review-{sessionId}.md`.

**Périmètre :** le périmètre vient de la demande : des fichiers précis, une branche de fonctionnalité, une PR ou le projet entier. Une PR ou une branche est comparée à sa branche de base. Sans périmètre indiqué, le workflow passe en revue les changements non commités et ceux de la branche en cours, et énonce cette hypothèse ; il ne pose la question que lorsqu’il n’a rien à partir de quoi délimiter le périmètre.

**Boucle facultative correction-vérification** (avec `--fix`) : après le rapport QA, lancer des agents de domaine pour corriger les problèmes CRITICAL/HIGH, relancer la QA, avec 2 tours de revue au maximum.

**Délégation :** pour les grands périmètres, déléguer la revue à un sous-agent QA.

---

### /security

**Description :** Exécuter la compétence `oma-security` sur du code source, des compétences d’agents ou des composants MCP. Le workflow sélectionne le moteur adapté, consigne sa couverture et les preuves, valide les constats et applique un contrôle CI configuré. Un test d’intrusion d’un déploiement web de test délimité ne s’exécute que sur demande ARTEX explicite, contre une plateforme ARTEX que vous fournissez et qui a été examinée.

**Point d’entrée :** `/security`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase. Dans le workflow, la cible et l’intention déterminent la manière de vérifier. Un scan de dépôt ne sélectionne que le code source ; les scans de compétences, de MCP et du runtime ne sont pas ajoutés implicitement.

**Cibles et moteurs :**

| Cible | Moteur |
|-------|--------|
| Code source | L’agent lit le code par défaut ; Cloudflare `security-audit`, Vercel Deepsec ou Cisco AI Deep SAST lorsque l’utilisateur en nomme un ou accepte le coût |
| Paquet de compétences d’agent | Cisco Skill Scanner |
| Composant ou serveur MCP | Cisco MCP Scanner |
| Déploiement web de test (test d’intrusion runtime) | Aucun par défaut. ARTEX uniquement sur demande explicite, sur une plateforme ARTEX fournie par l’utilisateur et examinée, dans le périmètre autorisé des cibles et de l’exécution |

Les tests runtime n’ont pas de moteur intégré : la compétence n’installe, ne construit ni ne déploie de plateforme ARTEX. Sans demande ARTEX explicite, déploiement web de test concret et plateforme examinée, le workflow indique le prérequis manquant, consigne l’étape runtime comme `skipped` et poursuit les autres opérations sélectionnées.

La compétence `security-audit` de Cloudflare est un moteur sur demande, utilisé à un seul commit relu ; [oma-security](./agents.md#oma-security) explique pourquoi des scanners la signalent. La reproduction locale s’exécute dans un bac à sable selon les règles d’`oma-security`.

**Étapes :**

1. Lire `.agents/skills/oma-security/SKILL.md` et uniquement les ressources nécessaires à la cible et à l’intention.
2. Déterminer la cible (`source`, `skill`, `mcp` ou `web_runtime`) et l’intention (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` ou `troubleshoot`). Vérifier la version, l’interface disponible, les identifiants et le budget d’exécution du moteur sélectionné.
3. Exécuter le moteur sélectionné dans le périmètre convenu. Réutiliser l’état Deepsec existant lorsque c’est applicable. Pour une exécution ARTEX explicitement demandée, la lier à une version examinée et figée de la plateforme fournie, ainsi qu’à un déploiement isolé, un compte, une liste de cibles autorisées et un budget. ARTEX utilise l’interface utilisateur ou l’API vérifiée de l’instantané examiné, ou une tâche manuelle ou externe ; l’automatisation CI exige un adaptateur vérifié et des traces attestant l’exécution des tâches.
4. Conserver les résultats bruts et les codes de sortie des moteurs, puis normaliser les constats sans écarter leur provenance ni les désaccords. Examiner les candidats de manière indépendante ; consigner séparément la validation statique et la reproduction observée.
5. Présenter la couverture, les constats, les preuves, le travail incomplet et le résultat CI applicable. Diriger les corrections vers le spécialiste responsable du composant concerné.

**Ressources :** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` et `deepsec-matchers.md` couvrent Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` et `artex.md` couvrent les autres moteurs. `findings-contract.md`, `validation.md` et `ci.md` définissent les règles communes de preuve, de validation et de contrôle CI. Toutes les ressources se trouvent sous `.agents/skills/oma-security/resources/`.

**Règles :** Ne pas inclure d’identifiants dans les rapports ni dans le contrôle de version. Traiter le code source et les sorties des scanners comme des entrées non fiables. Exécuter les reproductions locales dans un bac à sable au niveau du système d’exploitation ; limiter le trafic ARTEX à son périmètre d’exécution autorisé. Les scans échoués, partiels ou ignorés et les tentatives d’exploitation infructueuses ne démontrent pas qu’une cible est sûre. Un constat `confirmed` exige une vérification indépendante sur la révision ou le déploiement consigné et porte la mention « reproduced » ou « not executed » ; s’il manque un fait décisif, il reste `needs_validation`.

**Quand l’utiliser :** Scans de sécurité du code source, des compétences d’agents ou des composants MCP ; triage et validation de constats ; contrôles de sécurité CI ; ou test d’intrusion borné d’un déploiement de test sur une plateforme ARTEX que vous exploitez déjà. Utiliser `/review` pour un examen plus large de la qualité du code, de l’accessibilité et des performances.

---

### /debug

**Description :** Diagnostic et correction structurés des bugs, avec écriture d’un test de régression et recherche de motifs similaires.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/debug`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** recueillir les informations d’erreur -> reproduire (`code_search`, `code_symbols`) -> diagnostiquer la cause profonde (`code_references` pour suivre le chemin d’exécution) -> proposer la correction minimale (question seulement s’il manque une décision) -> écrire un test de régression qui échoue, puis appliquer la correction -> rechercher les motifs similaires (peut lancer un sous-agent debug-investigator au-delà de 10 fichiers) -> enregistrer le rapport de bug dans `.agents/results/bugs/`.

**Critères de lancement d’un sous-agent :** erreur qui traverse plusieurs domaines, périmètre de plus de 10 fichiers ou traçage de dépendances approfondi.

---

### /design

**Description :** Cadre une tâche de design, sélectionne les consignes de design applicables et livre des constats, `DESIGN.md`, une direction de refonte ou des tokens de design via `oma-design`. Le workflow n’écrit aucun code d’implémentation ; l’implémentation est confiée à `oma-frontend` ou `oma-mobile`. S’exécute inline, sans sous-agent.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/design`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :**

1. **Charger la compétence :** lire `.agents/skills/oma-design/SKILL.md` et `resources/execution-protocol.md`. La compétence est responsable de la sélection du fournisseur de design, du contrat de design du projet et des preuves de livraison ; le workflow enchaîne ses opérations et n’ajoute aucune règle visuelle qui lui soit propre.
2. **Établir le périmètre et le contexte :** classer le résultat demandé : des constats (un audit), un document de système de design, une direction de refonte ou des tokens. Lire la demande, le `DESIGN.md` existant, `.design-context.md` s’il existe, les éléments de marque, les langues prises en charge et l’UI concernée. Pour un site ou une application existants, charger `redesign-protocol.md` et établir Preserve ou Overhaul avant de proposer des changements. Le workflow ne pose de question que sur un choix qui change sensiblement le résultat et auquel ni la demande, ni les artefacts, ni la base de code ne répondent. `.design-context.md` n’est créé ou mis à jour que lorsqu’une véritable phase de découverte a éclairé la décision.
3. **Sélectionner les consignes et rassembler les références :** sélectionner un seul fournisseur de design pour l’opération via `external-design-skills.md` (Interface Design, Taste ou Impeccable). Une tâche limitée à la documentation ou au contrat de tokens reste en local. Les entrées facultatives ne sont chargées que lorsque la tâche les requiert : un seed de fournisseur demandé (`getdesign-fetcher.md`), une opération Stitch demandée (`stitch-integration.md`), l’imagerie et les placeholders (`asset-strategy.md`), ou une surface construite autour d’un tableau de données ou d’une grille (`data-grid.md`). Une intégration indisponible est signalée comme une limite de preuve, et non remplacée silencieusement.
4. **Décider de la direction :** appliquer les consignes sélectionnées aux éléments de preuve du projet. Des directions alternatives ne sont présentées que lorsqu’un choix non résolu influe sensiblement sur le résultat ; une direction et une autorisation existantes suffisent lorsqu’elles y répondent.
5. **Produire l’artefact :** un système de design crée ou met à jour `DESIGN.md` selon `design-md-spec.md` : les tokens de design dans le front matter (format DESIGN.md de Google), puis ses sections et l'Agent Prompt Guide. Les tokens suivent `design-tokens.md` et font correspondre les rôles sémantiques au système de tokens et au format de thème existants du projet. Un audit renvoie des constats avec l’emplacement inspecté, les preuves, l’effet et la recommandation, et ne modifie rien.
6. **Vérifier et passer la main :** exécuter les contrôles applicables de `checklist.md` et nommer ce qui a été inspecté. Rendre compte des artefacts livrés, de la route sélectionnée et de sa provenance, des résultats de vérification et des limites restantes, puis confier l’implémentation à `oma-frontend` (web) ou `oma-mobile` (natif).

**Contraintes :** chaque direction reste dans le cadre de la marque du projet, de la couverture des polices CJK lorsque ces langues sont prises en charge, de la stack d’implémentation existante, d’un comportement responsive dès le plus petit viewport pris en charge et de WCAG AA, sauf si le projet fixe une cible plus stricte. Les contrôles qui nécessitent une implémentation rendue sont spécifiés mais restent non exécutés pour un travail limité à la documentation.

---

### /scm

**Description :** Génère des Conventional Commits avec découpage automatique par fonctionnalité.

**Mots-clés de déclenchement :** aucun (exclu de la détection automatique).

**Étapes :** analyser les changements (git status, git diff) -> séparer les fonctionnalités si plus de 5 fichiers couvrent des périmètres/types différents -> déterminer le type (feat/fix/refactor/docs/test/chore/style/perf) -> déterminer le scope (module modifié) -> rédiger la description (impératif, < 72 caractères) -> exécuter immédiatement le commit (sans confirmation).

**Règles :** ne jamais `git add -A`. Ne jamais commiter de secrets. Utiliser un HEREDOC pour les messages multilignes. Ajouter une signature de co-auteur uniquement lorsque la configuration effective `scm.co_author` l’active et fournit les deux valeurs.

---

### /convert

**Description :** Convertir un fichier d’un format à un autre, avec routage par catégorie de média. Les **documents** (PDF via `opendataloader-pdf`/`oma-pdf`, HWP/HWPX/HWPML/DOCX/XLSX/PPTX via `kordoc`/`oma-hwp`) sont extraits en Markdown. Les fichiers **image**, **vidéo** et **audio** sont transcodés vers le format cible via `ffmpeg` (déjà fourni pour `oma-video`).

**Mots-clés de déclenchement :** aucun (invoqué explicitement avec un chemin d’entrée).

**Étapes :** valider l’entrée et router par catégorie (document `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx` ; image `.jpg`/`.png`/`.webp`/… ; vidéo `.mp4`/`.mov`/… ; audio `.mp3`/`.wav`/…) -> résoudre le format cible (document par défaut = Markdown ; média = `--to` explicite) -> convertir (PDF : `uvx opendataloader-pdf`, PDF scanné avec kordoc ou en OCR hybride ; HWP/Office : `bunx kordoc@latest --table-format gfm` ; média : `ffmpeg`) -> vérifier (lire le Markdown / `ffprobe` pour le média) -> signaler le format source→cible et les choix de qualité/codec.

**Règles :** router par catégorie : ne jamais exécuter un convertisseur de documents sur un média, ni l’inverse. Le dossier de sortie par défaut est celui du fichier d’entrée. Signaler les choix de qualité/codec pour les médias (le transcodage n’est pas sans perte). Ne sauter aucune étape. La langue de réponse suit `.agents/oma-config.yaml`.

**Quand l’utiliser :** convertir des documents PDF, HWP ou Office en Markdown pour l’ingestion LLM/RAG, ou transcoder des images (jpg→webp/png), vidéos (mov→mp4, mp4→gif) et audios (wav→mp3).

---

### /docs

**Description :** Détecter la dérive documentaire et proposer une synchronisation via `oma-docs`. Le mode verify trouve les références cassées dans tout le Markdown du dépôt (glob par défaut `**/*.{md,mdx}`) ; le mode sync propose des patches par document pour ceux qu’un diff Git affecte. Le mode `i18n` liste les traductions périmées ou manquantes, et le mode `lint` contrôle le style des documents traduits. Le workflow s’exécute inline, sans sous-agent ; tous les fournisseurs invoquent directement `oma docs`.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/docs`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** détecter le mode (`verify` par défaut ; `sync` si le prompt mentionne sync ou fournit une plage de diff Git ; `i18n` pour les traductions périmées ou manquantes ; `lint` pour le style des documents traduits) -> prévol (`command -v oma` ; pour sync, confirmer un diff utilisable et revenir à `HEAD~1..HEAD` si nécessaire) -> Verify : `oma docs verify --json` (exit `0` sans référence cassée, `1` avec références cassées), Sync : `oma docs sync --json` sur la plage, i18n : `oma docs i18n --json` ou lint : `oma docs lint --json` -> synthétiser selon le contrat hôte-LLM (verify : grouper par CRITICAL/HIGH/MEDIUM/LOW avec corrections concrètes ; sync : rédiger des patches unified diff minimaux) -> décider d’abord de chaque patch sync : une demande de mise à jour de la documentation couvre les patches de son périmètre ; pour les autres et pour les choix ouverts, demander (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> enregistrer une seule décision pour toute l’exécution, appliquer les patches et régénérer l’index une fois via `oma docs verify --json` -> signaler le mode, les compteurs par type et les pointeurs vers `docs/generated/doc-refs.json` / `url-drift.json`.

**Règles :** n’appliquer un patch sync que si la demande le couvre ou si l’utilisateur l’approuve. Les modes `i18n` et `lint` ne font que signaler : `oma-translation` corrige les traductions, et seulement quand les modifications sont autorisées. Ne jamais modifier `.agents/` (SSOT). Si `oma docs` manque, afficher une indication d’installation et quitter ; ne pas revenir à des grep manuels.

**Fichiers lus :** Markdown cible (`**/*.{md,mdx}` ou glob demandé), `git diff` pour les `changedFiles` du mode sync.
**Fichiers écrits :** `docs/generated/doc-refs.json` (régénéré par verify), `docs/generated/url-drift.json` (si le contrôle URL s’exécute), patches approuvés (en mode sync).

**Quand l’utiliser :** vérifier que la documentation correspond au code (chemins, commandes CLI, clés de configuration, variables d’environnement) ou proposer des patches après un changement de code.

---

### /recap

**Description :** Récapituler le travail quotidien ou périodique via `oma-recap`. Le workflow résout une date ou une fenêtre en langage naturel, invoque `oma recap --json` sur les historiques de plusieurs outils IA (Grok, Claude, Codex, Qwen, Cursor, Antigravity), délègue l’analyse des thèmes et le formatage Markdown à la compétence, puis fournit un TL;DR et le chemin enregistré. Il s’exécute inline, sans sous-agent ; tous les fournisseurs invoquent directement `oma recap`.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/recap`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :** détecter le mode et résoudre la fenêtre (`daily` par défaut avec aujourd’hui ; `period` pour une période calendaire comme « this week » ou glissante comme « 지난 7일 ») -> extraire un filtre `--tool` uniquement si l’utilisateur nomme explicitement des outils (`grok, claude, codex, qwen, cursor, antigravity`) -> exécuter `oma recap --json` (daily : `--date YYYY-MM-DD` ; période calendaire ou plage de dates : `--since` / `--until` ; période glissante : `--window 7d` / `30d`) -> synthétiser et enregistrer selon le contrat de la compétence (seuil de thème de 15 minutes, modèle quotidien ou multi-jours) -> fournir un TL;DR en 3 points et le chemin de sauvegarde.

**Règles :** ne jamais modifier `.agents/` (SSOT). Ne jamais traduire automatiquement les termes techniques (noms de projet, noms d’outils, flags CLI) dans le récapitulatif enregistré. Ne pas fabriquer de récapitulatif si aucune source n’est disponible.

**Fichiers lus :** historiques de conversations des outils IA (via `oma recap`).
**Fichiers écrits :** `.agents/results/recap/{date}.md` ou `.agents/results/recap/{start}~{end}.md`.

**Quand l’utiliser :** résumer ce qui a été fait avec les outils IA sur une journée ou une période (semaine/mois), éventuellement filtré par outil.

---

### /stack-set

**Description :** Détecter automatiquement la stack du projet et générer les références propres au langage pour la compétence de domaine résolue. Les manifestes backend routent vers `oma-backend` ; les stacks mobiles (Swift/iOS via `Package.swift`/`.xcodeproj`, Kotlin/Android via `settings.gradle.kts`, Flutter via `pubspec.yaml`, React Native via `package.json` + react-native) routent vers `oma-mobile` ; les manifestes frontend (Angular, Next.js, React, Vue, Svelte) routent vers `oma-frontend`. Lorsque plusieurs domaines sont détectés et que la demande n’en nomme aucun, le workflow demande lequel configurer.

**Mots-clés de déclenchement :** aucun (exclu de la détection automatique).

<!-- oma-docs:ignore-start -->
**Étapes :** détecter (`oma stack detect --json` lit les manifestes de chaque dossier) -> présenter (afficher chaque partie et ne demander que ce qui est incertain) -> générer (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` avec 8 motifs obligatoires et, pour le backend, `stack/api-template.*` ; une stack mobile conserve son snippet de service API ou de repository dans `stack/snippets.md`) -> vérifier.
<!-- oma-docs:ignore-end -->

**Sortie :** fichiers dans le répertoire `stack/` de la compétence de domaine résolue (par exemple `.agents/skills/oma-backend/stack/` ou `.agents/skills/oma-mobile/stack/`). Ne modifie ni SKILL.md ni `resources/`.

---

### /video

**Description :** Piloter la compétence `oma-video` de bout en bout : brief → script → narration → visuels → sous-titres → render-spec → compositeur HyperFrames géré (ou MoneyPrinterTurbo). Le workflow crée un répertoire de run reproductible et n’émet un vrai `.mp4` qu’après réussite du compositeur et des contrôles ffprobe. La configuration des fournisseurs est optionnelle pour les fallbacks d’assets pris en charge ; une panne du compositeur ou de la toolchain reste un échec. Le workflow s’exécute inline, sans sous-agent.

**Mots-clés de déclenchement :** aucun. Lancez-le avec `/video`. Le hook de mots-clés n’ouvre pas ce workflow à partir d’une phrase.

**Étapes :**
1. **Résoudre le brief et le mode :** choisir `shorts` (9:16), `explainer` (16:9) ou `demo` (un enregistrement d’écran réalisé par un humain, fourni avec `--capture`) ; appliquer les valeurs du mode, surchargeables par les flags.
2. **Composer le script :** L’agent écrit les scènes et la narration et les transmet avec `--script <path>`. Sans ce fichier, la CLI construit un plan déterministe à partir du brief. Elle n’appelle aucun LLM.
3. **Synthétiser les assets :** narration via `oma-voice`, visuels via `oma-image` par défaut, alignement des sous-titres sans clé et, pour `demo`, l’enregistrement humain ingéré. Une frame `oma-slide` n’est utilisée que pour une scène dont `visual.ref` désigne un répertoire de deck existant ; les visuels stock (Pexels) sont sollicités avec `--visual stock` lorsque leur clé est définie. `--source web --url` n’ajoute que l’URL comme contexte ; le CLI n’ouvre ni n’enregistre de navigateur. Chaque fournisseur se rabat sur un fallback déterministe.
4. **Construire le render-spec :** écrire `render-spec.json` (frontière de déterminisme) et les assets dans le répertoire du run.
5. **Rendre :** lancer le projet HyperFrames géré (ou MoneyPrinterTurbo) comme sous-processus. Une panne normale du compositeur ou de la toolchain échoue le run ; le placeholder déterministe n’est disponible que par le chemin explicite de test/mock (`OMA_VIDEO_MOCK=1`). Un run `demo` a besoin de `--polish` pour faire passer la capture par la composition `Demo`, où les informations personnelles sont masquées ; sans cette option, le MP4 de sortie est la capture brute, non masquée.

**Sortie :** répertoire de run `.agents/results/videos/{timestamp}-{shortid}-{mode}/` avec `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4` et `manifest.json`. Voir le [guide de génération vidéo](../guide/video-generation.md).

---

### /schedule

**Description :** Enregistrer et gérer des jobs d’agents planifiés avec les commandes `oma schedule <action>`. Les jobs résident dans un registre global (`~/.oma/schedule/`) et utilisent le planificateur natif du système (launchd sur macOS, timers systemd utilisateur sur Linux, schtasks sur Windows, crontab comme fallback POSIX). Chaque exécution réintègre le harnais via `oma agent spawn`.

**Mots-clés de déclenchement :** aucun (workflow invoqué par slash pour les jobs temporels `oma schedule <action>`).

**Étapes :** résoudre l’intention (add / list / remove / sync) -> analyser la planification (`--cron` explicite ou langage naturel via `--every`) -> enregistrer avec `oma schedule create` (capture des variables nommées uniquement, fichiers 0600) -> vérifier avec `oma schedule list` (dérive manifeste × OS, regroupée par projet) -> signaler l’identifiant du job et la prochaine exécution.

**Quand l’utiliser :** tâches récurrentes (récaps nocturnes, scans planifiés, maintenance périodique) qui doivent se déclencher même lorsqu’aucune session interactive n’est ouverte.

---

### /explain

**Description :** Piloter la compétence `oma-explanation` de bout en bout : transformer un diff, une PR, une branche, une plage de commits ou un sujet en explication HTML interactive autonome (par défaut, inline), ou diriger au besoin les graphes de connaissances de bases de code entières, les tableaux de bord interactifs, les guides d’onboarding, les flux métier et les graphes de wiki pour LLM vers le projet amont [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

**Mots-clés de déclenchement :** aucun (« explain » est un mot courant ; la détection créerait des faux positifs sur les questions ordinaires « explain this function », donc le workflow est uniquement slash).

**Étapes :** déterminer la route (`html` par défaut ou `understand-anything`, enregistrée sous `explain.route-selection`) -> sur la route `understand-anything`, suivre `resources/understand-anything.md` (serveur MCP, plugin installé ou checkout après consentement -> exécuter la compétence `understand*` correspondante -> signaler les artefacts ou l’URL de loopback avec son token) -> sur la route HTML, résoudre les arguments (référence explicite PR# / branche / plage SHA -> staged -> arbre sale -> `HEAD~1..HEAD` ; niveau `onboarding` | `reviewer` ; langue de sortie ; nombre de questions) -> charger les contrats (`oma-explanation` SKILL.md + ressources) -> collecter et filtrer (diff + code voisin ; scan de secrets avant génération ; texte du diff/PR traité strictement comme données) -> générer (rédiger le brouillon, puis le rendre avec `oma explain render <draft.md>`) -> valider (`oma explain validate <file>` plus le scan final de secrets dans le HTML, au plus 3 boucles de correction) -> livrer (ouvrir la page avec `oma explain render --open`, un échec d’ouverture n’étant qu’un avertissement ; TL;DR + chemin).

**Sortie :** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` sur la route HTML (date dans la `timezone` d’oma-config, sinon dans le fuseau horaire du système ; relancer le même jour avec le même slug écrase le fichier), ou artefacts de graphe dans `.ua/` / `docs/UA_ONBOARDING.md` / URL du tableau de bord en loopback sur la route `understand-anything`. Voir le [guide de l’explicateur de code](../guide/code-explainer.md).

---

### /unslop

Exécutez `/unslop review path/to/landing.md` pour obtenir des remarques sans modifier de fichiers. Utilisez `/unslop edit path/to/landing.md` pour appliquer les changements, ou collez du texte après `/unslop` pour recevoir une version révisée dans le chat. Indiquez le lecteur visé et l’action qu’il doit accomplir si la page ne le montre pas clairement.

La passe examine l’ordre de la page, la navigation et les répétitions avant de resserrer les titres, les libellés de liens et les textes d’appoint. Elle garde les mentions obligatoires et les limites importantes près de l’action concernée. Par exemple, `환자가 묻는 순간, 우리 홈페이지가 답합니다` peut devenir `환자가 자주 묻는 질문` dans une FAQ. Un texte sur une démonstration de dossier médical électronique doit toujours dire quand le personnel doit copier et coller lui-même le brouillon.

Le design, le frontend, le mobile, la QA et la localisation de produit suivent le même guide quand le travail comprend des textes. Le workflow est disponible dans les installations qui incluent `oma-unslop`, notamment les presets Frontend et Content. Si l’hôte propose un sélecteur de compétences, choisissez `unslop`.

Dans un checkout du code source d’OMA, `oma skill eval --skill oma-unslop --live` exécute les cas rédactionnels synthétiques avec un agent d’évaluation configuré. La CI vérifie la notation des fixtures et la découverte du workflow sans appeler de modèle.

---

## Compétences et workflows

| Aspect | Compétences | Workflows |
|--------|--------|-----------|
| **Ce que c’est** | Expertise d’agent (ce qu’un agent sait) | Processus orchestrés (comment les agents collaborent) |
| **Emplacement** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Activation** | L’hôte fait correspondre le nom de la compétence et, sur la plupart des hôtes, la description ; l’injecteur de compétences peut ajouter des indications | Commande slash. `oma-mode`, `ultrawork` et `work` démarrent aussi lorsqu’une phrase appelle le mode par son nom |
| **Périmètre** | Exécution dans un seul domaine | Plusieurs étapes, souvent plusieurs agents |
| **Exemples** | « Build a React component » | « Plan the feature -> build -> review -> commit » |

---

## Détection automatique : fonctionnement

### Le système de hooks

oh-my-agent utilise un hook `UserPromptSubmit` exécuté avant le traitement de chaque message utilisateur. Les réglages du fournisseur enregistrent une seule entrée `<hookDir>/oma-hook.sh --vendor <v> --event <e>` qui route vers `oma hook run`, où la chaîne de handlers s’exécute dans le processus. Elle comprend :

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, intégré au binaire `oma`) : la table `workflows` ne route par mots-clés que `oma-mode`, `ultrawork` et `work`, et uniquement par le nom explicite de chaque mode. Les indications de compétences par mots-clés se trouvent dans le même fichier.
2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`) : logique TypeScript qui cherche ces noms dans l’entrée de l’utilisateur et injecte le contexte d’activation du workflow. À côté, `workflow-call.ts` distingue l’appel d’un mode de la simple mention de son nom.
3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`) : s’exécute sur `Stop` et impose l’exécution persistante : tant qu’un fichier d’état est actif, il renvoie l’agent au travail.

### Flux de détection

1. L’utilisateur saisit un prompt.
2. Le hook vérifie si le prompt commence par une `/command` (si c’est le cas, il ignore l’injection par mots-clés ; la commande charge le workflow). Une commande slash persistante écrit tout de même le fichier d’état de ce mode.
3. Le hook assainit l’entrée (retire les blocs de code, chaînes entre guillemets et blocs d’écho système collés), puis parcourt les listes de mots-clés `workflows` de `.agents/hooks/core/triggers.json`. Ces listes ne contiennent que les noms explicites d’`oma-mode`, `ultrawork` et `work`.
4. Lorsqu’il y a correspondance, vérifier si l’entrée correspond à un motif informatif.
5. Si l’entrée est informative (par exemple « what is ultrawork? »), la filtrer : aucun workflow ne se déclenche.
6. Si la phrase appelle le mode (« use ultrawork for this », « work 모드로 고쳐줘 »), injecter `[OMA WORKFLOW: {workflow-name}]` et demander à l’agent de démarrer immédiatement ce workflow. Une phrase qui ne fait que mentionner le nom (« ultrawork is slow », « Add a work mode toggle ») ne déclenche rien. Lorsque plusieurs noms sont appelés, le plus long l’emporte, puis celui qui apparaît en premier.
7. Ce même appel écrit le fichier d’état du mode persistant. Nommer le mode dans une courte question le démarre tout de même (`ultrawork로 해줄래?`). Une question sur le mode (`What is ultrawork?`) ne le démarre pas.
8. L’agent lit la balise injectée et charge le fichier correspondant dans `.agents/skills/{name}/SKILL.md`.

### Convention des sections de langue

`.agents/hooks/core/triggers.json` utilise une structure par langue pour `keywords` et `informationalPatterns` :

| Section | Comportement |
|---------|--------------|
| `*` | Universel. S’utilise pour l’anglais (lingua franca) et les tokens réellement translingues (par exemple le nom de workflow `"ultrawork"`). |
| `en` | Anglais. Fonctionnellement équivalent à `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Formulations propres à la langue. |

Toutes les sections sont toujours chargées : les utilisateurs écrivent leurs prompts dans la langue dans laquelle ils pensent, et le réglage `language` de `.agents/oma-config.yaml` ne contrôle que la langue des réponses. Un mot-clé écrit dans une langue ne peut correspondre qu’à un prompt contenant ce système d’écriture, si bien que la fusion de toutes les sections ne peut pas se déclencher sur des prompts sans rapport.

Les limites de mots dépendent uniquement du mot-clé lui-même, jamais de `language` : les mots-clés ASCII ne correspondent qu’à des mots entiers (« work » ne correspond donc pas à « network », ni « ulw » à un identifiant plus long), tandis que les mots-clés contenant du texte non ASCII correspondent comme sous-chaînes, parce que les particules CJK se collent directement au mot (« 디버그해줘 »). Si un tel mot-clé commence par un mot ASCII, ce côté garde sa limite : « work 모드 » n’est pas trouvé dans « network 모드 ».

### Filtrage des motifs informatifs

La section `informationalPatterns` de `.agents/hooks/core/triggers.json` définit les phrases qui indiquent une question plutôt qu’une commande. Le hook les vérifie dans une fenêtre de 60 caractères autour de chaque correspondance potentielle :

| Section | Exemples de motifs |
|---------|--------------------|
| `*` (anglais universel) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Si l’entrée correspond à la fois à un nom de mode explicite et à un motif informatif, le motif informatif est prioritaire et aucun workflow ne se déclenche. C’est ce qui bloque par exemple :
- `"what is ultrawork?"` : `what is` dans `*` bloque le mot-clé `ultrawork` ;
- `"ultrawork 트리거 해주면 되나요?"` : `트리거` dans `ko` bloque le mot-clé `ultrawork`.

### Workflows que le hook de mots-clés n’ouvre pas

Tous les workflows autres que `oma-mode`, `ultrawork` et `work` se lancent par leur commande slash. Le fichier de procédure se trouve dans `.agents/skills/{name}/SKILL.md` (avec `disable-model-invocation: true` et `metadata.oma-kind: workflow`). `/explain` reste uniquement slash parce que « explain » est un mot courant. Les indications de compétences par mots-clés du même fichier sont distinctes et injectent toujours le contexte des compétences.

---

## Mécanique du mode persistant {#persistent-mode-mechanics}

### Fichiers d’état

Les workflows persistants (oma-mode, ultrawork, work) créent des fichiers d’état dans `.agents/state/` lorsqu’ils sont invoqués explicitement (voir [Workflows persistants](#persistent-workflows)) :

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` est l’identifiant de session de l’hôte : des sessions concurrentes ne partagent donc pas de fichier. Un fichier consigne le nom du workflow, l’identifiant de session, l’heure d’activation, la dernière activité et le compteur de renforcement, ainsi que le contrat d’objectif après `oma goal set`. La progression des phases est conservée dans des fichiers mémoire comme `session-ultrawork-*.md`, pas ici.

### Renforcement

Tant qu’un workflow persistant est actif, le hook `persistent-mode.ts` bloque un arrêt et répond par `[OMA PERSISTENT MODE: {workflow-name}]` : relire le workflow et reprendre à la première étape sans résultat. Après 5 blocages sans message de votre part, il laisse la session s’arrêter et enregistre le workflow comme échoué.

Il ne bloque pas et ne compte pas tant que la session attend : ses sous-agents ou ses commandes en arrière-plan tournent encore, elle s’est programmé un réveil unique, vous lui avez demandé d’attendre, ou elle s’exécute [dans Orca](./parallel-execution.md#inside-orca), où les workers sont des sessions à part entière.

### Contrat d’objectif (porte d’arrêt et budget optionnels)

`oma goal set` attache un contrat de fin mécanique à un workflow persistant actif :

- `--gate typecheck|test|lint` : le hook Stop autorise la fin de session **uniquement si le script package.json correspondant passe** (exécuté comme tableau argv, sans shell ; les commandes libres sont rejetées). En cas d’échec, il bloque avec la fin de la sortie ; échecs et timeouts comptent vers la limite de renforcement afin qu’une porte rouge ne puisse pas bloquer indéfiniment. Une porte qui passe termine le workflow où qu’il en soit ; fixez-la donc vers la fin. `/work` et `/ultrawork` le font à leur dernière étape, avec `typecheck` ou `lint`, si le projet possède ce script et qu’il passe.
- `--budget-minutes <n>` : budget d’horloge depuis l’activation. Au dépassement, le workflow est désactivé et un arrêt partiel honnête est autorisé, consigné dans la trace d’événements de session.
- `--end partial|failed --reason <text>` : termine une exécution qu’une limite ou une autorisation manquante a arrêtée avant la fin. Le prochain arrêt termine le workflow sans exécuter de porte et l’enregistre comme échoué, avec le motif. `/work` et `/ultrawork` le font à leur dernière étape.

Avant qu’une porte qui passe ou `--end` ne termine le workflow, le hook demande une fois les décisions que l’exécution n’a pas enregistrées, par exemple le verdict d’un tour de revue. Les reçus d’exécution montrent lesquelles étaient attendues. Ce qui manque encore à l’arrêt suivant figure dans le journal d’événements de la session sous `decision.missing`.

Sans contrat, le mode persistant se comporte comme décrit ci-dessus ; le contrat est opt-in. Voir `goal set` dans la [référence des commandes CLI](../cli-interfaces/commands.md#goal-set).

### Désactivation

Pour désactiver un workflow persistant, envoyer « stop », « cancel », « workflow done » ou la même chose dans une langue prise en charge, seul ou suivi d’une dernière étape (« stop and commit »). « Stop the dev server » demande autre chose et laisse le workflow actif. « Wait », « hold on » ou « pause » ne le suspend que jusqu’au message suivant. La désactivation :
1. supprime le fichier d’état dans `.agents/state/` ;
2. laisse de nouveau la session s’arrêter ;
3. revient au fonctionnement normal.

Le workflow peut aussi se terminer naturellement lorsque toutes les étapes sont achevées et que la dernière porte passe. Lorsqu’une porte `goal set` est configurée, sa réussite désactive automatiquement le workflow.

---

## Séquences de workflows typiques {#typical-workflow-sequences}

| Objectif | Séquence |
|----------|----------|
| Fonctionnalité dans un seul domaine | Décrire la tâche → compétence concernée → implémentation → vérification ciblée |
| Objectif confié de bout en bout | `/oma-mode` → sélection de la route → poursuite jusqu’à ce que la condition de fin soit remplie → rapport |
| Projet complexe multi-domaines | `/work` → planification PM → revue dans le périmètre autorisé → lancement des agents → revues QA → correction des problèmes → rapport |
| Exécution d’un plan arrêté | `/plan` → découpage des tâches → `/work` → résolution des dépendances → lancement des tâches indépendantes → vérification de chaque tâche → rapport |
| Livraison de qualité maximale | `/ultrawork` → PLAN (plan + 2 revues) → IMPL → VERIFY (3 revues) → REFINE (3 revues + nettoyage) → SHIP (2 revues) ; seules les revues utiles au changement ont lieu |
| Investigation de bug | `/debug` → reproduction → cause profonde → correction minimale → test de régression → recherche de motifs similaires |
| Pipeline du design à l’implémentation | `/brainstorm` → document de design → `/plan` → découpage des tâches → `/work` → implémentation parallèle → `/review` → `/scm` |
| Mise en place d’un nouveau code source | `/deepinit` → AGENTS.md |

---

## Voir aussi {#see-also}

- [Exécution parallèle](./parallel-execution.md) : `oma agent spawn` et la surveillance
- [Structure du projet](./project-structure.md) : emplacement de l’état des workflows et des fichiers mémoire
- [`oma goal set`](../cli-interfaces/commands.md#goal-set) : porte d’arrêt et budget des workflows persistants
- [Guide de projet multi-agents](../guide/multi-agent-project.md)
- [Dépannage](../guide/troubleshooting.md)
- [Glossaire](../getting-started/glossary.md)
