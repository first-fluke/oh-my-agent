---
title: "Anleitung: Multi-Agenten-Projekte"
sidebar_label: Multi-Agenten-Projekte
description: Vollständige Anleitung zur Koordination mehrerer Domänenagenten über Frontend, Backend, Datenbank, Mobile und QA von der Planung bis zum Merge.
---

# Anleitung: Multi-Agenten-Projekte

## Wann Multi-Agenten-Koordination einsetzen

Setzen Sie Multi-Agenten-Koordination ein, wenn ein Feature mehrere Domänen umfasst, etwa eine Backend-API, eine Frontend-UI, ein Datenbankschema, einen Mobile-Client oder ein QA-Review, und diese Domänen parallel vorankommen können, ohne dieselben Dateien zu ändern.

Multi-Agenten-Koordination ist die richtige Wahl, wenn:

- Die Aufgabe 2 oder mehr Domänen umfasst (Frontend, Backend, Mobile, DB, QA, Debug, PM).
- API-Verträge zwischen den Domänen bestehen (z. B. ein REST-Endpunkt, der sowohl von Web als auch Mobile konsumiert wird).
- Sie parallele Ausführung wünschen, um die Gesamtdauer zu verkürzen.
- Sie nach der Implementierung ein QA-Review über alle Domänen hinweg benötigen.

Passt Ihre Aufgabe vollständig in eine Domäne, verwenden Sie stattdessen den spezifischen Agenten direkt.

---

## Die vollständige Abfolge: /plan bis /review

Der empfohlene Multi-Agenten-Workflow hat vier Schritte.

```mermaid
flowchart LR
  plan["/plan"] --> planFile["plan-{sessionId}.json"]
  planFile -->|"loaded by"| work["/work"]
  work -.->|"no usable plan"| plan
  work --> spawn["Agents per priority tier (Orca workers, native subagents, or oma agent spawn)"]
  spawn --> review["/review (QA)"]
```

### Schritt 1: /plan — Anforderungen und Aufgabenzerlegung

Der `/plan`-Workflow läuft inline (kein Subagenten-Spawning) und erzeugt einen strukturierten Plan.

```text
/plan
```

Was passiert:

1. **Anforderungen erfassen** — Der PM-Agent fragt nach Zielgruppen, Kernfunktionen, Einschränkungen und Deployment-Zielen.
2. **Technische Machbarkeit analysieren** — Verwendet den konfigurierten Code-Intelligence-Anbieter, um die vorhandene Codebasis nach wiederverwendbarem Code und Architekturmustern zu scannen.
3. **API-Verträge definieren** — Entwirft Endpunkt-Verträge (Methode, Pfad, Anfrage-/Antwort-Schemata, Auth, Fehlerantworten) und speichert sie in `.agents/results/api-contracts/` (Laufartefakte); dauerhafte Spezifikationen werden beim Commit nach `docs/plans/contracts/` übernommen.
4. **In Aufgaben zerlegen** — Zerlegt das Projekt in umsetzbare Aufgaben, jeweils mit: zugewiesenem Agenten, Titel, Akzeptanzkriterien, Prioritätsstufe (Stufe 1 läuft zuerst) und Abhängigkeiten.
5. **Plan zeigen** — Präsentiert Aufgaben, Agenten, Reihenfolge und Abschlusskriterien und fährt dann fort. Der Workflow fragt nur, wenn eine Entscheidung oder eine Genehmigung fehlt.
6. **Plan speichern** — Schreibt den Plan nach `.agents/results/plan-{sessionId}.json` und bei Medium- und Complex-Arbeit einen Tracker nach `docs/plans/work/`.

Die Ausgabe `.agents/results/plan-{sessionId}.json` ist die Eingabe für `/work`.

### Schritt 2: /work — Ausführung

```text
/work
```

1. Lädt `.agents/results/plan-{sessionId}.json` oder einen anderen Plan, den Sie genannt haben oder der das Ziel dieser Anfrage hat, und sagt, welcher es ist. Wenn kein verwendbarer Plan vorhanden ist, erstellt es über `/plan` einen mit derselben Sitzungs-ID; Sie sehen diesen Plan, bevor ein Agent startet.
2. Legt die [Sitzungs-ID](#session-id-strategy) des Laufs fest.
3. Wählt die Skill-Referenzen aus, die jede Aufgabe braucht, und hält die Aufgaben fest: in `task-board-{sessionId}.md` im Memory-Verzeichnis oder, in einer Orca-Sitzung, als Orca-Tasks mit Abhängigkeiten. Die ausgewählten Referenzen sind Koordinator-Notizen; der Launcher erzwingt sie nicht.
4. Dispatcht Agenten nach Prioritätsstufe (zuerst Stufe 1, dann Stufe 2 usw.), wobei Aufgaben derselben Stufe parallel laufen. Jeder Agent erhält seine Aufgabenbeschreibung, die API-Verträge, den Kontext und die ausgewählten Referenzen. In Orca ist jeder Agent ein Orca-Worker; sonst ist er ein nativer Subagent, wenn der Vendor übereinstimmt, und andernfalls `oma agent spawn`.
5. Wartet auf die Meldung, dass ein Agent fertig ist. In Orca beendet der Koordinator seinen Zug, und Orca weckt ihn, wenn ein Worker berichtet oder eine Frage stellt. Nur wo der Host keine Meldungen sendet, fragt er `oma agent status` in wachsenden Abständen ab.
6. Prüft jede fertige Aufgabe: ihren Beleg mit den Pflichtprüfungen des Plans, `oma verify agent` für Umfang, Geheimnisse und rollenspezifische Prüfungen sowie die API-Verträge. Danach führt `oma run merge` die Arbeit aus getrennten Worktrees zusammen, wofür Sie vor dem ersten Worktree einmal gefragt werden, und ein QA-Agent prüft das zusammengeführte Ergebnis (OWASP Top 10, Performance, Barrierefreiheit, Codequalität). `WARNING` bedeutet nur MEDIUM-Befunde und gilt als bestanden.
7. Schickt CRITICAL- und HIGH-Befunde an den Zuständigen für den Code zurück. Eine Aufgabe hat insgesamt 3 Versuche, wobei der ursprüngliche Versuch, Wiederholungen und Explorationshypothesen zählen, und eine Änderung hat 2 Review-Runden. Ist die Ursache unbekannt, probiert eine **Explorationsschleife** zwei Ansätze nebeneinander und behält den besseren. An einem Limit wird die Aufgabe als `partial` oder `failed` gemeldet.
8. Sammelt alle `result-{agentId}-{taskId}-{runId}-{sessionId}.md`-Dateien und erstellt einen Abschlussbericht.

`/work` ist persistent: Die Sitzung wird zur Arbeit zurückgeschickt, wenn sie vorzeitig stoppen will, bis der Lauf endet oder Sie „workflow done“ sagen. Was sich ändert, wenn die Sitzung in Orca läuft, steht unter [In Orca](../core-concepts/parallel-execution.md#inside-orca).

### Schritt 3: agent spawn — CLI-Agenten-Verwaltung

Der `agent spawn`-Befehl ist der Low-Level-Mechanismus, den Workflows intern aufrufen. Sie können ihn auch direkt verwenden:

```bash
oma agent spawn backend "Implement user auth API with JWT" 20260324-143000 -w ./api
```

**Alle Flags** (`oma agent spawn --help`):

| Flag | Beschreibung |
|:-----|:-----------|
| `--vendor <vendor>` | CLI-Vendor-Überschreibung (antigravity/claude/codex/cursor/opencode/qwen/grok/pi). Überschreibt die Modellauflösung für diesen Spawn. |
| `-w, --workspace <path>` | Arbeitsverzeichnis für den Agenten. Ohne Angabe oder mit `.` der erste vorhandene übliche Ordner der Rolle, zum Beispiel `apps/web`, sonst das aktuelle Verzeichnis. |
| `--task-id <id>` | Bindet den Spawn an eine Aufgabe im Sitzungsplan; Standard ist die Agenten-ID. |
| `--isolation worktree` | Erstellt einen Git-Worktree für den Spawn; standardmäßig gibt es keine zusätzliche Isolation. |
| `--read-only` | Für Reviewer: Der Agent ändert keine Datei, und seine Antwort wird als Bericht gespeichert. |
| `--resumed-from <run-id>` | Verknüpft einen erneuten Versuch mit dem vorangegangenen Lauf. |
| `--fallback-vendors <vendors>` | Geordnete, durch Kommas getrennte Fallback-Kette von Vendors für diesen Spawn. |

**Vendor-Auflösungsreihenfolge** (der erste Treffer gewinnt):

1. `--vendor`-Flag auf der Kommandozeile
2. `agents:`-Überschreibung in `oma-config.yaml` für diesen Agenten
3. Aktive `model_preset`-Agentenstandards

Details zur Konfiguration finden Sie unter [Modelle pro Agent](./per-agent-models.md).

**Standardordner:** Ohne `-w` startet der Agent im ersten seiner üblichen Ordner, der vorhanden ist, zum Beispiel `apps/web` oder `frontend` für den Frontend-Agenten. Für jeden anderen Ordner gib `-w` an.

**Prompt-Auflösung:** Das `<prompt>`-Argument kann entweder Inline-Text oder ein Dateipfad sein. Wird der Pfad als vorhandene Datei aufgelöst, wird deren Inhalt als Prompt verwendet. Ausführungsrichtlinie, Ergebnisvertrag und das, was nur dieser Vendor braucht, werden automatisch angehängt.

### Schritt 4: /review — QA-Verifikation

```text
/review
```

Der Review-Workflow führt eine vollständige QA-Pipeline durch:

1. **Umfang identifizieren** — Übernimmt den Umfang aus der Anfrage (bestimmte Dateien, ein Feature-Branch, ein PR oder das gesamte Projekt). Ist kein Umfang angegeben, prüft der Workflow die aktuellen uncommitteten Änderungen und Branch-Änderungen und nennt diese Annahme; er fragt nur nach, wenn es nichts gibt, woraus sich ein Umfang ableiten ließe.
2. **Automatisierte Sicherheitsprüfungen** — Führt `npm audit`, `bandit` oder Äquivalent aus.
3. **OWASP Top 10 manuelles Review** — Injection, defekte Auth, sensible Daten, Zugriffskontrolle, Fehlkonfiguration, unsichere Deserialisierung, verwundbare Komponenten, unzureichendes Logging.
4. **Performance-Analyse** — N+1-Abfragen, fehlende Indizes, unbegrenzte Paginierung, Speicherlecks, unnötige Re-Renders, Bundle-Größen.
5. **Barrierefreiheit** — WCAG 2.2 AA: semantisches HTML, ARIA, Tastaturnavigation, Farbkontrast, Fokusverwaltung.
6. **Code-Qualität** — Benennung, Fehlerbehandlung, Testabdeckung, TypeScript Strict Mode, unbenutzte Imports, async/await-Muster.
7. **Bericht** — Befunde kategorisiert als CRITICAL / HIGH / MEDIUM / LOW mit `file:line`, Beschreibung und Behebungscode.

Für große Scopes wird an den QA-Agent-Subagenten delegiert. Mit der `--fix`-Option wird eine Fix-Verify-Schleife gestartet: Domänenagenten zur Behebung von CRITICAL-/HIGH-Problemen starten, erneut prüfen, höchstens 2 Review-Runden.

---

## Sitzungs-ID-Strategie {#session-id-strategy}

Eine Sitzungs-ID benennt einen ganzen Lauf: seine Entscheidungen, Notizen, den Plan, die Agentenläufe und die Berichte. `/work`, `/ultrawork` und `/oma-mode` nehmen die erste, die zutrifft:

1. Die ID, die ein Aufrufer übergeben hat.
2. Die ID des unterbrochenen Laufs, den sie fortsetzen, nach einer Komprimierung oder in einer neuen Sitzung.
3. Die `sid`, die der OMA-Hook für den Workflow dieses Chats meldet, zum Beispiel `2026-12-24_24b1HUqEpKUFGmAb`.
4. Ohne Hook eine neue ID im Format `YYYYMMDD-HHmmss`, zum Beispiel `20260324-143052`.

Hat ein anderes Ziel unter der `sid` oder der neuen ID schon einen Plan oder Notizen, etwa nach einem zweiten `/work` im selben Chat, hängt der Lauf `-2` an, dann `-3`.

Die Sitzungs-ID wird verwendet, um:

- Memory-Dateien zu benennen (`session-work-{sessionId}.md`, `task-board-{sessionId}.md`)
- Agentenprozesse über PID-Dateien im Temp-Verzeichnis des Betriebssystems zu verfolgen (`$TMPDIR` unter macOS, meist `/tmp` unter Linux, `%TEMP%` unter Windows): `subagent-{session-id}-{agent-id}.pid`
- Logdateien im selben Verzeichnis zuzuordnen: `subagent-{session-id}-{agent-id}.log`
- Ergebnisse in `.agents/results/parallel-{timestamp}/` zu gruppieren

Die Sitzungs-ID wird in Schritt 1 von `/work` festgelegt und an alle gestarteten Agenten übergeben. Dies stellt sicher, dass alle Agenten, Logs und PID-Dateien eines einzelnen Laufs auf eine Sitzung zurückverfolgt werden können.

---

## Workspace-Zuweisung pro Domäne

Jeder Agent wird in einem isolierten Workspace-Verzeichnis gestartet, um Dateikonflikte zu verhindern. Die Zuweisung folgt diesen Regeln:

### Standardordner

Ohne `-w` (oder mit `-w .`) verwendet die CLI den ersten dieser Ordner, der vorhanden ist:

- **Frontend:** `apps/web`, `apps/frontend`, `apps/client`, `packages/web`, `packages/frontend`, `frontend`, `web`, `client`
- **Backend:** `apps/api`, `apps/backend`, `apps/server`, `packages/api`, `packages/backend`, `backend`, `api`, `server`
- **Mobile:** `apps/mobile`, `apps/app`, `packages/mobile`, `mobile`, `app`

Ohne Treffer läuft der Agent im aktuellen Verzeichnis (`.`).

### Explizite Überschreibung

Immer verfügbar:

```bash
oma agent spawn frontend "Build landing page" session-id -w ./packages/web-app
```

---

## Contract-First-Regel

API-Verträge sind der Synchronisierungsmechanismus zwischen Agenten. Die Contract-First-Regel bedeutet:

1. **Verträge werden definiert, bevor die Implementierung beginnt.** Der `/plan`-Workflow erzeugt API-Verträge, die in `.agents/results/api-contracts/` gespeichert werden (oder in `docs/plans/contracts/` für dauerhafte Spezifikationen).

2. **Jeder Agent erhält seine relevanten Verträge als Kontext.** Wenn `/work` Agenten in Schritt 2 startet, erhält jeder Agent "Aufgabenbeschreibung, API-Verträge, relevanter Kontext."

3. **Verträge definieren die Schnittstellengrenze.** Ein Vertrag spezifiziert:
   - HTTP-Methode und Pfad
   - Request-Body-Schema (mit Typen)
   - Response-Body-Schema (mit Typen)
   - Authentifizierungsanforderungen
   - Fehlerantwortformate

4. **Vertragsverletzungen werden vor dem Zusammenführen erkannt.** Schritt 4 von `/work` verwendet den konfigurierten Code-Intelligence-Anbieter, um die API-Vertrags-Übereinstimmung zwischen Agenten zu verifizieren.

5. **QA-Review prüft die Vertragseinhaltung.** Das Alignment-Review des QA-Agenten (Phase VERIFY in ultrawork) vergleicht explizit die Implementierung mit dem Plan, einschließlich der API-Verträge.

Ohne Verträge könnte ein Backend-Agent `{ "user_id": 1 }` zurückgeben, während der Frontend-Agent `{ "userId": 1 }` erwartet. Die Contract-First-Regel verhindert diese Art von Integrationsfehlern.

---

## Merge-Gates: 4 Bedingungen

Bevor eine Multi-Agenten-Arbeit als abgeschlossen gilt, müssen vier Bedingungen erfüllt sein:

### 1. Deklarierte Prüfungen erfolgreich

Jedes Akzeptanzkriterium hat eine passende Prüfung, und die im Plan deklarierten Prüfungen bestehen. Ein Build ist nur enthalten, wenn das Projekt-Gate der Aufgabe ihn verlangt; der Ergebnisvertrag zeichnet die tatsächlich ausgeführten Argumente und den Exit-Code auf.

### 2. Tests bestehen

Die Tests, die der Plan als Prüfungen nennt, bestehen: vorhandene, die die Änderung brechen kann, und neue für neues Verhalten. Andere Tests startet `/work` nicht von sich aus. Der QA-Agent prüft die Testabdeckung als Teil seines Code-Qualitäts-Reviews.

### 3. Nur geplante Dateien modifiziert

Agenten dürfen keine Dateien außerhalb ihres zugewiesenen Scopes modifizieren. Der Verifikationsschritt prüft, dass nur aufgabenbezogene Dateien geändert wurden. Dies verhindert unbeabsichtigte Seiteneffekte in gemeinsam genutztem Code.

### 4. QA-Review fehlerfrei

Keine CRITICAL- oder HIGH-Befunde verbleiben aus dem Review des QA-Agenten. MEDIUM- und LOW-Befunde können für zukünftige Sprints dokumentiert werden, aber Blocker müssen behoben werden.

Im ultrawork-Workflow übersetzen sich diese in explizite **Phasen-Gates** (PLAN_GATE, IMPL_GATE, VERIFY_GATE, REFINE_GATE, SHIP_GATE) mit Checklisten-Kriterien, die alle bestanden werden müssen, bevor es weitergeht.

---

## Spawn-Beispiele

### Einzelner Agent-Spawn

```bash
# Spawn backend agent; the vendor comes from the resolution order above
oma agent spawn backend "Implement /api/users CRUD endpoint per API contract" 20260324-143000

# Spawn frontend agent with Claude, explicit workspace
oma agent spawn frontend "Build user dashboard with React" 20260324-143000 --vendor claude -w ./apps/web

# Spawn from a prompt file
oma agent spawn backend ./prompts/auth-api.md 20260324-143000 -w ./api
```

## Zu vermeidende Anti-Patterns

### 1. Den Plan unkritisch abnicken

`/work` kann über `/plan` inline einen Plan erstellen, wenn keine verwendbare Plandatei vorhanden ist. Sie sehen diesen Inline-Plan, bevor ein Agent startet, und der Fan-out im nächsten Schritt folgt ihm. Bei umfangreicher domänenübergreifender Arbeit sollte `/plan` vorher ausgeführt werden, damit ein dauerhafter Tracker unter `docs/plans/work/` verfügbar ist und die Zerlegung vor dem Agenten-Spawn verfeinert werden kann.

### 2. Überlappende Workspaces

Zwei Agenten demselben Workspace-Verzeichnis zuweisen. Dies verursacht Dateikonflikte — die Änderungen eines Agenten überschreiben die des anderen. Immer separate Workspace-Verzeichnisse verwenden.

### 3. Fehlende API-Verträge

Backend- und Frontend-Agenten starten, ohne vorher Verträge zu definieren. Sie werden inkompatible Annahmen über Datenformate, Feldnamen und Fehlerbehandlung machen.

### 4. QA-Befunde ignorieren

QA-Review als optional behandeln. CRITICAL- und HIGH-Befunde stehen für echte Fehler, die in der Produktion auftreten. Der Workflow erzwingt das, indem er so lange wiederholt, bis keine Blocker mehr vorliegen.

### 5. Manuelle Datei-Koordination

Agentenausgaben manuell zusammenführen, statt die Verifikations- und QA-Pipeline die Integration übernehmen zu lassen. Die automatisierte Pipeline erkennt Probleme, die eine manuelle Prüfung übersieht.

### 6. Über-Parallelisierung

Aufgaben der Stufe 2 ausführen, bevor die Aufgaben der Stufe 1 abgeschlossen sind. Prioritätsstufen existieren, weil Aufgaben späterer Stufen oft von den Ausgaben früherer Stufen abhängen. Die Workflows erzwingen die Stufenreihenfolge automatisch.

### 7. Verifikation überspringen

`agent spawn` direkt verwenden, ohne danach den Ergebnisvertrag zu erfassen. Führen Sie die für die Aufgabe festgeschriebenen Prüfungen aus und schließen Sie eine strukturierte Ergebnisdeklaration ab; siehe [Agentenergebnisse und Fortsetzen](./agent-results-and-resume.md). Der Verifikationsschritt erkennt anschließend fehlgeschlagene Prüfungen und Scope-Abweichungen, bevor Ergebnisse wiederverwendet werden.

---

## Domänenübergreifende Integrationsvalidierung

Nachdem alle Agenten ihre individuellen Aufgaben abgeschlossen haben, muss die domänenübergreifende Integration validiert werden:

1. **API-Vertrags-Übereinstimmung** — Der konfigurierte Code-Intelligence-Anbieter verifiziert, dass Backend-Implementierungen den Verträgen entsprechen, die von Frontend und Mobile konsumiert werden.

2. **Typkonsistenz** — TypeScript-Typen, Python-Dataclasses oder Dart-Modelle, die domänenübergreifend geteilt werden, müssen konsistente Feldnamen und -typen verwenden.

3. **Authentifizierungsfluss** — Implementiert das Backend JWT-Auth, muss das Frontend Tokens korrekt in Headern senden, und die Mobile-App muss diese angemessen speichern und erneuern.

4. **Fehlerbehandlung** — Alle Konsumenten einer API müssen die dokumentierten Fehlerantworten behandeln. Gibt das Backend `{ "error": "unauthorized", "code": 401 }` zurück, müssen alle Clients dieses Format verarbeiten.

5. **Datenbank-Schema-Übereinstimmung** — Erstellt der Datenbank-Agent Migrationen, müssen die Backend-ORM-Modelle exakt zum Schema passen.

Das Alignment-Review des QA-Agenten (Phase VERIFY in ultrawork, Schritt 6 in work) führt diese domänenübergreifende Validierung systematisch durch.

---

## Wann es fertig ist

Ein Multi-Agenten-Projekt ist abgeschlossen, wenn:

- Alle Agenten in allen Prioritätsstufen erfolgreich abgeschlossen haben.
- Jede fertige Aufgabe ihre Pflichtprüfungen und `oma verify agent` bestanden hat.
- QA-Review null CRITICAL- und null HIGH-Befunde meldet.
- Domänenübergreifende API-Vertrags-Übereinstimmung bestätigt ist.
- Nach der Arbeit in getrennten Worktrees die Prüfungen des Plans auch auf dem zusammengeführten Stand bestehen.
- Der Abschlussbericht im Memory geschrieben und dem Benutzer präsentiert wurde.

---

## Nächste Schritte

- Ergebnisse prüfen oder fortsetzen: [Ergebnisse und Fortsetzen](./agent-results-and-resume.md)
- Etwas ist fehlgeschlagen: [Fehlerbehebung](./troubleshooting.md)
- Vendors und Modelle pro Agent festlegen: [Modelle pro Agent](./per-agent-models.md)
- Begriffe wie [Plan](../getting-started/glossary.md#plan) und [persistenter Workflow](../getting-started/glossary.md#persistent-workflow): [Glossar](../getting-started/glossary.md)
