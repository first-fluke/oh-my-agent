---
title: Workflows
description: Vollständige Referenz der oh-my-agent-Workflows mit Slash-Befehlen, persistenten und nicht-persistenten Modi, mehrsprachigen Trigger-Keywords, Phasen und Schritten, gelesenen und geschriebenen Dateien, Auto-Erkennung über triggers.json und keyword-detector.ts, Filterung informationeller Muster und Zustandsverwaltung.
---

# Workflows

Workflows sind strukturierte mehrstufige Prozesse, die durch Slash-Befehle gestartet werden; die persistenten Modi starten auch dann, wenn eine normale Anfrage sie beim Namen nennt. Sie definieren, wie Agenten bei Aufgaben zusammenarbeiten — von einphasigen Hilfsprogrammen bis hin zu komplexen 5-Phasen-Qualitäts-Gates.

Einige Workflows sind [persistent](../getting-started/glossary.md#persistent-workflow): Sie halten den Zustand und können nicht versehentlich unterbrochen werden. Die Tabelle kennzeichnet sie.

## Workflows im Überblick {#workflows-at-a-glance}

| Workflow | Einsatzzweck | Persistent |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Autonomer Modus: Ziel nennen; der Modus wählt die Route, führt sie aus und macht weiter, bis das Ziel erreicht ist | Ja |
| [`/work`](#work) | Ein domänenübergreifender Build in einem Lauf: lädt einen Plan oder lässt den PM einen schreiben, parallele Implementierung mit Prüfungen pro Aufgabe, QA-Review, Korrekturschleife | Ja |
| [`/ultrawork`](#ultrawork) | Der Qualitäts-Workflow mit 5 Phasen und bis zu 10 isolierten Reviews, so vielen, wie die Änderung braucht | Ja |
| [`/plan`](#plan) | PM-Aufgabenzerlegung mit Abhängigkeiten und API-Verträgen | Nein |
| [`/brainstorm`](#brainstorm) | Design-first-Ideenfindung vor der Planung | Nein |
| [`/architecture`](#architecture) | Architekturentscheidungen, Reviews und ADRs | Nein |
| [`/deepinit`](#deepinit) | AGENTS.md für eine bestehende Codebasis schreiben; weitere Harness-Dokumente auf Wunsch | Nein |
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
| [`/unslop`](#unslop) | UI-, Landingpage- oder Entwurfstexte prüfen oder überarbeiten | Nein |
| [`/explain`](#explain) | Ein interaktiver HTML-Erklärer für eine Codeänderung oder ein Thema | Nein |

Die Tabelle zeigt die Form, die die meisten Hosts verwenden. Kimi Code und Pi nehmen `/skill:work`, OpenCode nimmt `@work` und ZCode `$work`. In Codex nennen Sie den Workflow in Ihrer Nachricht: „Führe den Workflow work aus“. Alle Hosts stehen unter [Vendor-Fähigkeiten](../guide/vendor-capabilities.md).

---

## Skill oder Workflow auswählen {#choosing-a-skill-or-workflow}

Wählen Sie nach dem Koordinations- und Prüfbedarf der Aufgabe. Folgen Sie einem bereits gewählten Workflow; führen Sie einen aktiven Workflow weiter, sofern Sie ihn nicht ausdrücklich abbrechen oder wechseln. Für eine neue Aufgabe ohne ausgewählten Workflow gilt diese Orientierung:

| Bedarf der Aufgabe | Auswahl | Beispiel |
|---|---|---|
| Eine Domäne ohne Koordination zwischen Agenten | [Einzelner Skill](/docs/guide/single-skill) | Einen API-Endpunkt ergänzen und seine Validierung testen |
| Ein Ziel, das ohne Workflow-Auswahl bis zum Abschluss verfolgt werden soll | `/oma-mode` | Login zu dieser App hinzufügen und weitermachen, bis die Prüfungen bestehen |
| Mehrere Domänen, in einem Durchlauf geplant, implementiert und geprüft | `/work` | Eine API-Änderung mit den Web- und Mobile-Clients koordinieren |
| Ausdrücklich angeforderter umfassender Qualitätsprozess | `/ultrawork` | Alle Reviews für Planung, Implementierung, Verifikation, Verbesserung und Auslieferungsbereitschaft durchführen |

`/work` führt unabhängige Aufgaben parallel aus. Es lädt einen verwendbaren Plan oder lässt den PM über `/plan` einen erstellen, wenn keiner vorhanden ist; Sie müssen `/plan` also nicht vorher ausführen. Es friert diesen Plan beim ersten Dispatch ein, verifiziert jede Aufgabe einzeln, prüft das Ergebnis per QA und schickt CRITICAL- und HIGH-Befunde in eine Korrekturschleife; eine Aufgabe, der die Versuche ausgehen, wird als partial oder failed gemeldet. Beginnen Sie im Zweifel mit `/oma-mode`: Es wählt für Sie zwischen diesen Routen.

Akzeptanzkriterien und Tests gehören auch zu Aufgaben mit einem einzelnen Skill. `/oma-mode` zeichnet sie als Abschlusskriterien auf und lässt nach jeder Iteration einen unabhängigen Judge jedes Kriterium erneut prüfen. Der Modus kann mit unvollständiger oder blockierter Arbeit stoppen, wenn seine Grenzen greifen.

Diese Tabelle ist eine Auswahlhilfe, kein automatischer Workflow-Router. Der Host-Agent kann eine geeignete Vorgehensweise empfehlen; das Empfehlen oder Erklären eines Workflows startet ihn nicht. Ein Slash-Befehl wählt ihn ausdrücklich aus. Ist der Hook zur Keyword-Erkennung aktiviert, können passende konfigurierte Keywords oder Muster ebenfalls einen Workflow aktivieren, sofern die Filter für Informationsfragen dies zulassen. Der Detektor klassifiziert nicht die Anzahl der Domänen, prüft nicht die Ausführbarkeit eines Plans und wendet diese Tabelle nicht als Prioritätsalgorithmus an.

Die Planprüfung nutzt die bereits erteilte Autorisierung für die Aufgabe. Agenten fragen nur nach einer wesentlichen fehlenden Entscheidung oder einer Aktion außerhalb dieses Umfangs. Eine Prüfung der Auslieferungsbereitschaft autorisiert für sich genommen weder Veröffentlichung noch Deployment.

---

## Persistente Workflows {#persistent-workflows}

Persistente Workflows laufen weiter, bis alle Aufgaben erledigt sind. Sie halten den Zustand in `.agents/state/`, und der Stop-Hook schickt den Agenten zurück an die Arbeit, wenn er zu früh aufhören will.

Der persistente Modus startet nur bei einem **expliziten Aufruf**: dem Slash Command des Workflows (`/ultrawork` oder eine Form mit Namespace wie `/oma:ultrawork`) oder einem Satz, der den Workflow mit seinem eigenen Namen aufruft: `"oma-mode"`, `"ultrawork"`/`"ulw"`, `"work mode"`/`"work workflow"` (auch `"work 모드"`, `"oma 모드"`, `"울트라워크"`). Ein Satz, der den Namen nur erwähnt ("Add a work mode toggle", "Delete the oma-mode state file"), startet nichts, und jeder andere Satz auch nicht.

### /oma-mode

**Beschreibung:** Autonomer Modus. Sie nennen ein Ziel; der Modus wählt die Route, führt sie aus, ohne zu fragen, welcher Workflow verwendet werden soll, und macht weiter, bis ein unabhängiger Judge jedes Abschlusskriterium besteht oder ein Limit erreicht ist.

**Persistent:** Ja. Zustandsdatei: `.agents/state/oma-mode-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "oma-mode", "oma mode", "oma 모드" |

**Schritte:**
1. **Schritt 1 — Ziel lesen:** Das Ergebnis, jede ausdrückliche Festlegung oder Grenze sowie die Abschlussbedingung bestimmen, formuliert als Abschlusskriterien, die jeweils eine vom Judge ausführbare Verifikation enthalten (die von Ihnen genannte Prüfung, andernfalls Prüfungen, die aus dem von Ihnen beschriebenen Verhalten abgeleitet werden). Die Kriterien werden festgelegt, bevor die erste Route läuft.
2. **Schritt 2 — Route wählen:** Die erste passende Zeile gewinnt: ein genannter Workflow oder Skill; eine Nur-Lese-Antwort auf eine Frage; `/debug` bei fehlerhaftem Verhalten; `/review` für ein Review; `/plan`, wenn nur ein Plan gewünscht ist; ein anderer Workflow, der für das Ergebnis zuständig ist; `/ultrawork` nur auf ausdrücklichen Wunsch; **Open-ended** (`open-ended-protocol.md`) für große, stark unsichere oder bereichsübergreifende Änderungen, deren Unbekannte einen verlässlichen Plan vorab verhindern (riskanteste Unbekannte zuerst, Verifikations-Harness zuerst, atomare, eigenständig abnehmbare Einheiten); `/work` für eine Änderung, für die die Anfrage ein Team oder einen Parallellauf verlangt, oder die ein einzelner Agent nicht abschließen kann: zu groß für seinen Kontext oder auf getrennte, parallel arbeitende Verantwortliche angewiesen; ein einzelner Verantwortlicher für jede andere Änderung: der Spezialisten-Subagent, dessen Rolle alle zuständigen Skills hat, sonst `engineer`, und diese Sitzung bei einer Änderung, die die Anfrage vollständig beschreibt, oder wenn kein Subagent gestartet werden kann. Ist `/work` nicht verfügbar, geht die Änderung an den zuständigen Skill.
3. **Schritt 3 — Benennen und aufzeichnen:** Eine `Route:`-Zeile ausgeben und die Auswahl als Routing-Entscheidung aufzeichnen. Der Modus wartet nicht auf eine Bestätigung.
4. **Schritt 4 — Ausführen:** Dem gewählten Workflow, der Open-ended-Sequenz oder dem Skill unverändert folgen. Mit einer neuen `Route:`-Zeile neu routen, wenn sich herausstellt, dass die Arbeit zu einer anderen Zeile gehört. Jeder Schritt oder jede Einheit der Route wird mit seinem Namen in die Aufgabenliste kopiert und als erledigt oder, mit Begründung, als übersprungen markiert.
5. **Schritt 5 — Bewerten und fortsetzen:** Ein separat gestarteter Judge mit frischem Kontext führt die Verifikation jedes Kriteriums aus und vermerkt PASS, FAIL, REGRESSED oder BLOCKED. Bestehen alle mit PASS, endet der Lauf; ein Kriterium mit FAIL oder REGRESSED startet die nächste Iteration ausschließlich für die verbleibende Arbeit. Der Lauf stoppt nach 5 Iterationen (eine spätere lässt `oma verify judge` scheitern) oder wenn eine Route ihr eigenes Versuchsbudget, ihre Kostenobergrenze oder ihre Frist erreicht; der Modus startet nie eine weitere Route, um diese Grenze zu umgehen. Nach jeder Bewertung prüft `oma verify judge` die Artefakte: Der Bericht muss an einen abgeschlossenen `judge`-Run-Beleg gebunden sein, dessen Nachweise noch zum Workspace passen, oder der Inline-Fallback muss verzeichnet sein. Eine Iteration, die diese Prüfung nicht besteht, gilt als nicht bewertet.
6. **Schritt 6 — Berichten:** Genommene Routen, Änderungen, der Endstatus jedes Kriteriums samt den Belegen des Judge sowie das, was offen bleibt, geprüft anhand von `anti-ai-prose.md` für direkte, füllwortfreie Prosa. Danach beendet der Modus den persistenten Modus, damit die Sitzung enden kann. Der Bericht übernimmt jede Warnung eines abschließenden `oma verify judge`-Laufs, auch die für einen Judge, der Anbieter und Modell mit dem Implementierer teilt.

**Einsatzbereich:** Wenn Sie ein Ziel übergeben möchten, statt einen Workflow auszuwählen. Auf Hosts mit einer nativen `/goal`-Schleife (wie Claude Code und Codex CLI) können Sie äußere Wiederholungen mit `/goal` steuern, indem Sie als Stoppbedingung festlegen, dass der Judge-Bericht von `/oma-mode` jedes Kriterium besteht. Veröffentlichung, Deployment, destruktive Aktionen, Ausgaben über ein genanntes Budget hinaus und Builds erfordern weiterhin Ihre Autorisierung.

---

### /work

**Beschreibung:** Der Team-Workflow für domänenübergreifende Arbeit. Er lädt einen verwendbaren Plan oder lässt den PM einen erstellen, dispatcht Spezialisten nach Prioritätsstufe, verifiziert jede Aufgabe, führt ein QA-Review durch und iteriert über die Befunde.

**Persistent:** Ja. Zustandsdatei: `.agents/state/work-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

Das bloße Wort "work" ist kein Trigger — es ist gewöhnliches Vokabular ("Does this work on Windows?"). Auch "step by step" und seine Übersetzungen starten diesen Workflow nicht.

**Schritte:**
1. **Schritt 0 — Braucht das ein Team?** Kann ein einzelner Agent die Änderung fertigstellen und haben Sie kein Team verlangt, übernimmt sie der zuständige Skill oder die zuständige Rolle. Sitzung, Plan und Notizen entstehen nicht.
2. **Schritt 1 — Plan:** Die eine [Sitzungs-ID](../guide/multi-agent-project.md#session-id-strategy) des Laufs festlegen: die des Aufrufers, die eines unterbrochenen Laufs, die `sid` des Hooks oder eine neue. `.agents/results/plan-{sessionId}.json` nehmen, einen anderen Plan nur, wenn Sie ihn genannt haben oder sein Ziel das Ziel dieser Anfrage ist. Sonst einen über `/plan` erstellen. Jede Aufgabe braucht einen Agenten, eine Prioritätsstufe, ihre Abhängigkeiten und Akzeptanzkriterien. Der Plan wird gezeigt; gefragt wird nur nach fehlenden Entscheidungen oder Rechten.
3. **Schritt 2 — Starten:** Die Skill-Referenzen jeder Aufgabe auswählen, die Aufgaben in `task-board-{sessionId}.md` oder als Orca-Tasks festhalten und jede Aufgabe starten, deren Abhängigkeiten erledigt sind: in Orca als Orca-Worker, als nativer Subagent, wenn diese Sitzung einen für die CLI der Rolle starten kann, sonst mit `oma agent spawn`.
4. **Schritt 3 — Warten:** Auf die Meldung warten, dass ein Agent fertig ist. Nur wo der Host keine sendet, `oma agent status` in wachsenden Abständen abfragen.
5. **Schritt 4 — Prüfen:** Für jede fertige Aufgabe: ihr Beleg mit den Pflichtprüfungen des Plans, `oma verify agent` für Umfang, Geheimnisse und rollenspezifische Prüfungen sowie die API-Verträge, die sie teilt.
6. **Schritt 5 — Zusammenführen:** `oma run merge` führt die Arbeit aus getrennten Worktrees in der Reihenfolge der Abhängigkeiten zusammen und prüft sie einmal als Ganzes. Weil dabei Commits in Ihren Branch geschrieben werden, werden Sie vor dem ersten Worktree einmal gefragt. Die nächste Stufe startet von diesem Commit.
7. **Schritt 6 — Review:** Ein QA-Agent prüft das zusammengeführte Ergebnis auf Sicherheit (OWASP), Performance, Barrierefreiheit und Codequalität. `WARNING` bedeutet nur MEDIUM-Befunde und gilt als bestanden; die Befunde stehen im Bericht.
8. **Schritt 7 — Beheben:** Für jeden CRITICAL- und HIGH-Befund eine Entscheidung festhalten und die Korrektur an den Zuständigen für den Code geben. Eine Aufgabe hat insgesamt 3 Versuche (oder `max_attempts`), eine Änderung 2 Review-Runden. `session.quota_cap` zählt nur `oma agent spawn`-Läufe, keine Orca-Worker.
9. **Schritt 8 — Bericht:** Den Tracker in `docs/plans/work/` aktualisieren, optional die Dokumentation verifizieren (`docs.auto_verify`) und auflisten, was erledigt, teilweise erledigt und fehlgeschlagen ist.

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

**In Orca:** Wenn die Sitzung in [Orca](https://github.com/stablyai/orca) läuft (die Umgebung enthält `ORCA_CLI_COMMAND` oder `ORCA_TERMINAL_HANDLE`), ist jeder Agent ein Orca-Worker, gestartet mit `orca orchestration worker-start --agent <vendor>`, auf einem beliebigen Vendor, den Orca installiert hat. Jeder Worker hält seinen eigenen `oma agent begin`/`verify`/`finish`-Beleg fest, und QA-Worker sind per Anweisung schreibgeschützt. Siehe [Parallele Ausführung](./parallel-execution.md#inside-orca).

**Gelesene Dateien:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, run-bezogene Fortschritts-/Ergebnisdateien und strukturierte Ausführungsbelege (Run-Receipts).
**Geschriebene Dateien:** Run-bezogener Sitzungs- und Task-Board-Status im konfigurierten Memory-Speicher, strukturierte Ausführungsbelege (Receipts) und Ergebnisdeklarationen (Claims) sowie der Abschlussbericht.

**Einsatzbereich:** Features über mehrere Domänen hinweg oder das Ausführen eines Plans, den `/plan` bereits geschrieben hat: Der Workflow plant bei Bedarf, baut parallel, verifiziert jede Aufgabe und prüft das Ergebnis in einem Durchlauf.

---

### /ultrawork

**Beschreibung:** Der qualitätsfokussierte Workflow: `/work` plus bis zu zehn isolierte Reviews, so viele, wie die Änderung braucht. Er umfasst 5 Phasen. Jede Phase hat ein Gate, das vor dem Fortfahren bestanden werden muss.

**Persistent:** Ja. Zustandsdatei: `.agents/state/ultrawork-state-{sessionId}.json`.

**Trigger-Keywords:**
| Sprache | Keywords |
|----------|----------|
| Explizit (persistent) | "ultrawork", "ulw", "울트라워크" |

**Phasen und Reviews:**

| Phase | Reviews | Fällig, wenn |
|---|---|---|
| **PLAN** | Vollständigkeit, Einfachheit | Der Plan hat mehr als eine Aufgabe für die Arbeit |
| **IMPL** | Keine; die Dev-Agenten arbeiten parallel | – |
| **VERIFY** | Übereinstimmung, Sicherheit (OWASP), Regression | Immer |
| **REFINE** | Wiederverwendung, Konsistenz, Qualität (Lint, Typen, Abdeckung); danach räumt der Refactor-Agent auf | Mehr als 50 Zeilen geändert |
| **SHIP** | Nutzerabläufe | Die Änderung betrifft Bildschirme, Routen oder Texte, die Nutzer sehen |
| **SHIP** | Release | Die Änderung betrifft Migrationen, Secrets oder das Deployment |

Die Reviews einer Zeile übernimmt ein eigener Reviewer-Subagent mit frischem Kontext ([Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` hält für jede Zeile fest, ob sie fällig ist und warum. Der PM-Agent prüft seinen eigenen Plan nicht inline. Die Reviewer führen selbst keine Prüfungen aus. Vor jeder Phase lässt die Sitzung einmal laufen, was sie brauchen (Tests und Audit, später Lint, Typprüfung und Abdeckung), und gibt ihnen die Ausgabe. Vor SHIP_GATE prüft `oma verify reviews`, ob jedes fällige Review einen eigenen abgeschlossenen Lauf hat.

**Gate-Definitionen:**
- **PLAN_GATE:** Plan dokumentiert, Annahmen aufgelistet, Alternativen berücksichtigt, Over-Engineering ausgeschlossen, Umfang autorisiert.
- **IMPL_GATE:** Anwendbare Prüfungen ohne Dateiausgabe und Tests bestehen, nur geplante Dateien modifiziert, Baseline-Belege für tatsächliche Experimente aufgezeichnet. Build-Prüfungen werden nur auf ausdrücklichen Wunsch ausgeführt.
- **VERIFY_GATE:** Implementierung entspricht Anforderungen, null CRITICAL, null HIGH, keine Regressionen, anwendbare Messziele des Projekts erreicht.
- **REFINE_GATE:** Wartbarkeitsregeln des Projekts eingehalten, Integrationsmöglichkeiten erfasst, Seiteneffekte verifiziert, Code bereinigt, keine ungelöste Regression.
- **SHIP_GATE:** Qualitätsprüfungen bestehen, UX verifiziert, verwandte Probleme gelöst, Deployment-Checkliste komplett, anwendbare Messziele des Projekts mit aktuellen Belegen erreicht. Bestehende Autorisierung nutzen; Veröffentlichung oder Deployment erfordert eine Autorisierung für diese Aktion.

**Verhalten bei Gate-Fehlschlag:**
- Zum betroffenen Schritt zurückkehren und die Ursache beheben: ein neuer Versuch mit den Befunden, wenn die Ursache bekannt ist, sonst zwei verschiedene Hypothesen nebeneinander.
- Grenzen: Nach einem PLAN-Fehlschlag lässt sich der Plan nur vor der ersten Aufgabenverteilung ändern (danach ist er unveränderlich). In jeder Phase hat eine Aufgabe insgesamt 3 Versuche (oder `max_attempts`) und eine Änderung 2 Review-Runden. `session.quota_cap` zählt nur `oma agent spawn`-Läufe. An einer Grenze hält der Workflow an, behält die Ergebnisse und meldet `partial` mit den Prüfungen, die noch fehlschlagen.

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

**Bedingte Erweiterungen:** Vergleiche anhand definierter Metriken, Entscheidungen und Belege zu Experimenten, budgetierte Hypothesenexploration sowie Erkenntnisse, die auf wiederverwendbaren Ursachen beruhen.

**Einsatzbereich:** Ein umfassender Review-Prozess, bevor entschieden wird, ob das Ergebnis auslieferungsbereit ist. Der Workflow hält Prüfungen und Befunde fest; er entscheidet nicht selbst über Produktionsreife.

---

## Nicht-persistente Workflows

### /plan

**Beschreibung:** PM-gesteuerte Aufgabenzerlegung. Analysiert Anforderungen, wählt den Tech-Stack, zerlegt in priorisierte Aufgaben mit Abhängigkeiten und definiert API-Verträge.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/plan`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Anforderungen erfassen -> technische Machbarkeit analysieren (MCP-Code-Analyse) -> Komplexität einstufen (Simple/Medium/Complex) -> API-Verträge definieren (bei Cross-Boundary-Arbeit) -> in Aufgaben zerlegen -> den Plan zeigen -> Plan-Artefakte speichern (maschinenlesbares JSON und für Medium/Complex ein menschenlesbares Markdown-Task-Board).

**Ausgabe:** `.agents/results/plan-{sessionId}.json` und bei Medium/Complex `docs/plans/work/{NNN}-{name}.md` mit Aufgabentabelle, Entscheidungsprotokoll und Fortschrittsnotizen. Der Lebenszyklus wird über das Feld `Status` im Markdown-Kopf (`Active` -> `Completed`) verfolgt; Pläne wechseln nicht zwischen Verzeichnissen. Über `/brainstorm` gewählte Ansätze werden in `docs/decisions/{NNN}-{name}.md` gespeichert.

**Ausführung:** Inline (kein Subagenten-Spawning). Wird von `/work` verwendet, das den Tracker einmal am Ende eines Laufs aktualisiert.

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

**Schritte:** Entscheidung rahmen (neue Architektur / Review / Tradeoff-Analyse / Investitionspriorisierung / ADR-Erstellung) -> Methodologie per diagnostischem Routing auswählen -> Aktuelle Architektur mittels `oma-code` (`code_symbols`, `code_definition`, `code_references`) analysieren -> Stakeholder-Input synthetisieren (nur wenn die Entscheidung übergreifend genug ist, um den Aufwand zu rechtfertigen) -> Empfehlung mit expliziten Annahmen, Tradeoffs, Risiken, Validierungsschritten erstellen -> An `/plan` übergeben, wenn eine Implementierung erforderlich ist.

**Regeln:** Schreiben Sie in diesem Workflow KEINE Implementierungscode oder Task-Pläne. Nach der Architekturentscheidung an `/plan` übergeben. MCP-Tools durchgängig verwenden; nicht durch rohe Dateilesungen oder grep ersetzen.

**Verwendung:** Systemarchitektur-Entscheidungen, Modul-/Service-/Ownership-Grenzen, Refactor-Priorisierung, ADR-Erstellung, Untersuchung von Architekturschmerzen (Change-Amplification, versteckte Abhängigkeiten, umständliche APIs).

---

### /deepinit

**Beschreibung:** Schreibt die AGENTS.md, die eine vorhandene Codebasis braucht: Befehle, Entscheidungen mit ihren Gründen und was verboten ist. Weitere Dokumente wie ARCHITECTURE.md oder eine `docs/`-Wissensbasis entstehen, wenn du sie verlangst.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/deepinit`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Vorbereitung -> Herausfinden, was der Code nicht sagt (Befehle, Entscheidungen und ihre Gründe, verbotene Muster, Abweichungen von den Framework-Vorgaben) -> AGENTS.md schreiben (unter 100 Zeilen) -> Verlangte weitere Dokumente schreiben (ARCHITECTURE.md, Boundary-AGENTS.md, `docs/`) -> Prüfen und berichten (keine toten Links, Zeilenlimits).

**Ausgabe:** AGENTS.md. Auf Wunsch: ARCHITECTURE.md, AGENTS.md-Dateien für Monorepo-Pakete und Dokumente unter `docs/` wie Entscheidungen, Pläne und CODE-REVIEW.md.

---

### /review

**Beschreibung:** Vollständige QA-Review-Pipeline. Sicherheitsaudit (OWASP Top 10), Performance-Analyse, Barrierefreiheitsprüfung (WCAG 2.2 AA) und Code-Qualitäts-Review.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/review`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Review-Umfang identifizieren -> Automatisierte Sicherheitsprüfungen (`npm audit`, `bandit` oder das Stack-Äquivalent) -> Manuelle Sicherheitsprüfung (OWASP Top 10) -> Performance-Analyse -> Barrierefreiheits-Review (WCAG 2.2 AA) -> Code-Qualitäts-Review -> QA-Bericht nach `.agents/results/result-review-{sessionId}.md` schreiben.

**Umfang:** Der Umfang ergibt sich aus der Anfrage: bestimmte Dateien, ein Feature-Branch, ein PR oder das gesamte Projekt. Ein PR oder Branch wird gegen seinen Base-Branch verglichen. Ohne angegebenen Umfang prüft der Workflow die aktuellen uncommitteten und Branch-Änderungen und benennt diese Annahme; nachgefragt wird nur, wenn sich kein Umfang ableiten lässt.

**Optionale Fix-Verify-Schleife** (mit `--fix`): Nach dem QA-Bericht Domänenagenten zur Behebung von CRITICAL-/HIGH-Problemen starten, QA erneut durchführen, höchstens 2 Review-Runden.

**Delegation:** Bei großem Umfang wird das Review an einen gestarteten QA-Agenten-Subagenten delegiert.

---

### /security

**Beschreibung:** Führt den Skill `oma-security` für Quellcode, Agenten-Skills oder MCP-Komponenten aus. Der Workflow wählt die passende Engine, dokumentiert Abdeckung und Belege, validiert Befunde und wendet ein konfiguriertes CI-Gate an. Ein Penetrationstest eines abgegrenzten Web-Testdeployments läuft nur auf ausdrückliche ARTEX-Anforderung gegen eine von Ihnen bereitgestellte, geprüfte ARTEX-Plattform.

**Einstiegspunkt:** `/security`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus. Innerhalb des Workflows bestimmen Ziel und Auftrag, wie geprüft wird. Ein Repository-Scan wählt nur Quellcode; Skill-, MCP- und Laufzeit-Scans werden nicht stillschweigend ergänzt.

**Ziele und Engines:**

| Ziel | Engine |
|------|--------|
| Quellcode | Standardmäßig liest der Agent den Code; Cloudflare `security-audit`, Vercel Deepsec oder Cisco AI Deep SAST, wenn der Benutzer eines nennt oder den Kosten zustimmt |
| Agenten-Skill-Paket | Cisco Skill Scanner |
| MCP-Komponente oder -Server | Cisco MCP Scanner |
| Web-Testdeployment (Laufzeit-Penetrationstest) | Standardmäßig keine. ARTEX nur auf ausdrückliche Anforderung, auf einer vom Benutzer bereitgestellten, geprüften ARTEX-Plattform, innerhalb des autorisierten Ziel- und Ausführungsumfangs |

Für Laufzeittests gibt es keine mitgelieferte Engine: Der Skill installiert, baut oder deployt keine ARTEX-Plattform. Ohne ausdrückliche ARTEX-Anforderung, ein konkretes Web-Testdeployment und eine geprüfte Plattform nennt der Workflow die fehlende Voraussetzung, vermerkt die Laufzeitstufe als `skipped` und fährt mit den übrigen gewählten Vorgängen fort.

Cloudflares Skill `security-audit` ist eine Opt-in-Engine in genau einem geprüften Commit; unter [oma-security](./agents.md#oma-security) steht, warum Scanner ihn markieren. Die lokale Reproduktion läuft in einer Sandbox nach den Regeln von `oma-security`.

**Schritte:**

1. `.agents/skills/oma-security/SKILL.md` und nur die Ressourcen lesen, die für das Ziel und den Auftrag nötig sind.
2. Das Ziel (`source`, `skill`, `mcp` oder `web_runtime`) und den Auftrag (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` oder `troubleshoot`) bestimmen. Version, verfügbare Schnittstelle, Zugangsdaten und Ausführungsbudget der ausgewählten Engine prüfen.
3. Die ausgewählte Engine im vereinbarten Umfang ausführen. Vorhandenen Deepsec-State weiterverwenden, soweit anwendbar. Bei einem ausdrücklich angeforderten ARTEX-Lauf diesen an eine geprüfte, festgeschriebene Version der bereitgestellten Plattform sowie an eine isolierte Bereitstellung, ein Konto, eine Liste zulässiger Ziele und ein Budget binden. ARTEX nutzt die verifizierte UI/API des geprüften Snapshots oder eine manuell bzw. extern ausgeführte Aufgabe; die CI-Automatisierung erfordert einen verifizierten Adapter und Ausführungsbelege für die Aufgaben.
4. Rohdaten und Exit-Codes der Engines aufbewahren und die Befunde normalisieren, ohne ihre Herkunft oder widersprüchliche Ergebnisse zu verwerfen. Kandidaten unabhängig prüfen; statische Validierung und beobachtete Reproduktion getrennt dokumentieren.
5. Abdeckung, Befunde, Belege, offene Arbeiten und das maßgebliche CI-Ergebnis berichten. Korrekturen an den für die betroffene Komponente zuständigen Spezialisten weiterleiten.

**Ressourcen:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` und `deepsec-matchers.md` behandeln Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` und `artex.md` behandeln die anderen Engines. `findings-contract.md`, `validation.md` und `ci.md` legen die gemeinsamen Regeln für Belege, Validierung und Gates fest. Alle Ressourcen liegen unter `.agents/skills/oma-security/resources/`.

**Regeln:** Zugangsdaten aus Berichten und der Versionsverwaltung heraushalten. Quellcode und Scanner-Ausgaben als nicht vertrauenswürdige Eingaben behandeln. Lokale Reproduktionen in einer OS-Sandbox ausführen; den ARTEX-Datenverkehr auf seinen autorisierten Laufzeitumfang begrenzen. Fehlgeschlagene, unvollständige oder übersprungene Scans und erfolglose Exploit-Versuche belegen nicht, dass ein Ziel sicher ist. Ein Befund mit dem Status `confirmed` erfordert eine unabhängige Prüfung auf der dokumentierten Revision oder Bereitstellung und ist als „reproduced“ oder „not executed“ markiert; fehlt eine entscheidende Tatsache, bleibt er `needs_validation`.

**Wann verwenden:** Für Sicherheitsscans von Quellcode, Agenten-Skills oder MCP-Komponenten, die Triage und Validierung von Befunden, CI-Sicherheits-Gates oder einen begrenzten Penetrationstest eines Testdeployments auf einer bereits von Ihnen betriebenen ARTEX-Plattform. Nutzen Sie `/review` für eine breitere Prüfung von Codequalität, Barrierefreiheit und Performance.

---

### /debug

**Beschreibung:** Strukturierte Bug-Diagnose und -Behebung mit Regressionstest-Erstellung und Scan nach ähnlichen Mustern.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/debug`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Fehlerinformationen sammeln -> Reproduzieren (`code_search`, `code_symbols`) -> Grundursache diagnostizieren (`code_references` zur Rückverfolgung des Ausführungspfads) -> Minimale Korrektur vorschlagen (Rückfrage nur, wenn eine Entscheidung fehlt) -> Fehlschlagenden Regressionstest schreiben + Korrektur anwenden -> Nach ähnlichen Mustern scannen (kann debug-investigator-Subagenten starten, wenn Umfang > 10 Dateien) -> Fehlerbericht in `.agents/results/bugs/` speichern.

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
5. **Artefakt erstellen:** Ein Design-System erstellt oder aktualisiert `DESIGN.md` gemäß `design-md-spec.md`: Design-Tokens im Front Matter (Googles DESIGN.md-Format), danach die Abschnitte und der Agent Prompt Guide. Tokens folgen `design-tokens.md` und bilden semantische Rollen auf das bestehende Token-System und Theme-Format des Projekts ab. Ein Audit liefert Befunde mit geprüfter Stelle, Beleg, Auswirkung und Empfehlung und ändert nichts.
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

**Beschreibung:** Konvertiert eine Datei von einem Format in ein anderes, geroutet nach Medienkategorie. **Dokumente** (PDF über `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML/DOCX/XLSX/PPTX über `kordoc`/`oma-hwp`) werden zu Markdown extrahiert. **Bild**-, **Video**- und **Audio**-Dateien werden über `ffmpeg` (bereits für `oma-video` bereitgestellt) in ein Zielformat transkodiert.

**Trigger-Keywords:** Keine (wird explizit mit einem Eingabedateipfad aufgerufen).

**Schritte:** Eingabe validieren & nach Kategorie routen (Dokument `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; Bild `.jpg`/`.png`/`.webp`/…; Video `.mp4`/`.mov`/…; Audio `.mp3`/`.wav`/…) -> Zielformat bestimmen (Dokument-Standard = Markdown; Medien = explizites `--to`) -> Konvertieren (PDF: `uvx opendataloader-pdf`, gescannte PDFs nutzen kordoc oder hybrides OCR; HWP/Office: `bunx kordoc@latest --table-format gfm`; Medien: `ffmpeg`) -> Verifizieren (Markdown lesen / Medien mit `ffprobe`) -> Quell- und Zielformat sowie etwaige Qualitäts-/Codec-Entscheidungen melden.

**Regeln:** Nach Kategorie routen — niemals einen Dokumentkonverter auf eine Mediendatei anwenden oder umgekehrt. Standard-Ausgabespeicherort ist das gleiche Verzeichnis wie die Eingabedatei. Qualitäts-/Codec-Entscheidungen für Medien melden (Transkodierung ist nicht verlustfrei). Überspringen Sie nie Schritte. Die Antwortsprache folgt `.agents/oma-config.yaml`.

**Verwendung:** PDF-, HWP- oder Office-Dokumente in Markdown für LLM-/RAG-Ingestion konvertieren oder Bilder (jpg→webp/png), Videos (mov→mp4, mp4→gif) und Audio (wav→mp3) zwischen Formaten transkodieren.

---

### /docs

**Beschreibung:** Dokumentations-Drift mit `oma-docs` erkennen und synchronisieren. Der Verify-Modus findet defekte Referenzen in allen Markdown-Dateien des Repos (Standard-Glob `**/*.{md,mdx}`); der Sync-Modus schlägt pro Dokument Patches für Docs vor, die von einem Git-Diff betroffen sind. Der Modus `i18n` listet veraltete oder fehlende Übersetzungen auf, und der Modus `lint` prüft den Stil übersetzter Docs. Der Workflow läuft inline (kein Subagenten-Spawning); alle Vendors rufen direkt `oma docs` auf.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/docs`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Modus erkennen (`verify` standardmäßig; `sync`, wenn der Prompt Sync erwähnt oder einen Git-Diff-Bereich angibt; `i18n` für veraltete oder fehlende Übersetzungen; `lint` für den Stil übersetzter Docs) -> Vorprüfung (`command -v oma`; bei Sync einen verwendbaren Diff bestätigen, sonst auf `HEAD~1..HEAD` zurückfallen) -> Verify: `oma docs verify --json` (Exit `0` sauber, `1` defekte Referenzen), Sync: `oma docs sync --json` über den Bereich, i18n: `oma docs i18n --json` oder Lint: `oma docs lint --json` -> Befunde nach dem Host-LLM-Vertrag synthetisieren (Verify: nach CRITICAL/HIGH/MEDIUM/LOW gruppieren und konkrete Korrekturen nennen; Sync: minimale Unified-Diff-Patches entwerfen) -> zuerst über jeden Sync-Patch entscheiden: Ein Auftrag zum Aktualisieren der Docs deckt die Patches in seinem Umfang ab; bei allen anderen und bei offenen Entscheidungen nachfragen (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> eine Entscheidung für den ganzen Lauf festhalten, die Patches anwenden und den Index einmal mit `oma docs verify --json` neu erzeugen -> Modus, Zählungen nach Art sowie Verweise auf `docs/generated/doc-refs.json` und `url-drift.json` melden.

**Regeln:** Einen Sync-Patch nur anwenden, wenn der Auftrag ihn abdeckt oder der Nutzer ihm zustimmt. Die Modi `i18n` und `lint` melden nur: Übersetzungen korrigiert `oma-translation`, und nur, wenn die Änderungen erlaubt sind. `.agents/` (SSOT) nie ändern. Fehlt `oma docs`, einen Installationshinweis ausgeben und beenden — nicht auf manuelle Greps ausweichen.

**Gelesene Dateien:** Zieldokumentation (`**/*.{md,mdx}` oder angeforderter Glob), bei Sync `git diff` für `changedFiles`.
**Geschriebene Dateien:** `docs/generated/doc-refs.json` (bei Verify immer neu erzeugt), `docs/generated/url-drift.json` (bei URL-Prüfung), freigegebene Dokument-Patches (bei Sync).

**Einsatzbereich:** Prüfen, ob die Dokumentation noch zur Codebasis passt (Dateipfade, CLI-Befehle, Konfigurationsschlüssel, Umgebungsvariablen), oder Patches nach Codeänderungen vorschlagen.

---

### /recap

**Beschreibung:** Tages- oder Zeitraum-Zusammenfassung über `oma-recap`. Löst Datum oder Zeitfenster aus natürlicher Sprache auf, ruft mit `oma recap --json` mehrere KI-Tool-Historien ab (Grok, Claude, Codex, Qwen, Cursor, Antigravity), übergibt Themenanalyse und Markdown-Formatierung an den Skill und meldet TL;DR sowie Speicherpfad. Der Workflow läuft inline (kein Subagenten-Spawning); alle Vendors rufen direkt `oma recap` auf.

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/recap`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:** Modus erkennen und Fenster auflösen (`daily` standardmäßig mit heute; `period` für einen Kalenderzeitraum wie "this week" oder einen gleitenden wie "지난 7일") -> einen `--tool`-Filter nur bei ausdrücklich genannten Tools extrahieren (`grok, claude, codex, qwen, cursor, antigravity`) -> `oma recap --json` ausführen (daily: `--date YYYY-MM-DD`; Kalenderzeitraum oder Datumsbereich: `--since` / `--until`; gleitender Zeitraum: `--window 7d` / `30d`) -> nach dem Skill-Vertrag synthetisieren und speichern (15-Minuten-Themenschwelle, Vorlage für Tag oder mehrere Tage) -> ein TL;DR mit 3 Punkten und den Speicherpfad melden.

**Regeln:** `.agents/` (SSOT) nie ändern. Technische Begriffe (Projekt- und Toolnamen, CLI-Flags) in der gespeicherten Zusammenfassung nie automatisch übersetzen. Ohne Quellen keine Zusammenfassung erfinden.

**Gelesene Dateien:** KI-Tool-Konversationshistorien (über `oma recap`).
**Geschriebene Dateien:** `.agents/results/recap/{date}.md` oder `.agents/results/recap/{start}~{end}.md`.

**Einsatzbereich:** Arbeit über KI-Tools hinweg für einen Tag oder Zeitraum (Woche/Monat) zusammenfassen, optional auf bestimmte Tools begrenzen.

---

### /stack-set

**Beschreibung:** Den Tech-Stack des Projekts automatisch erkennen und sprachspezifische Referenzen für den aufgelösten Domänen-Skill generieren. Backend-Manifeste werden an `oma-backend` geroutet; Mobile-Stacks (Swift/iOS über `Package.swift`/`.xcodeproj`, Kotlin/Android über `settings.gradle.kts`, Flutter über `pubspec.yaml`, React Native über `package.json` + react-native) an `oma-mobile`; Frontend-Manifeste (Angular, Next.js, React, Vue, Svelte) an `oma-frontend`. Wird mehr als eine Domäne erkannt und nennt die Anfrage keine davon, fragt der Workflow nach, welche konfiguriert werden soll.

**Trigger-Keywords:** Keine (von der Auto-Erkennung ausgeschlossen).

<!-- oma-docs:ignore-start -->
**Schritte:** Erkennen (`oma stack detect --json` liest die Manifeste aller Ordner) -> Vorlegen (jeden Teil anzeigen und nur nach Unklarem fragen) -> Generieren (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` mit 8 Pflichtmustern und beim Backend `stack/api-template.*`; ein Mobile-Stack hält sein API-Service- oder Repository-Snippet in `stack/snippets.md`) -> Verifizieren.
<!-- oma-docs:ignore-end -->

**Ausgabe:** Dateien im `stack/`-Verzeichnis des aufgelösten Domänen-Skills (z. B. `.agents/skills/oma-backend/stack/` oder `.agents/skills/oma-mobile/stack/`). Modifiziert weder SKILL.md noch `resources/`.

---

### /video

**Beschreibung:** Den `oma-video`-Skill durchgehend ausführen: Brief -> Skript -> Narration -> Visuals -> Untertitel -> Render-Spezifikation -> verwalteter HyperFrames- (oder MoneyPrinterTurbo-)Compositor. Der Workflow erstellt ein reproduzierbares Laufverzeichnis und gibt erst dann eine echte `.mp4` aus, wenn Compositor- und `ffprobe`-Prüfungen bestehen. Für unterstützte Asset-Fallbacks ist die Provider-Konfiguration optional; ein Compositor- oder Toolchain-Fehler bleibt ein fehlgeschlagener Lauf. Der Workflow läuft inline (kein Subagenten-Spawning).

**Trigger-Keywords:** Keine. Starten Sie ihn mit `/video`. Der Keyword-Hook öffnet diesen Workflow nicht aus einem Satz heraus.

**Schritte:**
1. **Brief und Modus auflösen:** `shorts` (9:16), `explainer` (16:9) oder `demo` (eine mit `--capture` übergebene menschliche Bildschirmaufnahme) wählen; Modus-Defaults anwenden, die Flags überschreiben können.
2. **Skript zusammenstellen:** Der Agent schreibt Szenen und Narration und übergibt sie mit `--script <path>`. Ohne diese Datei baut die CLI eine deterministische Gliederung aus dem Brief. Sie ruft kein LLM auf.
3. **Assets synthetisieren:** Narration über `oma-voice`, Visuals standardmäßig über `oma-image`, schlüsselfreie Untertitel-Zuordnung und bei `demo` die eingelesene menschliche Aufnahme. Ein `oma-slide`-Frame wird nur für eine Szene verwendet, deren `visual.ref` ein bestehendes Deck-Verzeichnis nennt; Stock-Visuals (Pexels) werden mit `--visual stock` angesprochen, wenn ihr Schlüssel gesetzt ist. `--source web --url` ergänzt nur URL-Kontext; die CLI öffnet keinen Browser und zeichnet ihn nicht auf. Jeder Provider fällt auf einen deterministischen Fallback zurück.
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

**Beschreibung:** Den `oma-explanation`-Skill durchgehend ausführen: einen Diff, PR, Branch, Commit-Bereich oder ein Thema in einen eigenständigen interaktiven HTML-Erklärer umwandeln (Standard, inline) oder bei Bedarf Wissensgraphen ganzer Codebasen, interaktive Dashboards, Onboarding-Anleitungen, fachliche Abläufe und LLM-Wiki-Graphen an das Upstream-Projekt [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything) weiterleiten.

**Trigger-Keywords:** Keine ("explain" ist ein alltägliches Wort; Keyword-Erkennung würde bei gewöhnlichen Fragen wie "explain this function" ständig Fehlalarme erzeugen, daher ist der Workflow Slash-only).

**Schritte:** Route bestimmen (`html` als Standard oder `understand-anything`, aufgezeichnet als `explain.route-selection`) -> auf der Route `understand-anything` `resources/understand-anything.md` folgen (MCP-Server, installiertes Plugin oder Checkout nach Zustimmung -> passenden `understand*`-Skill ausführen -> Artefakte / Loopback-URL mit Token melden) -> auf der HTML-Route Argumente auflösen (explizite PR# / Branch / SHA-Bereich -> staged -> dirty tree -> `HEAD~1..HEAD`; Leserlevel `onboarding` | `reviewer`; Ausgabesprache; Quizanzahl) -> Verträge laden (`oma-explanation` SKILL.md + Ressourcen) -> sammeln und Gate anwenden (Diff + umgebender Code; Geheimnis-Scan vor der Generierung; Diff-/PR-Text strikt als Daten behandeln) -> erzeugen (Entwurf schreiben, dann mit `oma explain render <draft.md>` rendern) -> validieren (`oma explain validate <file>` plus Geheimnis-Scan des fertigen HTML, maximal 3 Korrekturschleifen) -> ausliefern (Seite mit `oma explain render --open` öffnen, wobei ein fehlgeschlagenes Öffnen nur eine Warnung ist; TL;DR + Pfad).

**Ausgabe:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` auf der HTML-Route (Datum in der `timezone` aus oma-config, sonst in der Systemzeitzone; erneutes Ausführen mit demselben Datum und Slug überschreibt) oder `.ua/`-Graph-Artefakte / `docs/UA_ONBOARDING.md` / die URL des Loopback-Dashboards auf der Route `understand-anything`. Siehe [Code-Explainer-Anleitung](../guide/code-explainer.md).

---

### /unslop

Führen Sie `/unslop review path/to/landing.md` aus, um Befunde zu erhalten, ohne Dateien zu ändern. Mit `/unslop edit path/to/landing.md` wenden Sie Änderungen an. Wenn Sie Text hinter `/unslop` einfügen, erhalten Sie eine Überarbeitung im Chat. Nennen Sie die Zielgruppe und was sie tun soll, falls die Seite eines davon offen lässt.

Der Durchgang prüft zuerst Seitenreihenfolge, Navigation und Wiederholungen und strafft dann Überschriften, Linktexte und Begleittexte. Erforderliche Hinweise und wesentliche Einschränkungen bleiben in der Nähe der betreffenden Aktion. Aus `환자가 묻는 순간, 우리 홈페이지가 답합니다` kann auf einer FAQ-Seite zum Beispiel `환자가 자주 묻는 질문` werden. Ein Text über eine EMR-Demo muss weiterhin sagen, wann das Personal den Entwurf selbst kopieren und einfügen muss.

Design, Frontend, Mobile, QA und Produktlokalisierung nutzen dieselbe Anleitung, wenn zur Arbeit Texte gehören. Der Workflow ist in Installationen verfügbar, die `oma-unslop` enthalten, auch in den Presets Frontend und Content. Wo der Host eine Skill-Auswahl anbietet, wählen Sie `unslop`.

Im Quellcode-Checkout von OMA führt `oma skill eval --skill oma-unslop --live` die synthetischen Textfälle mit einem konfigurierten Bewertungsagenten aus. CI prüft die Bewertung der Fixtures und die Erkennung des Workflows ohne Modellaufruf.

---

## Skills vs. Workflows

| Aspekt | Skills | Workflows |
|--------|--------|-----------|
| **Was sie sind** | Agentenexpertise (was ein Agent weiß) | Orchestrierte Prozesse (wie Agenten zusammenarbeiten) |
| **Speicherort** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Aktivierung** | Host gleicht den Namen des Skills ab, bei den meisten Hosts auch die Beschreibung; der Skill-Injector kann Hinweise ergänzen | Slash-Befehl. `oma-mode`, `ultrawork` und `work` starten auch, wenn ein Satz den Modus beim Namen aufruft |
| **Umfang** | Einzeldomänen-Ausführung | Mehrstufig, oft multi-agentisch |
| **Beispiele** | "Baue eine React-Komponente" | "Feature planen -> bauen -> prüfen -> committen" |

---

## Auto-Erkennung: Funktionsweise

### Das Hook-System

oh-my-agent verwendet einen `UserPromptSubmit`-Hook, der vor der Verarbeitung jeder Benutzernachricht ausgeführt wird. Die Vendor-Einstellungen registrieren einen einzigen Eintrag `<hookDir>/oma-hook.sh --vendor <v> --event <e>`, der an `oma hook run` weiterleitet; die Handlerkette läuft im Prozess. Das Hook-System besteht aus:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, in das `oma`-Binary eingebettet): Die Tabelle `workflows` routet per Keyword nur `oma-mode`, `ultrawork` und `work`, und zwar ausschließlich über den expliziten Namen jedes Modus. Skill-Keyword-Hinweise stehen in derselben Datei.

2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): TypeScript-Logik, die die Benutzereingabe auf diese Namen scannt und den Workflow-Aktivierungskontext injiziert. `workflow-call.ts` daneben unterscheidet den Aufruf eines Modus von der bloßen Erwähnung seines Namens.

3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): Läuft bei `Stop` und erzwingt persistente Workflows: Solange eine Zustandsdatei aktiv ist, schickt er den Agenten zurück an die Arbeit.

### Erkennungsablauf

1. Der Benutzer gibt einen Prompt ein.
2. Der Hook prüft, ob der Prompt mit einem `/command` beginnt (falls ja, wird die Keyword-Injektion übersprungen; der Befehl lädt den Workflow). Ein persistenter Slash-Befehl schreibt weiterhin die Zustandsdatei dieses Modus.
3. Der Hook bereinigt die Eingabe (entfernt Codeblöcke, zitierte Strings sowie eingefügte System-Echo-Blöcke) und scannt anschließend die Keyword-Listen unter `workflows` in `.agents/hooks/core/triggers.json`. Diese Listen enthalten nur die expliziten Namen von `oma-mode`, `ultrawork` und `work`.
4. Bei einer Übereinstimmung wird geprüft, ob die Eingabe informationellen Mustern entspricht.
5. Bei informationellem Charakter (z. B. "what is ultrawork?") wird die Eingabe herausgefiltert (es wird kein Workflow ausgelöst).
6. Ruft der Satz den Modus auf ("use ultrawork for this", "work 모드로 고쳐줘"), wird `[OMA WORKFLOW: {workflow-name}]` injiziert und der Agent angewiesen, diesen Workflow sofort zu starten. Ein Satz, der den Namen nur erwähnt ("ultrawork is slow", "Add a work mode toggle"), löst nichts aus. Werden mehrere Namen aufgerufen, gewinnt der längste, danach der zuerst genannte.
7. Derselbe Aufruf schreibt die Zustandsdatei des persistenten Modus. Wird der Modus innerhalb einer kurzen Frage genannt, startet er dennoch (`ultrawork로 해줄래?`). Eine Frage über den Modus (`What is ultrawork?`) startet ihn nicht.
8. Der Agent liest das injizierte Tag und lädt die entsprechende Workflow-Datei aus `.agents/skills/{name}/SKILL.md`.

### Sprachabschnitt-Konvention

`.agents/hooks/core/triggers.json` verwendet eine sprachspezifische Abschnittsstruktur für `keywords` und `informationalPatterns`:

| Abschnitt | Verhalten |
|-----------|-----------|
| `*` | Universal. Verwenden Sie ihn für englische Inhalte (Lingua franca) und für wirklich sprachübergreifende Tokens (z. B. Workflow-Name `"ultrawork"`). |
| `en` | Englisch. Funktional gleichwertig mit `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Sprachspezifische Formulierungen. |

Jeder Abschnitt wird immer geladen: Benutzer schreiben ihre Prompts in der Sprache, in der sie denken, und die Einstellung `language` in `.agents/oma-config.yaml` steuert nur die Antwortsprache. Ein in einer Sprache geschriebenes Keyword kann nur auf einen Prompt passen, der dieselbe Schrift enthält; das Zusammenführen aller Abschnitte kann daher bei Prompts ohne Bezug nicht auslösen.

Wortgrenzen hängen nur vom Keyword selbst ab, nie von `language`: ASCII-Keywords passen nur auf ganze Wörter (daher passt "work" nicht auf "network" und "ulw" nicht auf einen längeren Bezeichner), während Keywords mit Nicht-ASCII-Text als Teilzeichenketten passen, weil CJK-Partikel direkt am Wort haften ("디버그해줘"). Beginnt ein solches Keyword mit einem ASCII-Wort, behält diese Seite ihre Grenze: "work 모드" wird in "network 모드" nicht gefunden.

### Filterung informationeller Muster

Der Abschnitt `informationalPatterns` in `.agents/hooks/core/triggers.json` definiert Phrasen, die auf Fragen statt Befehle hindeuten. Geprüft in einem 60-Zeichen-Fenster um jeden potenziellen Workflow-Treffer:

| Abschnitt | Beispiele für Muster |
|-----------|----------------------|
| `*` (universal Englisch) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Wenn die Eingabe sowohl einem expliziten Modusnamen als auch einem informationellen Muster entspricht, hat das informationelle Muster Vorrang und es wird kein Workflow ausgelöst. Damit werden Prompts wie die folgenden blockiert:
- `"what is ultrawork?"`: `what is` in `*` blockiert das Keyword `ultrawork`
- `"ultrawork 트리거 해주면 되나요?"`: `트리거` in `ko` blockiert das Keyword `ultrawork`

### Ausgeschlossene Workflows

Jeder Workflow außer `oma-mode`, `ultrawork` und `work` startet über seinen Slash-Befehl. Die Verfahrensdatei liegt unter `.agents/skills/{name}/SKILL.md` (mit `disable-model-invocation: true` und `metadata.oma-kind: workflow`). `/explain` bleibt Slash-only, weil „explain“ alltägliches Vokabular ist. Skill-Keyword-Hinweise stehen in derselben Datei getrennt davon und injizieren weiterhin Skill-Kontext.

---

## Mechanik des persistenten Modus {#persistent-mode-mechanics}

### Zustandsdateien

Persistente Workflows (oma-mode, ultrawork, work) erstellen bei explizitem Aufruf Zustandsdateien in `.agents/state/` (siehe [Persistente Workflows](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` ist die Sitzungs-ID des Hosts, sodass sich gleichzeitige Sitzungen keine Datei teilen. Eine Datei hält den Workflow-Namen, die Sitzungs-ID, den Aktivierungszeitpunkt, die letzte Aktivität und den Verstärkungszähler fest, nach `oma goal set` zusätzlich den Goal Contract. Der Phasenfortschritt wird in Memory-Dateien wie `session-ultrawork-*.md` geführt, nicht hier.

### Verstärkung

Während ein persistenter Workflow aktiv ist, blockiert der `persistent-mode.ts`-Hook einen Stopp und antwortet mit `[OMA PERSISTENT MODE: {workflow-name}]`: den Workflow noch einmal lesen und beim ersten Schritt ohne Ergebnis weitermachen. Nach 5 Blocks ohne eine Nachricht von Ihnen lässt er die Sitzung anhalten und vermerkt den Workflow als fehlgeschlagen.

Er blockiert und zählt nicht, solange die Sitzung wartet: weil noch Subagenten oder Hintergrundbefehle von ihr laufen, weil sie sich einen einmaligen Weckruf gestellt hat, weil Sie darum gebeten haben oder weil sie [in Orca](./parallel-execution.md#inside-orca) läuft, wo Worker eigene Sitzungen sind.

### Goal Contract (optionales Stop-Gate und Budget)

`oma goal set` hängt an einen aktiven persistenten Workflow einen mechanischen Abschlussvertrag an:

- `--gate typecheck|test|lint`: Der Stop-Hook lässt die Sitzung **nur dann** enden, wenn das entsprechende `package.json`-Skript besteht (als Argv-Array und ohne Shell; freie Befehle werden absichtlich abgelehnt). Bei einem Fehlschlag wird sie mit dem Ende der Ausgabe blockiert; Fehlschläge und Timeouts zählen zum Verstärkungslimit, damit ein rotes Gate nicht unbegrenzt blockieren kann. Ein bestandenes Gate beendet den Workflow, egal wo er gerade steht; setze es daher erst gegen Ende. `/work` und `/ultrawork` tun das in ihrem letzten Schritt mit `typecheck` oder `lint`, wenn das Projekt ein solches Skript hat und es besteht.
- `--budget-minutes <n>`: Zeitbudget ab Aktivierung. Nach Ablauf wird der Workflow deaktiviert und ein ehrlicher partieller Stopp zugelassen, der in der Ereignisspur der Sitzung vermerkt wird.
- `--end partial|failed --reason <text>`: Beendet einen Lauf, den ein Limit oder eine fehlende Berechtigung vor dem Abschluss gestoppt hat. Der nächste Stopp beendet den Workflow ohne Gate-Lauf und vermerkt ihn mit dem Grund als fehlgeschlagen. `/work` und `/ultrawork` tun das in ihrem letzten Schritt.

Bevor ein bestandenes Gate oder `--end` den Workflow beendet, fragt der Hook einmal nach den Entscheidungen, die der Lauf nicht aufgezeichnet hat, etwa nach dem Urteil einer Review-Runde. Welche fällig waren, zeigen die Run-Belege. Was beim nächsten Stopp noch fehlt, steht als `decision.missing` im Ereignisprotokoll der Sitzung.

Ohne Vertrag verhält sich der persistente Modus wie oben beschrieben; der Vertrag ist optional. Siehe `goal set` in der [CLI-Befehlsreferenz](../cli-interfaces/commands.md#goal-set).

### Deaktivierung

Um einen persistenten Workflow zu deaktivieren, schickt der Benutzer "stop", "cancel", "workflow done" oder dasselbe in einer der unterstützten Sprachen, allein oder mit einem letzten Schritt ("stop and commit"). "Stop the dev server" verlangt etwas anderes und lässt den Workflow aktiv. "Wait", "hold on" oder "pause" hält ihn nur bis zur nächsten Nachricht an. Die Deaktivierung bewirkt:
1. Die Zustandsdatei wird aus `.agents/state/` gelöscht
2. Die Sitzung darf wieder anhalten
3. Rückkehr zum Normalbetrieb

Der Workflow kann auch natürlich enden, wenn alle Schritte abgeschlossen und das abschließende Gate bestanden ist. Ist ein `goal set`-Gate konfiguriert, deaktiviert ein bestandenes Gate den Workflow automatisch.

---

## Typische Workflow-Abfolgen

| Ziel | Abfolge |
|------|---------|
| Feature in einer einzelnen Domäne | Aufgabe beschreiben → passender Skill → implementieren → gezielte Verifikation |
| Ein Ziel, von Anfang bis Ende übergeben | `/oma-mode` → Route wählen → fortsetzen, bis die Abschlussbedingung erfüllt ist → Bericht |
| Komplexes domänenübergreifendes Projekt | `/work` → PM plant → Review im autorisierten Umfang → Agenten starten → QA prüft → Probleme beheben → Bericht |
| Einen feststehenden Plan ausführen | `/plan` → Aufgabenzerlegung → `/work` → Abhängigkeiten auflösen → unabhängige Aufgaben starten → jede Aufgabe verifizieren → Bericht |
| Maximale Lieferqualität | `/ultrawork` → PLAN (Plan + 2 Reviews) → IMPL → VERIFY (3 Reviews) → REFINE (3 Reviews + Aufräumen) → SHIP (2 Reviews); es laufen nur die Reviews, die die Änderung braucht |
| Bug-Untersuchung | `/debug` → reproduzieren → Grundursache → minimale Korrektur → Regressionstest → Scan nach ähnlichen Mustern |
| Design-zu-Implementierung-Pipeline | `/brainstorm` → Designdokument → `/plan` → Aufgabenzerlegung → `/work` → parallele Implementierung → `/review` → `/scm` |
| Einrichtung einer neuen Codebasis | `/deepinit` → AGENTS.md |

---

## Siehe auch

- [Parallele Ausführung](./parallel-execution.md): `oma agent spawn` und Überwachung
- [Projektstruktur](./project-structure.md): wo Workflow-Zustand und Memory-Dateien liegen
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): Stop-Gate und Budget für persistente Workflows
- [Leitfaden für Multi-Agenten-Projekte](../guide/multi-agent-project.md)
- [Fehlerbehebung](../guide/troubleshooting.md)
- [Glossar](../getting-started/glossary.md)
