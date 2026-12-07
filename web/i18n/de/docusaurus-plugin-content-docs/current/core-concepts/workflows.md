---
title: Workflows
description: Vollständige Referenz aller 21 oh-my-agent-Workflows mit Slash-Befehlen, persistenten und nicht-persistenten Modi, Trigger-Keywords in 11 Sprachen, Phasen und Schritten, gelesenen und geschriebenen Dateien, Auto-Erkennung über triggers.json und keyword-detector.ts, Filterung informationeller Muster und Zustandsverwaltung.
---

# Workflows

Workflows sind strukturierte mehrstufige Prozesse, die durch Slash-Befehle gestartet werden; die fünf persistenten Modi starten auch dann, wenn eine normale Anfrage sie beim Namen nennt. Sie definieren, wie Agenten bei Aufgaben zusammenarbeiten — von einphasigen Hilfsprogrammen bis hin zu komplexen 5-Phasen-Qualitäts-Gates.

Es gibt 21 Workflows, davon sind 5 [persistent](../getting-started/glossary.md#persistent-workflow) (sie halten den Zustand und können nicht versehentlich unterbrochen werden).

## Workflows im Überblick {#workflows-at-a-glance}

| Workflow | Einsatzzweck | Persistent |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Autonomer Modus: Ziel nennen; der Modus wählt die Route, führt sie aus und macht weiter, bis das Ziel erreicht ist | Ja |
| [`/work`](#work) | Ein domänenübergreifender Build in einem Durchlauf: PM-Plan, parallele Implementierung, QA des Gesamtergebnisses, Fix-Schleife | Ja |
| [`/ultrawork`](#ultrawork) | Der Qualitäts-Workflow mit 5 Phasen und 12 isolierten Review-Schritten | Ja |
| [`/ralph`](#ralph) | Veralteter Alias von `/oma-mode` | Ja |
| [`/orchestrate`](#orchestrate) | Einen bestehenden Plan ausführen: parallele Aufgabenverteilung mit Verifikation pro Aufgabe | Ja |
| [`/plan`](#plan) | PM-Aufgabenzerlegung mit Abhängigkeiten und API-Verträgen | Nein |
| [`/brainstorm`](#brainstorm) | Design-first-Ideenfindung vor der Planung | Nein |
| [`/architecture`](#architecture) | Architekturentscheidungen, Reviews und ADRs | Nein |
| [`/deepinit`](#deepinit) | AGENTS.md, ARCHITECTURE.md und `docs/` für eine bestehende Codebasis erzeugen | Nein |
| [`/review`](#review) | QA-Review: Sicherheit, Performance, Barrierefreiheit, Code-Qualität | Nein |
| [`/security`](#security) | Sicherheitsscans von Quellcode, Agenten-Skills und MCP-Komponenten; Validierung von Befunden; CI-Gates | Nein |
| [`/debug`](#debug) | Bug-Diagnose und -Behebung mit Regressionstest | Nein |
| [`/design`](#design) | Designbefunde, DESIGN.md, eine Redesign-Richtung oder Design-Tokens | Nein |
| [`/scm`](#scm) | Git-Operationen und Conventional Commits | Nein |
| [`/convert`](#convert) | Dokumente und Medien zwischen Formaten konvertieren | Nein |
| [`/docs`](#docs) | Erkennung und Synchronisierung von Dokumentations-Drift | Nein |
| [`/recap`](#recap) | Tages- oder Zeitraum-Zusammenfassung der Arbeit über KI-Tools hinweg | Nein |
| [`/stack-set`](#stack-set) | Stack-spezifische Referenzen für einen Domänen-Skill | Nein |
| [`/video`](#video) | MP4-Erzeugung über den Skill `oma-video` | Nein |
| [`/schedule`](#schedule) | Wiederkehrende, zeitbasierte Agentenjobs | Nein |
| [`/explain`](#explain) | Ein interaktiver HTML-Erklärer für eine Codeänderung oder ein Thema | Nein |

---

## Skill oder Workflow auswählen {#choosing-a-skill-or-workflow}

Wählen Sie nach dem Koordinations- und Prüfbedarf der Aufgabe. Folgen Sie einem bereits gewählten Workflow; führen Sie einen aktiven Workflow weiter, sofern Sie ihn nicht ausdrücklich abbrechen oder wechseln. Für eine neue Aufgabe ohne ausgewählten Workflow gilt diese Orientierung:

| Bedarf der Aufgabe | Auswahl | Beispiel |
|---|---|---|
| Eine Domäne ohne Koordination zwischen Agenten | [Einzelner Skill](/docs/guide/single-skill) | Einen API-Endpunkt ergänzen und seine Validierung testen |
| Ein Ziel, das ohne Workflow-Auswahl bis zum Abschluss verfolgt werden soll | `/oma-mode` | Login zu dieser App hinzufügen und weitermachen, bis die Prüfungen bestehen |
| Mehrere Domänen, in einem Durchlauf geplant, implementiert und geprüft | `/work` | Eine API-Änderung mit den Web- und Mobile-Clients koordinieren |
| Ausdrücklich angeforderter umfassender Qualitätsprozess | `/ultrawork` | Alle Reviews für Planung, Implementierung, Verifikation, Verbesserung und Auslieferungsbereitschaft durchführen |
| Ein Plan, der unverändert ausgeführt werden soll, wobei jede Aufgabe einzeln verifiziert wird | `/orchestrate` | Die Aufgaben aus `/plan` parallel ausführen und für jede einen Status erhalten: abgeschlossen, teilweise erledigt oder fehlgeschlagen |

`/work` und `/orchestrate` führen beide unabhängige Aufgaben parallel aus. Sie unterscheiden sich darin, woher der Plan stammt und wie das Ergebnis geprüft wird. Bei `/work` schreibt der PM einen neuen Plan und stellt ihn vor; nach der Implementierung prüft QA das Gesamtergebnis, und CRITICAL- und HIGH-Befunde gehen in eine Fix-Schleife. `/orchestrate` lädt einen verwendbaren Plan oder erstellt ihn über `/plan`, wenn keiner vorhanden ist; Sie müssen `/plan` also nicht vorher ausführen. Der Workflow friert diesen Plan bei der ersten Aufgabenverteilung ein und verifiziert jede Aufgabe einzeln; eine Aufgabe, deren Versuche aufgebraucht sind, wird als teilweise erledigt oder fehlgeschlagen gemeldet. Beginnen Sie im Zweifel mit `/oma-mode`: Der Modus wählt für Sie unter diesen Routen aus. Wählen Sie `/work`, wenn Sie den PM-geführten Ablauf mit einem QA-Durchlauf über das Gesamtergebnis wünschen, und direkt `/orchestrate`, wenn der Plan feststeht.

Akzeptanzkriterien und Tests gehören auch zu Aufgaben mit einem einzelnen Skill. `/oma-mode` zeichnet sie als Abschlusskriterien auf und lässt nach jeder Iteration einen unabhängigen Judge jedes Kriterium erneut prüfen. Der Modus kann mit unvollständiger oder blockierter Arbeit stoppen, wenn seine Grenzen greifen.

Diese Tabelle ist eine Auswahlhilfe, kein automatischer Workflow-Router. Der Host-Agent kann eine geeignete Vorgehensweise empfehlen; das Empfehlen oder Erklären eines Workflows startet ihn nicht. Ein Slash-Befehl wählt ihn ausdrücklich aus. Ist der Hook zur Keyword-Erkennung aktiviert, können passende konfigurierte Keywords oder Muster ebenfalls einen Workflow aktivieren, sofern die Filter für Informationsfragen dies zulassen. Der Detektor klassifiziert nicht die Anzahl der Domänen, prüft nicht die Ausführbarkeit eines Plans und wendet diese Tabelle nicht als Prioritätsalgorithmus an.

Die Planprüfung nutzt die bereits erteilte Autorisierung für die Aufgabe. Agenten fragen nur nach einer wesentlichen fehlenden Entscheidung oder einer Aktion außerhalb dieses Umfangs. Eine Prüfung der Auslieferungsbereitschaft autorisiert für sich genommen weder Veröffentlichung noch Deployment.

---

## Persistente Workflows {#persistent-workflows}

Persistente Workflows laufen weiter, bis alle Aufgaben erledigt sind. Sie halten den Zustand in `.agents/state/` und injizieren bei jeder Benutzernachricht den Kontext `[OMA PERSISTENT MODE: ...]` erneut, bis sie explizit deaktiviert werden.

Der persistente Modus startet nur bei einem **expliziten Aufruf**: dem Slash Command des Workflows (`/ultrawork` oder eine Form mit Namespace wie `/oma:ultrawork`) oder dem eigenen Namen des Workflows im Klartext (die Liste `explicit` in `triggers.json`: `"oma-mode"`, `"orchestrate"` und seine aufgeführten Übersetzungen, `"ultrawork"`/`"ulw"`, `"work mode"`/`"work workflow"`, `"ralph"`/`"랄프"`). Der Keyword-Hook öffnet keinen Workflow aus einem anderen Satz heraus.

### /oma-mode

**Beschreibung:** Autonomer Modus. Sie nennen ein Ziel; der Modus wählt die Route, führt sie aus, ohne zu fragen, welcher Workflow verwendet werden soll, und macht weiter, bis ein unabhängiger Judge jedes Abschlusskriterium besteht oder ein Limit erreicht ist.

**Persistent:** Ja. Zustandsdatei: `.agents/state/oma-mode-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "oma-mode" |

**Schritte:**
1. **Schritt 1 — Ziel lesen:** Das Ergebnis, jede ausdrückliche Festlegung oder Grenze sowie die Abschlussbedingung bestimmen, formuliert als Abschlusskriterien, die jeweils eine vom Judge ausführbare Verifikation enthalten (die von Ihnen genannte Prüfung, andernfalls Prüfungen, die aus dem von Ihnen beschriebenen Verhalten abgeleitet werden). Die Kriterien werden festgelegt, bevor die erste Route läuft.
2. **Schritt 2 — Route wählen:** Die erste passende Zeile gewinnt: ein genannter Workflow oder Skill; eine Nur-Lese-Antwort auf eine Frage; `/debug` bei fehlerhaftem Verhalten; `/review` für ein Review; `/plan`, wenn nur ein Plan gewünscht ist; ein anderer Workflow, der für das Ergebnis zuständig ist; `/ultrawork` nur auf ausdrücklichen Wunsch; **Open-ended** (`open-ended-protocol.md`) für große, stark unsichere oder bereichsübergreifende Änderungen, deren Unbekannte einen verlässlichen Plan vorab verhindern (riskanteste Unbekannte zuerst, Verifikations-Harness zuerst, atomare, eigenständig abnehmbare Einheiten); ein einzelner Verantwortlicher für eine Änderung, die ein einzelner Agent abschließen kann: der Spezialisten-Subagent für den zuständigen Skill, oder diese Sitzung, wenn es keine solche Rolle gibt; `/orchestrate` für eine Änderung, deren Teile verschiedene Spezialisten unabhängig voneinander bauen können oder die für den Kontext eines einzelnen Agenten zu groß ist. Ist `oma-orchestration` nicht installiert, geht die Änderung an `/work`, und an den zuständigen Skill, wenn auch `/work` nicht verfügbar ist.
3. **Schritt 3 — Benennen und aufzeichnen:** Eine `Route:`-Zeile ausgeben und die Auswahl als Routing-Entscheidung aufzeichnen. Der Modus wartet nicht auf eine Bestätigung.
4. **Schritt 4 — Ausführen:** Dem gewählten Workflow, der Open-ended-Sequenz oder dem Skill unverändert folgen. Mit einer neuen `Route:`-Zeile neu routen, wenn sich herausstellt, dass die Arbeit zu einer anderen Zeile gehört. Jeder Schritt oder jede Einheit der Route wird mit seinem Namen in die Aufgabenliste kopiert und als erledigt oder, mit Begründung, als übersprungen markiert.
5. **Schritt 5 — Bewerten und fortsetzen:** Ein separat gestarteter Judge mit frischem Kontext führt die Verifikation jedes Kriteriums aus und vermerkt PASS, FAIL, REGRESSED oder BLOCKED. Bestehen alle mit PASS, endet der Lauf; ein Kriterium mit FAIL oder REGRESSED startet die nächste Iteration ausschließlich für die verbleibende Arbeit. Der Lauf stoppt nach 5 Iterationen oder wenn eine Route ihr eigenes Versuchsbudget, ihre Kostenobergrenze oder ihre Frist erreicht; der Modus startet nie eine weitere Route, um diese Grenze zu umgehen. Nach jeder Bewertung prüft `oma verify judge` die Artefakte: Der Bericht muss an einen abgeschlossenen `qa-reviewer`-Run-Beleg gebunden sein, dessen Nachweise noch zum Workspace passen, oder der Inline-Fallback muss verzeichnet sein. Eine Iteration, die diese Prüfung nicht besteht, gilt als nicht bewertet.
6. **Schritt 6 — Berichten:** Genommene Routen, Änderungen, der Endstatus jedes Kriteriums samt den Belegen des Judge sowie das, was offen bleibt, geprüft anhand von `anti-ai-prose.md` für direkte, füllwortfreie Prosa. Danach beendet der Modus den persistenten Modus, damit die Sitzung enden kann. Der Bericht übernimmt jede Warnung eines abschließenden `oma verify judge`-Laufs, auch die für einen Judge, der Anbieter und Modell mit dem Implementierer teilt.

**Einsatzbereich:** Wenn Sie ein Ziel übergeben möchten, statt einen Workflow auszuwählen. Auf Hosts mit einer nativen `/goal`-Schleife (wie Claude Code und Codex CLI) können Sie äußere Wiederholungen mit `/goal` steuern, indem Sie als Stoppbedingung festlegen, dass der Judge-Bericht von `/oma-mode` jedes Kriterium besteht. Veröffentlichung, Deployment, destruktive Aktionen, Ausgaben über ein genanntes Budget hinaus und Builds erfordern weiterhin Ihre Autorisierung.

---

### /work

**Beschreibung:** Der Team-Workflow für domänenübergreifende Arbeit. PM plant zuerst, dann führen Agenten die Aufgaben im autorisierten Umfang aus, gefolgt von QA-Review und Problembehebung.

**Persistent:** Ja. Zustandsdatei: `.agents/state/work-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "work mode", "work workflow" |

Das bloße Wort "work" ist kein Trigger — es ist gewöhnliches Vokabular ("Does this work on Windows?"). Auch "step by step" und seine Übersetzungen starten diesen Workflow nicht.

**Schritte:**
1. **Schritt 0 — Vorbereitung:** Skills, Context-Loading, Memory-Protokoll lesen. Sitzungsstart aufzeichnen.
2. **Schritt 1 — Anforderungen analysieren:** Beteiligte Domänen identifizieren. Bei einzelner Domäne direkte Agentenverwendung vorschlagen.
3. **Schritt 2 — PM-Agent-Planung:** PM zerlegt Anforderungen, definiert API-Verträge, erstellt priorisierte Aufgabenaufschlüsselung, speichert in `.agents/results/plan-{sessionId}.json`.
4. **Schritt 3 — Plan prüfen:** Den Plan vorstellen und im Rahmen der bestehenden Autorisierung fortfahren. Nur wesentliche fehlende Entscheidungen oder eine neue Autorisierung erfragen.
5. **Schritt 4 — Agenten starten:** Start nach Prioritätsstufe, parallel innerhalb derselben Stufe, separate Workspaces.
6. **Schritt 5 — Überwachen:** Fortschrittsdateien abfragen, API-Vertrags-Übereinstimmung zwischen Agenten verifizieren.
7. **Schritt 6 — QA-Review:** QA-Agenten für Sicherheit (OWASP), Performance, Barrierefreiheit, Code-Qualität starten.
8. **Schritt 6.1 — Messungen** (bedingt): Eine Baseline aufzeichnen, wenn ein definierter Vergleich erforderlich ist.
9. **Schritt 7 — Iterieren:** Bei CRITICAL-/HIGH-Problemen zuständige Agenten erneut starten. Besteht dasselbe Problem nach 2 Versuchen weiter, Explorationsschleife aktivieren.

**Einsatzbereich:** Features über mehrere Domänen hinweg, wenn Sie den PM-geführten Ablauf wünschen: Der Workflow plant, baut parallel und prüft das Gesamtergebnis in einem Durchlauf.

---

### /ultrawork

**Beschreibung:** Der qualitätsfokussierte Workflow. Er umfasst 5 Phasen, insgesamt 17 Schritte und 12 isolierte Review-Schritte. Jede Phase hat ein Gate, das vor dem Fortfahren bestanden werden muss.

**Persistent:** Ja. Zustandsdatei: `.agents/state/ultrawork-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "ultrawork", "ulw" |

**Phasen und Schritte:**

| Phase | Schritte | Agent | Review-Perspektive |
|-------|-------|-------|-------------------|
| **PLAN** | 1-4 | PM-Agent (Autor, Schritt 1) + CCR-Reviewer (Schritte 2-4) | Vollständigkeit, Meta-Review, Überarbeitung/Einfachheit |
| **IMPL** | 5 | Dev-Agenten (gestartet) | Implementierung |
| **VERIFY** | 6-8 | CCR-Reviewer | Übereinstimmung, Sicherheit (OWASP), Regressionsprävention |
| **REFINE** | 9-13 | Refactor-Agent (Schritte 9, 11, 13) + CCR-Reviewer (Schritte 10, 12) | Dateiaufteilung, Wiederverwendbarkeit, Kaskadenauswirkung, Konsistenz, toter Code |
| **SHIP** | 14-17 | CCR-Reviewer | Code-Qualität (Lint/Abdeckung), UX-Flow, Verwandte Probleme, Deployment-Bereitschaft |

Jeder Review-Schritt läuft als eigener Reviewer-Subagent mit frischem Kontext ([Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). Der PM-Agent prüft seinen eigenen Plan nicht inline.

**Gate-Definitionen:**
- **PLAN_GATE:** Plan dokumentiert, Annahmen aufgelistet, Alternativen berücksichtigt, Überarbeitungs-Review durchgeführt, Umfang autorisiert.
- **IMPL_GATE:** Anwendbare Prüfungen ohne Dateiausgabe und Tests bestehen, nur geplante Dateien modifiziert, Baseline-Belege für tatsächliche Experimente aufgezeichnet. Build-Prüfungen werden nur auf ausdrücklichen Wunsch ausgeführt.
- **VERIFY_GATE:** Implementierung entspricht Anforderungen, null CRITICAL, null HIGH, keine Regressionen, anwendbare Messziele des Projekts erreicht.
- **REFINE_GATE:** Wartbarkeitsregeln des Projekts eingehalten, Integrationsmöglichkeiten erfasst, Seiteneffekte verifiziert, Code bereinigt, keine ungelöste Regression.
- **SHIP_GATE:** Qualitätsprüfungen bestehen, UX verifiziert, verwandte Probleme gelöst, Deployment-Checkliste komplett, anwendbare Messziele des Projekts mit aktuellen Belegen erreicht. Bestehende Autorisierung nutzen; Veröffentlichung oder Deployment erfordert eine Autorisierung für diese Aktion.

**Verhalten bei Gate-Fehlschlag:**
- Erster Fehlschlag: zum relevanten Schritt zurückkehren, beheben und erneut versuchen.
- Zweiter Fehlschlag beim selben Problem: Ursache neu bewerten; wenn Alternativen im verbleibenden Budget einen Test verdienen, isolierte Experimente mit dem geforderten Verhalten und den definierten Metriken abgleichen.
- Grenzen: Ein PLAN-Fehlschlag führt nur vor der ersten Aufgabenverteilung zu Schritt 1 zurück (danach ist der Plan unveränderlich). VERIFY- und REFINE-Wiederholungen enden, wenn die Zahl der Gate-Fehlschläge das konfigurierte Maximum erreicht (Standard: 5 VERIFY- + REFINE-Zyklen) oder die Kostenobergrenze der Sitzung überschritten wird.

```mermaid
flowchart TD
  S1["Step 1: PM Agent writes the plan JSON"] --> PR["Steps 2-4: 3 CCR reviewers, completeness, meta-review, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S5["Step 5: implementation agents in parallel"]
  S5 --> IG{"IMPL_GATE"}
  IG -->|"fail: re-spawn failed agents"| S5
  IG -->|pass| VR["Steps 6-8: 3 CCR reviewers, alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|fail| VL{"cycle limit or cost cap reached?"}
  VL -->|"no: root-cause fix"| S5
  VG -->|pass| RF["Steps 9-13: 2 CCR reviews, then refactor actions"]
  RF --> RG{"REFINE_GATE"}
  RG -->|fail| RL{"cycle limit or cost cap reached?"}
  RL -->|"no: re-spawn Refactor Agent"| RF
  RG -->|"pass, or recorded skip"| SR["Steps 14-17: 4 CCR reviewers, quality, UX, related issues, deployment"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: re-run affected steps"| SR
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  VL -->|yes| STOP(["Stop: save step results, report unresolved items"])
  RL -->|yes| STOP
```

**Bedingte Erweiterungen:** Vergleiche anhand definierter Metriken, Entscheidungen und Belege zu Experimenten, budgetierte Hypothesenexploration sowie Erkenntnisse, die auf wiederverwendbaren Ursachen beruhen.

**REFINE-Überspringbedingung:** Einfache Aufgaben unter 50 Zeilen.

**Einsatzbereich:** Ein umfassender Review-Prozess, bevor entschieden wird, ob das Ergebnis auslieferungsbereit ist. Der Workflow hält Prüfungen und Befunde fest; er entscheidet nicht selbst über Produktionsreife.

---

### /ralph

**Beschreibung:** Veralteter Alias von [`/oma-mode`](#oma-mode). Er umhüllt `/ultrawork` nicht mehr. Die Abschlusskriterien, der unabhängige [Judge](../getting-started/glossary.md#judge) und das Limit von 5 Iterationen, die früher hier lagen, sind nun Teil von `/oma-mode`.

**Persistent:** Ja. Zustandsdatei: `.agents/state/ralph-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "ralph", "랄프" |

**Was er tut:** Führt `/oma-mode` mit zwei fest eingestellten Optionen aus: Abschlusskriterien werden immer festgelegt, bevor die erste Route läuft, und jede Iteration, die das Projekt geändert hat, wird vom Judge geprüft — einschließlich einer einzelnen angegebenen Änderung.

**Einsatzbereich:** Verwenden Sie stattdessen `/oma-mode`. Der Befehl `oma ralph verify` und das ultrawork-Artefakt-Gate, das er ausführte, wurden mit dieser Änderung entfernt.

---

### /orchestrate

**Beschreibung:** Automatisierte parallele Agentenausführung über die CLI. Startet Subagenten über die CLI, koordiniert mit dauerhaftem Laufzeitstatus und Ausführungsbelegen (Receipts), überwacht den Fortschritt und führt Verifikationsschleifen aus.

**Persistent:** Ja. Zustandsdatei: `.agents/state/orchestrate-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "orchestrate", "オーケストレート", "orquestar", "orchestrer", "orchestrieren", "orquestrar", "оркестровать", "orkestreren", "orkiestrować" |

Sätze wie "do everything", "전부 해줘" oder "build me an app" starten diesen Workflow nicht.

**Schritte:**
1. **Schritt 0 — Vorbereitung:** Koordinations-Skill, Context-Loading-Leitfaden und Memory-Protokoll lesen. Vendor erkennen.
2. **Schritt 1 — Plan laden/erstellen:** `.agents/results/plan-{sessionId}.json`, danach den neuesten `plan-*.json` prüfen. Fehlt ein Plan oder ist er nicht ausführungsbereit (Aufgabe ohne Agent, Prioritätsstufe, Abhängigkeiten oder Akzeptanzkriterien), `/plan` inline mit derselben Sitzungs-ID aufrufen. Den Plan vorstellen und die bestehende Autorisierung nutzen; vor der Delegation nur wesentliche fehlende Entscheidungen oder eine neue Autorisierung erfragen.
3. **Schritt 2 — Sitzung initialisieren:** `oma-config.yaml` laden, CLI-Zuordnung anzeigen und die Sitzungs-ID aus der Planerstellung wiederverwenden oder eine neue erzeugen (`session-YYYYMMDD-HHMMSS`). Für jede Aufgabe die benötigten Skill-Referenzen auswählen, indem die Aufgabe mit den Intent-Signaturen der installierten Skills abgeglichen wird; ein eindeutig passender Skill genügt. `orchestrator-session-{sessionId}.md` sowie `task-board-{sessionId}.md` im konfigurierten Memory-Speicher anlegen und dort die gewählten Referenzen jeder Aufgabe samt Auswahlbegründung festhalten. Dies sind Koordinationsnotizen; der Launcher erzwingt sie nicht.
4. **Schritt 3 — Agenten starten:** Für jede Prioritätsstufe (die niedrigste zuerst: Stufe 1, dann Stufe 2 usw.) Agenten mit der passenden Vendor-Methode starten (native Subagenten bei passendem Runtime-/Vendor-Paar, `oma agent spawn` für externe oder Cross-Vendor-Arbeit). Jeder Agent erhält seine Aufgabe, die API-Verträge und seine gewählten Referenzen samt ihren Ladebedingungen. MAX_PARALLEL (Standard 3) nie überschreiten.
5. **Schritt 4 — Überwachen:** Prozesszustand mit `oma agent status` prüfen. Abschlussbenachrichtigungen des Hosts bevorzugen; andernfalls geänderte run-bezogene Dateien `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` mit begrenztem Backoff abfragen, die strukturierten Ausführungsbelege (Receipts) lesen und das Task Board aktualisieren. Abschlüsse, Fehler und Abstürze beobachten.
6. **Schritt 5 — Verifizieren:** Für jeden abgeschlossenen Agenten eine mechanische Selbstprüfung ausführen (Lint, Typecheck, Tests, Diff-Umfang; bis zu 3 Zyklen), danach `verify.sh {agent-type} {workspace}` (backend, frontend, mobile, qa, debug und pm; andere Agententypen vermerken `SKIP`) und anschließend ein QA-Cross-Review. Schlägt die Verifikation fehl, mit Fehlerkontext erneut starten. Wiederholte Fehlschläge können alternative Hypothesen rechtfertigen, doch der ursprüngliche Versuch, jede Wiederholung und jede Hypothese verbrauchen dasselbe Gesamtbudget für die Wiederherstellung (`max_attempts`, Standard 3 einschließlich des ursprünglichen Versuchs). Ungeklärte Belege sichern, wenn das Budget keine Vergleichsrunde abdeckt.
7. **Schritt 6 — Zusammentragen:** Run-bezogene Ergebnisdateien und strukturierte Ergebnisdeklarationen (Claims) lesen und die Zusammenfassung erstellen.
8. **Schritt 7 — Abschlussbericht:** Sitzungszusammenfassung präsentieren. Wenn Experimente durchgeführt wurden, Belege und Entscheidungen zusammenfassen; Lessons nur festhalten, wenn eine wiederverwendbare Ursache feststeht.

```mermaid
flowchart TD
  S1{"Step 1: usable plan JSON?"} -->|no| MK["Create the plan inline with /plan, same session ID"]
  S1 -->|yes| S2
  MK --> S2["Step 2: session ID, task references, task board"]
  S2 --> S3["Step 3: dispatch by priority tier, tier 1 first; native subagent or oma agent spawn --task-id"]
  S3 --> S4["Step 4: monitor with oma agent status and progress files"]
  S4 --> SC["Step 5: mechanical self-check, up to 3 cycles"]
  SC --> VS{"verify.sh, or SKIP for unsupported agent types"}
  VS -->|"PASS or SKIP"| QA{"QA cross-review"}
  QA -->|"FAIL: findings back to the agent"| SC
  QA -->|PASS| S6["Step 6: collect claims; emit and verify the QA verdict"]
  S6 --> S7(["Step 7: final report"])
  VS -->|FAIL| CL{"classify the failure"}
  CL -->|"workflow evidence"| EV(["one metadata-only repair, then partial handoff if it still fails"])
  CL -->|product| BG{"attempts left in max_attempts?"}
  BG -->|"yes: retry with error context or a 2-3 hypothesis round"| S3
  BG -->|no| STOP(["preserve partial evidence; report partial or failed"])
  QA -.->|"review limit reached"| STOP
```

**Gelesene Dateien:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, run-bezogene Fortschritts-/Ergebnisdateien und strukturierte Ausführungsbelege (Run-Receipts).
**Geschriebene Dateien:** Run-bezogener Sitzungs- und Task-Board-Status im konfigurierten Memory-Speicher, strukturierte Ausführungsbelege (Receipts) und Ergebnisdeklarationen (Claims) sowie der Abschlussbericht.

**Einsatzbereich:** Einen bereits feststehenden Plan ausführen, meist direkt nach `/plan`, wenn jede Aufgabe einzeln verifiziert werden und einen eigenen Status erhalten soll. Der Workflow endet ohne QA-Durchlauf über das Gesamtergebnis; führen Sie danach `/review` aus, wenn Sie einen benötigen.

---

## Nicht-persistente Workflows

### /plan

**Beschreibung:** PM-gesteuerte Aufgabenzerlegung. Analysiert Anforderungen, wählt den Tech-Stack, zerlegt in priorisierte Aufgaben mit Abhängigkeiten und definiert API-Verträge.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/plan`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Anforderungen erfassen -> technische Machbarkeit analysieren (MCP-Code-Analyse) -> Komplexität einstufen (Simple/Medium/Complex) -> API-Verträge definieren (bei Cross-Boundary-Arbeit) -> in Aufgaben zerlegen -> mit dem Benutzer prüfen -> Plan-Artefakte speichern (maschinenlesbares JSON und für Medium/Complex ein menschenlesbares Markdown-Task-Board).

**Ausgabe:** `.agents/results/plan-{sessionId}.json`, Memory-Eintrag und bei Medium/Complex `docs/plans/work/{NNN}-{name}.md` mit Aufgabentabelle, Entscheidungsprotokoll und Fortschrittsnotizen. Der Lebenszyklus wird über das Feld `Status` im Markdown-Kopf (`Active` -> `Completed`) verfolgt; Pläne wechseln nicht zwischen Verzeichnissen. Über `/brainstorm` gewählte Ansätze werden in `docs/decisions/{NNN}-{name}.md` gespeichert.

**Ausführung:** Inline (kein Subagenten-Spawning). Wird von `/orchestrate` oder `/work` verwendet; beide aktualisieren Aufgaben- und Statusfelder während der Ausführung.

---

### /brainstorm

**Beschreibung:** Design-first-Ideenfindung. Erkundet die Absicht, klärt Einschränkungen, schlägt Ansätze vor und erstellt ein genehmigtes Designdokument vor der Planung.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/brainstorm`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Projektkontext erkunden (MCP-Analyse) -> Klärende Fragen stellen (eine nach der anderen) -> 2-3 Ansätze mit Abwägungen vorschlagen -> Design abschnittweise präsentieren (mit Benutzergenehmigung bei jedem Schritt) -> Blinde Review-Runde -> Gewählten Ansatz unter `docs/decisions/{NNN}-{name}.md` speichern und `docs/decisions/index.md` aktualisieren -> Überleitung: `/plan` vorschlagen.

**Regeln:** Keine Implementierung oder Planung vor der Design-Genehmigung. Keine Code-Ausgabe. YAGNI.

---

### /architecture

**Beschreibung:** Software-Architektur-Workflow — Architekturprobleme diagnostizieren, die richtige Analysemethode auswählen (diagnostisches Routing / design-twice / ATAM / CBAM / ADR), Optionen vergleichen, Stakeholder-Input synthetisieren und eine Empfehlung, Review oder ADR erstellen.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/architecture`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Entscheidung rahmen (neue Architektur / Review / Tradeoff-Analyse / Investitionspriorisierung / ADR-Erstellung) -> Methodologie per diagnostischem Routing auswählen -> Aktuelle Architektur mittels Serena REPL (`s.lsp.get_symbols_overview`, `s.lsp.find_symbol`, `s.lsp.find_referencing_symbols`) analysieren -> Stakeholder-Input synthetisieren (nur wenn die Entscheidung übergreifend genug ist, um den Aufwand zu rechtfertigen) -> Empfehlung mit expliziten Annahmen, Tradeoffs, Risiken, Validierungsschritten erstellen -> An `/plan` übergeben, wenn eine Implementierung erforderlich ist.

**Regeln:** Schreiben Sie in diesem Workflow KEINE Implementierungscode oder Task-Pläne. Nach der Architekturentscheidung an `/plan` übergeben. MCP-Tools durchgängig verwenden; nicht durch rohe Dateilesungen oder grep ersetzen.

**Verwendung:** Systemarchitektur-Entscheidungen, Modul-/Service-/Ownership-Grenzen, Refactor-Priorisierung, ADR-Erstellung, Untersuchung von Architekturschmerzen (Change-Amplification, versteckte Abhängigkeiten, umständliche APIs).

---

### /deepinit

**Beschreibung:** Vollständige Projektinitialisierung. Analysiert eine vorhandene Codebasis, generiert AGENTS.md, ARCHITECTURE.md und eine strukturierte `docs/`-Wissensbasis.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/deepinit`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Vorbereitung -> Codebasis analysieren (Projekttyp, Architektur, implizite Regeln, Domänen, Grenzen) -> ARCHITECTURE.md generieren (Domänenkarte, unter 200 Zeilen) -> `docs/`-Wissensbasis generieren (decisions/, plans/, generated/, product-specs/, references/, Domänendokumente) -> Root-AGENTS.md generieren (~100 Zeilen, Inhaltsverzeichnis) -> Boundary-AGENTS.md-Dateien generieren (Monorepo-Pakete, unter 50 Zeilen pro Datei) -> Vorhandenes Harness aktualisieren (bei erneuter Ausführung) -> Validieren (keine toten Links, Zeilenlimits).

**Ausgabe:** AGENTS.md, ARCHITECTURE.md, docs/decisions/, docs/plans/, docs/PLANS.md, docs/QUALITY-SCORE.md, docs/CODE-REVIEW.md und domänenspezifische Dokumentation, je nach Befund.

---

### /review

**Beschreibung:** Vollständige QA-Review-Pipeline. Sicherheitsaudit (OWASP Top 10), Performance-Analyse, Barrierefreiheitsprüfung (WCAG 2.2 AA) und Code-Qualitäts-Review.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/review`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Review-Umfang identifizieren -> Automatisierte Sicherheitsprüfungen (`npm audit`, `bandit` oder das Stack-Äquivalent) -> Manuelle Sicherheitsprüfung (OWASP Top 10) -> Performance-Analyse -> Barrierefreiheits-Review (WCAG 2.2 AA) -> Code-Qualitäts-Review -> QA-Bericht generieren.

**Umfang:** Der Umfang ergibt sich aus der Anfrage: bestimmte Dateien, ein Feature-Branch, ein PR oder das gesamte Projekt. Ein PR oder Branch wird gegen seinen Base-Branch verglichen. Ohne angegebenen Umfang prüft der Workflow die aktuellen uncommitteten und Branch-Änderungen und benennt diese Annahme; nachgefragt wird nur, wenn sich kein Umfang ableiten lässt.

**Optionale Fix-Verify-Schleife** (mit `--fix`): Nach dem QA-Bericht Domänenagenten zur Behebung von CRITICAL-/HIGH-Problemen starten, QA erneut durchführen, bis zu 3-mal wiederholen.

**Delegation:** Bei großem Umfang werden die Schritte 2-7 an einen gestarteten QA-Agenten-Subagenten delegiert.

---

### /security

**Beschreibung:** Führt den Skill `oma-security` für Quellcode, Agenten-Skills oder MCP-Komponenten aus. Der Workflow wählt die passende Engine, dokumentiert Abdeckung und Belege, validiert Befunde und wendet ein konfiguriertes CI-Gate an. Ein Penetrationstest eines abgegrenzten Web-Testdeployments läuft nur auf ausdrückliche ARTEX-Anforderung gegen eine von Ihnen bereitgestellte, geprüfte ARTEX-Plattform.

**Einstiegspunkt:** `/security`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus. Innerhalb des Workflows werden Deepsec und die Cisco-Scanner nach Ziel und Auftrag ausgewählt. Ein Repository-Scan wählt nur Quellcode; Skill-, MCP- und Laufzeit-Scans werden nicht stillschweigend ergänzt.

**Ziele und Engines:**

| Ziel | Engine |
|------|--------|
| Quellcode | Standardmäßig Vercel Deepsec; Cisco AI Deep SAST auf Anfrage |
| Agenten-Skill-Paket | Cisco Skill Scanner |
| MCP-Komponente oder -Server | Cisco MCP Scanner |
| Web-Testdeployment (Laufzeit-Penetrationstest) | Standardmäßig keine. ARTEX nur auf ausdrückliche Anforderung, auf einer vom Benutzer bereitgestellten, geprüften ARTEX-Plattform, innerhalb des autorisierten Ziel- und Ausführungsumfangs |

Für Laufzeittests gibt es keine mitgelieferte Engine: Der Skill installiert, baut oder deployt keine ARTEX-Plattform. Ohne ausdrückliche ARTEX-Anforderung, ein konkretes Web-Testdeployment und eine geprüfte Plattform nennt der Workflow die fehlende Voraussetzung, vermerkt die Laufzeitstufe als `skipped` und fährt mit den übrigen gewählten Vorgängen fort.

Cloudflares Audit-Methodik dient als Grundlage für die unabhängige Prüfung und die Reproduktion in einer lokalen Sandbox. Sie fügt keinen weiteren Scanner hinzu und belegt keine höhere Erkennungsgenauigkeit.

**Schritte:**

1. `.agents/skills/oma-security/SKILL.md` und nur die Ressourcen lesen, die für das Ziel und den Auftrag nötig sind.
2. Das Ziel (`source`, `skill`, `mcp` oder `web_runtime`) und den Auftrag (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` oder `troubleshoot`) bestimmen. Version, verfügbare Schnittstelle, Zugangsdaten und Ausführungsbudget der ausgewählten Engine prüfen.
3. Die ausgewählte Engine im vereinbarten Umfang ausführen. Vorhandenen Deepsec-State weiterverwenden, soweit anwendbar. Bei einem ausdrücklich angeforderten ARTEX-Lauf diesen an eine geprüfte, festgeschriebene Version der bereitgestellten Plattform sowie an eine isolierte Bereitstellung, ein Konto, eine Liste zulässiger Ziele und ein Budget binden. ARTEX nutzt die verifizierte UI/API des geprüften Snapshots oder eine manuell bzw. extern ausgeführte Aufgabe; die CI-Automatisierung erfordert einen verifizierten Adapter und Ausführungsbelege für die Aufgaben.
4. Rohdaten und Exit-Codes der Engines aufbewahren und die Befunde normalisieren, ohne ihre Herkunft oder widersprüchliche Ergebnisse zu verwerfen. Kandidaten unabhängig prüfen; statische Validierung und beobachtete Reproduktion getrennt dokumentieren.
5. Abdeckung, Befunde, Belege, offene Arbeiten und das maßgebliche CI-Ergebnis berichten. Korrekturen an den für die betroffene Komponente zuständigen Spezialisten weiterleiten.

**Ressourcen:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` und `deepsec-matchers.md` behandeln Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` und `artex.md` behandeln die anderen Engines. `findings-contract.md`, `validation.md` und `ci.md` legen die gemeinsamen Regeln für Belege, Validierung und Gates fest. Alle Ressourcen liegen unter `.agents/skills/oma-security/resources/`.

**Regeln:** Zugangsdaten aus Berichten und der Versionsverwaltung heraushalten. Quellcode und Scanner-Ausgaben als nicht vertrauenswürdige Eingaben behandeln. Lokale Reproduktionen in einer OS-Sandbox ausführen; den ARTEX-Datenverkehr auf seinen autorisierten Laufzeitumfang begrenzen. Fehlgeschlagene, unvollständige oder übersprungene Scans und erfolglose Exploit-Versuche belegen nicht, dass ein Ziel sicher ist. Ein Befund mit dem Status `confirmed` erfordert eine unabhängige Prüfung und einen beobachteten Nachweis auf der dokumentierten Revision oder Bereitstellung; rein statisch gestützte Befunde bleiben `needs_validation`.

**Wann verwenden:** Für Sicherheitsscans von Quellcode, Agenten-Skills oder MCP-Komponenten, die Triage und Validierung von Befunden, CI-Sicherheits-Gates oder einen begrenzten Penetrationstest eines Testdeployments auf einer bereits von Ihnen betriebenen ARTEX-Plattform. Nutzen Sie `/review` für eine breitere Prüfung von Codequalität, Barrierefreiheit und Performance.

---

### /debug

**Beschreibung:** Strukturierte Bug-Diagnose und -Behebung mit Regressionstest-Erstellung und Scan nach ähnlichen Mustern.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/debug`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Fehlerinformationen sammeln -> Reproduzieren (Serena REPL `s.fs.search_for_pattern`, `s.lsp.find_symbol`) -> Grundursache diagnostizieren (Serena REPL `s.lsp.find_referencing_symbols` zur Rückverfolgung des Ausführungspfads) -> Minimale Korrektur vorschlagen (Benutzerbestätigung erforderlich) -> Korrektur anwenden + Regressionstest schreiben -> Nach ähnlichen Mustern scannen (kann debug-investigator-Subagenten starten, wenn Umfang > 10 Dateien) -> Bug im Memory dokumentieren.

**Kriterien für Subagenten-Start:** Fehler umfasst mehrere Domänen, Scan-Umfang > 10 Dateien oder tiefe Abhängigkeitsverfolgung erforderlich.

---

### /design

**Beschreibung:** Grenzen einer Design-Aufgabe festlegen, passende Design-Leitlinien wählen und über `oma-design` Befunde, `DESIGN.md`, eine Redesign-Richtung oder Design-Tokens liefern. Der Workflow schreibt keinen Implementierungscode; die Implementierung geht an `oma-frontend` oder `oma-mobile`. Läuft inline (kein Subagenten-Spawning).

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/design`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:**

1. **Skill laden:** `.agents/skills/oma-design/SKILL.md` und `resources/execution-protocol.md` lesen. Der Skill trägt die Supplier-Auswahl, den Projekt-Design-Vertrag und die Liefernachweise; der Workflow ordnet seine Vorgänge an und fügt keine eigenen visuellen Regeln hinzu.
2. **Umfang und Kontext klären:** Das gewünschte Ergebnis einordnen: Befunde (ein Audit), ein Design-System-Dokument, eine Redesign-Richtung oder Tokens. Anfrage, bestehende `DESIGN.md`, `.design-context.md` (falls vorhanden), Markenmaterial, unterstützte Sprachen und die betroffene UI lesen. Bei einer bestehenden Website oder Anwendung `redesign-protocol.md` laden und vor Änderungsvorschlägen Preserve oder Overhaul festlegen. Der Workflow fragt nur bei einer Entscheidung nach, die das Ergebnis wesentlich verändert und weder aus der Anfrage noch aus den Artefakten oder der Codebasis hervorgeht. `.design-context.md` wird nur erstellt oder aktualisiert, wenn ein substanzieller Erkundungsdurchlauf die Entscheidung stützt.
3. **Leitlinien wählen und Referenzen sammeln:** Über `external-design-skills.md` einen Supplier für den Vorgang wählen (Interface Design, Taste oder Impeccable). Eine reine Dokumentations- oder Token-Vertragsaufgabe bleibt lokal. Optionale Eingaben werden nur bei Bedarf geladen: ein angeforderter Vendor-Seed (`getdesign-fetcher.md`), eine angeforderte Stitch-Operation (`stitch-integration.md`), Bildmaterial und Platzhalter (`asset-strategy.md`) oder eine Oberfläche rund um eine Datentabelle bzw. ein Data-Grid (`data-grid.md`). Eine nicht verfügbare Integration wird als Beleggrenze gemeldet, nicht stillschweigend ersetzt.
4. **Richtung festlegen:** Die gewählten Leitlinien auf die Projektbelege anwenden. Alternative Richtungen werden nur vorgestellt, wenn eine offene Entscheidung das Ergebnis wesentlich beeinflusst; eine bestehende Richtung und Autorisierung genügen, wenn sie die Frage beantworten.
5. **Artefakt erstellen:** Ein Design-System erstellt oder aktualisiert `DESIGN.md` gemäß `design-md-spec.md` unter Beibehaltung aller neun Abschnitte einschließlich Abschnitt 9 (Agent Prompt Guide). Tokens folgen `design-tokens.md` und bilden semantische Rollen auf das bestehende Token-System und Theme-Format des Projekts ab. Ein Audit liefert Befunde mit geprüfter Stelle, Beleg, Auswirkung und Empfehlung und ändert nichts.
6. **Prüfen und übergeben:** Die anwendbaren Prüfungen in `checklist.md` ausführen und benennen, was geprüft wurde. Gelieferte Artefakte, die gewählte Route samt Herkunft, Prüfergebnisse und verbleibende Grenzen berichten und danach die Implementierung an `oma-frontend` (Web) oder `oma-mobile` (nativ) übergeben.

**Einschränkungen:** Jede Richtung bleibt innerhalb der Marke des Projekts, der CJK-Schriftabdeckung (sofern diese Sprachen unterstützt werden), des bestehenden Implementierungs-Stacks, eines responsiven Verhaltens ab dem kleinsten unterstützten Viewport und WCAG AA, sofern das Projekt kein strengeres Ziel vorgibt. Prüfungen, die eine gerenderte Implementierung erfordern, werden angegeben, bleiben bei reiner Dokumentationsarbeit aber unausgeführt.

---

### /scm

**Beschreibung:** Generiert Conventional Commits mit automatischer Feature-basierter Aufteilung.

**Trigger-Keywords:** Keine (von der Auto-Erkennung ausgeschlossen).

**Schritte:** Änderungen analysieren (git status, git diff) -> Features trennen (wenn > 5 Dateien über verschiedene Scopes/Typen) -> Typ bestimmen (feat/fix/refactor/docs/test/chore/style/perf) -> Scope bestimmen (geändertes Modul) -> Beschreibung schreiben (Imperativ, < 72 Zeichen) -> Commit sofort ausführen (keine Bestätigungsaufforderung).

**Regeln:** Niemals `git add -A`. Niemals Secrets committen. HEREDOC für mehrzeilige Nachrichten. Einen Co-Author-Trailer nur hinzufügen, wenn die Konfiguration `scm.co_author` aktiviert ist und beide Werte liefert.

---

### /convert

**Beschreibung:** Konvertiert eine Datei von einem Format in ein anderes, geroutet nach Medienkategorie. **Dokumente** (PDF über `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML über `kordoc`/`oma-hwp`) werden zu Markdown extrahiert. **Bild**-, **Video**- und **Audio**-Dateien werden über `ffmpeg` (bereits für `oma-video` bereitgestellt) in ein Zielformat transkodiert.

**Trigger-Keywords:** Keine (wird explizit mit einem Eingabedateipfad aufgerufen).

**Schritte:** Eingabe validieren & nach Kategorie routen (Dokument `.pdf`/`.hwp*`; Bild `.jpg`/`.png`/`.webp`/…; Video `.mp4`/`.mov`/…; Audio `.mp3`/`.wav`/…) -> Zielformat bestimmen (Dokument-Standard = Markdown; Medien = explizites `--to`) -> Konvertieren (PDF: `uvx opendataloader-pdf`, gescannte PDFs nutzen hybrides OCR; HWP: `bunx kordoc@latest`; Medien: `ffmpeg`) -> Dokumente normalisieren (PDF: `uvx mdformat`; HWP: `flatten-tables.ts`) -> Verifizieren (Markdown lesen / Medien mit `ffprobe`) -> Quell- und Zielformat sowie etwaige Qualitäts-/Codec-Entscheidungen melden.

**Regeln:** Nach Kategorie routen — niemals einen Dokumentkonverter auf eine Mediendatei anwenden oder umgekehrt. Standard-Ausgabespeicherort ist das gleiche Verzeichnis wie die Eingabedatei. Qualitäts-/Codec-Entscheidungen für Medien melden (Transkodierung ist nicht verlustfrei). Überspringen Sie nie Schritte. Die Antwortsprache folgt `.agents/oma-config.yaml`.

**Verwendung:** PDF- oder koreanische HWP-Dokumente in Markdown für LLM-/RAG-Ingestion konvertieren oder Bilder (jpg→webp/png), Videos (mov→mp4, mp4→gif) und Audio (wav→mp3) zwischen Formaten transkodieren.

---

### /docs

**Beschreibung:** Dokumentations-Drift mit `oma-docs` erkennen und synchronisieren. Der Verify-Modus findet defekte Referenzen in allen Markdown-Dateien des Repos (Standard-Glob `**/*.md`); der Sync-Modus schlägt pro Dokument Patches für Docs vor, die von einem Git-Diff betroffen sind. Der Workflow läuft inline (kein Subagenten-Spawning); alle Vendors rufen direkt `oma docs` auf.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/docs`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Modus erkennen (`verify` standardmäßig; `sync`, wenn der Prompt Sync erwähnt oder einen Git-Diff-Bereich angibt) -> Vorprüfung (`command -v oma`; bei Sync einen verwendbaren Diff bestätigen, sonst auf `HEAD~1..HEAD` zurückfallen) -> Verify: `oma docs verify --json` (Exit `0` sauber, `1` defekte Referenzen) oder Sync: `oma docs sync --json` über den Bereich -> Befunde nach dem Host-LLM-Vertrag synthetisieren (Verify: nach CRITICAL/HIGH/MEDIUM/LOW gruppieren und konkrete Korrekturen nennen; Sync: minimale Unified-Diff-Patches entwerfen) -> jeden Sync-Patch interaktiv anzeigen (`[y] apply [n] skip [d] show diff [s] show full proposal`; nie automatisch anwenden) -> nach dem Anwenden den Index mit `oma docs verify --json` neu erzeugen -> Modus, Zählungen nach Art sowie Verweise auf `docs/generated/doc-refs.json` und `url-drift.json` melden.

**Regeln:** Sync-Patches nie automatisch anwenden (pro Dokument ist `[y]` erforderlich). `.agents/` (SSOT) nie ändern. Fehlt `oma docs`, einen Installationshinweis ausgeben und beenden — nicht auf manuelle Greps ausweichen.

**Gelesene Dateien:** Zieldokumentation (`**/*.md` oder angeforderter Glob), bei Sync `git diff` für `changedFiles`.
**Geschriebene Dateien:** `docs/generated/doc-refs.json` (bei Verify immer neu erzeugt), `docs/generated/url-drift.json` (bei URL-Prüfung), freigegebene Dokument-Patches (bei Sync `[y]`).

**Einsatzbereich:** Prüfen, ob die Dokumentation noch zur Codebasis passt (Dateipfade, CLI-Befehle, Konfigurationsschlüssel, Umgebungsvariablen), oder Patches nach Codeänderungen vorschlagen.

---

### /recap

**Beschreibung:** Tages- oder Zeitraum-Zusammenfassung über `oma-recap`. Löst Datum oder Zeitfenster aus natürlicher Sprache auf, ruft mit `oma recap --json` mehrere KI-Tool-Historien ab (Grok, Claude, Codex, Qwen, Cursor, Antigravity), übergibt Themenanalyse und Markdown-Formatierung an den Skill und meldet TL;DR sowie Speicherpfad. Der Workflow läuft inline (kein Subagenten-Spawning); alle Vendors rufen direkt `oma recap` auf.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/recap`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Modus erkennen und Fenster auflösen (`daily` standardmäßig mit heute; `period`, wenn Ausdrücke wie "this week" / "지난 7일" zu `--window Nd` führen) -> einen `--tool`-Filter nur bei ausdrücklich genannten Tools extrahieren (`grok, claude, codex, qwen, cursor, antigravity`) -> Vorprüfung (`command -v oma`) -> `oma recap --json` ausführen (daily: `--date YYYY-MM-DD` oder ohne Datum; period: `--window 7d` / `30d`) -> nach dem Skill-Vertrag synthetisieren und speichern (15-Minuten-Themenschwelle, Vorlage für Tag oder mehrere Tage) -> ein TL;DR mit 3 Punkten und den Speicherpfad melden.

**Regeln:** `.agents/` (SSOT) nie ändern. Technische Begriffe (Projekt- und Toolnamen, CLI-Flags) in der gespeicherten Zusammenfassung nie automatisch übersetzen. Ohne Quellen keine Zusammenfassung erfinden.

**Gelesene Dateien:** KI-Tool-Konversationshistorien (über `oma recap`).
**Geschriebene Dateien:** `.agents/results/recap/{date}.md` oder `.agents/results/recap/{start}~{end}.md`.

**Einsatzbereich:** Arbeit über KI-Tools hinweg für einen Tag oder Zeitraum (Woche/Monat) zusammenfassen, optional auf bestimmte Tools begrenzen.

---

### /stack-set

**Beschreibung:** Den Tech-Stack des Projekts automatisch erkennen und sprachspezifische Referenzen für den aufgelösten Domänen-Skill generieren. Backend-Manifeste werden an `oma-backend` geroutet; Mobile-Stacks (Swift/iOS über `Package.swift`/`.xcodeproj`, Kotlin/Android über `settings.gradle.kts`, Flutter über `pubspec.yaml`, React Native über `package.json` + react-native) an `oma-mobile`; Frontend-Manifeste (Angular, Next.js, React, Vue, Svelte) an `oma-frontend`. Wird mehr als eine Domäne erkannt und nennt die Anfrage keine davon, fragt der Workflow nach, welche konfiguriert werden soll.

**Trigger-Keywords:** Keine (von der Auto-Erkennung ausgeschlossen).

<!-- oma-docs:ignore-start -->
**Schritte:** Erkennen (Manifeste scannen: pyproject.toml, package.json, Cargo.toml, pom.xml, go.mod, mix.exs, Gemfile, *.csproj, Package.swift, *.xcodeproj, pubspec.yaml) -> Bestätigen (erkannten Stack anzeigen, Benutzerbestätigung einholen) -> Generieren (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` mit 8 Pflichtmustern und beim Backend `stack/api-template.*`; ein Mobile-Stack hält sein API-Service- oder Repository-Snippet in `stack/snippets.md`) -> Verifizieren.
<!-- oma-docs:ignore-end -->

**Ausgabe:** Dateien im `stack/`-Verzeichnis des aufgelösten Domänen-Skills (z. B. `.agents/skills/oma-backend/stack/` oder `.agents/skills/oma-mobile/stack/`). Modifiziert weder SKILL.md noch `resources/`.

---

### /video

**Beschreibung:** Den `oma-video`-Skill durchgehend ausführen: Brief -> Skript -> Narration -> Visuals -> Untertitel -> Render-Spezifikation -> verwalteter HyperFrames- (oder MoneyPrinterTurbo-)Compositor. Der Workflow erstellt ein reproduzierbares Laufverzeichnis und gibt erst dann eine echte `.mp4` aus, wenn Compositor- und `ffprobe`-Prüfungen bestehen. Für unterstützte Asset-Fallbacks ist die Provider-Konfiguration optional; ein Compositor- oder Toolchain-Fehler bleibt ein fehlgeschlagener Lauf. Der Workflow läuft inline (kein Subagenten-Spawning).

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/video`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:**
1. **Brief und Modus auflösen:** `shorts` (9:16), `explainer` (16:9) oder `demo` (eine mit `--capture` übergebene menschliche Bildschirmaufnahme) wählen; Modus-Defaults anwenden, die Flags überschreiben können.
2. **Skript zusammenstellen:** Szenen und Narration erzeugen (LLM bei vorhandenem Schlüssel, sonst deterministische Gliederung aus dem Brief).
3. **Assets synthetisieren:** Narration über `oma-voice`, Visuals standardmäßig über `oma-image`, schlüsselfreie Untertitel-Zuordnung und bei `demo` die eingelesene menschliche Aufnahme. Ein `oma-slide`-Frame wird nur für eine Szene verwendet, deren `visual.ref` ein bestehendes Deck-Verzeichnis nennt; Stock-Visuals (Pexels) und AIGC-Visuals (Pixelle) werden mit `--visual stock` oder `--visual aigc` angesprochen, wenn ihr Schlüssel gesetzt ist. `--source web --url` ergänzt nur URL-Kontext; die CLI öffnet keinen Browser und zeichnet ihn nicht auf. Jeder Provider fällt auf einen deterministischen Fallback zurück.
4. **Render-Spezifikation erstellen:** `render-spec.json` (Determinismus-Grenze) sowie Assets in das Laufverzeichnis schreiben.
5. **Rendern:** Das verwaltete HyperFrames-Projekt (oder MoneyPrinterTurbo) als Subprozess starten. Ein normaler Compositor- oder Toolchain-Fehler lässt den Lauf fehlschlagen; der deterministische Platzhalter ist nur über den ausdrücklichen Mock-/Testpfad (`OMA_VIDEO_MOCK=1`) verfügbar. Ein `demo`-Lauf benötigt `--polish`, um die Aufnahme durch die `Demo`-Komposition zu leiten, in der personenbezogene Daten maskiert werden; ohne dieses Flag ist die Ausgabe-MP4 die rohe, unmaskierte Aufnahme.

**Ausgabe:** Ein Laufverzeichnis unter `.agents/results/videos/{timestamp}-{shortid}-{mode}/` mit `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4` und `manifest.json`. Siehe [Anleitung zur Videogenerierung](../guide/video-generation.md).

---

### /schedule

**Beschreibung:** Zeitbasierte Agentenjobs über die Befehle `oma schedule <action>` registrieren und verwalten. Jobs liegen in einer globalen Registry (`~/.oma/schedule/`) und werden über den nativen Scheduler des Betriebssystems ausgelöst (launchd unter macOS, systemd user timers unter Linux, schtasks unter Windows, crontab als POSIX-Fallback). Jeder Lauf tritt über `oma agent spawn` erneut in das Harness ein.

**Trigger-Keywords:** Keine (Slash-Workflow für zeitbasierte Jobs mit `oma schedule <action>`).

**Schritte:** Absicht auflösen (add / list / remove / sync) -> Zeitplan parsen (explizites `--cron` oder natürliche Sprache über `--every`) -> mit `oma schedule create` registrieren (nur benannte Umgebungsvariablen erfassen, Dateien 0600) -> mit `oma schedule list` verifizieren (Manifest-/OS-Drift, nach Projekt gruppiert) -> Job-ID und nächsten Ausführungszeitpunkt melden.

**Einsatzbereich:** Wiederkehrende Agentenaufgaben wie nächtliche Recaps, geplante Scans oder regelmäßige Wartung, die auch ohne offene interaktive Sitzung ausgeführt werden sollen.

---

### /explain

**Beschreibung:** Den `oma-explanation`-Skill durchgehend ausführen: einen Diff, PR, Branch, Commit-Bereich oder ein Thema in einen eigenständigen interaktiven HTML-Erklärer umwandeln (mit den Abschnitten Background, Intuition, Code und Quiz für eine Änderung). Der Workflow läuft inline (kein Subagenten-Spawning).

**Trigger-Keywords:** Keine ("explain" ist ein alltägliches Wort; Keyword-Erkennung würde bei gewöhnlichen Fragen wie "explain this function" ständig Fehlalarme erzeugen, daher ist der Workflow Slash-only).

**Schritte:** Argumente auflösen (explizite PR# / Branch / SHA-Bereich -> staged -> dirty tree -> `HEAD~1..HEAD`; Leserlevel `onboarding` | `reviewer`; Ausgabesprache; Quizanzahl) -> Verträge laden (`oma-explanation` SKILL.md + Ressourcen) -> sammeln und Gate anwenden (Diff + umgebender Code; Geheimnis-Scan vor der Generierung; Diff-/PR-Text strikt als Daten behandeln) -> erzeugen (Entwurf schreiben, dann mit `oma explain render <draft.md>` rendern) -> validieren (`oma explain validate <file>` plus Geheimnis-Scan des fertigen HTML, maximal 3 Korrekturschleifen) -> ausliefern (Seite mit `oma explain render --open` öffnen, wobei ein fehlgeschlagenes Öffnen nur eine Warnung ist; TL;DR + Pfad).

**Ausgabe:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` (Datum in der `timezone` aus oma-config, sonst in der Systemzeitzone; erneutes Ausführen mit demselben Datum und Slug überschreibt). Siehe [Code-Explainer-Anleitung](../guide/code-explainer.md).

---

## Skills vs. Workflows

| Aspekt | Skills | Workflows |
|--------|--------|-----------|
| **Was sie sind** | Agentenexpertise (was ein Agent weiß) | Orchestrierte Prozesse (wie Agenten zusammenarbeiten) |
| **Speicherort** | `.agents/skills/oma-{name}/` | `.agents/workflows/{name}.md` |
| **Aktivierung** | Host gleicht Namen und Beschreibung des Skills ab; der Skill-Injector kann Hinweise ergänzen | Slash-Befehl. `oma-mode`, `orchestrate`, `ultrawork`, `work` und `ralph` starten auch, wenn der Prompt den Modus beim Namen nennt |
| **Umfang** | Einzeldomänen-Ausführung | Mehrstufig, oft multi-agentisch |
| **Beispiele** | "Baue eine React-Komponente" | "Feature planen -> bauen -> prüfen -> committen" |

---

## Auto-Erkennung: Funktionsweise

### Das Hook-System

oh-my-agent verwendet einen `UserPromptSubmit`-Hook, der vor der Verarbeitung jeder Benutzernachricht ausgeführt wird. Die Vendor-Einstellungen registrieren einen einzigen Eintrag `<hookDir>/oma-hook.sh --vendor <v> --event <e>`, der an `oma hook run` weiterleitet; die Handlerkette läuft im Prozess. Das Hook-System besteht aus:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, in das `oma`-Binary eingebettet): Die Tabelle `workflows` routet per Keyword nur `oma-mode`, `orchestrate`, `ultrawork`, `work` und `ralph`, und zwar ausschließlich über den expliziten Namen jedes Modus. Skill-Keyword-Hinweise stehen in derselben Datei und sind unverändert.

2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): TypeScript-Logik, die die Benutzereingabe auf diese expliziten Namen scannt und den Workflow-Aktivierungskontext injiziert.

3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): Erzwingt persistente Workflows, indem aktive Zustandsdateien geprüft und der Workflow-Kontext erneut injiziert wird.

### Erkennungsablauf

1. Der Benutzer gibt einen Prompt ein.
2. Der Hook prüft, ob der Prompt mit einem `/command` beginnt (falls ja, wird die Keyword-Injektion übersprungen; der Befehl lädt den Workflow). Ein persistenter Slash-Befehl schreibt weiterhin die Zustandsdatei dieses Modus.
3. Der Hook bereinigt die Eingabe (entfernt Codeblöcke, zitierte Strings sowie eingefügte System-Echo-Blöcke) und scannt anschließend die Keyword-Listen unter `workflows` in `.agents/hooks/core/triggers.json`. Diese Listen enthalten nur die expliziten Namen von `oma-mode`, `orchestrate`, `ultrawork`, `work` und `ralph`. Ein Verstärkungsschutz unterdrückt erneute Auslöser, wenn derselbe Workflow innerhalb der letzten 60 Sekunden bereits zweimal oder häufiger ausgelöst wurde.
4. Bei einer Übereinstimmung wird geprüft, ob die Eingabe informationellen Mustern entspricht.
5. Bei informationellem Charakter (z. B. "what is orchestrate?") wird die Eingabe herausgefiltert (es wird kein Workflow ausgelöst).
6. Bei einem Treffer auf den expliziten Namen wird `[OMA WORKFLOW: {workflow-name}]` injiziert und der Agent angewiesen, diesen Workflow sofort zu starten. Treffen mehrere explizite Namen zu, gewinnt das längste Keyword, danach die Deklarationsreihenfolge.
7. Derselbe explizite Treffer schreibt die Zustandsdatei des persistenten Modus. Wird der Modus innerhalb einer kurzen Frage genannt, startet er dennoch (`ultrawork로 해줄래?`). Eine Frage über den Modus (`What is ultrawork?`) startet ihn nicht.
8. Der Agent liest das injizierte Tag und lädt die entsprechende Workflow-Datei aus `.agents/workflows/`.

### Sprachabschnitt-Konvention

`.agents/hooks/core/triggers.json` verwendet eine sprachspezifische Abschnittsstruktur für `keywords`, `patterns` und `informationalPatterns`:

| Abschnitt | Verhalten |
|-----------|-----------|
| `*` | Universal. Verwenden Sie ihn für englische Inhalte (Lingua franca) und für wirklich sprachübergreifende Tokens (z. B. Workflow-Name `"orchestrate"`). |
| `en` | Englisch. Funktional gleichwertig mit `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Sprachspezifische Formulierungen. |

Jeder Abschnitt wird immer geladen: Benutzer schreiben ihre Prompts in der Sprache, in der sie denken, und die Einstellung `language` in `.agents/oma-config.yaml` steuert nur die Antwortsprache. Ein in einer Sprache geschriebenes Keyword kann nur auf einen Prompt passen, der dieselbe Schrift enthält; das Zusammenführen aller Abschnitte kann daher bei Prompts ohne Bezug nicht auslösen.

Wortgrenzen hängen nur vom Keyword selbst ab, nie von `language`: ASCII-Keywords passen nur auf ganze Wörter (daher passt "work" nicht auf "network" und "ulw" nicht auf einen längeren Bezeichner), während Keywords mit Nicht-ASCII-Text als Teilzeichenketten passen, weil CJK-Partikel direkt am Wort haften ("랄프로").

### Pattern-Feld (rohe Regex) {#pattern-field-raw-regex}

Der Detektor kann weiterhin ein `patterns`-Feld für Workflows kompilieren: rohe Regex-Strings mit `iu`-Flags für mehrteilige Absichten, die eine Keyword-Liste nicht ausdrücken kann. Die ausgelieferte `workflows`-Tabelle deklariert kein `patterns`. Jeder explizite Name ist auch in `keywords` vorhanden, weil ein Treffer nur dann als explizit zählt, wenn der erkannte Keyword-Text in der Liste `explicit` dieses Workflows steht.

```jsonc
{
  "workflows": {
    "orchestrate": {
      "persistent": true,
      "explicit": ["orchestrate", "オーケストレート", "orquestar"],
      "keywords": {
        "*": ["orchestrate"],
        "ja": ["オーケストレート"],
        "es": ["orquestar"]
      }
    }
  }
}
```

Autorenregeln:
- Strings werden direkt kompiliert — Backslashes einmal für JSON, einmal für Regex escapen (`\\b`, `\\s+`)
- Keine automatische Wortgrenzen-Umrahmung — Pattern-Autoren behandeln `\b` selbst
- Ungültige Regex wird zur Laufzeit stillschweigend übersprungen (zum Bearbeitungszeitpunkt der Konfiguration über Testfehler sichtbar)

### Filterung informationeller Muster

Der Abschnitt `informationalPatterns` in `.agents/hooks/core/triggers.json` definiert Phrasen, die auf Fragen statt Befehle hindeuten. Geprüft in einem 60-Zeichen-Fenster um jeden potenziellen Workflow-Treffer:

| Abschnitt | Beispiele für Muster |
|-----------|----------------------|
| `*` (universal Englisch) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Wenn die Eingabe sowohl einem expliziten Modusnamen als auch einem informationellen Muster entspricht, hat das informationelle Muster Vorrang und es wird kein Workflow ausgelöst. Damit werden Prompts wie die folgenden blockiert:
- `"what is orchestrate?"`: `what is` in `*` blockiert das Keyword `orchestrate`
- `"orchestrate 트리거 해주면 되나요?"`: `트리거` in `ko` blockiert das Keyword `orchestrate`

### Ausgeschlossene Workflows

Jeder Workflow außer `oma-mode`, `orchestrate`, `ultrawork`, `work` und `ralph` startet über seinen Slash-Befehl. Die Verfahrensdatei verbleibt in `.agents/workflows/`. `excludedWorkflows` nennt `stack-set`, `schedule` und `convert`, sodass eine Keyword-Bank diese drei selbst dann nicht routen kann, wenn später eine ergänzt wird. `/explain` bleibt Slash-only, weil „explain“ alltägliches Vokabular ist. Skill-Keyword-Hinweise stehen in derselben Datei getrennt davon und injizieren weiterhin Skill-Kontext.

---

## Mechanik des persistenten Modus {#persistent-mode-mechanics}

### Zustandsdateien

Persistente Workflows (oma-mode, orchestrate, ultrawork, work, ralph) erstellen bei explizitem Aufruf Zustandsdateien in `.agents/state/` (siehe [Persistente Workflows](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── orchestrate-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
├── work-state-{sessionId}.json
└── ralph-state-{sessionId}.json
```

`{sessionId}` ist die Sitzungs-ID des Hosts, sodass sich gleichzeitige Sitzungen keine Datei teilen. Eine Datei hält den Workflow-Namen, die Sitzungs-ID, den Aktivierungszeitpunkt und den Verstärkungszähler fest, nach `oma goal set` zusätzlich den Goal Contract. Der Phasenfortschritt wird in Memory-Dateien wie `session-ultrawork.md` geführt, nicht hier.

### Verstärkung

Während ein persistenter Workflow aktiv ist, injiziert der `persistent-mode.ts`-Hook `[OMA PERSISTENT MODE: {workflow-name}]` in jede Benutzernachricht. Dies stellt sicher, dass der Workflow auch über Konversationszüge hinweg weiter ausgeführt wird.

### Goal Contract (optionales Stop-Gate und Budget)

`oma goal set` hängt an einen aktiven persistenten Workflow einen mechanischen Abschlussvertrag an:

- `--gate typecheck|test|lint`: Der Stop-Hook lässt die Sitzung **nur dann** enden, wenn das entsprechende `package.json`-Skript besteht (als Argv-Array und ohne Shell; freie Befehle werden absichtlich abgelehnt). Bei einem Fehlschlag wird sie mit dem Ende der Ausgabe blockiert; Fehlschläge und Timeouts zählen zum Verstärkungslimit, damit ein rotes Gate nicht unbegrenzt blockieren kann.
- `--budget-minutes <n>`: Zeitbudget ab Aktivierung. Nach Ablauf wird der Workflow deaktiviert und ein ehrlicher partieller Stopp zugelassen, der in der Ereignisspur der Sitzung vermerkt wird.

Ohne Vertrag verhält sich der persistente Modus wie oben beschrieben; der Vertrag ist optional. Siehe `goal set` in der [CLI-Befehlsreferenz](../cli-interfaces/commands.md#goal-set).

### Deaktivierung

Um einen persistenten Workflow zu deaktivieren, sagt der Benutzer "workflow done" (oder das Äquivalent in seiner konfigurierten Sprache). Dies bewirkt:
1. Die Zustandsdatei wird aus `.agents/state/` gelöscht
2. Die Injektion des persistenten Modus-Kontexts wird gestoppt
3. Rückkehr zum Normalbetrieb

Der Workflow kann auch natürlich enden, wenn alle Schritte abgeschlossen und das abschließende Gate bestanden ist. Ist ein `goal set`-Gate konfiguriert, deaktiviert ein bestandenes Gate den Workflow automatisch.

---

## Typische Workflow-Abfolgen

| Ziel | Abfolge |
|------|---------|
| Feature in einer einzelnen Domäne | Aufgabe beschreiben → passender Skill → implementieren → gezielte Verifikation |
| Ein Ziel, von Anfang bis Ende übergeben | `/oma-mode` → Route wählen → fortsetzen, bis die Abschlussbedingung erfüllt ist → Bericht |
| Komplexes domänenübergreifendes Projekt | `/work` → PM plant → Review im autorisierten Umfang → Agenten starten → QA prüft → Probleme beheben → Bericht |
| Einen feststehenden Plan ausführen | `/plan` → Aufgabenzerlegung → `/orchestrate` → Abhängigkeiten auflösen → unabhängige Aufgaben starten → jede Aufgabe verifizieren → Bericht |
| Maximale Lieferqualität | `/ultrawork` → PLAN (Plan + 3 Reviews) → IMPL → VERIFY (3 Reviews) → REFINE (2 Reviews + 3 Refactor-Aktionen) → SHIP (4 Reviews) |
| Bug-Untersuchung | `/debug` → reproduzieren → Grundursache → minimale Korrektur → Regressionstest → Scan nach ähnlichen Mustern |
| Design-zu-Implementierung-Pipeline | `/brainstorm` → Designdokument → `/plan` → Aufgabenzerlegung → `/orchestrate` → parallele Implementierung → `/review` → `/scm` |
| Einrichtung einer neuen Codebasis | `/deepinit` → AGENTS.md + ARCHITECTURE.md + `docs/` |

---

## Siehe auch

- [Parallele Ausführung](./parallel-execution.md): `oma agent spawn`, `oma agent parallel` und Überwachung
- [Projektstruktur](./project-structure.md): wo Workflow-Zustand und Memory-Dateien liegen
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): Stop-Gate und Budget für persistente Workflows
- [Leitfaden für Multi-Agenten-Projekte](../guide/multi-agent-project.md)
- [Fehlerbehebung](../guide/troubleshooting.md)
- [Glossar](../getting-started/glossary.md)
