---
title: "CLI-Befehle"
description: Vollständige Referenz aller oh-my-agent-CLI-Befehle mit Syntax, Optionen und Beispielen, nach Kategorien geordnet.
---

# CLI-Befehle

Nach der globalen Installation (`bun install --global oh-my-agent`) kannst du `oma` oder `oh-my-agent` verwenden. Für eine einmalige Nutzung ohne Installation führe `npx oh-my-agent` aus.

Die Umgebungsvariable `OH_MY_AG_OUTPUT_FORMAT` kann auf `json` gesetzt werden, um JSON zur Standardausgabe aller Befehle zu machen, die die gemeinsamen Optionen `--json` / `--output` verwenden. Ein explizites `--output text` hat weiterhin Vorrang.

Wenn ein Befehl mit `Unknown command`, `Unexpected argument` oder `Removed option` fehlschlägt, siehe [Entfernte Schreibweisen](#aliases) auf dieser Seite; für Probleme mit Installation, Hooks und Laufzeit siehe [Fehlerbehebung](../guide/troubleshooting.md).

## Mit einer Aufgabe beginnen {#start-with-a-task}

Wähle den kleinsten Befehl, der deine Frage beantwortet. Jeder unten aufgeführte Befehl gibt einen Pfad oder Bericht aus, den du prüfen kannst, bevor du mit dem nächsten Schritt fortfährst.

| Aufgabe | Hier beginnen | Erwartetes Ergebnis |
|:-----|:-----------|:----------------|
| Ein Projekt installieren oder reparieren | `oma install` und dann `oma doctor` | Installierte Ressourcen und ein Gesundheitsbericht; verwende `oma doctor --profile`, wenn es um die Modellauflösung geht. |
| Einen Befehl oder eine Option aus einem Agenten herausfinden | `oma describe` oder `oma describe "image generate"` | JSON mit Argumenten, Optionen und verschachtelten Befehlen. |
| Ein Bild erzeugen | `oma image generate "<prompt>" --output json` | Bildpfade und ein Manifest unter `.agents/results/images/`. |
| Ein Video planen oder rendern | `oma video generate "<brief>" --dry-run` | Ein Laufverzeichnis mit Planungsartefakten; Composition und Render erst nach dem Authoring ausführen. |
| Sprache erzeugen oder Audio transkribieren | `oma voice say "<text>" --profile <name>` oder `oma voice transcribe <file>` | Eine WAV-Datei oder ein Markdown-Transkript, jeweils mit Manifest, unter `.agents/results/voice/`. |
| Einen interaktiven Code-Explainer erstellen | `/explain` | Ein validiertes eigenständiges HTML-Artefakt unter `.agents/results/explain/`. |
| Eine HTML-Erklärung prüfen | `oma explain validate <file>` | Deterministische Prüfung der eigenständigen HTML-Datei. |
| Community-Signale recherchieren | `oma market detect-trap "<topic>"` | Ein Vorabprüfungsergebnis; fahre nur bei bestandenem Gate mit `oma market resolve --output json` und dem Upstream-Lauf fort. |
| Ein Paper konvertieren oder prüfen | `oma scholar search "<query>"` | Suchergebnisse von Knows, OpenAlex oder Semantic Scholar; ein Sidecar mit `oma scholar get` abrufen. |
| Ein Slide-Deck erstellen | `oma slide create --output-dir <dir>` | Ein Arbeitsverzeichnis, das erstellt, validiert, gebündelt und exportiert werden kann. |
| Dokumentationsdrift prüfen | `oma docs verify --json` | Ein strukturierter Bericht über defekte Referenzen und ein neu erzeugter Referenzindex. |
| Einen wiederkehrenden Agenten planen | `oma schedule create backend "<task>" --every 2h --dry-run` | Der aufgelöste Cron-Ausdruck; registriert wird erst, wenn du den Befehl ohne `--dry-run` erneut ausführst. |
| Skill-Qualität prüfen | `oma skill lint` oder `oma skill audit` | Offline-Berichte; lies [Einen Skill-Befehl wählen](#choosing-a-skill-command), bevor du einen Befehl ausführst, der Modelle aufruft. |

Die kanonischen Namen unten stammen aus `oma describe`. Nur diese durch Leerzeichen getrennten Pfade werden akzeptiert: Ältere Schreibweisen wie `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, Doppelpunktformen wie `agent:spawn` und die Kurznamen `viz`, `s` und `img` schlagen mit `Unknown command` oder `Unexpected argument` fehl. Siehe [Aliase und entfernte Schreibweisen](#aliases).

## Aktuelle Befehlsoberfläche {#current-command-surface}

Für die genaue Argumentgrammatik nutze das `--help` der jeweiligen Familie oder `oma describe <path>`; [CLI-Optionen](./options.md) listet die Registry-Flags für jeden Befehlspfad auf.

| Familie | Registrierte Pfade |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

Andere OMA-Prozesse rufen einige interne Einstiegspunkte auf (`hook script`, `hook cli-update`, `schedule inspect`). Sie funktionieren weiterhin, werden aber in der Hilfe und in `oma describe` ausgeblendet; du brauchst sie nicht von Hand auszuführen.

Wenn ein Befehl seine übrigen Argumente an ein anderes Tool delegiert, lässt die Registry seine Optionen absichtlich offen. Das gilt für `market run` und `profile run`; lies die aufgelöste Upstream-Hilfe, bevor du eine ändernde oder netzwerkgebundene Operation ausführst.

---

## Einrichtung und Installation {#setup-installation}

### install

`oma` ohne Argumente startet den interaktiven Laufzeit-Installer. `oma install` ist die explizite Form und akzeptiert ein Skill-Preset sowie Optionen zur Providerauswahl. Für das vorübergehende Laden von Anweisungen für eine Aufgabe siehe [Setup wählen](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Option | Zulässige Werte |
|:-------|:----------------|
| `--preset <name>` | Ein Rollen-Installations-Preset (`all`, `engineer`, `researcher` oder `marketing`) oder ein älteres reines Skill-Preset (`frontend`, `research`, `fullstack` und die anderen [benannten Skill-Presets](../getting-started/installation.md#presets)). Die individuelle Custom-Auswahl nutzt das interaktive Menü. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Honcho-API-Origin (Standard für eine neue Verbindung: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | Honcho-Workspace-ID (Standard für eine neue Verbindung: `oma`) |

`--web-search`, `--code-intelligence` und `--semantic-memory` behalten die gespeicherte Providerauswahl bei, wenn sie weggelassen werden. `--honcho-url` und `--honcho-workspace` konfigurieren eine neue Honcho-Verbindung, wenn dieser Provider ausgewählt ist. Das Root-Flag `-y, --yes` überspringt Nachfragen und verwendet Standardwerte; `--global` zielt auf `$OMA_HOME/.agents/` (Standard `~/.oma/.agents/`). Eine Projektinstallation bleibt bei `<cwd>/.agents/`, auch wenn `OMA_HOME` gesetzt ist.

`--preset` hat Vorrang vor der interaktiven Preset-Abfrage und dem unbeaufsichtigten Standard `all`. Unbekannte Namen, leere Werte und `custom` werden vor der Installation abgelehnt. Ein Rollenbündel belegt die Skill-Liste, die Auswahl des DevTools-Browser-MCP und den Code-Intelligence-Provider vor und wird auf oberster Ebene als `preset:` in `.agents/oma-config.yaml` gespeichert; jeder vorbelegte Wert lässt sich bei seiner eigenen Abfrage weiterhin ändern. Ein älterer reiner Skill-Name wählt nur Skill-Inhalte aus. Keine der beiden Ebenen filtert gemeinsame Dateien, Workflow-/Agentendefinitionen oder Hooks, und beide behalten andere installierte Skills. [Workflows, die Skills außerhalb eines Presets benötigen](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset), können daher vom ausgewählten Bündel abweichen.

**Funktionsweise:**
1. Führt Migrationen aus, die keine Anbieterauswahl erfordern.
2. Erkennt im interaktiven Modus andere Agenten-Tools und fragt, ob sie deinstalliert werden sollen (Standard: behalten). `--yes`, `OMA_YES` und CI-Installationen behalten sie; `oma update` bietet keine Entfernung an.
3. Verwendet `--preset`, wenn es angegeben ist; sonst fragt es im interaktiven Modus zuerst nach einem Installations-Preset (dessen vorbelegte Skills sich feinjustieren oder per Custom-Auswahl ersetzen lassen) und verwendet bei einer unbeaufsichtigten Neuinstallation das gespeicherte `preset:` weiter. Eine neue unbeaufsichtigte Einrichtung ohne `--preset` installiert alle Skills.
4. Wenn Backend ausgewählt ist, fragt nach der Sprachvariante (Python, Node.js, Rust, Other).
5. Fragt, welche CLI-Tools konfiguriert werden sollen.
6. Lädt das neueste Tarball aus der Registry herunter.
7. Installiert gemeinsame Ressourcen, Workflows, Konfigurationen und ausgewählte Skills.
8. Installiert Vendor-Anpassungen für die ausgewählten Vendors. Siehe [Was der Installer standardmäßig außerdem tut](../getting-started/installation.md#what-the-installer-also-does-by-default) für Änderungen auf Projekt- und HOME-Ebene.
9. Erstellt CLI-Symlinks.
10. Bietet die empfohlene **globale** Git-Konfiguration zur optionalen Bestätigung an:
    - `rerere.enabled=true` — Wiederverwendung von Merge-Konfliktlösungen in Multi-Agenten-Projekten
    - `init.defaultBranch=main` — einheitlicher Standardbranch für neue Repositories
    - Unter `--yes` / CI vollständig übersprungen (gibt stattdessen Hinweise zur manuellen Behebung aus)
11. Bietet die Konfiguration von MCP an, wo dies zutrifft.
12. Fragt nach einem GitHub-Stern, wenn `gh` authentifiziert ist.

Die Abschlusszusammenfassung listet die ausgewählten Skills auf und prüft referenzierte Skill-Manifeste anhand der tatsächlich vorhandenen Dateien, einschließlich behaltener Skills und bedingter Zweige. Sie meldet fehlende oder nicht lesbare Workflow-/Agenten-Skill-Referenzen und verweist für diesen Installationsstamm auf den Doctor-Befehl. Das ist eine statische Manifest-Abdeckung; Ressourceninhalte, Tools, Provider und die Ausführung werden nicht geprüft.

**Beispiel:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor {#doctor}

Gesundheitscheck für CLI-Installationen, MCP-Konfigurationen und den Skill-Status.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | Ausgabe als JSON. Der Befehl beendet sich mit `1`, wenn der `issues`-Zähler des Berichts größer als null ist. |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |
| `--profile` | Profil-Gesundheitsmatrix anzeigen. Zeigt den aufgelösten Modell-Slug, die CLI und den Authentifizierungsstatus pro Agent aus dem aktiven `model_preset` und den `agents:`-Überschreibungen. Siehe [Agentenmodelle](../guide/per-agent-models.md). |

**Geprüft wird:**
- CLI-Installationen: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` und `pi` (Version und Pfad). Eine fehlende CLI zählt nur dann als Problem, wenn `vendors:` in `oma-config.yaml` sie aufführt.
- Authentifizierungsstatus jeder CLI.
- MCP-Konfiguration jeder installierten CLI: die erste Datei, die der Host liest und die einen Server nennt, Projekt vor Benutzer.
- Installierte Skills: welche Skills vorhanden sind und welchen Status sie haben.
- Memory-Store-Verzeichnis: Vorhandensein und Dateianzahl von `.agents/state/memories/` (ältere Projekte verwenden ersatzweise den veralteten Pfad `.serena/memories/`).
- Marker für doppelte Installationen (Projekt gegenüber global) und zugehörige Warnungen.
- Empfohlene **globale** Git-Konfiguration (`gitRecommended` in JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Jede Abweichung zählt zur Gesamtzahl der Probleme (`issues` in JSON)
- Projektbezogene Vendor-Kontextdatei (`AGENTS.md`-OMA-Block, wenn Codex, Qwen oder Claude Code ≥ 2.1.277 installiert ist).
- AgentMemory-, State-/Hook-Gesundheit, die Sprachen, für die `oma-code` antwortet, und zugehörige Problemzähler.
- Skills und Workflows der Vendors, die in `vendors` stehen (`hostSkills` in JSON): was in dem Ordner fehlt, den der jeweilige Vendor liest. Bei den meisten ist das `.agents/skills`, bei Claude Code, Hermes und Kiro ein eigener Ordner. Jeder Ordner mit einer Lücke zählt zur Gesamtzahl der Probleme, und `oma link` füllt sie.
- Alte Einträge in den Vendor-Ordnern: Links und Dateien, die oma geschrieben hat, egal ob der Vendor ausgewählt ist. Einträge, deren Workflow oder Skill in `.agents/` nicht mehr existiert (`danglingWrappers` in JSON), öffnen eine fehlende Datei; jeder zählt zur Gesamtzahl der Probleme. Einträge, die einen Skill oder Workflow ein zweites Mal zeigen (`secondEntries` in JSON), sind nur ein Hinweis. `oma link` entfernt beide.
- Links, die Git als Textdateien geschrieben hat (`linkTexts` in JSON), wie es unter Windows ohne Entwicklermodus geschieht: Der Vendor findet dort nichts, und OMA lässt die Datei, wie sie ist. Der Bericht nennt sie und die Befehle, die helfen; siehe [Fehlerbehebung](../guide/troubleshooting.md#find-your-error). Alle zusammen zählen als ein Problem.
- Eingestellte Skills (`retiredSkills` in JSON): Skills, die oma installiert hat und die dieses Release nicht mehr ausliefert. Sie bleiben erhalten, weil sich auf der Festplatte nicht erkennen lässt, ob du sie geändert hast; der Bericht gibt für jeden den Befehl zum Entfernen aus. Das ist ein Hinweis und zählt nicht als Problem.
- Doppelt aufgeführte Skills (`pluginDuplicates` in JSON): Das oh-my-agent-Plugin von Claude Code oder Codex ist eingeschaltet, während `oma install` dieselben Skills dem Projekt oder Ihnen gegeben hat. Der Bericht nennt die Skills und wie Sie das Plugin für dieses Projekt ausschalten. Es wird nichts ausgeschaltet, und es zählt nicht als Problem.
- Berichte in Codex (`codexReports` in JSON): Das Projekt verwendet Codex, aber Ihre Codex-Konfiguration hält `.agents/results` und `.agents/state` schreibgeschützt. Der Bericht nennt die Seite mit der Einstellung, [Codex-Berechtigungen](../guide/codex-permissions.md). Es zählt nicht als Problem.

**Automatische Reparatur:** Werden fehlende Skills erkannt, bietet `doctor` deren interaktive Installation an. Fehlt die empfohlene Git-Konfiguration oder ist sie falsch, werden dieselben optionalen globalen Korrekturen wie bei install/update angeboten. Ohne Terminal sowie mit `CI=true` oder `OMA_YES=1` fragt es nichts und meldet diese Befunde zusammen mit dem jeweiligen Korrekturbefehl.

**Beispiele:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Skills auf die neueste Version aus der Registry aktualisieren.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `-f, --force` | Benutzerdefinierte Konfigurationsdateien (`oma-config.yaml`, `mcp.json`) überschreiben |
| `--with-new-skills` | In dieser Version neue Skills installieren; ohne das Flag entscheidet das gespeicherte Installations-Preset (`all` übernimmt neue Skills, die kuratierten Rollenbündel nicht), andernfalls werden nur bereits installierte Skills aktualisiert. |
| `--ci` | Nicht-interaktiven CI-Modus ausführen (Nachfragen überspringen, Klartextausgabe) |
| `-y, --yes` | Nachfragen überspringen. Der Vendor-Geltungsbereich bleibt unverändert: Nur vorhandene Vendor-Verzeichnisse werden aktualisiert, sofern nicht `--all` oder `--vendor` angegeben ist. |
| `--allow-downgrade` | Ersetzt neuere installierte Assets durch das Release dieser älteren CLI. Ohne das Flag aktualisiert `oma update` zuerst die CLI und hält an, oder endet mit einem Fehler und dem auszuführenden Befehl, ohne Assets zu schreiben (interaktiv kann stattdessen nachgefragt werden). |
| `--all` | Alle unterstützten projektbezogenen Vendors erstellen oder aktualisieren. |
| `--vendor <vendors>` | Bestimmte Vendors erstellen oder aktualisieren. Akzeptiert eine durch Kommas getrennte Liste wie `claude,qwen`. |
| `--preset <name>` | Installations-Preset, das erneut angewendet und gespeichert wird (`all`, `engineer`, `researcher` oder `marketing`). Ohne das Flag entscheidet das gespeicherte `preset:` über den Umgang mit neuen Skills. Wird auch als `oma update mcp --preset <name>` akzeptiert und wendet dann die Browser-Vorbelegung des Bündels erneut an. |

**Funktionsweise:**
1. Verwendet die Version der laufenden CLI als zu installierendes Release (`bunx oh-my-agent@25.9.0 update` installiert 25.9.0).
2. Vergleicht sie mit der lokalen Version in `.agents/skills/_version.json`.
3. Beendet sich, falls bereits die aktuelle Version installiert ist.
4. Lädt das Asset `agent-skills.tar.gz` dieses Releases herunter und verifiziert seine Prüfsumme vor dem Entpacken. Ein Release ohne dieses Asset beendet den Lauf.
5. Bewahrt benutzerdefinierte Dateien auf (außer bei `--force`).
6. Kopiert neue Dateien über `.agents/`.
7. Stellt aufbewahrte Dateien wieder her.
8. Aktualisiert Vendor-Anpassungen und erneuert Symlinks. Standardmäßig werden nur Vendor-Verzeichnisse berührt, die bereits im Projekt vorhanden sind. Derselbe Schritt entfernt omas Wrapper, deren Workflow oder Skill in `.agents/` nicht mehr existiert, in jedem Vendor-Verzeichnis, auch bei nicht ausgewählten Vendors und im eingestellten Verzeichnis `.gemini/`. Diese Bereinigung läuft auch, wenn die Installation bereits aktuell ist.
9. Bietet die empfohlene **globale** Git-Konfiguration an (dieselbe optionale Einstellung wie bei install: `rerere.enabled`, `init.defaultBranch`). Unter `--yes` / `--ci` und ohne Terminal wird sie übersprungen.

**Beispiele:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` besitzt eigene Optionen `--yes`, `--ci`, `--all`, `--vendor <vendors>` und `--preset <name>`. Damit werden unterstützte Browser-MCP-Server (Aside, Chrome DevTools oder Firefox DevTools) oder die ego lite CLI für die ausgewählten projektbezogenen Vendors ausgewählt. Der Befehl synchronisiert auch den MCP-Eintrag für `providers.code_intelligence`.

### uninstall

Von OMA verwaltete Dateien im ausgewählten Installationsstamm anzeigen oder entfernen:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` listet die Entfernungen auf, ohne Dateien zu ändern. `--yes` überspringt die Bestätigungsabfrage. Der Befehl bewahrt `oma-config.yaml`, `mcp.json` sowie die Skills, Agenten, Workflows und Regeln, die du selbst geschrieben hast.

In den Host-Ordnern entfernt er OMAs Hooks, Plugins, generierte Agenten und Regeln, MCP-Einträge, die `oma` starten, sowie den OMA-Block in `AGENTS.md`. Deine eigenen Einträge in denselben Dateien bleiben erhalten; die Vorschau markiert solche Dateien mit `~`. Andere Einstellungen, die OMA hinzugefügt hat — wie Berechtigungen, `env`, Browser-MCP-Server, `.gitignore`-Zeilen und `.githooks/` — bleiben ebenfalls erhalten.

Der AgentMemory-Dienst, `oma-code` und die Timer, die ältere Versionen für Serena eingerichtet haben, bedienen jedes Projekt auf dem Rechner; daher entfernt nur `oma uninstall --global` sie.

Wenn die Vorschau eine Datei enthält, die du noch brauchst, halte an und bewahre die Dry-Run-Ausgabe zur Prüfung auf.

### link {#link}

Vendor-native Dateien aus der SSOT `.agents/` neu erzeugen, ohne neu zu installieren.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` zeigt in einer Vorschau, was geschrieben würde, ohne Dateien zu ändern.

**Beispiele:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Ohne `--global` zielt link auf `<cwd>/.agents/`; mit `--global` auf `~/.oma/.agents/` (oder `$OMA_HOME/.agents/`). `OMA_HOME` ändert das Projektziel nicht. Siehe [Globale Installation](../guide/global-install.md).

**Funktionsweise:**
1. Erzeugt Vendor-native Agentendateien aus `.agents/agents/` neu
2. Aktualisiert Hooks und lokale Einstellungen für die ausgewählten Vendors
3. Erzeugt den Integrationsblock in `AGENTS.md` für jeden konfigurierten Vendor neu, Claude Code eingeschlossen. `CLAUDE.md` und `GEMINI.md` werden nie angelegt und erhalten nie einen OMA-Block. Claude Code ≥ 2.1.277 liest `AGENTS.md` nativ, ignoriert sie aber immer dann, wenn eine `CLAUDE.md` existiert; ist eine benutzereigene `CLAUDE.md` vorhanden, hängt link deshalb eine einzelne `@AGENTS.md`-Importzeile an. `oma update` entfernt außerdem den veralteten OMA-Block in `CLAUDE.md`, sobald diese Version erkannt wird oder wenn `claude` nicht in `vendors` steht
4. Verlinkt jeden Workflow in `.agents/skills`, den Ordner, den die meisten Vendors lesen. Claude Code, Hermes und Kiro lesen ihn nicht; deshalb setzt der Befehl Links auf die Skills und Workflows in ihren eigenen Ordner und legt ihn an, wenn er fehlt. Der von Hermes liegt in Ihrem HOME und wird nur angelegt, wenn Hermes in `vendors` steht.
5. Entfernt omas alte Einträge aus jedem Vendor-Verzeichnis, nicht nur bei den verlinkten Vendors: Links und generierte Dateien, deren Workflow oder Skill nicht mehr existiert, und alle, wenn der Vendor `.agents/skills` selbst liest. Eine Datei, die Sie geschrieben oder geändert haben, bleibt erhalten. Führt sie noch zu einem Workflow, den es nicht mehr gibt, nennt ein Hinweis die Datei. `--dry-run` listet auf, was entfernt würde.
6. Schreibt jeden Server mit einer Adresse (`url`) aus `.agents/mcp.json` in die MCP-Datei jedes Vendors, in der Form, die dieser Vendor erwartet, und gibt aus, wo du dich dafür anmeldest. Ein Vendor behält einen Server, den er unter diesem Namen schon hat; Cursor und Antigravity folgen der gemeinsamen Datei. Ein Server, den OMA nach Claude Code, Cursor oder Antigravity kopiert hat, wird entfernt, sobald er aus der gemeinsamen Datei verschwindet, außer du hast seinen Eintrag geändert. Ein Server, dessen Header oder Adresse einen Schlüssel oder eine Referenz enthält, geht an keinen weiteren Vendor; link nennt die Vendors, denen er fehlt

Verwende den Befehl nach Änderungen an `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` oder Hook-Definitionen.

**Modellverhalten:**
- Native Dispatches innerhalb desselben Vendors verwenden das im erzeugten Vendor-Agentenfile definierte Modell.
- Externe Fallback-Dispatches verwenden den `default_model` des jeweiligen Vendors aus `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Dispatch-Verhalten:**
- Entspricht der Ziel-Vendor der aktuellen Laufzeit und unterstützt diese Laufzeit native Rollenagenten, verwendet OMA nativen Dispatch.
- Andernfalls fällt OMA auf `oma agent spawn` zurück.

### Eine bestehende Installation neu konfigurieren {#setup-workflow}

Es gibt keinen `/setup`-Workflow. Um ein installiertes Projekt zu ändern, führe `oma install` erneut aus oder wähle mit `oma update mcp` die Browser-MCP-Server aus. Die Modellauflösung pro Agent prüfst du mit `oma doctor --profile`; Modell-Pins pro Agent stehen unter `agents:` in `.agents/oma-config.yaml` ([Agentenmodelle](../guide/per-agent-models.md)).

---

## Überwachung und Metriken {#monitoring-metrics}

### stats

Produktivitätsmetriken anzeigen.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Erfasste Metriken:**
- Anzahl der Sitzungen
- Verwendete Skills (mit Häufigkeit)
- Abgeschlossene Aufgaben
- Gesamte Sitzungszeit
- Geänderte Dateien, hinzugefügte Zeilen, entfernte Zeilen
- Zeitstempel der letzten Aktualisierung

**Kosten-Telemetrie** (über alle Dateien `session-cost-*.md` unter `.agents/state/memories/` aggregiert):
- Erfasste Tokens, wobei tatsächliche native Nutzung von Schätzungen anhand der Promptlänge unterschieden wird
- Gesamtzahl der Starts
- Reservierte Starts und Läufe mit teilweiser Abdeckung der nativen Nutzung
- Geschätzte USD anhand einer Ratentabelle pro Vendor; diese Schätzung ist von den tatsächlichen Token-Zahlen getrennt
- Aufschlüsselung pro Vendor (Tokens · Starts · USD)

Die USD-Schätzung ist kein abrechnungsgenauer Betrag. Konfiguriere `session.quota_cap` in `.agents/oma-config.yaml`, um den nächsten Start zu blockieren, sobald die erfasste Token-Nutzung oder die Anzahl der Starts ein Limit erreicht. Fehlende native Nutzung behält eine explizite Schätzung bei, und laufende Kindprozesse werden nicht unterbrochen. Siehe [Sitzungs-Quota-Limits](../guide/configuration-reference.md#session-quota-caps).

Metriken werden in `.agents/state/metrics.json` gespeichert; eine veraltete `.serena/metrics.json` wird gelesen, wenn sie vorhanden ist. Die Daten werden aus Git-Statistiken und Memory-Dateien erfasst.

**Beispiele:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Den Konversationsverlauf von KI-Tools über Claude-, Codex-, Gemini-, Antigravity-, Qwen-, Cursor- und Grok-Sitzungen zusammenfassen.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `--window <period>` | Zeitfenster: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Bestimmtes Datum (`YYYY-MM-DD`); hat Vorrang vor `--window` | |
| `--since <date>` | Erster Tag eines Zeitraums (`YYYY-MM-DD`); nicht mit `--window` oder `--date` kombinierbar | |
| `--until <date>` | Letzter Tag des Zeitraums, einschließlich (`YYYY-MM-DD`); braucht `--since` | heute |
| `--tool <tools>` | Filter durch Kommas getrennt: `grok,claude,codex,qwen,cursor,antigravity` | alle |
| `--top <n>` | Die N wichtigsten Projekte oder Themen anzeigen | |
| `--sort <metric>` | Nach `count` oder `duration` sortieren | `count` |
| `--mermaid` | Als Mermaid-Gantt-Diagramm ausgeben | |
| `--graph` | Einen interaktiven Graphen im Browser öffnen | |
| `--json` / `--output <format>` | Maschinenlesbare Ausgabe | `text` |

**Beispiele:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Letzte 7 Tage
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Engineering-Retrospektive mit Metriken und Trends.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Argumente:**

| Argument | Beschreibung | Standard |
|:---------|:-----------|:--------|
| `window` | Zeitfenster `<n>h`, `<n>d` oder `<n>w` (zum Beispiel `24h`, `7d`, `2w`). Monate werden nicht akzeptiert; verwende `30d`. | Letzte 7 Tage |

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |
| `--compare` | Aktuelles Fenster mit dem vorherigen Fenster gleicher Länge vergleichen |

**Angezeigt werden:**
- Tweetfähige Zusammenfassung (Metriken in einer Zeile)
- Zusammenfassungstabelle (Commits, geänderte Dateien, hinzugefügte/entfernte Zeilen, Mitwirkende)
- Trends gegenüber der letzten Retrospektive (wenn ein vorheriger Snapshot vorhanden ist)
- Ranking der Mitwirkenden
- Verteilung der Commit-Zeitpunkte (stündliches Histogramm)
- Arbeitssitzungen
- Aufschlüsselung der Commit-Typen (feat, fix, chore usw.)
- Hotspots (am häufigsten geänderte Dateien)

In einem Partial Clone (`git clone --filter=blob:none`) fehlen die Zeilenzahlen (`null` in JSON), weil Git dafür alte Dateiinhalte herunterladen müsste.

**Beispiele:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## Globales Home, Sitzungen und lokale Profile {#global-home-sessions-and-local-profiles}

### home migrate

OMA-eigene globale Definitionen und Laufzeitmetadaten in das vereinheitlichte Home kopieren:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` wählt das globale Speicherstammverzeichnis, standardmäßig `~/.oma`. Definitionen
verwenden dessen `.agents/`; Zeitpläne verwenden `schedule/`; der Index der Vault-Schlüsselnamen
verwendet `state/`. Profilspeicher verwendet `u/`, sofern `OMA_STATE_HOME` nicht ausdrücklich
ein anderes Profilstammverzeichnis wählt.

Die Migration bewahrt den ursprünglichen Inhalt, überspringt identische Kopien, führt Vault-Schlüsselnamen
zusammen und meldet Konflikte am Ziel oder Daten, die noch in Verwendung sind. Verifizierte OMA-eigene
Skill-Verzeichnisse können unter `$OMA_HOME/backup/legacy-global-skills/` archiviert werden,
bevor ihre alten Discovery-Pfade zu verwalteten Links auf die migrierten Kopien werden.
Benutzer-Skills und fremde Links bleiben an Ort und Stelle. Vendor-Authentifizierung,
Geheimnisse im OS-Schlüsselbund und externe Memory-Daten werden nicht verschoben. Globale
install-/update-Läufe führen diese Migration automatisch aus. Die Registrierung von OS-Jobs ist davon getrennt:
Führe nach der Migration `oma schedule sync` aus, wenn Zeitpläne existieren.

### state list

Die OMA-Workflow-Sitzungen des aktuellen Projekts auflisten. Eine ausdrücklich globale Suche
listet Sitzungen über Projekte hinweg im ausgewählten lokalen Profil auf:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` ist schreibgeschützt. Es kann nicht mit Sitzungsaktivierung oder
Wartung kombiniert werden. Normale Sitzungslese- und -schreibvorgänge behalten ihren Projektbereich bei.
Veraltete Sitzungen anderer Repositories müssen zuerst in den Home-Speicher migriert werden, bevor
sie in der aggregierten Liste erscheinen.

### profile

Lokale Speicherprofile unter `~/.oma/u/<slot>/` verwalten. Slots sind
nichtnegative Dezimalzahlen und unabhängig von Modell-Presets und
Provider-Anmeldekonten.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` gibt Shell-Aktivierungscode aus; durch Auswerten wird `OMA_PROFILE` in der
aktuellen Shell gesetzt. Der Aufruf allein verändert weder die übergeordnete Shell noch
bereits laufende Anwendungen und speichert keinen separaten CLI-Standard. CLI-Befehle
und Vendor-Hooks, die aus der aktivierten Shell gestartet werden, übernehmen dasselbe Profil.
Standard ist Profil `0`; der Speicher folgt `OMA_HOME` (Standard `~/.oma`). Ein explizites `OMA_STATE_HOME` überschreibt nur den Profilspeicher.
`profile run <slot> -- <command> [args...]` wählt das Profil nur für diesen
Befehl und seine Kindprozesse aus. Der Trenner hält Optionen wie `--help`
und `--json` beim Kindbefehl.

---

## Agentenverwaltung {#agent-management}

### agent spawn

Einen Subagentenprozess starten.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Argumente:**

| Argument | Erforderlich | Beschreibung |
|:---------|:---------|:-----------|
| `agent-id` | Ja | Agententyp. Einer von: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Ja | Aufgabenbeschreibung. Kann Inline-Text oder ein Dateipfad sein. |
| `session-id` | Ja | Sitzungskennung, zum Beispiel `20260324-143000` oder die `sid` eines Workflow-Laufs |

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--vendor <vendor>` | CLI-Vendor-Überschreibung: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Arbeitsverzeichnis für den Agenten. Ohne Angabe oder mit `.` der erste vorhandene übliche Ordner der Rolle, zum Beispiel `apps/web`, sonst das aktuelle Verzeichnis. |
| `--resumed-from <run-id>` | Verknüpft einen Wiederholungslauf mit der Run-ID seines Vorgängers. |
| `--task-id <id>` | Task-ID aus dem Sitzungsplan. Standardmäßig die Agent-ID. |
| `--isolation <mode>` | Isolationsmodus pro Start. Derzeit wird `worktree` unterstützt: Erstellt ein neues Git-Worktree unter `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` auf dem Branch `oma/{sessionId}/{agentId}` und führt den Agenten dort aus. Das Worktree bleibt nach dem Beenden erhalten, mit den nicht committeten Änderungen des Agenten; die Befehle zum Prüfen, Committen, Zusammenführen oder Verwerfen werden ausgegeben (kein automatisches Zusammenführen). |
| `--read-only` | Für Reviewer: Der Agent ändert keine Datei, und seine letzte Nachricht wird als Bericht in `.agents/results/` gespeichert. `claude`, `codex`, `grok` und `qwen` starten mit den Optionen von [`agent review`](#agent-review); dort steht auch, was ein solcher Agent darf und welche Version er braucht. `pi` startet ohne seine Bearbeitungs- und Shell-Tools. Jeder andere Vendor braucht ein `read_only_flag` in seiner Konfiguration und wird ohne dieses Flag abgelehnt. |
| `--fallback-vendors <vendors>` | Aktiviert eine geordnete, durch Kommas getrennte Kette von bis zu drei konfigurierten CLI-Vendors. Die Fortsetzung erfordert einen erkannten Quoten-/Rate-Limit-/vorübergehenden Fehler und einen neuen sicheren Handoff-Checkpoint. |
| `--no-recheck` | Überspringt das Ausführen fehlender oder veralteter Prüfungen beim Abschluss des Laufs. Ohne diese Option führt der übergeordnete Prozess sie mit Ihren Rechten außerhalb der Agenten-Sandbox aus. |

**Reihenfolge der Vendor-Auflösung:** `--vendor`-Flag > `agents:`-Überschreibung in `oma-config.yaml` > Agentenstandards des aktiven `model_preset`.

**Prompt-Auflösung:** Ist das Prompt-Argument der Pfad zu einer vorhandenen Datei, wird deren Inhalt als Prompt verwendet. Andernfalls wird das Argument als Inline-Text verwendet. Ausführungsrichtlinie, Ergebnisvertrag und das, was nur dieser Vendor braucht, werden automatisch angehängt.

**Exit-Codes:**

| Code | Bedeutung |
|:-----|:--------|
| `0` | Der Laufdatensatz wurde als `completed` abgeschlossen. |
| `3` | Der Vendor-Prozess wurde mit 0 beendet, aber der Lauf endete nicht als verifizierter `completed`-Lauf (zum Beispiel `partial`, `blocked` oder `failed`), und ein `blocker.raised`-Event mit dem Code `spawn.incomplete-result` wird aufgezeichnet. Wird auch zurückgegeben, wenn ein Nachfolger aus `--fallback-vendors` nicht starten kann. Behandle den Start nicht als abgeschlossen. Die Gründe und der Pfad der Ergebnisdatei werden ausgegeben. |
| `130` | Unterbrochen (Ctrl+C oder SIGTERM). |
| other | Der Vendor-Prozess selbst ist fehlgeschlagen; sein Exit-Code wird weitergereicht. |

Siehe [Agentenergebnisse und Fortsetzen](../guide/agent-results-and-resume.md) für den Laufdatensatz und die Ergebnisdeklaration (Claim), die über `completed` entscheiden.

**Beispiele:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Vendor-Failover:** Fallback-Kandidaten müssen einen Vendor-Eintrag in der
installierten CLI-Konfiguration besitzen. Jeder Versuch verwendet die Modellkonfiguration
seines Ziel-Vendors und durchläuft die bestehenden Sitzungsquotenprüfungen. Der
Multi-Provider-Proxy `pi` ist in dieser ersten Fallback-Funktion ausgeschlossen.
Es werden keine zusätzlichen Provider-Anmeldedaten oder kostenpflichtigen API-Routen erstellt.

Wenn Failover aktiviert ist, erhält die Aufgabe Anweisungen, einen
laufbezogenen sicheren Handoff-Eintrag unter `.agents/results/` vorzubereiten. Ein Nachfolger liest
diesen Eintrag und prüft den Workspace, bevor er die verbleibende Arbeit fortsetzt.
Eine erschöpfte Quote ohne nutzbaren Checkpoint endet mit einem Needs-Review-Eintrag.
Abbruch, gewöhnliche Aufgabenfehler und abgeschlossene Läufe starten keinen
weiteren Versuch. `--read-only` hebt die Checkpoint-Anforderung nicht auf.

Sitzungsereignisse zeichnen den Übergangsgrund sowie Quell- und Ziel-Vendor auf; jeder
Versuch hat eine eigene Laufidentität und der Nachfolger wird mit seinem Vorgänger verknüpft.
Dies gilt für von `oma agent spawn` gestartete Subprozesse; eine bestehende
interaktive Unterhaltung in einer Vendor-App wird nicht automatisch umgeschaltet.
Wenn `--fallback-vendors` weggelassen wird, bleibt die übliche Ausführung mit einem Vendor erhalten.

### agent status

Den Status eines oder mehrerer Subagenten prüfen.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Argumente:**

| Argument | Erforderlich | Beschreibung |
|:---------|:---------|:-----------|
| `session-id` | Ja | Die zu prüfende Sitzungs-ID |
| `agent-ids` | Nein | Durch Leerzeichen getrennte Liste von Agenten-IDs. Wenn weggelassen, gibt es keine Ausgabe. |

**Optionen:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `--project-root <path>` | Projekt, dessen Laufdatensätze, Memories und PID-Dateien geprüft werden | Aktuelles Verzeichnis |

**Statuswerte:**
- `running`, `completed`, `partial`, `blocked`, `failed`: der Status des neuesten Laufdatensatzes dieses Agenten in der Sitzung. `running` erscheint auch, während OMA am Ende von `finish` und `spawn` fehlende oder veraltete Prüfungen eines Claims ausführt. Ein `running`-Laufdatensatz, dessen Runner-Prozess nicht mehr existiert, wird als `failed` gemeldet. Der kurze und der lange Name einer Rolle (`backend`, `backend-engineer`) finden dieselben Läufe.
- `stale`: Der Lauf ist als `completed` aufgezeichnet, aber seine Evidenz lässt sich nicht mehr validieren.
- `legacy-<status>`, `unverified`, `legacy-completed`: aus einer älteren `result-<agent>.md`-Datei oder einer temporären Statusdatei gelesen, wenn kein Laufdatensatz existiert.
- `running` / `crashed` aus einer PID-Datei: Der Prozess läuft noch bzw. existiert nicht mehr.
- `not-found`: Es wurde weder ein Laufdatensatz noch eine Ergebnis-, Status- oder PID-Datei gefunden.

**Ausgabeformat:** Eine Zeile pro Agent: `{agent-id}:{status}`

**Beispiele:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

Ein Code-Review mit einer externen KI-CLI (codex, claude, qwen oder grok) ausführen.

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--vendor <vendor>` | Zu verwendender CLI-Vendor: `codex`, `claude`, `qwen` oder `grok`. Standard ist `codex`, wenn der aufgelöste Konfigurations-Vendor nicht unterstützt wird. |
| `-p, --prompt <prompt>` | Benutzerdefinierter Review-Prompt. Wenn weggelassen, wird ein Standard-Code-Review-Prompt verwendet. |
| `-w, --workspace <path>` | Zu prüfender Pfad. Standard ist das aktuelle Arbeitsverzeichnis. |
| `--no-uncommitted` | Nur committete Änderungen prüfen: die Commits, die der Standardbranch nicht hat, oder den letzten Commit, wenn es keine gibt. |

**Funktionsweise:**
- Läuft in einer neuen Sitzung oder in der mit `--session-id` angegebenen.
- Für `codex`: verwendet den nativen Unterbefehl `codex review`.
- Für `claude`, `qwen` und `grok`: erstellt eine promptbasierte Review-Anfrage und ruft die CLI mit dem Review-Prompt auf.
- Standardmäßig werden nicht committete Änderungen im Arbeitsverzeichnis geprüft, auch Dateien, die Git noch nicht kennt.
- Mit `--no-uncommitted` werden die Commits geprüft, die seit dem Abzweigen vom Standardbranch (`origin/HEAD`, sonst `main` oder `master`) dazugekommen sind. Ohne solche Commits, etwa auf dem Standardbranch nach einem Push, wird der letzte Commit geprüft. Nicht committete Änderungen bleiben außen vor.

**Was ein Reviewer darf:**

Ein Review ändert keine Datei. Jede CLI startet im engsten Modus, in dem sie noch das ganze Repository liest und `git diff`, `git show`, `git log` und `git status` ohne Rückfrage ausführt. Das `auto_approve_flag` des Vendors wird nie verwendet. Eine ältere Version als die in der Tabelle wird mit einem Fehler abgelehnt.

| Vendor | Ab Version | Was das Schreiben verhindert |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | Die Read-only-Sandbox, unabhängig von den Codex-Einstellungen. Apps und Plugins sind ausgeschaltet. |
| `claude` | 2.1.323 | Es gibt keine Tools zum Bearbeiten. Befehle laufen in der Sandbox von Claude Code, in der das Repository schreibgeschützt und das Netzwerk gesperrt ist. |
| `qwen` | 0.21.5 | Der Plan-Modus ohne Tools zum Bearbeiten, in dem nur lesende Befehle laufen. |
| `grok` | 1.0.114 | Die Read-only-Sandbox. Es gibt keine Tools zum Bearbeiten. Gemeint ist die Version in npm, die das Grok des Installers als `public` ausgibt. |

- Dem Reviewer stehen nur die lesenden MCP-Tools von `oma-code` zur Verfügung. Bei `gortex` oder `serena` sucht er mit `rg`, `grep` und `find`.
- Unter Linux braucht die Sandbox von `claude` `bubblewrap` und `socat`, die von `grok` braucht `bubblewrap`. Ohne `bubblewrap` startet Grok nicht. Claude Code meldet, dass die Sandbox aus ist, und führt dann nur lesende Befehle aus und solche, die die eigenen Einstellungen des Nutzers erlauben.
- Unter Windows haben `claude` und `grok` keine solche Sandbox: Ein Befehl, den die eigenen Einstellungen des Nutzers erlauben, kann weiterhin Dateien ändern. OMA weist beim Start des Reviews darauf hin.
- Zwei Lücken bleiben. Claude Code führt einen Befehl außerhalb der Sandbox aus, wenn die Einstellungen des Nutzers ihn in `sandbox.excludedCommands` nennen und eine Regel ihn erlaubt. Unter Linux kann ein Befehl von Grok weiterhin die Zugriffsrechte einer Datei ändern.
- Grok beendet ein Review beim ersten Befehl, der eine Rückfrage braucht, zum Beispiel bei einem, der mit `>` in eine Datei schreibt. OMA meldet dann, dass das Review nicht vollständig ist, und endet mit Exit-Code 1.

**Beispiele:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set {#goal-set}

Einen Zielvertrag an einen aktiven persistenten Workflow (oma-mode, ultrawork, work) anhängen. Der Vertrag wird mechanisch durch den Stop-Hook des persistenten Modus durchgesetzt — der Abschluss ist keine Ermessensentscheidung des Modells mehr.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Übergib mindestens eine der Optionen `--gate`, `--budget-minutes`, `--end` oder `--description`; andernfalls schlägt der Befehl mit `Nothing to set` fehl. Siehe [Persistenter Workflow](../getting-started/glossary.md#persistent-workflow) und [Stop-Gate](../getting-started/glossary.md#stop-gate) im Glossar.

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--gate <keyword>` | Deterministisches Stop-Gate: `typecheck`, `test` oder `lint`. Wird auf das gleichnamige package.json-Skript abgebildet und ohne Shell als argv-Array ausgeführt. Solange es gesetzt ist, lässt der Stop-Hook den Workflow **nur enden, wenn dieses Skript erfolgreich ist**; bei einem Fehler blockiert er mit dem Ende der Ausgabe, damit der Agent weiß, was zu beheben ist. Freie Befehle werden abgelehnt — der Gate-Wert liegt in einer von Agenten beschreibbaren State-Datei, und das Ausführen beliebiger Zeichenketten daraus würde die Berechtigungsschicht umgehen. |
| `--budget-minutes <n>` | Zeitbudget ab Aktivierung des Workflows. Nach Ablauf deaktiviert der Stop-Hook den Workflow und erlaubt einen ehrlichen partiellen Stopp (Maschinenurteil, als `gate.failed` mit `gate: "budget"` im Sitzungsereignisverlauf aufgezeichnet). |
| `--end <status>`, `--reason <text>` | Beendet einen unvollständigen Lauf als `partial` oder `failed` und nennt, was ihn beendet hat. Der nächste Stopp beendet den Workflow ohne Gate-Lauf, auch in Orca, und vermerkt ihn mit dem Grund als fehlgeschlagen. Ein fertiger Lauf wird stattdessen mit `--gate` belegt. |
| `--description <text>` | Menschlich lesbare Beschreibung des Ziels. Nur informativ. |
| `--workflow <name>` | Ziel-Workflow, wenn mehrere persistente Workflows aktiv sind. |
| `--session-id <id>` | Der Lauf, für den es gilt: seine Sitzungs-ID oder das Suffix der Vendor-Sitzungs-ID der State-Datei. Nötig mit `--end` und wenn mehrere persistente Workflows aktiv sind. |

**Hinweise zum Verhalten:**
- Gate bestanden → Workflow wird deaktiviert, `gate.passed` wird ausgegeben, der Stopp ist erlaubt.
- Jeder Gate-Lauf hat ein Budget von 25 Sekunden (`OMA_GATE_TIMEOUT_MS` kann es nur verringern). Gate-Fehler und Timeout zählen beide zum Verstärkungslimit (5), sodass ein dauerhaft rotes Gate Stopps nicht für immer blockieren kann. Bevorzuge `--gate test` nur, wenn das `test`-Skript deutlich innerhalb dieses Budgets fertig wird.
- Solange die Sitzung auf ihre Subagenten oder Hintergrundbefehle wartet, und [in Orca](../core-concepts/parallel-execution.md#inside-orca) immer, ist der Stopp erlaubt und das Gate läuft nicht. `--budget-minutes` zählt trotzdem.
- Bevor ein bestandenes Gate oder `--end` den Workflow beendet, fragt der Stop-Hook einmal nach den erforderlichen Entscheidungen, die der Lauf nicht aufgezeichnet hat. [`state verify`](#state) zeigt dieselbe Liste.
- Ohne Zielvertrag verhält sich der persistente Modus genau wie zuvor (nur Verstärkungs-Prompts) — der Vertrag ist vollständig optional.

**Beispiele:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle {#goal-cycle}

Sagt, ob ein Review noch einmal stattfinden darf. Eine Änderung hat zwei Review-Runden, und eine Korrektur braucht die zweite. Die Antwort kommt aus den Run-Belegen dieses Reviews: Niemand muss mitzählen, und die Frage ändert nichts. `/work`, `/ultrawork` und `/review` fragen, bevor sie einen Befund beheben lassen.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--session-id <id>` | Sitzung, in der das Review läuft; bei `/ultrawork` und `/review` ist das `{sessionId}-reviews`. Erforderlich. |
| `--task-id <id>` | Task-ID des Reviews. Erforderlich. |
| `--max <n>` | Review-Runden, die die Änderung haben darf. Standard: `2`. |

**Hinweise zum Verhalten:**
- Jeder abgeschlossene Lauf des Reviews ist eine Runde. Ein abgebrochener Lauf ist keine, aber nach 3 Versuchen (oder `max_attempts` des Plans) ist ebenfalls keine Runde mehr übrig.
- Eine neue Sitzung, die den Plan fortsetzt (`lineage_id`), zählt nicht wieder von vorn.

**Exit-Codes:** `0`, wenn eine weitere Runde beginnen darf; `3`, wenn keine Runde mehr übrig ist; `1`, wenn es keine Antwort gibt, zum Beispiel weil der Plan diese Aufgabe nicht enthält.

**Beispiel:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees {#run-worktrees}

Gibt jeder Aufgabe eines Plans einen eigenen Ordner und einen eigenen Branch, damit Agenten gleichzeitig arbeiten können, ohne die Dateien der anderen anzufassen. Einen Ordner bekommt jede Aufgabe, die jetzt beginnen kann. Führe den Befehl nach jedem `oma run merge` erneut aus.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--session-id <id>` | Sitzung des Plans `.agents/results/plan-{sessionId}.json`. Erforderlich. |
| `--task-id <ids...>` | Nur diese Aufgaben, auch wenn ihre Arbeit schon zusammengeführt ist und eine Korrektur braucht. |

**Hinweise zum Verhalten:**
- Der Ordner liegt neben dem Repository, `{repository}-{sessionId}-{taskId}`, auf dem Branch `oma/{sessionId}/{taskId}`, und beginnt beim letzten Commit deines Branches. Nicht committete Änderungen fehlen darin; der Befehl nennt sie.
- Er enthält den Plan und alles, was Git in `docs/plans/` und `.agents/results/api-contracts/` ignoriert, aber keine installierten Pakete und keine `.env`-Datei.
- Die Rollen `qa`, `design`, `judge` und `explore` ändern keine Dateien und bekommen keinen Ordner. Eine fehlgeschlagene Aufgabe behält ihren Ordner für den nächsten Versuch.

### run merge {#run-merge}

Committet, was die fertigen Aufgaben in ihren Ordnern hinterlassen haben, führt sie in der Reihenfolge ihrer Abhängigkeiten in deinen aktuellen Branch zusammen und lässt die Prüfungen des Plans über das Ergebnis laufen.

```text
oma run merge --session-id <id> [--yes]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--session-id <id>` | Sitzung des Plans. Erforderlich. |
| `-y, --yes` | Schreibt die Commits ohne Rückfrage. Ein Agent darf die Option nur setzen, wenn du zugestimmt hast. Ohne sie zeigt der Befehl, was er tun würde, und fragt; ohne Terminal ändert er nichts und endet mit `1`. |

**Hinweise zum Verhalten:**
- Auch Worktrees, die `oma agent spawn --isolation worktree`, Claude Code oder Orca angelegt haben, werden zusammengeführt: Der Lauf einer Aufgabe sagt, wo sie gearbeitet hat.
- Der Titel der Aufgabe wird zur Commit-Nachricht. Die Commits tragen deine Git-Identität, durchlaufen die Git-Hooks des Projekts und `scm.merge_invariants` und bekommen nur dann eine Co-Autor-Zeile, wenn `scm.co_author` sie verlangt. Gepusht wird nichts.
- Der Befehl hält vor dem ersten Commit an und nennt die Dateien, wenn eigene Änderungen nicht committet sind, wenn eine neue Datei auf beiden Seiten existiert oder wenn eine Aufgabe ein mutmaßliches Geheimnis oder eine Datei außerhalb ihres `scope` hinterlassen hat.
- Ein Konflikt bleibt in deinem Ordner offen. Löse und committe ihn und führe den Befehl erneut aus; er macht mit den übrigen Aufgaben weiter. Oder nimm den Merge mit `git merge --abort` zurück.
- Berichte, Pläne und Verträge, die die Agenten geschrieben haben, werden ins Projekt kopiert. Ein Ordner von `oma run worktrees` wird nach dem Zusammenführen entfernt, außer wenn eine ignorierte Datei nur dort existiert.

**Exit-Codes:** `0`, wenn alle fertige Arbeit zusammengeführt ist und jede Prüfung besteht; `1`, wenn etwas offen ist, zum Beispiel eine unfertige Aufgabe, ein Konflikt oder eine fehlgeschlagene Prüfung.

**Beispiel:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Geplante Agenten {#scheduled-agents}

### Lebenszyklus eines Zeitplans {#schedule-lifecycle}

Ein geplanter Job durchläuft die folgenden Befehle. Jeden Lauf löst der OS-Scheduler aus, nicht ein laufender `oma`-Prozess.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Phase | Ausgelöst durch | Was passiert | Aufgezeichnet in |
|:------|:-------------|:-------------|:------------|
| Vorschau | `schedule create ... --dry-run` | Löst den Cron-Ausdruck auf und gibt einen etwaigen Rundungshinweis zu `--every` aus | nur stdout |
| Registrierung | `schedule create` | Schreibt bei Bedarf die `--env`-Datei, registriert den OS-Job und schreibt dann den Manifest-Eintrag | OS-Scheduler; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Auslösung | OS-Scheduler | Führt `oma schedule run <id>` aus; ein wiederkehrender Job, der sein `--expires-after`-Alter überschritten hat, wird stattdessen entfernt | — |
| Lauf | `schedule run` | Führt `oma agent spawn` für den Job mit einem Timeout von 1 Stunde aus | `~/.oma/schedule/runs/<id>/` |
| Aufzeichnung | `schedule run` | Aktualisiert `lastFiredAt`; entfernt einen `--once`-Job erst nach einem Lauf, der mit 0 endet | Manifest |
| Prüfen und reparieren | `schedule list`, `schedule sync` | Vergleicht das Manifest mit dem OS-Scheduler und repariert Drift | — |
| Entfernen | `schedule delete <id>` | Entfernt den Job aus dem Manifest und dem OS-Scheduler | — |

`~/.oma` ist das Standard-`OMA_HOME`. Für Symptome wie einen Job, der nie ausgelöst wird, siehe [Fehlerbehebung](../guide/troubleshooting.md).

### schedule create

Einen geplanten Agentenjob registrieren. Genau eines von `--cron` oder `--every` ist erforderlich.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Argumente:**

| Argument | Erforderlich | Beschreibung |
|:---------|:---------|:-----------|
| `agent-id` | Ja | Agenten-ID, die zum Auslösezeitpunkt an `oma agent spawn` übergeben wird, zum Beispiel `backend`, `frontend`, `qa` oder ein Agentendatei-Alias wie `qa-reviewer`. Sie wird erst bei der Auslösung validiert. |
| `prompt` | Ja | Aufgabenbeschreibung, die zum Auslösezeitpunkt an den Agenten übergeben wird |

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--cron "<expr>"` | Cron-Ausdruck mit 5 Feldern (z. B. `"0 9 * * *"`). Exklusiv mit `--every`. |
| `--every "<phrase>"` | Intervall in natürlicher Sprache: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Ein Wert, der kein sauberer Cron-Schritt ist (zum Beispiel `7m`), wird gerundet, und der Job wird **nicht** registriert, solange du nicht `--accept-rounded` angibst. Exklusiv mit `--cron`. |
| `--vendor <vendor>` | CLI-Vendor-Überschreibung, die an `oma agent spawn` übergeben wird: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Standardmäßig automatische Erkennung. |
| `-w, --workspace <path>` | Arbeitsverzeichnis des Agenten. Standard ist das Verzeichnis zum Zeitpunkt der Registrierung. |
| `--once` | Einmalmodus: wird einmal ausgelöst und entfernt sich nach einem erfolgreichen Lauf selbst. |
| `--expires-after <duration>` | Einen wiederkehrenden Job bei seiner ersten Auslösung nach diesem Alter entfernen. Gib ganze Tage mit der Einheit `d` an, zum Beispiel `30d`; `0` bedeutet nie. Eine bloße Zahl wie `30` sowie Werte wie `12h` oder `2w` werden abgelehnt. |
| `--env <KEY1,KEY2>` | Benannte Umgebungsvariablen zur Laufzeitinjektion nach `~/.oma/schedule/env/<id>` (0600) kopieren. Nur die angegebenen Schlüssel werden erfasst, nie die gesamte Umgebung. |
| `--dry-run` | Den aufgelösten Cron-Ausdruck und einen etwaigen Rundungshinweis ausgeben, ohne einen OS-Job, Manifest-Eintrag oder eine Env-Datei anzulegen. |
| `--accept-rounded` | Ein von `--every` gerundetes Intervall nach Prüfung der Vorschau registrieren. |

**Funktionsweise:**
1. Parst und validiert den Cron-Ausdruck (oder konvertiert den `--every`-Ausdruck in Cron). Mit `--dry-run` endet der Befehl hier.
2. Schreibt mit `--env` die aufgelisteten Variablen nach `~/.oma/schedule/env/<id>`.
3. Registriert den Job beim OS-Scheduler: launchd unter macOS; unter Linux ein systemd-`--user`-Timer oder die Benutzer-Crontab, wenn systemd nicht verfügbar ist; Task Scheduler (`schtasks`) unter Windows; Crontab auf anderen POSIX-Systemen. Der OS-Job ruft im konfigurierten Intervall `oma schedule run <id>` auf.
4. Schreibt den Job nach `~/.oma/schedule/schedules.json` (globales Manifest, Berechtigungen 0600).

**Beispiele:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

Die Vorschau für `--every 7m` gibt Folgendes aus:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Siehe den Leitfaden [Geplante Agenten](../guide/scheduled-agents.md) für einen vollständigen Ablauf.

### schedule list

Alle geplanten Jobs über alle Projekte hinweg nach Projekt gruppiert mit OS-Driftstatus auflisten.

```text
oma schedule list [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Driftstatus:**

| Status | Bedeutung | Reparatur |
|:------|:--------|:-------|
| `synced` | Manifest-Eintrag und OS-Job stimmen überein | — |
| `stale` | Die OS-Registrierung ruft einen Befehl auf, den die aktuelle CLI nicht mehr akzeptiert | `oma schedule sync` (`oma update` erledigt das ebenfalls) |
| `missing-in-os` | Zu einem Manifest-Eintrag gibt es keinen OS-Job | `oma schedule sync` |
| `orphan-in-os` | Das OS enthält einen Job, der nicht im Manifest steht | `oma schedule sync --prune` |

**Beispiele:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Einen geplanten Job sowohl aus dem Manifest als auch aus dem OS-Scheduler entfernen.

```text
oma schedule delete <id>
```

**Argumente:**

| Argument | Erforderlich | Beschreibung |
|:---------|:---------|:-----------|
| `id` | Ja | Job-ID aus `schedule list` (Format: `sch_` gefolgt von 12 Zeichen aus `a-z` und `2-7`) |

**Beispiel:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Einen geplanten Job anhand seiner ID ausführen. Dies ist der vom OS-Scheduler zum Auslösezeitpunkt aufgerufene Einstiegspunkt. Normalerweise wird der Befehl nicht manuell aufgerufen, kann aber zum Debuggen eines Jobs dienen.

```text
oma schedule run <id>
```

**Funktionsweise:**
1. Sucht `<id>` im Manifest (beendet sich mit einem Fehler, wenn sie nicht gefunden wird).
2. Entfernt einen wiederkehrenden Job, dessen `--expires-after`-Alter überschritten ist, statt ihn auszuführen.
3. Lädt erfasste Umgebungsvariablen aus `~/.oma/schedule/env/<id>` und injiziert sie.
4. Ruft `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` mit einem Timeout von 1 Stunde auf. `--vendor` wird nur übergeben, wenn der Job einen Vendor hat.
5. Schreibt das Ergebnis nach `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Aktualisiert `lastFiredAt` im Manifest. Ein `--once`-Job wird erst nach einem Lauf entfernt, der mit 0 endet; ein fehlgeschlagener Einmaljob wird zum nächsten passenden Zeitpunkt erneut ausgelöst.
7. Schlägt bei abgelaufener Authentifizierung laut fehl: beendet sich mit einem Fehler und gibt `re-auth required: <vendor>` nach stderr aus. Andere Fehler beenden sich ebenfalls mit einem Fehlercode. Der Befehl meldet nie stillschweigend Erfolg.

**Beispiel:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Das Manifest erneut mit dem OS-Scheduler synchronisieren. Repariert Drift nach Systemmigrationen oder Zurücksetzen des OS-Schedulers.

```text
oma schedule sync [--prune]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--prune` | Entfernt zusätzlich OS-Jobs, die nicht im Manifest stehen (orphan-in-os). Ohne `--prune` werden verwaiste Jobs gemeldet, aber nicht entfernt. |

**Beispiele:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Speicherverwaltung {#memory-management}

### memory init

Das Schema des Coordination-Memory-Stores initialisieren.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |
| `--force` | Leere oder vorhandene Schemadateien überschreiben |

**Funktionsweise:** Erstellt die Verzeichnisstruktur `.agents/state/memories/` mit initialen Schemadateien, die Agenten und Workflows zum Lesen und Schreiben des Koordinationsstatus verwenden.

**Beispiele:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Integrationen und Hilfsprogramme {#integration-utilities}

### auth status

Den Authentifizierungsstatus aller unterstützten CLIs prüfen.

```text
oma auth status [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Geprüft werden:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi und OpenCode CLI. `--json` gibt einen booleschen Wert pro Schlüssel aus, zum Beispiel `{ "github": true, "claude": true, "codex": false, ... }`.

**Beispiele:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Listet anhand der Manifeste die Backend-, Frontend- und Mobile-Teile eines Projekts auf. Der Befehl liest nur: die Dateien, die Git verfolgt oder nicht ignoriert, ohne Abhängigkeits- und Build-Ordner. `/stack-set` beginnt damit.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Ohne `dir` liest er das Projektverzeichnis. Jeder Teil hat `path`, `language`, `framework`, `skill` (dessen `stack/` ihn beschreibt), `from` (die Dateien, aus denen die Antwort stammt) und `details` (Versionen und Bibliotheken). Ein Ordner ohne eindeutige Antwort steht mit Begründung unter `unsure`, zum Beispiel wenn `package.json` und `pyproject.toml` nebeneinander liegen.

**Beispiel:**
```bash
oma stack detect --json
```

### verify

Subagent-Ausgabe anhand erwarteter Kriterien verifizieren.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Argumente von `verify agent`:**

| Argument | Erforderlich | Beschreibung |
|:---------|:---------|:-----------|
| `agent-type` | Ja | Eine Rolle: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` oder der vollständige Agentenname (`db-engineer`) |

**Optionen:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Zu verifizierender Workspace-Pfad | Aktuelles Verzeichnis |
| `--session-id <id>` | Sitzungsplan und Berichte auswählen | |
| `--task-id <id>` | Scope und Bericht einer einzelnen Aufgabe auswählen; erfordert eine Sitzungs- oder Lauf-ID | |
| `--run-id <id>` | Den Bericht genau eines Laufs auswählen; Sitzung/Aufgabe werden aus dessen lokalem Ausführungsbeleg abgeleitet | |
| `--json` | Ausgabe als JSON | |
| `--output <format>` | Ausgabeformat (`text` oder `json`) | |

**Funktionsweise:** Führt die konfigurierten Prüfungen für den angegebenen Agententyp aus, darunter Tests, statische Inspektionen und Scope-Konformität. Code-Prüfungen im Workspace untersuchen den Workspace auch dann, wenn eine Aufgabe oder ein Lauf ausgewählt ist.

Wenn mehrere Sitzungspläne oder Ausführungsbelege passen, schlägt die Verifikation fehl und verlangt eine explizite Identität, statt eine Datei anhand ihres Namens auszuwählen. Ein neuer Lauf ohne Bericht kann den Bericht eines früheren Laufs nicht wiederverwenden. `--run-id` prüft Agent und Workspace des Ausführungsbelegs, bevor dessen Sitzung/Aufgabe verwendet wird. Ohne lokalen Ausführungsbeleg müssen alle drei IDs angegeben werden. Veraltete TDD-Berichte ohne Scope werden nur zusammen mit dem veralteten Plan `.agents/plan.json` akzeptiert.

`verify judge` ist das Judge-Gate von `/oma-mode`. Es liest nur Artefakte und endet mit `0`, wenn `.agents/results/result-judge-{sessionId}-iter{N}.md` über den Inhalts-Hash an einen abgeschlossenen `judge`- (oder `qa-reviewer`-)Run-Beleg in der Sitzung `{sessionId}-judge` gebunden ist, dessen Workspace-Fingerabdruck noch übereinstimmt, oder wenn die Sitzungsdatei `judge-inline-fallback at iteration {N}` verzeichnet. Es prüft die neueste Iteration, sofern `--iteration` keine angibt, und endet andernfalls mit `1` samt Grund und Behebungshinweis — ebenso bei jeder Iteration nach der fünften, dem Limit von `/oma-mode` — und hängt ein `gate.failed`-Ereignis an die aktive Sitzung an, außer `--no-emit` ist gesetzt. Jede `warning:`-Zeile blockiert nicht: Eine meldet einen Inline-Judge, eine andere einen Judge, der Anbieter und Modell mit dem Implementierer teilt.

`verify reviews` ist das Review-Gate von `/ultrawork`. Es liest `.agents/results/reviews-{sessionId}.json`, die Aufzeichnung der fälligen Reviews, und die Laufbelege. Es endet nur dann mit `0`, wenn jedes fällige Review (`plan`, `verify`, `refine`, `flow`, `release`) einen abgeschlossenen `qa-reviewer`-Lauf mit dieser Task-ID in der Sitzung `{sessionId}-reviews` hat. `verify` ist immer fällig, jedes Review braucht seinen Eintrag mit Begründung, und der neueste Lauf eines Reviews zählt. Ein Beleg nennt keinen Agenten, daher wird ein Agent, der mehrere Läufe selbst beginnt und beendet, nicht erkannt. Bei einem Fehlschlag wird ein `gate.failed`-Ereignis an die aktive Sitzung angehängt, außer mit `--no-emit`.

Der registrierte Pfad ist `verify agent`; die alte Schreibweise auf oberster Ebene `oma verify <agent-type>` wird mit `Unexpected argument` abgelehnt.

**Gemeinsame Prüfungen (alle Agententypen):**
- **Scope Check**: Liest die Aufgabenscopes aus `.agents/results/plan-{sessionId}.json` im Projektstamm, auch wenn `--workspace` ein Unterordner oder ein eigener Worktree ist. Schlägt fehl bei einer Datei aus `git diff` oder einer neuen, nicht verfolgten Datei außerhalb des Agentenscopes. Dateien einer anderen Aufgabe des Plans, neue Dateien von vor dem Plan und OMAs eigene Dateien zählen nicht.
- **TDD Evidence**: Verlangt, dass der ausgewählte Bericht jeder betroffenen Aufgabe deren exakte Task-ID sowie eigene, nicht leere `red:`- und `green:`-Einträge enthält. Berichte aus einer anderen Sitzung oder einem Wiederholungslauf können den ausgewählten Bericht nicht ersetzen.
- **Hardcoded Secrets**: Durchsucht `.py`, `.ts`, `.tsx`, `.js`, `.dart` nach Mustern wie `password = "..."`, `api_key = "..."` (Test-/Beispieldateien ausgenommen). Gelesen werden nur Dateien, die Git verfolgt oder nicht ignoriert.
- **Test Smells**: Parst die Testdateien, die der Working Tree gegenüber `HEAD` ändert (plus unversionierte), und schlägt bei Tests fehl, die unabhängig vom Code bestehen. Es wird nichts ausgeführt. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) wird mit `oxc-parser` geparst: fehlende Assertion (`JS001`), fokussierter Test (`JS002`), übersprungener Test (`JS003`), doppelter Titel (`JS004`), doppelter Hook (`JS005`), nicht abgewartetes Promise (`JS006`), tautologische Assertion (`JS007`). Python (`test_*.py`, `*_test.py`) wird mit dem `ast` der Standardbibliothek über `uv run --no-project python` geparst, mit Rückfall auf `python3`: fehlende Assertion (`TS001`), Assertions nur unter `if`/`for`/`while`/`except` (`TS002`), verschluckte Ausnahme (`TS003`), bedingungsloses Überspringen oder nicht striktes `xfail` (`TS004`), Tautologie (`TS005`). Ein Test, der nur auf einen Absturz prüft, nennt das im Titel oder in einem Kommentar (`smoke`, `does not throw`); jeder andere bewusste Fall erhält `test-smell: ignore[CODE] <reason>` in einem Kommentar auf der gemeldeten Zeile oder der Zeile darüber. Wird übersprungen, wenn keine Testdatei geändert wurde; warnt, wenn eine geänderte Testdatei nicht geparst werden konnte. `--json` listet jeden Fund in `details` auf.
- **TODO/FIXME Comments**: Zählt Kommentare mit `TODO`, `FIXME`, `HACK`, `XXX` (warnt bei Treffern).

**Agentenspezifische Prüfungen:**

| Agententyp | Zusätzliche Prüfungen |
|:-----------|:-----------------|
| `backend` | Syntaxprüfung, Suche nach möglicher SQL-Injection (bei Python mit der ruff-Regel `S608` über `uvx`, sonst mit Textmustern) und Tests, jeweils aus den `verify`-Befehlen in `.agents/skills/oma-backend/stack/stack.yaml` (geschrieben von `/stack-set`). Werden übersprungen, wenn diese Datei fehlt |
| `frontend` | Syntaxprüfung und Tests aus den `verify`-Befehlen in `.agents/skills/oma-frontend/stack/stack.yaml` (oder `.agents/skills/angular-developer/stack/stack.yaml`, wenn dieser Skill installiert ist); ohne diese Datei TypeScript-Kompilierung (`tsc --noEmit`) und Frontend-Tests (`vitest`). Immer: Erkennung von Inline-Stilen (`style={{`, nur Warnung), Verwendung des Typs `any` (Fehler bei > 3) |
| `mobile` | Syntaxprüfung und Tests aus den `verify`-Befehlen in `.agents/skills/oma-mobile/stack/stack.yaml`; ohne diese Datei Flutter-/Dart-Analyse (`flutter analyze` oder `dart analyze`) und Flutter-Tests (`flutter test`) |
| `engineer` | Die Checks von `backend`, `frontend` und `mobile` für jede Domäne, die die Änderung berührt: die Domänen, deren Skills der geplante Task nennt (`oma-backend`, `oma-frontend`, `oma-mobile`), oder ohne Plan oder ohne solche Nennung die Teile aus `oma stack detect`, in denen geänderte Dateien liegen. Jeder Check nennt seine Domäne, eine Domäne ohne geänderte Datei entfällt |
| `qa` | Schlägt fehl, wenn für die Session kein QA-Bericht (`.agents/results/result-qa-*.md`) existiert oder er kein Verdikt nennt (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Führt je nach erkanntem Projekttyp Python- oder Frontend-Tests aus |
| `pm` | Validiert, dass `.agents/results/plan-{sessionId}.json` existiert und gültiges JSON enthält |
| `refactor` | Warnt, wenn eine bereits vorhandene Testdatei geändert oder entfernt wurde |
| `db` | Schlägt fehl, wenn eine neue Migration von Alembic, Prisma Migrate, SQLx oder sea-orm-migration weder einen Rückweg noch einen Kommentar `irreversible: <reason>` hat |
| `docs` | Schlägt bei kaputten Verweisen in den von diesem Task geänderten Dokumenten fehl, so wie `oma docs verify` sie findet |
| `tf-infra` | `terraform fmt -check` für die geänderten Dateien und `terraform validate` für deren Module; wird übersprungen, wenn terraform oder `terraform init` fehlt |
| `architecture` | Warnt vor geänderten Dateien außerhalb von `docs/decisions/` und `.agents/results/` |
| andere Rollen | Nur die gemeinsamen Checks |

`stack.yaml` wird aus dem Workspace gelesen, sonst aus dem Projektstamm. Die Befehle darin laufen in dem Ordner, der dieses `.agents/` enthält, oder darunter in `verify.cwd`, etwa in einem Teil eines Monorepos.

Die Checks für `engineer`, `refactor`, `db`, `docs`, `tf-infra` und `architecture` betrachten, was diese Rolle seit dem Schreiben des Plans geändert hat, Commits eingeschlossen, ohne Plan das, was nicht committet ist. Dateien im Scope eines anderen Tasks bleiben diesem Task überlassen.

**Ausgabeformat:**
Jede Prüfung meldet `PASS`, `FAIL`, `WARN` oder `SKIP` mit einer Detailnachricht. Das Gesamtergebnis ist nur bei null fehlgeschlagenen Prüfungen `ok: true`.

**Beispiele:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Ein Vendor-Hook-Event über den zentralen Hook-Einstiegspunkt von oma auslösen. Dies ist die kanonische ABI, die von jedem generierten `oma-hook.sh`-Wrapper aller Vendors aufgerufen wird. Der Befehl kann auch direkt verwendet werden, um Handlerketten isoliert zu debuggen oder zu testen.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Optionen:**

| Flag | Erforderlich | Beschreibung |
|:-----|:---------|:-----------|
| `--vendor <v>` | Ja | Vendor-Identität. Einer von: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` oder `qwen`. |
| `--event <e>` | Ja | Nativer Hook-Eventname, wie er in den Vendor-Einstellungen registriert ist (z. B. `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Nein | Optionaler Toolname oder Matcher, der aus der Hook-Registrierung weitergereicht wird (z. B. `Bash`) |
| `--raw` | Nein | Gibt das Ergebnis der Handler als JSON aus. Die In-Process-Bridges verwenden es; `--vendor` akzeptiert dann auch `pi`, `opencode` und `kilo` |

**Stdin-/Stdout-Vertrag:**
- **stdin**: Vendor-nativer JSON-Payload (dasselbe Objekt, das der Vendor an Hook-Prozesse übergibt).
- **stdout**: Vendor-Dialekt-JSON (oder Klartext für kiro-Prompts), wenn ein Handler auslöst; leer, wenn kein Handler eine Ausgabe erzeugt.
- **Exit-Code**: immer `0` (Fail-Open — Fehler werden nach stderr geschrieben, der Agent wird nie blockiert).

**Laufzeit-Datenfluss:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Handlerketten isoliert debuggen:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Leere stdout-Ausgabe bedeutet, dass die Kette für dieses Event einen No-op erzeugt hat. Ein Eventname, den die Routentabelle des Vendors nicht registriert (zum Beispiel `BeforeTool` für `antigravity`), führt eine leere Kette aus und gibt nichts aus. Ein JSON-Objekt auf stdout ist der Vendor-Dialekt, den die Agentensitzung erhalten würde.

**Hinweise zum Geltungsbereich:**
- `statusLine`-/Hud-Einträge werden nicht über `oma hook run` geleitet (die Anzeige im Hot Path bleibt auf einem direkten `bun`-Pfad).
- Registrieren sowohl eine Projekt- als auch eine globale Installation ein Event, tut die globale in `oma hook run` nichts; die Projekt-Hooks übernehmen es.

Siehe `apps/cli/commands/hook/command.ts` für die Router-Implementierung und `apps/cli/commands/hook/probe/` für die Vendor-Kompatibilitätsmatrix.

**Beispiele:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` führt einen einzelnen installierten Hook-Handler über den Memory-Adapter der CLI aus.

---

### hook probe

Die Hook-Kompatibilität pro Vendor prüfen und eine Abdeckungsmatrix ausgeben.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Optionen:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `--vendor <list>` | Durch Kommas getrennte Vendors, die geprüft werden sollen | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Ausgabeformat: `text`, `md` oder `json` | `text` |
| `--hooks-dir <dir>` | Überschreibt das Verzeichnis `.agents/hooks/core` | Automatisch erkannt |

**Geprüft wird:** Für jeden Vendor wird geprüft, ob die zentralen Hook-Skripte (`keyword-detector`, `persistent-mode` usw.) vorhanden sind und ob das Varianten-JSON Events korrekt Handlerketten zuordnet. Exit-Code `1`, wenn ein Vendor den Status `failed` meldet.

**Beispiele:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

API-Schlüssel und andere Geheimnisse im OS-Schlüsselbund verwalten (macOS Keychain, Linux Secret Service oder Windows Credential Manager), unterstützt durch `@napi-rs/keyring`. Werte erscheinen nie in Shell-History oder Umgebungsdateien; nur die Schlüsselnamen werden in `~/.oma/state/vault-index.json` erfasst, damit `oma vault list` sie ohne Offenlegung der Geheimnisse auflisten kann.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Unterbefehle:**

| Unterbefehl | Beschreibung |
|:------------|:-----------|
| `store <name>` | Fragt nach einem Geheimniswert (verdeckte Eingabe) und schreibt ihn unter `name` in den OS-Schlüsselbund. `--value <value>` akzeptiert den Wert inline für nicht-interaktive Nutzung (in der Shell-History sichtbar; die Eingabeaufforderung ist vorzuziehen). |
| `get <name>` | Gibt den gespeicherten Wert ohne Zusatztext nach stdout aus, damit er in Shells verwendet werden kann: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Beendet sich mit Code `2`, wenn der Schlüssel nicht existiert. |
| `list` | Listet gespeicherte Schlüsselnamen mit ihren `createdAt`-Zeitstempeln auf. Werte werden nie angezeigt. |
| `delete <name>` | Entfernt das Geheimnis aus Schlüsselbund und Index. Die alte Schreibweise `vault rm` wird abgelehnt. |

**Regeln für Schlüsselnamen:** 1–64 Zeichen aus `[A-Za-z0-9._-]`. Beispiele: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Native Abhängigkeit:** Das native Modul `@napi-rs/keyring` wird verzögert geladen. Wenn das Laden fehlschlägt (z. B. unter headless Linux ohne `libsecret` oder `gnome-keyring`), gibt der Befehl einen ausdrücklichen Fehler mit Installationshinweis aus, statt stillschweigend zurückzufallen.

**Beispiele:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

Verwaiste Subagentenprozesse und temporäre Dateien bereinigen.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--dry-run` | Anzeigen, was bereinigt würde, ohne Änderungen vorzunehmen |
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Bereinigt werden:**
- Verwaiste `subagent-*.pid`-Dateien im temporären Verzeichnis des Betriebssystems (`os.tmpdir()`: meist `/tmp` unter Linux, `$TMPDIR` unter macOS, `%TEMP%` unter Windows).
- Verwaiste `subagent-*.log`-Dateien im selben Verzeichnis.

**Beispiele:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Richtet `oma-code` ein, das Programm, das deinen Agenten Fragen zum Code beantwortet, und prüft damit ein Dart-Paket.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Unterbefehle:**

| Befehl | Beschreibung |
|:--------|:-----------|
| `code install` | Das `oma-code` dieser OMA-Version nach `$OMA_HOME/tools/oma-code/` (Standard `~/.oma/tools/oma-code/`) laden und mit seiner SHA-256 prüfen. `oma install` und `oma update` tun dasselbe. |
| `code check` | Ein Dart-Paket mit dem Dart-SDK des Projekts analysieren, zum Beispiel in einem Git-Hook. `--project` ist standardmäßig `apps/mobile`; `--timeout` (Standard `60s`) gilt für jede Frage; `--staged` lehnt Eingaben ab, die vom Git-Index abweichen. |

Was `oma-code` beantworten kann und für welche Sprachen: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Ordnet die Code-Dateien, die sich oft ändern und komplex sind: die ersten Kandidaten für ein Refactoring.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Argumente:**

| Argument | Beschreibung | Standard |
|:---------|:-----------|:--------|
| `path` | Ordner, dessen Dateien eingestuft werden | Aktuelles Verzeichnis |

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--limit <n>` | Anzahl der ausgegebenen Dateien (Standard: `30`) |
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Angezeigt werden:** für jede Datei `changes` (Commits des letzten Jahres), `complexity` (die zyklomatische Komplexität aller Funktionen zusammen) und `score` (beides multipliziert), der höchste Wert zuerst. Gemessen werden die 300 Code-Dateien, die sich am häufigsten geändert haben.

Voraussetzung ist [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` oder `pip install lizard`.

**Beispiel:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize

Die Projektstruktur als Abhängigkeitsgraph visualisieren.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--focus <node-or-path>` | Nur die Referenzen auswählen, die der Knoten oder Pfad (transitiv) benötigt |
| `--affected <paths...>` | Definitionen, Workflows und Prüfungen finden, die von Änderungen an diesen Pfaden betroffen sind |
| `--json` | Ausgabe als JSON |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Funktionsweise:** Analysiert die Projektstruktur und erzeugt einen Abhängigkeitsgraphen, der Beziehungen zwischen Skills, Agenten, Workflows und gemeinsam genutzten Ressourcen zeigt.

**Beispiele:**
```bash
oma visualize
oma visualize --json
```

### search

Mechanische Suchprimitive für Abruf, Metadaten, RSS, Medien, Code und Vertrauensbewertung. Die meisten Unterbefehle geben JSON nach stdout aus (mit `--pretty` formatiert); `rss google` gibt eine URL aus.

```text
oma search <subcommand> ...
```

**Unterbefehle:**

| Unterbefehl | Zweck |
|:-----------|:--------|
| `fetch <url>` | URL über eine automatisch eskalierende Strategiepipeline abrufen (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Über den passenden Plattform-API-Handler abrufen (die erste Strategie, die `fetch` versucht) |
| `api search <query>` | Schlüsselwortsuche an alle unterstützenden Plattformen verteilen (`--platforms <list>`) |
| `meta <url>` | OGP-/JSON-LD-/Schema.org-Metadaten extrahieren |
| `rss fetch <url>` | RSS-/Atom-Feed entdecken und parsen |
| `rss google <query>` | Google-News-RSS-URL für eine Abfrage erzeugen (`--locale`, Standard `en-US`) |
| `web <query>` | Mit dem ausgewählten Web-Provider suchen (`--provider`, `--limit`, `--timeout`) |
| `providers` | Registrierte Provider ohne Netzwerkanfrage auflisten |
| `media <url>` | Medienmetadaten über `yt-dlp` extrahieren (1858 Websites) |
| `archive <url>` | Über AMP / archive.today / Wayback-Fallback abrufen |
| `trust <domain>` | Vertrauensstufe oder Score einer Domain auflösen |
| `code <query>` | Code über `gh` (GitHub) oder `glab` (GitLab) durchsuchen |
| `doctor` | Abhängigkeiten prüfen (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Gemeinsame Optionen für URL-/Abfrage-Unterbefehle:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Zeitüberschreitung pro Strategie, zum Beispiel `15s` (von `trust` und `code` nicht akzeptiert) | `15s` (`30s` für `media`) |
| `--locale <value>` | `Accept-Language`-Header | `en-US,en;q=0.9` |
| `--pretty` | JSON-Ausgabe formatiert ausgeben | `false` |

**Zusätzliche Optionen für `fetch`:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--only <strategies>` | Durch Kommas getrennte auszuführende Strategien (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Durch Kommas getrennte zu überspringende Strategien |
| `--include-archive` | Archivstrategie als letzten Fallback anhängen |

**Zusätzliche Optionen für `media`:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--subs` | Untertitel schreiben |
| `--sub-lang <list>` | Durch Kommas getrennte Untertitelsprachen (Standard: `en`) |
| `--format <spec>` | yt-dlp-Formatspezifikation |

**Zusätzliche Optionen für `code`:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Host | `github` |
| `--language <lang>` | Sprachfilter | |
| `--repo <owner/repo>` | Auf ein Repository beschränken | |
| `--limit <n>` | Maximale Ergebnisse | `20` |

**Exit-Codes:** `0` ok, `1` Fehler, `2` blockiert, `3` nicht gefunden, `4` ungültige Eingabe, `5` Authentifizierung erforderlich, `6` Zeitüberschreitung.

**Beispiele:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

Die Registry stellt außerdem folgende explizite Discovery-Hilfen bereit:

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` gibt auch ohne `--json` JSON aus (außer `rss google`, das eine URL ausgibt). `--pretty` ändert nur die Darstellung, nicht das Ergebnisschema. `search web` akzeptiert `--provider`, `--limit`, `--timeout`, `--json` und `--pretty`. Wenn eine Strategie blockiert ist oder eine Abhängigkeit fehlt, verwende die Exit-Code-Tabelle oben und führe `oma search doctor` erneut aus, bevor du die Strategie änderst.

### image

KI-Bildgenerierung mit dem Vendor, bei dem du angemeldet bist, oder mit mehreren zum Vergleich.

```text
oma image <subcommand> ...
```

**Unterbefehle:**

| Unterbefehl | Zweck |
|:-----------|:--------|
| `generate <prompt...>` | Bilder über `codex` (dein ChatGPT-Plan), `antigravity` (`agy`-CLI, kostenlos mit Gemini-Code-Assist-Anmeldung) oder `pollinations` (API-Schlüssel, bezahlt aus dem Pollen-Guthaben) erzeugen |
| `edit <picture> <change...>` | Eine Sache in einem Bild mit `codex` oder `antigravity` ändern; das Original bleibt, wie es ist |
| `doctor` | Pro Vendor zeigen, ob er bereit ist, was er kann und was ein Bild kostet |
| `vendor list` | Registrierte Vendors und unterstützte Modelle auflisten |

**Optionen von `image generate`:**

| Flag | Beschreibung | Standard |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (erster bereiter Vendor) \| `codex` \| `antigravity` \| `pollinations` \| `all` (Vergleich) | `image.default_vendor`, sonst `auto` |
| `--size <size>` | Beliebiges `WxH` mit durch 16 teilbaren Kanten, 16–3840 und Seitenverhältnis 1:3–3:1; `auto` ist ebenfalls zulässig. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Anzahl der Bilder (1..5) | `1` |
| `--output-dir <path>` | Ausgabeverzeichnis | `.agents/results/images/{timestamp}-{shortid}/` (Suffix `-compare` bei `--vendor all`) |
| `--allow-external-output` | Ausgabepfade außerhalb von `$PWD` erlauben | `false` |
| `--model <name>` | Modell des Vendors `pollinations`; `codex` und `antigravity` wählen ihr Modell selbst. | `flux` |
| `--timeout <duration>` | Zeitüberschreitung pro Bild | `180s` |
| `-r, --reference <path>` | Referenzbild(er); wiederholbar oder durch Kommas getrennt. `codex` nimmt bis zu 5, `antigravity` bis zu 3, `pollinations` keine. Jeweils ≤5 MB PNG/JPEG/GIF/WebP (Magic-Byte-Validierung). | |
| `-y, --yes` | Kostenbestätigung überspringen | `false` |
| `--no-prompt-in-manifest` | SHA256 des Prompts statt des Klartexts speichern | `false` |
| `--dry-run` | Plan und Kostenschätzung ausgeben, aber nichts ausführen | `false` |
| `--output <format>` | CLI-Ausgabeformat: `text` \| `json` | `text` |

Jeder Lauf schreibt ein `manifest.json` neben die erzeugten Bilder. Es zeichnet Vendor, Modell, Prompt (oder Hash), Größe, Qualität und Kosten auf. Keines wird ersetzt: In einem Ordner, der schon eines hat, schreibt er `manifest-2.json`, `manifest-3.json` und so weiter und gibt den Pfad aus.

**Optionen von `image edit`:** `--vendor auto|codex|antigravity` (`auto` nimmt `codex`, dann `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` und `--output`, wie bei `generate`. Das Ergebnis wird als `<name>-edit.<ext>` gespeichert, ohne eine Datei zu ersetzen; `pollinations` und `--vendor all` werden mit Exit-Code 4 abgelehnt. Der Vendor zeichnet das ganze Bild neu und bestimmt Größe und Format; siehe [Ein Bild bearbeiten](../guide/image-generation.md#editing-a-picture).

**Beispiele:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Eine Sache in einem Bild ändern; cup.png bleibt, out/cup-edit.png ist neu
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Kurzvideos, Erklärvideos und Demo-Videos planen, authoren und rendern. `generate` erstellt Brief, Skript, Render-Spezifikation und Laufmanifest; für einen echten MP4-Renderlauf sind eine Composition und ein funktionierender Compositor erforderlich.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` akzeptiert `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` und `--capture-stop duration:<seconds>|selector:<css>`. Eine Demo verwendet eine Aufnahme, die du mit `--capture` bereitstellst; `--source file` ist der Standard, und `--source web --url <url>` ergänzt die URL nur als Kontext (die CLI öffnet keinen Browser und zeichnet auch keinen auf). `--polish` leitet die Aufnahme durch die `Demo`-Composition, in der personenbezogene Daten maskiert werden; ohne diese Option ist das ausgegebene MP4 die rohe, unmaskierte Aufnahme. `--visual stock` wählt den Provider Pexels, wenn dessen Schlüssel gesetzt ist, und ein Slide-Visual setzt voraus, dass `visual.ref` im Skript auf ein vorhandenes Deck-Verzeichnis zeigt. `--output-dir` wählt den Laufstamm, `--allow-external-output` erlaubt einen Pfad außerhalb von `$PWD`, `--max-usd` setzt eine Kostengrenze, `-y, --yes` überspringt die Kostenbestätigung, `--seed` stabilisiert Planungseingaben, `--timeout` begrenzt jeden Aufruf eines Visual- oder Musik-Providers, `--script` injiziert ein vom Agenten verfasstes `script.json` und `--no-brief-in-manifest` speichert statt des Brieftexts dessen Hash. `--dry-run` stoppt nach der Planung. `--output text|json` steuert das CLI-Laufobjekt. `--force` erzeugt jedes Bild neu; ohne das Flag bleiben Bilder eines früheren Laufs erhalten, wenn sich an der Anfrage nichts geändert hat.

`doctor` prüft die zwischengespeicherte HyperFrames/MPT-Toolchain und akzeptiert `--install`, `--upgrade`, `--install-mpt` und `--install-strudel`. `provider list` meldet Providerverfügbarkeit und Schlüsselstatus. `compose` erzeugt oder aktualisiert die Lauf-Composition und meldet den Authoring-Vertrag; `render` führt Lint-Prüfungen aus, rendert und prüft die Ausgabe. Fehlender Compositor, fehlende Composition oder fehlende Toolchain-Abhängigkeiten sind Fehler. Der nur für Tests gedachte Pfad `OMA_VIDEO_MOCK=1` ist der einzige Platzhaltermodus; ein normaler Lauf ersetzt niemals die Ausgabe durch eine Text- oder winzige MP4-Datei.

Eine erfolgreiche JSON-Ausgabe enthält `runDir`, `manifestPath`, `scriptPath` und `renderSpecPath`; das Manifest verzeichnet ausgewählte Provider, Eingaben und erzeugte Artefakte. Nach `compose` authorst du die erzeugte Composition gemäß ihrer `AUTHORING.md` und führst danach `render` erneut aus. Wenn ein Provider-Schlüssel fehlt, führe `oma video doctor` aus; stoppt ein Demo-Lauf mit Aufnahmeanweisungen, stelle die Aufnahme mit `--capture` bereit; bei fehlgeschlagenem Render behebe zuerst die Composition-Diagnose.

### voice

Text in eine WAV-Datei oder eine Audiodatei in ein Transkript umwandeln, mit der lokalen Voicebox-App oder einem VoiceStudio-Backend (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` akzeptiert `--profile`, `--output-file`, `--language`, `--engine`, `--force` und `--no-manifest`. Ohne `--profile` gilt `voice.asset_profile`; `--language` und `--engine` wirken nur mit Voicebox, und abgespielt wird nichts. `transcribe` akzeptiert `--output-file`, `--language`, `--model` und `--force`. Ohne `--output-file` landet das Ergebnis in einem neuen Ordner unter `.agents/results/voice/`. Beide schreiben eine `manifest.json` und lassen eine vorhandene Datei stehen, solange `--force` fehlt. Voicebox bricht ab, wenn ein Modell fehlt; VoiceStudio kann die Gewichte einer Sprach-Engine bei der ersten Verwendung herunterladen.

### star

oh-my-agent auf GitHub mit einem Stern versehen.

```text
oma star
```

Keine Optionen. Erfordert eine installierte und authentifizierte `gh`-CLI. Markiert das Repository `first-fluke/oh-my-agent` mit einem Stern.

**Beispiel:**
```bash
oma star
```

### describe

CLI-Befehle zur Laufzeitintrospektion als JSON beschreiben.

```text
oma describe [command-path]
```

**Argumente:**

| Argument | Erforderlich | Beschreibung |
|:---------|:---------|:-----------|
| `command-path` | Nein | Der zu beschreibende Befehl. Wenn weggelassen, wird das Root-Programm beschrieben. |

**Funktionsweise:** Gibt ein JSON-Objekt mit Name, Beschreibung, Argumenten, Optionen und Unterbefehlen des Befehls aus. Wird von KI-Agenten verwendet, um verfügbare CLI-Funktionen zu verstehen. Pfade verwenden Leerzeichen, zum Beispiel `skill eval`; Doppelpunktformen und andere entfernte Schreibweisen liefern `Unknown command`. `--json` wird akzeptiert und ändert nichts, weil die Antwort immer JSON ist.

**Beispiele:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Recherche- und Artefaktbefehle {#research-and-artifact-commands}

Diese Familien sind nützlich, wenn die Ausgabe ein Rechercheartefakt, eine Präsentation oder ein Bericht ist. Die Abschnitte sind hier bewusst kurz; die verknüpften Leitfäden erklären Ablauf und Wiederherstellungsoptionen.

### intel suggest

Produktarbeit aus Markt- und Repository-Signalen vorschlagen:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` liefert die vollständige Konfiguration. Für einmalige Läufe wählen `--topic`, `--target`, `--repos`, `--since` und `--last-commits` die Eingaben aus. `--output-dir` steuert lokale Berichte und `--fixture` liefert eine lokale JSON-Fixture für deterministische Reviews. `--create-issue` legt die akzeptierten Kandidaten in GitHub an und erfordert ein konfiguriertes Ziel sowie eine Bestätigung; kombiniere es mit `--base-repo <owner/name>`, um das Repository auszuwählen, und verwende `--yes` nur in einem bereits freigegebenen Automatisierungskontext. `--dry-run` und `--json` sind sichere Prüfpfade.

### market

Die Market-Familie delegiert an die aufgelöste Upstream-Engine `last30days`. Beginne mit Gate und Resolver:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` beendet sich mit Exit 2 und einer Neuformulierung für Keyword-Trap- oder zu breite Themen; `--force` umgeht dieses Gate nur, wenn der Benutzer ausdrücklich fortfahren möchte. `market resolve` akzeptiert `--refresh` und `--offline`, `market update` installiert die von OMA geprüfte last30days-Version oder bringt eine installierte auf diesen Stand. Der Befehl fragt vorher; ohne Terminal oder mit `--json` installiert er nur mit `--yes`. `market run` reicht seine übrigen Argumente an die aufgelöste Python-Engine weiter und ergänzt bei einem angegebenen Thema `--save-dir` aus `market.save_dir`. Lies vor der Auswahl von Upstream-Flags [Marktrecherche](../guide/market-research.md); die `--help`-Ausgabe gehört zur verwalteten Engine und ändert sich mit dem Release.

### docs

Mit der Docs-Familie Dokumentationsdrift prüfen. Die Befehle sind berichtsorientiert; `sync` listet Kandidaten für den Host-Agenten auf und bearbeitet Dateien nicht selbst.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` prüft lokale Referenzen und erzeugt `docs/generated/doc-refs.json` neu; `--urls-sync` wartet auf den optionalen `lychee`-URL-Durchlauf. `sync` verwendet standardmäßig zunächst gestagte Änderungen und dann `HEAD~1..HEAD` und gibt Kandidaten im Format `{doc, changedFiles, matchedRefs}` aus. `i18n` meldet strukturellen Drift zwischen Originaldokumenten und Übersetzungen, `lint` Stilprobleme in übersetzten Dokumenten (`cjk-em-dash`, `wrong-language`, `broken-bold`). Beide lesen `web/docs` und die Docusaurus-Ordner unter `web/i18n`; andere Orte nennt [`docs.i18n` in `oma-config.yaml`](../guide/configuration-reference.md). Eine Prüfung, die kein Dokument findet, endet mit einem Fehler. Kein Unterbefehl bearbeitet Dokumente automatisch.

### slide

`oma slide` arbeitet mit einem Arbeitsverzeichnis aus 1920×1080-HTML-Slidefragmenten. Ein minimaler Arbeitsablauf ist:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

Das Qualitätsgate meldet Befunde zu Überlauf, Überlappung und Schriftgröße. Verwende `--slide <file>` für eine einzelne Slide-Prüfung und `--report-file <path>` zusammen mit JSON-Ausgabe. Exportiere erst nach der Validierung:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

Der PPTX-Export ist experimentell: Der Text liegt in Textfeldern über einem Bild jeder Folie, und mit `--pictures-only` bleibt der gesamte Text in den Bildern. `slide import pptx <file>`, `slide asset fetch-video <url>` und `slide style list|preview|get <slug>` decken Eingabeartefakte und Stilsuche ab. Für Authoring-Entscheidungen und die festen Stage-Beschränkungen siehe [oma-slide](../guide/content-and-research.md#slides-and-presentations).

### scholar

Papers und Werkmetadaten suchen und Sidecars vor der Weitergabe validieren:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` kann OpenAlex-Ergebnisse mit `--year-min` begrenzen und mit `--always-fallback` Semantic Scholar hinzunehmen. `get --section` akzeptiert `statements`, `evidence`, `relations`, `artifacts` oder `citation`. `lint --lenient` stuft verwaiste Querverweise zwischen Records zu Warnungen herab; `--fail-on-warning` lässt Warnungen in CI fehlschlagen. Die CLI sucht gleichzeitig in Knows und OpenAlex, nutzt Semantic Scholar, wenn OpenAlex nichts findet, und führt ein Paper mit gleichem Titel nur einmal auf; sie übermittelt keine Sidecars an Upstream. `cite` gibt für eine DOI oder `arXiv:<id>` eine BibTeX-, APA- oder IEEE-Referenz (`--style`) aus dem Datensatz ihrer DOI-Registrierungsstelle aus; ein Feld, das dort fehlt, bleibt weg.

### explain

`/explain` ist der Workflow zum Verfassen. Die CLI rendert den Entwurf, den der Workflow schreibt, und validiert das Ergebnis:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` wandelt einen Markdown-Entwurf (eine Datei oder stdin mit `-`) in eine eigenständige HTML-Seite unter `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` um; `--output-file` wählt einen anderen Pfad. Der Entwurf enthält nur Inhalt: ein Panel pro `## `-Überschrift und darin Komponentenblöcke (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). Der Renderer berechnet das Diagrammlayout, verteilt die Panels auf Zeilen und wendet das Theme an (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` legt die Textprüfung fest; bei `strict` schlägt das Rendern schon bei einer Warnung fehl. `components [name]` gibt die Syntax einer Komponente aus. `patch` ersetzt ein einzelnes Panel anhand des in die Seite eingebetteten Entwurfs. `render --template sheet|doc` wählt zwischen einem Panel-Raster und einer Spalte mit Inhaltsverzeichnis. `lint` prüft den Text eines Entwurfs, ohne ihn zu rendern.

Übergib entweder eine Datei oder `--input-dir`, nicht beides. Die Validierung prüft den Vertrag für eigenständiges HTML und meldet maschinenlesbare Fehler; sie bewertet nicht die inhaltliche Richtigkeit der Erklärung. Siehe [Code-Explainer](../guide/code-explainer.md).

## Status-, Modell- und Memory-Inspektion {#state-model-and-memory-inspection}

Die folgenden Familien stellen dauerhaften Workflowstatus sowie Diagnoseinformationen zu Modellen und Providern bereit. Für Aktionen zur Bereinigung ist `--dry-run` vorzuziehen; wenn ein anderes Programm das Ergebnis verarbeitet, verwende `--json`.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` nennt die Entscheidungen, die ein Lauf von `work`, `ultrawork` oder `oma-mode` hätte aufzeichnen müssen und nicht aufgezeichnet hat; welche fällig waren, zeigen seine Run-Belege. Mit `--checkpoint` und `--instance` prüft der Befehl eine einzelne Entscheidung eines beliebigen Workflows; die Checkpoints eines Workflows listest du mit `state decisions list <workflow>` auf. `state summary [session-id]` exportiert eine Sitzungszusammenfassung in den Koordinationsspeicher.

`state emit` zeichnet ein [L1](../getting-started/glossary.md#l1-and-l2-memory)-Event mit expliziter Kategorie und Sitzungsmetadaten auf. Eine Entscheidung, die ein Workflow verlangt, lehnt der Befehl ohne `instanceId` ab; dieses Feld sagt, worum es in der Entscheidung geht. `state migrate` verschiebt veraltete Sitzungen in das ausgewählte Profil. `state repair` repariert fehlerhafte Statusdateien. `state decisions list` sowie `state inject-log list|get` prüfen erforderliche Entscheidungen und Injection-Audit-Einträge. `state trajectory` verbindet die L1-Events einer Sitzung mit den Transkripten der Vendor-Sitzungen, in denen sie ausgeführt wurde. Das Ergebnis ist ein nach Turns gegliedertes Protokoll mit Prompts, Modellantworten, Tool-Aufrufen, Dauer und Token-Verbrauch; `--open` zeigt es im Web-Dashboard unter `/trajectory`. Transkripte werden aus dem Sitzungsspeicher des jeweiligen Vendors gelesen: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness und Cursor. `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` und `DSH_HOME` werden berücksichtigt. Kiro versieht nur Prompts mit Zeitstempeln, und Cursor zeichnet weder Zeitstempel noch Tool-Ergebnisse auf; ein Cursor-Transkript wird deshalb vollständig angezeigt statt auf die Sitzung zugeschnitten. Ein Vendor ohne lesbares Transkript erscheint nur mit seinen L1-Events. `state activate`, `state archive` und `state purge` sind explizite Aktionen; die alten booleschen Aktionsflags werden abgelehnt. Archiviere oder lösche erst nach einer Dry-Run-Prüfung, da diese Befehle den lokalen Status ändern.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` vergleicht die Registry mit den Live-Listen der Vendors und kann neue Kandidaten prüfen. `model probe` testet einen Slug anhand der Vendor-CLI. `model propose` gibt einen `oma-config`-Patch für `models:` aus; verwende `--write` nur, wenn du die Konfiguration ändern willst. Verfügbarkeit und Quote eines Vendors können Prüfungen scheitern lassen, auch wenn ein Registry-Eintrag gültig ist.

### Befehle für Agenten-Evidenz {#agent-evidence-commands}

Native Agentenläufe verwenden eine evidenzbasierte Abfolge:

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context`: lädt graphausgewählten Kontext für die Rolle.
- `agent begin`: startet einen Lauf, gibt eine erzeugte Lauf-ID sowie `claimPath` aus und warnt, wenn es in diesem Checkout keinen Plan für die Sitzung findet.
- `agent verify`: führt die festgelegten Prüfungen aus (`--required`), grenzt sie mit `--affected` ein oder führt den Befehl nach `--` aus. Auf stdout stehen nur die JSON-Belege; die Ausgabe der Prüfungen geht auf stderr.
- `agent finish`: speichert den Claim und führt vor der Entscheidung fehlende oder veraltete Prüfungen aus. Eine vor `begin` geschriebene Datei oder den `claimPath` eines anderen Laufs lehnt es ab und lässt den Lauf offen.
- `agent resume`: stuft mit `--dry-run` jede Aufgabe als `reused`, `ready` (mit `due`: `recheck` oder `agent`), `running` oder `blocked` ein. Mit `--no-agents` führt es fällige Rechecks aus und entscheidet ohne Agentenstart. `--rerun-failed` führt auch fehlgeschlagene Prüfungen erneut aus, obwohl sich keine Datei geändert hat. `--max-attempts <n>` (Standard `3`) begrenzt die vom Plan erlaubten Agenten-Wiederholungen.
- `agent restore <run-id> [files...]`: stellt gelieferte Dateien Byte für Byte aus der bei `finish` gespeicherten Kopie wieder her und behält eine Kopie des ersetzten Inhalts. `--dry-run` gibt ohne zu schreiben JSON auf stdout und das Diff auf stderr aus. Eine Datei, deren aktuellen Inhalt ein anderer angenommener Claim benötigt, bleibt unangetastet, sofern Sie sie nicht ausdrücklich nennen.

Übergeben Sie `--no-recheck` an `agent finish`, `agent resume` oder `agent spawn`, um automatische Prüfungen zu überspringen. Andernfalls laufen sie mit den Rechten des Aufrufers: bei `spawn` außerhalb der Agenten-Sandbox, wenn ein nativer Agent `finish` selbst aufruft darin. `agent verify`, `agent finish`, `agent restore` und `agent resume` akzeptieren `--project-root <path>`, um ein anderes Projekt anzusprechen.

Siehe [Agentenergebnisse und Fortsetzen](../guide/agent-results-and-resume.md) für Plan- und Claim-Struktur. Diese Befehle gehören zum OMA-Ausführungsvertrag; für gewöhnliche Nutzerarbeit können stattdessen `agent spawn` oder `agent review` verwendet werden.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` akzeptiert `all` (Standard), `sessions` oder `serena`. `--max-age <duration>` braucht eine Einheit, zum Beispiel `50d`; `0` deaktiviert das altersbasierte Bereinigen. Beim Bereinigen von Sitzungen entfernt `memory gc` auch Kopien gelieferter Dateien und Arbeitsbaum-Snapshots, die nur von Läufen entfernter Sitzungen referenziert werden (`prunedRunFiles` im JSON); die Laufdatensätze selbst bleiben erhalten.

`memory keys` konfiguriert Honcho-Verbindung oder Embedding-Anmeldedaten; `--dry-run` zeigt Ziele an, ohne Schlüssel zu lesen oder zu schreiben. `memory setup` bereitet einen AgentMemory-Endpunkt vor und kann ihn optional mit `--install` installieren oder mit `--start` starten. `memory daemon` und `memory service` verwalten lokale Prozesse oder die Integration als OS-Dienst. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` und `memory gc` sind Wartungsaktionen; prüfe deren JSON- oder Dry-Run-Ausgabe, bevor du sie anwendest. Ein Backup kopiert `~/.agentmemory` und, falls AgentMemory seinen Speicher in einem anderen Ordner ablegt, auch diesen Ordner als `data-dir/`.

Die [geräteübergreifende Übergabe](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) ist standardmäßig deaktiviert. Bewahren Sie die Gerätezugangsdaten außerhalb des Repositorys auf. `oma memory hub scope --namespace <id>` zeigt die vorgesehene Zuordnung zum aktuellen Checkout, zum genauen Branch und gegebenenfalls zu `OMA_HANDOFF_WORK`. Starten Sie auf dem Gateway-Host `oma memory hub serve` hinter einem privaten HTTPS-Zugang im Tailnet. Das Gateway lauscht nur auf der Loopback-Adresse. Führen Sie vor dem Öffnen der CLI eines anderen Anbieters `oma memory hub sync` aus, um bereinigte Zusammenfassungen auszutauschen und lokal als Hinweise zwischenzuspeichern.

## Skillverwaltung {#skill-management}

### Einen Skill-Befehl wählen {#choosing-a-skill-command}

Beginne mit den Offline-Befehlen. Mit **Live** markierte Befehle rufen Modelle über deine konfigurierten Vendor-CLIs auf, was Quote oder Geld kostet; die meisten geben eine Kostenvorschau aus und fragen nach Bestätigung, sofern du nicht `--yes` übergibst.

| Ziel | Befehl | Modellaufrufe | Schreibt | Voraussetzung |
|:-----|:--------|:------------|:-------|:-------------|
| Überschneidungen von Beschreibungen zwischen Skills prüfen | `oma skill audit` | Keine | Nichts | Installierte Skills |
| SKILL.md-Authoring linten | `oma skill lint [--skill <id>]` | Keine | Nichts | Installierte Skills |
| Aufgezeichnete Nutzwert-Urteile wiedergeben | `oma skill eval --skill <id>` (Mock, der Standard) | Keine | Nichts | Aufgaben-Fixtures in `.agents/eval/<id>/` mit aufgezeichneten `_rollouts/`; für eine Entscheidung mindestens 5 bewertbare Aufgaben |
| Skill-Nutzwert messen | `oma skill eval --skill <id> --live [--record]` | **Live**: ein Baseline- und ein Treatment-Arm pro Aufgabe (mit `--trials` wiederholt) plus Judge-Aufrufe | `_rollouts/` nur mit `--record` | Aufgaben-Fixtures |

Für Ergebnisse wie „no coverage“ oder „insufficient“ siehe [Fehlerbehebung](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Installierte Skills auf überlappende Beschreibungen, Black-Hole-Generalismus und nachlassende Routingqualität bei großen Bibliotheken prüfen.

```text
oma skill audit [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--json` | JSON-Ausgabe für CI/CD |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Geprüft wird:**
- **Paarweise Beschreibungsähnlichkeit**: TF-IDF-Kosinusähnlichkeit zwischen jedem installierten Skillpaar. Warnung ab ≥ 60 %, Fehler ab ≥ 75 %.
- **Black-Hole-Erkennung**: Markiert Skills, deren mittlere Ähnlichkeit zu allen anderen ein positiver Ausreißer ist (≥ Mittelwert + 1,5 × Standardabweichung). Das weist auf eine zu allgemeine Beschreibung hin, die das Routing übernehmen könnte.
- **Abnahme durch Bibliotheksgröße**: Warnt bei mehr als 60 installierten Skills (die Routinggenauigkeit nimmt logarithmisch mit wachsender Bibliothek ab).
- **Fokusprüfung**: Warnt, wenn ein Skill zu einem Bundle ausufert — mehr als 20 Referenzdokumente (`.md`-Dateien neben `SKILL.md`, vendorte Bäume ausgenommen) oder ein `SKILL.md`-Text mit mehr als 25.000 Zeichen. Fokussierte Skills schneiden besser ab (SkillsBench, arXiv:2602.12670); die Lösung ist Aufteilen, nicht Löschen.

**Exit-Codes:** `0`, wenn alle Befunde im Warnbereich liegen oder keine Befunde vorhanden sind; `1`, wenn mindestens ein Paar den Fehlerbereich erreicht.

**Beispiele:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Autorenfehler pro Skill erkennen: Qualitätsmängel innerhalb einer einzelnen `SKILL.md`, im Unterschied zu `skill audit`, das Beziehungen *zwischen* Skills prüft. Grundlage ist die Skill-Smell-Taxonomie aus arXiv:2607.01456 (über 99 % der SKILL.md-Dateien aus der Praxis enthalten mindestens einen solchen Smell).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--skill <id>` | Einen einzelnen Skill linten |
| `--json` | JSON-Ausgabe für CI/CD |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Smells:**

| Smell | Schweregrad | Bedeutung |
|:------|:---------|:--------|
| `missing-name` | fail | Frontmatter-`name` fehlt oder ist leer |
| `missing-description` | fail | Frontmatter-`description` fehlt oder ist leer — das Routing hängt davon ab |
| `weak-description` | warn | Beschreibung unter 40 Zeichen — zu dünn für Routing |
| `body-too-long` | warn | SKILL.md-Text mit mehr als 500 Zeilen — Details hinter Progressive Disclosure nach `resources/` verschieben |
| `template-placeholder` | warn | Verbliebener Text `{Placeholder}` außerhalb von Code-Spans |
| `broken-reference` | fail | Referenziert eine nicht vorhandene Datei unter `resources/`, `config/`, `scripts/` oder `assets/` |
| `verbose-description` | warn | Beschreibung mit mehr als 350 Zeichen — Routing-Auslöser und Ausschlüsse darin behalten, Betriebsdetails in Referenzen verschieben |
| `malformed-frontmatter` | fail | SKILL.md beginnt nicht mit einem gültigen YAML-Frontmatter-Mapping |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | Der mit `--skill` ausgewählte Skill ist kein Verzeichnis, hat keine SKILL.md oder kann nicht gelesen werden |

**Exit-Codes:** `0`, wenn keine Smells mit Schweregrad fail vorliegen; `1`, wenn mindestens ein solcher Smell vorliegt.

**Beispiele:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Den Nutzwert pro Skill messen: Verbessert das Laden eines Skills tatsächlich die Ergebnisse bei zurückgehaltenen Aufgaben? Dies ist das *Nutzwert*-Gegenstück zu `skill audit` (dort wird die Überschneidung von Beschreibungsgrenzen gemessen). `audit` fragt „Sind zwei Skills redundant?“, `eval` fragt „Hilft dieser Skill?“

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Optionen:**

| Flag | Beschreibung |
|:-----|:-----------|
| `--skill <id>` | Zu evaluierender Skill oder Workflow (einfacher Name ohne Pfadtrenner). Standard ist `_all`. |
| `--mock` | Aufgezeichnete Rollouts aus `_rollouts/` wiedergeben (Standard; deterministisch, kein LLM-Dispatch). Sicher für CI. |
| `--live` | Live-Agenten-Dispatch — startet pro Aufgabe über internen Dispatch zwei Arme (Baseline und Treatment). Gibt eine Kostenvorschau aus und fragt ohne `--yes` nach Bestätigung. |
| `--against <path>` | Führt zusätzlich eine andere `SKILL.md` oder einen Ordner mit einer solchen aus und vergleicht die Texte. Braucht `--live` und `--skill`. |
| `--record` | Aufgezeichnete Live-Rollouts (einschließlich Judge-Urteilen) für spätere `--mock`-Wiedergabe nach `_rollouts/` schreiben. Nur mit `--live` sinnvoll. |
| `--yes` | Kostenbestätigung überspringen. Nur mit `--live` sinnvoll. |
| `--task-dir <path>` | Verzeichnis der Aufgaben-Fixtures überschreiben (muss im Workspace-Root liegen). Standard: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Anzahl evaluierter Aufgaben begrenzen (in deterministischer Sortierreihenfolge). |
| `--trials <n>` | Jeden Arm n-mal in abwechselnder Reihenfolge wiederholen (1–10; nur mit `--live`). |
| `--neg-transfer` | Zusätzlich benachbarte Aufgaben aus derselben Domäne ziehen, um negativen Transfer zu erkennen (standardmäßig aus). |
| `--routing` | Aktivierung messen: welchen installierten Skill das Modell für jede Aufgabe laden würde (`--live` misst; Mock gibt die Aufzeichnung wieder). |
| `--require-coverage` | Mit Exit ungleich null abbrechen, wenn weniger als 5 Aufgaben gefunden werden (verhindert stilles Grün in CI). |
| `--json` | JSON-Ausgabe für CI/CD |
| `--output <format>` | Ausgabeformat (`text` oder `json`) |

**Funktionsweise:**

Für jede Aufgaben-Fixture in `.agents/eval/<skill>/`:
1. **Baseline-Arm** — Der Aufgaben-Prompt wird ohne geladenen Skill dispatcht.
2. **Treatment-Arm** — `SKILL.md` wird dem Prompt vorangestellt und anschließend dispatcht. Die Dateien des Skills liegen in einem Ordner, den der Prompt nennt.
3. Jeder Arm wird von seinem Checker bewertet (standardmäßig Judge; für deterministische Opt-ins `assert` oder `regex`; `command` für Aufgaben, die ein Projekt ändern).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Entscheidungen:**

| Entscheidung | Bedingung |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` bei mindestens 2 Durchläufen und einem 95-%-Intervall über null |
| `warn` | `utilityLift > 0%`, aber nicht genug für ein `pass` |
| `fail` | `utilityLift ≤ 0%` (Exit-Code 1) |
| `insufficient` | Weniger als 5 bewertbare Aufgaben (Exit-Code 1 nur mit `--require-coverage`) |

**Empfohlener Modus:** Verwende `--live` mit Judge-Checkern, um den tatsächlichen Nutzwert des Skills zu messen. Nutze `--mock`, um aufgezeichnete Judge-Urteile offline wiederzugeben oder deterministische `assert`-/`regex`-Vertragsprüfungen auszuführen.

**Modusauswahl:** Allein die Flags bestimmen den Modus. Ein Lauf ist nur dann live, wenn `--live` übergeben wird; Mock-Wiedergabe ist der Standard. Keine Umgebungsvariable überschreibt das; halte `--live` daher aus CI-Befehlen heraus.

**Exit-Codes:** `0` bei pass oder warn; `1` bei fail oder insufficient mit `--require-coverage`.

**Beispiele:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

Siehe den Leitfaden [Skill-Nutzwert-Evaluation](../guide/skill-eval.md) für das Fixture-Format unter `.agents/eval/` und die Checker-Typen.

---

### help

Hilfeinformationen anzeigen.

```text
oma help
```

Zeigt den vollständigen Hilfetext mit allen verfügbaren Befehlen an.

### version

Versionsnummer anzeigen.

```text
oma version
```

Gibt die aktuelle CLI-Version aus und beendet sich.

---

## Fehlerbehebung {#troubleshooting}

| Symptom | Ursache | Lösung |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Ein Kurzalias (`viz`, `s`, `img`), eine Doppelpunkt-Schreibweise (`agent:spawn`, `memory:init`) oder ein Plural `skills audit` / `lint` / `eval` | Verwende den kanonischen Pfad aus [Aliase und entfernte Schreibweisen](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Ein umbenannter Unterbefehl wie `vault rm`, `search api <url>` oder `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (ebenso `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | Die Option wurde umbenannt | Verwende die Schreibweise, die die Meldung ausgibt: `--project-root`, `--session-id`, `--timeout`, `--expires-after` oder `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Eine Dauer-Option wie `--expires-after` oder `--max-age` hat eine bloße Zahl erhalten | Eine Einheit ergänzen, zum Beispiel `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | Der `--every`-Wert ist kein sauberer Cron-Schritt | Mit `--dry-run` prüfen, dann `--accept-rounded` ergänzen oder `--cron` verwenden |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` wurde ohne Vertrag ausgeführt | `--gate`, `--budget-minutes`, `--end` oder `--description` ergänzen |

Für Probleme mit Installation, Vendors, Hooks und Zeitplänen siehe den Leitfaden [Fehlerbehebung](../guide/troubleshooting.md).

---

## Umgebungsvariablen {#environment-variables}

| Variable | Beschreibung | Verwendet von |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Auf `json` setzen, um JSON zur Standardausgabe zu machen; ein explizites `--output text` hat Vorrang | Befehle, die die gemeinsamen Optionen `--json` / `--output` verwenden |
| `MEMORIES_DIR` | Pfad zum Memory-Verzeichnis überschreiben | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Das von `oma goal set --gate` gesetzte Stop-Gate-Budget von 25 Sekunden verringern | Stop-Hook des persistenten Modus |

`oma skill eval` hat keine Umgebungsüberschreibung für seinen Modus; nur `--live` macht einen Lauf zu einem Live-Lauf.

---

## Aliase und entfernte Schreibweisen {#aliases}

`oma` ist der einzige Alias: Es ist der kurze Binärname für `oh-my-agent`, und beide werden mit dem Paket installiert.

Ältere Schreibweisen werden mit `Unknown command`, `Unexpected argument` oder `Removed option` abgelehnt. Verwende die kanonische Form:

| Alte Schreibweise | Stattdessen |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Doppelpunktformen wie `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Kein Ersatz: Das Lesen der Gemini-CLI-Verläufe wurde entfernt; Antigravity hat ein eigenes (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Die URL direkt im MCP-Client eintragen |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) oder `--max-age <duration>` (`memory gc`) |

Was ältere Versionen in Scheduler, MCP-Dateien und Git-Hooks geschrieben haben, funktioniert weiter: `schedule:run`, `bridge`, `serena check`, `serena reap` und `serena daemon:gc` werden noch aufgelöst.
