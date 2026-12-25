---
title: "Anleitung: Codex-Berechtigungen"
sidebar_label: Codex-Berechtigungen
description: Warum Agenten ihre Berichte in einer selbst gestarteten Codex-Sitzung nicht speichern können, welche Einstellung es erlaubt und was sie sonst noch ändert.
---

# Anleitung: Codex-Berechtigungen

Ein Agent schreibt seinen Bericht nach `.agents/results` und seine Notizen und Sperren nach `.agents/state`. Codex hält `.agents` schreibgeschützt. In einer Codex-Sitzung, die Sie selbst starten, öffnet nur eine Einstellung in Ihrer eigenen Codex-Konfiguration diese beiden Ordner. oh-my-agent schreibt diese Einstellung nicht, weil sie Codex in jedem Projekt mehr Rechte gibt.

Agenten, die oh-my-agent startet, zum Beispiel mit `oma agent spawn`, brauchen keine Einstellung: oh-my-agent öffnet die beiden Ordner für jeden von ihnen.

---

## Was Codex schützt

In einem Projekt, dem Sie vertrauen, können Agenten das Projekt und die temporären Ordner ändern, und ihre Befehle haben kein Netzwerk. `.agents`, `.codex`, `.git` und `.aws` bleiben mit ihrem gesamten Inhalt schreibgeschützt. Die Codex-Dokumentation beschreibt das unter [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Ohne die Einstellung geschieht Folgendes, wenn ein Agent seinen Bericht speichert:

| Codex-Sitzung | Ergebnis |
|:--------------|:---------|
| Interaktiv | Codex fragt Sie, bevor der Agent dort eine Datei bearbeitet. Ein Shell-Befehl, der dort schreibt, wird abgelehnt |
| Ohne Rückfragen: `codex exec` oder `approval_policy = "never"` | Das Schreiben schlägt fehl, und der Bericht steht nur in der Antwort des Agenten |

---

## Die Einstellung

Fügen Sie diese Zeilen in `~/.codex/config.toml` ein, oder in `$CODEX_HOME/config.toml`, wenn Sie `CODEX_HOME` setzen. `default_permissions` muss über der ersten `[table]` der Datei stehen.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

Ab der nächsten Sitzung schreiben Agenten ohne Rückfrage in die beiden Ordner. Der Rest von `.agents` bleibt schreibgeschützt, ebenso `.codex`, `.git` und `.aws`. Befehle haben weiterhin kein Netzwerk.

Die Zeilen sind ein [Berechtigungsprofil](https://learn.chatgpt.com/docs/permissions). Codex kennzeichnet Profile als Beta: Sie können sich ändern.

---

## Was die Einstellung sonst noch ändert

Die Einstellung gilt in jedem Projekt, nicht nur in Projekten mit oh-my-agent:

- **Projekte, über die Sie noch nicht entschieden haben.** Ohne die Einstellung hält Codex ein solches Projekt schreibgeschützt. Mit ihr können Agenten das ganze Projekt und die temporären Ordner ändern, die geschützten Ordner ausgenommen. Das interaktive Codex fragt zuerst, ob Sie dem Ordner vertrauen. `codex exec` fragt nicht.
- **Projekte, die Sie mit `trust_level = "untrusted"` markiert haben.** Codex fragt weiterhin vor jedem Befehl. Ein Befehl, den Sie erlauben, kann dann auch in die beiden Ordner schreiben.
- **Ihre älteren Sandbox-Einstellungen.** Codex verwendet entweder ein Profil oder die älteren Einstellungen, nie beides. Entfernen Sie `sandbox_mode` und `[sandbox_workspace_write]` aus Ihrer Datei, und übernehmen Sie eigene Ordner und Netzwerkzugriff in das Profil:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Wenn die Einstellung nicht wirkt

- **Das Projekt wählt die ältere Sandbox.** `sandbox_mode` in der `.codex/config.toml` eines vertrauenswürdigen Projekts schaltet das Profil ab, ebenso `--sandbox` auf der Befehlszeile.
- **Unter Linux fehlt ein Ordner.** Dort öffnet Codex einen Ordner nur, wenn er vor dem Start eines Befehls existiert. `oma install`, `oma update` und `oma link` legen beide Ordner in einem Projekt an. Git ignoriert sie, deshalb nach einem frischen Klon `oma link` ausführen. Wer nur eine globale Installation hat, legt sie selbst an: `mkdir -p .agents/results .agents/state`.

`oma doctor` zeigt einen Hinweis, solange ein Projekt Codex verwendet und die beiden Ordner nicht offen sind. Der Hinweis ändert das Ergebnis des Befehls nicht.

## Siehe auch

- [Codex-Hook-Vertrauen](./codex-hook-trust.md): die andere Freigabe, die Codex von Ihnen braucht
- [Ergebnisse und Fortsetzen](./agent-results-and-resume.md): was Agenten in den beiden Ordnern speichern
