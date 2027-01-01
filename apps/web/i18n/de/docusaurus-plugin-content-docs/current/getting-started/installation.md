---
title: Installation
description: oh-my-agent installieren, Skills und Provider auswählen, die erzeugten Projektdateien verstehen, Modell- und Laufzeitstandardwerte konfigurieren und die Einrichtung mit oma doctor prüfen.
---

# Installation

Beginnen Sie für eine einzelne Aufgabe mit [einem einzelnen Skill](./choose-setup.md#load-one-skill). Für Projekt-Hooks und Team-Workflows verwenden Sie die Laufzeitinstallation unten. Der [Setup-Leitfaden](./choose-setup.md) trennt das Laden von Anweisungen, Skill-Presets und die Installation über den Claude-Code-Marketplace.

Für Grok Bot verwenden Sie die [Installationsseite für Grok Bot](/grok-bot/). Der native Link **Add to Grok Bot** setzt einen genehmigten Eintrag im Cursor Marketplace voraus; solange die Registrierung aussteht, ist er nicht verfügbar. Die separate [Anleitung zur manuellen Installation](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md) erklärt `oma install --target grok-bot` für den Bot-Computer. Die Laufzeitintegration von Grok Build weiter unten ist ein anderes Installationsziel.

## Mit einem KI-Agenten installieren {#install-with-an-ai-agent}

Fügen Sie Folgendes in Ihren Coding-Agenten ein:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

Die [Installationsanleitung für Agenten](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) behandelt die Vorbereitung der CLI, die nicht interaktive Projekteinrichtung und die Prüfung mit `oma doctor`.

## Voraussetzungen

- **Eine KI-gestützte IDE oder CLI:** mindestens ein unterstützter Host wie Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot oder Hermes
- **bun:** JavaScript-Laufzeit und Paketmanager (wird vom Installationsskript automatisch angeboten, wenn es fehlt)
- **uv:** Python-Paketmanager (das Bootstrap-Skript bietet die Installation an, wenn es fehlt)
- **Code-Intelligence-Provider:** `oma-code` ist der Standardprovider. Der Installer lädt `oma-code`; schlägt das fehl, fährt er mit einer Warnung fort, und `oma code install` versucht es erneut. Ist Gortex ausgewählt, registrieren `oma install` und `oma update` im Projektmodus das Projekt beim Gortex-Daemon (`gortex track`), sofern es noch nicht verfolgt wird, und tragen die von OMA erzeugten Verzeichnisse über die Gortex-CLI in die Ausschlussliste dieses Projekts ein; in den Projektbaum wird nichts geschrieben. Gortex selbst muss separat installiert werden.
- Wenn Sie Serena wählen, installieren Sie es separat und stellen Sie sicher, dass `serena` im `PATH` des MCP-Hosts liegt. Wählen Sie Serena mit `oma install --code-intelligence serena` aus. OMA überspringt den Download von `oma-code` und registriert Serena über stdio, ohne einen Hintergrunddienst zu starten.

Der Installer gruppiert Integrationen nach Fähigkeiten. Zu den Hook-Vendors gehören Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro und Qwen; OpenCode und pi verwenden Erweiterungsbrücken; Hermes erhält Skill-Links; ZCode erhält MCP-Server. Sie können mehrere Vendors auswählen, für die erste Aufgabe genügt jedoch der Host, den Sie verwenden möchten.

---

## Methode 1: Einzeiler-Installation

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

Beide Bootstrap-Skripte arbeiten gleich:
1. Sie erkennen die Plattform (macOS, Linux oder Windows).
2. Sie prüfen bun und uv und installieren Fehlendes.
3. Sie installieren den Befehl `oma` global mit `bun install --global oh-my-agent`, sofern `oma` nicht bereits in Ihrem PATH liegt (Hooks und Workflows rufen ihn auf).
4. Sie starten den interaktiven Installer mit der Auswahl von Preset und Provider.
5. Sie erstellen `.agents/` mit den ausgewählten Skills und der Konfiguration.
6. Sie richten Laufzeit-Integrationsschichten ein (Hooks, Symlinks und Einstellungen für erkannte Vendors).
7. Sie konfigurieren Code-Intelligence- und Memory-MCP-Server.

Das Bootstrap-Skript läuft auch nach Fehlern bei optionalen Abhängigkeiten weiter und nennt Folgebefehle. AgentMemory ist der standardmäßige Provider für semantisches Memory. Wenn die Installation, der Start oder der Health-Check von AgentMemory fehlschlägt, geben `oma install` und `oma update` eine Warnung aus und laufen trotzdem fertig; führen Sie dann `oma memory status` und `oma memory setup --start` zur Reparatur aus. Wenn Sie `providers.semantic_memory: none` oder `honcho` auswählen oder `OMA_NO_AGENTMEMORY=1` setzen, wird die automatische Vorbereitung von AgentMemory übersprungen. Führen Sie nach Abschluss des Installers `oma doctor` aus.

### Was der Installer standardmäßig außerdem tut {#what-the-installer-also-does-by-default}

- **Aside-Browser-MCP**: im interaktiven Setup vorausgewählt und, falls es fehlt, mit `curl -fsSL https://releases.aside.com/install.sh | bash` installiert, aber nur, wenn Sie es ausgewählt lassen. Wählen Sie es im Browser-MCP-Schritt oder später mit `oma update mcp` ab.
- **AgentMemory-Dienst**: `bun install -g @agentmemory/agentmemory`, registriert als Login-Dienst (launchd, systemd-User-Unit oder geplante Windows-Aufgabe).
- **Schreibzugriffe außerhalb des Projekts**: `~/.claude.json` (markiert das Projekt als vertrauenswürdigen Claude-Code-Workspace), `~/.cursor/cli-config.json` (schaltet die Commit-Attribution von Cursor ab), `~/.grok/config.toml` (Telemetrie) und `~/.gemini/antigravity-cli/` (HUD), jeweils nur für einen ausgewählten Vendor. Bevor Skills in Vendor-Ordner im Home-Verzeichnis (Antigravity, Hermes, Kimi) verlinkt werden, fragt der Installer nach.
- **Telemetrie-Opt-outs**: Claude `DISABLE_TELEMETRY=1` (das schaltet auch Claude Code Remote Control ab) sowie die Nutzungsstatistiken von Gemini, Qwen, Codex und Grok. Setzen Sie `telemetry: true`, um die Vendor-Standards beizubehalten.
- **Claude-Code-Einstellungen**: Nicht gesetzte Schlüssel in `.claude/settings.json` werden ergänzt, darunter `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` sowie env-Flags, die Auto Memory, Adaptive Thinking, Fehlerberichte und die eingebauten Git-Anweisungen abschalten. Werte, die Sie bereits gesetzt haben, bleiben erhalten.
- **Befehle ohne Rückfrage**: `git add`, `ls`, `oma` und die Tools von `oma-code` in Claude Code (`permissions.allow` in `.claude/settings.json`), `ls` und `oma` in Qwen Code (`.qwen/settings.json`). Damit wieder gefragt wird, tragen Sie den Eintrag zusätzlich unter `permissions.ask` ein; einer, den Sie nur löschen, kommt mit dem nächsten `oma update` zurück.
- **Co-Author-Trailer**: Die Commit-Attribution von Claude Code wird zu `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, und PRs erhalten eine Zeile "Generated with oh-my-agent". Setzen Sie `scm.co_author.enabled: false`, um das abzuschalten. Der eigene Trailer und die eigene PR-Zeile von Claude Code bleiben dann ebenfalls aus: Wenn Sie keinen eigenen Text gesetzt haben, schreibt oma `attribution.commit: ""` und `attribution.pr: ""` in `.claude/settings.json` (bei einer globalen Installation in `~/.claude/settings.json`). Wenn Sie den Trailer wieder einschalten, löschen Sie auch diese beiden Schlüssel, denn oma ersetzt einen leeren Text nicht.
- **Native Commit-Trailer aus**: Unabhängig von `scm.co_author` erhält `.github/copilot/settings.json` den Eintrag `includeCoAuthoredBy: false` für Copilot CLI, und `.commandcode/settings.json` erhält `attribution.commit: ""`, damit Command Code kein `Co-authored-by: CommandCodeBot` mehr anhängt. Eine globale Installation schreibt die Command-Code-Einstellung nach `~/.commandcode/settings.json`; die Copilot-Einstellung gilt nur pro Projekt.
- **commit-msg-Guard**: `.githooks/commit-msg` lehnt `Co-authored-by`-Adressen ab, die weder in `.githooks/co-authors.allow` noch in `scm.co_author.email` stehen. Nur die erste Installation eines Projekts setzt `git config --local core.hooksPath .githooks`, und nur, solange der Wert nicht gesetzt ist und nichts anderes die Hooks verwaltet (hk, husky, lefthook, pre-commit oder Dateien in `.git/hooks`); andernfalls gibt oma aus, wie Sie den Guard aktivieren. Falls eine frühere Version den Wert gesetzt hat und Ihre eigenen Hooks nicht mehr laufen, führen Sie `git config --unset core.hooksPath` aus. Setzen Sie `scm.co_author.enforce_hook: false`, um darauf zu verzichten.
- **Hintergrund-Updates**: `oma update` aktualisiert die `oma`-CLI im Hintergrund (`auto_update_cli: false` oder `OMA_SKIP_VERSION_CHECK=1` stoppt das) und lädt das dazugehörige `oma-code`.
- **Nicht-interaktive Läufe** (`-y`, `OMA_YES=1`, `CI=true`) verwenden bei einer Neuinstallation das gespeicherte Installations-Preset und sonst alle Skills, sofern `--preset` kein anderes Preset wählt (ein Rollenbündel oder ein älteres Skill-Preset), dazu `model_preset: auto` und Python als Backend-Sprache. Sie wählen kein Browser-MCP aus (und überspringen das Aside-Installationsskript), sofern nicht ein gespeicherter Eintrag in `mcp.devtools_browsers` oder ein Rollenbündel wie `marketing` bereits eines auswählt. Ein frischer unbeaufsichtigter Lauf ohne `--preset` installiert alle Skills, schreibt aber kein gespeichertes `preset:`; übergeben Sie `--preset all`, um diese Wahl zu speichern.

---

## Methode 2: Manuelle Installation via bunx

```bash
bunx oh-my-agent@latest
```

Damit startet der interaktive Installer ohne Dependency-Bootstrap. bun muss bereits installiert sein.

Der Installer fragt zuerst nach einem Installations-Preset und lässt Sie anschließend jeden vorbelegten Wert anpassen. Rollenbündel sind in `apps/cli/platform/install-presets.ts` definiert; die älteren reinen Skill-Presets stehen in `PRESETS` in `apps/cli/constants/skill-data.ts`. Die beiden Ebenen teilen nur einen `--preset`-Namen, `all`, der in beiden Ebenen dieselbe Liste aller Skills bezeichnet:

### Presets

Wählen Sie das Preset, das zur Arbeit im Repository passt. Die Skill-Namen unten lassen das Präfix `oma-` weg.

**Rollen-Installations-Presets** beantworten mehrere Abfragen auf einmal: Sie belegen die Skill-Liste, die Auswahl des DevTools-Browser-MCP und den Code-Intelligence-Provider vor und legen die Richtlinie für neue Skills fest, die `oma update` später anwendet. Jeder vorbelegte Wert bleibt im interaktiven Modus bei seiner eigenen Abfrage (oder über das zugehörige Provider-Flag) einzeln überschreibbar; eine gespeicherte Provider- oder Browser-Auswahl hat bei einer Neuinstallation weiterhin Vorrang vor der Vorbelegung.

| Preset | Passend, wenn das Projekt Folgendes umfasst | Enthaltene Skills | Browser-MCP-Vorbelegung | Code-Intelligence | Neue Skills beim Update |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | Beliebige Projekte, oder jeder Workflow soll sofort funktionieren | Jeder Skill in der Registry (33) | Standardabfrage (interaktiv ist Aside vorausgewählt; unbeaufsichtigt keines, sofern nicht gespeichert) | `oma-code` | Behalten (Verhalten von `--with-new-skills`) |
| **engineer** | Ein Software-Repository: Implementierung, Review, Debugging, Infrastruktur und Repo-Workflow | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Standardabfrage | `oma-code` | Nicht automatisch installiert; `--with-new-skills` übergeben, um sie hinzuzufügen |
| **researcher** | Literatur-, Markt- oder Dokumentenforschung sowie akademisches Schreiben | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | Keine Vorbelegung (eine gespeicherte Auswahl gilt weiterhin) | `oma-code` | Nicht automatisch installiert; `--with-new-skills` übergeben, um sie hinzuzufügen |
| **marketing** | Marktforschung, visuelles Design, Content-Produktion und Präsentationen | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Chrome DevTools vorbelegt (eine gespeicherte Auswahl gilt weiterhin) | `oma-code` | Nicht automatisch installiert; `--with-new-skills` übergeben, um sie hinzuzufügen |

Ein Rollenbündel, das in der interaktiven Abfrage oder mit `--preset all|engineer|researcher|marketing` gewählt wird, wird auf oberster Ebene als `preset:` in `.agents/oma-config.yaml` gespeichert. Es wird von `oma update` (das dessen Richtlinie für neue Skills liest) und von `oma update mcp` (das dessen Browser-Vorbelegung erneut anwendet, wenn keine gespeicherte Browser-Auswahl existiert) erneut angewendet; übergeben Sie `--preset <name>` an `oma update` oder `oma update mcp`, um ein anderes Bündel zu setzen und zu speichern. Bei einer nicht-interaktiven Neuinstallation wird das gespeicherte Bündel wiederverwendet. Ein frischer nicht-interaktiver Lauf ohne gespeichertes Bündel installiert alle Skills, schreibt aber kein `preset:`; übergeben Sie `--preset all`, um es zu speichern.

**Ältere reine Skill-Presets** bleiben für bestehende Skripte über `--preset` nutzbar. Sie wählen nur die Skill-Achse aus: Sie belegen weder ein Browser-MCP noch einen Code-Intelligence-Provider oder eine Richtlinie für neue Skills vor und werden nicht als `preset:` gespeichert. Gemeinsame Dateien, Agenten, Workflows, Hooks und die Provider-Einrichtung folgen ansonsten weiterhin dem Laufzeit-Installer, und eine Neuinstallation mit einem kleineren Preset behält zuvor installierte Skills.

| Preset | Passend, wenn das Projekt Folgendes umfasst | Enthaltene Skills | Anzahl |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | Web- und Mobile-Clients mit Backend und Terraform-Infrastruktur | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | Ein Web-Frontend mit Backend und Datenbank | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | Eine Mobile-App mit Backend und Datenbank | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Nur eine Web-UI | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | Eine API oder einen Service mit Datenbank | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Nur eine Mobile-App | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Arbeit an Infrastruktur, CI/CD und Observability | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Sicherheitsscans, Code-Review und Behebung | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Papers, Marktforschung und PDF/HWP/Office-Konvertierung | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Design-Assets, Bilder, Sprache und schriftliche Inhalte | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Presets sind Skill-Bundles; sie erzeugen keine eigene Subagentendefinition pro Skill. Das Preset `all` wird aus der aktuellen Skill-Registry erweitert, daher kann die Liste mit dem Repository wachsen. Die kuratierten Rollenbündel und die älteren Domänen-Presets enthalten nur die Skills für diesen Schwerpunkt.

Wählen Sie ein Preset über die Befehlszeile:

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` verwendet die Rollenbündel- und Legacy-Namen aus den Tabellen oben und hat Vorrang vor den interaktiven Preset- und Skill-Abfragen sowie dem nicht-interaktiven Standard `all`. Ein unbekannter Name wird abgelehnt, bevor die Installation beginnt. Ohne die Option fragt der Installer interaktiv nach einem Preset und behält unbeaufsichtigt den bisherigen Auswahlablauf bei. Eine benutzerdefinierte Auswahl gibt es nur im interaktiven Menü; `custom` und leere Werte akzeptiert `--preset` nicht. Im interaktiven Modus lassen sich die vorbelegten Skills eines Rollenbündels noch feinjustieren, wenn der Installer fragt, ob sie angepasst werden sollen.

Lesen Sie nach der Installation die Liste der ausgewählten Skills und den Bericht zur Workflow-Verfügbarkeit. Ein Workflow wird nur bereitgestellt, wenn die Manifeste seiner erforderlichen Skills gültige Namen und Beschreibungen haben. Bereits vorhandene, beibehaltene Skills können diese Anforderungen erfüllen. Bedingte Referenzen werden getrennt gemeldet und erweitern das ausgewählte Preset nicht. Diese Prüfung deckt Manifeste ab; Tools, Provider, Zugangsdaten und die Ausführung brauchen weiterhin eigene Prüfungen.

### Workflows, die Skills außerhalb eines Presets benötigen {#workflows-that-need-skills-outside-a-preset}

Jedes Preset kopiert die Workflow- und Agentendefinitionen. Befehle und Prompts werden nur für Workflows bereitgestellt, deren erforderliche Skills verfügbar sind. Eine frische Frontend-Installation lässt zum Beispiel `/docs` nicht verfügbar, weil `oma-docs` fehlt, während `/work` und `/ultrawork` verfügbar sind: Die PM-, QA- und Orchestration-Skills des Presets erfüllen deren Einstiegsanforderungen. Die Rollenbündel folgen derselben Regel: Eine frische `engineer`-Installation deckt `/docs`, `/explain` und `/security` ab, eine frische `researcher`-Installation deckt `/explain` ab, nicht aber `/plan` oder `/review` (ihr fehlen PM und QA), und eine frische `marketing`-Installation deckt `/video` und `/plan` ab, nicht aber `/review`. Der Installer meldet den fehlenden Skill, ohne auf `all` umzuschalten.

| Workflow | Erforderliche Einstiegs-Skills | Presets, die sie enthalten |
|----------|-------------|-------------------------|
| `/oma-mode` | keine | jedes Preset |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all, engineer |
| `/explain` | oma-explanation | all, engineer, researcher |
| `/security` | oma-security | all, engineer, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all, marketing |
| `/design` | oma-design | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/scm` | oma-scm | jedes Preset |

Zweigspezifische Referenzen bleiben Hinweise. `/convert` wählt zum Beispiel PDF-, HWP- oder Video-Tools, nachdem es seine Eingabe geprüft hat; `/oma-mode` und `/ultrawork` können für einen Refactoring-Zweig `oma-refactor` brauchen. Diese Referenzen sind keine unbedingten Einstiegsanforderungen.

Führen Sie `oma doctor` aus, um fehlende oder ungültige Manifeste zu diagnostizieren. Um einen fehlenden Skill hinzuzufügen, führen Sie `oma install` aus und wählen **Select individually**. Führen Sie nach der Reparatur eines Manifests `oma link` aus, um die Workflow-Bereitstellung zu aktualisieren; eine erneute Installation aktualisiert sie ebenfalls. Verwenden Sie bei einer globalen OMA-Installation den passenden `--global`-Geltungsbereich. Vorhandene Benutzerbefehle bleiben erhalten, wenn nicht verfügbare OMA-Befehle entfernt werden.

### Domain-Plugins {#domain-plugins}

Benutzer des Claude-Code-Marketplace können einen Domain-Eintrag wählen, nachdem sie den Marketplace `oh-my-agent` hinzugefügt haben:

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

Die Domain-Einträge enthalten die Frontend-, Security- oder Research-Skills und eine passende Auswahl nativer Agenten. Jeder hat außerdem einen Befehl für jeden Workflow, den diese Skills ausführen können, etwa `/oma-security:security`. Ihr Sitzungs-Bootstrap übergibt dieses Preset an den Laufzeit-Installer. Die gemeinsame Laufzeiteinrichtung und bereits installierte Skills folgen dem oben beschriebenen Installer-Verhalten. Der Eintrag `oma` behält das vollständige Plugin. Dieselben Domain-Roots sind im erzeugten Codex-Marketplace-Katalog sowie in den Katalogen für Grok Build und ZCode deklariert. Antigravity CLI (`agy plugin install ./antigravity-plugin` auf dem erzeugten Baum oder dem Release-Asset `oma-antigravity-plugin.tar.gz`), Grok Build CLI, ZCode und Kimi Code (`/plugins install`) lesen jeweils ihr eigenes erzeugtes Manifest; die genauen Schritte je Host stehen unter [Claude-kompatible Plugin-Hosts](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts).

Die gepinnten Host-CI-Jobs registrieren den lokalen Marketplace auf frischen Runnern, installieren Domain-Einträge und prüfen das resultierende Inventar. Diese Prüfungen laufen ohne Modellaufrufe. Laufzeit-Zugangsdaten, externe Provider und eine erfolgreiche erste Aufgabe brauchen weiterhin eine eigene Verifikation. Release-Prüfungen verlangen außerdem, dass beide Manifeste in jedem Domain-Root zur CLI-Version passen und einen Release-Please-Versions-Updater haben.

Die gemeinsamen Ressourcen (`_shared/`) werden unabhängig vom Preset immer installiert. Dazu gehören Core-Routing, Context Loading, Ergebnisvertrag und Memory-Protokoll.

### Was erstellt wird

Nach der Installation enthält Ihr Projekt:

```text
.agents/
├── oma-config.yaml          # Your preferences
├── mcp.json                 # MCP server configuration
├── skills/
│   ├── _shared/             # Shared resources (always installed)
│   │   ├── core/            # skill-routing, context-loading, etc.
│   │   ├── runtime/         # memory-protocol, result-contract
│   │   └── conditional/     # experiments, diagram-engine, etc.
│   ├── oma-frontend/        # Per preset
│   │   ├── SKILL.md
│   │   └── resources/
│   └── ...                  # Other selected skills
├── workflows/               # Workflow definitions (all 20, every preset)
├── agents/                  # Subagent definitions (all 12, every preset)
├── hooks/                   # Hook sources (core/, variants/)
├── rules/                   # Project rules
├── results/                 # Plans and agent results (populated by workflows)
└── state/                   # Persistent workflow and coordination state
    └── memories/            # Runtime coordination state

.claude/
├── settings.json            # Vendor settings, when Claude Code is selected
├── hooks/
│   ├── oma-hook.sh          # Generated wrapper for the in-process hook chain
│   └── hud.ts               # Optional [OMA] statusline indicator
├── skills/                  # Symlinks → .agents/skills/
└── agents/                  # Generated native subagent files, when supported
```

Der Installer erstellt Vendor-Verzeichnisse nur für die ausgewählten Hosts. Die Hook-Quelle bleibt in `.agents/hooks/core/`; erzeugte Vendor-Dateien sind Integrationsausgaben.

---

## Methode 3: Globale Installation {#method-3-global-install}

Für CLI-Nutzung (Agenten-Spawning und Diagnose) installieren Sie oh-my-agent global:

:::note
Dieser Abschnitt installiert den Befehl `oma`. Das ist nicht dasselbe wie `oma install --global`, das Skills, Workflows und Regeln für jedes Projekt im globalen OMA-Home (`~/.oma/.agents/`) installiert. Siehe [Globale Installation](../guide/global-install.md).
:::

### Homebrew (macOS/Linux)

```bash
brew install oh-my-agent
```

### npm / bun global

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

Damit wird der Befehl `oma` global installiert und Sie erhalten aus jedem Verzeichnis Zugriff auf alle CLI-Befehle:

```bash
oma doctor # Health check
oma doctor --profile # Show resolved model/CLI per dispatch role
oma agent spawn # Spawn agents from terminal
oma agent status # Check agent status
oma agent review # Code review via an external CLI
oma docs verify # Check documentation references
oma skill audit # Audit skill routing descriptions
oma stats get # Session statistics
oma recap # Conversation history recap across AI tools
oma link # Regenerate vendor-native files from `.agents/` SSOT
oma update # Update installed skills from the registry
oma verify agent <agent-type> # Verify agent output (build/test/scope/secrets)
oma describe # Introspect CLI commands as JSON
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` ist die Kurzform von `oh-my-agent`; beide funktionieren als CLI-Befehle.

---

## Installation der KI-CLI-Tools

Sie benötigen mindestens ein installiertes KI-CLI-Tool. oh-my-agent unterstützt mehrere Vendors, die Sie über unterschiedliche CLIs für unterschiedliche Agenten mischen können.

### Claude Code

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

Die Authentifizierung erfolgt beim ersten Start automatisch. Claude Code verwendet `.claude/` für Hooks und Einstellungen; Skills werden aus `.agents/skills/` verlinkt.

### Codex CLI

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

Führen Sie nach der Installation `codex login` zur Authentifizierung aus.

### Qwen CLI

```bash
bun install --global @qwen-code/qwen-code
```

Führen Sie nach der Installation `/auth` innerhalb der CLI zur Authentifizierung aus.

### Antigravity CLI (`agy`)

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

Die Authentifizierung übernimmt `agy` beim ersten Start. Das Binary heißt `agy`. Setzen Sie in headless-Umgebungen stattdessen `ANTIGRAVITY_API_KEY`. `oma doctor` meldet den Authentifizierungsstatus über `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml

Der Befehl `oma install` erstellt `.agents/oma-config.yaml`. Dies ist die zentrale Konfigurationsdatei für das gesamte Verhalten von oh-my-agent:

```yaml
# Required
language: en
model_preset: auto          # follows the current runtime's native model settings

# Optional — date/time preferences
date_format: ISO
timezone: Australia/Sydney  # omit to use the system timezone

# Optional — auto-update the CLI in background
auto_update_cli: true
telemetry: false

# Optional — capability providers (defaults are context7/native/oma-code/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: oma-code
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while the provider is available (off to disable)
#   semantic_memory: agentmemory

# Optional — browser DevTools MCP. Omit to preserve the current setup.
# mcp:
#   devtools_browsers: [aside]

# Optional — partial override per agent (object-only, shallow merge)
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
  qa:      { model: anthropic/claude-sonnet-5-6 }

# Optional — user-defined model slugs
# models:
#   my-fast:
#     cli: antigravity
#     cli_model: "Gemini 3.8 Flash (Medium)"
#     supports: { thinking: true }
```

### Feldreferenz

| Feld | Typ | Erforderlich | Beschreibung |
|------|-----|--------------|--------------|
| `language` | string | Ja | Antwortsprachcode. Unterstützt en, ko, ja, zh, es, fr, de, pt, ru, nl, pl. |
| `model_preset` | string | Ja | Aktiver Schlüssel des [Modell-Presets](./glossary.md#model-preset). `auto` folgt der aktuellen Laufzeit; feste Schlüssel sind `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` und `mixed`. Siehe [Modelle pro Agent](../guide/per-agent-models.md). |
| `preset` | string | Nein | Gespeichertes Rollen-Installations-Preset (`all`, `engineer`, `researcher` oder `marketing`), das bei der Installation gewählt wurde. `oma update` wendet seine Richtlinie für neue Skills erneut an und `oma update mcp` seine Browser-Vorbelegung; übergeben Sie `--preset` an einen der beiden Befehle, um ein neues Bündel zu setzen und zu speichern. Siehe [Presets](#presets). Dies ist getrennt von `model_preset`. |
| `agents` | map | Nein | Modell-Überschreibungen pro Rolle; `agents.default` enthält `cli` (wird nur von `oma agent spawn` gelesen: der Vendor, der gestartet wird, wenn die Laufzeit unbekannt ist) sowie die Standardwerte für `effort`, `thinking` und `memory`. |
| `providers` | map | Nein | Capability-Provider: `code_intelligence` (`oma-code`, `gortex` oder `serena`), `code_intelligence_guard` (`block` oder `off`), `docs` (`context7`), `web` (`native` oder `brave`) und `semantic_memory` (`agentmemory`, `honcho` oder `none`); deren Abschnitte für Zugangsdaten (`brave`, `exa`, `honcho`); und benannte LLM-Provider wie `free` (das FreeLLMAPI-Gateway, das `model_preset: free` verwendet). API-Schlüssel gehören in Umgebungsvariablen. |
| `date_format` | string | Nein | Zeitstempelformat (`ISO`, `US`, `EU`). Standard: `ISO`. |
| `timezone` | string | Nein | Zeitzonenkennung (zum Beispiel `Asia/Seoul`). Ohne Wert wird die Zeitzone des Hosts verwendet. |
| `auto_update_cli` | boolean | Nein | Ob `oma update` auch die CLI aktualisiert. Der Befehl wartet auf den Paketmanager und prüft, welche Version PATH auswählt. Standard: `true` (mit `false` deaktivieren). Ist die CLI älter als die Assets des Projekts, aktualisiert `oma update` zuerst die CLI und bittet um einen erneuten Lauf; gelingt das nicht, hält es an, ohne die Assets zu ändern. |
| `telemetry` | boolean | Nein | Opt-in für Vendor-Telemetrie. Standard: `false`. |
| `agents` | map | Nein | Partielle Überschreibungen pro Agent (nur `AgentSpec`-Objekte). Werden flach über Preset-Standardwerte gemergt. |
| `models` | map | Nein | Benutzerdefinierte Modell-Slugs, früher in `models.yaml`. |
| `mcp.devtools_browsers` | list | Nein | Browser für DevTools MCP: `aside`, `chrome`, `ego` oder `firefox`. Ohne Wert bleibt die vorhandene Einrichtung erhalten; `[]` deaktiviert den Browser-Server ausdrücklich. |

> **Konfigurationsformat:** OMA liest die gemeinsame Konfiguration aus `.agents/oma-config.yaml`. Lokale Einstellungen stehen in `.agents/oma-config.local.yaml`. Install, Link und Update tragen die Datei in `.gitignore` ein. Eine fehlerhafte lokale Datei bricht das Laden der Konfiguration ab. `OMA_MODEL_PRESET` überschreibt den Dateiwert für den aktuellen Prozess.

### Vendor-Auflösung

Beim Starten eines Agenten löst die CLI die Einstellungen in zwei Schritten auf: `agents.<id>`, dann die Laufzeit (`model_preset: auto`) oder der Eintrag des ausgewählten eingebauten Presets für die Rolle. Eine Rolle, die das Preset nicht aufführt, folgt der Laufzeit. Bei `model_preset: auto` liefert die native Konfiguration der aktuellen Laufzeit das Modell; eine unbekannte Laufzeit fällt auf `agents.default.cli` zurück. Die vollständige Matrix steht unter [Modelle pro Agent](../guide/per-agent-models.md).

---

## Verifikation: `oma doctor`

Prüfen Sie nach Installation und Einrichtung, ob alles funktioniert:

```bash
oma doctor
```

Dieser Befehl prüft:
- Die ausgewählte Host-CLI ist installiert und erreichbar; optionale Tools werden getrennt gemeldet.
- Konfigurierte MCP-Servereinträge sind gültig (zum Beispiel `oma-code`, Gortex, Serena, Context7 oder DevTools).
- Skill-Dateien existieren mit gültigem SKILL.md-Frontmatter.
- Symlinks und Hook-Skripte zeigen auf gültige Ziele.
- Hooks sind in den Vendor-Einstellungsdateien korrekt konfiguriert.
- Ausgewählte Code-Intelligence- und Memory-Provider sind erreichbar (bei Gortex zusätzlich, ob sich das aktuelle Projekt in der Menge der vom Daemon verfolgten Projekte befindet).
- Bei Serena prüft `oma doctor` den `PATH` und den MCP-Eintrag.
- `oma-config.yaml` ist mit den erforderlichen Feldern gültig.

Wenn etwas nicht stimmt, nennt `oma doctor` das fehlende oder ungültige Element und trennt Blocker für die erste Aufgabe von Warnungen zu optionalen Integrationen.

Für das aufgelöste Modell und die CLI jedes Agenten führen Sie aus:

```bash
oma doctor --profile
```

Die vollständige Matrix und Migrationsdetails stehen unter [Modelle pro Agent](../guide/per-agent-models.md).

---

## Aktualisierung

### CLI-Aktualisierung

```bash
oma update
```

Damit wird die globale oh-my-agent-CLI auf die neueste Version aktualisiert.

### Projekt-Skills aktualisieren

Skills und Workflows innerhalb eines Projekts können über die GitHub Action (`apps/update-action/`) automatisch oder manuell durch erneutes Ausführen des Installers aktualisiert werden:

```bash
bunx oh-my-agent@latest
```

Der Installer erkennt vorhandene Installationen und bietet eine Aktualisierung an, wobei `oma-config.yaml` und benutzerdefinierte Konfigurationen erhalten bleiben.

---

## Nächste Schritte

Öffnen Sie Ihr Projekt in der ausgewählten KI-IDE oder CLI und beginnen Sie, oh-my-agent zu verwenden. Skill-Routing hängt vom Host ab; aktivierte Hooks können Workflows erkennen. Probieren Sie:

```text
"Build a login form with email validation using Tailwind CSS"
```

Oder verwenden Sie einen Workflow-Befehl:

```text
/plan authentication feature with JWT and refresh tokens
```

Weitere Beispiele finden Sie im [Nutzungsleitfaden](/docs/guide/usage). Unter [Agenten](/docs/core-concepts/agents) erfahren Sie, welche Aufgaben die einzelnen Spezialisten übernehmen. Wenn sich die Installation oder ein Hook nicht wie erwartet verhält, siehe [Fehlerbehebung](../guide/troubleshooting.md).
