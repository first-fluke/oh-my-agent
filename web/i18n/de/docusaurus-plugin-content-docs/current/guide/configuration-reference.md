---
title: "Anleitung: Konfigurationsreferenz"
sidebar_label: Konfigurationsreferenz
description: Unterstützte Speicherorte der OMA-Konfiguration, Vorrang, typisierte Schlüssel, Standardwerte und Regeln für die Update-Zuständigkeit.
---

# Konfigurationsreferenz

OMA liest die Konfiguration aus `.agents/oma-config.yaml`. Ein lokales Overlay (`.agents/oma-config.local.yaml`) eignet sich für maschinenspezifische Einstellungen, die nicht in die gemeinsame Datei gelangen sollen.

Führen Sie dies in dem Projekt aus, dessen Konfiguration Sie prüfen möchten:

```bash
oma doctor --profile
```

Das erwartete Ergebnis ist ein aufgelöstes Profil mit dem ausgewählten Preset und dem Modellplan pro Agent. Meldet der Befehl einen Parse-Fehler, korrigieren Sie zuerst die nächste Konfigurationsebene, bevor Sie Modelleinstellungen ändern.

## Welche Datei gewinnt

Der Loader liest globale Standardwerte aus `$OMA_HOME/.agents/` (Standard
`~/.oma/.agents/`), läuft dann vom aktuellen Verzeichnis aus nach oben und stoppt beim
nächsten `.agents/`-Verzeichnis eines Projekts. In jedem ausgewählten Verzeichnis gilt:

1. `oma-config.yaml` liefert die gemeinsamen Werte.
2. Eine lokale Datei (`oma-config.local.yaml`) wird über das gemeinsame Ergebnis zusammengeführt.

Das gemeinsame/lokale Ergebnis des Projekts überschreibt das globale gemeinsame/lokale Ergebnis.
Wenn gesetzt, überschreibt `OMA_MODEL_PRESET` `model_preset` nach allen Dateiebenen.
Die vollständige Reihenfolge, ein Ablaufdiagramm und Hinweise zur Fehlerbehebung finden Sie unter
[Laden der Konfiguration](/docs/guide/oma-config-semantics#precedence-table).

Maps werden rekursiv zusammengeführt. Arrays, Skalare und `null` ersetzen den gemeinsamen Wert. Beide lokalen Formate gleichzeitig zu behalten ist ein Fehler. Eine fehlerhafte lokale Datei ist fatal, damit eine private Überschreibung nicht still ignoriert wird.

Verschiedene übergeordnete Projektstämme werden nicht zusammengeführt. Auch ein leeres nächstgelegenes
`.agents/` eines Projekts setzt diese Grenze. Die ausgemusterte Installation unter `~/.agents/`
ist Eingabe für die Migration und wird nicht als Projekt-Fallback gelesen. Globale Standardwerte ändern
weder die Identität noch den Speicherbereich des aktuellen Projekts.

## Schlüssel der obersten Ebene {#top-level-keys}

Die folgenden Schlüssel werden vom aktuellen Laufzeitschema oder von ausgelieferten OMA-Konsumenten gelesen. Ein als „sparsam“ markierter Schlüssel ist absichtlich teilweise: Lassen Sie einen verschachtelten Wert weg, um den Code-Standard beizubehalten.

`oma update` und `oma doctor` nennen jeden Schlüssel, den sie nicht kennen, und jeden Wert der falschen Art zusammen mit der Datei, in der er steht. OMA ignoriert eine solche Zeile, sodass ein Tippfehler keine weitere Wirkung hat.

| Schlüssel | Typ oder akzeptierte Werte | Standardwert bei Abwesenheit | Zweck |
| --- | --- | --- | --- |
| `language` | string | `en` | Antwortsprache für Workflows und Skills. Die Installation behält einen vorhandenen Wert bei oder initialisiert ihn ohne Rückfrage anhand der Systemsprache. |
| `translation_voice` | `formal`, `balanced`, `interpreter` | `balanced` im ausgelieferten Template | Sprachauswahl für `oma-translation`. |
| `date_format` | `ISO`, `US`, `EU` | `ISO` im ausgelieferten Template; ohne Eintrag keine ausdrückliche Überschreibung | Präferenz für die Datumsformatierung. |
| `timezone` | IANA-Name | Systemzeitzone | Von Schedules und Berichten verwendete Zeiten. |
| `auto_update_cli` | boolean | `true` | CLI-Updates im Hintergrund: am Ende von `oma update` und durch `oma hook`, wenn die Assets des Projekts neuer sind als die CLI (nur die CLI, höchstens alle sechs Stunden); mit `false` deaktivieren. |
| `telemetry` | boolean | `false` | Opt-in für Vendor-Telemetrie bei Installation, Update und Link-Abgleich. |
| `vendor_auto_update` | boolean | nicht gesetzt | Ein Schalter für die Selbstaktualisierung aller ausgewählten Vendor-CLIs: `false` schreibt die Deaktivierung jedes Vendors, `true` entfernt die Deaktivierungen, die OMA geschrieben hat, und ohne den Schlüssel bleiben die Update-Einstellungen der Vendors unverändert. Die Schlüssel je Vendor stehen in den [Hinweisen](/docs/guide/oma-config-semantics#notes). |
| `model_preset` | nichtleerer String | `auto` in neuen Templates | `auto`, ein integriertes Modell-Preset oder ein `providers.<name>`-Schlüssel. `OMA_MODEL_PRESET` überschreibt es für einen Prozess. |
| `free` | `base_url`, `api_key_env`, `model` | nicht gesetzt | Veraltete Schreibweise von `providers.free` (`model` heißt dort `default_model`); wird weiterhin gelesen, und `oma update` verschiebt sie. |
| `providers` | `docs`, `web`, `code_intelligence`, `code_intelligence_guard`, `semantic_memory`; Credential-Abschnitte `brave`, `exa`, `honcho`; jeder andere `<name>` → LLM-Provider-Objekt | `context7`, `native`, `oma-code`, `block`, `agentmemory`; keine Credentials oder LLM-Provider | Dokumentations-, Such-, Code-Intelligence- und semantische Speicher-Provider auswählen, deren Credential-Referenzen halten und LLM-Endpunkte deklarieren, über die Agenten geroutet werden können. Siehe [Provider](#providers). |
| `brave`, `exa`, `honcho` | wie unter `providers` | nicht gesetzt | Veraltete Top-Level-Schreibweisen von `providers.brave`, `providers.exa` und `providers.honcho`; werden weiterhin gelesen, und `oma update` verschiebt sie. |
| `agents` | Agenten-ID → `model`, optional `effort`, `thinking`, `memory`; `default` → `cli`, `effort`, `thinking`, `memory` | Preset-Auflösung; `default.cli` fällt auf `claude` zurück (`codex` für eine Provider-Route) | Pro-Agent-Überschreibungen über dem ausgewählten Preset. Effort ist `none`, `low`, `medium`, `high` oder `xhigh`; Memory ist `user`, `project` oder `local`. `agents.default` füllt diese Felder für jede Rolle, die keines festlegt, und sein `cli` (einer der Werte `claude`, `codex`, `cursor`, `antigravity`, `qwen`, `grok`, `kimi`, `kiro`, `opencode`, `pi`) wird nur von `oma agent spawn` gelesen und ist der Vendor, der verwendet wird, wenn nichts anderes einen auswählt: eine nicht erkannte Laufzeit unter `auto` oder eine Provider-Route nach `--vendor`, `OMA_RUNTIME_VENDOR` und der erkannten Laufzeit. Ein Modell der Form `<provider>/<model-id>` routet die Rolle über diesen LLM-Provider. |
| `models` | Modell-Slug → CLI-Zuordnung | nicht gesetzt | Inline-Modelldefinitionen für unterstützte Vendor-CLIs. `cli_model` und `supports.native_dispatch_from` werden nur von `oma agent spawn` gelesen. |
| `custom_presets`, `agents.orchestrator` | beliebig | ignoriert | Entfernt. Keiner der Schlüssel wird gelesen; eine Datei, die noch einen enthält, wird wie bisher geparst, und `oma doctor` nennt ihn. Verwenden Sie `auto` oder ein integriertes `model_preset` und tragen Sie die Abweichungen unter `agents.<id>` ein. |
| `serena`, `serena_reaper` | beliebig | ignoriert | Entfernt. Keiner der Schlüssel wird gelesen; eine Datei, die noch einen enthält, wird wie bisher geparst, und `oma doctor` nennt ihn. |
| `vendors` | `string[]` ausgewählter Vendor-IDs | fehlt: `oma link` verwendet jeden verknüpfbaren Vendor, `oma update` verwendet Vendors, deren Projektverzeichnisse existieren | Wählt, welche Vendor-Integrationen `oma install` und `oma update` projizieren. Die Dispatch-Fähigkeitsmap liegt in der verwalteten Orchestrierungskonfiguration; siehe [Vendor-Auswahl und Dispatch-Metadaten](#vendor-selection-and-dispatch-metadata). |
| `default_cli` | Vendor-ID | nicht gesetzt | Veraltete Schreibweise von `agents.default.cli`; wird weiterhin gelesen, und `oma update` verschiebt sie. |
| `session.quota_cap` | `tokens`, `spawn_count`, `per_vendor: map<string, integer>` | Jede ausgelassene Dimension ist unbegrenzt | Erfasste Token-Nutzung und Spawn-Limits, die vor dem nächsten `oma agent spawn` geprüft werden; native Subagenten und Orca-Worker werden nicht gezählt. Siehe [Sitzungs-Quota-Limits](#session-quota-caps). |
| `diagnostic_feedback` | `enabled`, `host_diagnostics`, `timeout_ms` | automatisch für unterstützte Terminal-Hosts, `false`, `3000` | Diagnosen von `oma-code` vor und nach nativen Dateibearbeitungen und Shell-Befehlen vergleichen; siehe [Diagnose-Feedback](#diagnostic-feedback). |
| `docs` | `auto_verify`, `check_urls`, `exclude`, `i18n` | `false`, `true`, `[]`, Docusaurus-Ordner unter `web/` | Verhalten und Scan-Ausschlüsse von `oma docs verify`. `i18n` sagt `oma docs i18n` und `oma docs lint`, wo Dokumente und Übersetzungen liegen, zum Beispiel `{ locales: [ko], paths: { docs/en: "docs/{lang}", README.md: "README.{lang}.md" } }`. |
| `mcp.devtools_browsers` | `aside`, `chrome`, `ego`, `firefox` oder `[]` | nicht gesetzt = bestehende Einrichtung unverändert lassen | Auswahl des Browser-DevTools-MCP beim Abgleich. Eine ausdrücklich leere Liste entfernt ausgewählte Browser-Einträge. |
| `video` | sparsame, vom Skill verwaltete Map | Skill-Standard; siehe [Videoerzeugung](/docs/guide/video-generation) | Video-Routing, Provider-Reihenfolge, Ausgabe, Kosten, Limits und HyperFrames-Aktualisierung. |
| `image` | sparsame, vom Skill verwaltete Map | Skill-Standard; siehe [Bilderzeugung](/docs/guide/image-generation) | Einstellungen für Bild-Vendor, Größe, Qualität, Ausgabe, Vergleich und Kosten. |
| `voice` | `backend`, `notification_profile`, `asset_profile`, `output_dir`, `auto_notify_after_sec`, `max_tts_chars`, `max_stt_minutes` | `backend: auto`; übrige Schlüssel: Skill-Standard; siehe [Content- und Research-Workflows](/docs/guide/content-and-research#generate-speech-or-transcribe-audio) | Sprach-Backend (`auto`, `voicebox`, `voicestudio`; gilt auch für die Sprecherstimme von `oma video`), Profil sowie Ausgabe- und Längeneinstellungen. |
| `hwp` | `format`, `version.*`, `output.*` | Skill-Standard; siehe [Content- und Research-Workflows](/docs/guide/content-and-research#extract-hwp-family-documents) | Kordoc-Format, Versionskanal und Ausgabeort. |
| `pdf` | `format`, `image_output`, `image_format`, `use_struct_tree`, `ocr.*`, `output.*` | Skill-Standard; siehe [Content- und Research-Workflows](/docs/guide/content-and-research#extract-pdf-content) | PDF-Extraktion sowie OCR-, Bild- und Überschreibungseinstellungen. |
| `scholar` | `base_url` | Skill-Standard; siehe [Content- und Research-Workflows](/docs/guide/content-and-research#search-and-validate-scholarly-material) | Host des Knows-Endpunkts; die Protokollform bleibt dem Skill vorbehalten. |
| `diagram` | *(ausgemustert)* | — | Ausgemustert: Der Agent lädt `archify` selbst, als Upstream-Skill (siehe [Diagramm-Engine](/docs/guide/diagram-engine)). Vorhandene Schlüssel werden ignoriert. |
| `market` | `path`, `python`, `save_dir` | Skill-Standard; siehe [Marktforschung](/docs/guide/market-research) | Pin der last30days-Engine, Interpreter und Speicherort der Ergebnisse. Die ausgemusterten Schlüssel `managed`, `channel` und `check_interval_min` werden mit einem Hinweis ignoriert, und `oma update` entfernt sie. |

Das ausgelieferte Template enthält außerdem Blöcke im Besitz einzelner Konsumenten. Ihre aktuellen Schlüssel und Standardwerte sind:

| Block | Vom Konsumenten gelesene Schlüssel | Standardwert | Wirkung |
| --- | --- | --- | --- |
| `memory.gc` | `keep_sessions`, `max_age_days` | 100 Sitzungen behalten; Laufartefakte älter als 50 Tage bereinigen; `0` deaktiviert die Altersbereinigung | Standardwerte für `oma memory gc`; Befehlsflags überschreiben sie. `keep_sessions` bestimmt auch, welche Kopien gelieferter Dateien und Arbeitsbaum-Snapshots erhalten bleiben; native Läufe haben keinen Sitzungsordner, daher zählen die jüngsten dieser Sitzungen. |
| `refactor_guard` | `enabled`, `max_lines` | `false`, `500` | Aktiviert optional den Zeilenbudget-Guard des Stop-Hooks und setzt das Codebudget pro Datei. |
| `role_guard` | `enabled` | `true` | Hindert in Claude Code und Codex die Rollen, die nur prüfen oder recherchieren (`qa-reviewer`, `design-reviewer`, `judge`, `research-explorer`), am Bearbeiten des Projekts und jede Rolle am Bearbeiten von `.agents/`. Schalten Sie ihn aus, wenn Ihre Agenten den Inhalt von `.agents/` entwickeln. |
| `scm` | `conventional_commits`, `branching_strategy`, `require_pr_for_default_branch`, `co_author.*`, `forbidden_patterns`, `allowed_exceptions` | Das ausgelieferte Template aktiviert Conventional Commits und PR-Schutz sowie seine Co-Author- und Dateinamenlisten | Steuert SCM-Skill, Commit-Hook und Secret-Pattern-Guard. Ersetzen Sie die Identitätswerte des Templates durch Ihre eigenen, bevor Sie Co-Author-Trailer aktivieren. |

Diese Blöcke werden über den Konfigurations-Passthrough akzeptiert und von ihrem Feature oder Workflow interpretiert. Lesen Sie vor dem Hinzufügen verschachtelter Schlüssel den entsprechenden Feature-Leitfaden; diese Seite erfindet keine Schlüssel außerhalb der hier aufgeführten Konsumenten.

## Genaue verschachtelte Objekte

### Provider {#providers}

`providers` wählt einen Provider pro Fähigkeit aus:

| Schlüssel | Akzeptierte Werte | Standardwert |
| --- | --- | --- |
| `docs` | `context7` | `context7` |
| `web` | ID eines Such-Providers (Kleinbuchstaben, Ziffern, `_`, `-`), etwa `native` oder `brave` | `native` |
| `code_intelligence` | `oma-code`, `gortex`, `serena` | `oma-code` |
| `code_intelligence_guard` | `block`, `off` | `block` |
| `semantic_memory` | `agentmemory`, `honcho`, `none` | `agentmemory` |

Drei reservierte Schlüssel enthalten den Credential- oder Verbindungsabschnitt für einen Selektor: `providers.brave` und `providers.exa` (`api_key_env` oder `api_key_vault`) für `web` sowie `providers.honcho` für `semantic_memory` (siehe [Semantischer Honcho-Speicher](#honcho-semantic-memory)). Ihre veralteten Top-Level-Schreibweisen werden weiterhin gelesen.

Jeder andere Schlüssel unter `providers` ist ein **LLM-Provider**: ein OpenAI- oder Anthropic-kompatibler Endpunkt, über den `oma agent spawn` eine Kind-CLI anstelle des eigenen Kontos dieser CLI routen kann. Der Wert ist ein Objekt:

| Feld | Akzeptierte Werte | Erforderlich | Zweck |
| --- | --- | --- | --- |
| `base_url` | absolute HTTP(S)-URL ohne Credentials, Query oder Fragment; `/v1` wird angehängt, wenn es fehlt | ja | Der Endpunkt. |
| `api_key_env` | Name einer Umgebungsvariablen | ja (außer bei `free`, das standardmäßig `FREELLM_API_KEY` verwendet) | Woher der Schlüssel gelesen wird; die Datei enthält niemals den Schlüssel. `base_url` ist ebenfalls nur für `free` optional (`http://127.0.0.1:31415/v1`). |
| `transport` | `chat_completions` (Standard), `responses`, `anthropic_messages`, `multi` | nein | Das Wire-Protokoll, das der Endpunkt spricht. Es wählt die Kind-CLI aus: `chat_completions` → Codex oder Qwen, `responses` → Codex, `anthropic_messages` → Claude, `multi` (ein Gateway, das alle drei bedient) → Codex, Claude oder Qwen. |
| `default_model` | Modell-ID | wenn der Provider als `model_preset` verwendet wird | Das Modell, das jede Rolle unter `model_preset: <name>` verwendet. |

```yaml
providers:
  code_intelligence: oma-code
  exaone:
    base_url: https://api.exaone.ai/v1
    api_key_env: EXAONE_API_KEY
    transport: chat_completions
    default_model: k-exaone_v2.5
agents:
  default: { effort: medium }
  backend: { model: exaone/k-exaone_v2.5 }
```

`free` ist der integrierte Provider für ein lokales FreeLLMAPI-Gateway: Jedes Feld hat einen Standardwert, `FREELLM_BASE_URL` und `FREELLM_MODEL` überschreiben die Datei, und der veraltete Top-Level-Block `free:` wird weiterhin gelesen (sein `model` heißt hier `default_model`); siehe [Benutzerdefinierte LLM-Provider](/docs/guide/per-agent-models#custom-llm-providers).

`code_intelligence_guard` steuert den PreToolUse-Such-Guard. Native Suchen, die auf bestätigte Provider-Ausschlüsse oder Pfade außerhalb des Projekts beschränkt sind, sind ohne Bypass erlaubt. Als Ausschlüsse gelten für den Guard Pfade, die git ignoriert; er leitet Abhängigkeiten nicht aus Verzeichnisnamen ab.

### Semantischer Honcho-Speicher {#honcho-semantic-memory}

Die Map `providers.honcho` (veraltete Top-Level-Schreibweise `honcho`, wird weiterhin gelesen) wird durch `HonchoConfigSchema` validiert. Die Schlüsselnamen und das effektive Laufzeitverhalten sind:

| Schlüssel | Form | Effektiver Standardwert oder Einschränkung |
| --- | --- | --- |
| `base_url` | URL-String | `https://api.honcho.dev`; HTTPS ist erforderlich, außer für HTTP auf Loopback. Credentials, Querystrings und Fragmente werden abgelehnt. |
| `workspace_id` | 1–128 Buchstaben, Ziffern, `_` oder `-` | Beim Start des Providers erforderlich. Der interaktive Installer setzt `oma`, wenn kein gespeicherter Wert vorhanden ist. |
| `project_id` | getrimmter String mit 1–128 Zeichen | Fehlt der Wert, wird das aktuelle OMA-Projekt-Root verwendet. |
| `api_key_env` | Name einer Umgebungsvariablen | `HONCHO_API_KEY`. Ein Nicht-Loopback-Endpunkt benötigt diese Variable oder `api_key_vault`. |
| `api_key_vault` | Vault-Schlüsselname (`A-Z`, `a-z`, Ziffern, `.`, `_`, `-`; 1–64 Zeichen) | Ohne Eintrag keine Vault-Suche. Sind beide Credential-Referenzen vorhanden, wird zuerst der Umgebungswert verwendet. |
| `timeout_ms` | Integer `100`–`30000` | `5000` Millisekunden. Dieselbe Frist gilt für Status- oder Speicheranfragen. |
| `max_results` | Integer `1`–`50` | `8` Ergebnisse für den Recall. |
| `max_tokens` | Integer `128`–`16000` | `2000` UTF-8-Bytes für abgerufene Inhalte und abgeleiteten Kontext. |
| `recall_mode` | `messages` oder `hybrid` | Der Installer schreibt bei einer neuen Auswahl `messages`. Ein fehlender Wert aktiviert neben dem Nachrichten-Recall auch die Anfrage nach der Repräsentation des Providers. |

Zum Beispiel kann ein Remote-Workspace eine Secret-Referenz verwenden, ohne das Secret in YAML abzulegen:

```yaml
providers:
  semantic_memory: honcho
honcho:
  base_url: https://honcho.example.com
  workspace_id: team
  project_id: product-docs
  api_key_vault: honcho-team
  timeout_ms: 5000
  max_results: 8
  max_tokens: 2000
  recall_mode: messages
```

Der Installer verwendet `http://127.0.0.1:8000` als anfängliche URL, wenn Honcho interaktiv oder nicht interaktiv ohne gespeicherte URL eingerichtet wird. Dieser Installer-Seed ist vom Laufzeit-Fallback des Providers oben getrennt. Führen Sie nach der Auswahl des Providers `oma memory status` aus; ein fehlender Workspace oder ein fehlendes Credential wird als nicht verfügbar gemeldet, statt still auf einen anderen Speicher-Provider zu wechseln.

### Sitzungs-Quota-Limits {#session-quota-caps}

`session.quota_cap` ist eine teilweise Map. Es zählt nur `oma agent spawn`-Läufe: Native Subagenten und Orca-Worker werden weder gezählt noch begrenzt. Jedes Feld ist optional; ein fehlendes Feld lässt diese Dimension unbegrenzt. Werte müssen nichtnegative Ganzzahlen ohne `_`-Trennzeichen sein (YAML liest `2_000_000` als String, wodurch diese Dimension unbegrenzt bleibt). `per_vendor` ordnet Dispatch-Vendor-IDs wie `claude`, `codex` oder `antigravity` Tokenbudgets zu:

```yaml
session:
  quota_cap:
    tokens: 2000000
    spawn_count: 30
    per_vendor:
      claude: 1500000
      codex: 500000
```

Vor einem Spawn prüft OMA in dieser Reihenfolge `spawn_count`, Gesamt-`tokens` und `per_vendor`. Ein Limit ist erreicht, sobald die Nutzung größer oder gleich dem Limit ist; OMA blockiert den nächsten Spawn und nennt die ausschlaggebende Dimension.

OMA reserviert beim Start eines Laufs eine Schätzung der Eingabe-Tokens. Steht nach dem Lauf ein unterstütztes natives Transkript zur Verfügung, ersetzt der erfasste Eingabe-, Cache- und Ausgabe-Verbrauch diese Schätzung, ohne einen weiteren Spawn zu zählen. Andernfalls bleibt der Eintrag ausdrücklich anhand der Prompt-Länge geschätzt. Beobachtete Nutzung der Root-Sitzung wird als unvollständig markiert, wenn native Subagenten außerhalb des Erfassungsbereichs liegen. Token-Limits hängen daher von den verfügbaren Beobachtungen ab; sie unterbrechen keinen bereits laufenden Kindprozess und garantieren kein Abrechnungslimit. `spawn_count` ist das am besten vorhersagbare Limit.

### Sitzungs-Ausführungsbudget {#session-execution-budget}

Setzen Sie `session.execution`, um die verstrichene Zeit für OMA-verwalteten CLI-Dispatch und die Verifizierung zu begrenzen (`oma agent spawn` und die folgenden Befehle; native Subagenten und Orca-Worker werden nicht begrenzt). Verwenden Sie entweder ein positives `timeout_seconds` oder eine ISO-8601-`deadline` mit Zeitzone:

```yaml
session:
  execution:
    timeout_seconds: 1800
```

Die Befehle `oma agent spawn`, `review`, `resume`, `begin` und `verify` akzeptieren `--timeout-seconds` oder `--deadline`. Vorbereitung, Ausführung, Wiederholungsversuche und Prüfungen teilen sich eine gemeinsame absolute Frist. Die früheste konfigurierte, geerbte oder persistierte Frist gewinnt; Wiederholungsversuche und Fortsetzungen setzen die Uhr nicht zurück. Lassen Sie `session.execution` und beide Flags weg, um diese Dimension unbegrenzt zu lassen, sofern der Elternprozess keine Frist vorgegeben hat.

Der Ausführungsverlauf wird unter `.agents/state/executions/` aufbewahrt. Abbruch oder Zeitüberschreitung blockiert jede weitere Ausführung in dieser Sitzung und protokolliert den Stoppgrund. Diese Kontrollen decken Prozesse ab, die über den verwalteten CLI-Pfad gestartet wurden. Native Vendor-Agenten und beliebige Shell-Jobs benötigen den Abbruchmechanismus ihres Hosts; CPU-, RAM- und Speicherlimits erfordern Provider-Unterstützung.

Verwaltete Kind-CLIs erben `OMA_EXECUTION_DEADLINE`, `OMA_EXECUTION_STATE` und `OMA_EXECUTION_ID`. Der Zustandspfad und die Ausführungs-ID bilden eine gebundene Vererbungsreferenz; ein fremdes, fehlerhaftes oder nicht passendes Ledger wird vor dem Schreiben abgelehnt. Leiten Sie die vollständige geerbte Umgebung weiter, wenn Sie einen OMA-Kindprozess wrappen. Das Setzen dieser Variablen fügt einem unabhängigen Programm keine Fristdurchsetzung hinzu.

Bei einem Abbruch stoppt OMA die Annahme weiterer Aufgaben und versucht eine begrenzte Beendigung eigener Berechnungen. Protokolle, Ergebnisse, Worktrees und registrierte Ressourcen-Metadaten bleiben erhalten. Das Löschen von Artefakten oder externen Ressourcen erfordert eine Anforderung oder eine explizite Aufbewahrungsrichtlinie. Eine nicht erfolgreiche Beendigung bleibt sichtbar, statt als vollständig bereinigt gemeldet zu werden.

### Diagnose-Feedback {#diagnostic-feedback}

Bei unterstützten Terminal-Hosts fragt OMA nach einer nativen Dateibearbeitung und nach einem Shell-Befehl, der Code geändert hat, bei `oma-code` an, welche Fehler und Warnungen neu sind, und fügt sie in das nächste Tool-Feedback ein. Das gilt für TypeScript, JavaScript, Python und Dart, solange `oma-code` der effektive Code-Intelligence-Provider ist (der Standard, wenn kein Provider angegeben ist). Einen Build führt OMA dabei nie aus.

```yaml
diagnostic_feedback:
  enabled: true
  host_diagnostics: false
  timeout_ms: 3000
```

Setzen Sie `enabled: false`, um dieses Feedback zu deaktivieren. Setzen Sie `host_diagnostics: true`, wenn der Host bereits Bearbeitungsdiagnosen liefert; Cursor und Antigravity werden automatisch übersprungen. Projektlokale Überschreibungen folgen den normalen Konfigurationsebenen. Umgebungsüberschreibungen sind `OMA_DIAGNOSTIC_FEEDBACK`, `OMA_HOST_DIAGNOSTICS` und `OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS`.

Nach einem Shell-Befehl sucht OMA nach Codedateien, die sich seit dem letzten Befehl geändert haben, sei es durch `sed -i`, ein Skript, einen Formatter, `git checkout` oder jemand anderen, der im selben Ordner arbeitet. Eine solche Prüfung kostet ein `git status`, und wenn sich nichts geändert hat, wird nichts abgefragt. Sie braucht ein Git-Repository und lässt Ordner aus, deren Name mit einem Punkt beginnt. Dauert Git länger als ein Sechstel von `timeout_ms` (standardmäßig eine halbe Sekunde), gibt es zehn Minuten lang keine weitere Prüfung. OMA bewahrt die früheren Texte außerhalb des Projekts unter `~/.oma/u/<profile>/diagnostic-feedback/` auf und entfernt sie einen Tag nach der Sitzung. Manche Hosts rufen nach einem fehlgeschlagenen Befehl keinen Hook auf; dort erfährt der Agent nach dem nächsten Befehl von seinen Änderungen.

Das Timeout gilt für jeden vollständigen Hook vor oder nach einem Tool und ist auf 100–10.000 Millisekunden begrenzt. Langsame Provider können ein größeres Timeout verwenden. Eine fehlgeschlagene oder abgelaufene Abfrage überspringt das Feedback und startet eine kurze Abklingzeit; sie zählt nicht als sauberes Diagnoseergebnis. Fehlende oder veraltete Pre-Edit-Baselines überspringen das Feedback ebenfalls. OMA prüft höchstens drei Dateien nach einer Bearbeitung und 50 nach einem Shell-Befehl und meldet höchstens acht neue Fehler oder Warnungen.

### Vendor-Auswahl und Dispatch-Metadaten {#vendor-selection-and-dispatch-metadata}

In der benutzereigenen `.agents/oma-config.yaml` ist `vendors` eine Liste ausgewählter Integrations-IDs:

```yaml
vendors:
  - claude
  - codex
  - pi
```

Eine Liste wählt genau diese Vendors aus, und `vendors: []` wählt keinen aus. Ohne den Schlüssel `vendors` zielt `oma link` auf jeden Vendor in OMAs Registry verknüpfbarer Vendors, während `oma update` nur Vendors anspricht, deren Projektverzeichnisse bereits existieren. Die Liste steuert Installations-/Update-Projektionen; sie ist nicht die Fähigkeitsmap für die Befehle der einzelnen Vendors.

Die verwaltete Datei `.agents/skills/oma-orchestration/config/cli-config.yaml` enthält diese Fähigkeitsmap. Jeder Eintrag `vendors.<id>` unterstützt die folgenden Felder:

| Feld | Form | Verwendung |
| --- | --- | --- |
| `command` | ausführbare Zeichenfolge | Auszuführende Binärdatei. |
| `subcommand` | String | Vor Optionen eingefügtes Subkommando, etwa `codex exec`. |
| `prompt_flag` | String oder `none`/`null` zum Deaktivieren | Mit dem Prompt gepaartes Flag; bei Deaktivierung wird ein positionsbasierter Prompt verwendet. |
| `auto_approve_flag` | String | Vendor-Flag zum Umgehen von Berechtigungen für schreibbare Läufe. Im Read-only-Modus wird es unterdrückt, und `oma agent review` verwendet es nie. |
| `read_only_flag` | String | Vendor-Flag für den Nur-Lese-Modus; `oma agent spawn --read-only` verwendet es. Fehlt es, verwendet der Builder seine eingebauten Optionen für `claude`, `codex`, `grok`, `pi` und `qwen`; jeder andere Vendor verweigert den Start. |
| `edit_only_flag` | String | Vendor-Flag, das nur Dateiänderungen und sonst nichts freigibt; `--edit-only` verwendet es. Fehlt es, verwendet der Builder seinen eingebauten Modus; ein Vendor ohne einen solchen verweigert den Start. Ein Flag, das jedes Tool freigibt, wird abgelehnt. |
| `output_format_flag` | String | Flag zur Auswahl einer maschinenlesbaren Ausgabe. |
| `output_format` | String | Mit `output_format_flag` gepaarter Wert. |
| `model_flag` | String | Mit `default_model` gepaartes Flag. |
| `default_model` | String | Modellwert, wenn ein aufgelöster Plan keinen liefert. |
| `isolation_env` | Zeichenfolge `NAME=value` | Optionale Umgebungszuweisung; unsichere Loader-/Interpreter-Schlüssel werden abgelehnt und `$$` durch die aktuelle Prozess-ID ersetzt. |
| `isolation_flags` | Argumentzeichenfolge im Shell-Stil | Zusätzliche Isolationsargumente, in argv-Tokens aufgeteilt. |

Die verwaltete Fähigkeitsdatei wird durch OMA-Updates neu erzeugt. Bearbeiten Sie zur Modellauswahl die benutzereigenen Schlüssel `agents` und `models`. Verwenden Sie diese Fähigkeitsmap nur bei der Pflege der verwalteten Orchestrierungsdaten oder beim Debugging eines Vendor-Adapters. Das kommentierte `vendors.pi`-Objekt in älteren Templates ist Fallback-Metadaten und ersetzt weder die Liste ausgewählter Vendors noch die verwaltete Dispatch-Registry.

## Häufige Änderungen

Wählen Sie für ein Projekt ein festes Preset und halten Sie persönliche Überschreibungen lokal.

**Gemeinsame Datei** (eingecheckt):

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed
```

**Lokales Overlay** (von Git ignoriert):

```yaml
# .agents/oma-config.local.yaml
agents:
  backend:
    model: openai/gpt-6.1-terra
    effort: high
```

Wählen Sie Code-Intelligence- und Speicher-Provider ausdrücklich:

```yaml
providers:
  code_intelligence: oma-code
  code_intelligence_guard: block   # off → advisory primer only, no tool denial
  semantic_memory: none
```

Lassen Sie die Browserkonfiguration bei Updates unverändert oder entfernen Sie sie absichtlich:

```yaml
# Omit mcp.devtools_browsers to leave existing browser entries unchanged.
mcp:
  devtools_browsers: []
```

## Regeln für Updates und Zuständigkeit {#update-and-ownership-rules}

`.agents/oma-config.yaml` gehört dem Benutzer. `oma update` bewahrt vorhandene Inhalte und kann neue, ausgelieferte Schlüssel der obersten Ebene unter einer Markierung `# Added by oma update` ergänzen. `oma update --force` kann Benutzerkonfiguration und MCP-Konfiguration ersetzen. Verwenden Sie es nur, wenn das Zurücksetzen dieser Anpassungen beabsichtigt ist. Die Stack-Verzeichnisse bleiben erhalten. Lokale Overlay-Dateien bleiben der private Ort für maschinenspezifische Werte.

Legen Sie keine API-Schlüssel in dieser Datei ab. Verwenden Sie Felder wie `api_key_env` oder `api_key_vault` und bewahren Sie das eigentliche Credential im referenzierten Secret-Store oder in der Umgebung auf.

Details zur Modellauflösung finden Sie unter [Modellkonfiguration pro Agent](/docs/guide/per-agent-models). Zu Ebenensemantik und Fehlerverhalten siehe [oma-config-Semantik](/docs/guide/oma-config-semantics).
