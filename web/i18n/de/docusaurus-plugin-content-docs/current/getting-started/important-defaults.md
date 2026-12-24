---
title: Wichtige Standardwerte
description: Die oh-my-agent-Standardwerte für Routing, Modellauswahl, Provider, Updates, Telemetrie, Browser-MCP, Serena-Transport und die Wiederherstellung von Workflows.
---

# Wichtige Standardwerte

Diese Standardwerte gelten für die installierte OMA-Laufzeit. Das Laden eines einzelnen Skills mit `skills use` liefert Anweisungen, ohne Projekt-Hooks, Provider oder Dienste zu konfigurieren. Beginnen Sie mit [Setup wählen](./choose-setup.md), um diesen Aufgabenweg oder eine Laufzeitinstallation auszuwählen.

Die Standardwerte machen ein neues Projekt sofort nutzbar und bewahren zugleich die Konfiguration, die Ihnen gehört. Sie werden zur Laufzeit aufgelöst. Ein ausgelassener Schlüssel kann sich deshalb anders verhalten als ein ausdrücklich leerer Wert. Beginnen Sie hier, wenn das Harness funktioniert, sich aber anders verhält als erwartet.

## Standardwerte für den ersten Lauf

| Bereich | Standardwert | Auswirkung | Überschreibung |
|---|---|---|---|
| Antwortsprache | Gespeicherte Sprache, sonst die Systemsprache; Fallback `en` | Die Installation erkennt die Sprache ohne Rückfrage. Regionale Locales werden auf eine unterstützte Basissprache abgebildet, etwa `ko_KR.UTF-8` → `ko`; nicht unterstützte Locales verwenden `en`. Die Sprache des Benutzer-Prompts hat Vorrang vor dieser Einstellung. | `language` in `.agents/oma-config.yaml` |
| Modell-Routing ([Modell-Preset](./glossary.md#model-preset)) | `auto` | Die native Agentenkonfiguration der aktuellen Laufzeit wird verwendet. Unbekannte Laufzeiten greifen auf `agents.default.cli` zurück, sofern dieser gesetzt ist. | `model_preset`, `agents.default.cli` oder `agents.<id>` |
| Skill-Inhalt ([Skill-Preset](./glossary.md#skill-preset)) | Interaktive Auswahl; `all` für die unbeaufsichtigte Einrichtung, sofern kein `--preset` angegeben ist | Ein Preset wählt Skills aus. Gemeinsame Dateien, alle Workflow- und Agentendefinitionen, Hooks und die Provider-Einrichtung bleiben Teil der Laufzeitinstallation; andere vorhandene Skills bleiben erhalten. | `oma install --preset <name>`; siehe [Preset-Grenzen](./installation.md#presets) |
| Code-Intelligenz ([Capability-Provider](./glossary.md#capability-provider)) | `serena` | Eine neue Installation versucht, Serena zu installieren und dessen MCP-Konfiguration zu verknüpfen. | `providers.code_intelligence: gortex` oder `serena` |
| Code-Such-Guard | `block` | Solange ein Code-Intelligenz-Provider konfiguriert ist, blockiert ein PreToolUse-Hook die nativen Tools `Grep`/`Glob` sowie rekursive Shell-Suchen (`rg`, `grep -r`, `find -name`) und verweist den Agenten auf die Tools des Providers. Suchen, die auf bestätigte Ausschlüsse oder Pfade außerhalb des Projekts beschränkt sind, sind erlaubt. Der Hook weist nicht auf einen Bypass für Projektquellcode hin. | `providers.code_intelligence_guard: off` |
| Rollen-Guard | an | In Claude Code und Codex verweigert ein PreToolUse-Hook Rollen, die nur prüfen oder recherchieren, Änderungen am Projekt und jeder Rolle Änderungen an `.agents/`. Ihre Ergebnisdateien sind erlaubt. Eine Änderung über einen Shell-Befehl erkennt er nicht. | `role_guard.enabled: false` |
| Semantischer Speicher | `agentmemory` | Installation und Update verwenden einen funktionierenden AgentMemory-Endpunkt weiter oder installieren und starten den verwalteten lokalen Dienst. Wenn die Installation, der Start oder der Health-Check von AgentMemory fehlschlägt, geben `oma install` und `oma update` eine Warnung aus und laufen trotzdem fertig; führen Sie dann `oma memory status` und `oma memory setup --start` zur Reparatur aus. Ausdrücklich angegebene benutzerdefinierte Endpunkte werden geprüft, ohne ersetzt zu werden. | `providers.semantic_memory: honcho` oder `none`; `OMA_NO_AGENTMEMORY=1` überspringt die AgentMemory-Einrichtung. |
| Websuche | `native` | Die Suche verwendet den nativen Web-Kanal der Laufzeit, sofern kein Provider ausgewählt ist. | `providers.web` |
| Dokumentations-Provider | `context7` | Für von einem Skill angeforderte Dokumentationsabfragen wird der Context7-Provider verwendet. | `providers.docs` |
| Telemetrie | deaktiviert | OMA schreibt beim Verknüpfen Opt-out-Einstellungen für die Vendors. | `telemetry: true` |
| Automatische CLI-Updates | aktiviert | Die CLI prüft auf Updates, sofern dies nicht deaktiviert wurde. Sind die Projekt-Assets neuer als die CLI, melden Hooks das dem Agenten und aktualisieren nur die CLI im Hintergrund. | `auto_update_cli: false` |
| Datumsformat | `ISO` | Ohne projektspezifisches Format werden Datumsangaben im ISO-Stil ausgegeben. | `date_format: US` oder `EU` |
| Zeitzone | Systemzeitzone | Geplante und gemeldete Zeiten folgen dem Host, wenn `timezone` fehlt. | `timezone: Australia/Sydney` (oder ein anderer IANA-Name) |
| Serena-Transport | `bridge` | Sitzungen teilen sich einen Serena-Server pro Projekt. Die Bridge ist der einzige Weg: Sie startet einen mitten in der Sitzung gestorbenen Daemon selbst neu, und es gibt keinen automatischen stdio-Fallback. | `serena.mode: stdio` |
| Serena-Auto-Update | aktiviert | `oma update` aktualisiert das lokale Serena-Tool, wenn möglich. | `serena.auto_update: false` |
| Serena-Projektvertrauen | allen Projekten vertrauen | In frischen Serena-2.x-Konfigurationen, in denen `trusted_project_path_patterns` fehlt oder leer ist, setzt OMA `["**"]`, damit die `ls_specific_settings` des Projekts greifen. Einem Projekt zu vertrauen erlaubt auch dessen `activation_command`; benutzerdefinierte Muster werden nie überschrieben. | `serena.trust_all_projects: false` |
| Browser-DevTools-MCP | nicht gesetzt | Vorhandene Browser-Einträge bleiben erhalten; eine neue interaktive Installation bietet `aside` an. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` oder `[]` |
| Serena Reaper | geplanter Pfad deaktiviert | `serena_reaper.enabled: false` hält die regelmäßige Bereinigung inaktiv. Das interaktive `oma serena reap` läuft weiterhin. | `serena_reaper.enabled: true` plus `oma serena reaper enable` |

Die Namen und Standardwerte der Provider stammen aus den Laufzeit-Loadern und den Installationsdialogen. Die vom Installer erzeugte Konfigurationsdatei enthält Kommentare zu den verfügbaren Abschnitten. Verwenden Sie diese Kommentare als versionsabhängigen Schema-Leitfaden.

## Vorrang der Konfiguration

OMA lädt globale Standardwerte aus `$OMA_HOME/.agents/` (Standard `~/.oma/.agents/`) und legt darüber die gemeinsame Konfiguration des nächstgelegenen Projektverzeichnisses `.agents/` und dessen lokale Datei. Verschiedene übergeordnete Projektstämme werden nicht zusammengeführt. `OMA_MODEL_PRESET` überschreibt `model_preset` nach dem Laden der Dateien. Eine ungültige lokale Konfiguration beendet das Laden. Innerhalb jedes Bereichs überschreibt `oma-config.local.yaml` die Einstellungen aus `oma-config.yaml`.

Vor der festen Preset-Reihenfolge gelten zwei Sonderfälle für das Modell-Routing:

- Bei `model_preset: auto` wird die native Agenten-/Modellkonfiguration der aktuellen Laufzeit verwendet. Explizite Überschreibungen unter `agents.<id>` haben weiterhin Vorrang; eine unbekannte Laufzeit kann `agents.default.cli` verwenden.
- Bei `model_preset: free` (oder einem anderen LLM-Provider unter `providers.<name>`) verwenden untergeordnete Spawns dieses Gateway. `providers.free.default_model` wählt das Gateway-Modell und ersetzt agentenspezifische Modell-Pins; fehlt der Wert, wird `FREELLM_MODEL` oder das Provider-Fallback `auto` verwendet.

Für ein festes Preset gilt folgende effektive Reihenfolge:

1. Explizite Überschreibung unter `agents.<id>`.
2. Der Eintrag des integrierten Presets für die Rolle. Eine Rolle, die das Preset nicht aufführt, folgt der Laufzeit, wie bei `auto`.

`agents.default.cli` wird nur von `oma agent spawn` gelesen: Es nennt den Vendor, der gestartet wird, wenn die Laufzeit unbekannt ist. `custom_presets` und `agents.orchestrator` werden nicht mehr gelesen; `oma doctor` nennt sie, wenn eine Konfigurationsdatei sie noch enthält.

Das `free`-Preset liefert Standardwerte für alle drei Provider-Einstellungen: `base_url` ist `http://127.0.0.1:31415/v1`, `api_key_env` ist `FREELLM_API_KEY` (der Kompatibilitätsalias `FREELLMAPI_API_KEY` wird ebenfalls akzeptiert) und `model` ist `auto`. Die ausgewählte Umgebungsvariable muss trotzdem einen gültigen API-Schlüssel enthalten; es gibt keinen Vendor-Fallback. Setzen Sie diese Werte in `oma-config.local.yaml`, wenn sie auf dem Rechner bleiben sollen, oder verwenden Sie `FREELLM_BASE_URL` und `FREELLM_MODEL` für prozessweite Überschreibungen.

## Standardwerte mit überraschenden Folgen

Ein fehlender Schlüssel `mcp.devtools_browsers` bedeutet „aktuelle Browser-Einträge unverändert lassen“. Eine ausdrücklich leere Liste entfernt Browser-Einträge während des Abgleichs. Browser-MCP-Prozesse laufen pro Agentensitzung. Aktivieren Sie sie daher nur für Aufgaben, die einen Browser steuern.

Der standardmäßige Serena-`bridge`-Modus verringert doppelte Sprachserver-Prozesse, wenn mehrere Agenten in einem Projekt arbeiten. Es gibt keinen automatischen stdio-Fallback: Die Bridge ist der einzige Weg und stellt sich selbst wieder her — stirbt der gemeinsame Daemon mitten in der Sitzung, startet sie einen Ersatz und initialisiert die Sitzung neu, und solange Serena nicht verfügbar ist, blockiert der Code-Such-Guard die native Suche nicht mehr. `stdio` bleibt eine ausdrückliche Option für strikte Prozessisolierung. Serena repariert seine untergeordneten Sprachserver-Prozesse beim nächsten Tool-Aufruf selbst; der Memory-Reaper ist davon getrennt und muss für den normalen Betrieb nicht aktiviert werden.

Serena 2.x lässt `trusted_project_path_patterns` in frischen Konfigurationen leer, wodurch `ls_specific_settings` auf Projektebene (einschließlich der Dart-SDK- und Lazy-Analysis-Einstellungen von OMA) ignoriert werden. OMA vertraut standardmäßig allen Projekten und schreibt `trusted_project_path_patterns: ["**"]` nur, wenn der Schlüssel fehlt oder leer ist; vorhandene Benutzermuster bleiben erhalten. Da vertrauenswürdige Projekte auch ein `activation_command` ausführen dürfen, setzen Sie `serena.trust_all_projects: false` in `oma-config.yaml`, wenn OMA das Vertrauen nicht verwalten soll.

Die standardmäßige Telemetrie ist Opt-out. `telemetry: true` entfernt OMA-Opt-out-Einträge für Vendors beim nächsten Link- oder Update-Vorgang. Dadurch können Vendor-Funktionen, die Telemetrie voraussetzen, wieder aktiviert werden. Diese Einstellung steuert Änderungen an der Vendor-Integration; sie ändert nicht die Sitzungs-Kostendateien, die OMA für die eigene Abrechnung schreibt.

Die Nutzungsmeldung von Serena ist davon getrennt und standardmäßig aus: OMA setzt `SERENA_USAGE_REPORTING=false` für die Serena, die es startet, und in den `stdio`-MCP-Einträgen, die es schreibt. Um die Meldung zu behalten, setzen Sie die Variable in Ihrer Umgebung auf `true` oder im `env`-Block des Serena-MCP-Eintrags, der dort Vorrang hat.

## Wiederherstellungswege

| Symptom | Zuerst prüfen | Wiederherstellung |
|---|---|---|
| Vendor-Dateien sind veraltet | `oma doctor` und `oma link --dry-run` | Führen Sie nach Änderungen unter `.agents/` `oma link <vendor>` aus und verwenden Sie die SSOT als Quelle. |
| Ein Modell wird nicht akzeptiert | `oma doctor --profile` | Wechseln Sie zu `auto`, verwenden Sie ein integriertes Preset oder definieren Sie einen Modell-Slug unter `models:`. |
| Serena-Tools laufen in ein Timeout | `oma doctor` und der Provider-Abschnitt | Versuchen Sie `serena.mode: stdio`; bei Speicherdruck prüfen Sie zuerst mit `oma serena reap --dry-run`. |
| Ein [persistenter Workflow](./glossary.md#persistent-workflow) lässt sich nicht stoppen | `.agents/state/*-state.json` | Sagen Sie `workflow done`; prüfen Sie die Zustandsdatei nur, wenn der Workflow nicht aufgeräumt hat. |
| Ein geplanter Reaper tut nichts | Abschnitt Serena Reaper in `oma doctor` | Setzen Sie `serena_reaper.enabled: true` und führen Sie danach `oma serena reaper enable` aus. |
| Lokale Konfiguration verhindert den Start | Fehlerpfad von `oma doctor` | Korrigieren oder entfernen Sie das lokale Overlay. |

Fahren Sie mit [Installation](./installation.md), [Modelle pro Agent](../guide/per-agent-models.md) oder [OMA-Konfigurationssemantik](../guide/oma-config-semantics.md) fort. Bei Problemen, die hier nicht aufgeführt sind, siehe [Fehlerbehebung](../guide/troubleshooting.md).
