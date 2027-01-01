---
title: Parallele Ausführung
description: Anleitung zum parallelen Ausführen mehrerer OMA-Dispatch-Rollen mit aktueller CLI-Syntax, Task-Dateien, Inline-Modus, Workspace-Isolation, Modell- und Vendor-Auflösung, Überwachung, Sitzungs-IDs und Wiederherstellungsmustern.
---

# Parallele Ausführung

oh-my-agent führt mehrere spezialisierte Agenten parallel aus. Zum Beispiel können Backend-, Frontend- und Mobile-Agenten an getrennten Teilen einer Anwendung arbeiten, während der Orchestrator sie über dauerhaften Laufzustand und Ausführungsbelege (Receipts) koordiniert.

---

## oma agent spawn: Einzelnes Agenten-Spawning {#agentspawn-single-agent-spawning}

### Grundsyntax

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Parameter

| Parameter | Erforderlich | Beschreibung |
|-----------|----------|-------------|
| `agent-id` | Ja | Kanonische Dispatch-Rolle: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` oder `explore` |
| `prompt` | Ja | Aufgabenbeschreibung (Zeichenkette in Anführungszeichen oder Pfad zu einer Prompt-Datei) |
| `session-id` | Ja | Gruppiert Agenten, die am selben Feature arbeiten. Format: `YYYYMMDD-HHmmss` oder eine beliebige eindeutige Zeichenkette. |
| `options` | Nein | Siehe Optionstabelle unten |

### Optionen

| Flag | Kurz | Beschreibung |
|------|-------|-------------|
| `--workspace <path>` | `-w` | Arbeitsverzeichnis für den Agenten. Agenten modifizieren nur Dateien innerhalb dieses Verzeichnisses. |
| `--vendor <vendor>` | | CLI-Vendor für diesen Spawn überschreiben (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` oder `pi`). |
| `--resumed-from <run-id>` | | Retry mit dem vorherigen evidenzbasierten Lauf verknüpfen. |
| `--fallback-vendors <vendors>` | | Geordnete, durch Kommas getrennte Vendor-Fallbacks, wenn der primäre Vendor nicht laufen kann. |
| `--task-id <id>` | | Den Spawn an eine Task-ID aus dem Sitzungsplan binden. |
| `--isolation <mode>` | | `worktree` erstellt ein frisches Git-Worktree unter dem temporären OMA-Worktree-Verzeichnis. Es bleibt mit den nicht committeten Änderungen des Agenten erhalten, damit Sie sie prüfen, committen und mergen oder verwerfen können. |
| `--read-only` | | Für einen Reviewer: Der Agent ändert keine Datei, und seine Antwort wird als Bericht gespeichert. |
| `--edit-only` | | Genehmigt Dateibearbeitungen und sonst nichts. Der Agent führt keine Befehle aus, daher übernimmt der übergeordnete Prozess die Prüfungen. Ein Vendor ohne solchen Modus lehnt den Start ab. |
| `--model-id <id>` | | Führt auf diesem Modell aus, geschrieben wie die Ziel-CLI es erwartet. Ersetzt den konfigurierten Plan für diesen Start samt Effort und Provider-Route. |

`--read-only`, `--edit-only` und keines von beiden sind die drei Berechtigungsstufen eines Starts. Ohne beide Optionen läuft der Agent mit dem Auto-Approve-Flag des Vendors.

| Vendor | `--edit-only` übergibt | Wirkung |
|--------|------------------------|---------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Bearbeitungen werden angewendet; die Shell ist nicht verfügbar |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Bearbeitungen werden angewendet; die Shell wird verweigert |
| Antigravity | `--mode accept-edits` | Bearbeitungen werden angewendet; die Shell wird verweigert |
| Qwen Code | `--approval-mode auto-edit` | Bearbeitungen werden angewendet; die Shell ist nicht verfügbar. Qwen setzt den Modus in einem nicht vertrauenswürdigen Ordner zurück |
| Kiro | `--trust-tools=fs_read,fs_write` | Bearbeitungen werden angewendet; die Shell wird verweigert |
| Codex | `--sandbox workspace-write` | Codex kennt keine Regel auf Tool-Ebene: Die Shell läuft in der Sandbox, Schreibzugriffe bleiben im Workspace und das Netzwerk ist aus |
| pi | `--exclude-tools bash,powershell` | Shell-Tools werden entfernt |
| Cursor, OpenCode, Kilo, Kimi | (keine) | Wird abgelehnt, sofern `vendors.<id>.edit_only_flag` keine Einschränkung nennt |

Die ersten sechs Zeilen wurden am 2026-11-16 gegen die installierten CLIs getestet (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor wird abgelehnt, weil sein Shell-Tool ohne `--force` lief, sowohl mit als auch ohne `--sandbox enabled`. Eigene Allow-Regeln des Benutzers beim Vendor gelten weiterhin zusätzlich zu diesen Flags.

### Beispiele

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## Paralleles Spawning mit Hintergrundprozessen

Um mehrere Agenten gleichzeitig auszuführen, verwenden Sie Shell-Hintergrundprozesse:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

Das `&` führt jeden Agenten im Hintergrund aus. `wait` blockiert, bis alle Hintergrundprozesse abgeschlossen sind.

### Workspace-bewusstes Muster {#workspace-aware-pattern}

Weisen Sie beim parallelen Ausführen immer separate Workspaces zu, um Dateikonflikte zu vermeiden:

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch: Eine Sitzung pro Arbeitslisteneintrag {#agentbatch-worklist}

Verwenden Sie einen Batch, wenn viele Einträge dieselbe Form haben, etwa zu übersetzende Dateien oder zu migrierende Module. Jeder Eintrag ist fertig, wenn ein Befehl das sagt, nicht wenn ein Agent es sagt.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` ist eine Datei mit einem Eintrag pro Zeile (`-` liest stdin). Leerzeilen und `#`-Kommentare werden übersprungen und Duplikate entfernt.
- `--check` ist ein Befehl, der mit 0 endet, wenn ein Eintrag fertig ist. `{item}` wird in jedem Argument durch den Eintrag ersetzt; der Befehl läuft ohne Shell.
- `<prompt-template>` ist eine Datei, die `{item}` enthält. Jede Sitzung erhält die gerenderte Vorlage, den Prüfbefehl und die aktuelle Ausgabe der Prüfung.

Der Batch führt die Prüfung zuerst für jeden Eintrag aus und überspringt die bestandenen. Jeder verbleibende Eintrag erhält pro Versuch eine Agentensitzung, und der übergeordnete Prozess führt die Prüfung danach erneut aus. Ein sauberer Exit des Agenten zählt nicht: nur die Prüfung zählt. Denselben Befehl erneut auszuführen setzt den Batch fort, weil die Prüfung entscheidet, was übrig ist.

| Flag | Beschreibung |
|------|--------------|
| `--vendor <vendor>` | CLI-Vendor für jeden Eintrag |
| `--fallback-vendors <vendors>` | Vendors, zu denen der Reihe nach gewechselt wird, wenn der aktuelle weiter fehlschlägt |
| `--model-id <id>` | Modell für den primären Vendor; Fallback-Vendors nutzen ihre eigene Konfiguration |
| `--edit-only` | Dateibearbeitungen genehmigen und sonst nichts |
| `--concurrency <count>` | Gleichzeitig laufende Sitzungen (Standard 3) |
| `--max-attempts <count>` | Sitzungen pro Eintrag, bevor er als fehlgeschlagen gemeldet wird (Standard 2) |
| `--dry-run` | Prüfungen ausführen und melden, was gestartet würde |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Dieselbe Bedeutung wie bei `oma agent spawn` |

Ein Vendor-Fehler ist ein Start, der mit einem anderen Code als 0 oder 3 endet, was bedeutet, dass die Vendor-CLI selbst fehlgeschlagen ist (Kontingent, Authentifizierung, Absturz). Er verbraucht keinen Versuch. Nach zwei Vendor-Fehlern hintereinander wechselt der Batch zum nächsten Fallback-Vendor; bleibt keiner mehr übrig, hält er an und meldet die übrigen Einträge als `not-run`, damit ein erschöpfter Vendor nicht den Rest der Arbeitsliste erhält.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

Der Bericht wird nach `.agents/results/batch-<timestamp>/report.json` geschrieben, mit einem Eintrag pro Element: `already-passing`, `fixed`, `failed` oder `not-run`. Der Befehl endet mit 1, wenn irgendein Eintrag `failed` oder `not-run` ist.

---

## Multi-CLI-Konfiguration

oh-my-agent leitet jeden Agenten über `model_preset` in `.agents/oma-config.yaml` an die passende CLI. Wählen Sie ein eingebautes Preset für Ihren Vendor und überschreiben Sie bei Bedarf einzelne Agenten.

### Konfigurationsbeispiel

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Eingebaute Presets: `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` und `mixed`. Details unter [Modelle pro Agent](../guide/per-agent-models.md).

### Vendor-Auflösung

Wenn `oma agent spawn` ermittelt, welche CLI verwendet wird:

| Priorität | Quelle | Beispiel |
|----------|--------|---------|
| 1 (höchste) | `--vendor`-Flag | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | `agents:`-Überschreibung in `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | Agenten-Standardwerte des aktiven `model_preset` | Preset-Nachschlag für die Agentenrolle |

Das `--vendor`-Flag gewinnt immer. Ohne Flag prüft das System zuerst `agents:`-Überschreibungen, dann die Preset-Standardwerte und schließlich die konfigurierte Fallback-CLI. Bei `model_preset: auto` liefern die nativen Einstellungen der aktuellen Laufzeit das Modell.

---

## In Orca {#inside-orca}

In [Orca](https://github.com/stablyai/orca) behält oma den Inhalt eines Laufs (Rollen, Pläne, Review- und Judge-Regeln, Evidenzbelege), und Orca führt die Worker aus. Eine Sitzung gilt als Orca-Sitzung, wenn ihre Umgebung `ORCA_CLI_COMMAND` oder `ORCA_TERMINAL_HANDLE` enthält; Orca setzt beide für jeden Agenten, den es startet. Kein oma-Konfigurationsschlüssel wählt diesen Pfad aus.

| Was | Außerhalb von Orca | In Orca |
|---|---|---|
| Dispatch | Nativer Subagent, wenn der Vendor übereinstimmt, sonst `oma agent spawn` | Jeder Agent ist ein Orca-Worker: `orca orchestration worker-start --agent <vendor>`, mit `--model` und `--effort`, wenn die Konfiguration ein Modell festlegt. Jeder Vendor, den Orca installiert hat, kann eine Rolle ausführen |
| Aufgabenstatus | `task-board-*.md`- und `progress-*.md`-Dateien | Orca-Tasks, erstellt mit `orca orchestration task-create --deps` |
| Warten | Abschlussbenachrichtigungen oder Polling von `oma agent status` und Fortschrittsdateien | Der Koordinator beendet seinen Zug; Orca weckt ihn, wenn ein Worker `worker_done` sendet oder eine Frage stellt. Kein Polling |
| Zu frühe Stopps | Der Stop-Hook schickt einen persistenten Workflow zurück an die Arbeit | Der Stop-Hook hält sich zurück, weil er die Worker nicht sehen kann. Hört der Koordinator zu früh auf, sagen Sie ihm, dass er weitermachen soll |
| Evidenz | Belege von `oma agent begin`/`verify`/`finish` | Unverändert. Jeder Worker führt diese Befehle selbst aus, und der Beleg hält den Vendor des Workers fest |
| Schreibgeschützte Reviewer | `oma agent spawn --read-only` | Nur per Anweisung: Die Spezifikation des Workers sagt „do not edit files“ |
| Kosten- und Zeitlimits | `session.quota_cap`, `session.execution` | Werden nicht angewendet. Beide zählen nur `oma agent spawn`-Läufe |
| Zeitpläne | `oma schedule` | `orca automations`; `oma schedule` gibt einen Hinweis aus, der dorthin verweist |

Zwei Dinge bleiben in Orca bei `oma agent spawn`: `oma agent batch`-Arbeitslisten und Agenten unter `model_preset: free`, weil das FreeLLMAPI-Routing nur im Spawn-Pfad existiert.

Der Agent liest das Worker-Verfahren zur Laufzeit aus `orca skills get orchestration` und folgt damit der installierten Orca-Version. Die Regel selbst steht in `.agents/skills/_shared/core/dispatch.md`.

---

## Vendor-spezifische Startmethoden

Der Startmechanismus variiert je nach IDE/CLI:

| Vendor | Wie Agenten gestartet werden | Ergebnisbehandlung |
|--------|----------------------|-----------------|
| **Claude Code** | Aufgaben desselben Vendors verwenden das Agent-Tool mit `.claude/agents/{name}.md`; vendorübergreifende Aufgaben fallen auf `oma agent spawn` zurück. | Eine Benachrichtigung je Agent |
| **Codex CLI** | Aufgaben desselben Vendors verwenden native Custom-Agents aus `.codex/agents/{name}.toml`; vendorübergreifende Aufgaben fallen auf `oma agent spawn` zurück. | JSON-Ausgabe |
| **Antigravity CLI/IDE** | `oma agent spawn` über die `agy`-Laufzeit; native Custom-Subagenten sind nicht erforderlich | Dauerhafter Ausführungsbeleg (Receipt) und Abfrage der Ergebnisdatei |
| **Cursor** | Verwendet, sofern vorhanden, die generierte Cursor-Integration; andernfalls `oma agent spawn` | Abfrage der Ergebnisdatei |
| **OpenCode / pi** | Verwendet bei Auswahl die In-Process-Extension-Bridge; vendorübergreifende Arbeit läuft über `oma agent spawn` | Abfrage der Ergebnisdatei |
| **CLI-Fallback** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Evidenzbasierte Ergebnisabfrage |

Innerhalb von Claude Code verwendet der Workflow das `Agent`-Tool direkt:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Mehrere Agent-Tool-Aufrufe in derselben Nachricht werden als echte Parallelität ausgeführt — kein sequenzielles Warten.

Dieselbe Dispatch-Regel gilt für alle Vendors:

1. `target_vendor_for_agent` aus `.agents/oma-config.yaml` auflösen
2. Bei Übereinstimmung mit dem aktuellen Runtime-Vendor die native Agentendatei dieses Vendors verwenden
3. Bei Abweichung nur für diesen Agenten `oma agent spawn` verwenden

---

## Agentenüberwachung

### Einzelnen Agentenstatus prüfen

```bash
oma agent status <session-id> <agent-id>
```

Gibt `{agent-id}:{status}` aus, zum Beispiel `backend:running`.

---

## Sitzungs-ID-Strategie

Sitzungs-IDs gruppieren Agenten, die am selben Feature arbeiten. Best Practices:

- **Eine Sitzung pro Feature:** Alle Agenten, die an "Benutzerauthentifizierung" arbeiten, teilen `session-auth-01`
- **Format:** Beschreibende IDs verwenden: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **Automatisch generiert:** `/work` verwendet die `sid` des Hooks, ohne Hook eine ID im Format `YYYYMMDD-HHmmss`
- **Wiederverwendbar für Iteration:** Dieselbe Sitzungs-ID verwenden, wenn Agenten mit Verfeinerungen erneut gestartet werden

Sitzungs-IDs bestimmen:
- Welche run-bezogenen Memory-Dateien Agenten lesen und schreiben (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- Wie Ergebnisse im Abschlussbericht gruppiert werden

---

## Tipps zur parallelen Ausführung

### Empfohlen

1. **API-Verträge zuerst festlegen.** `/plan` vor dem Starten von Implementierungsagenten ausführen, damit Frontend- und Backend-Agenten über Endpunkte, Anfrage-/Antwort-Schemata und Fehlerformate einig sind.

2. **Eine Sitzungs-ID pro Feature verwenden.** Dies hält Agentenausgaben gruppiert.

3. **Separate Workspaces zuweisen.** Immer `-w` verwenden, um Agenten zu isolieren:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Aktiv überwachen.** `oma agent status` prüfen, um Probleme frühzeitig zu erkennen — ein fehlgeschlagener Agent verschwendet Züge, wenn er nicht schnell erkannt wird.

5. **QA nach der Implementierung ausführen.** Den QA-Agenten sequenziell nach Abschluss aller Implementierungsagenten starten:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Mit Re-Spawns iterieren.** Wenn die Ausgabe eines Agenten Verfeinerung braucht, den Agenten mit der ursprünglichen Aufgabe plus Korrekturkontext erneut starten. Keine neue Sitzung beginnen.

7. **Mit `/oma-mode` beginnen, wenn unsicher.** Der Modus wählt die Route anhand Ihres Ziels. Wählen Sie `/work`, wenn Sie den PM-geführten Ablauf mit einem QA-Durchlauf über das Gesamtergebnis wünschen.

### Nicht empfohlen

1. **Nicht zwei Agenten dieselben Dateien ändern lassen.** Sie überschreiben gegenseitig ihre Arbeit. Geben Sie jedem Agenten eigene Dateien oder einen eigenen Worktree: mit `--isolation worktree` für einen einzelnen Spawn, mit [`oma run worktrees` und `oma run merge`](../cli-interfaces/commands.md#run-worktrees) für die Aufgaben eines Plans.

2. **Nicht mehr als 3 Agenten gleichzeitig starten.** Mehr gleichzeitige Agenten bedeuten nicht immer schnellere Ergebnisse. Jeder Agent benötigt Memory- und CPU-Ressourcen. Der Standard von 3 ist für die meisten Systeme optimiert.

3. **Den Planungsschritt nicht überspringen.** Agenten ohne Plan zu starten führt zu nicht abgestimmten Implementierungen — das Frontend baut gegen eine API-Form, während das Backend eine andere baut.

4. **Fehlgeschlagene Agenten nicht ignorieren.** Die Arbeit eines fehlgeschlagenen Agenten ist unvollständig. Die strukturierte Ergebnisdeklaration (Claim) oder die run-bezogene Ergebnisdatei auf den Fehlgrund prüfen, den Prompt korrigieren und erneut starten.

5. **Sitzungs-IDs für verwandte Arbeit nicht mischen.** Wenn Backend- und Frontend-Agenten am selben Feature arbeiten, müssen sie eine Sitzungs-ID teilen, damit der Orchestrator sie koordinieren kann.

---

## Durchgängiges Beispiel

Ein vollständiger paralleler Ausführungsworkflow zum Erstellen eines Benutzerauthentifizierungs-Features:

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## Siehe auch

- [Agentenergebnisse und Fortsetzen](../guide/agent-results-and-resume.md): Ausführungsbelege (Receipts), Ergebnisdeklarationen (Claims) und `oma agent resume`
- [Leitfaden für Multi-Agenten-Projekte](../guide/multi-agent-project.md)
- [Modelle pro Agent](../guide/per-agent-models.md)
- [Der Workflow /work](./workflows.md#work)
- [CLI-Befehlsreferenz](../cli-interfaces/commands.md)
