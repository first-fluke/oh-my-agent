---
title: Nutzungsanleitung
sidebar_label: Verwendung
description: "Nutzungsanleitung für OMA mit aufgabenorientierter Auswahl, Einzel-Skill- und Multi-Domain-Beispielen, Workflows, Auto-Erkennung, allen 32 Skill-Paketen, paralleler CLI-Ausführung, Dashboards, Defaults und Wiederherstellung."
---

# So verwendest du oh-my-agent

## Schnellstart

1. Öffne dein Projekt in einer ausgewählten KI-IDE oder CLI (Claude Code, Codex CLI, Cursor, Antigravity, OpenCode, Kimi, Kiro, Qwen oder einem anderen unterstützten Host).
2. Der ausgewählte Host kann [Skills](../getting-started/glossary.md#skill) aus `.agents/skills/` laden; aktivierte Hooks ergänzen anhand natürlichsprachlicher Keywords Skill-Hinweise und starten einen [Workflow](../getting-started/glossary.md#workflow) nur über seinen Slash-Befehl oder, bei den fünf persistenten Modi, über seinen Namen.
3. Beschreibe in natürlicher Sprache, was du brauchst. Der Host oder der ausgewählte Workflow routet die Aufgabe an den passenden Skill.
4. Für Multi-Agenten-Arbeit verwende `/work` oder `/orchestrate`.

Aufgaben in einer einzelnen Domäne brauchen keine besondere Syntax. Nutze die [Auswahlhilfe für Skills und Workflows](/docs/core-concepts/workflows#choosing-a-skill-or-workflow), um zwischen einem einzelnen Skill, `/oma-mode`, `/work`, `/ultrawork`, `/ralph` und `/orchestrate` zu wählen. Siehe [Schnellstart](../getting-started/quick-start.md) für die Einrichtung und [Wichtige Defaults](../getting-started/important-defaults.md), bevor du Anbieter änderst.

## Leitfaden wählen

| Deine Aufgabe | Einstieg | Leitfaden |
|-----------|------------|-------|
| Eine Änderung in einer Domäne | Ein normaler Prompt (Skill-Routing) | [Einzelner Skill](./single-skill.md) |
| Ein Feature über API, UI, Mobile oder Datenbank | `/work` (schrittweise) oder `/orchestrate` (automatisiert) | [Multi-Agenten-Projekte](./multi-agent-project.md) |
| Ein Bug mit Fehlermeldung | `/debug` plus Fehlermeldung und Reproduktionsschritte | [Bugfixing](./bug-fixing.md) |
| Agenten während der Ausführung beobachten | `oma dashboard terminal` | [Dashboard-Überwachung](./dashboard-monitoring.md) |
| Agentenergebnisse prüfen oder fortsetzen | `oma agent resume SESSION_ID --dry-run` | [Ergebnisse und Fortsetzen](./agent-results-and-resume.md) |
| OMA-Dokumente finden oder migrieren | `oma docs migrate --dry-run` | [Artefakt-Layout](./artifact-layout.md) |
| Etwas ist fehlgeschlagen | `oma doctor --json` | [Fehlerbehebung](./troubleshooting.md) |

---

## Beispiel 1: einfache Einzelaufgabe

**Du gibst ein:**
```text
Create a login form component with email and password fields, client-side validation, and accessible labels using Tailwind CSS
```

**Was passiert:**

1. Der Host routet die Anfrage an `oma-frontend` (Keywords wie „form“, „component“ und „Tailwind CSS“ dienen als Routing-Signale).
2. Schicht 1 (`SKILL.md`) ist bereits mit Agentenidentität, Kernregeln und Bibliotheksliste geladen.
3. Ressourcen der Schicht 2 werden bei Bedarf geladen:
   - `execution-protocol.md`: der 4-Schritte-Workflow (Analysieren, Planen, Implementieren, Verifizieren)
   - `snippets.md`: Formular- und Zod-Validierungsmuster sowie vorhandene Komponenten-Muster, wenn der Skill sie bereitstellt
<!-- oma-docs:ignore-start -->
4. Der Agent implementiert:
   - eine React-Komponente mit TypeScript in `src/features/auth/components/login-form.tsx`
   - ein Zod-Validierungsschema in `src/features/auth/utils/login-validation.ts`
   - Vitest-Tests in `src/features/auth/utils/__tests__/login-validation.test.ts`
   - ein Lade-Skeleton in `src/features/auth/components/skeleton/login-form-skeleton.tsx`
<!-- oma-docs:ignore-end -->
5. Der Agent führt die Checkliste aus: Barrierefreiheit (ARIA-Labels, semantisches HTML, Tastaturnavigation), mobiler Viewport, Performance (kein CLS), Error Boundaries.

**Erwartetes Ergebnis:** Eine abgegrenzte React-Komponente mit TypeScript, Validierung, Tests und Nachweisen zur Barrierefreiheit, sofern das Projekt diese Prüfungen unterstützt. Prompt und ausgewählter Workflow bestimmen, welche Dateien und Prüfungen tatsächlich ausgeführt werden.

---

## Beispiel 2: Multi-Domain-Projekt

**Du gibst ein:**
```text
Build a TODO app with user authentication, task CRUD, and a mobile companion app
```

**Was passiert:**

1. Die Anfrage umfasst Frontend-, Backend- und Mobile-Arbeit. Der Host-Agent kann anhand dieses Umfangs einen Koordinationsansatz empfehlen.
2. Der Keyword-Erkennungs-Hook startet aus diesem Satz keinen Workflow: Er aktiviert nur `orchestrate`, `ultrawork`, `work` oder `ralph`, und nur, wenn der Prompt den Modus beim Namen nennt. Er klassifiziert die Anfrage nicht als Multi-Domain. Wähle den gewünschten Workflow mit einem ausdrücklichen Befehl.

**`/work` verwenden (schrittweise mit Benutzersteuerung):**

```text
/work Build a TODO app with user authentication, task CRUD, and a mobile app
```

3. **Schritt 1, PM-Agent plant:**
   - identifiziert Domänen: Backend (Auth-API, Task-CRUD), Frontend (Login, Task-Liste), Mobile (Flutter-App)
   - definiert API-Verträge: `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `GET /tasks`, `POST /tasks`, `PUT /tasks/:id`, `DELETE /tasks/:id`
   - erstellt eine Aufgabenaufschlüsselung nach Prioritätsstufen (niedrigere Stufen laufen zuerst):
     - Stufe 1: Backend-Auth-API, Backend-Task-CRUD-API
     - Stufe 2: Frontend-Login/Registrierung, Frontend-Task-Liste, Mobile-Auth-Screens, Mobile-Task-Liste
     - Stufe 3: QA-Review
   - speichert nach `.agents/results/plan-{sessionId}.json`

4. **Schritt 2, Plan prüfen:** Der Agent stellt den Plan vor und fährt im Rahmen der bestehenden Autorisierung fort. Er fragt nur nach einer wesentlichen fehlenden Entscheidung oder einer neuen Autorisierung.

5. **Schritt 3, Agenten nach Prioritätsstufe starten:**
   ```bash
   # Tier 1 (parallel). Task IDs come from .agents/results/plan-session-todo-01.json
   oma agent spawn backend "JWT auth API + task CRUD endpoints" session-todo-01 --task-id api-auth -w ./apps/api &
   oma agent spawn db "User and task schema design" session-todo-01 --task-id db-schema &
   wait

   # Tier 2 (parallel, after tier 1 completes)
   oma agent spawn frontend "Login, register, task list UI" session-todo-01 --task-id web-ui -w ./apps/web &
   oma agent spawn mobile "Auth and task screens" session-todo-01 --task-id mobile-ui -w ./apps/mobile &
   wait
   ```

   `--task-id` muss mit einer Task-`id` im Sitzungsplan übereinstimmen; ohne das Flag entspricht die Task-ID der Agenten-ID, und eine geplante Sitzung lehnt eine ID ab, die sie nicht enthält (`Unknown plan task`). Ad-hoc-Sitzungen ohne Plan können das Flag weglassen.

6. **Schritt 4, QA-Agent prüft:**
   - Sicherheit: OWASP-Top-10-Konformität (JWT-Validierung, CSRF, SQL-Injection-Prüfung)
   - Performance: N+1-Abfragen und Pagination prüfen
   - Barrierefreiheit: WCAG 2.2 AA für alle Frontend-Komponenten
   - Domänenübergreifend: API-Verträge zwischen Frontend, Mobile und Backend abgleichen

7. **Schritt 5, iterieren:** Wenn QA CRITICAL-Probleme findet, den zuständigen Agenten mit dem QA-Bericht erneut starten.

---

## Beispiel 3: Bugfixing

**Du gibst ein:**
```text
There's a bug. Clicking the save button shows "Cannot read property 'map' of undefined" in the task list
```

**Was passiert:**

Rufen Sie in Serena `initial_instructions` auf, um eine Sitzungs-ID zu erhalten, und übergeben Sie sie an `serena_repl`.

1. `oma-debug` wird automatisch aktiviert (Keywords: „bug“, „error“, „Cannot read property“).
2. **Schritt 1, sammeln:** Fehlermeldung und Kontext werden erfasst.
<!-- oma-docs:ignore-start -->
3. **Schritt 2, reproduzieren:** In Serena REPL `s.fs.search_for_pattern` findet den `.map()`-Aufruf in `src/features/tasks/components/task-list.tsx`.
<!-- oma-docs:ignore-end -->
4. **Schritt 3, diagnostizieren:** `s.lsp.find_referencing_symbols` verfolgt den Datenfluss:
   - Der `useQuery`-Hook lädt Aufgaben aus der API.
   - Die Komponente rendert, bevor die Daten eintreffen.
   - `tasks` ist während des Ladezustands `undefined`.
   - Grundursache: Prüfung des Ladezustands vor `.map()` fehlt.
5. **Schritt 4, Korrektur vorschlagen:** Eine minimale Änderung mit Ladezustandsprüfung und Null-Guard vorlegen.
6. **Schritt 5, implementieren:**
   - Lade-Skeleton ergänzen, während Daten abgerufen werden.
   - Nullprüfung ergänzen: `tasks?.map()` oder bei Ladezustand früh zurückkehren.
   - Regressionstest schreiben, der korrektes Rendern bei `tasks` gleich `undefined` prüft.
7. **Schritt 6, ähnliche Muster scannen:** Mit `s.fs.search_for_pattern` nach weiteren `.map()`-Aufrufen auf potenziell undefinierten Arrays suchen.
   - Drei ähnliche Muster in `user-list.tsx`, `comment-list.tsx` und `notification-list.tsx` finden.
   - Dasselbe Korrekturmuster gezielt anwenden.
8. **Schritt 7, dokumentieren:** Bug-Bericht mit Grundursache, Korrektur und Vorbeugung im Memory speichern.

---

## Beispiel 4: Design-System

**Du gibst ein:**
```text
/design Define a dark, premium visual system for my B2B SaaS analytics product. English and Korean, WCAG AA.
```

**Was passiert:**

1. **Skill laden:** Der Workflow liest den Skill `oma-design` und sein Ausführungsprotokoll. Der Skill verantwortet die Supplier-Auswahl und den Design-Vertrag des Projekts.
2. **Umfang und Kontext klären:** Die Anfrage wird als Design-System-Dokument eingestuft. Der Workflow liest die vorhandene `DESIGN.md`, `.design-context.md` (falls vorhanden), Markenmaterial, unterstützte Sprachen und die betroffene UI und sucht nach vorhandenen UI-Bibliotheken, Theme-Dateien und Tokens. Bei einem bestehenden Produkt klärt er zuerst Preserve oder Overhaul. Er fragt nur nach einer Entscheidung, die das Ergebnis wesentlich verändert und die weder die Anfrage noch die Codebasis beantwortet; dieser Prompt nennt Sprachen, Zielgruppe und Barrierefreiheitsziel bereits, daher folgt kein Fragenkatalog.
3. **Leitlinien auswählen und Referenzen sammeln:** Für die Operation wird ein externer Design-Skill ausgewählt: Interface Design für ein Dashboard oder eine SaaS-Produkt-UI, Taste für sonstige neue Web-Art-Direction, Impeccable für Kritik oder Feinschliff einer bestehenden UI. Ein angeforderter Vendor-Seed, eine Stitch-Operation, Asset-Leitlinien oder Data-Grid-Regeln werden nur geladen, wenn die Aufgabe sie verlangt.
4. **Richtung festlegen:** Die ausgewählten Leitlinien werden auf die Projektbelege angewendet. Alternative Richtungen werden nur vorgestellt, wenn eine offene Entscheidung das Ergebnis wesentlich beeinflusst; eine Richtung, die du bereits gewählt hast, wird übernommen. Jede Richtung bleibt innerhalb der Marke, der CJK-Schriftabdeckung für Koreanisch, des bestehenden Implementierungs-Stacks, des responsiven Verhaltens ab dem kleinsten unterstützten Viewport und von WCAG AA.
5. **Artefakt erzeugen:** `DESIGN.md` wird mit allen neun Abschnitten erstellt oder aktualisiert, einschließlich Abschnitt 9 (Agent Prompt Guide). Tokens bilden semantische Rollen auf das bestehende Token-System und Theme-Format des Projekts ab; eine parallele Konfiguration wird nicht eingeführt. Implementierungscode wird nicht geschrieben.
6. **Verifizieren und übergeben:** Die zutreffenden Checklistenpunkte werden geprüft, und es wird benannt, was inspiziert wurde. Prüfungen, die eine gerenderte Implementierung brauchen, werden spezifiziert, bleiben aber unausgeführt. Der Bericht führt die gelieferten Artefakte, die gewählte Route, die Verifikationsergebnisse und die verbleibenden Einschränkungen auf und übergibt die Implementierung dann an `oma-frontend` (Web) oder `oma-mobile` (nativ).

---

## Beispiel 5: parallele CLI-Ausführung

```bash
# Single agent for a simple task
oma agent spawn frontend "Add dark mode toggle to the header" session-ui-01

# Three agents in parallel for a full-stack feature
oma agent spawn backend "Implement notification API with WebSocket support" session-notif-01 -w ./apps/api &
oma agent spawn frontend "Build notification center with real-time updates" session-notif-01 -w ./apps/web &
oma agent spawn mobile "Add push notification screens and in-app notification list" session-notif-01 -w ./apps/mobile &
wait

# After editing .agents/agents/ or workflows, regenerate vendor-native files
oma link claude codex antigravity

# Monitor while agents work (separate terminal)
oma dashboard terminal        # Terminal UI with live table
oma dashboard web             # Web UI; prints http://127.0.0.1:9847/

# After implementation, run QA
oma agent spawn qa "Review notification feature across all platforms" session-notif-01

# Check session statistics after completion
oma stats get
```

Wenn die aktuelle Laufzeit dem Ziel-Vendor in `.agents/oma-config.yaml` entspricht, sollten Workflows native Subagenten bevorzugen:

- Claude Code -> `.claude/agents/*.md`
- Codex CLI -> `.codex/agents/*.toml`
- Qwen Code -> `.qwen/agents/*.md`, ausgewählt über den `subagent_type` des Agent-Tools
- Antigravity CLI/IDE -> `oma agent spawn` über `agy`

Cross-Vendor-Aufgaben und `model_preset: free` verwenden `oma agent spawn`. Der native Dispatch erfordert weiterhin den [Ergebnis-Lebenszyklus](./agent-results-and-resume.md), um Verifizierungsbelege zu erfassen.

---

## Beispiel 6: ultrawork für maximale Qualität

**Du gibst ein:**
```text
/ultrawork Build a payment processing module with Stripe integration
```

**Was passiert (5 Phasen, 17 Schritte, 12 isolierte Review-Schritte):**

**Phase 1, PLAN (Schritte 1–4, PM-Agent inline):**
- Schritt 1: Plan mit Aufgabenzerlegung, API-Verträgen und Abhängigkeiten erstellen
- Schritt 2: Plan-Review (Vollständigkeitsprüfung; sind alle Anforderungen abgebildet?)
- Schritt 3: Meta-Review (prüfen, ob das Review ausreichte)
- Schritt 4: Over-Engineering-Review (MVP-Fokus, keine unnötige Komplexität)
- PLAN_GATE: Plan dokumentiert, Annahmen aufgelistet, Umfang autorisiert

**Phase 2, IMPL (Schritt 5, Dev-Agenten gestartet):**
- Backend-Agent implementiert Stripe-Integration (Webhooks, Idempotenz, Fehlerbehandlung)
- Frontend-Agent erstellt Checkout-Flow und UI für den Zahlungsstatus
- Schritt 5.2: Eine Baseline nur aufzeichnen, wenn ein definierter Messvergleich erforderlich ist
- IMPL_GATE: Anwendbare Prüfungen ohne Dateiausgabe und Tests bestehen, nur geplante Dateien geändert; Build-Prüfungen nur auf ausdrücklichen Wunsch

**Phase 3, VERIFY (Schritte 6–8, QA-Agent gestartet):**
- Schritt 6: Alignment-Review (entspricht die Implementierung dem Plan?)
- Schritt 7: Sicherheits-/Bug-Review (OWASP, npm audit, Stripe-Sicherheitspraktiken)
- Schritt 8: Verbesserungs-/Regression-Review (keine Regressionen)
- VERIFY_GATE: null CRITICAL, null HIGH, anwendbare Messziele des Projekts erreicht

**Phase 4, REFINE (Schritte 9–13, Refactor-Agent gestartet):**
- Schritt 9: Große Dateien (> 500 Zeilen) und Funktionen (> 50 Zeilen) aufteilen
- Schritt 10: Integrations-/Wiederverwendungs-Review (doppelte Logik entfernen)
- Schritt 11: Seiteneffekt-Review (Kaskadenauswirkung mit `s.lsp.find_referencing_symbols` verfolgen)
- Schritt 12: Vollständiges Änderungs-Review (Namenskonsistenz, Stilabgleich)
- Schritt 13: Toten Code bereinigen
- REFINE_GATE: keine ungelöste gemessene Regression, Code bereinigt

**Phase 5, SHIP (Schritte 14–17, QA-Agent gestartet):**
- Schritt 14: Code-Qualitäts-Review (Lint, Typen, Abdeckung)
- Schritt 15: UX-Flow-Verifikation (End-to-End-Zahlungsablauf)
- Schritt 16: Review verwandter Probleme (abschließende Kaskadenprüfung)
- Schritt 17: Deployment-Bereitschaft (Secrets-Management, Migrationen, Rollback-Plan)
- SHIP_GATE: Alle Prüfungen bestehen; bestehende Autorisierung nutzen. Veröffentlichung oder Deployment erfordert eine Autorisierung für diese Aktion.

---

## Alle Workflow-Befehle

| Befehl | Typ | Zweck | Wann verwenden |
|---------|------|-------------|-------------|
| `/oma-mode` | Persistent | Ziel entgegennehmen, Route wählen, sie ausführen und weitermachen, bis die Abschlussbedingung erfüllt oder ein Limit erreicht ist | Wenn du ein Ziel übergeben möchtest, statt einen Workflow auszuwählen |
| `/orchestrate` | Persistent | Plan laden oder erstellen und parallele Ausführung mit Überwachung und Verifikation delegieren | Unabhängige Aufgaben für automatisierte Koordination |
| `/work` | Persistent | PM-Plan, parallele Implementierung und ein QA-Durchlauf über das Gesamtergebnis, im autorisierten Umfang | Features über mehrere Domänen, wenn du den PM-geführten Ablauf möchtest |
| `/ultrawork` | Persistent | Qualitätsworkflow mit 5 Phasen, 17 Schritten und 12 isolierten Review-Prüfpunkten | Maximale Qualität bei produktionskritischem Code |
| `/plan` | Nicht-persistent | PM-gesteuerte Aufgabenzerlegung, API-Verträge und nachverfolgte Plan-Artefakte in `docs/plans/work/` (fortlaufendes `NNN-name.md`, Feld `Status`) | Vor komplexer Multi-Agenten-Arbeit oder bei benötigten Entscheidungsprotokollen |
| `/brainstorm` | Nicht-persistent | Design-first-Ideenfindung mit 2–3 Ansätzen | Vor der Festlegung auf einen Implementierungsansatz |
| `/deepinit` | Nicht-persistent | Vollständige Projektinitialisierung (AGENTS.md, ARCHITECTURE.md, docs/) | Einrichtung von oh-my-agent in einer bestehenden Codebasis |
| `/review` | Nicht-persistent | QA-Pipeline: OWASP-Sicherheit, Performance, Barrierefreiheit und Codequalität. Der Umfang ergibt sich aus der Anfrage; Standard sind die aktuellen Änderungen | Vor Merge oder Deployment |
| `/security` | Nicht-persistent | Anwendungsquellcode, Agenten-Skills oder MCP-Komponenten scannen, Befunde validieren und Sicherheits-Gates über `oma-security` konfigurieren. Penetrationstests eines abgegrenzten Web-Test-Deployments laufen nur gegen eine vom Benutzer bereitgestellte, geprüfte Laufzeitplattform | Vor einem Release oder wenn eine Änderung einen Sicherheitsscan oder ein Gate braucht |
| `/debug` | Nicht-persistent | Strukturiertes Debugging: reproduzieren, diagnostizieren, korrigieren, Regressionstest, Scan | Untersuchung von Bugs und Fehlern |
| `/design` | Nicht-persistent | Grenzt eine Design-Aufgabe ein, wählt die passenden Design-Leitlinien aus und liefert über `oma-design` Befunde, `DESIGN.md`, eine Redesign-Richtung oder Design-Tokens | Ein visuelles System definieren oder prüfen, UI-Redesigns, Design-Audits |
| `/scm` | Nicht-persistent | SCM für Git (Branch/Merge/Konflikt/Worktree/Baseline) plus Conventional-Commit-Erzeugung mit Typ-/Scope-Erkennung und Feature-Aufteilung | Nach Codeänderungen oder bei Repository-Konfigurationsaufgaben |
| `/stack-set` | Nicht-persistent | Tech-Stack erkennen und Backend-, Frontend- oder Mobile-Referenzen (Swift/Kotlin/Flutter/RN) erzeugen | Sprachspezifische Coding-Konventionen einrichten |
| `/architecture` | Nicht-persistent | Architektur diagnostizieren, Optionen vergleichen und Entscheidungsprotokolle erstellen | Grenzen prüfen oder Architektur wählen |
| `/convert` | Nicht-persistent | Dokumentkonvertierung an den passenden Skill routen | HWP/HWPX- oder PDF-Quelldateien konvertieren |
| `/docs` | Nicht-persistent | Dokumentation verifizieren und diffbezogene Sync-Vorschläge erstellen | Docs gegen die aktuelle Codebasis prüfen |
| `/explain` | Nicht-persistent | Offline-HTML-Erklärer für eine Codeänderung oder ein Thema erzeugen, mit `oma explain validate` validieren und mit `oma explain render --open` öffnen | Diff, PR, Branch oder Commit-Bereich erklären oder ein Thema erläutern |
| `/recap` | Nicht-persistent | Arbeit über unterstützte KI-Tool-Historien zusammenfassen | Tages- oder Zeitraum-Retrospektiven |
| `/schedule` | Nicht-persistent | Wiederkehrende Agentenjobs registrieren | Nächtliche Recaps, Scans oder Wartung |
| `/video` | Nicht-persistent | Reproduzierbare Videos aus Skripten, Narration und Visuals erstellen | Shorts, Erklär- und Demo-Videos |
| `/ralph` | Persistent | Veralteter Alias von `/oma-mode` | `/oma-mode` |

---

## Beispiele für Auto-Erkennung

Der Keyword-Hook startet nur fünf persistente Modi, und nur, wenn der Prompt den Modus beim Namen nennt. Andere Workflows starten über ihren Slash-Befehl.

| Eingabe | Erkannter Workflow | Sprache |
|----------|------------------|----------|
| "Orchestrate this deployment." | `/orchestrate` | Englisch |
| "orquestar este trabajo" | `/orchestrate` | Spanisch |
| "ultrawork this refactor" | `/ultrawork` | Englisch |
| "ulw로 고쳐줘" | `/ultrawork` | Koreanisch |
| "Switch to work mode for this refactor." | `/work` | Englisch |
| "work workflow로 진행해줘" | `/work` | Koreanisch |
| "ralph this task" | `/ralph` | Englisch |
| "랄프로 끝까지 해줘" | `/ralph` | Koreanisch |

Sätze wie "plan the authentication feature", "fix the login bug", "do everything in parallel" und "don't stop until it's done" starten keinen Workflow.

**Informationelle Fragen werden herausgefiltert:**

| Eingabe | Ergebnis |
|----------|--------|
| "what is orchestrate?" | Kein Workflow (Informationsmuster: "what is") |
| "explain how /plan works" | Kein Workflow (Informationsmuster: "explain") |
| "어떻게 사용해?" | Kein Workflow (Informationsmuster: "어떻게") |
| "レビューとは何ですか" | Kein Workflow (Informationsmuster: "とは") |

---

## Alle 32 Skills: Kurzreferenz

Das `all`-Preset des Installers folgt der Live-Registry. Die Tabelle gruppiert alle aktuellen Skills nach ihrem Hauptzweck; an einer Grenze kann ein Skill weiterhin mit einem anderen zusammenarbeiten.

| Skill | Besonders geeignet für | Primäre Ausgabe |
|-------|---------|---------------|
| **oma-academic-writing** | Akademisches Schreiben, Überarbeiten und Anti-KI-Review | Publikationsorientierte Prosa sowie Überarbeitungen von Claims und Belegen |
| **oma-architecture** | Systemgrenzen, Trade-offs, ADRs | Architekturempfehlung oder Entscheidungsprotokoll |
| **oma-backend** | APIs, Auth, Serverlogik, Migrationen | Router-/Service-/Repository-Änderungen und Verifikation |
| **oma-brainstorm** | Unklare Ideen und Ansatzvergleich | Designdokument in `docs/plans/designs/` |
| **oma-db** | Schemaentwurf, ERD, Query-Tuning, Kapazitätsplanung | Schemadokumentation, Migrationen und Wiederherstellungsplan |
| **oma-debug** | Bug-Reproduktion und Grundursachenanalyse | Minimale Korrektur, Regressionsevidenz und Musterscan |
| **oma-security** | Sicherheitsscans von Quellcode, Agenten-Skills und MCP; Penetrationstests nur auf einer vom Benutzer bereitgestellten, geprüften Laufzeitplattform | Validierte Befunde und Scan-Gate-Konfiguration |
| **oma-design** | Visuelle Systeme, `DESIGN.md`, Redesign-Richtung, UI-Design-Review | Design-Entscheidung oder Befunde, `DESIGN.md`, wenn sich das System ändert, und eine Übergabe an die Implementierung |
| **oma-dev-workflow** | CI/CD, Monorepos, Migrationen, Release-Automatisierung | Workflow-Konfiguration und Release-Prüfungen |
| **oma-docs** | Defekte Referenzen und Dokumentations-Drift | Verify-Bericht oder diffbezogene Sync-Kandidaten |
| **oma-explanation** | Walkthroughs von Diff, PR, Branch oder Commit; Themenerklärungen | Offline-HTML-Erklärer (Background, Intuition, Code und Quiz bei einer Änderung) |
| **oma-frontend** | UI-Komponenten, Formulare, Seiten, Angular- oder React-Styling | Frontend-Änderungen und passende Prüfungen |
| **oma-hwp** | HWP-/HWPX-/HWPML-Konvertierung | Markdown mit Überschriften, Tabellen, Bildern und Links |
| **oma-image** | Bildgenerierung und visuelle Assets | Reproduzierbarer Bildlauf mit Manifest |
| **oma-market** | Pain Points, Trends, Wettbewerbs- und Discovery-Forschung | LAW-konformer Research-Brief mit Frameworks |
| **oma-mobile** | Flutter-, React-Native-, Swift-iOS- und Kotlin-Android-Arbeit | Mobile Screens, State, Plattformintegration und Tests |
| **oma-observability** | Traces, Metriken, Logs, Profile, SLOs, Incident-Forensik | Schichtenbezogene Observability-Empfehlung oder Implementierungsleitfaden |
| **oma-orchestration** | Automatisierte parallele Agentenausführung | Koordinierte Pläne, Memory-Updates und Ergebnissammlung |
| **oma-pdf** | PDF-Konvertierung und OCR-bewusste Extraktion | Markdown mit Lesereihenfolge, Tabellen, Listen und Bildern |
| **oma-pm** | Anforderungen, Aufgabenzerlegung, API-Verträge | `.agents/results/plan-{sessionId}.json` und Task Board |
| **oma-qa** | Sicherheits-, Performance-, Barrierefreiheits- und Qualitätsreview | Befundbericht mit Schweregrad und Behebungsevidenz |
| **oma-recap** | Toolübergreifende Arbeitsretrospektiven | Tages- oder Zeitraum-Recap in `.agents/results/recap/` |
| **oma-refactor** | Verhaltensbewahrendes Umstrukturieren | Refactor-Änderungen mit Charakterisierung und Qualitätsevidenz |
| **oma-scholar** | Wissenschaftliche Suche und Paper-Sidecars | Validierte `.knows.yaml`-Sidecar-Operationen |
| **oma-scm** | Git-Branches, Worktrees, Baselines und Commit-Hygiene | SCM-Plan oder Conventional-Commit-Ausgabe |
| **oma-search** | Externe Dokumentation, Webquellen, Remote-Code und Lesen bekannter URLs | Zitierte Quellen mit Route, Provider, Belegen und Einschränkungen |
| **oma-skill-creation** | OMA-Skills erstellen und auditieren | SSL-lite-Skill-Dateien und `oma skill audit`-Ergebnisse |
| **oma-slide** | HTML-Präsentationen und Exporte | Validiertes gebündeltes HTML, PDF, PNG oder PPTX |
| **oma-tf-infra** | Terraform-Infrastruktur, IAM und Policy-as-Code | Terraform-Module, Pläne und Kontrollen |
| **oma-translation** | UI-, Dokumentations- und Marketing-Lokalisierung | Kontextwahrender übersetzter Inhalt |
| **oma-video** | Shorts, Erklär- und Demo-Videos | Reproduzierbarer Videolauf mit Assets und Manifest |
| **oma-voice** | Lokales TTS, STT und Voiceovers | Audio- oder Transkriptionsartefakte mit Manifest |

---

## Dashboard einrichten

```bash
oma dashboard terminal   # live table in this terminal; Ctrl+C to exit
oma dashboard web        # prints http://127.0.0.1:9847/; open it in a browser
```

Beide Befehle überwachen `.agents/state/memories/` im aktuellen Verzeichnis. Übergib `--project-root <path>`, um ein anderes Projekt zu überwachen, oder setze `MEMORIES_DIR`. Die Agententabelle hat vier Spalten:

| Spalte | Quelle |
|--------|--------|
| Agent | `task-board.md` oder in Memory-Dateien gefundene Agentennamen |
| Status | Terminal-Symbole: ● läuft (grün), ✓ abgeschlossen (cyan), ✗ fehlgeschlagen (rot), ○ blockiert (gelb), ◌ ausstehend (gedimmt) |
| Turn | `turn: N` in der Datei `progress-<agent>*.md` des Agenten |
| Task | Aufgabentext aus dem Task Board oder der Datei des Agenten |

Unter der Tabelle zeigen beide Dashboards die neueste Aktivität aus den fünf zuletzt geänderten Memory-Dateien. Layouts, Datenquellen und Wiederherstellungsschritte stehen unter [Dashboard-Überwachung](./dashboard-monitoring.md).

---

## Schlüsselkonzepte erklärt

### Progressive Offenlegung

Skills werden in zwei Schichten geladen, um Tokens zu sparen. Schicht 1 (`SKILL.md`) gelangt in den Kontext, wenn der Host den Skill routet; der Injector übergibt einen Pfad, nicht den Inhalt. Schicht 2 (`resources/`) wird nur gelesen, wenn die Aufgabe sie braucht; der Schwierigkeitsgrad legt ein weiches Budget fest, keine Dateiliste. Wie viel das spart, hängt von den Skills und der Aufgabe ab; miss es daher, statt eine Zahl anzunehmen. Die [Token-Einsparungsberechnung](../core-concepts/skills.md#token-savings-math) enthält das Skript und erklärt, was seine Schätzungen abdecken.

### Token-Optimierung

Zusätzlich zur progressiven Offenlegung spart oh-my-agent Tokens durch:
- Mit `s.lsp.find_symbol(..., include_body=True)` den für die Aufgabe relevanten Code lesen.
- **Lazily geladene Ressourcen:** Fehler-Playbooks erst bei Fehlern, Checklisten erst bei der Verifikation laden
- **Schwierigkeitsabhängige Verzweigung:** Simple-Aufgaben überspringen die Analyse und nutzen minimale Checklisten
- **Fortschrittsverfolgung:** Agenten halten gelesene Dateien fest, um erneute Lektüre zu vermeiden

### CLI-Spawning

Bei `oma agent spawn` führt die CLI aus:
1. Vendor der Rolle aus expliziten Optionen, Agenten-Overrides, Modell-Preset und konfiguriertem Fallback auflösen
2. Vendor-spezifisches Ausführungsprotokoll aus `.agents/skills/_shared/runtime/execution-protocols/{vendor}.md` injizieren
3. Agenten-Prompt aus SKILL.md-Kernregeln, Ausführungsprotokoll und aufgabenrelevanten Ressourcen zusammensetzen
4. Agenten als unabhängigen CLI-Prozess starten
5. Einen strukturierten Ausführungsbeleg (Receipt) unter `.agents/state/agent-runs/` aufzeichnen und einen Pfad zur Ergebnisdeklaration (Claim) injizieren
6. Der Agent schreibt eine strukturierte Ergebnisdeklaration (Claim); lesbare Fortschritts- und Ergebnis-Markdown-Dateien sind ergänzend

### Projekt-Memory-Speicher

Agenten koordinieren über dauerhafte Dateien in `.agents/state/memories/` (ältere Projekte fallen auf `.serena/memories/` zurück). Der Orchestrator schreibt sitzungs- und taskbezogene Dateien pro Lauf. Jeder Lauf schreibt `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` und `result-{agentId}-{taskId}-{runId}-{sessionId}.md`, wenn Markdown-Fortschritt oder -Ergebnis aktiviert ist; strukturierte Ausführungsbelege (Receipts) und Ergebnisdeklarationen (Claims) unter `.agents/state/agent-runs/` sind für CLI-Spawns maßgeblich. Agenten lesen und schreiben diese Dateien mit ihren nativen Dateitools; die Tool-Zuordnung bleibt in `.agents/mcp.json → memoryConfig.tools` konfigurierbar.

### Dokumente und Berichte

Verwende `docs/decisions/` für Ansatzvorschläge und ADRs, mit einem `Status`-Feld wie `draft`, `accepted` oder `superseded`. UI-Design gehört in `DESIGN.md`. Arbeitspläne bleiben in `docs/plans/work/`, und übernommene API-Verträge bleiben in `docs/plans/contracts/`.

Ausführungsberichte und Vertragsentwürfe gehören in `.agents/results/`. Wird ein Dokument zu einer gepflegten Projektreferenz, verschiebe es in das passende `docs/`-Verzeichnis und hinterlasse am bisherigen Ort einen Link. Das vollständige Layout und die Migrationsbefehle stehen unter [Artefakt-Layout](./artifact-layout.md).

### Workspaces

<!-- oma-docs:ignore-start -->
Das `-w`-Flag von `agent spawn` isoliert einen Agenten in einem bestimmten Verzeichnis. Das ist für parallele Ausführung entscheidend. Ohne Workspace-Isolation könnten zwei Agenten gleichzeitig dieselbe Datei ändern und Konflikte erzeugen. Standardlayout: `./apps/api` (Backend), `./apps/web` (Frontend), `./apps/mobile` (Mobile).
<!-- oma-docs:ignore-end -->

---

## Tipps

1. **Prompts konkret formulieren.** „Baue eine TODO-App mit JWT-Auth, React-Frontend, Express-Backend und PostgreSQL“ liefert bessere Ergebnisse als „Mach eine App“.

2. **Workspaces für parallele Agenten verwenden.** Immer `-w ./path` übergeben, damit gleichzeitig laufende Agenten keine Dateikonflikte erzeugen.

3. **API-Verträge vor dem Start von Implementierungsagenten festlegen.** Zuerst `/plan` ausführen, damit Frontend- und Backend-Agenten dieselben Endpunktformen verwenden.

4. **Aktiv überwachen.** Ein Dashboard-Terminal öffnen, damit fehlschlagende Agenten früh auffallen, statt Probleme erst nach Abschluss aller Agenten zu entdecken.

5. **Mit Re-Spawns iterieren.** Ist die Ausgabe eines Agenten nicht passend, ihn mit ursprünglicher Aufgabe und Korrekturkontext erneut starten. Nicht von vorn beginnen.

6. **Koordination an die Aufgabe anpassen.** Für eine Domäne mit einem einzelnen Skill beginnen; bei Koordinationsbedarf oder einem ausdrücklichen Qualitätsprozess die [Auswahlhilfe](/docs/core-concepts/workflows#choosing-a-skill-or-workflow) verwenden.

7. **Bei unklaren Ideen `/brainstorm` vor `/plan` verwenden.** Brainstorm klärt Absicht und Ansatz, bevor der PM-Agent Aufgaben zerlegt.

8. **Bei neuen Codebasen `/deepinit` ausführen.** Dadurch entstehen AGENTS.md und ARCHITECTURE.md, die allen Agenten die Projektstruktur erklären.

9. **`model_preset` konfigurieren.** Mit `auto` beginnen, ein festes Preset wie `claude`, `antigravity`, `codex`, `qwen`, `cursor`, `kiro` oder `mixed` wählen oder `free` mit lokalem Gateway verwenden. Für feingranulare Steuerung `agents:`-Overrides ergänzen. Siehe [Modelle pro Agent](./per-agent-models.md).

10. **`/ultrawork` verwenden, wenn der vollständige Review-Prozess ausdrücklich gewünscht ist.** Der 5-Phasen-Workflow führt 12 isolierte Review-Schritte aus; das Laden eines Skills löst diese Prüfungen allein nicht aus.

---

## Fehlerbehebung {#troubleshooting}

Häufige Probleme stehen unten. Für Fehlermeldungen, fehlgeschlagene Laufergebnisse, Zeitpläne und Hooks siehe [Fehlerbehebung](./troubleshooting.md).

| Problem | Ursache | Lösung |
|---------|-------|-----|
| Skills in der IDE nicht erkannt | `.agents/skills/` fehlt oder enthält keine `SKILL.md`-Dateien | Installer ausführen (`bunx oh-my-agent@latest`), Symlinks in `.claude/skills/` prüfen und IDE neu starten |
| CLI beim Spawning nicht gefunden | Ausgewählte KI-CLI nicht installiert oder nicht im `PATH` | `which <selected-cli>` ausführen (z. B. `claude`, `codex`, `agy`, `qwen` oder `kiro-cli`), neue Shell öffnen oder Installationsanleitung befolgen |
| Agenten erzeugen widersprüchlichen Code | Keine Workspace-Isolation | Separate Workspaces verwenden: `-w ./apps/api`, `-w ./apps/web` |
| Dashboard zeigt „No agents detected yet“ | Agenten haben noch nicht ins Memory geschrieben, oder das Dashboard überwacht ein anderes Verzeichnis | Auf die erste Fortschrittsdatei warten; aus dem Projektstamm ausführen oder `--project-root <path>` übergeben |
| `oma dashboard web` beendet sich mit „port 9847 is already in use“ | Ein anderer Prozess belegt den Port | `DASHBOARD_PORT=8080 oma dashboard web` |
| QA-Bericht enthält mehr als 50 Befunde | Für das erste Review einer großen Codebasis normal | Zuerst CRITICAL und HIGH bearbeiten; MEDIUM/LOW für spätere Sprints dokumentieren |
| Ein persistenter Modus startet, obwohl du nur seinen Namen erwähnt hast | Der Prompt nennt `oma-mode`, `orchestrate`, `ultrawork`, `work mode` oder `ralph` außerhalb einer Frage oder eines Codeblocks | „workflow done“ sagen, um ihn freizugeben. Fehltrigger melden, damit die Erkennung verbessert werden kann. |
| Persistenter Workflow stoppt nicht | Zustandsdatei existiert noch | Im Chat „workflow done“ sagen oder Zustandsdatei manuell aus `.agents/state/` löschen |
| Agent bei HIGH-Klärung blockiert | Anforderungen zu unklar | Angeforderte Antworten geben und anschließend erneut ausführen |
| MCP-Tools funktionieren nicht | Serena nicht konfiguriert oder nicht gestartet | `oma doctor` zur Prüfung der MCP-Konfiguration ausführen |
| Agent überschreitet Ausführungsbudget | Aufgabe zu komplex für einen Lauf | Aufgabe zerlegen, Workflow mit klaren Grenzen verwenden oder mit engerem Akzeptanzvertrag erneut versuchen |
| Falsche CLI für Agent verwendet | `model_preset` nicht konfiguriert oder Agenten-Override fehlt | `oma install` zur Konfiguration ausführen oder `model_preset` in `oma-config.yaml` setzen. Siehe [Modelle pro Agent](./per-agent-models.md). |

---

## Nächste Schritte

- Eine Änderung in einer Domäne: [Einzelner Skill](./single-skill.md)
- Ein Feature über mehrere Domänen: [Multi-Agenten-Projekte](./multi-agent-project.md)
- Ein Bug mit Fehlermeldung: [Bugfixing](./bug-fixing.md)
- Einen Lauf beobachten: [Dashboard-Überwachung](./dashboard-monitoring.md)
- Agentenergebnisse prüfen oder fortsetzen: [Ergebnisse und Fortsetzen](./agent-results-and-resume.md)
- OMA-Dokumente finden oder migrieren: [Artefakt-Layout](./artifact-layout.md)
- Etwas ist fehlgeschlagen: [Fehlerbehebung](./troubleshooting.md)
- Details zur Projektintegration: [Integrationsanleitung](./integration.md)
- Begriffe aus diesen Leitfäden: [Glossar](../getting-started/glossary.md)
