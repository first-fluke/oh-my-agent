---
title: "Skill-Nutzwert-Evaluierung"
sidebar_label: Skill-Evaluierung
description: Aufgaben-Fixtures für oma skill eval erstellen, die Konvention des Verzeichnisses .agents/eval/, Prüfertypen, die Mock-/Live-Ausführungsmodi und Lösungen für häufige Fehler.
---

# Skill-Nutzwert-Evaluierung

`oma skill eval` vergleicht Aufgabenergebnisse mit und ohne einen Skill. `oma skill audit` prüft, ob zwei Skill-Beschreibungen redundant sind.

Das Design folgt einem Forschungsergebnis von SkillLens (arXiv:2605.23899): Der Nutzwert eines Skills ist unabhängig von der Eigenständigkeit seiner Beschreibung. Ein eigenständiger Skill kann nutzlos bleiben, und ein überlappender Skill kann trotzdem helfen.

---

## So funktioniert es

Für jede Aufgaben-Fixture führt der Befehl zwei Arme aus:

1. **Baseline-Arm** — der Aufgaben-Prompt wird an einen Agenten verteilt, ohne den Skill bereitzustellen.
2. **Treatment-Arm** — `SKILL.md` wird dem Prompt vorangestellt und danach dieselbe Aufgabe verteilt. Die Dateien des Skills liegen in einem Ordner, den der Prompt nennt.

Beide Arme können die Dateien ihres eigenen Ordners öffnen. [`--against`](#compare-two-texts) fügt einen dritten Arm mit einem anderen Text des Skills hinzu.

Jeder Arm wird vom Checker der Aufgabe bewertet (0 = nicht bestanden, 1 = bestanden). Die primäre Kennzahl ist:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Ein Skill besteht, wenn `utilityLift ≥ 5%` ist, jeder Arm mindestens zweimal lief (`--trials`) und das 95-%-Intervall des Lifts über null bleibt. Fehlt eines davon, gibt es eine Warnung; ohne Lift besteht der Skill nicht. Für ein Urteil sind mindestens 5 bewertbare Aufgaben erforderlich.

---

## Schnellstart {#a-minimal-working-fixture-set}

Für ein Urteil sind fünf Fixtures erforderlich (`MIN_TASKS = 5`). Hier ist ein minimales Set für einen imaginären Skill `oma-scholar`. Vier verwenden den Standard-Judge; `structured-output` verwendet einen deterministischen `assert`-Prüfer.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Führen Sie danach aus:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

Der Live-Lauf gibt vor dem Dispatch eine Vorschau aus. Mit diesen fünf Fixtures zeigt sie zwei Arme pro Aufgabe plus zwei Judge-Aufrufe pro judge-Aufgabe (der Vendor hängt von Ihrer Konfiguration ab):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Ein einziger Lauf pro Aufgabe ergibt höchstens `[WARN]`. Mit `--trials 3` ist ein Bestehen möglich.

Lesen Sie das Ergebnis unter [Bericht lesen](#reading-the-report).

---

## Die Konvention `.agents/eval/<skill>/`

Legen Sie Aufgaben-Fixtures unter `.agents/eval/<skill>/` ab. Dieser Pfad liegt innerhalb von `.agents/`, aber außerhalb des Skill-Verzeichnisses selbst. Dadurch bleibt er bei `oma update` erhalten und überschreibt keine benutzererstellten Evaluierungen.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

Dateien, die mit `_` beginnen, werden beim Laden von Aufgaben-Fixtures übersprungen. Das Unterverzeichnis `_rollouts/` enthält aufgezeichnete Ausgaben früherer `--live --record`-Läufe.

---

## Schema der Aufgaben-Fixture

Jede Fixture ist eine YAML-Datei mit den folgenden Feldern:

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Feld | Erforderlich | Beschreibung |
|:------|:---------|:-----------|
| `id` | Ja | Eindeutige ID für diese Aufgabe (wird in Rollout-Dateinamen und Berichten verwendet) |
| `skill` | Ja | Zu evaluierender Skill (entspricht dem Namen des übergeordneten Verzeichnisses) |
| `domain` | Ja | Bezeichnung der Domäne, verwendet für die Gruppierung und die Auswahl von Nachbaraufgaben zur Untersuchung negativer Übertragung |
| `prompt` | Ja | Aufgaben-Prompt, der an beide Arme verteilt wird |
| `project` | Nein | Ordner mit einem kleinen Projekt, das beide Arme ändern (siehe [command](#command)) |
| `replace_in_skill` | Nein | Wörter des Skills, jeweils mit einem erfundenen Wort, das sie während des Laufs ersetzt. Für Namen, die Modelle aus einem öffentlichen Repository auswendig kennen: Den erfundenen Namen kann nur ein Agent nennen, der den Skill gelesen hat. |
| `checker` | Nein | Bewertung der Armausgabe. Standard ist `{ type: judge }`, wenn das Feld fehlt. |
| `weight` | Ja | Relatives Gewicht im gewichteten Mittelwert (verwenden Sie `1`, sofern Aufgaben keine unterschiedliche Bedeutung haben) |

### Prüfertypen

#### judge (Standard) {#judge-default}

Ein LLM-[Judge](../getting-started/glossary.md#judge) bewertet die Ausgabe des Arms anhand einer Rubrik und gibt PASS oder FAIL zurück. Dies ist der Standard, wenn `checker` fehlt oder `checker.type` nicht vorhanden ist.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

Das Feld `rubric` ist optional. Fehlt es, gilt die Standardrubrik: „Erfüllt die Antwort den Aufgaben-Prompt korrekt und vollständig?“

Sie können die Rubrik zur Kürze auch auf der obersten Ebene angeben:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Wichtig:** Im `--mock`-Modus benötigen judge-Aufgaben ein zuvor aufgezeichnetes Urteil in `_rollouts/`. Gibt es für eine Aufgabe kein aufgezeichnetes Urteil, wird sie mit einer Warnung aus dem Bericht ausgeschlossen. Führen Sie zuerst `--live --record` aus, um die Rollouts zu füllen.

Dasselbe gilt für jeden Prüfertyp, wenn ein Arm vollständig fehlt: Die Aufgabe wird ausgeschlossen und nicht mit 0 bewertet. Fehlende Daten sind keine fehlgeschlagene Antwort — eine Bewertung würde beide Arme zu 0 machen und ein Lift von null würde `decision: "fail"` lesen. Ausschlüsse, die die Zahl bewerteter Aufgaben unter `MIN_TASKS` senken, führen zu `coverage: "insufficient"`.

#### assert (opt-in)

Deterministische Teilstring-Prüfung. Verwenden Sie sie für Vertrags-, Format- oder Tool-Call-Prüfungen, bei denen die erwartete Ausgabe exakt ist.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Besteht, wenn jeder String in `expect_contains` in der Armausgabe vorkommt.

#### regex (opt-in)

Deterministische Regex-Prüfung. Verwenden Sie sie, wenn ein Muster statt einer exakten Zeichenfolge nötig ist.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Muster mit mehr als 200 Zeichen werden mit 0 bewertet (ReDoS-Schutz). Vor der Übereinstimmung wird die Ausgabe auf 10.000 Zeichen gekürzt.

#### command (Aufgaben mit Projekt) {#command}

Bewertet Arbeit statt einer Antwort. Der Agent ändert eine Kopie eines kleinen Projekts, danach prüft ein Befehl das Ergebnis. Exit-Code 0 gilt als bestanden.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

Der Agent darf in seiner Kopie Dateien bearbeiten und Befehle ausführen. Claude führt die Befehle in seiner [Sandbox](https://code.claude.com/docs/en/sandboxing) aus (macOS, Linux und WSL2), Codex in `workspace-write`. Andere CLIs können diese Aufgaben nicht ausführen. Die Prüfung läuft danach ohne Sandbox auf Ihrem Rechner und führt also Code aus, den der Agent geschrieben hat. Die Antwort des Agenten findet sie in `hidden/answer.md`.

Auch ein `judge`-Prüfer funktioniert mit einem Projekt. Der Judge sieht dann zusätzlich die Änderungen.

---

## Ausführungsmodi

### --mock (Standard)

Spielt aufgezeichnete Rollouts aus `_rollouts/` ab. Vollständig deterministisch und offline — kein LLM wird aufgerufen.

- Für `assert`-/`regex`-Prüfer werden Scores aus den aufgezeichneten Ausgabestrings berechnet.
- Für `judge`-Prüfer wird das von `--live --record` aufgezeichnete Feld `score` wiedergegeben.

Fehlt für eine judge-Aufgabe ein aufgezeichneter Score in `_rollouts/`, wird sie mit einer Konsolenwarnung aus dem Bericht ausgeschlossen. Dadurch bleibt der Mock-Modus strikt offline.

Aufzeichnungen werden vor der Verwendung auch auf Veraltetheit geprüft. Geänderte Skill-Dateien, Prompts, Aufgaben-/Prüfer-Verträge, effektive Judge-Rubriken und Revisionen des Evaluator-Protokolls machen die betroffenen Einträge ungültig. Fehlende Provenance wird ebenfalls verworfen, mit einer Warnung, die Datei und Anzahl nennt. Bleiben dadurch weniger als `MIN_TASKS` bewertbare Aufgaben, meldet der Lauf `coverage: "insufficient"` statt eines Urteils.

Sicher für CI.

```bash
oma skill eval --skill oma-scholar
```

### --live

Verteilt jeden Arm schreibgeschützt an die CLI der Agentenrolle `eval` (siehe [Das Evaluierungsmodell wählen](#choose-the-evaluation-model)). In einem [Projekt](#command) darf ein Arm auch Dateien ändern. Jeder Aufgabenarm läuft in einem eigenen temporären Workspace, sodass von einem Arm erzeugte Dateien keinen anderen Arm beeinflussen. Prozessfehler, API-Fehler-Envelopes und Judge-Fehler schließen diesen Durchlauf der Aufgabe für alle Arme von Bewertung und Aufzeichnung aus; Teilausgaben sind Diagnosedaten.

Vor dem Dispatch gibt der Befehl eine Kostenvorschau mit Zahl der Aufgaben, Arm-Dispatches, Judge-Dispatches sowie aufgelöstem Vendor und Modell aus. Bestätigen Sie mit `y` oder überspringen Sie mit `--yes`.

Die übrigen Steuerungen sind in CI und bei der Untersuchung der Coverage nützlich:

| Option | Wirkung |
| --- | --- |
| `--against <path>` | Führt zusätzlich einen anderen Text des Skills aus und vergleicht ihn mit dem installierten (siehe [Zwei Texte vergleichen](#compare-two-texts)). |
| `--task-dir <path>` | Fixtures aus einem anderen Verzeichnis als `.agents/eval/<skill>` evaluieren. |
| `--max-tasks <n>` | Zahl der Fixtures für einen begrenzten Live-Lauf beschränken. |
| `--trials <n>` | Jeden Arm `n`-mal wiederholen (1-10). Der zuerst gestartete Arm wechselt zwischen den Durchläufen ab, die Scores pro Aufgabe werden gemittelt, und der Bericht enthält zusätzlich die Varianz innerhalb der Aufgaben. Nachbaraufgaben aus `--neg-transfer` laufen einmal. Für ein `pass` sind mindestens 2 nötig. |
| `--neg-transfer` | Den Kandidaten-Skill an Aufgaben derselben Domäne messen, die zu anderen Skills gehören; standardmäßig deaktiviert. |
| `--routing` | Aktivierung messen: Für jede Aufgabe fragen, welcher installierte Skill angesichts der `description` jedes Skills geladen würde. Live misst (ein zusätzlicher Dispatch pro Aufgabe); Mock gibt eine unter demselben Katalog erstellte Routing-Aufzeichnung wieder. |
| `--require-coverage` | Mit Exit-Code ungleich null enden, wenn weniger als fünf bewertbare gepaarte Aufgaben übrig bleiben oder eine angeforderte Prüfung auf negative Übertragung unvollständig ist. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Das Evaluierungsmodell wählen {#choose-the-evaluation-model}

Aufgabenarme, Judges und Routing-Sonden lösen die Agentenrolle `eval` auf. Pinnen Sie sie in `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Ohne `agents.eval` folgt die Rolle `eval` dem aktiven `model_preset` oder unter `model_preset: auto` dem `agents.default.cli`. Nur das geschützte Claude-Profil bietet `isolation: enforced` (siehe [Skill-Isolierung](#skill-isolation-keeping-the-baseline-honest)).

#### Zwei Texte vergleichen {#compare-two-texts}

`--against <path>` führt jede Aufgabe ein drittes Mal mit einem anderen Text des Skills aus: mit einer Datei anstelle von `SKILL.md` oder mit einem Ordner, der eine eigene `SKILL.md` und eigene Dateien enthält. Die Option braucht `--live` und `--skill`. Der Bericht zeigt dann, was jeder Text erreicht und gekostet hat:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Bei Aufgaben aus mehreren Domänen gibt es eine Spalte je Domäne. Der Bericht wählt keinen Text aus: Ein Intervall, das die Null enthält, bedeutet, dass diese Aufgaben keinen Unterschied zeigen. `No room left` bedeutet, dass jede Aufgabe mit dem Skill bestanden wird. Ein besserer Text kann sich dort nicht zeigen, ergänzen Sie also schwerere Aufgaben.

#### Einen Workflow messen {#measure-a-workflow}

`--skill` nimmt auch den Namen eines Workflows, zum Beispiel `review`. Seine Aufgaben liegen in `.agents/eval/<workflow>/`. Der Treatment-Arm bekommt den Text des Workflows und eine Kopie aller installierten Skills, Workflows und Rollen. Der Baseline-Arm ist ein einzelner Agent ohne sie.

In einem [Projekt](#command) kann der Workflow auch die Rollen aus `.agents/agents/` starten, alle mit dem Modell, das Sie messen. Dafür braucht es ein Claude-Modell und `oma` im `PATH`.

`--against` nimmt hier eine Datei, keinen Ordner. `--routing` gilt nicht, weil ein Workflow über seinen Namen gestartet wird.

#### Messung der negativen Übertragung

Mit `--neg-transfer` läuft jede ausgewählte Nachbaraufgabe zweimal: zuerst eine frische Baseline ohne den Kandidaten, danach ein Treatment mit dem exakt injizierten Kandidatentext. Nachbarn sind die Aufgaben anderer Skills in derselben `domain`, außer denen, die ein `project` oder `replace_in_skill` brauchen. Teilt kein anderer Skill die Domäne, wird stattdessen eine begrenzte domänenübergreifende Stichprobe (bis zu sechs Aufgaben, verteilt auf die anderen Skills) verwendet, und `negativeTransferCoverage.scope` meldet `cross-domain`; Störungen durch einen injizierten Text sind nicht auf die eigene Domäne beschränkt, und eine Domäne, die kein anderer Skill teilt, darf die Prüfung nicht unmöglich machen. Beide Arme verwenden denselben Evaluator und getrennte Workspaces. Das Delta ergibt sich aus Treatment-Score minus Baseline-Score; ein negativer Wert bedeutet, dass der Kandidat diese Nachbaraufgabe geschädigt hat. Die Live-Vorschau enthält diese zusätzlichen Arm- und Judge-Dispatches. `--max-tasks` begrenzt auch die Nachbar-Stichprobe, mit einer Warnung, wenn Aufgaben ausgelassen werden.

Verwenden Sie `--live --neg-transfer --record`, um kandidatenspezifische Vergleiche unter `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/` zu speichern. Die Mock-Wiedergabe erfordert übereinstimmende Kandidaten-Identität, übereinstimmenden Text-Hash und vollständigen Aufgaben-/Prüfer-Hash sowie eine gemeinsame Vergleichs-ID für beide Arme. Die gewöhnlichen Evaluierungsaufzeichnungen einer Nachbaraufgabe können diese Messung nicht ersetzen.

Jeder Eintrag in `negativeTransfer` enthält `trials` (die gepaarten Vergleiche hinter `delta`). `oma skill eval --neg-transfer` meldet den einzelnen Vergleich. Der Bericht enthält `negativeTransferCoverage` mit `status`, `expected` und `scored`. Der Status ist `not-requested`, wenn das Flag fehlt, `measured`, wenn jeder ausgewählte Nachbar ein gültiges gepaartes Ergebnis hat und die Stichprobe nicht leer ist, und `insufficient` bei null Nachbarn oder jedem fehlenden Vergleich. Ein leeres `negativeTransfer`-Array belegt daher nicht, dass keine Regressionen vorliegen. Das JSON-Feld `ok` ist false, wenn die angeforderte Coverage für negative Übertragung unzureichend ist.

#### Skill-Isolierung (Baseline ehrlich halten) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` ist nur aussagekräftig, wenn der **Baseline-Arm ohne Zielskill läuft**. Die Schwierigkeit: Ein verteilter Agent lädt automatisch jeden in seiner Laufzeit installierten Skill. Eine naive Baseline würde also weiterhin den Skill aufnehmen, der eigentlich gemessen werden soll — Baseline ≈ Treatment, Lift ≈ 0.

Um dies zu verhindern, führt `--live` **beide Arme in getrennten temporären Workspaces** aus. Das geschützte Claude-Profil deaktiviert die automatische Erkennung von Skills und Anweisungen, und seine Dateiwerkzeuge öffnen nichts außerhalb des Laufordners. Das Treatment erhält den Zielskill **nur** über die injizierte `SKILL.md` und die daneben kopierten Dateien. Explorative Profile verwenden ein gefiltertes Skill-Verzeichnis ohne den Zielskill, was für sich allein aber keine Isolation beweist.

Ein sauberes Arbeitsverzeichnis verbirgt die projektlokale Skill-Erkennung, doch die Isolation zur Laufzeit hängt auch vom Vendor-Profil ab. Der Bericht gibt über `isolation` die verifizierte Stufe an:

| Status | Bedeutung |
|---|---|
| `enforced` | Geschütztes Claude mit gültiger Ziel-ID und ohne HOME-Kopie. |
| `best-effort` | Eine Laufzeit ohne geschütztes Textprofil, eine ungültige Ziel-ID oder eine HOME-Kopie bei Claude; die Isolation ist nicht verifiziert. |
| `unavailable` | **hermes**, das seine Skills im HOME liest (`~/.hermes/skills/oma`); ein sauberes CWD kann sie nicht verbergen. Es wird eine Warnung ausgegeben, und das Ergebnis wird als wenig verlässlich gekennzeichnet. |
| n/a | Mock-Modus — kein Live-Dispatch. |

Andere Laufzeitprofile bleiben für die explorative Evaluierung verfügbar. Der Evaluations-Vendor folgt der Agentenrolle `eval`. Codex läuft als `codex exec` in seiner schreibgeschützten Sandbox mit Ihrem Login, Modell und Provider. Es lädt weiterhin Anweisungen und Skills aus HOME, daher ist sein Status `best-effort`.

Judges laufen in frischen temporären Verzeichnissen mit deaktiviertem AgentMemory. Sie verwenden denselben Transport wie die Evaluierungsarme. Die Vendor-Konfiguration des Judges ist für den Lauf fest.

### --live --record

Führt Live-Arme aus und schreibt die erfassten Ausgaben (einschließlich Judge-Urteilen für judge-Prüfungen) nach `_rollouts/<hash>.json`. Der Dateiname ist ein deterministischer SHA-256-Hash der Aufgaben-ID-Menge und nicht datums- oder zufallsbasiert.

Verwenden Sie dies, um auf dem eigenen Rechner die Grundlage für `--mock`-Läufe zu schaffen, damit Wiederholungsläufe offline bleiben.

Jeder Eintrag enthält Provenance, damit eine spätere Wiedergabe prüfen kann, ob er noch gilt:

| Feld | Aufgezeichnet bei | Verglichen mit |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | SKILL.md und den Dateien daneben |
| `promptHash` | beide Arme | dem aktuellen `prompt` der Fixture |
| `taskHash` | beide Arme | der vollständigen Aufgabe, dem effektiven Prüfer bzw. der Standard-Judge-Rubrik und `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | beide Arme | CLI und Modell der Rolle `eval`; ein Unterschied wird gemeldet, der Eintrag bleibt aber gültig |
| `trial` | beide Arme (`--trials` > 1) | koppelt Baseline und Treatment einer Wiederholung; fehlt bei einem einzelnen Durchlauf |
| `judgeResponse` | judge-Aufgaben | der entpackte Urteilstext des Judges (begrenzt), aufbewahrt, damit ein gespeicherter `score` nachprüfbar ist |

Arm-Ausgaben werden als Antworttext aufgezeichnet. Gibt eine Vendor-CLI einen JSON-Ergebnis-Envelope zurück, wird das Feld `result` gespeichert und bewertet; die Verwaltungsdaten des Envelopes werden von `assert`-/`regex`-Prüfern nie abgeglichen und vom Judge-Parser nie gelesen.

Der Baseline-Arm enthält den Skill nicht; eine alleinige Änderung von SKILL.md macht seine Aufzeichnung nicht ungültig. Änderungen am Aufgaben- oder Evaluator-Vertrag machen beide Arme ungültig. Die Live-Aufzeichnung führt beide Arme erneut aus.

Aufzeichnungen aus der Zeit vor der vollständigen Provenance von Aufgabe und Evaluator müssen mit `--live --record` neu erzeugt werden (und mit `--neg-transfer` für Nachbarvergleiche); das Hinzufügen neuer Hashes zu alten Scores kann diese nicht verifizieren. Pflegen Sie `SKILL_EVAL_PROTOCOL_REVISION`, indem Sie die Revision erhöhen, wenn sich das Verhalten des Scorers, die Judge-Prompts bzw. das Parsen der Urteile oder anderes implizites Evaluator-Verhalten ändert.

:::caution `_rollouts/` ist nur lokal — nicht committen
Eine Aufzeichnung wird nur für genau die Skill-Dateien wiedergegeben, mit denen sie erstellt wurde. Bearbeiten Sie einen Skill, werden seine Treatment-Aufzeichnungen beim nächsten `--mock`-Lauf verworfen. Eine committete Aufzeichnung wäre nach der nächsten Änderung an SKILL.md veraltet und würde bei allen, die das Repository abrufen, Warnungen auslösen. Das Verzeichnis ist gitignored; zeichnen Sie lokal auf.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

Nach einem erfolgreichen Live-Lauf enthält der Bericht Baseline- und Treatment-Zahlen, `utilityLift`, `coverage: "ok"`, den Isolationsstatus und die Entscheidung pass/warn/fail. Ein späterer Mock-Lauf verwendet nur Aufzeichnungen, deren Aufgaben-Prompts und Treatment-Skill-Dateien weiterhin übereinstimmen.

---

### Parallelität und Dispatch-Timeouts

Live-Arme, Nachbararme, Judge-Aufrufe und Routing-Sonden teilen sich einen Pool von `OMA_SKILL_EVAL_CONCURRENCY` Subprozessen (Standard 4, höchstens 16). Die beiden Arme eines Durchlaufs starten direkt nacheinander in getrennten Verzeichnissen, wobei der zuerst gestartete Arm zwischen den Durchläufen wechselt, und die Ergebnisse behalten die Aufgabenreihenfolge, sodass Aufzeichnungen und Scores denen eines seriellen Laufs entsprechen. Setzen Sie die Variable auf 1, um zu serialisieren.

Jeder Live-Arm und jeder Judge-Aufruf wird nach `OMA_SKILL_EVAL_TIMEOUT_MS` abgebrochen (Standard 180000). Ein Dispatch mit Timeout wird einmal wiederholt, bevor der Durchlauf aus dem Bericht ausgeschlossen wird, weil eine einzelne langsame Antwort ein Transportfehler und keine Antwort ist; ein zweites Timeout schließt den Durchlauf aus. Erhöhen Sie das Limit für Fixtures, die berechtigterweise lange Antworten benötigen. Ein Lauf in einem Projekt bekommt 900000, mit einem Workflow 3600000, und keinen zweiten Versuch, weil der erste das Projekt schon verändert hat.

## Routing: Wird der Skill ausgewählt?

Der Nutzwert-Lift misst, was der Text bewirkt, sobald er geladen ist. Vendors entscheiden anhand der Frontmatter-`description`, ob ein Skill geladen wird, daher ist ein besserer Text, der nie ausgewählt wird, keine Verbesserung. `--routing` sendet jeden Aufgaben-Prompt zusammen mit Name und Beschreibung jedes installierten Skills an dasselbe geschützte Modell und fragt nach dem einen Skill, den es laden würde (oder `NONE`). Wird das Ziel gewählt, ist das eine Aktivierung; ein anderer Skill ist ein Fehlrouting; `NONE` ist ein Nichttreffer.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

Der JSON-Bericht enthält `routing` mit `status`, Zählwerten, `activationRate`, `misroutedTo` und `catalogSize`; jeder Befund enthält `routing: target | other | none | unparsed`. Mit `--record` werden die Auswahlentscheidungen zusammen mit einem Hash des Katalogs in `_rollouts/<hash>.routing.json` gespeichert. Ein späteres `--mock --routing` gibt sie nur wieder, solange jede Beschreibung und jede Aufgabe unverändert ist; andernfalls ist `status` gleich `stale`, und nichts wird gezählt.

Dies misst die Beschreibung gegenüber dem Katalog über den geschützten Transport. Es testet nicht den eigenen Erkennungsmechanismus des Vendors, den das geschützte Profil absichtlich deaktiviert, und misst nicht, ob der Ablauf des geladenen Skills befolgt wird; das bleibt Aufgabe der Nutzwert-Messung.

---

## Bericht lesen {#reading-the-report}

**Textausgabe:**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**JSON-Ausgabe** (über `--json`):

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` führt jeden Text mit bestandenen und allen Läufen (auch je Domäne), seiner Größe in Tokens (je vier Bytes) sowie den mittleren Kosten und der mittleren Zeit eines Laufs auf. Mit `--against` enthält `draft` den gewichteten Unterschied zum installierten Text mit seinem 95%-Intervall.

`models` nennt CLI und Modell der bewerteten Arme: das Modell, das der Vendor gemeldet hat, sonst das konfigurierte.

`usage` summiert, was der Vendor für die bewerteten Arme und getrennt davon für deren Judge-Aufrufe gemeldet hat: Zahl der Dispatches, Eingabe- und Ausgabe-Tokens (einschließlich Cache-Lese- und -Schreibzugriffen) und Kosten in USD. `status` ist `actual`, wenn jeder Dispatch Nutzungsdaten gemeldet hat, `partial`, wenn einige keine gemeldet haben, und `unknown`, wenn keiner welche gemeldet hat (ein reiner Text-Transport wie Codex meldet nichts). Aufgezeichnete Rollouts tragen `usage` und `judgeUsage` pro Eintrag, sodass eine Mock-Wiedergabe die Kosten der wiederverwendeten Aufzeichnung meldet und nicht null.

`repeatability` trennt die Variation auf Aufgabenebene von der Variation zwischen Wiederholungen. `liftCi95` ist ein gepaartes 95-%-t-Intervall über die Lifts pro Aufgabe, gewichtet wie der Lift selbst (null bei weniger als zwei bewerteten Aufgaben). Bei `--trials` von zwei oder mehr ist `withinTaskStdDev` die mittlere aufgabenweise Standardabweichung des Lifts pro Durchlauf, und `status` ist nur dann `stable`, wenn das Intervall die Null auf der Seite des Lifts ausschließt; andernfalls ist er `unstable`. Ein Lauf mit einem einzelnen Durchlauf meldet `single-trial`: Er kann einen Lift zeigen, aber nicht, dass sich der Lift wiederholt. Nur ein Lift mit `stable` kann `pass` ergeben, jeder andere höchstens `warn`.

`ok` ist nur dann `true`, wenn `coverage === "ok"`, `decision === "pass"` und eine angeforderte Prüfung auf negative Übertragung ausreichende Coverage hat. Das Feld `isolation` meldet, ob der Baseline-Arm wirklich ohne Zielskill lief (siehe [Skill-Isolierung](#skill-isolation-keeping-the-baseline-honest)); im `--mock`-Modus ist `isolation` gleich `"n/a"`.

---

## CI-Integration

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Exit-Codes:
- `0` — bestanden oder Warnung
- `1` — fehlgeschlagen oder unzureichende Coverage bei Aufgaben oder negativer Übertragung mit `--require-coverage`

---

## Live oder Mock auswählen

Verwenden Sie `--live` mit judge-Prüfern, um den tatsächlichen Nutzwert für offene Aufgaben zu messen. Verwenden Sie `--mock`, um zuvor aufgezeichnete Judge-Urteile offline wiederzugeben oder deterministische `assert`-/`regex`-Vertragsprüfungen auszuführen.

Die Mock-Deterministik bleibt erhalten, indem das binäre Urteil des Judges (PASS/FAIL) während `--live --record` im Rollout-Eintrag gespeichert und dieser Score in späteren `--mock`-Läufen wiedergegeben wird — das LLM wird nicht erneut aufgerufen.

**Datenabfluss:** Während `--live` verteilt der Judge die Ausgabe des Kandidatenarms zur Bewertung an den konfigurierten Vendor. Zu Beginn jedes Live-Laufs wird einmalig gewarnt.

Wenn ein Mock-Lauf unzureichende Coverage meldet, prüfen Sie die Warnung auf verworfene oder fehlende `_rollouts`-Einträge und führen Sie nach der Korrektur von Fixture oder Skill einen Live-Aufzeichnungslauf aus.

---

## Evaluierungsaufgaben mit einem Skill ausliefern

Skills können ein Evaluierungsaufgaben-Set enthalten, indem Fixtures unter `.agents/eval/<skill>/` abgelegt werden. Diese benutzererstellten Dateien liegen außerhalb des Skill-Verzeichnisses und bleiben daher bei `oma update` erhalten. Beim Erstellen eines neuen Skills mit `oma-skill-creation` fügen Sie ein passendes `eval/`-Fixture-Set hinzu, damit künftige Autoren die Wirkung des Skills prüfen können. Siehe `.agents/skills/oma-skill-creation/SKILL.md` für den Workflow zur Skill-Erstellung.

---

## Fehlerbehebung {#troubleshooting}

Diese Meldungen stammen von `oma skill eval`.

| Meldung oder Symptom | Ursache | Korrektur |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | Einer Fixture fehlt `id`, `skill`, `domain`, `prompt` oder ein numerisches `weight`. Oder `checker.type` ist nicht `judge`, `assert`, `regex` oder `command`, oder `expect_contains` bzw. `pattern` fehlt. | Ergänzen oder korrigieren Sie das Feld, zum Beispiel `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | Der Skill enthält diese Wörter nicht mehr. | Korrigieren Sie `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | Die Rolle `eval` führt zu einer CLI, die einen Agenten nicht in seinem Ordner hält. | Setzen Sie `agents.eval` auf ein Claude- oder Codex-Modell. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Ein Prozess, ein API-Aufruf, ein Judge oder eine Prüfung ist fehlgeschlagen. | Lesen Sie den Grund. Die übrigen Durchläufe der Aufgabe zählen weiterhin. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | Skill-Text, Prompt, Prüfer oder Evaluator-Protokoll haben sich seit der Aufzeichnung geändert. | Führen Sie `--live --record` erneut aus. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Nach Überspringungen und Ausschlüssen wurden weniger als fünf Aufgaben bewertet. | Beheben Sie die darüber ausgegebenen Warnungen und zeichnen Sie danach erneut auf. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | Die Rolle `eval` wird zu einem Vendor ohne geschütztes Profil aufgelöst. | Setzen Sie `agents.eval` auf ein Claude-Modell (siehe [Das Evaluierungsmodell wählen](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Ein Arm- oder Judge-Aufruf hat `OMA_SKILL_EVAL_TIMEOUT_MS` überschritten. | Erhöhen Sie `OMA_SKILL_EVAL_TIMEOUT_MS` für Fixtures, die lange Antworten benötigen. |
| `[oma skill eval] recorded with <Modell>; the eval role now runs <Modell>.` | `agents.eval` oder das Preset wurde nach der Aufzeichnung geändert. | Führen Sie `--live --record` erneut aus, bevor Sie Scores vergleichen. |
| `Choose either --live or --mock` | Beide Flags wurden übergeben. | Übergeben Sie eines davon. |
