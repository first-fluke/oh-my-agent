---
title: Benchmarks
description: Richtige Antworten, Zeit und Speicher von oma-code, Serena und Gortex bei 883 Fragen zu Code sowie der 5-Harness-MVP-Build-Versuch mit Claude Code.
---

# Benchmarks

Fünf Claude-Code-Harnesses haben dasselbe MVP einer 3D-Lernplattform für Kinder aus einem identischen Roh-Prompt erstellt. Eine 5-Achsen-Bewertungsmatrix bewertet die Ergebnisse (Funktion, Spec, Visual, Engineering, Effizienz).

**Das ist ein Versuch, keine Rangliste.** Die Tabelle enthält einen Build pro Harness, und ein neuer Build kann jeden Wert ändern. Ob oh-my-agent bessere Ergebnisse liefert als reines Claude Code, ist noch nicht gemessen.

> Laufbedingungen: `claude-opus-4-6`, Effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth über die eingeloggte `claude` CLI des Nutzers (kein `ANTHROPIC_API_KEY`).


---

## Verglichene Harnesses

| Harness | Mechanismus |
|---|---|
| `vanilla` | bare Claude Code, ohne Plugin/Skill (Baseline) |
| `oma` | `oh-my-agent` quell-seeded (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` via `--plugin-dir` |
| `ecc` | `everything-claude-code` installiert in `~/.claude/` |
| `superpowers` | `superpowers` via `--plugin-dir` |


---

## Punktzahlen

| Harness | **Gesamt** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Lauf-Ökonomie

| Harness | Turns | Dauer | Kosten | Dateien (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## Vergleich der Landingpages

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Vollständige Vergleiche je Bildschirm (World Builder, KI-Panel, Galerie, Save→Reload-Zustand) finden Sie im [GitHub-Benchmark-Bericht](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).


---

## Wie die Achsen berechnet werden

| Achse | Gewicht | Schlüsselsignale | Tooling |
|---|---|---|---|
| **Funktional** | 35 | Build-Exit, Dev-Server bootet (HTTP 200 ≤45s), 5 User-Journey-Checks, Lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Spec** | 15 | 13 explizite Prompt-Deliverables, Bonus für reale API | LLM-Judge mit klammerausgeglichenem JSON-Extraktor |
| **Visual** | 20 | Anti-Patterns, kindgerechte UX, Konsistenz des Design-Systems, Barrierefreiheit | LLM-Judge über Screenshots |
| **Engineering** | 20 | Code-Breite, TS strict, maximale Dateigröße + Ordnertiefe, Deferred-Stub-Marker, keine hardcodierten Keys | statische Analyse (jq + grep + find) |
| **Effizienz** | 10 | Turns bis zur Fertigstellung, Wall-Clock-Dauer, Kosten pro Datei | `claude -p`-Ergebnis-JSON |

Spec- und Visual-Judges laufen 3-mal pro Harness via `judge-multi.sh`, und die Item-Scores werden über die Runden gemittelt. Die Implementierung liegt unter [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).


---

## Einschränkungen

1. **superpowers-Prompt-Override** — notwendig, damit der Harness im nicht-interaktiven Modus funktioniert (sein `<HARD-GATE>`-Brainstorming-Skill blockiert Single-Shot-Läufe). Das Ergebnis spiegelt wider, „was superpowers leisten kann, sobald das Gate umgangen ist", nicht einen reinen Eins-zu-eins-Vergleich.
2. **Multi-Judge-Mittelung bei Spec + Visual, Single-Run-Journey** — Journey-Bewertung erfordert einen laufenden Dev-Server und bleibt daher Single-Run. Behandeln Sie Journey-Lücken unter ~2 Punkten als Rauschen. Die Stichprobengröße beträgt 1 Build pro Harness, bei oma ist es der letzte von 4: Sie erreichten 88.0, 75.5, 77.1 und 80.0 Punkte und kosteten $6.57, $8.19, $6.24 und $4.04. Zwischen diesen Builds wurden omas Skills geändert, und vor der letzten Bewertung (80.6) wurde ein Farbverlauf in der Hero-Überschrift von Hand entfernt.
3. **Kostennormalisierung** — die Effizienz-Achse verwendet Kosten pro Datei; absolute Kosten ($1.28–$4.04 in der Tabelle) fließen nicht in den Score ein.
4. **omas Lint-Punkte wurden ohne Prüfung vergeben** — sein Build hat ein `next lint`-Skript ohne Konfiguration, daher lief Lint nie, und die Bewertung vergibt in diesem Fall die vollen 5 Punkte. vanilla, ecc und superpowers erhielten 0, weil ihr Lint lief und fehlschlug.


---

## Reproduzieren

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

Das vollständige Narrativ pro Harness, die Roh-Scores und die Screenshots werden unter [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md) gepflegt — diese Datei wird von `build-report.sh` aus den `multiaxis/*.json` jedes Laufs generiert und ist daher stets mit den neuesten Scoring-Artefakten synchron.

---

## Code-Intelligence (`oma-code`)

Das ist ein getrennter Test. Am 27. Dezember 2026 beantworteten drei Werkzeuge dieselben 883 Fragen zu neun öffentlichen Repositories in TypeScript oder JavaScript, Python und Dart: `oma-code 0.3.1`, Serena 2.1.0 und Gortex 0.64.14. Keines der Werkzeuge hatte vorher eine dieser Fragen gesehen. Jedes wurde einmal gefragt, und seine erste Antwort zählt. Serena bekam die Python-Fragen in zwei Konfigurationen, jeweils einmal, und die bessere zählt.

### Richtige Antworten

| | Gefragt | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 von 265 |
| **Alle** | **883** | **874** | **869** | **677 von 853** |
| Richtig, ohne die 30 Fragen, die Gortex nicht anbietet | | 98.9% | 98.4% | 79.4% |
| Richtig, wenn jede Art so oft zählt, wie Agenten sie stellen | | 99.2% | **99.97%** | 91.6% |
| Falsch, oder unvollständig ohne Hinweis | | 9 | **7** | 98 |

`oma-code` liegt bei TypeScript und JavaScript vorn, bei Verwendungen und Definitionen, wo es alles richtig hat. Serena hat bei Python und Dart alles richtig und liegt vorn, wenn jede Art so oft zählt, wie Agenten sie stellen. Über alle Arten hinweg liegen die beiden so dicht beieinander, dass der Unterschied Zufall sein kann. Von 100 ihrer Aufrufe suchen 89 nach Text, und dort haben beide alles richtig. 4 fragen nach Dateien per Name und 4 nach Fehlern, und dort hat nur Serena alles richtig. Die neun falschen Antworten von `oma-code` sind acht Dateilisten mit einigen Dateien zu viel und ein Fehler, den der Compiler des Projekts nicht meldet. `0.3.2` behebt die Listen. `0.3.3` behebt diesen Fehler, der von einer Konfiguration in einem anderen Ordner kam.

### Zeit und Speicher

Der Median für eine Frage, wenn alles warm ist, und in Klammern, worunter 95 von 100 bleiben.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Textsuche | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Dateien nach Name | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Verwendungen eines Symbols | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Definition | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Fehler einer Datei | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` startet für jede Frage einen neuen Prozess, hat keinen Index und behält dazwischen keinen Speicher. Die anderen beiden sind Server mit einem Index. Auf drei anderen Repositories gab Serena seine erste Antwort nach 5 bis 22 s und Gortex nach 16 bis 47 s, wenn nichts vorbereitet war, `oma-code 0.3.0` nach 0.1 s. Am Ende belegten die Server 0.2 bis 2.8 GB Speicher.

### In den Händen eines Agenten

Diese Fragen zeigen, ob eine Antwort richtig ist, nicht, ob ein Agent damit besser arbeitet. Ein kleiner Versuch am 27. Dezember 2026 hat genau das untersucht: Claude Code mit Sonnet 5.6 erledigte drei Aufgaben in drei öffentlichen Projekten, jeweils zweimal allein mit Textsuche, mit `oma-code 0.3.1`, mit Serena 2.1.0 und mit Gortex 0.64.14. Alle 24 Durchläufe lösten ihre Aufgabe, daher sagt der Versuch nichts darüber aus, welches Werkzeug dabei hilft, mehr Aufgaben zu lösen. Auch den Preis für das Modell senkte kein Werkzeug. Dieser Preis ergibt sich daraus, wie viel Text das Modell während einer Aufgabe liest und schreibt, nicht daraus, wie schnell ein Werkzeug antwortet. Verglichen mit der Textsuche allein war er mit `oma-code` 1.12-mal so hoch, mit Serena 1.10-mal und mit Gortex 1.63-mal so hoch. Bei `oma-code` und Serena kann das Zufall sein. Gortex meldete auf dem Windows-Rechner des Versuchs nach einer Änderung kaum jemals einen Fehler, sodass sein Wert anderswo abweichen kann.

### Was nicht fair oder nicht sicher ist

- Wir haben die Fragen selbst geschrieben und die Antworten selbst bewertet. Die Fragen sind nicht veröffentlicht, weil spätere Versionen sie erneut gestellt bekommen, daher kann noch niemand diesen Test wiederholen.
- Serena und Gortex liefen in der besten von mehreren dokumentierten Konfigurationen, mit fertigem Index und mit längeren Zeitlimits als ein Nutzer sie hat. Für Python wurde Serena in zwei Konfigurationen gefragt: mit Pyright hatte es 297 richtige Antworten, mit `ty` 287. Die Fragearten stammen von Agenten, die Serena als Werkzeug nutzten.
- Die richtigen Antworten für Verwendungen, Definitionen und Fehler stammen aus denselben Engines, die die Werkzeuge verwenden. Pyright, `tsserver` und der Dart Analysis Server, die Serena ausführt, lieferten die erste Liste. TypeScript 7 und `ty`, die in `oma-code` stecken, prüften sie für TypeScript und Python. Wo sie abwichen, haben wir den Code gelesen.
- `oma-code` war nach einem früheren Test derselben Art repariert worden. Es wurden nur die drei Sprachen gefragt, die es kennt. Die anderen beiden kennen viele mehr und können außerdem bearbeiten, umbenennen und Aufrufe verfolgen.
- Die drei wurden nicht abwechselnd gefragt, und der Rechner war mit anderer Arbeit beschäftigt. Kleine Zeitunterschiede bedeuten nichts.

Alle Fragearten, der frühere Test und die Bedingungen: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). Was `oma-code` beantwortet und wie man es einrichtet: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
