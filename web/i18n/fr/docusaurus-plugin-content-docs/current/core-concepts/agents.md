---
title: Agents
description: Référence du catalogue de compétences d’OMA (généré depuis SKILL.md), des rôles de dispatch, des définitions d’agents et de leurs projections natives, des règles propres à chaque compétence, de l’autorisation et de la clarification, des règles de périmètre, de la stratégie de workspace, de la boucle de revue de l’orchestration et de la mémoire d’exécution.
---

# Agents

OMA sépare les [compétences](../getting-started/glossary.md#skill), les rôles de dispatch et les [définitions d’agents](../getting-started/glossary.md#agent-definition). Une compétence route et charge les indications du domaine ; un rôle canonique est l’identité runtime utilisée pour le dispatch ; une définition suivie dans le dépôt donne au sous-agent une persona propre au fournisseur. Ces couches se recouvrent volontairement : utilisez la limite de la tâche et les critères d’acceptation pour décider si une seule compétence suffit.

---

## Catalogue des compétences {#skill-catalog}

Ce tableau est la liste de référence des compétences installées. Il est généré à partir du frontmatter de chaque `.agents/skills/<name>/SKILL.md` par `cli/scripts/generate-skill-catalog.mjs` ; exécutez le script avec `--check` pour détecter une dérive. La section `## References` du SKILL.md de chaque compétence liste ses fichiers de ressources et indique quand les lire.

<!-- oma:generated skill-catalog:start -->
<!-- Generated from SKILL.md frontmatter under .agents/skills by cli/scripts/generate-skill-catalog.mjs. Do not edit this block by hand. -->

| Skill | Use it for |
|---|---|
| [`oma-academic-writing`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-academic-writing/SKILL.md) | Draft and revise academic prose against a rubric, evidence, and citation requirements. Use for essays, reports, literature reviews, or academic style audits. |
| [`oma-architecture`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-architecture/SKILL.md) | Evaluate system boundaries and architectural tradeoffs. Use for architecture decisions, design reviews, and ADRs. |
| [`oma-backend`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-backend/SKILL.md) | Implement server APIs, authentication, and application data access. Schema modeling and query tuning use oma-db. |
| [`oma-brainstorm`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-brainstorm/SKILL.md) | Explore goals, constraints, and alternative approaches before choosing a design. Use when the user requests ideation or design exploration. |
| [`oma-db`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-db/SKILL.md) | Design schemas and migrations, tune queries, or plan vector retrieval and database operations. Application API implementation uses oma-backend. |
| [`oma-debug`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-debug/SKILL.md) | Diagnose a reproducible failure, fix its cause, and verify the regression. Use for crashes, incorrect behavior, and failing tests. |
| [`oma-design`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-design/SKILL.md) | Define or review a visual system, DESIGN.md, or redesign direction. Use for typography, layout, color, motion, and interaction design decisions. |
| [`oma-dev-workflow`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-dev-workflow/SKILL.md) | Configure development tasks, git hooks, CI/CD, or release automation. Use when creating or fixing a repository development workflow. |
| [`oma-docs`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-docs/SKILL.md) | Check documentation references, sync docs to code changes, and detect translation drift. Use for documentation maintenance in a repository. |
| [`oma-explanation`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-explanation/SKILL.md) | Create an offline HTML explanation of a code change (diff, PR, branch) or topic, or route codebase knowledge-graph, interactive dashboard, onboarding, domain-flow, and wiki-graph requests to Understand-Anything. |
| [`oma-frontend`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-frontend/SKILL.md) | Implement or modify web UI in React, Next.js, or Angular. Use for components, pages, styles, forms, and frontend state or data flows. |
| [`oma-hwp`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-hwp/SKILL.md) | Read HWP, HWPX, HWPML, DOCX, XLSX, and PPTX files as Markdown with kordoc: text, tables, images. Reads only, never creates or edits these files; a PPTX that is to become a deck belongs to oma-slide. |
| [`oma-image`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-image/SKILL.md) | Generate raster images, reference-guided variations, or one described change to a picture through the OMA image CLI. Use for image assets or vendor comparisons; masks, crops, and resizing use an editor. |
| [`oma-market`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-market/SKILL.md) | Research customer pain points, trends, and competitors through the OMA market engine. Use for market discovery or voice-of-customer analysis. |
| [`oma-mobile`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-mobile/SKILL.md) | Implement Flutter, React Native, native Swift, or native Kotlin Android apps. Use for mobile screens, widgets, platform integrations, and application data flows. |
| [`oma-observability`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-observability/SKILL.md) | Design or troubleshoot telemetry, SLOs, and incident diagnostics. Route to the relevant signal, system boundary, or vendor guide. |
| [`oma-orchestration`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-orchestration/SKILL.md) | Dispatch and supervise parallel specialist agents with durable task state. Use for automated multi-agent execution, to coordinate agents step by step, or to hand a task to a named vendor or model. |
| [`oma-pdf`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-pdf/SKILL.md) | Extract PDF text, headings, tables, and images into Markdown with opendataloader-pdf; Korean and English scans with kordoc. Use for PDF parsing, not PDF layout creation. |
| [`oma-pm`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-pm/SKILL.md) | Turn product requirements into scoped tasks with dependencies and acceptance criteria. Use for implementation planning and prioritization. |
| [`oma-qa`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-qa/SKILL.md) | Review changes for correctness, security, accessibility, and performance. Use for scoped quality reviews or verification plans; bug fixes use oma-debug. |
| [`oma-recap`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-recap/SKILL.md) | Summarize AI conversation histories for a specified date or period. Use for daily work recaps and cross-tool activity summaries. |
| [`oma-refactor`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-refactor/SKILL.md) | Restructure existing code while preserving observable behavior. Use for targeted technical debt or hotspot work with characterization tests. |
| [`oma-scholar`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-scholar/SKILL.md) | Search academic literature and generate, validate, or compare Knows paper sidecars. Use for claim/evidence analysis and literature synthesis. |
| [`oma-scm`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-scm/SKILL.md) | Manage Git branches, merges, conflicts, commits, and release baselines. Use for repository history and change-management operations. |
| [`oma-search`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-search/SKILL.md) | Find external documentation, web sources, or remote code with citations. Local code navigation uses the configured code tools. |
| [`oma-security`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-security/SKILL.md) | Check application source, agent skills, MCP components, leaked keys, packages, and images for security problems, validate findings, and configure scan gates. Penetration tests of a scoped web test deployment run only on a user-supplied, reviewed runtime platform. Use oma-qa for broad quality reviews and domain skills for remediation. |
| [`oma-skill-creation`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-skill-creation/SKILL.md) | Create or revise OMA skills and their references. Use for skill routing, execution contracts, conditional loading, and authoring validation. |
| [`oma-slide`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-slide/SKILL.md) | Create, import, revise, or export presentation decks through the OMA slide CLI or the ppt-master route. Use for HTML slides, editable PPTX, and PDF, PNG, or PPTX deck delivery. |
| [`oma-tf-infra`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-tf-infra/SKILL.md) | Create or review Terraform infrastructure and plans. Use for cloud resources, IAM, networking, state management, and infrastructure changes. |
| [`oma-translation`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-translation/SKILL.md) | Translate or revise localized UI strings and prose while preserving meaning, terminology, placeholders, and structure. |
| [`oma-unslop`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-unslop/SKILL.md) | Review or tighten copy for product screens, landing pages, and prose. Check page hierarchy, repetitive phrasing, and defensive copy against the audience and next action. |
| [`oma-video`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-video/SKILL.md) | Create videos through the OMA video CLI, or analyze and edit existing clips with media tools. Use for frame extraction, visual analysis, silence cuts, dubbing assembly, sound effects, scripts, and composition; audio-only work uses oma-voice. |
| [`oma-voice`](https://github.com/first-fluke/oh-my-agent/blob/main/.agents/skills/oma-voice/SKILL.md) | Generate or transcribe speech with Voicebox or VoiceStudio, or process existing audio locally. Use for narration, transcripts, timed speech, and loudness conversion; video editing uses oma-video. |
<!-- oma:generated skill-catalog:end -->

---

## Rôles de dispatch {#dispatch-roles}

Le runtime effectue le dispatch par rôle canonique. Chaque rôle possède une définition suivie dans le dépôt sous `.agents/agents/`, dont le frontmatter `skills:` nomme les compétences qu’elle charge. La première compétence listée est responsable de la tâche.

| Rôle | Fichier de définition | Également accepté | Compétences |
|------|-----------------------|-------------------|--------|
| `pm` | `pm-planner.md` | `pm-planner` | oma-pm |
| `architecture` | `architecture-reviewer.md` | `architecture-reviewer` | oma-architecture |
| `design` | `design-reviewer.md` | `design-reviewer` | oma-design |
| `qa` | `qa-reviewer.md` | `qa-reviewer` | oma-qa |
| `judge` | `judge.md` | | aucun : `/oma-mode` lui transmet `judge-protocol.md` |
| `engineer` | `engineer.md` | | aucune : la consigne les nomme |
| `backend` | `backend-engineer.md` | `backend-engineer` | oma-backend |
| `frontend` | `frontend-engineer.md` | `frontend-engineer` | oma-frontend, oma-design |
| `mobile` | `mobile-engineer.md` | `mobile-engineer` | oma-mobile |
| `db` | `db-engineer.md` | `db-engineer` | oma-db |
| `debug` | `debug-investigator.md` | `debug-investigator` | oma-debug |
| `refactor` | `refactor-engineer.md` | `refactor-engineer` | oma-refactor |
| `docs` | `docs-curator.md` | `docs-curator` | oma-docs |
| `tf-infra` | `tf-infra-engineer.md` | `tf-infra-engineer` | oma-tf-infra |
| `explore` | `research-explorer.md` | `research-explorer`, `explorer` | oma-search, oma-market, oma-scholar |

Un suffixe final `-agent` est également accepté (`qa-agent` se résout en `qa`).

### Fichiers d’agents natifs {#native-agent-files}

Les définitions d’agents sous `.agents/agents/` sont la source de vérité. OMA les projette vers des fichiers natifs du fournisseur pour les runtimes qui prennent en charge les sous-agents personnalisés :

| Runtime | Fichiers d’agents natifs |
|---------|--------------------------|
| Claude Code | `.claude/agents/<name>.md` |
| Codex CLI | `.codex/agents/<name>.toml` |
| Cursor | `.cursor/agents/`, et `.grok/agents/` pour son nouveau programme de terminal (Grok Build 2) |
| OpenCode | `.opencode/agents/` |
| Kiro | `.kiro/agents/` |
| Grok | `.grok/agents/` |
| CommandCode | `.commandcode/agents/` |
| Qwen Code | `.qwen/agents/` |

pi n’a pas de système de fichiers d’agents : `oma agent spawn` intègre donc la persona de la définition directement dans le prompt. Les fichiers générés sont rafraîchis par `oma link`, `oma install` et `oma update`.

### Dispatch d’un rôle {#how-a-role-is-dispatched}

Lorsqu’un workflow associe un agent au même fournisseur que le runtime courant, il utilise d’abord le fichier d’agent natif de ce runtime. Les tâches inter-fournisseurs se rabattent sur `oma agent spawn`.

```mermaid
flowchart TD
    task["Agent task"] --> resolve["Resolve the target vendor from oma-config"]
    resolve --> free{"model_preset: free?"}
    free -->|yes| spawn["oma agent spawn"]
    free -->|no| same{"Target vendor is the current runtime and a native path is verified?"}
    same -->|yes| native["Native subagent file"]
    same -->|no| spawn
```

> **Dispatch du modèle par agent :** le fournisseur, le modèle et l’effort de chaque rôle proviennent de `.agents/oma-config.yaml`. Avec `model_preset: auto`, valeur par défaut des nouvelles installations, les rôles sans surcharge `agents:` suivent les réglages natifs d’agent et de modèle du runtime courant ; `model_preset: free` passe toujours par `oma agent spawn`. Voir [Modèles par agent](../guide/per-agent-models.md) pour la configuration et [`oma doctor --profile`](../cli-interfaces/commands.md#doctor) pour inspecter la matrice active.

---

## Catégories de compétences {#agent-categories}

| Catégorie | Compétences | Responsabilité |
|----------|--------|----------------|
| **Idéation** | oma-brainstorm | Explorer des idées, proposer des approches et produire des documents de conception |
| **Architecture** | oma-architecture | Frontières système/module/service, analyses ADR/ATAM/CBAM et décisions de compromis |
| **Planification** | oma-pm | Décomposer les exigences, découper les tâches, définir les contrats d’API et attribuer les priorités |
| **Implémentation** | oma-frontend, oma-backend, oma-mobile, oma-db | Écrire du code dans les domaines respectifs |
| **Design** | oma-design | Systèmes de design, DESIGN.md, tokens, typographie, couleurs, animations et accessibilité |
| **Infrastructure** | oma-tf-infra | Provisionnement Terraform multi-cloud, IAM, optimisation des coûts et policy-as-code |
| **DevOps** | oma-dev-workflow | Task runner mise, CI/CD, migrations, coordination des releases et automatisation de monorepo |
| **Observabilité** | oma-observability | Pipelines d’observabilité, routage de traçabilité, signaux MELT+P (metrics/logs/traces/profiles/cost/audit/privacy), SLO, investigation d’incidents et réglage du transport |
| **Qualité** | oma-qa | Audit de sécurité (OWASP), performance, accessibilité (WCAG) et revue de qualité du code |
| **Débogage** | oma-debug | Reproduction de bugs, analyse de cause profonde, corrections minimales et tests de régression |
| **Localisation** | oma-translation | Traduction contextuelle préservant le ton, le registre et les termes du domaine |
| **Coordination** | oma-orchestration | Orchestration multi-agents automatisée ; règles de coordination partagées et coordination manuelle étape par étape |
| **Git** | oma-scm | Génération de Conventional Commits et découpage de commits par fonctionnalité |
| **Recherche et récupération** | oma-search | Routeur de recherche pour les sources externes avec citations (docs Context7, fournisseurs web, code distant `gh`/`glab`, récupération d’URL connues) |
| **Rétrospective** | oma-recap | Analyse de l’historique de conversations inter-outils et résumés thématiques du travail |
| **Traitement de documents** | oma-hwp, oma-pdf | Conversion HWP, Office (DOCX/XLSX/PPTX) et PDF en Markdown pour ingestion LLM/RAG |
| **Documentation** | oma-docs | Maintenance de la documentation : références cassées, docs touchées par un diff, dérive des traductions et lint des docs traduites |
| **Explication** | oma-explanation | Explications HTML hors ligne d’un changement de code (diff, PR, branche, plage de commits) ou d’un sujet, d’un système ou d’une question |
| **Écriture académique** | oma-academic-writing, oma-scholar | Rédaction/audit de prose académique de niveau publication, et recherche, lecture critique et peer review académiques avec sidecars Knows |
| **Sécurité** | oma-security | Analyse du code source applicatif, des packages de compétences d’agents et des composants MCP (revue du code par lecture, scanners Cisco ; Deepsec ou Cloudflare `security-audit` sur demande), avec validation indépendante des constats et gates CI ; tests d’intrusion d’un déploiement web de test délimité uniquement sur une plateforme ARTEX fournie et vérifiée par l’utilisateur |
| **Refactoring** | oma-refactor | Restructuration incrémentale préservant le comportement, ciblage de hotspots, filets de tests de caractérisation et petites étapes réservées au refactoring |
| **Recherche de marché** | oma-market | Recherche de pain points, tendances, concurrents et découverte depuis les signaux communautaires, avec frameworks SWOT/Porter 5F/PESTEL choisis automatiquement selon l’intention |
| **Création de compétences** | oma-skill-creation | Création et contrôle de compétences OMA |
| **Génération de médias** | oma-image, oma-slide, oma-video, oma-voice | Images IA, decks HTML, vidéos courtes/explicatives/démonstration et TTS/STT local |

---

## Référence détaillée des agents {#detailed-agent-reference}

Ces résumés présentent le domaine et les règles clés de chaque compétence. Le SKILL.md de la compétence fait foi : sa section `## References` liste les fichiers de ressources et la condition de lecture de chacun ; cette page ne recopie donc pas ces listes.

### oma-brainstorm

**Domaine :** Idéation orientée design avant planification ou implémentation.

**Quand l’utiliser :** explorer une idée de fonctionnalité, comprendre l’intention de l’utilisateur et comparer des approches. À utiliser avant `/plan` pour les demandes complexes ou ambiguës.

**Quand NE PAS l’utiliser :** exigences claires (utiliser oma-pm), implémentation (utiliser les agents du domaine), revue de code (utiliser oma-qa).

**Règles fondamentales :**
- aucune implémentation ni planification avant l’approbation du design ;
- une question de clarification à la fois (pas de lots) ;
- comparer deux ou trois approches viables lorsque des alternatives éclairent la décision ; si les contraintes en laissent moins, expliquer pourquoi au lieu d’inventer des options ;
- présenter le design section par section, en ne tranchant que les choix importants encore ouverts ;
- appliquer YAGNI : ne concevoir que le nécessaire.

**Workflow :** le workflow `/brainstorm` se déroule en 7 étapes : Contexte, Questions, Approches (éventuellement amorcées par TRIZ-lite), Design, Revue à l’aveugle, Documentation (enregistre dans `docs/decisions/`), Transition vers `/plan`.

---

### oma-architecture

**Domaine :** Architecture logicielle/système : frontières de modules et de services, analyse des compromis, synthèse des parties prenantes et enregistrements de décisions.

**Quand l’utiliser :** choisir ou revoir une architecture système, définir les frontières module/service/propriété, comparer des options d’architecture avec des compromis explicites, enquêter sur les problèmes architecturaux (amplification des changements, dépendances cachées, APIs maladroites), prioriser les investissements d’architecture ou les refactorings, rédiger des recommandations d’architecture ou des ADR.

**Quand NE PAS l’utiliser :** systèmes visuels/de design (utiliser oma-design), planification de fonctionnalité et décomposition des tâches (utiliser oma-pm), implémentation Terraform (utiliser oma-tf-infra), diagnostic de bug (utiliser oma-debug), revue de sécurité/performance/accessibilité (utiliser oma-qa).

**Méthodologies :** routage diagnostique, comparaison design-twice, analyse de risques façon ATAM, priorisation façon CBAM, enregistrements de décisions façon ADR.

**Règles fondamentales :**
- diagnostiquer le problème architectural avant de choisir une méthode ;
- employer la méthodologie suffisante la plus légère pour la décision en cours ;
- distinguer design architectural, design UI/visuel et livraison Terraform ;
- consulter les agents parties prenantes uniquement lorsque la décision est assez transversale pour en justifier le coût ;
- privilégier la qualité de la recommandation au théâtre du consensus : consulter largement, décider explicitement ;
- chaque recommandation doit énoncer hypothèses, compromis, risques et étapes de validation ;
- tenir compte des coûts par défaut : coût d’implémentation, coût d’exploitation, complexité d’équipe, coût des changements futurs.

---

### oma-pm

**Domaine :** Gestion de produit : analyse des exigences, décomposition des tâches et contrats API.

**Quand l’utiliser :** décomposer une fonctionnalité complexe, déterminer la faisabilité, prioriser le travail et définir les contrats API.

**Règles fondamentales :**
- API-first : définir les contrats avant les tâches d’implémentation ;
- chaque tâche possède agent, titre, critères d’acceptation, priorité et dépendances ;
- minimiser les dépendances pour maximiser le parallélisme ;
- sécurité et tests font partie de chaque tâche (et non de phases séparées) ;
- chaque tâche doit être réalisable par un seul agent ;
- produire le plan JSON comme passation à l’orchestrateur ; c’est l’orchestrateur qui crée le task board et en est responsable.

**Sortie :** `.agents/results/plan-{sessionId}.json` avec des niveaux de priorité numériques (`1` = indépendant, les niveaux inférieurs s’exécutent en premier), ainsi que le rapport propre au run `result-{agentId}-{taskId}-{runId}-{sessionId}.md` dans le magasin mémoire configuré.

---

### oma-frontend

**Domaine :** UI Web en React/Next.js ou Angular avec TypeScript. Les projets React utilisent FSD-lite ; les projets Angular suivent `resources/angular-rules.md`.

**Quand l’utiliser :** interfaces, composants, logique client, styling, validation de formulaires et intégration API.

**Stack technique :**
- React + Next.js (Server Components par défaut, Client Components pour l’interactivité) ;
- TypeScript (strict) ;
- TailwindCSS v4 + shadcn/ui (primitives en lecture seule, extension par cva/wrappers) ;
- FSD-lite : racine `src/` + fonctionnalités `src/features/*/` (aucun import inter-feature).

**Bibliothèques (projets React/Next.js) :**
| Usage | Bibliothèque |
|-------|-------------|
| Dates | luxon |
| Styling | TailwindCSS v4 + shadcn/ui |
| Hooks | ahooks ou @mantine/hooks |
| Utilitaires | es-toolkit |
| Types | type-fest |
| État URL | nuqs |
| État serveur | TanStack Query (hooks générés par orval lorsqu’une spécification OpenAPI existe) |
| État client | Jotai ou Zustand, choisi selon l’intention, sans valeur par défaut (usage réduit) |
| Formulaires | @tanstack/react-form + Zod |
| Authentification | better-auth |
| Animation | motion (`motion/react`) pour les nouveaux projets |

**Règles fondamentales :**
- shadcn/ui en priorité, extension via cva, ne jamais modifier directement `components/ui/*` ;
- mapping 1:1 des design tokens, sans couleurs codées en dur ;
- proxy des requêtes : conserver une convention `proxy.ts` Next.js 16+ existante ; vérifier la version installée et le routage avant de proposer un renommage en `middleware.ts` ;
- Suivre le parcours complet de la valeur entre fichiers, du composant qui la possède à celui qui la lit : franchir 3 frontières de composants ou plus via des intermédiaires qui ne font que transmettre la valeur constitue du prop drilling. Choisir la première stratégie applicable : (1) lire l’état serveur depuis TanStack Query ou l’état URL depuis nuqs directement là où il est consommé ; (2) composer les composants avec `children` ou des slots ; (3) seulement quand la composition ne convient pas, utiliser les atomes Jotai ou Zustand du projet pour un état client réellement partagé. Ne pas déplacer l’état serveur/URL dans un store client ni exiger les trois stratégies.
- imports absolus `@/` obligatoires ;
- objectif FCP < 1 s ;
- breakpoints responsifs : 320 px, 768 px, 1024 px, 1440 px.

**Checklist de qualité :**
- accessibilité : labels ARIA, titres sémantiques, navigation clavier ;
- mobile : vérifié sur des viewports mobiles ;
- performance : pas de CLS, chargement rapide ;
- résilience : Error Boundaries et Loading Skeletons ;
- tests : logique couverte par Vitest ;
- qualité : typecheck et lint passent.

---

### oma-backend

**Domaine :** API, logique serveur, authentification et opérations de base de données.

**Quand l’utiliser :** API REST/GraphQL, code d’accès aux données et migrations nécessaires à un changement d’API, auth, logique métier serveur et jobs de fond.

**Quand NE PAS l’utiliser :** modélisation de schéma, conception d’index et optimisation de requêtes (utiliser oma-db), UI frontend (utiliser oma-frontend), code mobile (utiliser oma-mobile).

**Architecture :** Router (HTTP) -> Service (logique métier) -> Repository (accès aux données) -> Models.

**Détection de stack :** lire d’abord les manifestes (pyproject.toml, package.json, Cargo.toml, go.mod, etc.) et le code existant pour déterminer langage et framework. La référence de stack est complémentaire : `stack/` lorsqu’il existe, sinon le `variants/<language>/` correspondant. Un projet installé avec un preset choisi possède `stack/` et pas de `variants/` ; les structures plugin et source possèdent `variants/` et pas de `stack/`. Si aucun des deux cas ne s’applique, l’agent interroge l’utilisateur ou suggère `/stack-set`.

**Presets livrés :** Python (Litestar avec SQLAlchemy 2 (async) via Advanced Alchemy, modèles msgspec, authentification JWT intégrée), Node.js (NestJS + Prisma, testé avec Vitest) et Rust (Axum + SQLx). Un projet installé avec l’ancien preset FastAPI conserve FastAPI. Ces valeurs par défaut ne s’appliquent que lorsque le projet cible n’a pas de choix établi ; une modification ciblée n’autorise pas une migration de stack.

**Règles fondamentales :**
- architecture propre : aucune logique métier dans les handlers de routes ;
- valider toutes les entrées avec la bibliothèque de validation du projet ;
- requêtes paramétrées uniquement (jamais d’interpolation de chaîne SQL) ;
- JWT + Argon2id pour l’authentification (bcrypt acceptable pour la compatibilité avec l’existant) ; limiter le débit des endpoints d’authentification ;
- asynchrone lorsque c’est pris en charge et annotations de type sur toutes les signatures ;
- exceptions personnalisées via un module d’erreur centralisé ;
- stratégie de chargement ORM explicite, limites de transaction et cycle de vie sûr ;
- les commandes de vérification sont choisies dans le projet (de préférence le bloc `verify:` de `stack/stack.yaml`) et ne s’exécutent que lorsque l’utilisateur ou le workflow actif l’exige ; les contrôles non exécutés sont signalés.

<!-- oma-docs:ignore-start -->
La référence de stack contient `stack.yaml` (la déclaration structurée et le contrat `verify:` qu’exécute `oma verify agent backend`), `tech-stack.md`, `snippets.md` et `api-template.*`. `/stack-set` génère un `stack/` propre au projet à partir de la base de code détectée.
<!-- oma-docs:ignore-end -->

---

### oma-mobile

**Domaine :** Applications mobiles multiplateformes et natives (Flutter, React Native, iOS natif Swift et Android natif Kotlin).

**Quand l’utiliser :** applications mobiles natives (iOS + Android), patterns UI propres au mobile, fonctionnalités de plateforme (caméra, GPS, notifications push), architecture offline-first ; applications iOS natives Swift avec SwiftUI et `swift-openapi-generator`.

**Architecture :** Clean Architecture : domain -> data -> presentation. Pour Swift iOS : structure `App/Core/Features/Shared`. Pour Kotlin Android : `app/{ui,data,di}` + `api-client`. La logique métier ne réside jamais dans les widgets, les vues ou les composables.

**Stacks techniques :**
- Flutter/Dart : Riverpod/Bloc (gestion d’état), Dio avec intercepteurs (API), GoRouter (navigation), Material Design 3 (Android) + iOS HIG ;
- React Native : Zustand + TanStack Query (état), axios derrière des hooks TanStack Query (API) ;
- iOS natif Swift (iOS 17+) : SwiftUI + `@Observable` (framework Observation), clients API Apple `swift-openapi-generator`, structure `App/Core/Features/Shared` ;
- Android natif Kotlin (API 26+) : Jetpack Compose + Material 3, `@HiltViewModel` + `StateFlow`, clients OpenAPI Generator (`kotlin` / `jvm-ktor`) sur Ktor avec un moteur OkHttp injecté, structure `app/{ui,data,di}` + `api-client`.

**Règles fondamentales :**
- la gestion d’état est celle de la variante (Flutter : Riverpod/Bloc ; React Native : Zustand + TanStack Query ; Swift : `@MainActor @Observable` ; Kotlin : `@HiltViewModel` + `StateFlow`) ; pas de `setState` brut ni d’état ad hoc pour la logique complexe ;
- libérer les ressources selon le cycle de vie de la plateforme : contrôleurs Flutter dans `dispose()`, nettoyages d’effets React Native, `.task {}` structuré en Swift, `viewModelScope` en Kotlin ;
- utiliser le transport de la plateforme avec interception pour l’authentification, les reprises et la journalisation ; gérer proprement le mode hors ligne ;
- objectif 60 fps ; couvrir chaque plateforme sur laquelle l’application est livrée ;
- les secrets ne résident que dans un stockage sécurisé (flutter_secure_storage, Keychain, react-native-keychain, stockage adossé à l’Android Keystore) ;
- E2E pour les parcours utilisateur critiques : Maestro (Flutter, React Native, Kotlin) ou XCUITest (Swift natif) ;
- les tests et les contrôles E2E ne s’exécutent que lorsque l’utilisateur ou le workflow actif l’exige ; les builds ne s’exécutent que sur demande explicite ;
- en Swift, préférer `@Observable` à `ObservableObject` sur iOS 17+, et générer les clients API depuis des spécifications OpenAPI avec `swift-openapi-generator` ;
- en Kotlin, appeler le `*Api` généré pour les endpoints couverts par la spécification ; Ktor est une couche indépendante du moteur : le moteur OkHttp est donc injecté là où le client est construit, et `MockEngine` le remplace dans les tests.

**Variantes de plateforme :** `variants/` fournit `flutter/`, `react-native/`, `swift-ios/` et `kotlin-android/`, chacun avec `stack.yaml`, `tech-stack.md` et `snippets.md` (patterns de couche de données, d’état, d’écran et de test, y compris le snippet de service API ou de repository), ainsi que le `stack.schema.json` partagé. L’agent utilise `stack/` lorsqu’il existe et lit sinon directement le `variants/<platform>/` correspondant ; `/stack-set` écrit `stack/` à partir du projet détecté, en partant de la variante. Une compétence installée sans variante conserve son répertoire `variants/`.

---

### oma-db

**Domaine :** Architecture de bases SQL, NoSQL et vectorielles.

**Quand l’utiliser :** schéma, ERD, normalisation, index, transactions, capacité, sauvegardes, migrations, architecture vectorielle/RAG, revue d’anti-patterns et conception conforme (ISO 27001/27002/22301).

**Workflow par défaut :** Explorer (entités, patterns d’accès, volume) -> Concevoir (schéma, contraintes, transactions) -> Optimiser (index, partitionnement, archivage, anti-patterns).

**Règles fondamentales :**
- choisir d’abord le modèle, puis le moteur ;
- 3NF par défaut pour le relationnel ; documenter les compromis BASE pour le distribué ;
- documenter les trois couches de schéma : externe, conceptuelle, interne ;
- traiter l’intégrité comme une priorité : entité, domaine, référentielle, règle métier ;
- la concurrence n’est jamais implicite : définir frontières de transactions et niveaux d’isolation ;
- les bases vectorielles servent à la recherche, pas de source de vérité ;
- ne jamais traiter la recherche vectorielle comme remplacement direct de la recherche lexicale.

**Livrables requis :** résumé du schéma externe, schéma conceptuel, schéma interne, tableau des normes de données, glossaire, estimation de capacité et stratégie de sauvegarde/récupération. Pour vectoriel/RAG : politique de version des embeddings, de découpage et de recherche hybride.

---

### oma-design

**Domaine :** Systèmes visuels, `DESIGN.md` et direction de refonte : décisions de typographie, de mise en page, de couleur, d’animation et de design d’interaction.

**Quand l’utiliser :** définir ou réviser un système visuel ou une direction de design substantielle, revoir une UI existante ou affiner une direction retenue, extraire des décisions de design d’une UI existante, de captures d’écran ou de références fournies.

**Quand NE PAS l’utiliser :** implémenter l’UI applicative ou exporter des tokens propres à un framework (utiliser oma-frontend ou oma-mobile), planifier le périmètre produit (utiliser oma-pm), générer une image (utiliser oma-image), revue générale de correction ou de sécurité (utiliser oma-qa ou oma-security).

**Sélection du fournisseur :** la compétence détermine l’intention de design du projet et charge une compétence de design externe par opération via `resources/external-design-skills.md` :

| Opération | Fournisseur |
|-----------|-------------|
| Direction visuelle pour des dashboards, des panneaux d’administration, une UI de produit SaaS ou des outils internes | Interface Design |
| Revue post-implémentation de la hiérarchie, de la densité, de la cohérence ou de la finition d’une interface produit | Interface Design `design-review` |
| Autre critique d’UI existante, audit d’accessibilité ou technique, finition ou extraction de système | Impeccable |
| Autre direction artistique web nouvelle ou refonte visuelle autorisée | Taste |
| Tâche limitée à la documentation ou au contrat de tokens, sans nouveau jugement visuel | Reste en local |

**Workflow :** inspecter l’UI, les artefacts de design et le brief, et établir le périmètre, la plateforme, la stack en place, les langues, la préservation de la marque et la vérification -> sélectionner et charger le fournisseur -> appliquer le résultat à la décision ou à l’artefact demandé -> contrôler le résultat concerné avec `resources/checklist.md` et confier l’implémentation au spécialiste frontend ou mobile.

**Règles fondamentales :**
- réutiliser `.design-context.md` et `DESIGN.md` lorsqu’ils existent ; ne mettre à jour `DESIGN.md` que lorsque le système visuel change, et ne créer `.design-context.md` que lorsqu’une véritable phase de découverte éclaire la décision ;
- une correction ciblée réutilise l’UI et les tokens concernés ; elle ne nécessite pas de document de découverte ;
- pour un site ou une application existants, suivre `resources/redesign-protocol.md` et classer en Preserve ou Overhaul avant de proposer ;
- conserver la marque, le contenu, les URL, la navigation, les contrats de formulaires, l’analytics et les mentions légales existants dans le périmètre autorisé ;
- conserver les polices en place lorsqu’elles conviennent ; pour ko/ja/zh, vérifier la couverture des glyphes, le fallback, les retours à la ligne et la lisibilité des métriques ;
- WCAG AA est la cible d’accessibilité par défaut, ou celle du projet si elle est plus stricte ; les exigences de responsive, de réduction des animations et de plateforme sont transmises au fournisseur sélectionné ;
- utiliser les assets et les affirmations réels du projet ; étiqueter les concepts et les placeholders ;
- conserver la stack d’implémentation existante ; le spécialiste d’implémentation est responsable du CSS, de Tailwind, de la syntaxe de la bibliothèque de composants et des dépendances ;
- les opérations de revue seule restent en lecture seule ;
- ne poser de question que sur le choix important non résolu ; un fournisseur explicitement demandé mais indisponible est signalé, pas remplacé.

**Sortie :** la décision de design, les constats ou la passation d’implémentation demandés, avec les preuves observées, le fournisseur et l’opération sélectionnés, ainsi que les limites de capacité ou de vérification. `DESIGN.md` et `.design-context.md` ne sont écrits que lorsque les conditions ci-dessus s’appliquent. Stitch et getdesign sont des entrées facultatives.

---

### oma-tf-infra

**Domaine :** Infrastructure-as-code avec Terraform et multi-cloud.

**Quand l’utiliser :** provisionnement sur AWS/GCP/Azure/Oracle Cloud, configuration Terraform, authentification CI/CD (OIDC), CDN/load balancers/stockage/réseau, gestion de l’état et infrastructure conforme ISO.

**Détection cloud :** lire les fournisseurs Terraform et les préfixes de ressources (`google_*` = GCP, `aws_*` = AWS, `azurerm_*` = Azure, `oci_*` = Oracle Cloud). Inclut une table complète de correspondance des ressources multi-cloud.

**Règles fondamentales :**
- agnostique vis-à-vis du fournisseur : détecter le cloud depuis le contexte du projet ;
- état distant avec versionnement et verrouillage ;
- OIDC d’abord pour l’authentification CI/CD ;
- toujours planifier (plan) avant d’appliquer (apply) ;
- IAM au moindre privilège ;
- taguer tout (Environment, Project, Owner, CostCenter) ;
- aucun secret dans le code ;
- épingler les versions de tous les fournisseurs et modules ;
- pas d’auto-approve en production.

---

### oma-dev-workflow

**Domaine :** Automatisation monorepo et CI/CD.

**Quand l’utiliser :** lancer des serveurs de développement, exécuter lint/format/typecheck sur l’ensemble des applications, migrations de base de données, génération d’API, builds i18n, builds de production, optimisation CI/CD, validation pre-commit, ainsi que configuration des outils de lint, de format et de typecheck propres à chaque langage, du lint de Dockerfile et de commitlint.

**Règles fondamentales :**
- utiliser les tâches `mise run` plutôt que les commandes directes du gestionnaire de paquets ; les découvrir avec `mise tasks --all` et lire la définition d’une tâche inconnue avant de l’exécuter ;
- exécuter lint et tests sur le périmètre modifié ; la CI doit ignorer les applications inchangées ;
- valider les messages de commit avec commitlint via un hook `commit-msg` provisionné localement ; ne jamais télécharger de paquets depuis un hook Git ;
- garder les tâches de contrôle sans mutation : exposer `lint`, `format:check` et `typecheck`, et garder à part le `format` qui modifie les fichiers ;
- une validation ignorée n’est pas une réussite ; un outil de contrôle qui ne peut pas s’exécuter est signalé comme incomplet, et non remplacé par un placeholder ou un build ;
- préférer les tests hermétiques ; les tests qui nécessitent Docker ou des services externes relèvent d’une tâche d’intégration distincte, à activer explicitement, en dehors des hooks par défaut et des gates CI requis ;
- ne jamais coder de secrets en dur dans `mise.toml` ; ne jamais exécuter de tâches destructives sans confirmation.

**Ressources :** `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md` (migrations, infrastructure Docker locale facultative, génération de clients API, builds i18n), `release-coordination.md` et `troubleshooting.md`, chacune chargée lorsque son déclencheur indiqué est rempli.

---

### oma-observability

**Domaine :** Routeur d’observabilité et de traçabilité par intention, à travers couches, frontières et signaux.

**Quand l’utiliser :**
- mise en place du pipeline : OTel SDK + Collector + backend fournisseur ;
- traçabilité entre frontières de services et de domaines : propagateurs W3C, baggage, multi-tenant, multi-cloud ;
- réglage du transport : seuils UDP/MTU, OTLP gRPC vs HTTP, topologie Collector DaemonSet vs sidecar, recettes de sampling ;
- investigation d’incidents : localisation en 6 dimensions (code / service / couche / hôte / région / infra) ;
- sélection de catégories de fournisseurs : OSS full-stack vs SaaS commercial vs spécialiste haute cardinalité vs spécialiste profiling ;
- observability-as-code : dashboards Grafana Jsonnet, CRD PrometheusRule, YAML OpenSLO, alertes de burn-rate SLO ;
- méta-observabilité : santé propre du pipeline, dérive d’horloge, garde-fous de cardinalité, matrice de rétention ;
- couverture des signaux MELT+P : metrics, logs, traces, profiles, cost, audit, privacy ;
- appels aux modèles de langage : temps de réponse, tokens et erreurs, sans enregistrer les prompts ni les réponses ;
- migrations de pipelines de logs évaluées au regard du support upstream actuel et des exigences du projet.

**Quand NE PAS l’utiliser :** versions de prompts, évaluations et scores de qualité des applications LLM (utiliser Langfuse, Arize Phoenix, LangSmith, Braintrust), lineage de pipelines de données (OpenLineage + Marquez, dbt test, Airflow lineage), télémétrie de couche physique IoT / datacenter (Nlyte, Sunbird, Device42), orchestration de chaos engineering (Chaos Mesh, Litmus, Gremlin, ChaosToolkit), infrastructure GPU / TPU (NVIDIA DCGM Exporter), supply chain logicielle (sigstore, in-toto, SLSA), workflow de réponse aux incidents / paging (PagerDuty, Jira Service Management, Grafana Cloud IRM), inspection complète de paquets TLS, analyse de sécurité ou tests d’intrusion (utiliser oma-security ; cette compétence ne couvre que la télémétrie de sécurité), mise en place mono-fournisseur déjà couverte par la compétence propre à ce fournisseur.

**Règles fondamentales :**
- classer l’intention avant le routage : setup | migrate | investigate | alert | trace | tune | route ;
- charger les ressources selon leurs déclencheurs : le protocole d’exécution, l’unique guide que sélectionne la route d’intention, puis un guide de couche, de frontière, de signal ou de transport uniquement lorsque son déclencheur est présent. Aucune référence n’est à précharger obligatoirement ;
- n’utiliser `resources/vendor-categories.md` que lorsqu’une sélection de catégorie ou une délégation à un fournisseur est nécessaire ; déléguer aux compétences propres aux fournisseurs au lieu de dupliquer leur documentation ;
- charger l’unique guide de transport qui correspond au problème observé : UDP/MTU, protocole OTLP, topologie du Collector ou sampling ;
- avant de déclarer une mise en place terminée, vérifier la santé du pipeline, la synchronisation d’horloge, les limites de cardinalité et la rétention au regard des exigences du projet, et consigner les contrôles qui n’ont pas pu s’exécuter ;
- vérifier le support upstream actuel, la stabilité des attributs et les recommandations de migration dans la documentation officielle et le statut CNCF lorsqu’ils influent sur la recommandation. Les fichiers de ressources ne portent aucune version de spécification épinglée par fichier ; `resources/standards.md` contient l’unique énoncé sur l’actualité de la spécification et des semconv ;
- W3C Trace Context comme propagateur par défaut, avec les traductions par cloud de `resources/boundaries/cross-application.md` lorsque c’est nécessaire ;
- appliquer dès la collecte le masquage des PII et les contrôles de baggage tenant compte du sampling ; vérifier les exigences de rétention, d’effacement et d’audit du système cible ;
- livrer une configuration fonctionnelle ou des propositions explicitement étiquetées comme telles ; les scaffolds et les contrôles non vérifiés ne comptent pas comme une mise en place terminée.

Les guides couvrent quatre couches (L3, L4, mesh, L7), quatre frontières (multi-tenant, cross-application, SLO, release) et sept signaux (metrics, logs, traces, profiles, cost, audit, privacy).

---

### oma-qa

**Domaine :** Assurance qualité couvrant sécurité, performance, accessibilité et qualité du code.

**Quand l’utiliser :** revue finale avant déploiement, audit de sécurité, analyse de performance, conformité d’accessibilité et analyse de couverture de tests.

**Quand NE PAS l’utiliser :** analyses pilotées par scanner, tests d’intrusion, validation de constats ou gates CI de sécurité (utiliser oma-security), implémentation initiale et nouvelles fonctionnalités (utiliser les agents du domaine).

**Ordre de la revue :** sécurité et exactitude, performance, accessibilité, qualité du code. Le rapport est trié par sévérité, quel que soit le domaine.

**Niveaux de sévérité :**
- **CRITICAL** : brèche de sécurité ou risque de perte de données ;
- **HIGH** : bloque le lancement ;
- **MEDIUM** : à corriger dans ce sprint ;
- **LOW** : backlog.

**Règles fondamentales :**
- chaque constat doit contenir fichier:ligne, description et correction ;
- sélectionner les contrôles automatisés qui correspondent à la stack détectée et au périmètre de la revue (par exemple un audit des dépendances, une analyse de sécurité statique ou un audit de performance à l’exécution) ; revoir statiquement lorsqu’un outil ou une cible est indisponible ;
- exécuter les commandes de lint, de test et de couverture du projet lorsque la demande de revue ou le workflow actif exige ces preuves ; sinon, les signaler comme non exécutées ;
- chaque constat de défaut doit être reproductible ; les hypothèses et les contrôles indisponibles sont consignés comme lacunes de vérification, et aucun PASS n’est délivré tant que des contrôles requis restent non vérifiés ;
- les constats de sécurité relèvent ici de la revue de code ; les candidats de scanner, les preuves d’exploitation et les dispositions `confirmed` / `needs_validation` relèvent d’oma-security ;
- fournir du code de remédiation, pas seulement des descriptions ;
- pour les tests Vitest, pytest et Dart (`package:test`, `flutter_test`), exécuter l’audit des test smells (`resources/test-smell-audit.md`) lorsque `oma-code` est le fournisseur d’intelligence du code : il signale general fixture, eager test, lazy test, dependent test, verbose test, overcommented test, complex snapshot avec fichier, symbole et preuve, et pour Dart aussi les test smells qu’aucun lint Dart ne signale (assertions absentes, conditionnelles et redondantes, gestion d’exception par try/catch, attentes fixes, skips sans motif, noms en double, tests vides, `debugPrint`) ; les constats se corrigent dans les tests, ils ne sont pas supprimés.

---

### oma-debug

**Domaine :** Diagnostic et correction de bugs.

**Quand l’utiliser :** bugs signalés par les utilisateurs, plantages, problèmes de performance, défaillances intermittentes, conditions de concurrence et bugs de régression.

**Méthodologie :** reproduire d’abord, diagnostiquer ensuite. Ne jamais deviner une correction.

**Règles fondamentales :**
- identifier la cause profonde, pas seulement les symptômes ;
- correction minimale : ne modifier que ce qui est nécessaire ;
- accompagner chaque correction d’un test de régression ; si l’utilisateur ou le workflow actif demande des contrôles, le lancer avec le contrôle qui échouait à l’origine (rouge avant la correction, vert après), sinon donner les commandes et les signaler comme non exécutées ;
- n’exécuter des suites plus larges que lorsque l’utilisateur ou le workflow actif l’exige ; sinon, les signaler comme non exécutées ;
- rechercher ailleurs des motifs similaires ;
- rédiger un rapport de bug sous `.agents/results/bugs/` lorsque l’utilisateur ou le workflow actif le demande, ou pour un bug CRITICAL/HIGH (modèle : `resources/bug-report-template.md`).

**Outils d’intelligence du code (`oma-code`, Serena ou Gortex) :**
- `code_symbols`, `find_symbol` ou navigation de symboles Gortex : localiser la fonction ;
- `code_references`, `find_referencing_symbols` ou analyse d’impact Gortex : trouver toutes les utilisations ;
- `code_search`, `search_for_pattern` ou recherche Gortex : trouver les problèmes similaires.

---

### oma-translation

**Domaine :** Traduction multilingue contextuelle.

**Quand l’utiliser :** traduire des chaînes UI, de la documentation ou des textes marketing, revoir des traductions existantes et créer des glossaires.

**Méthode de traduction :** quatre étapes : lire le sens et la syntaxe protégée, choisir le registre, reconstruire dans la langue cible et préserver le style de l’auteur lorsqu’il doit l’être. La vérification est proportionnée au risque du contenu : la syntaxe protégée et la structure sont toujours contrôlées ; le contenu substantiel et le mode revue utilisent aussi la rubric (naturel, exactitude, registre, terminologie, intégrité technique).

**Règles fondamentales :**
- parcourir d’abord les fichiers de locale existants pour respecter leurs conventions ;
- traduire le sens et non les mots ;
- préserver les connotations émotionnelles ;
- ne jamais produire de traduction mot à mot ;
- ne jamais mélanger les registres au sein d’un même texte ;
- conserver tels quels les termes propres au domaine.

---

### oma-orchestration

**Domaine :** Coordination automatisée de plusieurs agents via lancement CLI.

**Quand l’utiliser :** fonctionnalités complexes nécessitant plusieurs agents en parallèle, exécution automatisée et implémentation full-stack.

**Limites :** 3 agents en même temps, 3 tentatives par tâche et 2 tours de revue par changement. Elles se trouvent dans `.agents/skills/_shared/core/dispatch.md`. Le modèle, le fournisseur et le budget viennent de la configuration du projet.

**Déroulement :** les étapes de [`/work`](./workflows.md#work) : planifier → lancer → attendre → contrôler → fusionner → revoir → corriger → rendre compte.

**Références de tâche :** chaque tâche est confrontée aux descriptions des compétences installées, et le coordinateur sélectionne les références dont elle a besoin. Une seule compétence identifiée avec certitude suffit ; l’ensemble ne s’élargit que lorsque la classification est incertaine ou qu’une dépendance requiert un autre domaine. La sélection et sa raison sont consignées dans le task board comme notes du coordinateur ; le lanceur ne les impose pas.

**Boucle de revue inter-agents :** voir [Flux d’orchestration](#orchestration-flow) pour les contrôles et les limites.

**Preuves de session :** consigner, lorsque c’est utile, les corrections importantes et les constats de revue arbitrés, avec cause, impact et vérification. Aucun score de pénalité ni aucune pause déclenchée par un score ne s’applique.

---

### oma-scm

**Domaine :** Gestion de configuration logicielle (SCM) et Git : branches, fusions, worktrees, baselines, préparation aux audits et Conventional Commits.

**Quand l’utiliser :** après des changements de code (`/scm`), en cas de conflit de fusion, pour les stratégies de branche, releases/tags ou toute question de gestion de configuration du dépôt.

**Types de commit :** feat, fix, docs, style, refactor, perf, test, chore, build, ci, revert.

**Workflow des commits :** analyser les changements → séparer par fonctionnalité si nécessaire → type → scope → description (impératif, moins de 72 caractères, minuscules, sans point final) → commiter avec des chemins explicites.

**Règles :**
- ne pas utiliser `git add -A` ni `git add .` sans autorisation explicite ;
- ne jamais commiter de fichiers de secrets ;
- toujours spécifier les fichiers au staging ;
- écrire le message dans un fichier et commiter avec `git commit -F <message-file>` ;
- ne pas réécrire un historique partagé sans autorisation explicite ; utiliser `--force-with-lease`, jamais `--force` seul ;
- n’inclure les trailers de co-auteur que si la configuration effective `scm.co_author` les active et fournit le nom et l’adresse e-mail.

---

### oma-search

**Domaine :** Routeur de recherche pour les sources externes. Il sélectionne le canal dont une demande a besoin et renvoie des sources accompagnées d’éléments de preuve et des limites de récupération.

**Routes :**

| Route | Exécution | Périmètre |
|-------|-----------|-----------|
| `docs` | Résolution de bibliothèques et requêtes Context7 ; découverte du site officiel si nécessaire | Documentation officielle dans les contraintes de version demandées |
| `web` | Le `providers.web` configuré : outils du runtime pour `native`, adaptateur CLI pour `brave` ou `exa` | Découverte d’URL pertinentes pour une requête |
| `code` | `oma search code` via l’hôte de code sélectionné (`gh` ou `glab`) | Correspondances d’implémentation distantes dans les contraintes d’hôte et de dépôt |
| `fetch` | Un lecteur d’URL disponible ou `oma search fetch <url>` | Lecture d’une URL déjà fournie ou découverte |

**Quand l’utiliser :** documentation de bibliothèques, recherche web, recherche de code distant, lecture d’URL connues et demandes dont le canal de source externe doit être choisi. Les autres compétences l’utilisent pour obtenir des sources externes.

**Quand NE PAS l’utiliser :** exploration d’une base de code uniquement locale (utiliser directement l’intelligence du code configurée), analyse de l’historique Git ou du blame (utiliser oma-scm), analyse d’architecture (utiliser oma-architecture).

**Règles fondamentales :**
- un `--docs`, `--code` ou `--web` explicite sélectionne la route ; sinon, la compétence sélectionne une route principale et n’utilise `resources/intent-rules.md` que lorsque le choix est incertain ;
- une autre route n’est ajoutée que lorsque la lacune de preuve restante l’exige ; la compétence ne se déploie pas sur plusieurs routes par défaut ;
- `--strict` exige des sources primaires ou officielles adaptées dont le contenu à l’appui a été examiné ; `--wide` inclut des résultats plus larges avec leurs limites ; `--gitlab` sélectionne GitLab comme hôte de code ;
- les résultats indiquent l’URL source ou la référence de fichier, la route, le fournisseur réel, le type de source, l’état de lecture du contenu, les éléments de preuve à l’appui et les limites importantes ;
- les snippets et extraits de recherche sont des preuves limitées ; les sources non lues sont identifiées ;
- pas de scores de confiance fabriqués : un nom de fournisseur ou une étiquette de domaine ne vérifie pas une affirmation donnée. `oma search trust <domain>` est un diagnostic de domaine facultatif, et `resources/source-provenance.md` s’applique lorsque la provenance demande à être interprétée ;
- un fournisseur web indisponible, non authentifié ou soumis à une limite de débit est signalé ; un choix explicite de fournisseur n’est pas remplacé silencieusement par la recherche native ;
- une recherche sans URL candidate est affinée dans les contraintes d’origine ou signalée comme sans résultat ; la récupération d’URL ne remplace pas des résultats de recherche manquants ;
- lorsqu’aucune source ne satisfait `--strict`, la lacune est signalée ; un ensemble de résultats plus large ne satisfait pas la demande stricte ;
- rien n’est installé automatiquement : ni fournisseur, ni navigateur, ni dépendance.

---

### oma-recap

**Domaine :** Analyse d’historique de conversations entre plusieurs outils IA (Claude, Codex, Antigravity, Qwen, Cursor, Grok) avec résumés quotidiens ou périodiques thématiques.

**Quand l’utiliser :** résumer une journée ou une période d’activité de travail, comprendre le flux de travail entre plusieurs outils IA, analyser les patterns de changement d’outil entre sessions, préparer des standups quotidiens / rétros hebdomadaires / journaux de travail.

**Quand NE PAS l’utiliser :** rétrospective des changements de code basée sur les commits Git (utiliser `oma retro`), monitoring des agents en temps réel (utiliser `oma agent status`), métriques de productivité (utiliser `oma stats get`).

**Processus :**
1. résoudre la date ou la fenêtre de temps à partir d’une entrée en langage naturel (today, yesterday, last Monday, date explicite) ;
2. récupérer les données de conversation avec `oma recap --date YYYY-MM-DD --json` pour un jour calendaire, avec `--since YYYY-MM-DD --until YYYY-MM-DD` au lieu de `--date` pour une période calendaire comme cette semaine ou une plage de dates, ou `oma recap --window 7d --json` pour une fenêtre glissante (`1d`, `3d`, `7d`, `2w`, `30d`) ; affiner avec `--tool` ;
3. regrouper par contenu (projets et thèmes), et non par outil ; une fenêtre de 3 jours ou plus regroupe par projet plutôt que par jour ;
4. extraire les thèmes (fonctionnalités travaillées, bugs corrigés, outils explorés) ;
5. produire le résumé quotidien/périodique thématique.

---

### oma-hwp

**Domaine :** Conversion HWP / HWPX / HWPML (traitement de texte coréen) et DOCX / XLSX / PPTX vers Markdown avec `kordoc`.

**Quand l’utiliser :** convertir des documents HWP (`.hwp`, `.hwpx`, `.hwpml`) et Office (`.docx`, `.xlsx`, `.pptx`) en Markdown, préparer des documents gouvernementaux/d’entreprise coréens pour le contexte d’un LLM ou du RAG, extraire le contenu structuré (tableaux, titres, listes, images, notes de bas de page, hyperliens) de ces fichiers.

**Quand NE PAS l’utiliser :** fichiers PDF (utiliser oma-pdf), création/édition de ces fichiers (hors périmètre), PPTX destiné à devenir un deck (utiliser oma-slide), fichiers déjà textuels (utiliser directement l’outil Read).

**Règles fondamentales :**
- utiliser `bunx kordoc@latest` pour l’exécution (aucune installation requise) ; toujours passer `@latest` ou une version fixée ;
- le format de sortie par défaut est Markdown ;
- sans répertoire de sortie, écrire dans le même répertoire que l’entrée ;
- kordoc gère la préservation de la structure (titres, tableaux, tableaux imbriqués, notes de bas de page, hyperliens, images) ;
- les défenses de sécurité (ZIP bomb, XXE, SSRF, XSS) sont fournies par kordoc ; ne pas en ajouter de personnalisées ;
- pour un HWP protégé par mot de passe, demander le mot de passe ; signaler clairement à l’utilisateur un verrouillage DRM ;
- écrire les tableaux sous forme de pipe tables GFM avec `--table-format gfm`.

---

### oma-pdf

**Domaine :** Conversion PDF vers Markdown avec `opendataloader-pdf` ; scans en coréen et en anglais avec `kordoc`.

**Quand l’utiliser :** convertir des documents PDF en Markdown pour le contexte d’un LLM ou du RAG, extraire le contenu structuré (tableaux, titres, listes) des PDF, préparer des données PDF pour leur consommation par l’IA.

**Quand NE PAS l’utiliser :** générer/créer des PDF (utiliser les outils documentaires appropriés), modifier des PDF existants (hors périmètre), simple lecture de fichiers déjà textuels (utiliser directement l’outil Read).

**Règles fondamentales :**
- utiliser `uvx opendataloader-pdf` pour l’exécution ; il faut `uv` et Java 11 ou plus récent. Sans eux, un PDF avec du texte se convertit avec `kordoc`, qui peut perdre des titres et l’ordre de lecture des pages à plusieurs colonnes ;
- le format de sortie par défaut est Markdown ;
- sans répertoire de sortie, écrire dans le même répertoire que le PDF d’entrée ;
- préserver la structure du document (titres, tableaux, listes, images) ;
- pour les PDF scannés, vérifier d’abord la langue : coréen et anglais avec `kordoc --ocr-mode on`, autres écritures en mode hybride ;
- valider que le Markdown produit est lisible et bien structuré ;
- signaler à l’utilisateur tout problème de conversion (tableaux manquants, texte corrompu).

---

### oma-academic-writing

**Domaine :** Prose académique de niveau publication, dans la langue de remise du travail : rédaction, révision et audit d’essais, rapports, sections d’analyse, résumés exécutifs, conclusions et revues de littérature.

**Quand l’utiliser :** rédiger ou réviser des rapports/essais/sections d’analyse académiques, rédiger des executive summaries, des conclusions ou des revues de littérature, réécrire une prose qui sonne IA en une prose académique naturelle, polir un brouillon jusqu’à une qualité de rubric top-band (HD, A, top-band), relire une prose pour la variété des phrases / la qualité des verbes / le hedging / la conformité anti-IA.

**Quand NE PAS l’utiliser :** traduction (utiliser oma-translation), découverte de sources / collecte de citations / recherche de littérature (utiliser oma-scholar), documentation de code / README / texte de référence d’API (utiliser la compétence de domaine concernée), texte informel ou marketing.

**Modes :** `draft` (titre + prose + Writing Notes + Claim-Evidence Map), `revise` (original + version révisée + liste des changements), `review` (rapport de conformité PASS/FAIL sur la structure des phrases, la qualité des verbes, l’anti-IA, la spécificité, le hedging, la clarté des paragraphes, le rythme et l’alignement claim/evidence).

**Règles fondamentales :**
- citer les contraintes de la rubric fournie avant de juger la conformité ; sans rubric, expliquer les constats au regard du périmètre demandé au lieu d’inventer des critères ;
- chaque phrase doit être vérifiable ; ne jamais inventer de données, de statistiques ni de citations ;
- choisir les verbes selon leur sens exact et les preuves qui les étayent (`resources/academic-verb-guide.md`) ; conserver un verbe courant lorsqu’il est exact et naturel ;
- examiner en contexte les structures répétées et la longueur des phrases (`resources/sentence-structure-reference.md`) ; modifier le rythme là où cela améliore la clarté, sans quotas de types de phrases ;
- calibrer la force du hedge sur celle des preuves selon `resources/hedging-guide.md`, y compris ses limites sur les intensifs et les marqueurs d’opinion à la première personne ;
- chaque claim renvoie à une preuve dans la Claim-Evidence Map ; atténuer ou retirer les claims non étayés.

**Workflow :** 6 étapes — READ (lire la rubric/le brouillon et citer les contraintes), PLAN (planifier les paragraphes en Topic-Support-Conclude), DRAFT (rédiger selon les consignes sur les phrases, les verbes et le hedging), AUDIT (auditer avec la checklist anti-IA), REVERSE-OUTLINE + construction de la Claim-Evidence Map, POLISH (cohésion, spécificité, nombre de mots, rythme, variation de la longueur des paragraphes).

---

### oma-security

**Domaine :** Analyse et validation de sécurité du code source applicatif, des packages de compétences d’agents et des composants MCP. Les tests d’intrusion d’un déploiement web de test délimité ne s’exécutent que sur une plateforme d’exécution fournie et vérifiée par l’utilisateur.

**Quand l’utiliser :** analyser un dépôt ou un diff de code source ; inspecter un package de compétence, ou un serveur ou une configuration MCP ; mener un test d’intrusion runtime borné contre un déploiement de test concret et autorisé, sur une plateforme d’exécution que vous fournissez et que vous avez vérifiée ; valider les candidats d’un scanner ; configurer un gate CI propre à un moteur ; diagnostiquer les credentials, la couverture, les matchers, le quota ou l’état de reprise d’un scanner.

**Quand NE PAS l’utiliser :** revue générale de correction, de performance, d’accessibilité ou de qualité (utiliser oma-qa), comparaisons d’outils ou recherche sans exécution (utiliser oma-search), décisions d’architecture de sécurité (utiliser oma-architecture), remédiation dans le code produit (utiliser oma-debug ou la compétence backend/frontend/mobile/infrastructure responsable).

**Moteur par défaut selon la cible :**

| Cible | Moteur par défaut |
|-------|-------------------|
| Code source applicatif ou diff de code source | L’agent lit le code (Cloudflare `security-audit`, Deepsec ou Cisco AI Deep SAST lorsque l’utilisateur en nomme un ou accepte le coût) |
| Répertoire ou package de compétence d’agent | Cisco Skill Scanner |
| Source, configuration ou serveur MCP | Cisco MCP Scanner |
| Déploiement web de test (`web_runtime`, `pentest`) | Aucun par défaut. ARTEX uniquement sur demande explicite, sur une plateforme fournie et vérifiée par l’utilisateur |
| Reproduction locale bornée | Règles de bac à sable de la compétence (sans réseau externe) |

**Cloudflare `security-audit` (sur demande) :** utilisée uniquement lorsque l’utilisateur la nomme ou en accepte le coût, pour la revue d’un changement ou un audit complet. Snyk et Socket la signalent, et l’outil `skills` refuse de la charger. Snyk la classe à risque élevé parce que ses instructions font chercher aux relecteurs des clés codées en dur (une valeur peut alors atteindre le modèle), leur font lire un texte écrit par un contributeur et modifient des réglages lors de la mise en place du programme d’agents OMP. Socket la classe critique sans aucune alerte listée, et sa raison n’est pas publique. C’est pourquoi OMA la récupère avec `git` à un seul commit dont les instructions et les scripts ont été lus au préalable ; un commit plus récent n’est utilisé qu’après lecture de ce qui a changé.

**Règles fondamentales :**
- une analyse générale de dépôt ne sélectionne que le code source ; les analyses de compétences, de MCP et du runtime ne sont pas ajoutées implicitement ;
- les tests runtime n’ont ni moteur intégré ni moteur par défaut. Une demande runtime ou source-plus-runtime ne sélectionne pas ARTEX implicitement, et la compétence n’installe, ne construit ni ne déploie de plateforme ARTEX. Sans demande ARTEX explicite, déploiement web de test concret et plateforme vérifiée, l’étape runtime est consignée comme `skipped` et les autres opérations sélectionnées se poursuivent ;
- un résultat en échec ou vide ne sélectionne jamais automatiquement un autre moteur, un autre modèle ou un analyseur payant ;
- préserver et reprendre l’état `.deepsec/` existant ; ne jamais réinitialiser pour effacer un run en échec ou bruité ;
- une clé ou un outil installé n’autorise ni appels payants ni périmètre élargi ; réutiliser l’autorisation existante selon la politique d’exécution partagée ;
- chaque candidat unique est confié à un nouveau vérificateur qui ne l’a pas découvert ; `confirmed` signifie qu’il a lu le code et qu’il est d’accord, avec la mention « not executed » tant qu’aucune exécution ne l’a reproduit ;
- aucun résultat n’établit qu’une cible est sûre ; un gate ne peut pas passer tant que des contrôles requis restent incomplets.

**Sortie :** un répertoire `.agents/results/security/<run-id>/` par invocation, avec `run.json`, `findings.json` et `report.md` (plus `runtime.json` pour l’exécution web et `gate.json` pour la CI).

---

### oma-docs

**Domaine :** Maintenance de la documentation en quatre modes : `verify` (références cassées ; régénère `docs/generated/doc-refs.json`), `sync` (docs qui référencent des fichiers modifiés dans un diff), `i18n` (dérive des traductions) et `lint` (problèmes de style dans les docs traduites).

**Quand l’utiliser :** après un refactor, un renommage ou une suppression de fichier, pour trouver les références obsolètes dans les docs ; avant une release, pour confirmer que les commandes CLI, les chemins de fichiers et les clés de configuration existent toujours ; après un git diff important, pour trouver quelles docs référencent des fichiers modifiés ; contrôles courants de dérive des traductions.

**Quand NE PAS l’utiliser :** recherche générale dans le code source (utiliser oma-search), implémentation applicative (utiliser le spécialiste responsable), traduction d’un texte connu (utiliser oma-translation).

**Règles fondamentales :**
- les demandes de revue seule produisent des propositions ; une demande de modification ciblée déjà formulée autorise à appliquer ces corrections sans nouvelle approbation fichier par fichier ;
- le CLI émet des données structurées ; le LLM hôte fait la synthèse et la rédaction des patches. Ne pas inventer de constats CLI ni appeler l’API LLM d’un fournisseur depuis le CLI docs ;
- les fichiers contenant des secrets (`.env*`, clés privées, credentials) n’apparaissent jamais dans les rapports de diff ni dans les patches ;
- respecter les blocs ignore, `oma-docs: skip` et les exclusions configurées ;
- la vérification des URL est déléguée à `lychee` (facultatif) ; le hook de workflow ne s’exécute que si `docs.auto_verify` est activé et reste warn-only.

**Workflow :** `oma docs verify --json`, `oma docs sync <range> --json`, `oma docs i18n --json` ou `oma docs lint --json` → inspecter les résultats structurés → vérifier chaque correction par rapport au code actuel → appliquer les corrections autorisées → relancer les contrôles concernés. `verify` sort avec le code 0 lorsque tout est propre et 1 lorsqu’il trouve des références cassées.

---

### oma-explanation

**Domaine :** Explications HTML hors ligne et autonomes, en deux modes : le mode changement (un diff, une PR, une branche ou une plage de commits, avec contexte, intuition, parcours du code et quiz de cinq questions) et le mode sujet (un concept, un système ou une question présenté sous forme de fiche visuelle d’une page), avec en plus une route conditionnelle `understand-anything` vers le projet amont [KnowifyLab/Understand-Anything](https://github.com/KnowifyLab/Understand-Anything) pour les graphes de connaissances de bases de code entières, les tableaux de bord interactifs, les guides d’onboarding, les flux métier et les graphes de wiki pour LLM.

**Quand l’utiliser :** expliquer un diff, une pull request, une branche ou une plage de commits, ou bien un sujet, un système ou une question, sous la forme d’une page HTML unique utilisable hors ligne ; ou explorer une base de code, un domaine métier ou un wiki pour LLM sous la forme d’un graphe de connaissances interactif avec tableau de bord.

**Workflow :** choisir entre la route HTML par défaut et la route conditionnelle `understand-anything` (enregistrée sous `explain.route-selection`). Sur la route HTML, le modèle rédige un brouillon Markdown, `oma explain render` écrit `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`, `oma explain validate` le vérifie (3 boucles de correction au maximum) et `oma explain render --open` l’ouvre. Sur la route `understand-anything`, `resources/understand-anything.md` prend un serveur MCP déjà connecté, un plugin installé ou un checkout de la version relue, demande votre consentement avant de cloner, de compiler ou de télécharger le visualiseur, puis exécute la compétence amont `understand*` correspondante. La compétence s’active par `/explain`, en la nommant ou par délégation ; les suggestions indicatives de compétences ne réagissent qu’aux formulations propres à un explicateur.

**Quand NE PAS l’utiliser :** page documentaire classique, implémentation live ou deck de slides (utiliser `oma-slide` pour les présentations).

---

### oma-image

**Domaine :** Génération d’images IA avec le premier fournisseur prêt, ou avec tous pour les comparer : Codex et Antigravity (`agy`), qui choisissent eux-mêmes le modèle, et Pollinations.

**Quand l’utiliser :** générer des images, des assets visuels, des illustrations, des photos produit, du concept art ou des mockups ; comparer les sorties de plusieurs modèles d’image pour un même prompt ; produire des images à partir de prompts dans des workflows d’éditeur.

**Quand NE PAS l’utiliser :** édition d’une image existante ou retouche photo, génération de vidéos ou d’audio (utiliser oma-video / oma-voice), composition vectorielle/SVG en ligne à partir de données structurées, simple redimensionnement d’assets ou conversion de format.

**Règles fondamentales :**
- résoudre le brief : utiliser les détails fournis et des choix créatifs par défaut raisonnables, et ne poser de question que lorsqu’un choix manquant change sensiblement le résultat. Un prompt enrichi ne nécessite pas d’approbation distincte lorsque la génération est déjà autorisée ;
- un fournisseur par demande : `auto` prend le premier prêt et ne passe au suivant qu’en cas d’échec ; `--vendor all` compare, et chaque fournisseur doit être disponible ;
- garde de coût : confirmer avant les runs dont le coût estimé est ≥ $0.20 (`--yes`/`OMA_IMAGE_YES=1` pour contourner) ; `antigravity` ne facture rien par image, `pollinations` est payé sur son solde de pollen ;
- sécurité du chemin : une sortie hors de `$PWD` nécessite `--allow-external-output` ; `n` max = 5 ;
- sorties consignées : chaque run écrit `manifest.json` à côté des images, avec le prompt, le fournisseur/modèle, les entrées et les métadonnées des artefacts ; il consigne des données de reproductibilité, sans promettre des images identiques au pixel près ;
- transmettre automatiquement les images de référence jointes via `--reference <path>` (codex/antigravity) ;
- les réglages du projet se trouvent sous `image:` dans `.agents/oma-config.yaml` ; les valeurs par défaut livrées se trouvent dans le CLI.

**Workflow :** PREPARE (résoudre le brief, choisir le fournisseur) → ACQUIRE (valider l’authentification, les références, le chemin de sortie) → ACT (`oma image generate`) → VERIFY (manifest, fichiers, code de sortie) → FINALIZE (chemins de sortie + avertissements).

---

### oma-market

**Domaine :** Recherche de marché par signaux communautaires : pain points, tendances, positionnement concurrentiel et découverte. Elle utilise le moteur upstream [`last30days`](https://github.com/mvanhorn/last30days-skill) (Reddit, X, YouTube, TikTok, Instagram, HN, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, web et autres), qui est installé comme compétence via le CLI skills.

**Quand l’utiliser :** extraire de vrais pain points d’utilisateurs à partir de posts communautaires, détecter des tendances dans une catégorie sur une fenêtre de 7/30/90/180 jours, analyser le sentiment concurrentiel et le positionnement SWOT / Porter 5F, découverte ouverte (`--discover`), recherche personne/entreprise/ticker, signaux de recrutement et drills de suivi.

**Quand NE PAS l’utiliser :** recherche web générale sans cadrage marché (utiliser directement oma-search), littérature académique (utiliser oma-scholar), dashboards live ou monitoring planifié (encapsuler cette compétence avec `oma schedule <action>`).

**Règles fondamentales :**
- detect-trap d’abord : ne jamais lancer le moteur sans preflight (`--force` uniquement après reconfirmation explicite de l’utilisateur) ;
- un seul moteur, installé comme compétence : `oma market resolve` lit l’installation du CLI skills (ou une version épinglée) ; `oma market update` installe la version qu’OMA a relue, ou y amène celle qui est installée, après accord de l’utilisateur ;
- suivre le `SKILL.md` du moteur résolu à la lettre ; la seule substitution est `oma market run <args>` à la place de l’appel brut `python3 scripts/last30days.py` ;
- jamais de WebSearch seul : sans moteur, sans Python 3.12+ ou avec une sortie non nulle → s’arrêter et signaler ;
- les sources à clé ne sont activées que via l’assistant de configuration upstream, avec le consentement de l’utilisateur ; les sources ignorées restent visibles dans le pied de page ;
- les frameworks ne citent que les clusters du moteur. Le badge du moteur est la première ligne ; le brief candidat est d’abord écrit, puis les LAWs upstream et l’auto-vérification de `resources/output-laws.md` doivent réussir sur le fichier écrit avant sa livraison ;
- un seul brief par run dans `.agents/results/market/{topic-slug}-{YYYYMMDD}.md` ; le framework bascule automatiquement selon l’intention (pain/trend → SWOT, competitor → SWOT + Porter 5F, discovery → SWOT + PESTEL).

**Workflow :** detect-trap → `oma market resolve` → lire le `SKILL.md` upstream → étapes de pré-recherche upstream (assistant setup, résolution handle/subreddit, plan de requêtes) → `oma market run … --emit=compact` → synthétiser selon l’OUTPUT CONTRACT upstream → ajouter les sections de frameworks entre le corps du moteur et le pied de page du moteur → écrire → auto-vérifier le fichier écrit, corriger et revérifier.

---

### oma-refactor

**Domaine :** Refactoring préservant le comportement : restructuration incrémentale sûre, avec ciblage des code smells/SATD/hotspots, filets de sécurité de tests de caractérisation et petites étapes réservées au refactoring.

**Quand l’utiliser :** exécuter un refactoring sur des fichiers/modules précis (extraire, déplacer, renommer, décomposer, aligner les idiomes), refactoring préparatoire avant une fonctionnalité, sauvetage de code legacy/brownfield (découverte de seams + tests de caractérisation), sélection des cibles de refactoring par hotspot (churn × complexité), audit pour savoir si le code peut être refactoré maintenant en toute sécurité.

**Quand NE PAS l’utiliser :** corriger un bug signalé ou un comportement défaillant (utiliser oma-debug ; un refactoring ne doit pas changer le comportement), audit de sécurité/performance/accessibilité (utiliser oma-qa), conception système / frontières de modules / ADR (utiliser oma-architecture), conception de schéma DB ou mécanique de migration (utiliser oma-db), découpage / staging de commits (utiliser oma-scm), optimisation de performance comme objectif.

**Règles fondamentales :**
- préservation du comportement : le contrat du consommateur (en tenant compte de la loi de Hyrum) est inviolable ; le tuning est un effet de bord, jamais un objectif ;
- vérifiable : ne jamais restructurer sans filet ; si le filet de sécurité manque ou est faible, écrire D’ABORD des tests de caractérisation (golden-master), comme une étape à part ;
- incrémental : une transformation nommée par étape ; en cas d’échecs répétés, utiliser Mikado (consigner le prérequis, annuler cette seule étape, récursion) ;
- séparé (deux casquettes) : ne jamais mêler de changements de comportement à une étape de refactoring ; des commits (un `refactor:` par étape) seulement si vous en demandez ;
- économique : la lisibilité est l’objectif dominant ; ne pas refactorer du code destiné à être supprimé ni du code froid à faible churn ;
- toute déviation de convention passe par la voie ADR d’oma-architecture, pas par une modification locale ; toutes les métriques sont des proxies (Goodhart).

**Workflow :** PREPARE (classer green/brownfield, éventuelle porte de taille existante du projet, classement hotspot) → ACQUIRE (lire le code via les outils de symboles, collecter métriques + signaux Git) → REASON (planifier la séquence de transformations atomiques / expand-contract) → ACT (une transformation engine-first) → VERIFY (relancer les tests inchangés, ou annuler l’étape avec Mikado ; il demande une fois au début si les tests peuvent être lancés et, sans accord, continue en signalant chaque étape comme non vérifiée) → FINALIZE (delta de métriques + verdict de lisibilité).

---

### oma-scholar

**Domaine :** Compagnon de recherche académique fondé sur la spécification de sidecar `.knows.yaml` de Knows : générer, valider, relire, interroger et comparer des sidecars structurés d’articles, ainsi que la récupération depuis knows.academy.

**Quand l’utiliser :** lecture d’articles économe en tokens via les sidecars (~700 tokens pour les claims seuls contre ~10 K pour un PDF complet), génération de `.knows.yaml` depuis des brouillons/LaTeX/notes, validation de la structure des sidecars avant partage, production de peer reviews sous forme de sidecars, interrogation ou résumé de sidecars existants, comparaison structurelle de deux articles, recherche/récupération depuis knows.academy.

**Quand NE PAS l’utiliser :** recherche web générale ou contenu non académique (utiliser oma-search), traduction d’articles (utiliser oma-translation), simple parsing de PDF sans sidecar (utiliser oma-pdf), workflow complet de peer review avec système éditorial.

**Modes :** Generate, Validate, Review, Analyze, Compare, Remote (search/fetch).

**Règles fondamentales :**
- la spécification cible est v0.9.0 / profil `paper@1` ; le LLM hôte génère les sidecars (ne jamais faire de shell-out vers un SDK LLM externe) ;
- anti-fabrication : si DOI/venue/year n’est pas visible dans la source, omettre entièrement la clé ; ne jamais écrire `doi: TODO` ni deviner ;
- les formes des champs suivent exactement `resources/sidecar-spec.md` : noms de champs, objet `provenance.actor` unique, enums fermés, nombres non quotés et IDs en kebab-case préfixés ;
- les règles de génération locales et le lint suivent la compatibilité de production, pas le schéma canonique v0.9 complet ; `resources/canonical-delta.md` couvre la différence lors de l’import ou du lint d’un enregistrement tiers ;
- les claims étayés par des preuves utilisent `supported_by` ; les définitions et les questions ouvertes peuvent rester ancrées dans la source. `oma scholar lint` avertit en dessous de 1.5 relation par statement, mais ce ratio est un diagnostic, pas un quota ;
- valider avant partage (`oma scholar lint`) ; utiliser `--lenient` pour les sidecars tiers ;
- knows.academy et OpenAlex sont interrogés ensemble, les articles anciens/non-2026 sont donc trouvés ; l’API proxy publique ne nécessite aucune authentification.

**Workflow :** PREPARE (mode + source) → ACQUIRE (métadonnées, sections ou texte local) → REASON (extraire claims/evidence/relations) → ACT (generate/lint/review/analyze/compare/fetch) → VERIFY (schéma, enums, IDs, relations) → FINALIZE (sidecar/rapport/résumé avec réserves).

---

### oma-skill-creation

**Domaine :** Écrire et contrôler des compétences OMA.

**Quand l’utiliser :** créer une nouvelle compétence sous `.agents/skills/{name}/SKILL.md`, réviser une compétence existante, auditer si une compétence contient assez de détails de routage/exécution/validation/récupération, décider ce qui va dans `SKILL.md` et ce qui va dans `resources/`.

**Quand NE PAS l’utiliser :** installer des compétences tierces dans `$CODEX_HOME/skills` (externe), créer un bundle de plugin Codex (externe), écrire un plan de projet général sans rapport avec la création de compétences (utiliser oma-pm), modifier directement du code produit/infrastructure/frontend/backend/mobile (utiliser la compétence spécialisée correspondante).

**Règles fondamentales :**
- n’écrire que ce qu’un modèle ne peut pas savoir seul : chemins, commandes, marqueurs, réglages, décisions du projet ; aucun titre imposé ;
- conserver un frontmatter YAML avec des `name` et `description` clairs ; lancer `oma skill audit` après modification de la description (warning ≥ 60 %, échec ≥ 75 % de collision cosinus TF-IDF) ;
- nommer la compétence voisine qui prend le relais ;
- écrire une seule procédure, dans l’ordre d’exécution, avec les vrais fichiers, commandes et sorties ;
- placer le détail long ou rare dans `resources/` et nommer chaque fichier une seule fois, avec le cas qui en a besoin ; ne pas créer de docs README/changelog/install dans une compétence.

**Workflow :** lire la compétence et ce qu’elle charge → écrire `name` et `description` → écrire une procédure avec ses branches et ses échecs → déplacer le détail long dans `resources/` → lancer `oma skill lint` et `oma skill audit` → rapporter les changements et ce qui reste ouvert.

---

### oma-slide

**Domaine :** Génération de decks HTML riches en animations sur une scène fixe 1920×1080, avec validate/bundle/export déterministes vers PDF/PNG/PPTX par le CLI `oma slide`, ainsi qu’une route `native-pptx` qui produit des fichiers PowerPoint modifiables via la compétence upstream [ppt-master](https://github.com/hugohe3/ppt-master).

**Quand l’utiliser :** créer une nouvelle présentation à partir d’un sujet ou d’un plan, améliorer ou reformater un deck existant, générer du HTML slide par slide avec animations et esthétique issue de la design-doctrine, exporter un deck en PDF/PNG/PPTX, appliquer un preset de style nommé, exporter vers Canva ou en importer. Utiliser la route `native-pptx` pour un PPTX modifiable, pour remplir ou modifier un PPTX existant en conservant son design, pour transformer un document en deck PPTX, pour des modèles réutilisables ou pour un PPTX/MP4 narré.

**Quand NE PAS l’utiliser :** création de document simple sans slides, génération d’image seule (utiliser directement oma-image), définition de marque/design system (utiliser oma-design), opérations CLI déterministes (validate/bundle/export) sans génération (appeler directement le CLI `oma slide`).

**Règles fondamentales :**
- la compétence rédige le HTML ; le CLI fait tout le reste (scaffold, validate, bundle, export) ;
- assets locaux uniquement : aucune URL distante dans `<img src>`/`<video src>`, seulement `./assets/<file>` ;
- CJK → police de la langue de la slide requise : Pretendard pour le coréen, Pretendard JP ou Noto Sans JP pour le japonais, Noto Sans SC ou TC pour le chinois ;
- états de focus visibles et structure de slide canonique sur chaque slide : `oma slide validate` mesure chaque `.slide` dans `.deck-stage` comme le cadre 1920×1080, sans dérogation par slide ni par élément ;
- 3 itérations d’auto-correction au maximum lors de la validation, puis présenter le diff à l’utilisateur ;
- déléguer la génération d’images à oma-image ; Canva MCP est facultatif et n’est provisionné automatiquement qu’avec le consentement explicite de l’utilisateur ;
- `native-pptx` : charge ppt-master ([une copie installée ou la version relue](./skills.md#skills-from-other-repositories)), ne le modifie jamais, n’installe ses packages Python qu’avec consentement et suit ses propres gates.

**CLI :** `oma slide create` (scaffold du workspace), `oma slide style get` (afficher un style), `oma slide asset fetch-video` (téléchargement de vidéo), `oma slide import pptx`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`, `oma slide edit` et `oma slide doctor`.

**Workflow :** 7 phases — DETECT (route + mode), DISCOVER (réutiliser l’objectif, le public, le nombre de slides et les assets fournis ; une seule question groupée, uniquement pour les choix manquants qui influent sensiblement sur le deck), STYLE (le style fourni, les conventions du deck existant ou un preset adapté ; 3 previews live uniquement lorsqu’une exploration de style est demandée ou que la direction est un choix important encore ouvert), GENERATE (`slide-NN.html` en 1920×1080), VALIDATE (`oma slide validate`, ≤3 boucles d’auto-correction), REVIEW (viewer + éditeur bbox optionnel), DELIVER (`bundle` + export PDF/PNG/PPTX optionnel).

---

### oma-video

**Domaine :** Création de vidéos via le CLI `oma video`, ainsi qu’analyse et montage de clips existants avec des outils média locaux.

**Quand l’utiliser :** générer des vidéos courtes et des explainers, réaliser des démos à partir d’un fichier `--capture` enregistré par un humain, refaire le rendu d’un run existant, extraire des frames, analyser les objets visibles, supprimer les pauses et assembler des clips doublés.

**Quand NE PAS l’utiliser :** une image fixe unique (oma-image), un deck de slides (oma-slide), traitement audio seul ou génération/transcription de parole (oma-voice), traduction orale (oma-translation) ou live streaming.

**Règles fondamentales :**
- orienter le travail sur des clips existants vers la référence de traitement média avant de choisir le mode de création ou le fournisseur ; ces opérations utilisent les outils installés, pas un nouveau mode de génération du CLI ;
- la configuration des fournisseurs est facultative pour les fallbacks d’assets pris en charge. Le fournisseur stock (Pexels) n’est sollicité qu’avec `--visual stock` et sa clé d’environnement ; sinon, les visuels sont des images fixes `oma-image` sans clé. Une panne du compositeur n’est jamais remplacée par une vidéo de fallback ;
- une frame `oma-slide` n’est utilisée que pour une scène dont `visual.ref` est un répertoire de deck existant ; le fournisseur ne génère pas de deck, et une scène qui n’en a pas reçoit une image fixe `oma-image` ;
- la création applique la garde de coût à ≥ `$0.20` (`--yes`/`OMA_VIDEO_YES=1` pour un travail payant déjà autorisé) et des limites de 180 s de durée / 40 scènes ; ces réglages se trouvent sous `video:` dans `.agents/oma-config.yaml` ;
- les entrées du rendu sont enregistrées dans `render-spec.json`, les assets, le seed et le Pretendard embarqué ; `OMA_VIDEO_MOCK=1` est un harnais de test pour les fixtures golden, pas un livrable utilisateur ;
- la capture de démo est réalisée par un humain ; `--source web --url` fournit du contexte et ne démarre pas d’enregistrement ni n’automatise la connexion. Masquer les tokens d’URL dans les logs/le manifest ;
- une démo a besoin de `--polish` pour faire passer la capture par la composition `Demo`, où les informations personnelles sont masquées. Sans `--polish`, le MP4 de sortie est la capture brute, non masquée, livrable uniquement après que le contrôle des informations personnelles n’a rien trouvé à masquer ;
- sécurité du chemin (`--allow-external-output` pour une sortie hors de `$PWD`).

**Workflow :** PREPARE (mode/aspect/locale ; énoncer les valeurs par défaut inférées et ne poser de question que lorsque la réponse change le résultat) → ACQUIRE (sonder la disponibilité des fournisseurs, valider le chemin de capture, vérifier le coût) → ACT (script → voice ∥ visuals ∥ captions → render-spec → render) → VERIFY (schéma, hashes du manifest, code de sortie, mp4) → FINALIZE (run-dir + chemin du mp4 + avertissements de couverture).

Les clips existants s’appuient sur l’inspection des flux/PTS de la source, sur des critères explicites de sélection de frames ou de coupe, et sur une timeline de montage audio/vidéo commune. Les détecteurs de parole et d’amplitude peuvent être en désaccord ; trancher les intervalles contestés à partir du contenu demandé plutôt que d’augmenter les coupes. Le doublage peut copier l’image encodée d’origine tout en remplaçant son audio.

---

### oma-voice

**Domaine :** Génération et transcription de parole en local via Voicebox ou VoiceStudio, ainsi que conversion d’audio existant, ajustement de durée et traitement du loudness avec FFmpeg.

**Quand l’utiliser :** générer de courts audios de notification pour la fin de tâche ou les blocages d’un agent, produire des voiceovers/narrations/assets audio (mp3 ou wav), transcrire des fichiers audio locaux (mp3, wav, m4a, webm, flac) vers Markdown, comparer des profils vocaux en relançant le même texte avec différents identifiants de profil.

À utiliser aussi pour ajuster une parole existante à une fenêtre demandée, pour le rééchantillonnage, la conversion de canaux et les profils de loudness demandés. Le placement dans la vidéo reste du ressort d’oma-video.

**Quand NE PAS l’utiliser :** TTS cloud ou voix cloud multilingues haute fidélité, dictée micro en temps réel dans le terminal (utiliser la dictée par raccourci clavier de Voicebox), clonage d’une voix sans l’autorisation de son propriétaire, vidéo/musique/sound design.

**Règles fondamentales :**
- les fichiers de parole et les transcriptions viennent de `oma voice say` et `oma voice transcribe` avec Voicebox ou VoiceStudio (`voice.backend`) ; le traitement d’audio existant ne demande ni backend, ni profil, ni modèle ;
- un profil n’est requis que pour le TTS ; la transcription et le traitement de fichiers locaux n’en nécessitent pas ;
- limites de longueur : une notification parlée est coupée à 240 caractères ; un fichier de parole prend jusqu’à 50 000 caractères avec Voicebox, qui découpe lui-même les longs textes, et 4 096 par appel avec VoiceStudio ; le STT plafonne à 30 minutes ;
- transparence de l’invocation automatique : les notifications ne se déclenchent que lorsque la tâche dépasse `auto_notify_after_sec` (60 s par défaut) ; toujours annoncer l’intention en une ligne ;
- un chemin de sortie explicitement demandé autorise cette destination ; clarifier tout remplacement ambigu de fichiers sans rapport. Un appel interrompu n’écrit aucune sortie partielle ;
- l’audio et les transcriptions persistés incluent un manifest ; le traitement consigne les données réelles de source et d’opération, sans identifiants de génération inventés.

**Workflow :** PREPARE (valider texte/audio/langue/chemin/profil) → ACQUIRE (clarifier une fois si un signal manque) → ACT (un fichier avec `oma voice say` ou `oma voice transcribe`, une notification parlée avec MCP `voicebox_speak`) → VERIFY (présence de l’audio/de la transcription) → FINALIZE (indiquer le chemin).

Les demandes portant sur un fichier existant sont dirigées vers le traitement local avant cette séquence. Préserver l’audio brut, déduire les cibles de tempo et de loudness de la livraison demandée, et séparer les mesures techniques du naturel de la parole, qui n’est pas évalué.

---

## Autorisation et clarification {#charter-preflight-charter_check}

Les agents n’affichent pas de bloc preflight fixe. Chaque fichier d’agent qu’OMA écrit dans un projet nomme `.agents/skills/_shared/core/execution-policy.md` et `.agents/skills/_shared/runtime/result-contract.md`, et `oma agent spawn` injecte les deux dans le prompt de chaque sous-agent.

| Situation | Ce que fait l’agent |
|-----------|---------------------|
| L’objectif et l’autorisation sont clairs ; il reste des détails courants | Applique les conventions du dépôt, énonce les hypothèses lourdes de conséquences et poursuit |
| Une préférence pourrait améliorer le résultat | Pose une seule question concise et facultative, et poursuit le travail indépendant |
| Une information manquante change sensiblement la correction ou le périmètre | Pose la question précise et ne met en pause que le travail qui en dépend |
| Une action exige une autorisation qui n’a pas encore été donnée | Prépare le résultat à examiner, explique l’action, puis demande |

Un sous-agent lancé ne peut pas interroger directement l’utilisateur. Il signale le fait manquant exact et tout travail indépendant déjà réalisé dans un résultat structuré `blocked` ou `partial`, et le coordinateur répond à partir du contexte existant ou interroge l’utilisateur. Voir `.agents/skills/_shared/core/clarification-protocol.md`.

---

## Chargement des compétences {#two-layer-skill-loading}

Un agent lit intégralement le SKILL.md de la compétence responsable et lit les fichiers `resources/` un par un, uniquement lorsque la tâche remplit le déclencheur indiqué pour chacun : les sections de checklist pour une vérification non résolue et un guide de résolution d’erreurs seulement après un échec observé. Voir [Compétences](./skills.md) pour le modèle de chargement et [Chargement des ressources selon la tâche](./skills.md#resource-loading-by-task).

---

## Exécution dans un périmètre {#scoped-execution}

Les agents opèrent avec des limites de domaine strictes :

- un agent frontend ne modifie pas le backend ;
- un agent backend ne touche pas aux composants UI ;
- un agent DB n’implémente pas les endpoints API ;
- les agents documentent les dépendances hors périmètre pour les autres agents.

Lorsqu’une tâche relevant d’un autre domaine apparaît pendant l’exécution, l’agent la consigne dans son fichier de résultat comme élément d’escalade au lieu d’essayer de la traiter.

---

## Stratégie de workspace {#workspace-strategy}

Pour les projets multi-agents, des workspaces séparés évitent les conflits de fichiers :

```text
./apps/api → backend agent workspace
./apps/web → frontend agent workspace
./apps/mobile → mobile agent workspace
```

Les workspaces se définissent avec le flag `-w` lors du lancement des agents :

```bash
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api
oma agent spawn frontend "Build login form" session-01 -w ./apps/web
```

`-w` est facultatif ; le workspace est détecté automatiquement s’il est omis. Utilisez `--task-id` pour que chaque run corresponde à sa tâche du plan, `--isolation worktree` pour donner à chaque lancement son propre worktree git, et `--read-only` pour une revue, afin qu’elle ne modifie aucun fichier :

```bash
oma agent spawn backend prompts/auth-api.md session-01 --task-id task-2 --isolation worktree
oma agent spawn qa prompts/review.md session-01 --task-id task-5 --read-only
```

---

## Flux d’orchestration {#orchestration-flow}

Lors d’un workflow multi-agents (`/work`) :

1. **L’agent PM** décompose la demande en tâches avec des niveaux de priorité numériques (`1` = aucune dépendance ; les niveaux inférieurs s’exécutent en premier), des dépendances et des critères d’acceptation. Un plan existant valide est réutilisé.
2. **Session initialisée :** ID de session généré, références par tâche sélectionnées, puis `session-work-{sessionId}.md` et `task-board-{sessionId}.md` créés dans le magasin mémoire configuré.
3. **Tâches de niveau 1** lancées en parallèle (jusqu’à 3 agents simultanés).
4. **Attente** : le coordinateur attend le message indiquant qu’un agent a terminé. Seulement si l’hôte n’en envoie pas, il interroge `oma agent status` à intervalles croissants.
5. **Niveaux suivants** lancés lorsque leurs dépendances sont terminées.
6. **Contrôle, fusion, revue** : chaque résultat est contrôlé, le travail est fusionné et le résultat fusionné passe une seule fois en revue (voir ci-dessous).
7. **Résultats collectés** dans les fichiers de résultat propres aux runs et les claims structurées.
8. **Rapport final** avec résumé de session, fichiers modifiés et problèmes restants.

### Boucle de revue inter-agents {#agent-to-agent-review-loop}

Chaque tâche terminée est d’abord contrôlée : son reçu avec les vérifications obligatoires du plan, puis `oma verify agent` pour le périmètre, les secrets et les vérifications du rôle. Ces contrôles sont mécaniques. La qualité de conception et les critères d’acceptation sont jugés dans une seule revue QA du résultat fusionné, car les agents ont tendance à surestimer leur propre travail. Les constats CRITICAL et HIGH reviennent au responsable du code ; les constats MEDIUM figurent dans le rapport.

Les limites se trouvent dans `.agents/skills/_shared/core/dispatch.md`. Une tâche a 3 tentatives, relances et hypothèses d’exploration comprises : `oma agent begin` et `oma agent spawn` refusent la suivante. Un changement a 2 tours de revue, comptés par [`oma goal cycle`](../cli-interfaces/commands.md#goal-cycle) ; ensuite, l’exécution vous rend compte. À une limite, elle conserve les résultats et les vérifications en échec et signale `partial` ou `failed`. [`/work`](./workflows.md#work) montre les étapes sous forme de diagramme.

---

## Définitions d’agents {#agent-definitions}

`.agents/agents/` contient les définitions de sous-agents suivies dans le dépôt et faisant foi, une par rôle du tableau [Rôles de dispatch](#dispatch-roles). Chaque fichier définit l’identité de l’agent et ses `skills:`, le contenu de son rapport, ainsi que des règles de domaine ; certains ajoutent un résumé d’architecture ou de processus. OMA termine chaque fichier qu’il écrit dans un projet à partir d’elles par la ligne qui nomme la politique d’exécution partagée et le contrat de résultat. Ils sont utilisés pour lancer des sous-agents via l’outil Task/Agent (Claude Code) ou le CLI, et OMA les projette vers les [fichiers d’agents natifs](#native-agent-files) de chaque runtime.

---

## État runtime (magasin mémoire du projet) {#runtime-state-project-memory-store}

Pendant une session d’orchestration, les agents se coordonnent par des fichiers mémoire partagés dans `.agents/state/memories/` (les projets anciens se rabattent sur l’ancien chemin `.serena/memories/`). Modifiez le chemin ou les noms d’outils avec `memoryConfig` dans `.agents/mcp.json`, et non dans le `.mcp.json` à la racine du dépôt, qui est la liste des serveurs MCP de Claude Code :

| Fichier | Propriétaire | Rôle | Autres |
|---------|--------------|------|--------|
| `session-{workflow}-{sessionId}.md` | Orchestrator | ID de session, état, heure de début, suivi des phases | Lecture seule |
| `task-board-{sessionId}.md` | Orchestrator | Affectations, priorités et mises à jour de statut | Lecture seule |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Ce run | Une entrée quand quelque chose a changé : une partie terminée, un blocage, une autre approche | Lu par l’orchestrateur |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Ce run | Sortie finale : statut (completed/failed), résumé, fichiers modifiés, checklist des critères d’acceptation | Lu par l’orchestrateur |
| `session-metrics-{sessionId}.md` | Orchestrator | Preuves de session facultatives : corrections importantes, reprises de travail, constats de revue arbitrés | Lu par QA |
| `lessons-{sessionId}.md` | Orchestrator | Leçons de la session étayées par des preuves | Lu par tous |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Preuves pour de véritables expériences | Lu par tous |

Les outils mémoire sont configurables. Par défaut, les agents lisent et écrivent directement ces fichiers de coordination avec leurs outils natifs (`Read`, `Write`, `Edit`), mais des outils et un chemin de base personnalisés peuvent être définis dans `.agents/mcp.json` :

```json
{
  "memoryConfig": {
    "provider": "file",
    "basePath": ".agents/state/memories",
    "tools": {
      "read": "Read",
      "write": "Write",
      "edit": "Edit"
    }
  }
}
```

---

## Voir aussi {#related}

- [Compétences](./skills.md) : comment une compétence est sélectionnée et comment ses ressources sont chargées
- [Workflows](./workflows.md) : workflows slash qui lisent les compétences
- [Exécution parallèle](./parallel-execution.md)
- [Résultats d’agents et reprise](../guide/agent-results-and-resume.md) : le cycle de vie `oma agent begin` → `oma agent verify` → `oma agent finish`
- [Modèles par agent](../guide/per-agent-models.md)
