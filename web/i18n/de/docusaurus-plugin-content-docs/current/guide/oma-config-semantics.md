---
title: "Anleitung: Semantik von oma-config.yaml"
sidebar_label: Konfigurationsladung
description: Wie OMA globale und projektbezogene YAML-Einstellungen und lokale Overrides zusammenführt.
---

## Überblick

OMA liest globale Standardwerte aus `$OMA_HOME/.agents/` (Standard `~/.oma/.agents/`)
und legt anschließend das nächste Projektverzeichnis `.agents/` darüber, das oberhalb des Arbeitsverzeichnisses gefunden wird.
Jeder Bereich kann diese Ebenen haben:

- **Gemeinsam:** `oma-config.yaml`.
- **Lokal:** `oma-config.local.yaml`.

Gemeinsame und lokale Projekteinstellungen überschreiben globale Einstellungen. Verschiedene übergeordnete
Projektstämme werden nie zusammengeführt; auch ein leeres nächstes `.agents/` bildet eine Projektgrenze.
Globale Standardwerte ändern die Projektidentität nicht. Unterstützte Schlüssel und Standardwerte finden Sie in der
[Konfigurationsreferenz](/docs/guide/configuration-reference).

## Ablauf der Auflösung

OMA führt dieselben Schritte für den globalen Bereich und für den nächsten Projektbereich aus und führt dann beide Ergebnisse zusammen:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Wenn kein Projektverzeichnis `.agents/` gefunden wird oder die Suche das globale Verzeichnis `.agents/` selbst erreicht, wird nur das globale Ergebnis verwendet.

## Vorrangtabelle {#precedence-table}

Spätere Zeilen haben Vorrang. Normale Maps werden rekursiv zusammengeführt; Arrays, Skalare und `null` ersetzen den früheren Wert.

| Reihenfolge | Ebene | Regel |
|:-----:|-------|------|
| 1 | Globale `oma-config.yaml` | OMA liest die gemeinsame Konfiguration aus `.agents/oma-config.yaml`. |
| 2 | Globale `oma-config.local.yaml` | Eine fehlerhafte lokale Datei bricht das Laden der Konfiguration ab. |
| 3 | Projekt-`oma-config.yaml` | Nächstes Projektverzeichnis `.agents/` im oder oberhalb des Arbeitsverzeichnisses. |
| 4 | Projekt-`oma-config.local.yaml` | Eine fehlerhafte lokale Datei bricht das Laden der Konfiguration ab. |
| 5 | `OMA_MODEL_PRESET` | Ein nichtleerer Wert ersetzt `model_preset` für diesen Prozess. Ein leerer Wert ist ein Fehler. |

:::tip[Welche Datei bearbeite ich?]
OMA liest die gemeinsame Konfiguration aus `.agents/oma-config.yaml`. Innerhalb jedes Bereichs überschreibt `oma-config.local.yaml` die Einstellungen aus `oma-config.yaml`. `oma doctor --profile` listet die geladenen Dateien unter **Configuration sources** auf.
:::

Für eine lokale Projektüberschreibung tragen Sie nur die geänderten Blätter in die lokale Datei ein. So kann beispielsweise eine lokale Modellauswahl aus der gemeinsamen Datei herausgehalten werden:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Führen Sie den Befehl aus dem Projekt aus, damit das nächste `.agents/`-Verzeichnis ausgewählt wird. Eine fehlerhafte lokale Datei führt zu einem deutlichen Fehler; korrigieren oder entfernen Sie sie vor dem nächsten Versuch.

## Konfiguration prüfen

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Führe `oma update` aus, um eine ältere CUE-Konfiguration zu migrieren. OMA sichert die Originaldateien und konvertiert bearbeitete Einstellungen, wenn `cue` verfügbar ist. Schlägt die Konvertierung fehl, bleibt die alte Datei erhalten. Übertrage ihre Einstellungen in die passende gemeinsame oder lokale YAML-Datei.

| Symptom oder Meldung | Ursache | Lösung |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | Die Variable ist exportiert, aber leer | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Tippfehler oder ein Name, der unter dem entfernten Schlüssel `custom_presets` definiert war | Verwenden Sie ein in der Fehlermeldung genanntes Preset |
| `Legacy preset name "..." is no longer valid` | Ein Schlüssel aus der Zeit vor der Umbenennung, etwa `claude-only` | Benennen Sie ihn wie in der Meldung angegeben um oder führen Sie `oma update` aus |
| `[model-registry] User inline model "..." failed validation` | Ein unvollständiger oder ungültiger `models:`-Eintrag | Siehe [Modell-Slugs inline angeben](/docs/guide/per-agent-models#inlining-model-slugs) |

## Standardwerte

| Schlüssel | Standardwert | Wann angewendet |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Beide Dateien fehlen oder der Schlüssel fehlt |
| `serena.mode` | `bridge` | Beide Dateien fehlen oder der Schlüssel fehlt |
| `serena.auto_update` | `true` | Beide Dateien fehlen oder der Schlüssel fehlt |
| `telemetry` | `false` | Beide Dateien fehlen oder der Schlüssel fehlt |
| `vendor_auto_update` | nicht gesetzt | Beide Dateien fehlen oder der Schlüssel fehlt; die Update-Einstellungen der Vendors bleiben dann unverändert |
| `language` | `en` | Beide Dateien fehlen oder der Schlüssel fehlt |
| `model_preset` | Erforderlich | Die ausgelieferte Projektvorlage verwendet `auto`; das Schema verlangt einen nichtleeren Wert. |
| `translation_voice` | `balanced` | Beide Dateien fehlen oder der Schlüssel fehlt |
| `timezone` | Systemzeitzone | Beide Dateien fehlen oder der Schlüssel fehlt |

## Begründung der Lesereihenfolge

Bearbeiten Sie `~/.oma/.agents/oma-config.yaml` (mit gesetztem `OMA_HOME`: `<OMA_HOME>/.agents/oma-config.yaml`)
für benutzerweite Standardwerte. Gemeinsame und lokale Projektdateien überschreiben diese Standardwerte,
ohne Einstellungen aus nicht zugehörigen übergeordneten Projekten zu erben. Eine Projektauswahl von `none`
für das semantische Gedächtnis überschreibt eine globale AgentMemory-Auswahl.

## Hinweise {#notes}

- `language` in `oma-config.yaml` steuert die Antwortsprache des Agenten. Die Installation behält einen gespeicherten Wert sowohl im interaktiven als auch im unbeaufsichtigten Modus bei. Neue Installationen lesen `LC_ALL`, dann `LC_MESSAGES`, dann `LANG` und fallen auf das Locale der Laufzeit zurück, wenn keines gesetzt ist. Regionale, Schrift- und Encoding-Suffixe werden auf eine unterstützte Basissprache abgebildet; nicht unterstützte Locales, `C` und `POSIX` verwenden `en`. Es gibt keine Sprachabfrage. Warnmeldungen von Installation und Update verwenden das System-Locale (`$LANG`).
- `auto_update_cli` berücksichtigt Projektüberschreibungen vor globalen Standardwerten und ist standardmäßig aktiviert, wenn keiner der beiden Bereiche den Schlüssel setzt.
- `telemetry` (Standard `false`) wird über `oma install`, `oma update` oder `oma link` auf die jeweilige Deaktivierungsoption des Vendors abgebildet: Claude `DISABLE_TELEMETRY` und `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen `privacy.usageStatisticsEnabled`, Codex `analytics.enabled` und `feedback.enabled`, Grok `[features] telemetry` sowie Antigravity (agy) `enableTelemetry` in `~/.gemini/antigravity-cli/settings.json`. Mit `telemetry: true` aktivieren Sie die Telemetrie wieder, indem OMAs Deaktivierung für diesen Vendor entfernt wird.
- `vendor_auto_update` ist standardmäßig nicht gesetzt, und oma lässt die Update-Einstellungen jedes Vendors dann unverändert. `false` schreibt bei `oma install` / `oma update` / `oma link` die Deaktivierung des jeweiligen Vendors: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` und Qwen `general.enableAutoUpdate` in der Projektkonfiguration; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` und Copilot `autoUpdate` in der Benutzerkonfiguration der jeweiligen CLI, sobald diese CLI ihr Konfigurationsverzeichnis angelegt hat. `true` entfernt die Deaktivierungen, die oma geschrieben hat. Antigravity, Cursor, pi, Command Code, ZCode und Hermes haben keine Deaktivierung in einer Konfigurationsdatei und werden nicht geändert.
- `diagram` ist ausgemustert und wird ignoriert: `archify` und `stack-diagram` werden jetzt direkt als Upstream-Agenten-Skills aufgelöst, ohne eigenen CLI-Befehl und ohne Konfigurationsabschnitt. Siehe [Diagramm-Engine](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` drosselt die Prüfungen auf die neueste Version der HyperFrames-Toolchain pro Lauf (`oma video compose`, `oma update`); die Skills heygen-com/hyperframes werden über die skills-CLI installiert.
- `market` (`path|python|save_dir`) konfiguriert die installierte `last30days`-Engine hinter `oma market`; `managed|channel|check_interval_min` sind veraltet und werden ignoriert. Siehe [Marktforschung](/docs/guide/market-research).
- Das typisierte Laufzeitschema umfasst `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` und die sparsamen Skill-Abschnitte. Ausgelieferte Vorlagen enthalten außerdem verbrauchereigene Blöcke wie `scm`, `memory`, `serena_reaper` und `mcp`; deren Verbraucher besitzen die jeweiligen Unterschlüssel. Leiten Sie aus dieser Liste keinen Schlüssel ab, sondern verwenden Sie die [Konfigurationsreferenz](/docs/guide/configuration-reference) und den Leitfaden des jeweiligen Features.
- Das direkte Bearbeiten von `oma-config.yaml` ist sicher. `oma install` und `oma update` ersetzen Felder auf Regex-Ebene und bewahren benutzerseitig bearbeitete Schlüssel, die sie nicht verwalten (z. B. eigene `agents:`-Überschreibungen oder `session.quota_cap`).
- `oma update` hängt zusätzlich Top-Level-Schlüssel an, die die ausgelieferte Vorlage definiert, die Ihre Datei aber nicht enthält (mit Vorlagenstandards unter einem Marker `# Added by oma update`). Bereits vorhandene Schlüssel werden nie geändert; ihr Inhalt bleibt byte-identisch. Absichtlich gelöschte Schlüssel erscheinen mit dem Vorlagenstandard erneut. Setzen Sie den Wert ausdrücklich, statt den Schlüssel zu löschen, wenn Sie ihn deaktivieren möchten.
