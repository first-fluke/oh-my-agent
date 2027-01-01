---
title: Projektstruktur
description: Leserorientierte Übersicht einer oh-my-agent-Installation mit der SSOT unter .agents/, repräsentativen Skill-Ressourcen, Workflows, versionierten Agentendefinitionen, Laufzeitstatus, Vendor-Integrationen und dem Layout des Quell-Repositorys.
---

# Projektstruktur

Nach der Installation von oh-my-agent erhält Ihr Projekt zwei zentrale Verzeichnisbäume: `.agents/` (die einzige Wahrheitsquelle, einschließlich des Koordinationsspeichers `.agents/state/memories/`) und Laufzeit-Integrationsschichten (z. B. `.claude/`, `.cursor/`, `.codex/`).

---

## Repräsentativer Verzeichnisbaum {#representative-directory-tree}

Der Verzeichnisbaum enthält gemeinsame Ressourcen und repräsentative Skills für verschiedene Domänen. Ausgelassene Skills folgen demselben Muster aus `SKILL.md` und optionalen `resources/`, `stack/` oder skill-spezifischen Verzeichnissen. Maßgeblich ist immer der aktuelle `.agents/`-Baum, wenn eine generierte oder optionale Datei fehlt.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## `.agents/`: die zentrale Wahrheitsquelle {#agents-the-source-of-truth}

Dies ist das Kernverzeichnis. Alles, was Agenten brauchen, liegt hier. Für das Verhalten der Agenten zählt nur dieses Verzeichnis. Alle anderen Verzeichnisse werden daraus abgeleitet.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`** ist die zentrale Konfigurationsdatei mit:
- `language`: Sprachcode für Antworten (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: Format der Zeitstempel (`ISO`, `US` oder `EU`; Standard `ISO`)
- `timezone`: IANA-Zeitzonenkennung; wenn der Wert fehlt, wird die Systemzeitzone verwendet
- `model_preset`: Aktiver Schlüssel für ein Modell-Preset (standardmäßig `auto` oder ein festes integriertes Preset)
- `providers`: Anbieter für Docs, Web, Code-Intelligence und semantisches Memory
- `auto_update_cli`: Hintergrundprüfung auf Updates (Standard `true`, mit `false` deaktivierbar)
- `telemetry`: Opt-in für Vendor-Telemetrie (Standard `false`)
- `mcp.devtools_browsers`: Optionale Browserliste; ohne Wert bleiben vorhandene Einträge erhalten
- `agents`: Optionale Überschreibungen pro Agent (nur `AgentSpec`-Objekte)
- `models`: Optionale, vom Benutzer definierte Modell-Slugs

Diese Liste deckt die gebräuchlichsten Schlüssel ab. Die unterstützten Schlüssel mit ihren Typen und Standardwerten finden Sie in der [Konfigurationsreferenz](../guide/configuration-reference.md); wie die Dateien `oma-config.yaml` und die lokalen Overlays zusammenwirken, erklärt [oma-config-Semantik](../guide/oma-config-semantics.md).

### skills/

Hier liegt das Fachwissen der Skills. Es enthält die Skill-Verzeichnisse und die gemeinsamen `_shared`-Ressourcen; das Preset `all` wird aus diesem aktuellen Baum abgeleitet.

**`_shared/`** enthält Ressourcen für alle Agenten:
- `core/`: Ausführungsrichtlinie, Regeln für Code-Intelligence, Routing, Kontextladen, Klärungsprotokoll, Testansatz und Vorlagen für API-Verträge
- `runtime/`: Memory-Protokoll, Event-Spezifikation und Ergebnisvertrag
- `conditional/`: Experimente und Lessons Learned, Diagramm-Engine (nur geladen, wenn ausgelöst)

**`oma-{skill}/`** enthält die Verzeichnisse der einzelnen Skills. Jedes enthält:
- `SKILL.md`: Ebene 1, die beim Routing des Skills geladen wird; Identität, Routing und Kernregeln
- `resources/`: Ebene 2, bedarfsgesteuert; Ausführungsprotokolle, Beispiele, Checklisten, Fehler-Playbooks, Tech-Stacks, Snippets und Vorlagen
- Einige Skills haben zusätzliche Unterverzeichnisse: `stack/` (die bei der Installation gewählte Backend-Variante oder von `/stack-set` generierte Referenzen), `variants/` (die mitgelieferten Stack-Referenzen; ein ohne gewählte Variante installierter Skill behält sein `variants/`-Verzeichnis und liest die passende Variante) sowie skill-spezifische Skripte und Konfigurationen

**`{workflow}/`**: Ein Ordner je OMA-Workflow (`SKILL.md` mit `disable-model-invocation: true` und `metadata.oma-kind: workflow`, plus optional `resources/` für `oma-mode` und `ultrawork`). Da `SKILL.md` eine echte Datei ist, listet jeder Host, darunter Codex und Antigravity, den Workflow nativ ohne Duplikate auf. OMA zählt Workflow-Ordner nicht als Skills.

### workflows/ (optional, eigene Workflows) {#workflows}

OMA liefert seine eingebauten Workflows unter `.agents/skills/{workflow}/SKILL.md` aus. Wenn du eigene Projekt-Workflows als einzelne Markdown-Dateien in `.agents/workflows/{name}.md` ablegst, verlinkt `oma link` sie weiterhin nach `.agents/skills/{name}/SKILL.md` und bewahrt sie bei Updates und Deinstallationen.

Persistente Workflows: `oma-mode`, `work` und `ultrawork`.
Zu den nicht persistenten Workflows gehören `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` und `video`.

### agents/

Definitionsdateien für Subagenten werden verwendet, wenn Agenten über das Agent-Tool von Claude Code oder über die CLI gestartet werden; hinzu kommen Vendor-spezifische Einstellungen in `variants/`. Jede Datei definiert:
- Frontmatter: `name`, `description` und `skills` (der zu ladende Skill)
- Verweis auf das Ausführungsprotokoll (Ergebnisvertrag und laufbezogene Ergebnisdatei)
- Architekturzusammenfassung
- Nummerierte domänenspezifische Regeln
- Die Anweisung: „`.agents/`-Dateien niemals ändern“

### plan-\{sessionId\}.json

Wird vom Workflow `/plan` erzeugt. Die Datei enthält die strukturierte Aufgabenzerlegung mit Agentenzuweisungen, Prioritäten, Abhängigkeiten und Akzeptanzkriterien. `/work` verwendet sie. Der zugehörige menschenlesbare Tracker liegt unter `docs/plans/work/{NNN}-{name}.md` (Lebenszyklus über das Feld `Status`). Beibehaltene Ansatzvorschläge und Entscheidungen liegen unter `docs/decisions/{NNN}-{name}.md`.

### state/

Hier liegen die aktiven Zustandsdateien persistenter Workflows. Diese JSON-Dateien existieren nur, solange ein persistenter Workflow läuft. Wenn Sie sie löschen oder „workflow done“ sagen, wird der Workflow deaktiviert.

Das Unterverzeichnis `state/memories/` ist der kanonische Koordinationsspeicher: Es enthält den Sitzungszustand des Orchestrators, das Aufgabenboard, Fortschritts- und Ergebnisdateien pro Agent, Sitzungsmetriken und Kostentelemetrie. Die CLI löst diesen Pfad zuerst auf; ältere Projekte verwenden ersatzweise den früheren Pfad `.serena/memories/`. Siehe unten [`.agents/state/memories/`: Laufzeitstatus](#agentsstatememories-runtime-state).

### results/

Ergebnisdateien der Agenten. Abgeschlossene Agenten erstellen sie mit Status (completed/failed), Zusammenfassung, geänderten Dateien und einer Checkliste der Akzeptanzkriterien. Der Orchestrator liest sie beim Sammeln.

### mcp.json

MCP-Server-Konfiguration einschließlich:
- Serverdefinitionen (`oma-code` und weitere)
- Speicherkonfiguration: `memoryConfig.provider`, `memoryConfig.basePath` und `memoryConfig.tools` (Namen der Lese-, Schreib- und Bearbeitungswerkzeuge)

---

## `.claude/`: IDE-Integration {#claude-ide-integration}

Dieses Verzeichnis verbindet oh-my-agent mit Claude Code und anderen IDEs.

### settings.json

Registriert Hooks und Berechtigungen für Claude Code. Jeder Event-Hook verwendet jetzt die kanonische ABI `oma hook run`:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

Der Eintrag `statusLine` bleibt ein direkter `bun`-Pfad (Anzeige im Hot Path, nicht über `oma hook run` geroutet).

### hooks/

Das `hooks/`-Verzeichnis eines Vendors enthält **nur die Dateien, die aus diesem Verzeichnis zur Laufzeit ausgeführt oder gelesen werden**. Die Handlerkette selbst (Schlüsselworterkennung, persistenter Modus, Skill-Injektion usw.) läuft innerhalb des `oma`-Binaries über `oma hook run`; die `.ts`-Handler werden beim Build in die CLI gebündelt und **nicht** in Vendor-Verzeichnissen materialisiert.

**`oma-hook.sh`** ist ein generiertes Wrapper-Skript, das `oma link`, `oma install` oder `oma update` schreibt. Jedes Vendor-Hook-Ereignis läuft über diese Datei. Die Auflösungsreihenfolge zur Laufzeit lautet: `$OMA_BIN` (explizite Überschreibung) → `command -v oma` (PATH) → bekannte Installationsverzeichnisse wie `$HOME/.bun/bin` und `$HOME/.local/share/mise/shims` (über die GUI gestartete Agenten erben einen verkürzten PATH) → `exit 0` (fail-open; der Agent wird niemals blockiert). Das Skript enthält nichts Rechnerspezifisches, ist daher für alle Entwickler byte-identisch und kann sicher versioniert werden. Es reicht `"$@"` unverändert weiter, damit `--vendor`, `--event` und `--matcher` unverändert bei `oma hook run` ankommen.

**`hud.ts`** rendert den `[OMA]`-Indikator in der Statusleiste mit Modellnamen, Kontextverbrauch (farbcodiert: grün/gelb/rot) und dem Status des aktiven Workflows. Er wird direkt unter `statusLine` registriert, nicht über `oma hook run`, damit die Renderlatenz im Hot Path niedrig bleibt.

**`filter-test-output.sh`**: Shell-Filter, der ausführliche Ausgaben von Test-Runnern kürzt. Der prozessinterne Test-Filter-Handler schreibt erkannte Bash-Testbefehle so um, dass sie durch die Kopie in `.agents/hooks/core/` des Projekts geleitet werden, oder der globalen Installation (`~/.oma`), wenn das Projekt keine besitzt. Das opencode-npm-Paket und der Command-Code-Mod nutzen ihre jeweils mitgelieferte Kopie.

#### Wo die Handlerlogik tatsächlich liegt

Die Handlerquellen sind unter `.agents/hooks/core/` die SSOT und laufen prozessintern über `oma hook run`:

**`keyword-detector.ts`** ist ein reiner Handler (`run(input, ctx): HandlerResult | null`) für die Schlüsselworterkennung. Die Logik:
1. Bereinigt die Eingabe (entfernt Codeblöcke, zitierte Zeichenketten und eingefügte System-Echo-Blöcke)
2. Durchsucht die bereinigte Eingabe nach Trigger-`keywords`
3. Prüft in einem Fenster von 60 Zeichen um jeden Treffer auf Informationsmuster und ob der Satz den Workflow aufruft (`workflow-call.ts`)
4. Gibt ein `context`-Ergebnis zurück, das `[OMA WORKFLOW: ...]` injiziert


**`persistent-mode.ts`** ist ein reiner Handler (`run()`), der aktive Zustandsdateien unter `.agents/state/` prüft und die Ausführung persistenter Workflows verstärkt. Er wird bei `Stop`-Ereignissen prozessintern über `oma hook run` aufgerufen.

**`scm-guard.ts`**: Reiner Handler (`run()`) für `PreToolUse` (Bash-/Shell-Tools), der `git add`, `git stage` und `git commit -a` blockiert, wenn sie eine mutmaßliche Geheimnisdatei stagen würden. Er setzt `scm.forbidden_patterns` abzüglich `scm.allowed_exceptions` aus `.agents/oma-config.yaml` durch (mit eingebetteten Standardwerten, falls sie fehlen); `*.env.schema` (Varlock) ist immer erlaubt. Er läuft vor `test-filter` in der Kette für claude, codex, cursor, grok, kimi, kiro und qwen sowie in der opencode-Bridge (`tool.execute.before` wirft zum Blockieren) und der pi-Bridge (`tool_call` gibt `{ block: true, reason }` zurück); ein Befehl mit dem Präfix `OMA_SCM_ALLOW_SECRETS=1` umgeht den Guard nach ausdrücklicher Zustimmung des Nutzers. Breites Staging (`git add -A`, `git add .`, `git add <folder>`) wird nicht wegen seiner Breite blockiert, weil diese Regel von einer Zustimmung abhängt, die der Hook nicht beobachten kann. Der Guard fragt Git, welche neuen oder geänderten Dateien gestaged würden, und blockiert nur, wenn eine davon passt. Eine Suche, ein `echo` oder eine Commit-Nachricht, die einen solchen Befehl nur zitiert, bleibt unberührt. Derselbe Handler blockiert `git commit`, solange noch ein Subagent der Sitzung läuft, weil ein Pre-Commit-Hook, der ungestagte Änderungen stasht, die laufenden Edits des Subagents verwerfen kann. Offene Subagents stammen aus den `SubagentStart`- und `SubagentStop`-Hooks des Hosts (Claude Code, Codex, Copilot) und werden je Datei unter `.agents/state/open-subagents/` vermerkt; ein Start ohne Stopp läuft nach zwei Stunden ab, und zwei Arten von Agenten werden ignoriert: die eingebauten schreibgeschützten `Explore` und `Plan` sowie unter Claude Code ein Subagent der Sitzung, dessen Definition `Write`, `Edit`, `NotebookEdit` und `Agent` entzieht (die Reviewer). Ein Commit mit dem Präfix `OMA_SCM_ALLOW_BUSY=1` umgeht die Prüfung, nachdem der Nutzer bestätigt hat, dass die Agenten den Arbeitsbaum nicht bearbeiten.

**`code-intelligence-guard.ts`**: Reiner Handler (`run()`) für `PreToolUse`, der die Regel „Code Search“ mechanisch durchsetzt. Solange `providers.code_intelligence` auf `oma-code`, `gortex` oder `serena` verweist und `providers.code_intelligence_guard` nicht `off` ist, blockiert er native Suchtools (`Grep`, `Glob` in Claude Code) sowie Shell-Befehle, die das Projekt nur durchsuchen (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), und nennt im Ablehnungsgrund das stattdessen zu nutzende Provider-Tool (für `oma-code`: `code_search`, `code_files` oder `code_symbols`). Wenn ein Befehl auch andere Arbeit erledigt, etwa `npm test && grep -rn total src`, würde eine Ablehnung diese Arbeit kosten. Daher läuft der Befehl durch, und der Agent erhält einen kurzen Hinweis auf das Tool für die nächste Suche. Eine Datei zu lesen zählt als andere Arbeit; `cd`, `echo` oder `| head` zählen nicht. Der Guard liest die gesamte Befehlszeile samt Schleifen, Gruppen, `$(…)` und `bash -c '…'`. Nicht-rekursives `grep` (Pipe-Filter, einzelne Dateien), `rg` als Pipe-Filter, eine Suche nur in benannten Dateien, eine Suche, deren Ausgabe in ein anderes Programm oder eine Datei geht (`| xargs sed -i`, `> list.txt`), `find` ohne Namensprädikat sowie reine Lesevorgänge bleiben unberührt. Er ist direkt nach `scm-guard` für claude, codex, cursor, grok, kimi, kiro und qwen registriert; der Installer vereinigt die Matcher der Kette, sodass Claudes `PreToolUse`-Eintrag zu `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell` wird.

**`role-guard.ts`** ist ein reiner Handler (`run()`) für `PreToolUse`, der einen Subagenten in den Grenzen seiner Rolle hält, und zwar auf den Hosts, die die Rolle im Ereignis nennen (Claude Code und Codex). Er verweigert `qa-reviewer`, `design-reviewer`, `judge` und `research-explorer` Änderungen am Projekt und jeder Rolle, die die Installation definiert, Änderungen an `.agents/`. `.agents/results/`, `.agents/state/`, der Notizordner aus `.agents/mcp.json` und Dateien außerhalb des Projekts bleiben erlaubt. Wo `.agents/` die Quelle ist und nicht installiert wurde (`_version.json` hat kein `mode`), darf es bearbeitet werden. Der Guard liest die Pfade der Bearbeitungswerkzeuge und von `apply_patch`; eine Datei, die ein Shell-Befehl schreibt, erkennt er nicht. `role_guard.enabled: false` schaltet ihn aus.

**`triggers.json`** ist die Zuordnung von Schlüsselwörtern zu Workflows. Sie wird beim Build statisch in das `oma`-Binary eingebettet (Quelle: `.agents/hooks/core/triggers.json`). Sie definiert:
- `workflows`: Map von Workflownamen auf `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` listet die Namen auf, die den Workflow starten
- `informationalPatterns`: Phrasen, die Fragen kennzeichnen und aus der automatischen Erkennung herausgefiltert werden

Für die Sprachabschnitte in `keywords` und `informationalPatterns` gilt:
- `*`: Universal/Englisch
- `en`: funktional gleichwertig mit `*`
- `ko`/`ja`/`zh`/usw.: sprachspezifische Formulierungen

Jeder Abschnitt wird immer geladen; die Einstellung `language` in `.agents/oma-config.yaml` steuert nur die Antwortsprache. Wortgrenzen hängen vom Schlüsselwort selbst ab: ASCII-Schlüsselwörter passen nur auf ganze Wörter, Schlüsselwörter mit Nicht-ASCII-Text passen als Teilzeichenketten.

#### Eine Handlerkette isoliert debuggen

Sie können jede Handlerkette mit einer echten Nutzlast ausführen, ohne die Live-Agentensitzung auszulösen:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` beendet sich immer mit 0 (fail-open). Leere Standardausgabe bedeutet, dass die Kette für dieses Ereignis keine Aktion ausgeführt hat. Wenn ein Handler auslöst, wird das JSON im Dialekt des Vendors (oder für Kiro einfacher Text) nach stdout geschrieben.

#### Installationen älter als oma 8.43.0 aktualisieren {#migration-from-pre-019-installs}

Installationen älter als oma 8.43.0 mit den alten Einträgen `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` werden automatisch migriert, sobald Sie `oma install`, `oma update` oder `oma link` erneut ausführen. Der Installer ersetzt nur OMA-verwaltete Hook-Gruppen anhand von Markern (erkennbar an ihren `name`-/`command`-Mustern); von Ihnen hinzugefügte Hook-Gruppen bleiben in ihrer ursprünglichen Reihenfolge erhalten. Der Pfad für `statusLine` bzw. HUD bleibt unverändert. Die prozessinterne Pi-Bridge ist davon nicht betroffen. Siehe `apps/cli/commands/hook/command.ts` für die Router-Implementierung und `apps/cli/platform/hooks-composer/` für die Materialisierungslogik pro Vendor.

### skills/

Symlinks auf jeden Skill und verfügbaren Workflow in `.agents/skills/`. Claude Code liest nur diesen Ordner; `.agents/` bleibt die zentrale Wahrheitsquelle. Die meisten anderen Werkzeuge lesen `.agents/skills/` selbst und brauchen keinen solchen Ordner.

### agents/

Subagentendefinitionen im Format für das Agent-Tool von Claude Code, generiert aus `.agents/agents/`. Sie verweisen auf die Skill-Dateien.

---

## `.agents/state/memories/`: Laufzeitstatus {#agentsstatememories-runtime-state}

Hier schreiben Agenten während Orchestrierungssitzungen ihren Fortschritt. Dies ist der kanonische Koordinationsspeicher; die CLI löst ihn zuerst auf und verwendet für Projekte, die vor der Umstellung erstellt wurden, ersatzweise `.serena/memories/`. Sitzungs- und Aufgabenboarddateien enthalten die Sitzungs-ID; Fortschritts- und Ergebnisdateien enthalten Agent-, Aufgaben-, Lauf- und Sitzungs-ID.

| Datei | Eigentümer | Zweck |
|------|-------|---------|
| `task-board-{sessionId}.md` | Orchestrator | Aufgabenzuweisungen: Agent, Aufgabe, Priorität, Status, Abhängigkeiten |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Dieser Lauf | Ein Eintrag, wenn sich etwas geändert hat: ein fertiger Teil, ein Hindernis, ein anderer Ansatz |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Dieser Lauf | Endausgabe: Abschlussstatus, Zusammenfassung, geänderte Dateien, Checkliste der Akzeptanzkriterien |
| `session-metrics.md` | Orchestrator | Wesentliche Korrekturen und Versuchsbelege |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Belegzeilen für tatsächliche Versuche |
| `lessons-{sessionId}.md` | Orchestrator | Durch Versuchsbelege gestützte Erkenntnisse (bedingt) |
| `session-work-{sessionId}.md` | Work-Workflow | Sitzungsstatus des Work-Workflows |
| `session-ultrawork-{sessionId}.md` | Ultrawork-Workflow | Sitzungsstatus des Ultrawork-Workflows |
| `session-oma-mode-{sessionId}.md` | oma-mode-Workflow | Kriterien, Iterationsprotokolle und Judge-Ergebnisse für einen Lauf |
| `session-cost-{sessionId}.md` | System | Spawn-Kostentelemetrie pro Sitzung |
| `archive/metrics-{date}.md` | System | Archivierte Sitzungsmetriken (Aufbewahrung 30 Tage) |

Pfade für Memory-Dateien und Toolnamen können in `.agents/mcp.json` über `memoryConfig` konfiguriert werden.

---

## Struktur des oh-my-agent-Quell-Repositorys {#oh-my-agent-source-repository-structure}

Wenn Sie selbst an oh-my-agent arbeiten und es nicht nur verwenden, ist das Repository ein Monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

Im Quell-Repository dürfen `.agents/`-Dateien geändert werden; dies ist die SSOT-Ausnahme für das Quell-Repository selbst. Die `.agents/`-Regeln, die Änderungen an diesem Verzeichnis untersagen, gelten für Consumer-Projekte, nicht für das oh-my-agent-Repository.

Entwicklungsbefehle (vom Repository-Stammverzeichnis aus):
- `bun run test`: CLI-Tests (vitest)
- `bun run lint`: CLI- und Web-Workspaces linten
- `bun run build`: CLI-Build
- `bun run typecheck`: CLI und Web typprüfen
- Commits müssen dem Format für Conventional Commits folgen (durch commitlint erzwungen)

---

## Siehe auch

- [Workflows](./workflows.md): was jeder Workflow unter `.agents/skills/` tut
- [Parallele Ausführung](./parallel-execution.md): wie laufbezogene Memory-Dateien entstehen
- [Globale Installation](../guide/global-install.md): Projektmodus und globaler Modus
- [Konfigurationsreferenz](../guide/configuration-reference.md)
- [oma-config-Semantik](../guide/oma-config-semantics.md)
- [Fehlerbehebung](../guide/troubleshooting.md)
- [Glossar](../getting-started/glossary.md)
