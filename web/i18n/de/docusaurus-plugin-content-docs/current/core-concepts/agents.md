---
title: Agenten
description: Referenz für den Skill-Katalog von OMA (aus SKILL.md generiert), Dispatch-Rollen, Agentendefinitionen und ihre nativen Projektionen, Regeln pro Skill, Autorisierung und Klärung, Geltungsbereichsregeln, Workspace-Strategie, die Review-Schleife der Orchestrierung und den Laufzeitspeicher.
---

# Agenten

OMA trennt [Skills](../getting-started/glossary.md#skill), Dispatch-Rollen und [Agentendefinitionen](../getting-started/glossary.md#agent-definition). Ein Skill routet und lädt Domänenwissen; eine kanonische Rolle ist die Laufzeitidentität für den Dispatch; eine eingecheckte Definition gibt einem Subagenten eine vendor-native Persona. Diese Ebenen überschneiden sich bewusst. Entscheidend sind Aufgabenbereich und Akzeptanzkriterien, wenn Sie beurteilen, ob ein einzelner Skill genügt.

---

## Skill-Katalog {#skill-catalog}

Diese Tabelle ist die maßgebliche Liste der installierten Skills. Sie wird von `cli/scripts/generate-skill-catalog.mjs` aus dem Frontmatter jeder `.agents/skills/<name>/SKILL.md` generiert; führen Sie das Skript mit `--check` aus, um Abweichungen zu erkennen. Der Abschnitt `## References` in der SKILL.md jedes Skills listet dessen Ressourcendateien auf und gibt an, wann sie zu lesen sind.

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

## Dispatch-Rollen {#dispatch-roles}

Die Laufzeit dispatcht nach kanonischer Rolle. Jede Rolle hat genau eine eingecheckte Definition unter `.agents/agents/`, deren `skills:`-Frontmatter die geladenen Skills nennt. Der zuerst aufgeführte Skill ist für die Aufgabe zuständig.

| Rolle | Definitionsdatei | Ebenfalls akzeptiert | Skills |
|------|-----------------|---------------|--------|
| `pm` | `pm-planner.md` | `pm-planner` | oma-pm |
| `architecture` | `architecture-reviewer.md` | `architecture-reviewer` | oma-architecture |
| `design` | `design-reviewer.md` | `design-reviewer` | oma-design |
| `qa` | `qa-reviewer.md` | `qa-reviewer` | oma-qa |
| `judge` | `judge.md` | | keine: `/oma-mode` gibt ihm `judge-protocol.md` |
| `engineer` | `engineer.md` | | keine: der Auftrag nennt sie |
| `backend` | `backend-engineer.md` | `backend-engineer` | oma-backend |
| `frontend` | `frontend-engineer.md` | `frontend-engineer` | oma-frontend, oma-design |
| `mobile` | `mobile-engineer.md` | `mobile-engineer` | oma-mobile |
| `db` | `db-engineer.md` | `db-engineer` | oma-db |
| `debug` | `debug-investigator.md` | `debug-investigator` | oma-debug |
| `refactor` | `refactor-engineer.md` | `refactor-engineer` | oma-refactor |
| `docs` | `docs-curator.md` | `docs-curator` | oma-docs |
| `tf-infra` | `tf-infra-engineer.md` | `tf-infra-engineer` | oma-tf-infra |
| `explore` | `research-explorer.md` | `research-explorer`, `explorer` | oma-search, oma-market, oma-scholar |

Ein angehängtes Suffix `-agent` wird ebenfalls akzeptiert (`qa-agent` wird zu `qa` aufgelöst).

### Native Agentendateien {#native-agent-files}

Die Agentendefinitionen unter `.agents/agents/` sind die Quelle der Wahrheit. OMA projiziert sie für Laufzeiten mit Unterstützung für benutzerdefinierte Subagenten in vendor-native Dateien:

| Laufzeit | Native Agentendateien |
|---------|--------------------|
| Claude Code | `.claude/agents/<name>.md` |
| Codex CLI | `.codex/agents/<name>.toml` |
| Cursor | `.cursor/agents/`, für das neue Terminalprogramm (Grok Build 2) `.grok/agents/` |
| OpenCode | `.opencode/agents/` |
| Kiro | `.kiro/agents/` |
| Grok | `.grok/agents/` |
| CommandCode | `.commandcode/agents/` |
| Qwen Code | `.qwen/agents/` |

pi hat kein System für Agentendateien, daher fügt `oma agent spawn` die Persona der Definition direkt in den Prompt ein. Die generierten Dateien werden von `oma link`, `oma install` und `oma update` aktualisiert.

### Wie eine Rolle dispatcht wird {#how-a-role-is-dispatched}

Ordnet ein Workflow einen Agenten demselben Vendor wie die aktuelle Laufzeit zu, verwendet er zuerst die native Agentendatei dieser Laufzeit. Vendorübergreifende Aufgaben fallen auf `oma agent spawn` zurück.

```mermaid
flowchart TD
    task["Agent task"] --> resolve["Resolve the target vendor from oma-config"]
    resolve --> free{"model_preset: free?"}
    free -->|yes| spawn["oma agent spawn"]
    free -->|no| same{"Target vendor is the current runtime and a native path is verified?"}
    same -->|yes| native["Native subagent file"]
    same -->|no| spawn
```

> **Modell-Dispatch pro Agent:** Vendor, Modell und Aufwand jeder Rolle stammen aus `.agents/oma-config.yaml`. Mit `model_preset: auto`, dem Standard für neue Installationen, folgen Rollen ohne `agents:`-Überschreibung den nativen Agenten- und Modelleinstellungen der aktuellen Laufzeit; `model_preset: free` dispatcht immer über `oma agent spawn`. Siehe [Agentenmodelle](../guide/per-agent-models.md) für Konfigurationsdetails und [`oma doctor --profile`](../cli-interfaces/commands.md#doctor), um die aktive Matrix zu prüfen.

---

## Skill-Kategorien {#agent-categories}

| Kategorie | Skills | Zuständigkeit |
|----------|--------|---------------|
| **Ideenfindung** | oma-brainstorm | Ideen erkunden, Ansätze vorschlagen, Designdokumente erstellen |
| **Architektur** | oma-architecture | System-/Modul-/Service-Grenzen, Analyse im Stil von ADR/ATAM/CBAM, Trade-off-Aufzeichnungen |
| **Planung** | oma-pm | Anforderungszerlegung, Aufgabenaufschlüsselung, API-Verträge, Prioritätszuweisung |
| **Implementierung** | oma-frontend, oma-backend, oma-mobile, oma-db | Code in ihren jeweiligen Domänen schreiben |
| **Design** | oma-design | Design-Systeme, DESIGN.md, Tokens, Typografie, Farbe, Bewegung, Barrierefreiheit |
| **Infrastruktur** | oma-tf-infra | Multi-Cloud-Terraform-Bereitstellung, IAM, Kostenoptimierung, Policy-as-Code |
| **DevOps** | oma-dev-workflow | mise Task Runner, CI/CD, Migrationen, Release-Koordination, Monorepo-Automatisierung |
| **Observability** | oma-observability | Observability-Pipelines, Traceability-Routing, MELT+P-Signale (metrics/logs/traces/profiles/cost/audit/privacy), SLO-Management, Incident-Forensik, Transport-Tuning |
| **Qualität** | oma-qa | Sicherheitsaudit (OWASP), Performance, Barrierefreiheit (WCAG), Code-Qualitäts-Review |
| **Debugging** | oma-debug | Bug-Reproduktion, Grundursachenanalyse, minimale Korrekturen, Regressionstests |
| **Lokalisierung** | oma-translation | Kontextbewusste Übersetzung unter Bewahrung von Ton, Register und Fachbegriffen |
| **Koordination** | oma-orchestration | Automatisierte Multi-Agenten-Orchestrierung; gemeinsame Koordinationsregeln und manuelle schrittweise Koordination |
| **Git** | oma-scm | Conventional-Commits-Generierung, feature-basierte Commit-Aufteilung |
| **Suche & Retrieval** | oma-search | Such-Router für externe Quellen mit Quellenangaben (Context7-Dokumente, Web-Provider, Remote-Code über `gh`/`glab`, Abruf bekannter URLs) |
| **Retrospektive** | oma-recap | Werkzeugübergreifende Analyse von Konversationshistorien und themenbezogene Arbeitszusammenfassungen |
| **Dokumentenverarbeitung** | oma-hwp, oma-pdf | HWP-, Office- (DOCX/XLSX/PPTX) und PDF-zu-Markdown-Konvertierung für LLM/RAG-Ingest |
| **Dokumentation** | oma-docs | Dokumentationspflege: fehlerhafte Verweise, von einem Diff betroffene Dokumente, Übersetzungsdrift und Linting übersetzter Dokumente |
| **Erklärung** | oma-explanation | Offline-HTML-Erklärungen einer Codeänderung (Diff, PR, Branch, Commit-Bereich) oder eines Themas, Systems oder einer Frage |
| **Wissenschaftliches Schreiben** | oma-academic-writing, oma-scholar | Entwurf und Prüfung publikationsreifer akademischer Prosa sowie wissenschaftliche Recherche, Suche und Peer-Review mit Knows-Sidecars |
| **Sicherheit** | oma-security | Scannen von Anwendungsquellcode, Agenten-Skill-Paketen und MCP-Komponenten (Code-Review durch Lesen, Cisco-Scanner; Deepsec oder Cloudflare `security-audit` auf Anfrage) mit unabhängiger Validierung der Befunde und CI-Gates; Penetrationstests eines abgegrenzten Web-Testdeployments nur auf einer vom Benutzer bereitgestellten, geprüften ARTEX-Plattform |
| **Refactoring** | oma-refactor | Verhaltenserhaltende, inkrementelle Umstrukturierung mit Hotspot-Fokus, Sicherheitsnetzen aus Charakterisierungstests und kleinen reinen Refactor-Schritten |
| **Marktforschung** | oma-market | Schmerzpunkte, Trends, Wettbewerber und Entdeckung aus Community-Signalen mit absichtsabhängig automatisch gewählten SWOT-/Porter-5F-/PESTEL-Rahmen untersuchen |
| **Skill-Autorenschaft** | oma-skill-creation | OMA-Skills erstellen und prüfen |
| **Medienerzeugung** | oma-image, oma-slide, oma-video, oma-voice | KI-Bilderzeugung, HTML- und bearbeitbare PPTX-Präsentationsdecks, Kurz-/Erklär-/Demo-Video sowie lokales TTS/STT |

---

## Detaillierte Agenten-Referenz {#detailed-agent-reference}

Diese Zusammenfassungen erläutern die Domäne und die wichtigsten Regeln jedes Skills. Maßgeblich ist die SKILL.md des jeweiligen Skills: Ihr Abschnitt `## References` listet die Ressourcendateien und die Bedingung, unter der jede gelesen wird. Diese Seite übernimmt diese Listen daher nicht.

### oma-brainstorm

**Domäne:** Design-first-Ideenfindung vor Planung oder Implementierung.

**Einsatzbereich:** Neue Feature-Ideen erkunden, Benutzerabsichten verstehen, Ansätze vergleichen. Vor `/plan` für komplexe oder mehrdeutige Anfragen verwenden.

**Nicht verwenden bei:** Klaren Anforderungen (an oma-pm weitergeben), Implementierung (an Domänenagenten weitergeben), Code-Review (an oma-qa weitergeben).

**Kernregeln:**
- Keine Implementierung oder Planung vor der Design-Genehmigung
- Eine klärende Frage auf einmal (keine Bündel)
- Zwei oder drei tragfähige Ansätze vergleichen, wenn Alternativen die Entscheidung unterstützen; lassen die Rahmenbedingungen weniger zu, dies begründen, statt Optionen zu erfinden
- Das Design abschnittsweise vorstellen und dabei nur offene wesentliche Entscheidungen klären
- YAGNI: nur entwerfen, was benötigt wird

**Workflow:** Der `/brainstorm`-Workflow umfasst 7 Schritte: Kontext, Fragen, Ansätze (optional mit TRIZ-lite angestoßen), Design, Blind Review, Dokumentation (speichert nach `docs/decisions/`), Überleitung zu `/plan`.

---

### oma-architecture

**Domäne:** Software-/Systemarchitektur, einschließlich Modul- und Service-Grenzen, Trade-off-Analyse, Stakeholder-Synthese und Entscheidungsprotokollen.

**Einsatzbereich:** Auswahl oder Überprüfung der Systemarchitektur, Definition von Modul-/Service-/Ownership-Grenzen, Vergleich von Architekturoptionen mit expliziten Trade-offs, Untersuchung architektonischer Probleme (Change Amplification, versteckte Abhängigkeiten, umständliche APIs), Priorisierung von Architekturinvestitionen oder Refactorings, Verfassen von Architekturempfehlungen oder ADRs.

**Nicht verwenden bei:** Visuellen/Design-Systemen (oma-design verwenden), Feature-Planung und Aufgabenzerlegung (oma-pm verwenden), Terraform-Implementierung (oma-tf-infra verwenden), Bug-Diagnose (oma-debug verwenden), Sicherheits-/Performance-/Barrierefreiheits-Review (oma-qa verwenden).

**Methoden:** Diagnostisches Routing, Design-Twice-Vergleich, Risikoanalyse im ATAM-Stil, Priorisierung im CBAM-Stil, Entscheidungsprotokolle im ADR-Stil.

**Kernregeln:**
- Das Architekturproblem vor der Methodenwahl diagnostizieren
- Die leichteste hinreichende Methode für die aktuelle Entscheidung verwenden
- Architekturentwurf von UI-/Visualdesign und Terraform-Umsetzung unterscheiden
- Stakeholder-Agenten nur konsultieren, wenn die Entscheidung übergreifend genug ist, um die Kosten zu rechtfertigen
- Qualität der Empfehlung ist wichtiger als Konsens-Theater: breit beraten, explizit entscheiden
- Jede Empfehlung muss Annahmen, Trade-offs, Risiken und Validierungsschritte nennen
- Standardmäßig kostenbewusst: Implementierungskosten, Betriebskosten, Teamkomplexität, zukünftige Änderungskosten

---

### oma-pm

**Domäne:** Produktmanagement, einschließlich Anforderungsanalyse, Aufgabenzerlegung und API-Verträgen.

**Einsatzbereich:** Komplexe Features aufschlüsseln, Machbarkeit bestimmen, Arbeit priorisieren, API-Verträge definieren.

**Kernregeln:**
- API-first-Design: Verträge vor Implementierungsaufgaben definieren
- Jede Aufgabe enthält: Agent, Titel, Akzeptanzkriterien, Priorität, Abhängigkeiten
- Abhängigkeiten minimieren für maximale parallele Ausführung
- Sicherheit und Tests sind Bestandteil jeder Aufgabe (keine separaten Phasen)
- Aufgaben müssen von einem einzelnen Agenten abschließbar sein
- Den JSON-Plan als Übergabe an den Orchestrator ausgeben; der Orchestrator erstellt und verwaltet das Task-Board

**Ausgabe:** `.agents/results/plan-{sessionId}.json` mit numerischen Prioritätsstufen (`1` = unabhängig, niedrigere Stufen laufen zuerst) sowie der run-bezogene Bericht `result-{agentId}-{taskId}-{runId}-{sessionId}.md` im konfigurierten Memory-Speicher.

---

### oma-frontend

**Domäne:** Web-UI in React/Next.js oder Angular mit TypeScript. React-Projekte verwenden FSD-lite; Angular-Projekte folgen `resources/angular-rules.md`.

**Einsatzbereich:** Benutzeroberflächen, Komponenten, clientseitige Logik, Styling, Formularvalidierung, API-Integration.

**Tech-Stack:**
- React + Next.js (Server-Components Standard, Client-Components für Interaktivität)
- TypeScript (strict)
- TailwindCSS v4 + shadcn/ui (schreibgeschützte Primitiven, Erweiterung via cva/Wrapper)
- FSD-lite: Root `src/` + Feature `src/features/*/` (keine Feature-übergreifenden Imports)

**Bibliotheken (React/Next.js-Projekte):**
| Zweck | Bibliothek |
|---------|---------|
| Datum | luxon |
| Styling | TailwindCSS v4 + shadcn/ui |
| Hooks | ahooks oder @mantine/hooks |
| Hilfsfunktionen | es-toolkit |
| Typen | type-fest |
| URL-Status | nuqs |
| Server-Status | TanStack Query (von orval generierte Hooks bei vorhandener OpenAPI-Spezifikation) |
| Client-Status | Jotai oder Zustand, nach Zweck gewählt, ohne Standardvorgabe (Verwendung minimieren) |
| Formulare | @tanstack/react-form + Zod |
| Authentifizierung | better-auth |
| Animation | motion (`motion/react`) für neue Projekte |

**Kernregeln:**
- shadcn/ui zuerst, Erweiterung via cva, niemals `components/ui/*` direkt modifizieren
- Design-Tokens 1:1-Zuordnung (niemals Farben hardcoden)
- Request-Proxy: eine bestehende `proxy.ts`-Konvention von Next.js 16+ beibehalten; vor dem Vorschlag einer Umbenennung in `middleware.ts` die installierte Version und das Routing prüfen
- Den gesamten Weg des Werts dateiübergreifend vom Besitzer bis zum Leser verfolgen: 3 oder mehr Komponentengrenzen mit Zwischenkomponenten, die den Wert nur weiterreichen, sind Prop-Drilling. Die erste passende Strategie wählen: (1) Serverzustand aus TanStack Query oder URL-Zustand aus nuqs direkt am Verbrauchsort lesen; (2) Komponenten über `children` oder Slots zusammensetzen; (3) nur wenn Komposition nicht passt, Jotai-Atoms oder Zustand des Projekts für tatsächlich gemeinsam genutzten Clientzustand verwenden. Server-/URL-Zustand nicht in einen Client-Store verschieben und nicht alle drei Strategien verlangen.
- Absolute Imports mit `@/` sind Pflicht
- FCP-Ziel < 1 s
- Responsive Breakpoints: 320px, 768px, 1024px, 1440px

**Qualitäts-Gate-Checkliste:**
- Barrierefreiheit: ARIA-Labels, semantische Überschriften, Tastaturnavigation
- Mobil: auf mobilen Viewports verifiziert
- Performance: kein CLS, schnelle Ladezeit
- Resilienz: Error Boundaries und Lade-Skelette
- Tests: Logik durch Vitest abgedeckt
- Qualität: Typecheck und Lint bestehen

---

### oma-backend

**Domäne:** APIs, serverseitige Logik, Authentifizierung, Datenbankoperationen.

**Einsatzbereich:** REST-/GraphQL-APIs, die für eine API-Änderung benötigten Datenzugriffe und Migrationen, Authentifizierung, serverseitige Geschäftslogik, Hintergrundjobs.

**Nicht verwenden bei:** Schemamodellierung, Indexdesign und Query-Tuning (oma-db verwenden), Frontend-UI (oma-frontend verwenden), Mobile-Code (oma-mobile verwenden).

**Architektur:** Router (HTTP) -> Service (Geschäftslogik) -> Repository (Datenzugriff) -> Modelle.

**Stack-Erkennung:** Liest zuerst Projektmanifeste (pyproject.toml, package.json, Cargo.toml, go.mod usw.) und bestehenden Code, um Sprache und Framework zu bestimmen. Die Stack-Referenz dient als Ergänzung: `stack/`, sofern vorhanden, andernfalls das passende `variants/<language>/`. Ein installiertes Projekt mit gewähltem Preset enthält `stack/` und kein `variants/`; Plugin- und Quell-Layouts enthalten `variants/` und kein `stack/`. Trifft keines von beiden zu, fragt der Agent beim Benutzer nach oder schlägt `/stack-set` vor.

**Mitgelieferte Presets:** Python (Litestar mit SQLAlchemy 2 (async) über Advanced Alchemy, msgspec-Modelle, integrierte JWT-Authentifizierung), Node.js (NestJS + Prisma, getestet mit Vitest) und Rust (Axum + SQLx). Ein Projekt, das mit dem früheren FastAPI-Preset installiert wurde, behält FastAPI. Diese Standards gelten nur, wenn im Zielprojekt noch keine Stack-Entscheidung feststeht; eine abgegrenzte Änderung berechtigt nicht zu einer Stack-Migration.

**Kernregeln:**
- Clean Architecture: keine Geschäftslogik in Route-Handlern
- Alle Eingaben mit der Validierungsbibliothek des Projekts validiert
- Nur parametrisierte Abfragen (niemals String-Interpolation in SQL)
- JWT + Argon2id für Authentifizierung (bcrypt ist für Legacy-Kompatibilität zulässig); Rate-Limiting für Auth-Endpunkte
- Async wo unterstützt; Typannotationen auf allen Signaturen
- Benutzerdefinierte Exceptions über zentrales Fehlermodul
- Explizite ORM-Ladestrategie, Transaktionsgrenzen, sicherer Lebenszyklus
- Verifikationsbefehle werden aus dem Projekt gewählt (bevorzugt der `verify:`-Block aus `stack/stack.yaml`) und nur ausgeführt, wenn der Benutzer oder der aktive Workflow sie verlangt; nicht ausgeführte Prüfungen werden gemeldet

<!-- oma-docs:ignore-start -->
Die Stack-Referenz enthält `stack.yaml` (die strukturierte Deklaration und den `verify:`-Vertrag, den `oma verify agent backend` ausführt), `tech-stack.md`, `snippets.md` und `api-template.*`. `/stack-set` erzeugt anhand der erkannten Codebasis ein projektspezifisches `stack/`.
<!-- oma-docs:ignore-end -->

---

### oma-mobile

**Domäne:** Plattformübergreifende und native mobile Apps (Flutter, React Native, native Swift-iOS-Apps und native Kotlin-Android-Apps).

**Einsatzbereich:** Native mobile Apps (iOS + Android), mobilspezifische UI-Muster, Plattformfunktionen (Kamera, GPS, Push-Benachrichtigungen), Offline-first-Architektur sowie native Swift-iOS-Apps mit SwiftUI und `swift-openapi-generator`.

**Architektur:** Clean Architecture: Domäne -> Daten -> Präsentation. Für Swift-iOS: Projektstruktur `App/Core/Features/Shared`. Für Kotlin-Android: Struktur `app/{ui,data,di}` + `api-client`. Geschäftslogik gehört niemals in Widgets, Views oder Composables.

**Tech-Stacks:**
- Flutter/Dart: Riverpod/Bloc (Zustandsverwaltung), Dio mit Interceptors (API), GoRouter (Navigation), Material Design 3 (Android) + iOS HIG.
- React Native: Zustand + TanStack Query (Zustandsverwaltung), axios hinter TanStack-Query-Hooks (API).
- Native Swift-iOS-Apps (iOS 17+): SwiftUI + `@Observable` (Observation-Framework), Apples `swift-openapi-generator` für API-Clients, Layout `App/Core/Features/Shared`.
- Native Kotlin-Android-Apps (API 26+): Jetpack Compose + Material 3, `@HiltViewModel` + `StateFlow`, OpenAPI-Generator-Clients (`kotlin` / `jvm-ktor`) über Ktor mit injizierter OkHttp-Engine, Layout `app/{ui,data,di}` + `api-client`.

**Kernregeln:**
- Zustandsverwaltung über die Lösung der jeweiligen Variante (Flutter: Riverpod/Bloc; React Native: Zustand + TanStack Query; Swift: `@MainActor @Observable`; Kotlin: `@HiltViewModel` + `StateFlow`); kein rohes `setState` und kein Ad-hoc-Zustand für komplexe Logik
- Ressourcen entsprechend dem Lebenszyklus der Plattform freigeben: Flutter-Controller in `dispose()`, Effekt-Cleanups in React Native, strukturiertes `.task {}` in Swift, `viewModelScope` in Kotlin
- Plattform-Transport mit Auth-, Retry- und Logging-Interceptors nutzen; Offline-Zustand sauber abfangen
- 60-fps-Ziel; jede Plattform abdecken, für die die App ausgeliefert wird
- Secrets nur im sicheren Speicher ablegen (`flutter_secure_storage`, Keychain, `react-native-keychain`, Speicher auf Basis von Android Keystore)
- E2E-Tests für kritische Nutzerflüsse: Maestro (Flutter, React Native, Kotlin) oder XCUITest (natives Swift)
- Tests und E2E-Prüfungen nur ausführen, wenn der Benutzer oder der aktive Workflow sie verlangt; Builds nur auf ausdrückliche Anforderung starten
- Swift: Unter iOS 17+ `@Observable` statt `ObservableObject` verwenden; API-Clients aus OpenAPI-Spezifikationen mit `swift-openapi-generator` generieren
- Kotlin: Für Endpunkte aus der Spezifikation die generierten `*Api`-Klassen aufrufen; Ktor dient als engine-agnostische Schicht, sodass beim Erstellen des Clients die OkHttp-Engine injiziert und in Tests durch `MockEngine` ersetzt wird

**Plattform-Varianten:** `variants/` liefert `flutter/`, `react-native/`, `swift-ios/` und `kotlin-android/`, jeweils mit `stack.yaml`, `tech-stack.md` und `snippets.md` (Datenschicht-, Zustands-, Screen- und Testmuster einschließlich API-Service- bzw. Repository-Snippet), dazu das gemeinsame `stack.schema.json`. Der Agent nutzt `stack/`, sofern vorhanden, und liest andernfalls direkt das passende `variants/<platform>/`; `/stack-set` schreibt `stack/` auf Basis des erkannten Projekts anhand der Variante. Ein ohne Variante installierter Skill behält sein `variants/`-Verzeichnis.

---

### oma-db

**Domäne:** Datenbankarchitektur für SQL-, NoSQL- und Vektordatenbanken.

**Einsatzbereich:** Schema-Design, ERD, Normalisierung, Indizierung, Transaktionen, Kapazitätsplanung, Backup-Strategie, Migrationsdesign, Vektordatenbank-/RAG-Architektur, Anti-Pattern-Review, Compliance-bewusstes Design (ISO 27001/27002/22301).

**Standard-Workflow:** Erkunden (Entitäten, Zugriffsmuster, Volumen identifizieren) -> Entwerfen (Schema, Constraints, Transaktionen) -> Optimieren (Indizes, Partitionierung, Archivierung, Anti-Patterns).

**Kernregeln:**
- Zuerst das Modell wählen, dann die Engine
- 3NF-Standard für relational; BASE-Tradeoffs für verteilt dokumentieren
- Alle drei Schema-Schichten dokumentieren: extern, konzeptionell, intern
- Integrität als erstklassiges Prinzip: Entitäts-, Domänen-, referentielle und Geschäftsregel-Integrität
- Nebenläufigkeit ist niemals implizit: Transaktionsgrenzen und Isolationsebenen definieren
- Vektordatenbanken sind Abruf-Infrastruktur, nicht Quellsystem
- Vektorsuche niemals als direkten Ersatz für lexikalische Suche behandeln

**Erforderliche Ergebnisse:** Zusammenfassung des externen Schemas, konzeptionelles Schema, internes Schema, Datenstandards-Tabelle, Glossar, Kapazitätsschätzung, Backup-/Recovery-Strategie. Für Vektor/RAG: Embedding-Versionierungsrichtlinie, Chunking-Richtlinie, hybride Abrufstrategie.

---

### oma-design

**Domäne:** Visuelle Systeme, `DESIGN.md` und Redesign-Richtung: Entscheidungen zu Typografie, Layout, Farbe, Bewegung und Interaktionsdesign.

**Einsatzbereich:** Visuelle Systeme oder eine tragende Designrichtung definieren oder überarbeiten, eine bestehende UI prüfen oder eine gewählte Richtung verfeinern, Designentscheidungen aus bestehender UI, Screenshots oder bereitgestellten Referenzen extrahieren.

**Nicht verwenden bei:** Anwendungs-UI implementieren oder framework-spezifische Tokens exportieren (oma-frontend oder oma-mobile verwenden), Produktumfang planen (oma-pm verwenden), ein Bild generieren (oma-image verwenden), allgemeiner Korrektheits- oder Sicherheitsreview (oma-qa oder oma-security verwenden).

**Supplier-Auswahl:** Der Skill löst die Design-Intention des Projekts auf und lädt über `resources/external-design-skills.md` je Vorgang einen externen Design-Skill:

| Vorgang | Supplier |
|---------|----------|
| Visuelle Richtung für Dashboards, Admin-Panels, SaaS-Produkt-UIs oder interne Tools | Interface Design |
| Review von Hierarchie, Dichte, Konsistenz oder handwerklicher Qualität einer Produkt-UI nach der Implementierung | Interface Design `design-review` |
| Sonstige Kritik bestehender UIs, Barrierefreiheits- oder technisches Audit, Feinschliff oder Systemextraktion | Impeccable |
| Sonstige neue Web-Art-Direction oder eine autorisierte visuelle Überarbeitung | Taste |
| Reine Dokumentations- oder Token-Vertragsaufgabe ohne neue visuelle Bewertung | Bleibt lokal |

**Workflow:** UI, Design-Artefakte und Brief prüfen sowie Umfang, Plattform, bestehenden Stack, Sprachen, Markenerhalt und Verifikation festlegen -> Supplier auswählen und laden -> das Ergebnis auf die gewünschte Entscheidung oder das Artefakt anwenden -> das betroffene Ergebnis mit `resources/checklist.md` prüfen und die Implementierung an den Frontend- oder Mobile-Spezialisten übergeben.

**Kernregeln:**
- `.design-context.md` und `DESIGN.md` wiederverwenden, sofern vorhanden; `DESIGN.md` nur aktualisieren, wenn sich das visuelle System ändert, und `.design-context.md` nur anlegen, wenn ein substanzieller Erkundungsdurchlauf die Entscheidung stützt
- Eine abgegrenzte Korrektur nutzt die betroffene UI und die bestehenden Tokens weiter und benötigt kein Erkundungsdokument
- Bei einer bestehenden Website oder App `resources/redesign-protocol.md` folgen und vor einem Vorschlag zwischen Preserve und Overhaul einordnen
- Bestehende Marke, Inhalte, URLs, Navigation, Formularverträge, Analytics und Rechtstexte innerhalb des autorisierten Umfangs beibehalten
- Vorhandene Schriftarten beibehalten, sofern geeignet; bei ko/ja/zh Glyphenabdeckung, Fallback, Zeilenumbruch und lesbare Metriken prüfen
- WCAG AA ist das Standardziel für Barrierefreiheit, oder das strengere des Projekts; Anforderungen an Responsiveness, reduced-motion und Plattform gehen in den gewählten Supplier ein
- Tatsächliche Projekt-Assets und -Aussagen verwenden; Konzepte und Platzhalter kennzeichnen
- Den bestehenden Implementierungs-Stack beibehalten; CSS, Tailwind, Komponentenbibliothek-Syntax und Abhängigkeiten liegen beim Implementierungs-Spezialisten
- Reine Review-Vorgänge bleiben schreibgeschützt
- Nur bei einer wesentlichen offenen Entscheidung nachfragen; ein ausdrücklich angeforderter, nicht verfügbarer Supplier wird gemeldet und nicht ersetzt

**Ausgabe:** Die angeforderte Designentscheidung, Befunde oder Implementierungsübergabe mit beobachteten Nachweisen, gewähltem Supplier und Vorgang sowie Fähigkeits- oder Verifikationsgrenzen. `DESIGN.md` und `.design-context.md` werden nur geschrieben, wenn die oben genannten Bedingungen zutreffen. Stitch und getdesign sind optionale Eingaben.

---

### oma-tf-infra

**Domäne:** Infrastructure-as-Code mit Terraform, Multi-Cloud.

**Einsatzbereich:** Bereitstellung auf AWS/GCP/Azure/Oracle Cloud, Terraform-Konfiguration, CI/CD-Authentifizierung (OIDC), CDN/Load-Balancer/Storage/Netzwerk, Zustandsverwaltung, ISO-Compliance-Infrastruktur.

**Cloud-Erkennung:** Liest Terraform-Provider und Ressourcenpräfixe (`google_*` = GCP, `aws_*` = AWS, `azurerm_*` = Azure, `oci_*` = Oracle Cloud). Enthält eine vollständige Multi-Cloud-Ressourcenzuordnungstabelle.

**Kernregeln:**
- Provider-agnostisch: Cloud aus Projektkontext erkennen
- Remote-State mit Versionierung und Locking
- OIDC-first für CI/CD-Authentifizierung
- Immer Plan vor Apply
- Minimale IAM-Berechtigungen
- Alles taggen (Environment, Project, Owner, CostCenter)
- Keine Secrets im Code
- Alle Provider und Module versionspinnen
- Kein Auto-Approve in der Produktion

---

### oma-dev-workflow

**Domäne:** Monorepo-Aufgabenautomatisierung und CI/CD.

**Einsatzbereich:** Dev-Server starten, Lint/Format/Typecheck über Apps hinweg ausführen, Datenbankmigrationen, API-Generierung, i18n-Builds, Produktions-Builds, CI/CD-Optimierung, Pre-Commit-Validierung sowie das Konfigurieren sprachspezifischer Lint-, Format- und Typecheck-Tools, Dockerfile-Linting und commitlint.

**Kernregeln:**
- `mise run`-Tasks statt direkter Paketmanager-Befehle verwenden; sie mit `mise tasks --all` ermitteln und die Definition eines unbekannten Tasks vor der Ausführung lesen
- Lint und Tests für den geänderten Bereich ausführen; CI sollte unveränderte Apps überspringen
- Commit-Nachrichten mit commitlint über einen lokal bereitgestellten `commit-msg`-Hook validieren; niemals Pakete aus einem Git-Hook herunterladen
- Prüf-Tasks nicht-mutierend halten: `lint`, `format:check` und `typecheck` bereitstellen und das mutierende `format` getrennt halten
- Ein übersprungener Validierungslauf gilt nicht als bestanden; ein Checker, der nicht laufen kann, wird als unvollständig gemeldet und nicht durch einen Platzhalter oder Build ersetzt
- Hermetische Tests bevorzugen; Tests, die Docker oder externe Dienste benötigen, gehören in einen separaten Opt-in-Integrationstask außerhalb der Standard-Hooks und erforderlichen CI-Gates
- Niemals Secrets fest in `mise.toml` hinterlegen; niemals destruktive Tasks ohne Bestätigung ausführen

**Ressourcen:** `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md` (Migrationen, optionale lokale Docker-Infrastruktur, API-Client-Generierung, i18n-Builds), `release-coordination.md` und `troubleshooting.md`, jeweils bei ihrem angegebenen Auslöser geladen.

---

### oma-observability

**Domäne:** Intent-basierter Observability- und Traceability-Router über Schichten, Grenzen und Signale hinweg.

**Einsatzbereich:**
- Pipeline-Aufbau: OTel SDK + Collector + Vendor-Backend
- Traceability über Service- und Domänengrenzen hinweg: W3C-Propagatoren, Baggage, Multi-Tenant, Multi-Cloud
- Transport-Tuning: UDP/MTU-Schwellenwerte, OTLP gRPC vs. HTTP, Collector DaemonSet vs. Sidecar-Topologie, Sampling-Rezepte
- Incident-Forensik: 6-dimensionale Lokalisierung (code / service / layer / host / region / infra)
- Auswahl der Vendor-Kategorie: OSS Full-Stack vs. kommerzielles SaaS vs. High-Cardinality-Spezialist vs. Profiling-Spezialist
- Observability-as-Code: Grafana-Jsonnet-Dashboards, PrometheusRule CRD, OpenSLO YAML, SLO-Burn-Rate-Alerts
- Meta-Observability: Pipeline-Selbst-Health, Clock-Skew, Cardinality-Guardrails, Retention-Matrix
- MELT+P-Signalabdeckung: metrics, logs, traces, profiles, cost, audit, privacy
- Aufrufe von Sprachmodellen: Antwortzeit, Tokens und Fehler, ohne Prompts oder Antworten aufzuzeichnen
- Migrationen von Log-Pipelines, bewertet anhand der aktuellen Upstream-Unterstützung und der Projektanforderungen

**Nicht verwenden bei:** Prompt-Versionen, Evaluierungen und Qualitätswerten von LLM-Apps (Langfuse, Arize Phoenix, LangSmith, Braintrust verwenden), Data-Pipeline-Lineage (OpenLineage + Marquez, dbt test, Airflow Lineage), IoT / Rechenzentrums-Physical-Layer-Telemetrie (Nlyte, Sunbird, Device42), Chaos-Engineering-Orchestrierung (Chaos Mesh, Litmus, Gremlin, ChaosToolkit), GPU-/TPU-Infrastruktur (NVIDIA DCGM Exporter), Software-Supply-Chain (sigstore, in-toto, SLSA), Incident-Response-Workflow / Paging (PagerDuty, Jira Service Management, Grafana Cloud IRM), vollständiger TLS-Paketinspektion, Sicherheitsscans oder Penetrationstests (oma-security verwenden; dieser Skill deckt nur Sicherheitstelemetrie ab), Single-Vendor-Setup, das bereits vom vendor-eigenen Skill abgedeckt ist.

**Kernregeln:**
- Intent vor dem Routing klassifizieren: setup | migrate | investigate | alert | trace | tune | route
- Ressourcen anhand ihrer Auslöser laden: das Ausführungsprotokoll, den einen durch die Intent-Route gewählten Leitfaden und anschließend nur dann einen Layer-, Boundary-, Signal- oder Transport-Leitfaden, wenn sein Auslöser zutrifft. Keine Referenz wird vorab pauschal geladen
- `resources/vendor-categories.md` nur verwenden, wenn eine Kategorieauswahl oder Vendor-Delegation erforderlich ist; an vendor-eigene Skills delegieren, statt Vendor-Dokumentation zu duplizieren
- Den einen Transport-Leitfaden laden, der zum beobachteten Problem passt: UDP/MTU, OTLP-Protokoll, Collector-Topologie oder Sampling
- Vor dem Abschluss eines Setups Pipeline-Health, Zeitsynchronisation, Kardinalitätsgrenzen und Retention anhand der Projektanforderungen verifizieren und nicht ausführbare Prüfungen festhalten
- Aktuellen Upstream-Support, Attribut-Stabilität und Migrationshinweise anhand offizieller Dokumentation und CNCF-Status prüfen, wenn sie die Empfehlung beeinflussen. Referenzdateien enthalten keine dateispezifischen Spec-Versionspins; `resources/standards.md` enthält die zentrale Aussage zur Aktualität von Spec und Semconv
- W3C Trace Context als Standard-Propagator, bei Bedarf mit Cloud-Übersetzungen aus `resources/boundaries/cross-application.md`
- PII-Redaction und sampling-bewusste Baggage-Kontrollen bei der Erfassung anwenden; Aufbewahrungs-, Lösch- und Audit-Anforderungen für das Zielsystem prüfen
- Funktionsfähige Konfiguration oder ausdrücklich gekennzeichnete Vorschläge liefern; Gerüste und unverifizierte Prüfungen gelten nicht als abgeschlossenes Setup

Die Leitfäden umfassen vier Schichten (L3, L4, Mesh, L7), vier Grenzen (Multi-Tenant, Cross-Application, SLO, Release) und sieben Signale (Metrics, Logs, Traces, Profiles, Cost, Audit, Privacy).

---

### oma-qa

**Domäne:** Qualitätssicherung für Sicherheit, Performance, Barrierefreiheit und Code-Qualität.

**Einsatzbereich:** Abschließendes Review vor dem Deployment, Sicherheitsaudits, Performance-Analyse, Barrierefreiheits-Compliance, Testabdeckungsanalyse.

**Nicht verwenden bei:** Scanner-gestützten Scans, Penetrationstests, Befundvalidierung oder Sicherheits-CI-Gates (oma-security verwenden), Erstimplementierung und neuen Features (die Domänen-Agenten verwenden).

**Review-Reihenfolge:** Sicherheit und Korrektheit, Performance, Barrierefreiheit, Code-Qualität. Der Bericht ist nach Schweregrad sortiert, unabhängig vom Bereich.

**Schweregrade:**
- **CRITICAL**: Sicherheitslücke, Risiko von Datenverlust
- **HIGH**: Blockiert den Start
- **MEDIUM**: In diesem Sprint beheben
- **LOW**: Backlog

**Kernregeln:**
- Jeder Befund muss Datei:Zeile, Beschreibung und Korrektur enthalten
- Die automatisierten Prüfungen auswählen, die zum erkannten Stack und Review-Umfang passen (z. B. eine Abhängigkeitsprüfung, statische Sicherheitsanalyse oder eine Laufzeit-Performance-Prüfung); statisch prüfen, wenn ein Tool oder Ziel nicht verfügbar ist
- Lint-, Test- und Coverage-Befehle des Projekts ausführen, wenn die Review-Anforderung oder der aktive Workflow diesen Nachweis verlangt; andernfalls als nicht ausgeführt melden
- Jeder Defektbefund muss reproduzierbar sein; Hypothesen und nicht verfügbare Prüfungen werden als Verifikationslücken festgehalten, und es wird kein PASS erteilt, solange erforderliche Prüfungen unverifiziert bleiben
- Sicherheitsbefunde sind hier Code-Review-Befunde; Scanner-Kandidaten, Exploit-Nachweise und die Einstufungen `confirmed` / `needs_validation` gehören zu oma-security
- Behebungscode bereitstellen, nicht nur Beschreibungen
- Für Vitest-, pytest- und Dart-Tests (`package:test`, `flutter_test`) das Test-Smell-Audit (`resources/test-smell-audit.md`) ausführen, sofern `oma-code` der Code-Intelligence-Provider ist. Es meldet general fixture, eager test, lazy test, dependent test, verbose test, overcommented test, complex snapshot mit Datei, Symbol und Beleg, für Dart außerdem die Test-Smells, die kein Dart-Lint meldet (fehlende, bedingte und redundante Assertions, Ausnahmebehandlung mit try/catch, feste Wartezeiten, Skips ohne Begründung, doppelte Namen, leere Tests, `debugPrint`); die Befunde werden in den Tests behoben, nicht unterdrückt

---

### oma-debug

**Domäne:** Bug-Diagnose und -Behebung.

**Einsatzbereich:** Vom Benutzer gemeldete Bugs, Abstürze, Performance-Probleme, intermittierende Fehler, Race Conditions, Regressions-Bugs.

**Methodik:** Zuerst reproduzieren, dann diagnostizieren. Niemals Korrekturen erraten.

**Kernregeln:**
- Grundursache identifizieren, nicht nur Symptome
- Minimale Korrektur: nur das Notwendige ändern
- Jede Korrektur erhält einen Regressionstest. Verlangt der Benutzer oder der aktive Workflow Prüfungen, diesen mit der ursprünglich fehlschlagenden Prüfung ausführen (rot vor der Korrektur, grün danach); andernfalls die Befehle nennen und als nicht ausgeführt melden
- Breitere Testsuiten nur ausführen, wenn der Benutzer oder der aktive Workflow sie verlangt; andernfalls als nicht ausgeführt melden
- Nach ähnlichen Mustern an anderen Stellen suchen
- Einen Bug-Bericht unter `.agents/results/bugs/` schreiben, wenn der Benutzer oder der aktive Workflow ihn verlangt oder der Bug CRITICAL/HIGH ist (Vorlage: `resources/bug-report-template.md`)

**Verwendete Code-Intelligenz-Tools (`oma-code`, Serena oder Gortex):**
- `code_symbols`, `find_symbol` oder Gortex-Symbolnavigation: Funktion lokalisieren
- `code_references`, `find_referencing_symbols` oder Gortex-Impact-Analyse: alle Verwendungen finden
- `code_search`, `search_for_pattern` oder Gortex-Suche: ähnliche Probleme finden

---

### oma-translation

**Domäne:** Kontextbewusste mehrsprachige Übersetzung.

**Einsatzbereich:** UI-Strings, Dokumentation, Marketingtexte übersetzen, vorhandene Übersetzungen prüfen, Glossare erstellen.

**Übersetzungsmethode:** Vier Schritte: Bedeutung und geschützte Syntax lesen, Register wählen, in der Zielsprache rekonstruieren und den passenden Autorenstil bewahren. Die Verifikation richtet sich nach dem Inhaltsrisiko: Geschützte Syntax und Struktur werden immer geprüft; bei inhaltlich anspruchsvollen Texten und im Review-Modus wird zusätzlich die Rubrik angewendet (Natürlichkeit, Genauigkeit, Register, Terminologie, technische Integrität).

**Kernregeln:**
- Vorhandene Locale-Dateien zuerst scannen, um Konventionen zu übernehmen
- Bedeutung übersetzen, nicht Wörter
- Emotionale Konnotationen bewahren
- Niemals wörtliche Übersetzungen produzieren
- Niemals Register innerhalb eines Textes mischen
- Domänenspezifische Terminologie unverändert beibehalten

---

### oma-orchestration

**Domäne:** Automatisierte Multi-Agenten-Koordination via CLI-Spawning.

**Einsatzbereich:** Komplexe Features, die mehrere parallele Agenten erfordern, automatisierte Ausführung, Full-Stack-Implementierung.

**Limits:** 3 Agenten gleichzeitig, 3 Versuche pro Aufgabe und 2 Review-Runden pro Änderung. Sie stehen in `.agents/skills/_shared/core/dispatch.md`. Modell-, Vendor- und Budgeteinstellungen kommen aus der Projektkonfiguration.

**Ablauf:** die Schritte von [`/work`](./workflows.md#work): planen → starten → warten → prüfen → zusammenführen → Review → beheben → berichten.

**Aufgaben-Referenzen:** Jede Aufgabe wird mit den Beschreibungen der installierten Skills abgeglichen, und der Koordinator wählt die benötigten Referenzen aus. Ein eindeutig passender Skill genügt; der Satz wird nur erweitert, wenn die Klassifizierung unsicher ist oder eine Abhängigkeit eine weitere Domäne erfordert. Die Auswahl und ihre Begründung werden als Koordinationsnotizen im Task-Board festgehalten; der Launcher erzwingt sie nicht.

**Agenten-zu-Agenten-Review-Schleife:** siehe [Orchestrierungs-Ablauf](#orchestration-flow) für die Prüfungen und die Limits.

**Sitzungsbelege:** Hält bei Bedarf wesentliche Korrekturen und beurteilte Review-Befunde mit Ursache, Auswirkung und Verifikation fest. Es gibt weder eine Strafpunktzahl noch eine durch einen Punktestand ausgelöste Pause.

---

### oma-scm

**Domäne:** Software Configuration Management (SCM) und Git, einschließlich Branching, Merges, Worktrees, Baselines, Audit-Bereitschaft und Conventional Commits.

**Einsatzbereich:** Nach Codeänderungen (`/scm`), bei Merge-Konflikten, Branch-Strategie, Releases/Tags oder jeder Frage zum Konfigurationsmanagement eines Repositorys.

**Commit-Typen:** feat, fix, docs, style, refactor, perf, test, chore, build, ci, revert.

**Workflow (Commits):** Änderungen analysieren → bei Bedarf nach Feature aufteilen → Typ → Scope → Beschreibung (Imperativ, unter 72 Zeichen, Kleinschreibung, kein abschließender Punkt) → mit expliziten Pfaden committen.

**Regeln:**
- `git add -A` oder `git add .` nicht ohne ausdrückliche Autorisierung verwenden
- Niemals Secrets-Dateien committen
- Beim Staging immer Dateien explizit angeben
- Die Nachricht in eine Datei schreiben und mit `git commit -F <message-file>` committen
- Geteilte Historie nicht ohne ausdrückliche Autorisierung umschreiben; `--force-with-lease` verwenden, niemals einfaches `--force`
- Co-Author-Trailer werden nur eingefügt, wenn die wirksame Konfiguration `scm.co_author` sie aktiviert und Name und E-Mail-Adresse bereitstellt.

---

### oma-search

**Domäne:** Such-Router für externe Quellen. Er wählt den Kanal aus, den eine Anfrage benötigt, und liefert Quellen samt Belegen und Grenzen des Abrufs zurück.

**Routen:**

| Route | Ausführung | Umfang |
|-------|------------|--------|
| `docs` | Bibliotheksauflösung und Abfragen über Context7; bei Bedarf Suche auf offiziellen Websites | Offizielle Dokumentation innerhalb der angeforderten Versionsgrenzen |
| `web` | Das konfigurierte `providers.web`: Laufzeit-Tools für `native`, ein CLI-Adapter für `brave` oder `exa` | Auffinden relevanter URLs zu einer Anfrage |
| `code` | `oma search code` über den gewählten Code-Host (`gh` oder `glab`) | Remote-Implementierungstreffer innerhalb der Host- und Repository-Grenzen |
| `fetch` | Ein verfügbarer URL-Reader oder `oma search fetch <url>` | Lesen einer bereits angegebenen oder gefundenen URL |

**Einsatzbereich:** Bibliotheksdokumentation, Webrecherche, Remote-Codesuche, Lesen bekannter URLs sowie Anfragen, bei denen der externe Quellenkanal gewählt werden muss. Andere Skills nutzen ihn, um externe Quellen zu beziehen.

**Nicht verwenden bei:** Ausschließlich lokaler Codebase-Erkundung (konfigurierte Code-Intelligenz direkt verwenden), Git-Historien- oder Blame-Analyse (oma-scm verwenden), Architektur-Analyse (oma-architecture verwenden).

**Kernregeln:**
- Explizites `--docs`, `--code` oder `--web` wählt die Route; andernfalls wählt der Skill eine primäre Route und nutzt `resources/intent-rules.md` nur dann, wenn die Auswahl unklar ist
- Eine weitere Route wird nur ergänzt, wenn die verbleibende Evidenzlücke dies erfordert; der Skill führt standardmäßig keinen Fan-out durch
- `--strict` verlangt geeignete Primär- oder offizielle Quellen mit geprüften Belegen; `--wide` schließt breitere Ergebnisse samt ihren Einschränkungen ein; `--gitlab` wählt GitLab als Code-Host
- Ergebnisse enthalten die Quell-URL oder Dateireferenz, Route, den tatsächlich genutzten Provider, Quelltyp, Lesestatus der Inhalte, unterstützende Belege und wesentliche Einschränkungen
- Such-Snippets und Auszüge sind begrenzte Belege; nicht gelesene Quellen werden als solche gekennzeichnet
- Keine künstlichen Trust-Scores: Ein Providername oder Domain-Label verifiziert keine einzelne Behauptung. `oma search trust <domain>` ist eine optionale Domain-Diagnose, und `resources/source-provenance.md` greift, wenn die Herkunft einer Einordnung bedarf
- Ein nicht verfügbarer, nicht authentifizierter oder rate-limitierter Web-Provider wird gemeldet; eine ausdrückliche Provider-Wahl wird nicht stillschweigend durch native Suche ersetzt
- Eine Suche ohne Kandidaten-URLs wird innerhalb der ursprünglichen Bedingungen verfeinert oder als ergebnislos gemeldet; URL-Abruf ersetzt keine fehlenden Suchergebnisse
- Erfüllt keine Quelle `--strict`, wird die Lücke gemeldet; eine breitere Ergebnisliste erfüllt eine Strict-Anfrage nicht
- Nichts wird automatisch installiert: kein Provider, kein Browser und keine Abhängigkeit

---

### oma-recap

**Domäne:** Analyse von Konversationshistorien über mehrere KI-Tools hinweg (Claude, Codex, Antigravity, Qwen, Cursor, Grok) mit themenbezogenen täglichen/periodischen Arbeitszusammenfassungen.

**Einsatzbereich:** Zusammenfassung eines Tages oder Zeitraums von Arbeitsaktivität, Verständnis des Arbeitsflusses über mehrere KI-Tools hinweg, Analyse von Tool-Wechselmustern zwischen Sitzungen, Vorbereitung täglicher Standups/wöchentlicher Retros/Arbeitsprotokolle.

**Nicht verwenden bei:** Git-Commit-basierter Code-Änderungsretrospektive (`oma retro` verwenden), Echtzeit-Agenten-Überwachung (`oma agent status` verwenden), Produktivitätsmetriken (`oma stats get` verwenden).

**Prozess:**
1. Datum oder Zeitfenster aus natürlichsprachiger Eingabe auflösen (today, yesterday, last Monday, explizites Datum)
2. Konversationsdaten mit `oma recap --date YYYY-MM-DD --json` für einen Kalendertag, mit `--since YYYY-MM-DD --until YYYY-MM-DD` statt `--date` für einen Kalenderzeitraum wie diese Woche oder einen Datumsbereich, oder mit `oma recap --window 7d --json` für ein gleitendes Zeitfenster (`1d`, `3d`, `7d`, `2w`, `30d`) abrufen; mit `--tool` eingrenzen
3. Nach Inhalt (Projekten und Themen) gruppieren, nicht nach Tool; ein Zeitfenster von 3 Tagen oder mehr wird nach Projekt statt nach Tag gruppiert
4. Themen extrahieren (bearbeitete Features, behobene Bugs, erkundete Tools)
5. Themenbezogene Tages-/Zeitraumzusammenfassung rendern

---

### oma-hwp

**Domäne:** HWP / HWPX / HWPML (koreanische Textverarbeitung) und DOCX / XLSX / PPTX → Markdown-Konvertierung mittels `kordoc`.

**Einsatzbereich:** Konvertierung von HWP- (`.hwp`, `.hwpx`, `.hwpml`) und Office-Dokumenten (`.docx`, `.xlsx`, `.pptx`) in Markdown, Aufbereitung koreanischer Regierungs-/Unternehmensdokumente für LLM-Kontext oder RAG, Extraktion strukturierter Inhalte (Tabellen, Überschriften, Listen, Bilder, Fußnoten, Hyperlinks) aus diesen Dateien.

**Nicht verwenden bei:** PDF-Dateien (oma-pdf verwenden), Erstellen/Bearbeiten dieser Dateien (außerhalb des Umfangs), einer PPTX, aus der ein Deck werden soll (oma-slide verwenden), bereits vorhandenen Textdateien (Read-Tool direkt verwenden).

**Kernregeln:**
- Ausführung mit `bunx kordoc@latest` (keine Installation erforderlich); immer `@latest` oder eine fixierte Version übergeben
- Standardausgabeformat ist Markdown
- Ohne angegebenes Ausgabeverzeichnis wird in das Eingangsverzeichnis geschrieben
- kordoc kümmert sich um die Strukturerhaltung (Überschriften, Tabellen, verschachtelte Tabellen, Fußnoten, Hyperlinks, Bilder)
- Sicherheitsabwehr (ZIP-Bombe, XXE, SSRF, XSS) wird von kordoc bereitgestellt; keine eigenen ergänzen
- Bei passwortgeschütztem HWP nach dem Passwort fragen; eine DRM-Sperre dem Benutzer klar melden
- Tabellen mit `--table-format gfm` als GFM-Pipe-Tabellen schreiben

---

### oma-pdf

**Domäne:** PDF-zu-Markdown-Konvertierung mittels `opendataloader-pdf`; koreanische und englische Scans mit `kordoc`.

**Einsatzbereich:** Konvertierung von PDF-Dokumenten in Markdown für LLM-Kontext oder RAG, Extraktion strukturierter Inhalte (Tabellen, Überschriften, Listen) aus PDFs, Aufbereitung von PDF-Daten für KI-Verwendung.

**Nicht verwenden bei:** Erzeugen/Erstellen von PDFs (geeignete Dokumenten-Tools verwenden), Bearbeiten bestehender PDFs (außerhalb des Umfangs), einfaches Lesen bereits vorhandener Textdateien (Read-Tool direkt verwenden).

**Kernregeln:**
- Ausführung mit `uvx opendataloader-pdf`; benötigt `uv` und Java 11 oder neuer. Ohne sie wird ein Text-PDF mit `kordoc` konvertiert, wobei Überschriften und die Lesereihenfolge mehrspaltiger Seiten leiden können
- Standardausgabeformat ist Markdown
- Ohne angegebenes Ausgabeverzeichnis wird in das Eingangsverzeichnis der PDF geschrieben
- Dokumentstruktur erhalten (Überschriften, Tabellen, Listen, Bilder)
- Bei gescannten PDFs zuerst die Sprache prüfen: Koreanisch und Englisch mit `kordoc --ocr-mode on`, andere Schriften im Hybridmodus
- Prüfen, dass die Markdown-Ausgabe lesbar und gut strukturiert ist
- Konvertierungsprobleme (fehlende Tabellen, verstümmelter Text) dem Benutzer melden

---

### oma-academic-writing

**Domäne:** Publikationsreife akademische Prosa in der Sprache, in der die Arbeit eingereicht wird: Essays, Berichte, Analyseabschnitte, Executive Summaries, Schlussfolgerungen und Literaturüberblicke entwerfen, überarbeiten und prüfen.

**Einsatzbereich:** Akademische Berichte, Essays und Analyseabschnitte entwerfen oder überarbeiten, Executive Summaries, Schlussfolgerungen oder Literaturüberblicke schreiben, KI-typische Prosa in natürliche akademische Prosa umformulieren, Entwürfe auf Spitzenqualität nach einer Bewertungsrubrik (HD, A, Top-Band) bringen sowie Satzvariation, Verbqualität, Hedging und Anti-KI-Konformität prüfen.

**Nicht verwenden bei:** Übersetzungen (oma-translation verwenden), Quellenfindung, Zitataufbereitung oder Literaturrecherche (oma-scholar verwenden), Code-Dokumentation, README- oder API-Referenztexten (passenden Domänen-Skill verwenden), informeller oder Marketingprosa.

**Modi:** `draft` (Überschrift + Prosa + Writing Notes + Claim-Evidence Map), `revise` (Original + Überarbeitung + Änderungsliste), `review` (PASS/FAIL-Bericht über Satzstruktur, Verbqualität, Anti-KI, Spezifität, Hedging, Absatzklarheit, Rhythmus und Claim-Evidence-Zuordnung).

**Kernregeln:**
- Mitgelieferte Rubrik-Einschränkungen zitieren, bevor die Einhaltung beurteilt wird; ohne Rubrik Befunde anhand des angeforderten Umfangs erklären, statt Kriterien zu erfinden
- Jeder Satz muss überprüfbar sein; Daten, Statistiken oder Zitate niemals erfinden
- Verben nach genauer Bedeutung und Evidenzgrundlage wählen (`resources/academic-verb-guide.md`); ein geläufiges Verb beibehalten, wenn es präzise und natürlich ist
- Wiederholte Strukturen und Satzlängen im Kontext prüfen (`resources/sentence-structure-reference.md`); Rhythmus dort ändern, wo er die Klarheit verbessert, ohne Quoten für Satztypen vorzugeben
- Hedging-Stärke gemäß `resources/hedging-guide.md` an die Evidenzstärke anpassen, einschließlich der Grenzen für Verstärker und Meinungsmarker in der ersten Person
- Jede Behauptung in der Claim-Evidence Map einer Evidenz zuordnen; unbelegte Behauptungen abschwächen oder entfernen

**Workflow:** 6 Schritte — RUBRIK/ENTWURF LESEN und Einschränkungen zitieren, Absätze als Topic-Support-Conclude PLANEN, nach den Leitlinien zu Satzbau, Verben und Hedging ENTWERFEN, anhand der Anti-KI-Checkliste PRÜFEN, REVERSE-OUTLINE + Claim-Evidence Map erstellen, POLIEREN (Kohäsion, Spezifität, Wortzahl, Rhythmus, Variation der Absatzlänge).

---

### oma-security

**Domäne:** Sicherheitsscans und -validierung für Anwendungsquellcode, Agenten-Skill-Pakete und MCP-Komponenten. Penetrationstests eines abgegrenzten Web-Testdeployments laufen ausschließlich auf einer vom Benutzer bereitgestellten, geprüften Laufzeitplattform.

**Einsatzbereich:** Ein Repository oder einen Quellcode-Diff scannen; ein Skill-Paket oder einen MCP-Server bzw. eine MCP-Konfiguration untersuchen; einen begrenzten Laufzeit-Penetrationstest gegen ein konkretes, autorisiertes Testdeployment auf einer von Ihnen bereitgestellten und geprüften Laufzeitplattform ausführen; Scanner-Kandidaten validieren; ein enginespezifisches CI-Gate konfigurieren; Zugangsdaten, Abdeckung, Matcher, Quota oder fortsetzbaren Zustand eines Scanners untersuchen.

**Nicht verwenden bei:** Allgemeinem Review von Korrektheit, Performance, Barrierefreiheit oder Qualität (oma-qa verwenden), Toolvergleichen oder Recherche ohne Ausführung (oma-search verwenden), Entscheidungen zur Sicherheitsarchitektur (oma-architecture verwenden), Behebung im Produktcode (oma-debug oder den zuständigen Backend-/Frontend-/Mobile-/Infrastruktur-Skill verwenden).

**Standard-Engine nach Ziel:**

| Ziel | Standard-Engine |
|--------|----------------|
| Anwendungsquellcode oder Quellcode-Diff | Der Agent liest den Code (Cloudflare `security-audit`, Deepsec oder Cisco AI Deep SAST, wenn der Benutzer eines nennt oder den Kosten zustimmt) |
| Agenten-Skill-Verzeichnis oder -Paket | Cisco Skill Scanner |
| MCP-Quellcode, -Konfiguration oder -Server | Cisco MCP Scanner |
| Web-Testdeployment (`web_runtime`, `pentest`) | Standardmäßig keine. ARTEX nur auf ausdrückliche Anforderung, auf einer vom Benutzer bereitgestellten, geprüften Plattform |
| Begrenzte lokale Reproduktion | Sandbox-Regeln des Skills (kein externes Netzwerk) |

**Cloudflare `security-audit` (Opt-in):** wird nur verwendet, wenn der Benutzer ihn nennt oder seinen Kosten zustimmt, für die Prüfung einer einzelnen Änderung oder ein vollständiges Audit. Snyk und Socket markieren den Skill, und das Werkzeug `skills` weigert sich, ihn zu laden. Snyk stuft ihn als hohes Risiko ein, weil seine Anweisungen die Prüfer nach fest codierten Schlüsseln suchen lassen (ein Wert kann so zum Modell gelangen), sie Text lesen lassen, den ein Beitragender geschrieben hat, und bei der Einrichtung des Agentenprogramms OMP Einstellungen ändern. Socket stuft ihn als kritisch ein, ohne eine Meldung aufzuführen; der Grund ist nicht öffentlich. Deshalb holt OMA ihn mit `git` in genau einem Commit, dessen Anweisungen und Skripte vorher gelesen wurden; ein neuerer Commit kommt erst zum Einsatz, nachdem jemand die Änderungen gelesen hat.

**Kernregeln:**
- Ein allgemeiner Repository-Scan wählt nur den Quellcode; Skill-, MCP- und Laufzeit-Scans werden nicht stillschweigend ergänzt
- Für Laufzeittests gibt es keine mitgelieferte oder Standard-Engine. Eine Laufzeit- oder Quellcode-plus-Laufzeit-Anfrage wählt ARTEX nicht stillschweigend aus, und der Skill installiert, baut oder deployt keine ARTEX-Plattform. Ohne ausdrückliche ARTEX-Anforderung, ein konkretes Web-Testdeployment und eine geprüfte Plattform wird die Laufzeitstufe als `skipped` vermerkt und die übrigen gewählten Vorgänge laufen weiter
- Ein fehlgeschlagenes oder leeres Ergebnis wählt niemals automatisch eine andere Engine, ein anderes Modell oder einen kostenpflichtigen Analyzer
- Vorhandenen `.deepsec/`-Zustand erhalten und fortsetzen; niemals neu initialisieren, um einen fehlgeschlagenen oder verrauschten Lauf zu löschen
- Ein installierter Schlüssel oder ein installiertes Tool autorisiert weder kostenpflichtige Aufrufe noch einen erweiterten Umfang; bestehende Autorisierung gemäß der gemeinsamen Ausführungsrichtlinie wiederverwenden
- Jeder eindeutige Kandidat geht an einen neuen Verifizierer, der ihn nicht entdeckt hat; `confirmed` heißt, dass dieser den Code gelesen hat und zustimmt, markiert als „not executed“, bis ein Lauf den Befund reproduziert
- Kein Ergebnis belegt, dass ein Ziel sicher ist; ein Gate kann nicht bestehen, solange erforderliche Prüfungen unvollständig sind

**Ausgabe:** ein `.agents/results/security/<run-id>/` pro Aufruf mit `run.json`, `findings.json` und `report.md` (plus `runtime.json` für Web-Laufzeit-Scans und `gate.json` für CI).

---

### oma-docs

**Domäne:** Dokumentationspflege in vier Modi: `verify` (fehlerhafte Verweise; erzeugt `docs/generated/doc-refs.json` neu), `sync` (Dokumente, die in einem Diff geänderte Dateien referenzieren), `i18n` (Übersetzungsdrift) und `lint` (Stilprobleme in übersetzten Dokumenten).

**Einsatzbereich:** Nach einem Refactoring, einer Umbenennung oder Dateilöschung veraltete Verweise in Dokumenten finden; vor einem Release bestätigen, dass CLI-Befehle, Dateipfade und Konfigurationsschlüssel noch existieren; nach einem größeren Git-Diff Dokumente finden, die geänderte Dateien referenzieren; routinemäßige Prüfungen auf Übersetzungsdrift.

**Nicht verwenden bei:** Allgemeiner Quellenrecherche (oma-search verwenden), Anwendungsimplementierung (den zuständigen Spezialisten verwenden), Übersetzung bekannter Texte (oma-translation verwenden).

**Kernregeln:**
- Reine Review-Anfragen erzeugen Vorschläge; eine bestehende, eingegrenzte Bearbeitungsanfrage autorisiert das Anwenden dieser Korrekturen ohne weitere Genehmigung pro Datei
- Die CLI erzeugt strukturierte Daten; das Host-LLM übernimmt Synthese und Patch-Entwurf. Keine CLI-Befunde erfinden und keine Vendor-LLM-API aus der Docs-CLI aufrufen
- Dateien mit Geheimnissen (`.env*`, private Schlüssel, Zugangsdaten) erscheinen nie in Diff-Berichten oder Patches
- Ignore-Blöcke, `oma-docs: skip` und konfigurierte Ausschlüsse beachten
- URL-Prüfung wird an `lychee` delegiert (optional); der Workflow-Hook läuft nur, wenn `docs.auto_verify` aktiviert ist, und gibt nur Warnungen aus

**Workflow:** `oma docs verify --json`, `oma docs sync <range> --json`, `oma docs i18n --json` oder `oma docs lint --json` → strukturierte Ergebnisse prüfen → jede Korrektur am aktuellen Code verifizieren → autorisierte Korrekturen anwenden → betroffene Prüfungen erneut ausführen. `verify` endet mit 0, wenn alles sauber ist, und mit 1, wenn es fehlerhafte Verweise findet.

---

### oma-explanation

**Domäne:** Eigenständige Offline-HTML-Erklärungen in zwei Modi: Änderungsmodus (ein Diff, PR, Branch oder Commit-Bereich mit Hintergrund, Intuition, Code-Walkthrough und einem Quiz mit fünf Fragen) und Themenmodus (ein Konzept, System oder eine Frage als einseitiges visuelles Blatt), dazu bei Bedarf eine Route `understand-anything` zum Upstream-Projekt [KnowifyLab/Understand-Anything](https://github.com/KnowifyLab/Understand-Anything) für Wissensgraphen ganzer Codebasen, interaktive Dashboards, Onboarding-Anleitungen, fachliche Abläufe und LLM-Wiki-Graphen.

**Einsatzbereich:** Einen Diff, Pull Request, Branch oder Commit-Bereich oder ein Thema, System oder eine Frage als eine offlinefähige HTML-Seite erklären; oder eine Codebasis, eine Fachdomäne oder ein LLM-Wiki als interaktiven Wissensgraphen mit Dashboard erkunden.

**Workflow:** Zwischen der HTML-Route (Standard) und der bedingten Route `understand-anything` wählen (aufgezeichnet als `explain.route-selection`). Auf der HTML-Route schreibt das Modell einen Markdown-Entwurf, `oma explain render` schreibt `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`, `oma explain validate` prüft die Seite (höchstens 3 Korrekturschleifen), und `oma explain render --open` öffnet sie. Auf der Route `understand-anything` nimmt `resources/understand-anything.md` einen bereits verbundenen MCP-Server, ein installiertes Plugin oder einen Checkout der geprüften Version, verlangt eine Zustimmung, bevor es klont, baut oder den Viewer herunterlädt, und führt den passenden Upstream-Skill `understand*` aus. Aktiviert wird der Skill über `/explain`, durch Nennung des Skills oder per Delegation; unverbindliche Skill-Hinweise reagieren nur auf Formulierungen, die einen Explainer meinen.

**Nicht verwenden bei:** Einer normalen Dokumentationsseite, einer laufenden Feature-Implementierung oder einer Präsentation (für Präsentationen `oma-slide` verwenden).

---

### oma-image

**Domäne:** KI-Bilderzeugung mit dem ersten bereiten Vendor oder, zum Vergleich, mit allen: Codex und Antigravity (`agy`), die das Modell selbst wählen, sowie Pollinations.

**Einsatzbereich:** Bilder, visuelle Assets, Illustrationen, Produktfotos, Konzeptkunst oder Mockups erzeugen, die Ausgabe mehrerer Bildmodelle für denselben Prompt vergleichen oder Bilder aus Prompts in Editor-Workflows erzeugen.

**Nicht verwenden bei:** Bearbeiten bestehender Bilder oder Fotos, Video- oder Audioerzeugung (oma-video / oma-voice verwenden), Inline-Vektor-/SVG-Komposition aus strukturierten Daten oder einfachem Skalieren bzw. Konvertieren von Assets.

**Kernregeln:**
- Brief klären: angegebene Details und sinnvolle gestalterische Standardwerte verwenden und nur nachfragen, wenn eine fehlende Entscheidung das Ergebnis wesentlich verändert. Ein erweiterter Prompt benötigt keine gesonderte Freigabe, wenn die Generierung bereits autorisiert ist
- Ein Vendor pro Auftrag: `auto` nimmt den ersten bereiten und geht nur bei einem Fehlschlag zum nächsten über; `--vendor all` vergleicht, dafür müssen alle Vendors verfügbar sein
- Kostengrenze: Vor Läufen mit erwarteten Kosten ab $0.20 bestätigen (`--yes`/`OMA_IMAGE_YES=1` umgehen die Bestätigung); `antigravity` berechnet nichts pro Bild, `pollinations` wird aus dem Pollen-Guthaben bezahlt
- Pfadsicherheit: Ausgabe außerhalb von `$PWD` erfordert `--allow-external-output`; `n` ist auf 5 begrenzt
- Aufgezeichnete Ausgaben: Jeder Lauf schreibt neben den Bildern ein `manifest.json` mit Prompt, Vendor/Modell, Eingaben und Artefaktmetadaten. Es hält Reproduzierbarkeitsdaten fest, verspricht aber keine pixelidentischen Bilder.
- Angefügte Referenzbilder automatisch über `--reference <path>` weiterreichen (codex/antigravity)
- Projekteinstellungen stehen unter `image:` in `.agents/oma-config.yaml`; ausgelieferte Standardwerte liegen in der CLI

**Workflow:** PREPARE (Brief klären, Vendor wählen) → ACQUIRE (Authentifizierung, Referenzen und Ausgabepfad prüfen) → ACT (`oma image generate`) → VERIFY (Manifest, Dateien, Exit-Code) → FINALIZE (Ausgabepfade + Warnungen).

---

### oma-market

**Domäne:** Marktforschung aus Community-Signalen: Schmerzpunkte, Trends, Wettbewerbspositionierung und Entdeckung. Die Recherche läuft auf der Upstream-Engine [`last30days`](https://github.com/mvanhorn/last30days-skill) (Reddit, X, YouTube, TikTok, Instagram, HN, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, Web und weitere), die über die Skills-CLI als Skill installiert wird.

**Einsatzbereich:** Reale Schmerzpunkte aus Community-Beiträgen extrahieren, Trends in einer Kategorie über 7/30/90/180 Tage erkennen, Wettbewerberstimmung mit SWOT-/Porter-5F-Positionierung analysieren, offene Entdeckung mit `--discover`, Personen-, Unternehmens- oder Ticker-Recherche, Hiring-Signale und Folgeuntersuchungen.

**Nicht verwenden bei:** Allgemeiner Webrecherche ohne Marktrahmen (oma-search direkt verwenden), akademischer Literatur (oma-scholar verwenden), Live-Dashboards oder geplanter Überwachung (mit `oma schedule <action>` umschließen).

**Kernregeln:**
- Zuerst detect-trap: die Engine nie ohne Preflight ausführen (`--force` nur nach ausdrücklicher erneuter Bestätigung)
- Eine Engine, als Skill installiert: `oma market resolve` liest die Installation der Skills-CLI (oder einen Pin); `oma market update` installiert die von OMA geprüfte Version oder bringt eine installierte auf diesen Stand, nachdem der Benutzer zugestimmt hat
- Die `SKILL.md` der aufgelösten Engine wörtlich befolgen; einzige Ersetzung ist `oma market run <args>` anstelle des rohen Aufrufs `python3 scripts/last30days.py`
- Niemals nur WebSearch: Keine Engine, kein Python 3.12+ oder ein Exit ungleich null bedeutet stoppen und melden
- Schlüsselbasierte Quellen nur über den Upstream-Einrichtungsassistenten mit Einwilligung des Benutzers aktivieren; übersprungene Quellen im Footer sichtbar halten
- Frameworks nur mit Engine-Clustern belegen. Das Badge der Engine steht in der ersten Zeile; zunächst wird der Brief-Entwurf geschrieben, danach müssen die Upstream-LAWs und die Selbstprüfung aus `resources/output-laws.md` auf die geschriebene Datei bestehen, bevor sie ausgeliefert wird
- Ein Brief pro Lauf unter `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`; Frameworks werden nach Absicht automatisch gewählt (Schmerz/Trend → SWOT, Wettbewerber → SWOT + Porter's 5F, Discovery → SWOT + PESTEL)

**Workflow:** detect-trap → `oma market resolve` → Upstream-`SKILL.md` lesen → Upstream-Vorrecherche (Einrichtungsassistent, Handle-/Subreddit-Auflösung, Abfrageplan) → `oma market run … --emit=compact` → gemäß Upstream-OUTPUT-CONTRACT synthetisieren → Framework-Abschnitte zwischen Engine-Hauptteil und Engine-Footer einfügen → schreiben → geschriebene Datei selbst prüfen, korrigieren und erneut prüfen.

---

### oma-refactor

**Domäne:** Verhaltenserhaltendes Refactoring: sichere inkrementelle Umstrukturierung mit Code-Smell-, SATD- und Hotspot-Fokus, Sicherheitsnetzen aus Charakterisierungstests und kleinen reinen Refactor-Schritten.

**Einsatzbereich:** Refactoring bestimmter Dateien oder Module ausführen (extrahieren, verschieben, umbenennen, zerlegen, Idiome angleichen), vorbereitendes Refactoring vor einem Feature, Legacy-/Brownfield-Rettung (Seam-Findung + Charakterisierungstests), Refactoring-Ziele nach Hotspot (Churn × Komplexität) auswählen oder prüfen, ob Code jetzt sicher refaktoriert werden kann.

**Nicht verwenden bei:** Beheben eines gemeldeten Bugs oder fehlerhaften Verhaltens (oma-debug verwenden; Refactoring darf Verhalten nicht ändern), Sicherheits-/Performance-/Barrierefreiheitsprüfung (oma-qa verwenden), Systemdesign, Modulgrenzen oder ADRs (oma-architecture verwenden), DB-Schemaentwurf oder Migrationen (oma-db verwenden), Commit-Aufteilung oder Staging (oma-scm verwenden) oder Performanceoptimierung als Ziel.

**Kernregeln:**
- Verhalten erhalten: Der Verbrauchervertrag (Hyrum-bewusst) ist unverletzlich; Tuning ist Nebenwirkung, nie Ziel
- Überprüfbar: Nie ohne Sicherheitsnetz umstrukturieren; fehlt es oder ist es schwach, zuerst Charakterisierungstests (Golden Master) als eigenen Schritt schreiben
- Inkrementell: Eine benannte Transformation pro Schritt; bei wiederholtem Fehlschlag Mikado verwenden (Voraussetzung notieren, nur diesen Schritt zurücknehmen, rekursiv fortfahren)
- Getrennt (zwei Hüte): Verhaltensänderungen nie in einen Refactor-Schritt mischen; Commits (ein `refactor:` pro Schritt) nur auf Wunsch
- Wirtschaftlich: Lesbarkeit ist das Hauptziel; Code, der gelöscht werden soll, oder kalter Code mit wenig Änderungsaktivität wird nicht refaktoriert
- Abweichungen von Konventionen über den ADR-Weg von oma-architecture klären, nicht lokal ändern; alle Metriken sind nur Näherungen (Goodhart)

**Workflow:** PREPARE (Greenfield/Brownfield klassifizieren, bestehende Projektgrößen-Gates prüfen, Hotspots ordnen) → ACQUIRE (Code mit Symboltools lesen, Metriken und Git-Signale sammeln) → REASON (atomare Transformationsfolge / Expand-Contract planen) → ACT (eine Engine-first-Transformation) → VERIFY (Tests unverändert erneut ausführen oder den Schritt mit Mikado zurücknehmen; am Anfang wird einmal gefragt, ob Tests laufen dürfen, ohne Zustimmung geht es weiter und jeder Schritt wird als unverifiziert gemeldet) → FINALIZE (Metrikdelta + Lesbarkeitsurteil).

---

### oma-scholar

**Domäne:** Wissenschaftlicher Recherchebegleiter mit der Knows-Sidecar-Spezifikation `.knows.yaml`: strukturierte Paper-Sidecars erzeugen, validieren, prüfen, abfragen und vergleichen sowie von knows.academy abrufen.

**Einsatzbereich:** Papers tokeneffizient über Sidecars lesen (ungefähr 700 Tokens nur für Claims statt etwa 10K beim vollständigen PDF), `.knows.yaml` aus Entwürfen, LaTeX oder Notizen erzeugen, Sidecar-Struktur vor dem Teilen validieren, Peer-Reviews als Sidecars erstellen, vorhandene Sidecars abfragen oder zusammenfassen, zwei Papers strukturell vergleichen sowie knows.academy durchsuchen und daraus abrufen.

**Nicht verwenden bei:** Allgemeiner Websuche oder nichtakademischen Inhalten (oma-search verwenden), Übersetzen von Papers (oma-translation verwenden), reiner PDF-Analyse ohne Sidecar (oma-pdf verwenden) oder vollständigem Peer-Review-Workflow mit Editorsystem.

**Modi:** Generate, Validate, Review, Analyze, Compare, Remote (Suche/Abruf).

**Kernregeln:**
- Zielspezifikation ist Profil v0.9.0 / `paper@1`; das Host-LLM erzeugt Sidecars (niemals ein externes LLM-SDK per Shell aufrufen)
- Anti-Fabrikation: Wenn DOI, Venue oder Jahr in der Quelle nicht sichtbar sind, Schlüssel vollständig auslassen; niemals `doi: TODO` schreiben oder raten
- Feldformen folgen exakt `resources/sidecar-spec.md`: Feldnamen, genau ein `provenance.actor`-Objekt, geschlossene Enums, unquotierte Zahlen und präfigierte Kebab-Case-IDs
- Lokale Generierungsregeln und Lint bilden die Produktionskompatibilität ab, nicht das vollständige kanonische v0.9-Schema; `resources/canonical-delta.md` beschreibt die Unterschiede beim Importieren oder Linting eines Datensatzes von Dritten
- Claims mit Evidenz verwenden `supported_by`; Definitionen und offene Fragen können an der Quelle verankert bleiben. `oma scholar lint` warnt unterhalb von 1,5 Relationen pro Aussage, doch das Verhältnis ist eine Diagnose, keine Quote
- Vor dem Teilen validieren (`oma scholar lint`); für Sidecars Dritter `--lenient` verwenden
- knows.academy und OpenAlex werden gemeinsam durchsucht, so werden auch ältere oder nicht aus 2026 stammende Papers gefunden; die öffentliche Proxy-API benötigt keine Authentifizierung

**Workflow:** PREPARE (Modus + Quelle) → ACQUIRE (Metadaten, Abschnitte oder lokalen Text) → REASON (Claims, Evidenz und Relationen extrahieren) → ACT (erzeugen/linten/reviewen/analysieren/vergleichen/abrufen) → VERIFY (Schema, Enums, IDs, Relationen) → FINALIZE (Sidecar/Bericht/Zusammenfassung mit Einschränkungen).

---

### oma-skill-creation

**Domäne:** OMA-Skills schreiben und prüfen.

**Einsatzbereich:** Einen neuen Skill unter `.agents/skills/{name}/SKILL.md` erstellen, einen vorhandenen überarbeiten, prüfen, ob ein Skill genügend Routing-, Ausführungs-, Validierungs- und Wiederherstellungsdetails enthält, oder entscheiden, was in `SKILL.md` und was in `resources/` gehört.

**Nicht verwenden bei:** Drittanbieter-Skills in `$CODEX_HOME/skills` installieren (extern), ein Codex-Plugin-Bundle erstellen (extern), einen allgemeinen Projektplan ohne Skill-Autorenschaft schreiben (oma-pm verwenden) oder Produkt-/Infrastruktur-/Frontend-/Backend-/Mobile-Code direkt bearbeiten (passenden Spezialisten verwenden).

**Kernregeln:**
- Nur schreiben, was ein Modell nicht von selbst wissen kann: Pfade, Befehle, Marker, Einstellungen, Entscheidungen des Projekts; keine festen Überschriften
- YAML-Frontmatter mit eindeutigem `name` und `description` beibehalten; nach dem Bearbeiten der Beschreibung `oma skill audit` ausführen (Warnung ab 60 %, Fehler ab 75 % TF-IDF-Kosinus-Kollision)
- Den benachbarten Skill nennen, der übernimmt
- Einen einzigen Ablauf in der Reihenfolge der Ausführung schreiben, mit den echten Dateien, Befehlen und Ausgaben
- Lange oder seltene Details in `resources/` ablegen und jede Datei einmal nennen, mit dem Fall, der sie braucht; keine README-, Changelog- oder Installationsdokumente in einem Skill anlegen

**Workflow:** den Skill und alles, was er lädt, lesen → `name` und `description` schreiben → einen Ablauf mit Verzweigungen und Fehlerfällen schreiben → lange Details nach `resources/` verschieben → `oma skill lint` und `oma skill audit` ausführen → Änderungen und offene Punkte berichten.

---

### oma-slide

**Domäne:** Animationsreiche HTML-Präsentationen auf einer festen Bühne mit 1920×1080 erzeugen und deterministisch über die `oma slide`-CLI als PDF/PNG/PPTX validieren, bündeln und exportieren, plus eine Route `native-pptx`, die bearbeitbare PowerPoint-Dateien über den Upstream-Skill [ppt-master](https://github.com/hugohe3/ppt-master) erzeugt.

**Einsatzbereich:** Eine Präsentation aus Thema oder Gliederung erstellen, ein vorhandenes Deck verbessern oder neu formatieren, animiertes Slide-HTML mit Design-Doctrine-Ästhetik erzeugen, ein Deck als PDF/PNG/PPTX exportieren, ein benanntes Style-Preset anwenden sowie nach Canva exportieren oder aus Canva importieren. Verwenden Sie die Route `native-pptx` für eine bearbeitbare PPTX-Datei, zum Befüllen oder Bearbeiten einer vorhandenen PPTX unter Beibehaltung ihres Designs, zum Umwandeln eines Dokuments in ein PPTX-Deck, für wiederverwendbare Vorlagen oder vertonte PPTX/MP4-Dateien.

**Nicht verwenden bei:** Normalen Dokumenten ohne Folien, alleiniger Bilderzeugung (direkt oma-image verwenden), Definition einer Marke oder eines Design-Systems (oma-design verwenden), rein deterministischen CLI-Operationen (Validieren/Bündeln/Exportieren ohne Erzeugung; `oma slide` direkt aufrufen).

**Kernregeln:**
- Der Skill schreibt HTML; die CLI übernimmt alles Weitere (Scaffold, Validierung, Bündelung, Export)
- Nur lokale Assets: keine externen URLs in `<img src>`/`<video src>`, ausschließlich `./assets/<file>`
- CJK → Schrift der jeweiligen Sprache erforderlich: Pretendard für Koreanisch, Pretendard JP oder Noto Sans JP für Japanisch, Noto Sans SC oder TC für Chinesisch
- Sichtbare Fokuszustände und die kanonische Folienstruktur auf jeder Folie erforderlich: `oma slide validate` misst jedes `.slide` innerhalb von `.deck-stage` als Frame von 1920×1080 ohne Opt-out pro Folie oder pro Element
- Höchstens 3 automatische Korrekturschleifen bei der Validierung, danach Diff dem Benutzer vorlegen
- Bilderzeugung an oma-image delegieren; Canva MCP ist optional und wird nur mit ausdrücklicher Zustimmung des Benutzers automatisch bereitgestellt
- `native-pptx`: lädt `ppt-master` ([eine installierte Kopie oder die geprüfte Version](./skills.md#skills-from-other-repositories)), verändert ihn nie, installiert seine Python-Pakete nur mit Zustimmung und folgt seinen eigenen Gates

**CLI:** `oma slide create` (Workspace-Gerüst), `oma slide style get` (einen Style ausgeben), `oma slide asset fetch-video` (Video-Download), `oma slide import pptx`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`, `oma slide edit` und `oma slide doctor`.

**Workflow:** 7 Phasen — DETECT (Route + Modus), DISCOVER (angegebenen Zweck, Zielgruppe, Folienzahl und Assets wiederverwenden; nur eine gebündelte Rückfrage zu fehlenden Entscheidungen, die das Deck wesentlich beeinflussen), STYLE (der angegebene Stil, Konventionen des bestehenden Decks oder ein passendes Preset; 3 Live-Vorschauen nur, wenn Stilexploration gewünscht ist oder die Richtung eine wesentliche offene Wahl darstellt), GENERATE (`slide-NN.html` bei 1920×1080), VALIDATE (`oma slide validate`, höchstens 3 automatische Korrekturschleifen), REVIEW (Viewer + optionaler Bounding-Box-Editor), DELIVER (`bundle` + optionaler PDF/PNG/PPTX-Export).

---

### oma-video

**Domäne:** Videoerstellung über die CLI `oma video` sowie Analyse und Bearbeitung vorhandener Clips mit lokalen Medienwerkzeugen.

**Einsatzbereich:** Kurzvideos und Erklärvideos erzeugen, Demos aus einer von einem Menschen aufgezeichneten `--capture`-Datei erstellen, einen vorhandenen Lauf erneut rendern, Frames extrahieren, sichtbare Objekte analysieren, Pausen entfernen und synchronisierte Clips zusammenbauen.

**Nicht verwenden bei:** Einem einzelnen Standbild (oma-image), einem Slide-Deck (oma-slide), reiner Audioverarbeitung oder Spracherzeugung und -transkription (oma-voice), gesprochener Übersetzung (oma-translation) oder Livestreaming.

**Kernregeln:**
- Arbeit an vorhandenen Clips zuerst an die Referenz zur Medienverarbeitung leiten, bevor Erstellungsmodus oder Provider gewählt werden; diese Vorgänge nutzen installierte Werkzeuge, keinen neuen CLI-Generierungsmodus
- Die Provider-Konfiguration kommt für unterstützte Asset-Fallbacks ohne Schlüssel aus. Der Stock-Provider (Pexels) wird nur mit `--visual stock` und seinem Env-Key erreicht; andernfalls sind die Visuals schlüsselfreie Standbilder von `oma-image`. Ein Fehler des Compositors wird nie durch ein Fallback-Video ersetzt
- Ein `oma-slide`-Frame wird nur für eine Szene verwendet, deren `visual.ref` ein vorhandenes Deck-Verzeichnis ist; der Provider erzeugt kein Deck, und eine Szene ohne eines bekommt ein `oma-image`-Standbild
- Die Erstellung nutzt die Kostengrenze ab ≥ `$0.20` (`--yes`/`OMA_VIDEO_YES=1` für bereits autorisierte kostenpflichtige Arbeit) und Grenzen von 180 s Dauer / 40 Szenen; diese Einstellungen stehen unter `video:` in `.agents/oma-config.yaml`
- Rendereingaben werden in `render-spec.json`, Assets, Seed und eingebettetem Pretendard festgehalten; `OMA_VIDEO_MOCK=1` ist ein Test-Harness für Golden Fixtures, kein auslieferbares Benutzerergebnis
- Die Demo-Aufnahme macht ein Mensch; `--source web --url` liefert Kontext und startet weder eine Aufnahme noch eine automatisierte Anmeldung. URL-Tokens in Logs und im Manifest maskieren
- Eine Demo braucht `--polish`, damit die Aufnahme durch die Komposition `Demo` läuft, in der personenbezogene Daten maskiert werden. Ohne `--polish` ist die Ausgabe-MP4 die rohe, unmaskierte Aufnahme und nur auslieferbar, nachdem die Prüfung auf personenbezogene Daten nichts zu maskieren gefunden hat
- Pfadsicherheit (`--allow-external-output` für Ausgabe außerhalb von `$PWD`)

**Workflow:** PREPARE (Modus/Seitenverhältnis/Locale; die abgeleiteten Standardwerte nennen und nur fragen, wenn die Antwort das Ergebnis ändert) → ACQUIRE (Provider-Verfügbarkeit prüfen, Capture-Pfad validieren, Kosten prüfen) → ACT (Skript → Stimme ∥ Visuals ∥ Untertitel → render-spec → Render) → VERIFY (Schema, Manifest-Hashes, Exit-Code, mp4) → FINALIZE (Laufverzeichnis + mp4-Pfad + Abdeckungswarnungen).

Vorhandene Clips nutzen die Prüfung von Quellstream und PTS, explizite Kriterien für Frame-Auswahl oder Schnitte und eine gemeinsame Audio-/Video-Schnitt-Timeline. Sprach- und Amplitudendetektoren können voneinander abweichen; strittige Intervalle aus dem angeforderten Inhalt auflösen, statt die Schnitte zu vermehren. Beim Synchronisieren kann das ursprünglich kodierte Bild kopiert und nur dessen Audio ersetzt werden.

---

### oma-voice

**Domäne:** Lokale Spracherzeugung und -transkription über Voicebox oder VoiceStudio sowie Umwandlung vorhandener Audiodateien, Daueranpassung und Lautheitsverarbeitung mit FFmpeg.

**Einsatzbereich:** Kurze Benachrichtigungsaudios für den Abschluss einer Agentenaufgabe oder für Blocker erzeugen, Voiceover, Narration und Audio-Assets (mp3 oder wav) erstellen, lokale Audiodateien (mp3, wav, m4a, webm, flac) nach Markdown transkribieren und Sprachprofile vergleichen, indem derselbe Text mit verschiedenen Profil-IDs erneut ausgeführt wird.

Auch zum Einpassen vorhandener Sprache in ein angefordertes Zeitfenster, zum Resampling, zur Kanalkonvertierung und für angeforderte Lautheitsprofile. Die Platzierung im Video bleibt bei oma-video.

**Nicht verwenden bei:** Cloud-TTS oder hochauflösenden mehrsprachigen Cloud-Stimmen, Echtzeitdiktat über das Terminalmikrofon (Hotkey-Diktat von Voicebox verwenden), Klonen einer Stimme ohne Erlaubnis der Person, der sie gehört, sowie Video, Musik oder Sounddesign.

**Kernregeln:**
- Sprachdateien und Transkripte entstehen mit `oma voice say` und `oma voice transcribe` über Voicebox oder VoiceStudio (`voice.backend`); die Verarbeitung vorhandener Audiodateien braucht weder Backend noch Profil oder Modell
- Ein Profil ist nur für TTS erforderlich; Transkription und lokale Dateiverarbeitung brauchen keines
- Längengrenzen: eine gesprochene Benachrichtigung wird nach 240 Zeichen gekürzt; eine Sprachdatei fasst bei Voicebox, das lange Texte selbst teilt, bis zu 50.000 Zeichen, bei VoiceStudio 4.096 pro Aufruf; STT höchstens 30 Minuten
- Transparenz bei automatischem Aufruf: Benachrichtigungen nur, wenn die Aufgabe `auto_notify_after_sec` überschreitet (Standard 60 s); die Absicht immer in einer Zeile ankündigen
- Ein ausdrücklich angeforderter Ausgabepfad autorisiert dieses Ziel; mehrdeutiges Ersetzen unbeteiligter Dateien klären. Ein unterbrochener Aufruf schreibt keine Teilausgabe
- Persistierte Audioaufnahmen und Transkripte enthalten ein Manifest; die Verarbeitung zeichnet echte Quell- und Operationsdaten auf, ohne erfundene Generierungs-IDs

**Workflow:** PREPARE (Text/Audio/Sprache/Pfad/Profil validieren) → ACQUIRE (einmal klären, wenn ein Signal fehlt) → ACT (Datei mit `oma voice say` oder `oma voice transcribe`, gesprochene Benachrichtigung mit MCP `voicebox_speak`) → VERIFY (Vorhandensein von Audio/Transkript) → FINALIZE (Pfad melden).

Anfragen zu vorhandenen Dateien gehen vor dieser Folge an die lokale Verarbeitung. Das Rohaudio behalten, Tempo- und Lautheitsziele aus der angeforderten Auslieferung ableiten und technische Messungen von der nicht bewerteten Natürlichkeit der Sprache trennen.

---

## Autorisierung und Klärung {#charter-preflight-charter_check}

Agenten geben keinen festen Preflight-Block aus. Jede Agentendatei, die OMA in ein Projekt schreibt, nennt `.agents/skills/_shared/core/execution-policy.md` und `.agents/skills/_shared/runtime/result-contract.md`, und `oma agent spawn` injiziert beide in jeden Subagenten-Prompt.

| Situation | Was der Agent tut |
|-----------|---------------------|
| Ziel und Autorisierung sind klar; Routinedetails sind noch offen | Verwendet die Konventionen des Repositorys, nennt folgenreiche Annahmen und fährt fort |
| Eine Präferenz könnte das Ergebnis verbessern | Stellt eine knappe optionale Frage und setzt unabhängige Arbeit fort |
| Fehlende Informationen ändern Korrektheit oder Umfang wesentlich | Stellt die konkrete Frage und pausiert nur die davon abhängige Arbeit |
| Eine Aktion erfordert eine noch nicht erteilte Autorisierung | Bereitet das prüfbare Ergebnis vor, erläutert die Aktion und fragt dann |

Ein gespawnter Subagent kann den Benutzer nicht direkt befragen. Er meldet die genau fehlende Information und bereits erledigte unabhängige Arbeit in einem strukturierten Ergebnis `blocked` oder `partial`, und der Koordinator antwortet aus dem vorhandenen Kontext oder fragt den Benutzer. Siehe `.agents/skills/_shared/core/clarification-protocol.md`.

---

## Skill-Loading {#two-layer-skill-loading}

Ein Agent liest die SKILL.md des zuständigen Skills vollständig und liest `resources/`-Dateien einzeln, und zwar nur, wenn die Aufgabe den jeweils angegebenen Auslöser erfüllt: Checklistenabschnitte für offene Verifikation und ein Fehler-Playbook erst nach einem beobachteten Fehler. Siehe [Skills](./skills.md) für das Lademodell und [Ressourcenladen nach Aufgabe](./skills.md#resource-loading-by-task).

---

## Begrenzte Ausführung {#scoped-execution}

Agenten arbeiten unter strikten Domänengrenzen:

- Ein Frontend-Agent wird keinen Backend-Code modifizieren
- Ein Backend-Agent wird keine UI-Komponenten berühren
- Ein DB-Agent wird keine API-Endpunkte implementieren
- Agenten dokumentieren domänenfremde Abhängigkeiten für andere Agenten

Wird während der Ausführung eine Aufgabe entdeckt, die zu einer anderen Domäne gehört, dokumentiert der Agent sie in seiner Ergebnisdatei als Eskalationspunkt, anstatt sie selbst zu bearbeiten.

---

## Workspace-Strategie {#workspace-strategy}

Für Multi-Agenten-Projekte verhindern separate Workspaces Dateikonflikte:

```text
./apps/api → backend agent workspace
./apps/web → frontend agent workspace
./apps/mobile → mobile agent workspace
```

Workspaces werden mit dem `-w`-Flag beim Starten von Agenten angegeben:

```bash
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api
oma agent spawn frontend "Build login form" session-01 -w ./apps/web
```

`-w` ist optional; ohne Angabe wird der Workspace automatisch erkannt. Verwenden Sie `--task-id`, damit jeder Lauf zu seiner Planaufgabe passt, `--isolation worktree`, um jedem Spawn einen eigenen Git-Worktree zu geben, und `--read-only` für ein Review, damit es keine Datei ändert:

```bash
oma agent spawn backend prompts/auth-api.md session-01 --task-id task-2 --isolation worktree
oma agent spawn qa prompts/review.md session-01 --task-id task-5 --read-only
```

---

## Orchestrierungs-Ablauf {#orchestration-flow}

Beim Ausführen eines Multi-Agenten-Workflows (`/work`):

1. **PM-Agent** zerlegt die Anfrage in Aufgaben mit numerischen Prioritätsstufen (`1` = keine Abhängigkeiten; niedrigere Stufen laufen zuerst), Abhängigkeiten und Akzeptanzkriterien. Ein gültiger bestehender Plan wird wiederverwendet
2. **Sitzung initialisiert**: Sitzungs-ID generiert, Referenzen pro Aufgabe ausgewählt sowie `session-work-{sessionId}.md` und `task-board-{sessionId}.md` im konfigurierten Memory-Speicher erstellt
3. **Aufgaben der Stufe 1** starten parallel (bis zu 3 gleichzeitige Agenten)
4. **Warten**: Der Koordinator wartet auf die Meldung, dass ein Agent fertig ist. Nur wo der Host keine sendet, fragt er `oma agent status` in wachsenden Abständen ab
5. **Spätere Stufen** starten, sobald ihre Abhängigkeiten abgeschlossen sind
6. **Prüfen, zusammenführen, Review**: Jedes Ergebnis wird geprüft, die Arbeit zusammengeführt und das zusammengeführte Ergebnis einmal begutachtet (siehe unten)
7. **Ergebnisse gesammelt** aus run-bezogenen Ergebnisdateien und strukturierten Ergebnisdeklarationen
8. **Abschlussbericht** mit Sitzungszusammenfassung, geänderten Dateien, verbleibenden Problemen

### Agenten-zu-Agenten-Review-Schleife {#agent-to-agent-review-loop}

Jede fertige Aufgabe wird zuerst geprüft: ihr Beleg mit den Pflichtprüfungen des Plans, dann `oma verify agent` für Umfang, Geheimnisse und rollenspezifische Prüfungen. Diese Prüfungen sind rein mechanisch. Designqualität und Akzeptanzkriterien werden in einem QA-Review des zusammengeführten Ergebnisses beurteilt, weil Agenten ihre eigene Ausgabe tendenziell überschätzen. CRITICAL- und HIGH-Befunde gehen an den Zuständigen für den Code zurück; MEDIUM-Befunde stehen im Bericht.

Die Limits stehen in `.agents/skills/_shared/core/dispatch.md`. Eine Aufgabe hat 3 Versuche, wobei Wiederholungen und Explorationshypothesen mitzählen: `oma agent begin` und `oma agent spawn` lehnen den nächsten ab. Eine Änderung hat 2 Review-Runden, gezählt von [`oma goal cycle`](../cli-interfaces/commands.md#goal-cycle); danach berichtet der Lauf an Sie. An einem Limit behält er die Ergebnisse und die fehlgeschlagenen Prüfungen und meldet `partial` oder `failed`. [`/work`](./workflows.md#work) zeigt die Schritte als Diagramm.

---

## Agentendefinitionen {#agent-definitions}

`.agents/agents/` enthält die eingecheckten Subagentendefinitionen als Quelle der Wahrheit, eine pro Rolle in der Tabelle [Dispatch-Rollen](#dispatch-roles). Jede Datei legt die Identität des Agenten und `skills:` fest, nennt, was der Bericht enthält, sowie Domänenregeln; einige ergänzen eine Architektur- oder Prozesszusammenfassung. OMA beendet jede daraus in ein Projekt geschriebene Datei mit der Zeile, die die gemeinsame Ausführungsrichtlinie und den Ergebnisvertrag nennt. Sie werden beim Starten von Subagenten über das Task-/Agent-Tool (Claude Code) oder die CLI verwendet, und OMA projiziert sie in die [nativen Agentendefinitionen](#native-agent-files) jeder Laufzeit.

---

## Laufzeitzustand (Projekt-Memory-Speicher) {#runtime-state-project-memory-store}

Während Orchestrierungssitzungen koordinieren sich Agenten über gemeinsame Memory-Dateien in `.agents/state/memories/` (ältere Projekte greifen auf den Legacy-Pfad `.serena/memories/` zurück). Pfad oder Tool-Namen ändern Sie mit `memoryConfig` in `.agents/mcp.json`, nicht in der `.mcp.json` im Repository-Root, die die MCP-Serverliste von Claude Code enthält:

| Datei | Eigentümer | Zweck | Andere |
|------|-------|---------|--------|
| `session-{workflow}-{sessionId}.md` | Orchestrator | Sitzungs-ID, Status, Startzeit, Phasenverfolgung | Nur lesend |
| `task-board-{sessionId}.md` | Orchestrator | Aufgabenzuweisungen, Prioritäten, Statusaktualisierungen | Nur lesend |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Dieser Lauf | Ein Eintrag, wenn sich etwas geändert hat: ein fertiger Teil, ein Hindernis, ein anderer Ansatz | Orchestrator liest |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Dieser Lauf | Endergebnis: Status (completed/failed), Zusammenfassung, geänderte Dateien, Akzeptanzkriterien-Checkliste | Orchestrator liest |
| `session-metrics-{sessionId}.md` | Orchestrator | Optionale Sitzungsbelege: wesentliche Korrekturen, Nacharbeit, beurteilte Review-Befunde | QA liest |
| `lessons-{sessionId}.md` | Orchestrator | Belegte Lessons für die Sitzung | Alle lesen |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Belege für tatsächliche Experimente | Alle lesen |

Memory-Tools sind konfigurierbar. Standardmäßig lesen und schreiben Agenten diese Koordinationsdateien direkt mit ihren nativen Dateitools (`Read`, `Write`, `Edit`); benutzerdefinierte Tools und ein eigener Basispfad können in `.agents/mcp.json` konfiguriert werden:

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

## Verwandte Seiten {#related}

- [Skills](./skills.md): wie ein Skill ausgewählt wird und wie seine Ressourcen geladen werden
- [Workflows](./workflows.md): Slash-Workflows, die Skills lesen
- [Parallele Ausführung](./parallel-execution.md)
- [Agentenergebnisse und Fortsetzen](../guide/agent-results-and-resume.md): der Lebenszyklus `oma agent begin` → `oma agent verify` → `oma agent finish`
- [Agentenmodelle](../guide/per-agent-models.md)
