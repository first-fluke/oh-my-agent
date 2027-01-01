---
title: "Anleitung: Agentenergebnisse und Fortsetzen"
sidebar_label: Ergebnisse und Fortsetzen
description: Agentenarbeit mit überprüfbaren Claims protokollieren, automatische Rechecks verstehen, geänderte gelieferte Dateien wiederherstellen und unvollständige Sitzungen fortsetzen.
---

# Agentenergebnisse und Fortsetzen

OMA behandelt ein Agentenergebnis als Belegdatensatz, nicht nur als Prozess-Exit-Code. Ein Laufdatensatz speichert Aufgaben- und Sitzungs-IDs, Arbeitsbaum-Hashes, Prüfbelege, geänderte Dateien, offene Punkte (`unresolved`), Hinweise (`notes`) und Hashes der gelieferten Dateien.

Verwenden Sie diesen Lebenszyklus direkt für native Agenten. Workflows und `oma agent spawn` legen dieselben Datensätze an und überlassen den Abschluss dem übergeordneten Prozess. Definitionen finden Sie im Glossar unter [Laufdatensatz und Ergebnisdeklaration](../getting-started/glossary.md#run-record-and-claim), [Recheck](../getting-started/glossary.md#recheck) und [Plan](../getting-started/glossary.md#plan).

## Wenn eine Aufgabe nicht angenommen wird {#when-a-task-is-not-accepted}

Führen Sie zuerst `oma agent resume SESSION_ID --dry-run` aus. Der Befehl startet nichts, ändert nichts und gibt für jede Aufgabe der Sitzung einen Status und einen Grund aus. Daran erkennen Sie den nächsten Schritt:

| Status und Grund | Bedeutung | Nächster Schritt |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Eine Prüfung lief noch nicht, eine Datei oder Abhängigkeit hat sich danach geändert, oder sie ist nur in der Sitzung eines Agenten fehlgeschlagen | `oma agent resume SESSION_ID --no-agents` ausführen. OMA führt die Prüfungen aus; bestehen sie, gilt der Claim |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Eine andere Aufgabe ist nicht fertig und hat eine Datei geändert, die diese Aufgabe geliefert hat | `oma agent resume SESSION_ID` ausführen. Zuerst startet ein Agent für jene Aufgabe. Diese hier gilt wieder, sobald der neue Claim die Datei nennt |
| `ready`, `due: "agent"` | Die Arbeit ist nicht fertig: eine Prüfung schlägt fehl, `unresolved` nennt einen offenen Punkt, oder der Agent endete mit einem Fehler | Selbst beheben oder `oma agent resume SESSION_ID` ausführen, um einen Agenten zu starten |
| `ready` oder `blocked`, `... If something else than the files is the reason, ...` | Eine Prüfung ist fehlgeschlagen, und seitdem hat sich nichts geändert. Die Arbeit kann falsch sein, aber die Ursache kann auch eine Sandbox, eine alte Anmeldung oder ein ausgefallener Dienst sein | Wenn es nicht an der Arbeit liegt, beheben Sie die Ursache und [führen Sie die Prüfung erneut aus](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | Die Arbeit ist nicht fertig, und OMA darf keinen Agenten starten, weil die Richtlinie `manual` (Standard) ist. Der Rest des Grundes nennt die Ursache | Selbst beheben oder einen neuen Lauf beginnen |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | Die Prüfungen bestehen, aber eine gelieferte Datei hat sich geändert, und kein späterer Claim nennt sie in diesem Zustand | [Datei wiederherstellen oder neuen Inhalt deklarieren](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | Die Prüfungen bestehen, aber dem Claim fehlt eine erforderliche Entscheidung, ein Feld oder eine gelieferte Datei | Einen neuen Lauf mit korrigiertem Claim beginnen |
| `blocked`, `A dependency is blocked, failed or still running` | Diese Aufgabe wartet auf eine andere | Zuerst jene Aufgabe abschließen |
| `blocked`, `TASK has to be settled first, because ...` | Jene Aufgabe hat eine Datei geändert, die diese Aufgabe geliefert hat. Sie ist nicht fertig, und OMA darf dafür keinen Agenten starten | [Jene Aufgabe zuerst abschließen](#files-that-several-tasks-write). Datei nur wiederherstellen, wenn niemand daran weiterarbeitet |
| `blocked`, `Attempt limit reached` | Die Versuche des Plans sind aufgebraucht; ein neuer Lauf ist nicht möglich | Selbst beheben |
| `running`, aber niemand arbeitet daran | Ein nativer Lauf wurde nicht beendet | Mit einem Claim beenden, der `partial` oder `failed` angibt |

**Um das Problem selbst zu beheben**, ändern Sie die Dateien und führen `oma agent resume SESSION_ID --no-agents` aus. OMA führt die Prüfung erneut aus, weil sich eine Datei geändert hat; besteht sie, gilt der alte Claim weiter. Dafür sind weder ein neuer Claim noch ein neuer Lauf oder ein weiterer Versuch nötig, und es funktioniert auch bei `retry_policy: "manual"`.

**Führen Sie eine fehlgeschlagene Prüfung erneut aus**, wenn die Dateien stimmen und etwas anderes die Ursache war, etwa eine Sandbox ohne Netzwerk oder ein ausgefallener Dienst. Beheben Sie das und führen Sie `oma agent resume SESSION_ID --no-agents --rerun-failed` aus. Auch das braucht weder einen neuen Claim noch einen neuen Lauf oder einen weiteren Versuch.

**Beginnen Sie einen neuen Lauf**, wenn keines von beidem helfen kann. Ein beendeter Lauf behält seinen Claim. Ein neuer Lauf ist daher nötig, wenn ein offener Punkt geklärt ist oder nur ein Hinweis war (schreiben Sie ihn diesmal in `notes`), oder wenn eine erforderliche Entscheidung fehlt.

Nur eine Sitzung mit Plan kann fortgesetzt werden. Ohne Plan steht der Grund unter `unresolved` in der Ausgabe von `finish`.

## Lebenszyklus im Überblick

| Schritt | Befehl | Speichert | Behalten |
| --- | --- | --- | --- |
| 1. Vertrag | `.agents/results/plan-SESSION_ID.json` bearbeiten | `acceptance_criteria` und `required_checks` der Aufgabe | Sitzungs-ID, Aufgaben-ID |
| 2. Starten | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Laufdatensatz mit Status `running` | `runId`, `claimPath` |
| 3. Kontext (optional) | `oma agent context AGENT --difficulty Medium` | Nichts | Prompt-Kontext |
| 4. Prüfen | `oma agent verify RUN_ID --required` | Einen Beleg pro Prüfung (JSON auf stdout, Prüfausgabe auf stderr) | Exit-Code |
| 5. Claim | JSON unter `claimPath` schreiben | Claim-Datei | Nichts |
| 6. Beenden | `oma agent finish RUN_ID CLAIM_PATH` | Den Claim, dann die fehlenden oder veralteten Prüfungen von OMA, dann den Endstatus | `status` |
| 7. Fortsetzen | `oma agent resume SESSION_ID --dry-run`, `--no-agents` oder ohne beides | Nichts bei `--dry-run`; sonst einen Fortschrittsbericht und die Entscheidungen | Status pro Aufgabe |

`oma agent spawn` übernimmt die Schritte 2 und 6: Der übergeordnete Prozess startet den Lauf und schließt ihn nach Ende des Kindprozesses einschließlich eines eventuellen Rechecks ab.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

Ein Claim kann auch direkt `partial`, `blocked` oder `failed` melden. `finish` stuft einen Claim niemals hoch, und ein Exit-Code ungleich 0 macht jeden Lauf zu `failed`. Mit `--no-recheck` endet ein Lauf ohne jeden Beleg als `partial`. Ein Lauf mit Belegen endet als `failed`, wenn eine festgelegte Prüfung fehlt, fehlgeschlagen ist oder älter als eine Änderung der Eingaben ist. Eine Änderung außerhalb der deklarierten `inputs` belässt ihn bei `completed` mit der Meldung `Nobody has checked this`.

## Nativen Lauf starten {#start-a-native-run}

Definieren Sie zuerst die Aufgabe sowie `acceptance_criteria` und `required_checks` in `.agents/results/plan-SESSION_ID.json`:

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Ersetzen Sie Aufgabe, Kriterium und Prüfung durch den tatsächlichen Abnahmevertrag des Projekts. Das optionale Feld `inputs` begrenzt das Hashing auf deklarierte projektrelative Dateien oder Ordner. Führen Sie alles auf, was die Prüfungen lesen, einschließlich Tests, Konfiguration und Abhängigkeitsdateien. Wenn Sie unsicher sind, lassen Sie `inputs` weg; dann zählt der gesamte Arbeitsbaum. Was Git in einem deklarierten Ordner ignoriert (etwa `__pycache__`), zählt nicht mit, es sei denn, Git ignoriert alles in diesem Ordner. Deklarieren Sie eine ignorierte Datei oder einen ignorierten Ordner ausdrücklich, wenn eine Prüfung davon abhängt.

Starten Sie den Lauf vom Projektstamm aus:

```bash
oma agent begin docs docs demo-1 --workspace .
```

Der Befehl gibt JSON mit einer erzeugten UUID `runId` und `claimPath` aus:

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` legt den Laufdatensatz unter `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` an und hält den Aufgabenvertrag fest. Wenn ein früherer Lauf bereits an derselben Aufgabe gearbeitet hat, gibt `begin` auf stderr aus, was jener Lauf offen gelassen hat.

## Kontext laden und Aufgabe ausführen

Laden Sie vor dem Bearbeiten vom Graphen ausgewählte Referenzen:

```bash
oma agent context docs --difficulty Medium
```

Die Schwierigkeit muss `Simple`, `Medium` oder `Complex` sein. Existiert kein graphbasierter Kontext, korrigieren Sie die Aufgabendefinition oder nutzen Sie den dokumentierten nativen Suchpfad des Projekts; erzeugen Sie keinen künstlichen Beleg.

Führen Sie die Aufgabe im von `begin` aufgezeichneten Arbeitsverzeichnis aus. Ändern Sie den Sitzungsplan während eines laufenden Durchlaufs nicht. Ändern sich Abnahmekriterien oder Pflichtprüfungen, aktualisieren Sie den Plan unter einer neuen Sitzungs-ID und starten Sie einen neuen Lauf.

## Verifikation aufzeichnen

Führen Sie alle im Abnahmevertrag festgelegten Prüfungen aus:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` gibt auf stdout nur JSON aus: ein Array von Belegen bei `--required` und `--affected`, einen einzelnen Beleg bei `-- <command>`. Die Ausgabe der Prüfungen geht auf stderr, sodass `oma agent verify RUN_ID --required | jq` funktioniert.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place` nennt den Agenten, in dessen Sitzung die Prüfung lief, zusammen mit den Zeichen seiner Sandbox, zum Beispiel `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. Der Beleg einer Prüfung, die Sie im eigenen Terminal ausführen, hat kein `place`.

Sie können auch jeden einzelnen Befehl aufzeichnen:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Er zählt nur dann für ein Kriterium, wenn Befehl und Ordner einer festgelegten Prüfung entsprechen. Ein anderer Befehl, der auf den aktuellen Dateien fehlschlägt, führt dazu, dass OMA den Claim ablehnt, selbst wenn alle festgelegten Prüfungen bestanden haben.

Verwenden Sie `--affected PATH...` nur, wenn der Graph für diese Pfade eine vollständige Testauswahl enthält. Prüfungen laufen pro Lauf nacheinander. Ein Exit-Code ungleich 0 gilt als fehlgeschlagene Prüfung. Ändert sich während oder nach einer Prüfung eine Datei, führt OMA die Prüfung erneut aus, bevor es den Claim annimmt.

## Claim schreiben und Lauf beenden

Für Aufgaben, die eine Architektur-, API- oder Migrationsentscheidung treffen, auf der spätere Arbeit aufbaut, deklarieren Sie vor dem Start `required_decisions` in der Aufgabe:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Lassen Sie dieses Feld weg, wenn eine Aufgabe einer bestehenden Entscheidung folgt. Vorgeschlagene Themen listet `oma state decisions list --agent db-engineer --json` auf.

Schreiben Sie die Claim-Datei:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` ist `completed`, `partial`, `blocked` oder `failed`.
- `changedFiles` nennt jede Datei, die Sie geändert, verschoben oder entfernt haben. OMA merkt sich ihre Hashes, um später zu erkennen, welcher Lauf für [eine Datei steht, die mehrere Aufgaben schreiben](#files-that-several-tasks-write).
- `unresolved` nennt, was der Aufgabe noch fehlt, etwa ein nicht erfülltes Kriterium oder ein Zweifel an der eigenen Arbeit. Jeder Eintrag in `unresolved` blockiert den Claim; melden Sie dann `partial`.
- `notes` nennt, was eine Person sonst wissen sollte, etwa einen unabhängigen Fehler auf `main` oder eine fremde Änderung. Hinweise blockieren nichts; `finish`, `resume` und `spawn` geben sie aus.
- Wenn eine Pflichtprüfung nicht laufen konnte oder nur wegen des Ortes fehlgeschlagen ist, an dem Sie arbeiten (kein Netzwerk, fehlendes Werkzeug, keine Anmeldung), melden Sie `completed` und vermerken dies in `notes`. OMA führt die Prüfung selbst aus. Läuft `finish` in derselben Sandbox, schlägt die Prüfung auch dort fehl, und der Lauf endet vorerst als `failed`. Die nächste Entscheidung [an einem anderen Ort](#run-a-failed-check-again---rerun-failed) führt sie noch einmal aus. Eine Prüfung, die wegen der Arbeit fehlschlägt, ist kein solcher Fall.
- `artifacts` listet reguläre Dateien mit ihrem Pfad ab dem Projektstamm. `finish` bewahrt eine Kopie jeder gelieferten Datei bis 10 MB neben den Laufdatensätzen auf.
- Verwenden Sie `verificationSkipped` nur für eine nicht ausführbare Prüfung; es überschreibt niemals eine fehlgeschlagene Prüfung.

Nehmen Sie wesentliche Entscheidungen in das optionale Array `decisions` auf:

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

Eine fehlende Pflichtentscheidung hält das Ergebnis bei `partial`, auch wenn alle Prüfungen bestehen. Entscheidungen einer anderen Aufgabe oder eines anderen Versuchs zählen nicht.

Beenden Sie einen nativen Lauf nach dem Schreiben des Claims:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Sie können `claimPath` aus `begin` oder einen anderen während des Laufs geschriebenen Dateinamen verwenden. `finish` lehnt zwei Arten von Dateien ab und lässt den Lauf offen:

- eine Datei, die vor Beginn des Laufs geschrieben wurde, und
- den `claimPath` eines anderen Laufs.

`finish` speichert zuerst den Claim und führt dann fehlende oder veraltete festgelegte Prüfungen aus. Unterbricht ein Zeitlimit `finish`, bleibt der Claim gespeichert und das nächste `oma agent resume` macht dort weiter. Während OMA diese Prüfungen ausführt, meldet `oma agent status` den Status `running`. Arbeitet gleichzeitig ein anderer Lauf im selben Ordner, überlässt `finish` Änderungen außerhalb der `inputs` dem nächsten `resume`. Dann kann ein Lauf `completed` enden und `resume` dennoch `ready` melden.

`finish` gibt den Laufdatensatz mit `checksRun` (Anzahl der von OMA selbst ausgeführten Prüfungen) und `changed` (Dateien, die sich seit den Prüfungen des Claims geändert haben) aus. Der Beleg einer solchen Prüfung trägt `"recheck": true`. `recheck` im Datensatz nennt, wann OMA den Claim angenommen hat, was offen war und welche Dateien sich geändert hatten:

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` endet nur dann mit Exit-Code `0`, wenn der Lauf `completed` abschließt.

`finish` verweigert den Abschluss eines von `oma agent spawn` gestarteten verwalteten Laufs; dieser gehört dem übergeordneten Prozess.

## Verhalten bei Spawn und nativen Läufen

`oma agent spawn` legt einen Lauf an, fügt die Laufkennung und Claim-Anweisungen in den Kind-Prompt ein, erfasst den Exit-Code des Kindes und führt nach dessen Ende fehlende oder veraltete festgelegte Prüfungen aus. Ein schreibgeschütztes Kind beendet seine letzte Nachricht mit einer Zeile `OMA_RESULT_JSON: {...}`; der übergeordnete Prozess speichert sie und legt den Rest als Bericht in `.agents/results/` ab. Schlägt ein gestarteter Agent fehl, steht das Ende seiner Ausgabe in `RUN_ID.output.txt` neben dem Laufdatensatz.

Menschenlesbare Berichte in `.agents/results/` und Notizen in `.agents/state/memories/` helfen bei der Nachverfolgung. Der Laufdatensatz in `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` ist der maßgebliche Beleg für Wiederverwendung und Fortsetzen. In einer selbst gestarteten Codex-Sitzung finden Sie unter [Codex-Berechtigungen](./codex-permissions.md) die Einstellung, damit Agenten unter `.agents/` schreiben dürfen.

## Sitzung prüfen und fortsetzen

Prüfen Sie zuerst ohne Ausführung, was OMA tun würde:

```bash
oma agent resume demo-1 --dry-run
```

Jede Aufgabe wird als `reused`, `ready`, `running` oder `blocked` eingestuft. Nachdem `resume` etwas ausgeführt hat, meldet es außerdem `completed` (gerade angenommen) und `failed` (auch der neue Agent lieferte keinen gültigen Beleg). Bei einer `ready`-Aufgabe zeigt `due`, ob sie auf `recheck` oder `agent` wartet:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Wichtige Regeln für `resume`:

- **Rechecks benötigen kein `retry_policy: "safe"` und verbrauchen keinen Versuch.** Eine Prüfung, die mehrere Aufgaben teilen, läuft pro Dateizustand nur einmal.
- **Auslöser eines Rechecks:** Eine festgelegte Prüfung lief noch nicht, sie ist nur an einem anderen Ort fehlgeschlagen, eine deklarierte Eingabe hat sich geändert, eine andere Datei im Arbeitsbaum hat sich geändert, oder eine übergeordnete Aufgabe hat ein neues Agentenergebnis. Eine übergeordnete Aufgabe, die ihren eigenen Recheck bestanden hat, gilt als aktuell. Dateien, die OMA selbst schreibt, zählen nicht mit, ebenso wenig Dateien, die Prüfungen bei jedem Lauf neu schreiben (etwa ein Bericht).
- **Abschließende Prüfungsrunde:** Nach dem letzten Agenten führt OMA eine weitere Recheck-Runde für Aufgaben mit geänderten Dateien aus und prüft danach noch einmal ohne Ausführung. Nur eine Aufgabe, die weiterhin fehlschlägt, deren Dateien sich weiter ändern oder deren gelieferte Datei ohne späteren Claim geändert wurde, wird `blocked`.
- **Dateien, die mehrere Aufgaben schreiben:** Eine gelieferte Datei, etwa ein Changelog, gilt nicht als geändert, wenn ein späterer angenommener Claim sie in diesem Zustand nennt. Hat eine unfertige Aufgabe sie geändert zurückgelassen, kommt jene Aufgabe zuerst dran. Siehe [unten](#files-that-several-tasks-write).
- **Automatischer Agenten-Neustart** erfordert `retry_policy: "safe"`, einen wiederholbaren Prompt samt Agenten sowie verbleibende Versuche. Standard ist `manual`. `max_attempts` im Plan beträgt standardmäßig `3` einschließlich des ersten Versuchs; `--max-attempts` kann diesen Wert nur senken, nicht erhöhen.
- **Exit-Code:** `resume` endet nur dann mit `0`, wenn jede Aufgabe angenommen wurde. `--dry-run` endet immer mit `0`.

### Recheck ohne Agentenstart (`--no-agents`)

Um am Morgen zu prüfen, ob die Arbeit der Nacht noch trägt, führen Sie aus:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` führt alle fälligen Rechecks aus und entscheidet über jede Aufgabe, auch nach Ablauf des Sitzungszeitlimits, ohne einen Agenten zu starten:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

Um auch `ready`-Aufgaben (`due: "agent"`) in Abhängigkeitsreihenfolge auszuführen:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA schreibt einen Fortschrittsbericht nach `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` und hält ein Sitzungs-Lease, damit nicht zwei Koordinatoren gleichzeitig dieselbe Sitzung fortsetzen. `resume` startet einen neuen Versuch und stellt keine unterbrochene Modellkonversation wieder her. Beenden Sie einen unterbrochenen nativen Lauf vor dem Fortsetzen mit einem Claim, der `partial` oder `failed` angibt.

### Eine fehlgeschlagene Prüfung erneut ausführen (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Eine Prüfung kann fehlschlagen, obwohl die Dateien stimmen: Die Sandbox eines Agenten hat kein Netzwerk, ein Werkzeug fehlt, eine Anmeldung ist abgelaufen, oder ein Dienst war ausgefallen. Dann hilft keine Dateiänderung.

Den häufigsten Fall erledigt OMA selbst. Eine Prüfung, die in der Sitzung eines Agenten fehlgeschlagen ist, läuft noch einmal, wenn jemand an einem anderen Ort entscheidet: etwa wenn Sie `resume` im eigenen Terminal ausführen oder wenn der übergeordnete Prozess eines gestarteten Agenten den Lauf abschließt.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

Am selben Ort läuft die Prüfung nicht noch einmal. Ein Fehlschlag außerhalb jedes Agenten gilt überall als letztes Wort, ebenso einer, den eine ältere Version aufgezeichnet hat. So schlägt eine wirklich fehlerhafte Prüfung an jedem Ort höchstens einmal fehl, und eine bestandene Prüfung zählt überall.

In allen anderen Fällen beheben Sie die Ursache und fordern die Prüfung erneut an:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA führt dann die fehlgeschlagenen Prüfungen jedes Claims erneut aus, unabhängig davon, wo sie fehlgeschlagen sind. Bestehen sie, gilt der Claim, und das Protokoll vermerkt, dass jemand darum gebeten hat. Ergänzen Sie `--dry-run`, um vorab zu sehen, welche Prüfungen das sind. Die Option lässt sich nicht mit `--no-recheck` kombinieren.

Der Name des Ortes stammt aus der Umgebung des Befehls. Diese Variablen zeigen eine Sandbox an:

| Agent | Variablen |
| --- | --- |
| Codex | `CODEX_SANDBOX` (nur unter macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Ohne eine solche Variable sind das Innere und das Äußere einer Sandbox für OMA derselbe Ort. Verwenden Sie dort `--rerun-failed`. OMA akzeptiert einen Claim niemals allein wegen seines Ortes.

### Automatische Rechecks überspringen (`--no-recheck`)

Rechecks laufen mit den Rechten der Person oder des Prozesses, der `finish`, `resume` oder `spawn` ausführt, auf Code, den ein Agent geschrieben hat. Der übergeordnete Prozess von `oma agent spawn` führt sie außerhalb der Sandbox des Agenten aus; ruft ein nativer Agent `finish` selbst auf, laufen sie in seiner Sandbox. Legen Sie nur Prüfungen fest, die gefahrlos wiederholbar sind.

Übergeben Sie `--no-recheck` an `finish`, `resume` oder `spawn`, wenn OMA keine Prüfungen automatisch ausführen soll:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Mit `--no-recheck` entscheiden allein die deklarierten `inputs` über die Gültigkeit, und der Grund nennt alle geänderten Dateien außerhalb von `inputs`, die niemand geprüft hat:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## Geänderte gelieferte Datei wiederherstellen {#restore-a-changed-delivered-file}

Weicht eine gelieferte Datei (`artifacts`) vom Claim ab, führt OMA zuerst fehlende oder nach einer Änderung veraltete Prüfungen aus. Schlägt eine fehl, ist die Arbeit nicht fertig, und ein Agent oder eine Person muss erneut arbeiten. Bestehen alle, markiert `resume` die Aufgabe als `blocked` mit `WORKFLOW_EVIDENCE_FAILURE` und nennt die Datei samt beider SHA-256-Hashes. Für eine solche Aufgabe startet OMA keinen Agenten, auch nicht bei `retry_policy: "safe"`, damit niemand eine manuelle Änderung überschreibt. Solange noch eine Prüfung fällig ist, meldet `--dry-run` `ready` (`due: "recheck"`) und nennt die Datei ebenfalls im Grund.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

Prüfen Sie zuerst ohne Schreibzugriff, was sich geändert hat. Der Grund nennt den Befehl:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` gibt JSON auf stdout und ein Diff im Git-Format auf stderr aus:

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

Danach haben Sie zwei Wege:

1. **Der deklarierte Inhalt war richtig:** Stellen Sie die Datei Byte für Byte aus der bei `finish` gespeicherten Kopie wieder her:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Oder nur bestimmte Dateien wiederherstellen:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA sichert eine Kopie des ersetzten Inhalts und nennt ihren Pfad unter `replaced`. Nach der Wiederherstellung gilt der Claim wieder (`reused`). Benötigt ein anderer angenommener Claim den aktuellen Inhalt, lässt `restore` die Datei unverändert und endet mit `1`, sofern Sie sie nicht ausdrücklich nennen. Für Dateien über 10 MB, Claims älterer Releases oder nach Bereinigung durch `oma memory gc` besitzt OMA keine Kopie; `restore` meldet dies und endet mit `1`.
2. **Der neue Inhalt ist richtig:** Lassen Sie Produktcode und Plan unverändert und deklarieren Sie die neue Datei in einem neuen Lauf (`begin` / `spawn` mit `verify --required`, und die Datei in `artifacts` oder bei Löschung in `changedFiles`). Dieser Lauf darf die Datei erneut schreiben. Er endet `failed`, wenn er etwas anderes ändert, das die Prüfungen abdecken, und `partial`, wenn sein Claim die Datei auslässt. Er zählt als Versuch, und OMA verweigert einen weiteren solchen Lauf, bis wieder ein Claim der Aufgabe angenommen wurde.

### Dateien, die mehrere Aufgaben schreiben {#files-that-several-tasks-write}

Oft stammt die Änderung von einer späteren Aufgabe, etwa wenn drei Aufgaben nacheinander eine Zeile an `CHANGELOG.md` anhängen. Eine gelieferte Datei gilt nicht als geändert, wenn OMA einen späteren Claim angenommen hat, der sie in ihrem aktuellen Zustand in `artifacts` oder `changedFiles` nennt. Dasselbe gilt, wenn jene Aufgabe die Datei verschoben oder entfernt hat. Die frühere Aufgabe bleibt angenommen, und der Grund nennt den Lauf, der für die Datei steht:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Verschwundene Zeilen entscheiden nichts. Prüfen Sie sie dennoch, wenn der Grund welche nennt: Die spätere Aufgabe hat womöglich Arbeit der früheren überschrieben, und nicht jede Prüfung bemerkt das.

Ändert jemand die Datei nach dem letzten dieser Claims, werden alle beteiligten Aufgaben `blocked`, und eine einzige Entscheidung klärt alle. Jeder Grund nennt den Lauf mit der letzten angenommenen Fassung. Stellen Sie diese Fassung wieder her, oder deklarieren Sie die neue in einem neuen Lauf einer dieser Aufgaben.

Die letzte dieser Aufgaben kann auch unfertig sein: Ihr Agent hat eine Zeile zu `CHANGELOG.md` hinzugefügt, danach endete der Lauf `partial` oder der Rechner ging aus. Niemand steht für die Datei in diesem Zustand, und erst der nächste Claim jener Aufgabe kann es. Daher lässt `resume` sie zuerst laufen, noch vor den Aufgaben, auf denen sie aufbaut, solange deren Prüfungen bestehen. Diese warten als `ready` (`due: "recheck"`), und ihr Grund nennt die Aufgabe, die vorgeht.

Der Prompt des neuen Agenten nennt die Dateien, die der letzte Lauf geändert zurückgelassen hat, und `oma agent begin` gibt dasselbe auf stderr aus. Der neue Claim muss diese Dateien nennen, sofern der Agent nicht den zuvor deklarierten Inhalt wiederherstellt. Tut er keines von beidem, enden die früheren Aufgaben als `blocked`. Sie werden auch `blocked`, wenn OMA für die unfertige Aufgabe keinen Agenten starten darf, etwa bei `manual`. Schließen Sie dann jene Aufgabe ab, und sie gelten wieder.

Ein Bericht in `.agents/results/` gehört allein zu seinem Lauf; eine Änderung dort verlangt daher immer eine Entscheidung.

## Wiederherstellungsbeispiele

| Situation | Maßnahme | Erwartetes Ergebnis |
| --- | --- | --- |
| Eine Pflichtprüfung lief nicht oder Eingaben haben sich geändert | `oma agent finish` oder `oma agent resume SESSION_ID --no-agents` ausführen. | OMA führt die fehlenden oder veralteten Prüfungen aus. Bestehen sie, gilt der Claim ohne Agentenstart. |
| Eine Pflichtprüfung ist fehlgeschlagen | Vor `finish`: Dateien korrigieren und `oma agent verify RUN_ID --required` erneut ausführen. Nach `finish`: Dateien korrigieren und `oma agent resume SESSION_ID --no-agents` ausführen. | OMA führt die Prüfung erneut aus, weil sich eine Datei geändert hat. Besteht sie, gilt der Claim ohne neuen Claim und ohne neuen Lauf. |
| Eine Prüfung ist wegen einer Sandbox, einer alten Anmeldung oder eines ausgefallenen Dienstes fehlgeschlagen | Beheben Sie das und führen Sie anschließend `oma agent resume SESSION_ID --no-agents --rerun-failed` aus. | OMA führt die fehlgeschlagenen Prüfungen erneut auf denselben Dateien aus. Bestehen sie, gilt der Claim ohne neuen Claim und ohne neuen Lauf. |
| Eine gelieferte Datei hat sich nach dem Claim geändert | Den `oma agent restore`-Befehl aus dem Grund zuerst mit `--dry-run` ausführen, dann ohne `--dry-run`, oder den neuen Inhalt in einem neuen Lauf deklarieren. | Wiederherstellen macht den Claim wieder zu `reused`; ein neuer Lauf deklariert den neuen Inhalt. |
| Der Prozess endete vor dem Schreiben eines Claims | Nativer Lauf: mit einem Claim beenden, der `partial` oder `failed` angibt. Gestarteter Lauf: nichts zu tun, `resume` erkennt das Ende des Prozesses. Dann `oma agent resume SESSION_ID --dry-run` ausführen. | Eine `safe`-Aufgabe ist `ready` (`due: "agent"`); eine `manual`-Aufgabe ist `blocked`. |
| Eine Abhängigkeit hat ein neues Agentenergebnis | `oma agent resume SESSION_ID --no-agents` (oder ohne `--no-agents`) ausführen. | Abhängige Aufgaben werden zuerst neu geprüft; ein Agent startet nur bei fehlgeschlagener Prüfung. |
| Der Planvertrag hat sich geändert | Nach Stabilisierung des Plans eine neue Sitzung und einen neuen Lauf starten. | Der neue Lauf hält den neuen Vertrag fest; alte Belege werden nicht wiederverwendet. |
| Eine Aufgabe braucht eine Entscheidung | Als `blocked` vermerken oder den offenen Punkt in `unresolved` nennen. | Eine `manual`-Aufgabe bleibt `blocked`. Bei einer `safe`-Aufgabe startet `oma agent resume` einen Agenten; entscheiden Sie daher zuerst oder verwenden Sie `--no-agents`. |

## Nächste Schritte

- Fehlermeldungen von `begin`, `verify`, `finish`, `restore` und `resume`: [Fehlerbehebung](./troubleshooting.md#find-your-error)
- Parse-Fehler, fehlende Vendor-Tools, Zeitpläne und veraltete Auswertungsdaten: [Fehlerbehebung](./troubleshooting.md)
- Pläne mit Aufgabenverträgen definieren: [Multi-Agent-Projekte](./multi-agent-project.md)
