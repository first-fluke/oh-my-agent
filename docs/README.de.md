# oh-my-agent

**Liefere über 400 Beiträge am Tag.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## Installation

### Für Menschen

Führe das im Wurzelverzeichnis deines Projekts aus.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### Für KI-Agenten

Füge das in deinen Coding-Agenten ein:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

Der [Installationsleitfaden für Agenten](./agent-install.md) beschreibt das nicht-interaktive Setup und die Prüfung. Wenn du der Agent bist, lies diesen Leitfaden und führe die Installation aus.

Öffne danach deinen Agenten und tippe `/oma-mode build a TODO app with login`.

oh-my-agent (`oma`) macht aus Claude Code, Codex CLI, Cursor und weiteren Coding-Agenten ein Team. Ein Planer zerlegt die Arbeit, Engineers bauen parallel, ein Reviewer prüft das Ergebnis, und ein Debugger behebt die Ursache.

<a id="start-with-your-task"></a>
## Starte mit deiner Aufgabe

Wähle eine Aufgabe. Lade einen Skill in den Agenten, den du schon nutzt, oder installiere das ganze Team.

| Deine Aufgabe | Starte hier | Erste Anfrage |
|---|---|---|
| [Von KI geschriebenen Code prüfen](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | „Prüfe diesen Diff auf Bugs und fehlende Prüfungen. Zitiere die betroffenen Zeilen.“ |
| [Einen Admin-Bildschirm entwerfen](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | „Prüfe die Hierarchie und die Tabellendichte unserer Admin-Seite.“ |
| [Einen fehlschlagenden Test beheben](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | „Reproduziere diesen Testfehler, behebe die Ursache und führe die betroffenen Prüfungen aus.“ |
| Systemgrenzen prüfen | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | „Prüfe die Grenze zwischen unserer API und dem Worker.“ |
| Das ganze Team einsetzen | [oma installieren](#install) | `/oma-mode add login to this app` |

Führe den Befehl `skills use` im Terminal deines Agenten aus. Er lädt genau diesen einen Skill. Für das ganze Team mit Workflows [installiere oma](#install). Weitere Möglichkeiten stehen unter [Setup wählen](../web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

Führe nach der Installation `oma doctor` aus. [Deine ersten 5 Minuten](#your-first-5-minutes) beginnen mit einer Nur-Lese-Aufgabe, bevor die Team-Workflows kommen.

## Was du bekommst

**Workflows** sind das, was du tippst (oder einfach sagst). Sie holen **Rollen** hinzu, die Spezialisten. **Skills** sind das Know-how: Jede Rolle bringt ihre eigenen mit, und dein Agent lädt die übrigen, sobald eine Aufgabe sie braucht.

| | Was du davon hast | Probier es aus |
|---|---|---|
| **Spezialistenrollen** | PM, Architekt, Backend-, Frontend-, Mobile-, Datenbank- und Infra-Engineers, QA-Reviewer, Debugger, Refactorer, Docs-Kurator, Researcher ([lerne sie kennen](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflows** | Slash Commands von `/brainstorm` und `/plan` bis `/review`, `/debug` und `/scm`. Die persistenten Modi starten auch, wenn eine einfache Anfrage sie beim Namen nennt | „ultrawork: add rate limiting“ |
| **Skills** | Domänenwissen, das nur geladen wird, wenn eine Aufgabe es braucht: UI, APIs, Schemas, Terraform, CI, Security, Git, Observability | lädt sich von selbst, z. B. „add a Terraform S3 bucket“ |
| **Dateien, die du öffnen kannst** | Pläne, Design-Dokumente, API-Verträge, ADRs, Bug-Notizen, Ergebnisse pro Agent, Security-Nachweise, HTML-Explainer, Recaps | `ls .agents/results` |
| **Research und Content** | Suche mit Quellenangaben, Marktforschung, Paper, Slide-Decks, MP4-Videos, Bilder, lokale Sprachausgabe, PDF/HWP/Office zu Markdown | `/video`, `/convert` |
| **Ein Ordner, viele Runtimes** | Ein portables `.agents/`-Verzeichnis, geschrieben in die eigenen Konfigurationsdateien jeder Runtime | `oma link cursor` |

**[Installation](#install)** · **[Erste 5 Minuten](#your-first-5-minutes)** · **[Das Team](#meet-the-team)** · **[Welcher Workflow?](#how-the-team-works-together)** · **[Alles im Paket](#everything-in-the-box)** · **[Funktioniert mit](#works-with)** · **[FAQ](#faq)** · **[Docs](https://firstfluke.com/oh-my-agent/)**

## Installationsdetails

Das Skript installiert [bun](https://bun.sh), falls es fehlt, installiert den Befehl `oma` global (`bun install --global oh-my-agent`, entfällt, wenn `oma` bereits in deinem PATH liegt) und startet dann das interaktive Setup. Die Hooks (Keyword-Erkennung und das Stop-Gate) und mehrere Workflows rufen den global installierten Befehl `oma` auf. Die Hooks tun stillschweigend nichts, wenn sie ihn nicht finden. Wenn du das Skript auslässt, installiere ihn selbst mit `bun install --global oh-my-agent` (`npm install --global oh-my-agent` oder `brew install oh-my-agent` funktionieren ebenfalls).

<details>
<summary>Windows oder ohne Install-Skript</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# Jedes OS mit installiertem bun: dasselbe Setup, plus der globale `oma`-Befehl
bun install --global oh-my-agent
oma
```

Unter Windows blendet der Installer Antigravity, Hermes und Kimi aus, und der Hook-Wrapper ist ein Bash-Skript. Das standardmäßige Aside-Browser-MCP wird über `bash` installiert; wähle es also ab, wenn du kein Bash hast.

</details>

Das Setup behält deine gespeicherte Antwortsprache oder erkennt sie aus dem System. Es fragt, welche Agenten-Runtimes angebunden werden, nach Fähigkeits-Providern, einem Browser-MCP, einem Modell-Preset und einem Skill-Preset. **Wähle `All` für die Skill-Referenzen, die in jedem Workflow verwendet werden**: Domänen-Presets lassen einige dieser Skills weg. Die Verfügbarkeit der Provider und die Aufgabenprüfung bleiben getrennte Prüfungen.

Wähle ein Preset ausdrücklich, wenn du die Skills einer Domäne willst:

```bash
oma install --preset frontend --yes
```

Damit werden die neun Skills des Frontend-Presets ausgewählt. Der Installer konfiguriert weiterhin die Runtime, die Provider und die gemeinsamen Workflow-Dateien und behält zuvor installierte Skills. Die eigene Auswahl gibt es im interaktiven Installer. Siehe [Preset-Werte](../web/docs/getting-started/installation.md#presets) und [Workflow-Abhängigkeiten](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>Was der Installer standardmäßig außerdem tut</summary>

- Installiert **bun** (erforderlich). Versucht, **uv** zu installieren, das die Skills für PDF, Folien und Märkte brauchen, und lädt **`oma-code`** nach `~/.oma/tools/`, geprüft mit seiner SHA-256. Schlägt eines davon fehl, geht es mit einer Warnung weiter.
- Wählt im interaktiven Setup das **Aside**-Browser-MCP vor und installiert es mit `curl -fsSL https://releases.aside.com/install.sh | bash` nur, wenn du es ausgewählt lässt. Wähle es im Browser-MCP-Schritt ab oder ändere es später mit `oma update mcp`.
- Nutzt **AgentMemory** als semantisches Gedächtnis; dabei wird `bun install -g @agentmemory/agentmemory` ausgeführt und AgentMemory als Login-Dienst registriert (launchd, systemd-User-Unit oder geplante Windows-Aufgabe). Wähle den Provider `none` oder setze `OMA_NO_AGENTMEMORY=1`, um das zu überspringen.
- Fragt nach, bevor es Skills in den Ordner von Hermes in deinem Home-Verzeichnis verlinkt. In `$HOME` ohne `--global` bittet es um Bestätigung.
- Schreibt einige Dateien außerhalb des Projekts, ohne zu fragen: `~/.claude.json` (markiert das Projekt als vertrauenswürdigen Claude-Code-Workspace), `~/.cursor/cli-config.json` (schaltet die Commit-Attribution von Cursor ab), `~/.grok/config.toml` (Telemetrie) und `~/.gemini/antigravity-cli/` (HUD), jeweils nur für einen Vendor, den du ausgewählt hast.
- Schreibt **Telemetrie-Opt-outs** in die Vendor-Einstellungen (Claude `DISABLE_TELEMETRY=1`, was auch Claude Code Remote Control abschaltet; Nutzungsstatistiken von Gemini, Qwen, Codex und Grok). Setze `telemetry: true`, um die Vendor-Standards beizubehalten.
- Deaktiviert das **automatische Memory-Speichern von Qwen Code**, indem `memory.enableManagedAutoMemory: false` ergänzt wird, wenn die Einstellung fehlt. Ausdrückliche Präferenzen `true` oder `false` und andere Memory-Einstellungen bleiben erhalten.
- Ergänzt nicht gesetzte Claude-Code-Einstellungen in `.claude/settings.json`, darunter `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` sowie env-Flags, die Auto Memory, Adaptive Thinking, Fehlerberichte und die eingebauten Git-Anweisungen abschalten. Werte, die du bereits gesetzt hast, bleiben erhalten.
- Lässt Claude Code `git add`, `ls`, `oma` und die Tools von `oma-code` **ohne Rückfrage** ausführen (`permissions.allow` in `.claude/settings.json`), Qwen Code `ls` und `oma` (`.qwen/settings.json`). Damit wieder gefragt wird, trag den Eintrag zusätzlich unter `permissions.ask` ein; einer, den du nur löschst, kommt mit dem nächsten `oma update` zurück.
- Fügt einen **Co-Author-Trailer** hinzu: Die Commit-Attribution von Claude Code wird zu `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, und PRs erhalten eine Zeile "Generated with oh-my-agent". Setze `scm.co_author.enabled: false`, um das abzuschalten.
- Installiert einen **commit-msg-Guard** in `.githooks/`, der nicht gelistete `Co-authored-by`-Adressen ablehnt. Nur die erste Installation eines Projekts setzt `git config --local core.hooksPath .githooks`, und nur, wenn nichts anderes die Hooks verwaltet. Setze `scm.co_author.enforce_hook: false`, um darauf zu verzichten.
- `oma update` aktualisiert die `oma`-CLI im Hintergrund (`auto_update_cli: false` oder `OMA_SKIP_VERSION_CHECK=1` stoppt das) und lädt das dazugehörige `oma-code`. Ist die CLI älter als die Assets des Projekts, aktualisiert `oma update` die CLI und hält an, damit du den Befehl erneut ausführst; gelingt das nicht, endet es ohne Änderungen (`--allow-downgrade` hebt das auf).
- Sind die Projekt-Assets neuer als die `oma`-CLI, teilt `oma hook` dem Agenten einmal pro Sitzung mit, dass Hooks übersprungen werden können, bis die CLI aktualisiert ist, und aktualisiert ohne `auto_update_cli: false` nur die CLI im Hintergrund (höchstens alle sechs Stunden; das Ergebnis steht in `.agents/state/cli-self-update.json`). Ein Hook führt nie `oma update` aus. `OMA_SKIP_VERSION_CHECK=1` schaltet die Prüfung ab.
- Nicht-interaktive Läufe (`-y`, `OMA_YES=1`, `CI=true`) verwenden das Skill-Preset `All`, sofern nicht `--preset` ein anderes wählt, dazu `model_preset: auto` und Python als Backend-Sprache. Dabei wird kein Browser-MCP ausgewählt (und das Aside-Installationsskript übersprungen), sofern `mcp.devtools_browsers` nicht bereits eines enthält.

</details>

<details>
<summary>Skill-Presets</summary>

| Preset | Skills |
|--------|--------|
| **All** | **Alle Skills** (empfohlen) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack ohne mobile und tf-infra |
| Fullstack Mobile | Fullstack ohne frontend und tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Skills einzeln auswählen |

Von den benannten Presets enthält nur `All` docs, security, refactor, explanation, recap, video, slide und skill-creation (oder du wählst sie unter `Custom` aus). Den Presets Research und Content fehlen die Skills, auf denen `/plan`, `/review`, `/debug`, `/architecture` und `/brainstorm` aufbauen. Siehe [Workflows, die Skills außerhalb eines Presets brauchen](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

<a id="your-first-5-minutes"></a>
## Deine ersten 5 Minuten

1. **Wähle dein Setup.** Lade für die Aufgabe unten `oma-scm` mit `bunx skills use first-fluke/oh-my-agent@oma-scm`, oder nutze den Installationsbefehl für die Runtime oben. [Setup wählen](../web/docs/getting-started/choose-setup.md) erklärt beide Wege.
2. **Prüfe bei einer Runtime-Installation die Installation:**

   ```bash
   oma doctor
   ```

   Der Bericht zeigt den Status der CLI und der Skill-Dateien. Die Skill-Zahlen geben die vorhandenen Dateien wieder, einschließlich behaltener Skills; sie können von der Auswahl des aktuellen Presets abweichen. Wird `oma` nicht gefunden, öffne ein neues Terminal oder führe `bun install --global oh-my-agent` aus.
3. **Öffne ein bestehendes Git-Repository und führe eine Nur-Lese-Aufgabe aus.** `oma-scm` ist in jedem benannten Preset enthalten; nimm es bei der Auswahl Custom dazu.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Prüfe das Ergebnis.** Der gemeldete Branch und die Änderungen sollten zur Git-Ausgabe passen. Dass Anweisungen geladen oder die Installation abgeschlossen wurde, belegt nicht, dass diese Aufgabe gelaufen ist.

Für größere Arbeit wähle einen Workflow, dessen referenzierte Skills installiert sind. `/oma-mode` nimmt ein einfach formuliertes Ziel entgegen und wählt den Workflow für dich; [Wie das Team zusammenarbeitet](#how-the-team-works-together) vergleicht die Team-Workflows.

<a id="meet-the-team"></a>
## Lerne das Team kennen

Dein eigener Agent leitet das Team. In `/work` und `/ultrawork` übergibt er jeden Job an den passenden Spezialisten, der als eigener Subagent läuft. `/plan`, `/architecture` und `/docs` laufen in deiner aktuellen Session mit dem Skill der jeweiligen Rolle, und `/review` und `/debug` ziehen bei großem Umfang ihren Spezialisten hinzu. Liegt eine Rolle auf der CLI eines anderen Vendors, führt `oma agent spawn` sie dort aus. In [Orca](https://github.com/stablyai/orca) läuft stattdessen jeder Spezialist als Orca-Worker, auf dem Vendor, für den die Rolle konfiguriert ist.

| Dein Spezialist | Bringt mit | Aufruf | Hinterlässt |
|---|---|---|---|
| **Produktmanager** (`pm-planner`) | oma-pm | `/plan` | Ein Plan-JSON und einen Tracker in `docs/plans/work/` für Arbeit der Stufen Medium und Complex (Simple-Anfragen bekommen eine direkte Empfehlung) |
| **Architekt** (`architecture-reviewer`) | oma-architecture | `/architecture` | Einen ADR oder eine Empfehlung in `.agents/results/architecture/` |
| **Backend-, Frontend-, Mobile-, Datenbank- und Infra-Engineers** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Code, Tests und eine `result-<agent>`-Datei pro Aufgabe |
| **QA-Reviewer** (`qa-reviewer`) | oma-qa | `/review` | Befunde, eingestuft von CRITICAL bis LOW, jeweils mit file:line und Fix-Code |
| **Debugger** (`debug-investigator`) | oma-debug | `/debug` | Einen minimalen Fix, einen Regressionstest und einen Fehlerbericht in `.agents/results/bugs/` |

<details>
<summary>Die übrigen Rollen und die Skills ohne Rolle</summary>

| Dein Spezialist | Bringt mit | Aufruf | Hinterlässt |
|---|---|---|---|
| **Refactorer** (`refactor-engineer`) | oma-refactor | die REFINE-Phase von `/ultrawork` | Verhaltenserhaltende Änderungen in kleinen Schritten und eine `result-<agent>`-Datei pro Aufgabe |
| **Docs-Kurator** (`docs-curator`) | oma-docs | `/docs` oder „verify docs“ | `docs/generated/doc-refs.json` und die Doku-Patches, die du freigibst |
| **Researcher** (`research-explorer`) | oma-search, oma-market, oma-scholar | eine Recherche-Anfrage | Belegte Quellen mit Herkunftsangabe; Markt-Briefings in `.agents/results/market/` |
| **Engineer** (`engineer`) | die Skills, die die Änderung braucht | `/oma-mode`, `/work` | Eine Änderung über mehrere Skills hinweg, etwa eine API samt Oberfläche, und eine `result-<agent>`-Datei |
| **Judge** (`judge`) | — | `/oma-mode` | Ein Urteil zu jedem Abschlusskriterium in `.agents/results/` |

Der Infra-Engineer (`tf-infra-engineer`) ist angewiesen, vor jedem destruktiven oder produktiven `apply` oder `destroy` nachzufragen. Die übrigen Skills (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, Content und Medien) haben keine eigene Rolle. Dein Agent lädt sie selbst, und für die meisten schlägt der Skill-Injector anhand deines Prompts den passenden vor.

</details>

<a id="how-the-team-works-together"></a>
## Wie das Team zusammenarbeitet

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Jeder Schritt übergibt dem nächsten eine Datei. `/brainstorm` speichert ein Design, das `/plan` liest, und `/plan` schreibt einen Plan, in dem jede Aufgabe einen Agenten, Abhängigkeiten, Akzeptanzkriterien und einen Prüfbefehl hat. `/work` lädt eine vorhandene `plan-*.json` (oder lässt den PM eine erstellen, wenn es keine gibt), startet Engineers Stufe für Stufe parallel, verifiziert die Aufgaben und fährt QA-Review- und Fix-Schleifen. `/ultrawork` ergänzt fünf Phasen mit Gates und isolierten Reviews, so vielen, wie die Änderung braucht. Überspring jede Stufe, die du nicht brauchst; jede Stufe funktioniert auch für sich.

**Welcher Workflow soll das Team steuern?**

| Du willst | Ausführen | Wie es endet |
|---|---|---|
| Ein Ziel nennen und oma steuern lassen | `/oma-mode` | Wählt die Route, führt sie aus, ohne zu fragen, welche es nehmen soll, und macht weiter, bis ein Judge mit frischem Kontext jedes Abschlusskriterium besteht; stoppt mit einem Teilbericht, wenn Kriterien blockiert sind, oder nach 5 Iterationen |
| Nur einen Plan | `/plan` | Eine Plan-Datei bei Arbeit über mehrere Bereiche oder eine direkte Empfehlung bei kleiner Arbeit |
| Ein Feature über mehrere Bereiche, oder eine vorhandene `/plan`-Datei ausführen | `/work` | Lädt eine vorhandene `plan-*.json` oder lässt den PM eine erstellen, startet Engineers Stufe für Stufe parallel, verifiziert die Checks jeder Aufgabe (bis zu 3 Versuche) und fährt QA-Review- und Fix-Schleifen (CRITICAL- und HIGH-Befunde, bis zu 2 Review-Runden) |
| Denselben Build mit isolierten Reviews | `/ultrawork` | Fünf Phasen mit Gates (PLAN, IMPL, VERIFY, REFINE, SHIP) und bis zu 10 Reviews, so vielen, wie die Änderung braucht, immer in einer frischen Reviewer-Session |
| Das Team nach Zeitplan | `oma schedule create qa-reviewer "review open PRs" --every 2h` | Ein Markdown-Log pro Lauf in `~/.oma/schedule/runs/<id>/` |

Ein Slash Command startet einen Workflow: in den meisten Runtimes `/work`, in Kimi Code und Pi `/skill:work`. OpenCode nimmt `@work` und ZCode `$work`; in Codex nennst du den Workflow in deiner Nachricht ([Details](./SUPPORTED_AGENTS.md#skills-and-workflows)). Eine einfache Anfrage startet keinen, bekommt auf Runtimes mit Prompt-Hook aber trotzdem einen Skill-Hinweis: mehrsprachige Keyword-Sets gleichen den Prompt ab und weisen deinen Agenten auf die passenden Skills hin („run a security audit“ holt `oma-qa` hinzu). Der Hinweis ist unverbindlich, und Keywords in Codeblöcken werden ignoriert.

`/oma-mode`, `/work` und `/ultrawork` sind **persistent**, wenn du sie beim Namen aufrufst, als Slash Command oder im Klartext („ultrawork: add rate limiting“). Der Agent wird dann zurück an die Arbeit geschickt, wenn er zu früh aufhören will (bis zu 5-mal nach jeder deiner Nachrichten), bis du **„workflow done“** oder einfach „stop“ sagst. Nur diese Workflows lassen sich mit einem einfachen Satz starten, und auch das nur beim Namen.

**Noch nicht gemessen.** Ob oma bessere Ergebnisse liefert als reines Claude Code, ist offen. Ein [Versuch mit einem Prompt](../benchmarks/README.md) zeigt, wie es arbeitet und was es kostet: 4,04 $ bis 8,19 $ für jeden der vier Builds mit oma, 2,37 $ für den einen Build mit reinem Claude Code. So wenige Builds ergeben keine Rangfolge.

<details>
<summary>Alle Workflows</summary>

| Befehl | Was er tut |
|---------|--------------|
| `/architecture` | Wägt Design-Trade-offs ab und liefert eine Empfehlung, ein Review oder einen ADR |
| `/brainstorm` | Erkundet Ideen und Rahmenbedingungen und liefert vor der Planung ein abgestimmtes Design |
| `/convert` | Konvertiert PDF/HWP/Office in Markdown oder transkodiert Bilder, Video und Audio mit ffmpeg |
| `/debug` | Reproduziert einen Bug, behebt die Ursache, schreibt einen Regressionstest und sucht nach ähnlichen Mustern |
| `/deepinit` | Schreibt die AGENTS.md, die eine bestehende Codebasis braucht; weitere Dokumente auf Wunsch |
| `/design` | Grenzt eine Design-Aufgabe ein und liefert über oma-design Befunde, DESIGN.md oder Tokens |
| `/docs` | Findet defekte Verweise in der Doku und schlägt Patches für Docs vor, die ein Diff berührt hat |
| `/explain` | Verwandelt einen Diff, PR, Branch oder ein Thema in einen eigenständigen interaktiven HTML-Explainer |
| `/oma-mode` | Nimmt ein Ziel entgegen, wählt die Route, führt sie aus und macht weiter, bis das Ziel erreicht ist oder ein Limit greift (persistent) |
| `/plan` | Zerlegt ein Feature in priorisierte Aufgaben mit API-Verträgen |
| `/recap` | Fasst deinen KI-Gesprächsverlauf für einen Tag oder Zeitraum zusammen |
| `/review` | Prüft Sicherheit (OWASP Top 10), Performance, Barrierefreiheit (WCAG 2.2 AA) und Codequalität |
| `/schedule` | Registriert einen Agenten-Job, der in einem wiederkehrenden Intervall läuft |
| `/scm` | Kümmert sich um Branches, Merges, Konflikte, Worktrees und Conventional Commits |
| `/security` | Scannt Quellcode, Agenten-Skills und MCP-Komponenten, validiert Befunde und richtet CI-Gates ein |
| `/stack-set` | Erkennt deinen Tech-Stack und erzeugt stack-spezifische Referenzen für Domain-Skills |
| `/ultrawork` | Fünf Phasen (PLAN, IMPL, VERIFY, REFINE, SHIP), jedes Review in einer frischen Reviewer-Session (persistent) |
| `/video` | Macht aus einem Briefing ein fertiges MP4, über eine Pipeline, die auch ohne Keys funktioniert |
| `/work` | Kanonischer Multi-Agenten-Team-Workflow: lädt oder erstellt einen Plan, lässt Spezialisten parallel laufen, verifiziert Aufgaben und führt ein QA-Review durch (persistent) |

Ein Test bewertet die Trigger-Genauigkeit anhand eines annotierten Korpus aus 212 englischen und koreanischen Prompts. Die CI schlägt fehl, wenn die False-Fire-Rate 10 % oder die Missed-Fire-Rate 20 % übersteigt. Bei der letzten Messung lagen die Werte bei **0 % Missed-Fire und 0 % False-Fire**. Vollständige Referenz: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## Alles im Paket

<details>
<summary><strong>Planen und entwerfen</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Befehl | Was er tut | Schreibt |
|---|---|---|
| `/brainstorm` | Stellt klärende Fragen, immer nur eine auf einmal, schlägt 2-3 Ansätze vor, die unterschiedlich funktionieren, und übergibt dann an `/plan`. Schreibt keinen Code | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Stuft die Arbeit als Simple, Medium oder Complex ein; Arbeit der Stufen Medium und Complex zerlegt es in Aufgaben, jede mit einem Agenten, Abhängigkeiten, Akzeptanzkriterien und einem Prüfbefehl, und definiert API-Verträge, wenn die Arbeit eine Grenze überschreitet | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, bei Bedarf Verträge in `.agents/results/api-contracts/` |
| `/architecture` | Liest zuerst frühere Entscheidungen, vergleicht mindestens 2 Optionen und markiert ersetzte ADRs als superseded | Einen ADR oder eine Empfehlung in `.agents/results/architecture/` |
| `/design` | Klärt Umfang und Kontext, wählt die Design-Leitlinien für die Aufgabe aus und liefert dann Audit-Befunde, `DESIGN.md` oder Tokens, die auf das bestehende Token-System des Projekts abgebildet sind | Befunde, `DESIGN.md`, Design-Tokens |

</details>

<details>
<summary><strong>Bauen</strong>: die Domain-Skills, dazu <code>/stack-set</code>, um sie an deinen Stack anzupassen</summary>

| Skill | Baut |
|---|---|
| oma-frontend | React/Next.js- oder Angular-UI, die deinen Tokens sowie deinen i18n- und Barrierefreiheitsregeln folgt |
| oma-backend | APIs, Auth und Datenzugriff, geschichtet als router → service → repository |
| oma-mobile | Flutter-, React-Native- oder Swift-Apps |
| oma-db | Schemas, Migrationen, Query-Tuning, Pläne für Vector/RAG-Retrieval |
| oma-tf-infra | Terraform für jede Cloud, mit ausgewiesenen Risiken für Drift, destruktive Änderungen und Kosten |
| oma-dev-workflow | mise-Tasks, Lint/Format/Typecheck, commitlint, Git-Hooks, CI/CD und Releases |
| oma-observability | OpenTelemetry, SLOs, Alerting und Incident-Forensik |

`/stack-set` liest deine Manifeste und schreibt stack-spezifische Referenzen für die Backend-, Frontend- und Mobile-Skills. In einem Monorepo starten Frontend-, Backend- und Mobile-Engineers im ersten vorhandenen üblichen Ordner, zum Beispiel `apps/web` oder `apps/api`; für jeden anderen gib `-w` an.

</details>

<details>
<summary><strong>Prüfen, fixen und ausliefern</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| Befehl oder Skill | Was er tut | Schreibt |
|---|---|---|
| `/review` | Ein Dependency-Audit, dann OWASP Top 10, Performance, WCAG 2.2 AA und Codequalität. Jeder Befund bekommt file:line und Fix-Code | Den Bericht im Chat und in `.agents/results/result-review-<session>.md` |
| `/security` | Scannt deinen Quellcode, Agenten-Skills und MCP-Server (Cisco Skill and MCP Scanner; Deepsec oder Cloudflare `security-audit` auf Anfrage) und validiert die Befunde. Pentests laufen nur auf ausdrückliche Anfrage und nur gegen eine Laufzeitplattform, die du selbst bereitstellst und geprüft hast. Der Workflow verlangt, dass eine Engine, die nicht laufen konnte, als fehlgeschlagen gemeldet wird, nicht als sauber | `.agents/results/security/<run-id>/` |
| `/debug` | Reproduziert den Fehler, behebt die Ursache mit einer minimalen Änderung, ergänzt einen Regressionstest und sucht andernorts nach demselben Muster | Den Fix und den Test sowie einen Fehlerbericht in `.agents/results/bugs/` |
| oma-refactor | Ändert die Struktur, ohne das Verhalten zu ändern: zuerst Charakterisierungstests, dann kleine reine Refactor-Schritte | `.agents/results/refactor/` |
| `/scm` | Conventional Commits, aufgeteilt nach logischer Änderung; Branches, Merges, Rebases und Worktrees | Commits und Branches |

</details>

<details>
<summary><strong>Docs und Wissen</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, translation</summary>

| Befehl oder Skill | Was er tut | Schreibt |
|---|---|---|
| `/deepinit` | Hält fest, was der Code nicht sagt, damit Agenten in einem bestehenden Repo richtig arbeiten | `AGENTS.md` |
| `/docs` | Findet defekte Verweise, patcht die Docs, die ein Diff berührt hat (nur die Patches, die du freigibst), und findet veraltete Übersetzungen | `docs/generated/doc-refs.json`, gepatchte Docs |
| `/explain` | Macht aus einem PR, Branch oder Staged Change einen HTML-Walkthrough mit 5-Fragen-Quiz oder aus einem Thema einen einseitigen visuellen Explainer | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Fasst deine KI-Gespräche über Tools hinweg für einen Tag oder Zeitraum zusammen | `.agents/results/recap/<date>.md` |
| oma-translation | Übersetzungen, die sich muttersprachlich lesen; Platzhalter, Code und Locale-Keys bleiben unverändert | Übersetzter Text |

</details>

<details>
<summary><strong>Research</strong>: Suche, Markt, Paper, akademisches Schreiben</summary>

| Skill | Was er tut | Schreibt |
|---|---|---|
| oma-search | Suche in Docs, Web und Code, mit dem Vermerk, was gelesen und was nur auszugsweise erfasst wurde | Ergebnisse mit Quellenangaben |
| oma-market | Pain Points, Trends und Wettbewerber aus Community-Signalen, eingeordnet mit SWOT, Porter's 5 Forces und PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Paper-Suche, die eine kompakte Claims-Datei liest (Knows-Format, etwa 700 Tokens) statt des vollständigen PDFs (etwa 10K Tokens) | `<paper>.knows.yaml` |
| oma-academic-writing | Entwirft und prüft akademische Prosa anhand einer Bewertungsrubrik | Deine Datei |

</details>

<details>
<summary><strong>Content und Medien</strong>: <code>/video</code>, <code>/convert</code>, Slides, Bilder, Voice</summary>

| Befehl oder Skill | Was er erzeugt | Schreibt |
|---|---|---|
| `/video` | Shorts, Explainer oder Demos als fertiges MP4; Provider, die einen Key brauchen, haben Fallbacks ohne Key | `.agents/results/videos/<run>/` mit einem Manifest |
| oma-slide | HTML-Decks in 1920×1080, exportiert nach PDF, PNG oder PPTX | `.agents/results/slides/<session>/` |
| oma-image | Bilder über die Vendor-CLIs, bei denen du angemeldet bist, auf Wunsch nebeneinander zum Vergleich | `.agents/results/images/<run>/` |
| oma-voice | Lokale Sprachsynthese und Transkription über die Voicebox-App | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP oder Office zu Markdown; Bild-, Video- und Audiokonvertierung über ffmpeg | Neben der Eingabedatei |

Diese Pipelines melden eine fehlende Quelle oder einen fehlenden Vendor-Key, statt stillschweigend ein dünneres Ergebnis zu liefern.

</details>

<details>
<summary><strong>Hooks, die ungefragt laufen</strong></summary>

| Hook | Was er tut | Ausschalter / Limit |
|---|---|---|
| Keyword-Start | Startet `/oma-mode`, `/work` oder `/ultrawork`, wenn eine einfache Anfrage den Workflow beim Namen nennt | Fragen, Sätze, die den Namen nur erwähnen, eingefügter Text und Codeblöcke werden übersprungen |
| Skill-Injector | Weist deinen Agenten auf die passenden Skills für den Prompt hin | Pausiert, solange ein persistenter Workflow aktiv ist |
| Stop-Gate | Schickt einen persistenten Workflow zurück an die Arbeit, außer in Orca oder solange seine Subagents noch laufen; mit `oma goal set --gate test` ist der Stopp erlaubt, wenn dieses Skript innerhalb von 25 s mit Exit-Code 0 endet | Sag „workflow done“; die Blockade löst sich außerdem nach 5 Blocks ohne eine Nachricht von dir |
| Refactor-Guard | Markiert beim Stopp bearbeitete Dateien mit über 500 Zeilen für `refactor-engineer` | Opt-in: `refactor_guard.enabled` |
| Rollen-Guard | Hindert in Claude Code und Codex Rollen, die nur prüfen oder recherchieren, am Bearbeiten des Projekts und jede Rolle am Bearbeiten von `.agents/` | `role_guard.enabled: false`; eine Änderung über die Shell erkennt er nicht |
| Secret-Guard | Blockiert `git add` von `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` und ähnlichen Dateien | Stelle genau diesem einen Befehl `OMA_SCM_ALLOW_SECRETS=1` voran |
| Code-Search-Guard | Blockiert die native rekursive Suche im Projekt, damit der Agent `oma-code`, Serena oder Gortex nutzt. Ein Befehl, der auch andere Arbeit erledigt, läuft mit einem Hinweis durch | `providers.code_intelligence_guard: off` |
| Testfilter | Behält aus der Testausgabe nur Fehlschläge und Zusammenfassungen, damit weniger Tokens verbraucht werden | `OMA_TEST_FILTER=0` |
| Session-Gedächtnis | Wenn du eine Session wechselst oder fortsetzt (oder nach einer Compaction), injiziert es die jüngsten Events der aktiven Session erneut, dazu den AgentMemory-Recall | Memory-Provider `none` oder `OMA_NO_AGENTMEMORY=1` schaltet den Recall ab; der lokale Event-Snapshot bleibt |

`oma hook probe` prüft, ob die Prompt-Hooks von oma die Hook-Eingabe jeder Runtime akzeptieren (die Runtime selbst wird dabei nicht gestartet). Welche Hooks jede Runtime anbindet, steht unter [Host-Unterschiede](#host-differences).

</details>

<details>
<summary><strong>Parallele Agenten und Sessions</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` führt eine Rolle auf Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi oder Qwen Code aus, mit `--isolation worktree` und `--fallback-vendors`. Diese Dispatch-Ziele sind eine Teilmenge der Installer-Integrationen.
- `oma run worktrees` gibt jeder Aufgabe eines Plans einen eigenen Ordner. `oma run merge` fragt dich, committet die fertigen, führt sie zusammen und lässt die Prüfungen des Plans über das Ergebnis laufen.
- Füge `--read-only` für ein Review hinzu: Der Agent ändert keine Datei, und seine Antwort wird als Bericht gespeichert. Claude Code, Codex, Grok und Qwen Code starten so, wie `oma agent review` sie startet, und Pi startet ohne `edit`, `write`, `bash` und `powershell`. Andere CLIs brauchen ein ausdrückliches `read_only_flag`; fehlende, leere oder bekanntermaßen widersprüchliche Flags stoppen den Dispatch. Eigene Flags erklären die Unterstützung in deiner CLI oder deinem Wrapper. Die Tool-Ausschlüsse von Pi beschränken beliebige Extension- oder MCP-Tools nicht; OMA fügt keine Betriebssystem-Sandbox hinzu.
- `oma state list --all-projects` und `oma state get <sid>`: Sessions und jedes aufgezeichnete Event.
- `oma stats get` (Produktivitätsmetriken), `oma retro` (eine Git-Retrospektive), `oma recap --window 7d` (was du über alle KI-Tools hinweg getan hast).
- `oma visualize --affected <paths>`: welche Skills, Workflows, Agenten und Checks von den `.agents/`-Dateien abhängen, die du geändert hast.

</details>

<details>
<summary><strong>Code-Intelligenz, Gedächtnis und MCP</strong></summary>

| Slot | Standard | Alternativen |
|---|---|---|
| Docs | Context7 | — |
| Websuche | Native Suche der Runtime | Brave Search |
| Code-Intelligenz | `oma-code` | Serena, Gortex (experimentell) |
| Semantisches Gedächtnis | AgentMemory | Honcho (experimentell), none |
| Browser-MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` ist OMAs eigenes Programm für Fragen zum Code. Es durchsucht jede Datei und findet Symbole, Definitionen, Verwendungen und Fehler in TypeScript, JavaScript, Python und Dart. Bei unterstützten Hosts erfährt der Agent außerdem nach jeder Bearbeitung und nach jedem Shell-Befehl, welche Fehler neu sind. Eine Frage startet, was sie braucht, und beendet es wieder; es läuft also nichts weiter. Die Provider-Auswahl ist unabhängig von der Agent-Runtime; die Fähigkeiten variieren je nach Provider und Host.

Bei 883 neuen Fragen zu TypeScript-, Python- und Dart-Code gab `oma-code 0.3.1` 874 richtige Antworten, Serena 869 und Gortex 677 von den 853, die es anbietet. `oma-code` liegt bei TypeScript und JavaScript vorn. Serena liegt bei Dart vorn und auch dann, wenn jede Art von Frage so oft zählt, wie Agenten sie stellen. Über alle Arten hinweg kann der Unterschied zwischen den beiden Zufall sein. Wir haben die Fragen selbst geschrieben. Alle Zahlen und was an ihnen nicht fair ist: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

Agenten koordinieren sich über einfache Dateien in `.agents/state/`, ohne externen Dienst. Details: [Fähigkeits-Provider](./capability-providers.md).

</details>

<details>
<summary><strong>Mit der Zeit besser werden</strong></summary>

- `oma skill eval` misst den Lift eines Skills gegenüber einer Baseline anhand zurückgehaltener Aufgaben (Held-out) ([skill-eval-Guide](../web/docs/guide/skill-eval.md)).
- `oma emit` exportiert die `.agents/`-Quelle als Agent-Skills-Paket, als Agent-Plugins-Paket, als Claude-Code-Plugin-Marketplace oder als `AGENTS.md`.

</details>

<details>
<summary><strong>Konfiguration und Leitplanken</strong></summary>

- Eine einzige `.agents/oma-config.yaml`, die dir gehört, übersteht Updates (nur `oma update --force` setzt sie zurück); private `.local.yaml`-Overlays können darüber liegen. `language` legt die Antwortsprache fest.
- Projektregeln (backend, commit, database, debug, design und weitere) werden in Claude Code und Cursor als native Regeln geladen und im verwalteten `AGENTS.md`-Block indiziert, der für Codex, Qwen Code und Pi geschrieben wird.
- Updates legen Konfigurations- und Migrations-Backups in `.agents/backup/` ab; mitgelieferte Skills und Workflows werden an Ort und Stelle ersetzt, also halte lokale Änderungen außerhalb davon. `oma uninstall --dry-run` zeigt, was entfernt würde. `first-fluke/oma-update-action@v1` führt `oma update` in der CI aus und öffnet einen PR.

</details>

<details>
<summary><strong>Alle Skills</strong></summary>

| Skill | Was er tut |
|---|---|
| **oma-academic-writing** | Entwirft, überarbeitet und prüft akademische Texte |
| **oma-architecture** | Wägt Architektur-Trade-offs ab und zieht Modulgrenzen — mit ADR/ATAM/CBAM-Analyse |
| **oma-backend** | Baut APIs, Authentifizierung und Datenzugriff in Python, Node.js oder Rust |
| **oma-brainstorm** | Erkundet Ideen gemeinsam mit dir, bevor du dich aufs Bauen festlegst |
| **oma-db** | Entwirft Schemas, Migrationen, Indizes und Vector Stores |
| **oma-debug** | Findet die Ursache, behebt den Bug und schreibt einen Regressionstest |
| **oma-design** | Baut Design-Systeme mit Tokens, Barrierefreiheit und Responsive Layouts |
| **oma-dev-workflow** | Automatisiert CI/CD, Releases und Monorepo-Aufgaben |
| **oma-docs** | Prüft Docs auf defekte Referenzen, gleicht sie mit Code-Änderungen ab und meldet Übersetzungsdrift |
| **oma-explanation** | Macht aus einem Diff, PR, Branch oder Thema einen eigenständigen HTML-Explainer, bei Code-Änderungen mit Quiz |
| **oma-frontend** | Baut UIs mit React/Next.js oder Angular |
| **oma-hwp** | Liest HWP-, HWPX-, HWPML-, Word-, Excel- und PowerPoint-Dateien als Markdown |
| **oma-image** | Generiert Bilder und referenzbasierte Varianten, ändert eine Sache in einem Bild und kann KI-Anbieter direkt nebeneinander vergleichen |
| **oma-market** | Recherchiert deinen Markt anhand von Community-Signalen und ordnet ihn mit SWOT, 5F und PESTEL ein |
| **oma-mobile** | Baut mobile Apps mit Flutter, React Native oder nativem Swift |
| **oma-observability** | Routet Observability-Arbeit über Metriken, Logs, Traces, SLOs und Incident-Forensik |
| **oma-orchestration** | Führt mehrere Agenten parallel über die CLI aus |
| **oma-pdf** | Konvertiert PDF-Dateien in Markdown |
| **oma-pm** | Plant Aufgaben, zerlegt Anforderungen und definiert API-Verträge |
| **oma-qa** | Prüft Änderungen auf Korrektheit, OWASP-Sicherheit, Performance und Barrierefreiheit |
| **oma-recap** | Fasst deinen Gesprächsverlauf zu thematischen Arbeitszusammenfassungen zusammen |
| **oma-refactor** | Refaktoriert ohne Verhaltensänderung, mit Hotspot-Auswahl, Charakterisierungstests und kleinen reinen Refactor-Schritten |
| **oma-scholar** | Durchsucht akademische Literatur und erstellt Knows-Paper-Sidecars für Thesen, Belege und Peer-Review |
| **oma-scm** | Verwaltet Branches, Merges, Worktrees und Conventional Commits |
| **oma-search** | Leitet jede Suchanfrage an die beste Quelle weiter und gibt an, woher jedes Ergebnis stammt und ob es tatsächlich gelesen wurde |
| **oma-security** | Scannt Quellcode, Agenten-Skills und MCP-Komponenten und validiert Befunde; Pentests laufen nur auf einer vom Nutzer bereitgestellten, geprüften Plattform |
| **oma-skill-creation** | Schreibt und prüft neue OMA-Skills |
| **oma-slide** | Erzeugt HTML-Präsentationsdecks und exportiert sie nach PDF/PNG/PPTX |
| **oma-tf-infra** | Provisioniert Multi-Cloud-Infrastruktur mit Terraform |
| **oma-translation** | Übersetzt so, dass das Ergebnis klingt, als hätte es ein Muttersprachler geschrieben |
| **oma-unslop** | Prüft und kürzt Texte für Produktoberflächen und Landingpages. |
| **oma-video** | Erzeugt Kurzvideos, Erklärvideos und Demos über eine auch ohne Schlüssel nutzbare HyperFrames-Pipeline |
| **oma-voice** | Erzeugt Voiceovers und transkribiert Audio direkt auf dem Gerät |

</details>

<a id="works-with"></a>
## Funktioniert mit

Installer-Ziele: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode und ZCode. Eine übersprungene Runtime bindest du mit `oma link <vendor>` nachträglich an. Runtimes unterscheiden sich darin, welche Hooks sie anbieten; die vollständige Matrix steht unter [Unterstützte Agenten](./SUPPORTED_AGENTS.md).

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md) ergänzt ein Seitenleisten-Panel und Command-Palette-Aktionen (Orca 1.4.197+ mit experimentellen Plugins).
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md) bindet OMA-Checks über ein Cordis-Plugin an. Dafür muss `oma` in deinem `PATH` liegen.

<details>
<summary>Runtime-Logos (Installer-Ziele plus Amp und DeepSeek Harness)</summary>

nativ = oma schreibt die eigenen Konfigurationsdateien der Runtime; Adapter = oma ergänzt zusätzlich Hook- oder Agent-Shims. Amp liest `.agents/skills/` von sich aus und ist kein Installer-Ziel.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>nativ + Adapter</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>nativ + Adapter</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>natives SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>nativ + Adapter</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>natives Dispatch</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>nativ kompatibel</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>nativ kompatibel</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>liest .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>nativ + Adapter</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>native Hooks</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>native Hooks + Agents</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& mehr</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Host-Unterschiede: welche Runtimes Keyword-Erkennung und das Stop-Gate bekommen</summary>

| Runtime | Keyword-Erkennung | Stop-Gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | ja | ja |
| Cursor | ja | ja (kommt als Folgenachricht zurück) |
| Antigravity | ja | ja (führt Handler über bun aus, nicht über den `oma`-Wrapper) |
| OpenCode, Pi | ja | Best-Effort (Pi braucht einen Build mit `agent_settled`) |
| Kiro | ja | nein: Kiro ignoriert die Ausgabe des Stop-Hooks |
| CommandCode | kein Prompt-Hook | ja |
| GitHub Copilot | teilweise: Copilot verwirft den Text des Prompt-Hooks | ja |
| Hermes, ZCode | keine Hooks | keine Hooks |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Per-Agent-Modelle</summary>

`model_preset` in `.agents/oma-config.yaml` legt fest, welches Modell jede Agentenrolle nutzt. Der Standardwert `auto` folgt den eigenen Agenten- und Modelleinstellungen der laufenden Runtime.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` nutzt Claude für Architektur, QA, PM und Docs und Codex `gpt-6.1-terra` für Implementierungsrollen; dafür brauchst du sowohl Claude Code als auch Codex CLI.
- `free` läuft über ein FreeLLMAPI-Gateway und braucht `FREELLM_API_KEY` sowie einen laufenden Server.
- `kiro` steht nicht im Installer-Menü; setze es direkt in der Konfigurationsdatei.
- `oma doctor --profile` gibt das aufgelöste Modell für jede Rolle aus.
- Vollständige Anleitung: [Per-Agent-Modelle](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>Brauche ich jeden Skill?</strong></summary>

Nein. Siehe [Skill-Presets](#install); `All` ist die sichere Standardwahl.

</details>

<details>
<summary><strong>Woran erkenne ich, dass es funktioniert?</strong></summary>

`oma doctor` zeigt die installierten Skills und warnt, wenn Hooks `oma` nicht finden. Während eines persistenten Workflows zeigt `oma state list` die aktive Session und `oma state get <sid>` ihre Gate-Events. Außerdem warnt es, wenn die CLI älter ist als die Assets des Projekts.

</details>

<details>
<summary><strong>Kostet es mehr Tokens?</strong></summary>

Meistens ja. Skills werden nur geladen, wenn eine Aufgabe sie braucht, aber Multi-Agenten-Workflows und Reviews mit frischem Kontext verbrauchen mehr. Im [Versuch mit einem Prompt](../benchmarks/README.md) kostete ein Build mit oma das 1,7- bis 3,5-Fache von reinem Claude Code.

</details>

<details>
<summary><strong>Der Stop-Hook blockiert ständig. Wie komme ich raus?</strong></summary>

Schick „stop“, „cancel“ oder „workflow done“ als ganze Nachricht (die anderen unterstützten Sprachen gehen auch) oder lösche `.agents/state/<workflow>-state-<sid>.json`. Tust du beides nicht, löst sich die Blockade nach 5 Blocks ohne eine Nachricht von dir von selbst, und der Workflow wird als fehlgeschlagen vermerkt.

</details>

<details>
<summary><strong>Wie aktualisiere oder deinstalliere ich es?</strong></summary>

`oma update` aktualisiert Skills, Workflows und Hooks und behält deine Konfiguration (`--with-new-skills` ergänzt Skills, die im Release neu sind; `oma update mcp` wählt das Browser-MCP neu). `oma uninstall --dry-run` zeigt, was entfernt würde; `oma uninstall` entfernt es und behält `oma-config.yaml`, `mcp.json` und selbst geschriebene Skills. Weitere Lösungen: [Troubleshooting](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>Was überlässt oh-my-agent dem Modell?</strong></summary>

Die Planung und die Wahl des nächsten Schritts bleiben beim Modell deines Agenten; oma hat keinen festen Workflow-Graphen. Was oma außerhalb des Modells durchsetzt: Tool-Guardrails (Secret- und Search-Guards), Budgets, Retry- und Stopp-Limits, ein Event-Log und, wenn du ein Gate setzt, einen Stopp, der wartet, bis deine eigenen Checks bestehen.

</details>

## Mehr erfahren

- **[Docs-Site](https://first-fluke.github.io/oh-my-agent/)**: Guides, Tutorials und CLI-Referenz. Beginne mit [Schnellstart](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) und [Installation](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Warum oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: wann es die richtige Wahl ist und welche Trade-offs es mitbringt
- **[Benchmark-Report](../benchmarks/README.md)**: Versuchs-Builds mit oma, reinem Claude Code, superpowers, ECC und oh-my-claudecode zu einem Prompt, mit Methode, Scores, Screenshots und Vorbehalten
- **[Unterstützte Agenten](./SUPPORTED_AGENTS.md)**: Support-Matrix über alle Runtimes
- **[Detaillierte Dokumentation](./AGENTS_SPEC.md)**: technische Spec und Architektur
- **[Fähigkeits-Provider](./capability-providers.md)**: `oma-code`, Serena sowie Konfiguration, Routing und Grenzen der experimentellen Provider Gortex und Honcho

> GitHub-Stern vergeben:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Starter-Template: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## Literatur

<details>
<summary>Forschung, auf der das Projekt aufbaut (6 Paper)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## Lizenz

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
