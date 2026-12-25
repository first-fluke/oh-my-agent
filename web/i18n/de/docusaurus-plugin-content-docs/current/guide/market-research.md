---
title: "Anleitung: Marktforschung (last30days-Engine)"
sidebar_label: Marktforschung
description: So führt der oma-market-Skill eine Recherche von Community-Signalen mit der Upstream-Engine mvanhorn/last30days aus, die über die skills-CLI als Skill installiert wird — mit dem market-Konfigurationsabschnitt, oma market resolve / update / run, der detect-trap-Sperre, der Zuordnung von Intentionen zu Frameworks und Fehlerfällen.
---

# Marktforschung

`oma-market` beantwortet die Frage „Was sagen Menschen in den letzten N Tagen tatsächlich über X?“ — mit Schmerzpunkten, Trends, Wettbewerber-Sentiment und Discovery aus Community-Quellen mit echten Interaktionszahlen: Reddit (Upvotes und Top-Kommentare), X, YouTube-Transkripte, TikTok, Instagram, Hacker News, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, das Web und weitere Quellen.

Die Recherche selbst läuft auf der Upstream-[**last30days**](https://github.com/mvanhorn/last30days-skill)-Engine (MIT, Python 3.12+). oh-my-agent forkt sie nicht: Die Engine wird über die [skills-CLI](https://github.com/vercel-labs/skills) als Agent-Skill installiert, und oh-my-agent führt vor jedem Lauf Gates aus und ergänzt eine strategische Framework-Schicht. Release-Rhythmus, Star-Zahl und Provider-Abdeckung gehören zum Upstream-Projekt und können sich ändern.

---

## Schnellstart

Fragen Sie Ihren Agenten in normaler Sprache. Formulierungen wie „Marktforschung“, „Schmerzpunkte“, „Wettbewerbsanalyse“, „Voice of Customer“ oder „Trenderkennung“ aktivieren den Skill `oma-market`:

```text
Finde die wichtigsten Schmerzpunkte, die Entwickler in den letzten 30 Tagen zu VS Code Remote Containers melden.
Vergleiche das Community-Sentiment zu Cursor vs Windsurf über die letzten 90 Tage, frameworks swot,5f.
```

| Steuern mit | Wirkung |
|---|---|
| „A vs B“ oder `--vs B` | Wettbewerber-Intention: Upstream-Vergleichsablauf + SWOT + Porter's 5F |
| `--days 7`, `30`, `90` oder `180` | Recherchezeitraum |
| `--intent pain`, `trend`, `competitor` oder `discovery` | Überschreibt die automatische Klassifizierung der Intention |
| `--frameworks none` oder eine Liste wie `swot,5f,pestel` | Schaltet Framework-Abschnitte ab oder wählt sie aus |

Das Ergebnis ist ein einzelnes Briefing unter `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`. Die erste Zeile ist das Engine-Badge (`🌐 last30days · <topic> · <window> · v<version>`), gefolgt von der ausformulierten Zusammenfassung der Engine mit Inline-Links, den Framework-Abschnitten und dem Engine-Footer, der übersprungene Quellen auflistet.

| Läuft ohne Schlüssel | Benötigt den Upstream-Einrichtungsassistenten (Schlüssel oder Cookies) |
|---|---|
| Reddit, Hacker News, GitHub, Polymarket, Web; arXiv, Techmeme und Digg, sobald ihre Hilfs-CLIs installiert sind (das erledigt der Setup-Assistent) | X, YouTube-Transkripte, TikTok, Instagram und weitere schlüsselpflichtige Quellen; übersprungene Quellen werden im Footer aufgeführt |

---

## Engine installieren (Python 3.12+ erforderlich) {#always-the-latest-engine--nothing-to-install}

```bash
oma market update   # asks, then installs the version that OMA has reviewed, or moves an installed one to it
```

```bash
# Illustrative output; the version, install path, and Python version vary.
oma market resolve
# engine:   last30days
# reason:   last30days 3.21.1 via home:~/.agents/skills
# root:     ~/.agents/skills/last30days
# skill:    ~/.agents/skills/last30days/SKILL.md
# version:  3.21.1
# python:   python3.14 (3.14.7, PATH)
# save_dir: <workspace>/.agents/results/market/raw
```

- `resolve` liest nur installierte Skill-Verzeichnisse und greift nie auf das Netzwerk zu. Ist nichts installiert, ist das Ergebnis nicht ok und nennt `oma market update`.
- `oma market update` fragt vor der Installation, denn die Engine ist das Programm eines anderen Autors. Unter einem Agenten und mit `--json` kann niemand antworten: Dann installiert der Befehl nichts und meldet das. Der Agent fragt daraufhin Sie und führt `oma market update --yes` aus.
- `oma update` rührt die Engine nicht an. Führen Sie danach `oma market update` aus: Ein neues OMA-Release kann [eine neuere geprüfte Version](../core-concepts/skills.md#skills-from-other-repositories) mitbringen.
- Python: `LAST30DAYS_PYTHON` → `market.python` → `python3.14`, `python3.13`, `python3.12`, `python3`, `python` aus dem PATH (mindestens 3.12) → `uv python find '>=3.12'`. Wenn keine Version gefunden wird, ist `resolve` nicht erfolgreich und gibt einen Installationshinweis aus; der Skill beendet sich, statt auf reine Websuche zurückzufallen.
- Engine-Konfiguration und API-Schlüssel liegen in `~/.config/last30days/` (vom Upstream-Einrichtungsassistenten mit Ihrer Zustimmung geschrieben) und bleiben daher bei Engine-Updates erhalten.

Auflösungsreihenfolge (der erste Treffer gewinnt): `market.path` → `LAST30DAYS_HOME` → installierte Skill-Verzeichnisse (`.agents|.claude|.codex|.cursor|.qwen|.kiro|.gemini|.copilot/skills/last30days` im Projekt, dann unter `~`, dann `~/.config/agents/skills/last30days` und der Claude-Code-Plugin-Cache). Eine Installation als Claude-Code-Plugin wird über `/plugin` aktualisiert, nicht über `oma market update`.

```bash
oma market run -- --help     # the engine's own flags (without `--`, oma prints its own help)
```

Frühere Releases hielten eine eigene Kopie unter `~/.cache/oma-market/` vor. Sie wird nicht mehr gelesen; Sie können sie löschen.

---

## Konfiguration

```yaml
market:
  path: null                      # explicit engine dir (pin)
  python: null                    # interpreter override
  save_dir: .agents/results/market/raw
```

`managed`, `channel` und `check_interval_min` sind veraltet: Sie werden weiterhin validiert, aber ignoriert, und `resolve` gibt eine Warnung aus, solange sie gesetzt sind.

---

## So läuft ein Durchgang ab

```mermaid
flowchart TD
  trap["oma market detect-trap"] -->|"exit 2: refused"| reframe["Show the reframe; engine not run"]
  trap -->|ok| resolve["oma market resolve --json"]
  resolve -->|"ok: false"| stopNode["Stop with the update or Python hint"]
  resolve -->|"ok: true"| contract["Read the engine SKILL.md"]
  contract --> run["oma market run (same args as upstream)"]
  run --> synth["Synthesize per OUTPUT CONTRACT + frameworks"]
  synth --> check["Write the brief, then self-check the written file"]
```

1. `oma market detect-trap "<topic>"` — verweigert Keyword-Trap- und demografische Shopping-Themen (Exit 2) und schlägt eine neue Formulierung vor. Ein leeres Thema oder eines mit mehr als 200 Zeichen endet mit Exit 4.
2. `oma market resolve --json` — Engine und Python; bei `ok: false` wird angehalten.
3. Der Agent liest die `SKILL.md` der aufgelösten Engine vollständig und folgt ihr: Einrichtungsassistent beim ersten Lauf, Auflösung von Handles/Subreddits/Hashtags vor der Recherche (wenn WebSearch verfügbar ist), Query-Planung und das Precondition-Gate.
4. `oma market run "<topic>" <flags> --emit=compact` — identische Argumente wie beim Upstream-Aufruf `python3 scripts/last30days.py`; `--save-dir` wird aus `market.save_dir` ergänzt.
5. Die Synthese folgt dem Upstream-OUTPUT-CONTRACT (Badge in der ersten Zeile, die Prosavorlage der Engine, ihre nummerierten LAWs). Anschließend fügt oma zwischen dem Engine-Hauptteil und dem Engine-Footer Framework-Abschnitte ein, die ausschließlich auf Engine-Cluster verweisen:

| Intention | Aufbereitung durch die Engine | Frameworks |
|---|---|---|
| pain | Beschwerdeorientiertes Thema, `--days 30`, bei dünner Datenlage `--deep` | SWOT |
| trend | `--days 7/30/90/180`; „Was ist angesagt?“ läuft als Discovery | SWOT |
| competitor | `"A vs B"` → Upstream-Vergleichsablauf | SWOT + Porter's 5F |
| discovery | `--discover`, danach Folgeabfragen mit `--drill` | SWOT + PESTEL |

6. `.agents/results/market/{topic-slug}-{YYYYMMDD}.md` wird geschrieben; anschließend läuft die Selbstprüfung gegen die geschriebene Datei, und vor der Auslieferung des Briefings wird korrigiert und erneut geprüft.

---

## Fehlerfälle

| Situation | Ergebnis |
|---|---|
| Thema von detect-trap abgelehnt | Neue Formulierung wird angezeigt; die Engine läuft nicht. `--force` erst nach ausdrücklicher erneuter Bestätigung des Benutzers verwenden |
| Engine nicht installiert | `ok: false`; der Agent fragt Sie und führt dann `oma market update --yes` aus (installiert sie mit der skills-CLI) |
| Kein Python 3.12+ | `ok: false` mit Installationshinweis (brew / apt / `uv python install 3.12`), oder `LAST30DAYS_PYTHON` / `market.python` setzen; kein Ersatz durch reine Websuche |
| `oma market update` schlägt fehl | Der Fehler der skills-CLI wird angezeigt; eine vorhandene Installation funktioniert weiter |
| Quellen ohne Schlüssel | Werden innerhalb der Engine übersprungen und im Footer aufgeführt; über den Upstream-Einrichtungsassistenten aktivieren |

---

## Nächste Schritte

- [Content- und Recherche-Workflows](./content-and-research.md) — die passende Fähigkeit für andere Recherche- und Dokumentaufgaben wählen
- [Skills aus anderen Repositories](../core-concepts/skills.md#skills-from-other-repositories) — welche Version eines fremden Skills Sie bekommen
- [Semantik von oma-config.yaml](./oma-config-semantics.md) — wie der Abschnitt `market:` zusammengeführt wird
- [CLI-Befehle: market](../cli-interfaces/commands.md#market) — vollständige Optionsliste
- Upstream: [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill)
