---
title: "Anleitung: Bildgenerierung"
sidebar_label: Bildgenerierung
description: Vollständige Anleitung zur Bildgenerierung in oh-my-agent mit Multi-Vendor-Dispatch über Codex, Pollinations und Antigravity über Gemini Code Assist, Referenzbildern, Bildbearbeitung, Kosten-Guardrails, Output-Layout, Troubleshooting und gemeinsamen Aufrufmustern.
---

# Bildgenerierung

`oma-image` ist der Multi-Vendor-Bildrouter für oh-my-agent. Er erzeugt Bilder aus natürlichsprachlichen Prompts, ändert eine Sache in einem vorhandenen Bild, leitet die Anfrage an die Vendor-CLI weiter, bei der Sie authentifiziert sind, und schreibt neben dem Output ein Manifest mit den Eingaben und Anbieterentscheidungen, die zur Prüfung oder Wiederholung eines Laufs erforderlich sind. Die Ausgabe eines Live-Anbieters kann dennoch variieren.

Der Skill aktiviert sich bei Formulierungen wie „generate an image“, „create an image“, „make a picture“, „draw me …“ oder „image of …“, bei einem Vendor-Namen (`gpt-image`, `nano-banana`, `pollinations`) oder wenn ein anderer Skill ein Bild als Nebeneffekt benötigt (Hero-Shot, Thumbnail, Produktfoto).

> **TL;DR** Sie benötigen eines davon: `POLLINATIONS_API_KEY` (Bilder werden aus Ihrem Pollen-Guthaben bezahlt), `codex login` (über Ihren ChatGPT-Plan) oder ein angemeldetes `agy`. Führen Sie `oma image doctor` aus, dann `oma image generate "<prompt>"`. Bilder und `manifest.json` landen in `.agents/results/images/{timestamp}-{shortid}/`.

---

## Wann verwenden

- Generieren von Bildern, Illustrationen, Produktfotos, Concept Art, Hero-/Landing-Visuals
- Vergleich desselben Prompts über mehrere Modelle hinweg (`--vendor all`)
- Eine Sache in einem vorhandenen Bild ändern ([`oma image edit`](#editing-a-picture))
- Erzeugen von Assets aus jeder Laufzeitumgebung heraus, die oma-Skills lädt (Claude Code, Codex CLI, Antigravity, Cursor und andere)
- Ein anderer Skill (Design, Marketing, Docs) ruft die Bildpipeline als gemeinsame Infrastruktur auf

## Wann NICHT verwenden

- Masken, Zuschneiden, Compositing oder eine Änderung, bei der jedes andere Pixel gleich bleiben muss (einen Bildeditor verwenden)
- Erzeugen von Videos oder Audio (außerhalb des Geltungsbereichs)
- Inline-SVG-/Vektor-Komposition aus strukturierten Daten (Templating-Skill verwenden)
- Einfaches Resize / Format-Konvertierung (eine Bildbibliothek verwenden, nicht eine Generierungspipeline)

---

## Vendors im Überblick

Der Skill ist CLI-first: Wenn die native CLI eines Vendors rohe Bild-Bytes zurückgeben kann, wird der Subprozess-Pfad gegenüber einem direkten API-Key bevorzugt.

| Vendor | Strategie | Modelle | Trigger | Kosten |
|---|---|---|---|---|
| `pollinations` | Direktes HTTP | `flux` (Standard), `zimage`, `klein`, `kontext`. Nur mit gekauftem Pollen: `gptimage`, `gptimage-large`, `qwen-image`, `wan-image`, `gpt-image-2` | `POLLINATIONS_API_KEY` gesetzt (kostenlose Anmeldung unter https://enter.pollinations.ai) | Aus Ihrem Pollen-Guthaben (1 Pollen = 1 $). Pro Bild: `flux` 0.002, `zimage` 0.004, die anderen etwa 0.005 bis 0.04 |
| `codex` | CLI-first über `codex exec` (ChatGPT OAuth) | Das Modell wird intern von Codex ausgewählt | `codex login` (kein API-Key erforderlich) | Zählt zu den Nutzungslimits Ihres ChatGPT-Plans; der Free-Plan enthält keine Bildgenerierung in Codex |
| `antigravity` | `agy`-CLI über das Gemini-Code-Assist-Abonnement | Das Modell wird intern von `agy` ausgewählt | `agy` installiert und angemeldet | Keine Kosten pro Bild über Code Assist |

So wählt `--vendor` die Vendors für einen Lauf aus:

| `--vendor` | Laufende Vendors | Output-Ordner | Exit 5, wenn |
|---|---|---|---|
| `auto` (Standard) | der erste bereite Vendor in der Reihenfolge `codex`, `antigravity`, `pollinations`; der nächste nur, wenn er fehlschlägt | `{timestamp}-{shortid}/` | kein Vendor gesund ist |
| `all` | jeder aktivierte Vendor | `{timestamp}-{shortid}-compare/`, wenn zwei oder mehr laufen | ein angeforderter Vendor nicht gesund ist |
| `codex`, `pollinations` oder `antigravity` | dieser Vendor | `{timestamp}-{shortid}/` | dieser Vendor nicht gesund ist |

Der integrierte Vendor-Modus ist `auto`: Ein Vendor erstellt das Bild, und der nächste springt nur ein, wenn der erste fehlschlägt, zum Beispiel weil `agy` nicht angemeldet ist. Verwenden Sie `--vendor all`, um Vendors zu vergleichen, oder setzen Sie `image.default_vendor` in `.agents/oma-config.yaml`, um immer denselben zu verwenden. Der Pollinations-Schlüssel ist kostenlos, aber jedes Bild wird aus Ihrem Pollen-Guthaben bezahlt; Codex und Antigravity erfordern jeweils eine eigene Anmeldung. Kostenschätzungen für kostenpflichtige Läufe verwenden weiterhin das Kostenbestätigungs-Gate.

---

## Schnellstart

Prüfen Sie vor der ersten Generierung, welcher Anbieter bereit ist, und authentifizieren Sie einen der unterstützten Pfade: `oma image doctor` sagt außerdem für jeden Anbieter, was er kann (Referenzbilder, Größe, Wahl des Modells) und was ein Bild kostet; mit `--output json` hat jeder Anbieter neben `health` auch die Felder `capabilities` und `cost`.

```bash
oma image doctor

# Pollinations: create a free account and export its key.
export POLLINATIONS_API_KEY="<pollinations-key>"

# Or authenticate an alternative provider instead.
codex login
# Sign in to Gemini Code Assist for `agy` when using --vendor antigravity.
```

```bash
# Uses the first ready vendor: codex, antigravity, then pollinations.
oma image generate "minimalist sunrise over mountains"

# Choose the vendor yourself.
oma image generate "minimalist sunrise over mountains" --vendor pollinations

# Run all configured vendors; every selected vendor must be healthy or the command stops.
oma image generate "cat astronaut" --vendor all

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# List registered vendors and their default model (supported models: oma image doctor)
oma image vendor list
```

Ein erfolgreicher Lauf im Textmodus gibt einen Fortschritt wie diesen aus (die Pfade sind beispielhaft):

```text
[oma image] using: pollinations
[oma image] pollinations generating... 5s
[oma image] pollinations ok (7.4s) -> /path/to/project/.agents/results/images/20261014-101500-ab12cd/pollinations-flux-ab12cd.jpg
[oma image] manifest: /path/to/project/.agents/results/images/20261014-101500-ab12cd/manifest.json
```

---

## Als Skill verwenden

`oma-image` ist ein Skill, der sich automatisch aus natürlicher Sprache aktiviert und auch explizit aufgerufen werden kann. Es gibt drei Einstiegspunkte.

### 1. Natürliche Sprache (automatische Aktivierung)

Beschreiben Sie das Bild einfach in einer beliebigen Laufzeitumgebung, die oma-Skills lädt (Claude Code, Codex CLI, Antigravity, Cursor und andere). Formulierungen wie „generate an image“, „make a picture“, „draw me …“ oder „image of …“ aktivieren den Skill; Laufzeitumgebungen, die Skills anhand ihrer Beschreibung zuordnen, können ihn auch bei Anfragen wie „concept art“ oder „hero shot“ aufgreifen.

Sie müssen sich keine CLI-Flags merken. Formulieren Sie es in Alltagssprache, und der Skill bildet es auf die passenden Optionen ab:

| Sie sagen | Skill leitet ab |
|---|---|
| "mit codex" / "mit flux" | `--vendor codex` / `--vendor pollinations` |
| "über Vendors vergleichen" / "nebeneinander" | `--vendor all` |
| "Hochformat" / "Querformat" / "1024×1536" | `--size 1024x1536` / `--size 1536x1024` |
| "hohe Qualität" / "Entwurf" | `--quality high` / `--quality low` |
| "drei Varianten" / "gib mir 3" | `-n 3` |
| "in ./hero speichern" / "Output nach docs/assets" | `--output-dir <dir>` |
| Angehängtes Bild + "derselbe Otter bei Nacht" | `-r <attached path>` |
| Angehängtes Bild + "ändere das Schild auf OPEN" | `oma image edit <attached path>` |
| "nur Kosten schätzen" / "dry run" | `--dry-run` |

Beispiele:

> "Generiere einen minimalistischen Sonnenaufgang über Bergen für den Landing-Hero, Querformat, hohe Qualität."
> "Vergleiche ein Produktfoto einer Keramiktasse über alle Vendors, jeweils drei Varianten."
> "Erzeuge mit codex eine dramatische Nachtszene mit dem Otter von diesem Foto." (mit angehängter Referenz)

Der Agent [löst das Briefing auf](#clarification-protocol), füllt Lücken mit Standardwerten und ruft `oma image generate` mit den abgeleiteten Flags auf. Verwenden Sie den Slash-Befehl, wenn Sie die exakten Flag-Werte explizit kontrollieren möchten.

### 2. Expliziter Slash-Befehl

```text
/oma-image a red apple on white background
/oma-image --vendor all --size 1536x1024 jeju coastline at sunset
/oma-image -n 3 --quality high --output-dir ./hero "minimalist dashboard hero illustration"
```

Jedes CLI-Flag (`--vendor`, `-n`, `--size`, `-r`, `--dry-run`, …) funktioniert auch im Slash-Befehl und wird an dieselbe `oma image generate`-Pipeline weitergeleitet.

### 3. Aus einem anderen Skill (gemeinsame Infrastruktur)

Andere Skills (Design, Marketing, Docs) rufen die Pipeline als gemeinsame Infrastruktur mit JSON-Output auf:

```bash
oma image generate "<prompt>" --output json
```

Mit `--output json` ist stdout ein einzelnes JSON-Objekt `{exitCode, manifestPath, runs}`; jeder Eintrag in `runs` meldet Vendor, Status und Output-Dateien. Den vollständigen Datensatz finden Sie unter `manifestPath`. `--dry-run` gibt vor dem Plan die Textkopfzeile `[oma image] dry-run plan:` aus; überspringen Sie diese Zeile beim Parsen.

---

## CLI-Referenz

```bash
oma image generate "<prompt>"
  [--vendor auto|codex|pollinations|antigravity|all]
  [-n 1..5]
  [--size WxH|auto]
  [--quality low|medium|high|auto]
  [--output-dir <dir>] [--allow-external-output]
  [-r <path>]...
  [--timeout <duration>] [-y] [--no-prompt-in-manifest]
  [--dry-run] [--output text|json]

oma image edit <picture> "<what to change>"
  [--vendor auto|codex|antigravity]
  [--output-dir <dir>] [--allow-external-output]
  [--timeout <duration>] [-y] [--no-prompt-in-manifest]
  [--dry-run] [--output text|json]

oma image doctor
oma image vendor list
```

### Wichtige Flags

| Flag | Zweck |
|---|---|
| `--vendor <name>` | `auto`, `pollinations`, `codex`, `antigravity` oder `all`. Bei `all` muss jeder angeforderte Vendor gesund sein (strict). Standard: `image.default_vendor`, sonst `auto`. |
| `-n, --count <n>` | Anzahl der Bilder pro Vendor, 1–5 (durch Wall-Time begrenzt). Standard 1. |
| `--size <size>` | `WxH`, wobei jede Kante ein Vielfaches von 16 zwischen 16 und 3840 ist und das Seitenverhältnis zwischen 1:3 und 3:1 liegt (zum Beispiel `512x512`, `1024x1024`, `1024x1536`, `1536x1024`), oder `auto`. Standard `1024x1024`. |
| `--quality <level>` | `low`, `medium`, `high` oder `auto` (Standard). |
| `--output-dir <dir>` | Output-Verzeichnis; Dateien werden direkt darin abgelegt. Standard ist `.agents/results/images/{timestamp}-{shortid}/`. Pfade außerhalb von `$PWD` erfordern `--allow-external-output`. |
| `--allow-external-output` | Erlaubt ein Output-Verzeichnis außerhalb von `$PWD`. |
| `--model <name>` | Modell des Vendors `pollinations`, zum Beispiel `--vendor pollinations --model zimage`. `codex` und `antigravity` wählen ihr Modell selbst und ignorieren die Angabe. |
| `-r, --reference <path>` | Referenzbilder (PNG/JPEG/GIF/WebP, je ≤ 5 MB). Wiederholbar oder kommagetrennt. `codex` nimmt bis zu 5, `antigravity` bis zu 3, `pollinations` keine. |
| `-y, --yes` | Überspringt die Kostenbestätigungsabfrage für Läufe mit geschätzten Kosten ≥ `$0.20`. Auch via `OMA_IMAGE_YES=1`. |
| `--no-prompt-in-manifest` | Speichert den SHA-256 des Prompts statt des Klartexts in `manifest.json`. |
| `--dry-run` | Gibt den Plan und die Kostenschätzung aus, ohne Geld auszugeben. |
| `--output text\|json` | Format des CLI-Outputs. JSON ist die Integrationsschnittstelle für andere Skills. |
| `--timeout <duration>` | Zeitüberschreitung pro Bild. Standard 180 Sekunden. |

---

## Referenzbilder

Hängen Sie Referenzbilder an, um Stil, Subjektidentität oder Komposition zu steuern. Ein namentlich gewählter Anbieter, der weniger oder gar keine Bilder nimmt, wird mit Exit-Code 4 abgelehnt; `--vendor auto` lässt ihn aus.

```bash
oma image generate -r ~/Downloads/otter.jpeg "same otter in dramatic lighting" --vendor codex
oma image generate -r a.png -r b.png "blend these styles" --vendor antigravity
oma image generate -r a.png,b.png "blend these styles" --vendor antigravity
```

| Vendor | Referenz-Unterstützung | Wie |
|---|---|---|
| `codex` | Bis zu 5 | Übergibt `-i <path>` an `codex exec` |
| `antigravity` | Bis zu 3 | Kopiert Referenzen in ein laufbezogenes Verzeichnis und gewährt `agy` Zugriff darauf |
| `pollinations` | Nein | Abgelehnt mit Exit-Code 4 (erfordert URL-Hosting) |

### Wo angehängte Bilder liegen

- **Claude Code**: `~/.claude/image-cache/<session>/N.png`, in Systemnachrichten als `[Image: source: <path>]` angezeigt. Sitzungsbezogen; an einen dauerhaften Speicherort kopieren, wenn Sie es später wiederverwenden möchten.
- **Antigravity**: Workspace-Upload-Verzeichnis (die IDE zeigt den genauen Pfad an)
- **Codex CLI als Host**: muss explizit übergeben werden; In-Conversation-Anhänge werden nicht weitergeleitet

Wenn der Benutzer ein Bild anhängt und darum bittet, ein neues Bild auf dieser Basis zu erzeugen, **muss** der aufrufende Agent es per `--reference <path>` weiterleiten, anstatt es in Prosa zu beschreiben; soll das Bild selbst geändert werden, übergibt er den Pfad an `oma image edit`. Falls die lokale CLI zu alt ist, um `--reference` zu unterstützen, `oma update` ausführen und erneut versuchen.

---

## Ein Bild bearbeiten {#editing-a-picture}

`oma image edit` ändert eine Sache in einem vorhandenen Bild. `codex` und `antigravity` können das; `pollinations` kann es nicht und wird mit Exit-Code 4 abgelehnt, bevor etwas läuft.

```bash
oma image edit cup.png "make only the background light gray, keep the cup" --output-dir out
oma image edit banner.png "change 40% to 60%" --vendor antigravity
```

Das Ergebnis wird als `<name>-edit.<ext>` (danach `-edit-2` und so weiter) zusammen mit `manifest.json` gespeichert. Das Original und bereits vorhandene Dateien bleiben unverändert. Der Befehl nennt Größe und Format des Ergebnisses und des Originals sowie das, was außer Ihrer Änderung abweicht; mit `--output json` sind das die Felder `source`, `result` und `differences`.

Der Vendor zeichnet das ganze Bild anhand Ihres Bildes neu. In Versuchen mit gezeichneten Postern und einem Stillleben blieben Layout, Objekte und Schrift erhalten, Farben und feine Körnung verschoben sich leicht. Größe und Format bestimmt der Vendor: Codex lieferte PNG-Dateien mit etwa 1,6 Megapixeln, Antigravity JPEG-Dateien mit etwa 1 Megapixel, ein großes Foto kommt also kleiner zurück. Gesichter und mehrere Änderungen auf einmal wurden nicht erprobt. Vergleichen Sie beide Bilder, bevor Sie das Ergebnis verwenden.

`--vendor auto` nimmt `codex`, dann `antigravity`. `--vendor all` wird abgelehnt, weil eine Änderung von einem Vendor ausgeführt wird; ist `all` Ihr Standard-Vendor, verhält sich `edit` wie `auto`. Die übrigen Optionen sind die von `generate`.

---

## Output-Layout

Standardmäßig schreibt jeder Lauf unter `.agents/results/images/` in einen Ordner mit Zeitstempel und Hash-Suffix; mit `--output-dir` werden die Dateien direkt in dieses Verzeichnis geschrieben:

```text
.agents/results/images/
├── 20260424-143052-ab12cd/                 # one vendor ran
│   ├── pollinations-flux-ab12cd.jpg        # -1, -2, ... suffixes when -n > 1
│   └── manifest.json
└── 20260424-143122-7z9kqw-compare/         # --vendor all
    ├── codex-7z9kqw.png                    # no model segment: Codex picks the model
    ├── pollinations-flux-7z9kqw.jpg
    ├── antigravity-7z9kqw.jpg              # no model segment: agy picks the model
    └── manifest.json
```

`manifest.json` erfasst Vendor, Modell, Prompt (oder dessen SHA-256), Größe, Qualität und Kosten, sodass die Anfrage geprüft und wiederholt werden kann. Bei einem Live-Anbieter erzwingt das nicht identische Pixel. Für Pollinations hält die Datei außerdem den Seed jedes Bildes fest. Ein Lauf ersetzt keines: In einem Ordner, der schon eine `manifest.json` hat, etwa dem `public/` einer Web-App, schreibt er `manifest-2.json`, `manifest-3.json` und so weiter und gibt den Pfad aus.

---

## Kosten, Sicherheit und Abbruch

1. **Kosten-Guardrail**: Läufe mit geschätzten Kosten ≥ `$0.20` fragen nach Bestätigung; ohne interaktives Terminal endet der Lauf mit Exit-Code 1 und einer Meldung, die `--yes` nennt. Umgehung mit `-y` oder `OMA_IMAGE_YES=1`. Bei `auto` zählt der teuerste bereite Vendor, weil am Ende jeder von ihnen das Bild erstellen kann.
2. **Pfadsicherheit**: Output-Pfade außerhalb von `$PWD` erfordern `--allow-external-output`, um unerwartete Schreibvorgänge zu vermeiden.
3. **Abbrechbar**: `Ctrl+C` (SIGINT/SIGTERM) bricht jeden laufenden Provider-Aufruf und den Orchestrator gemeinsam ab.
4. **Stabiler Laufdatensatz**: Neben den Bildern wird immer ein Manifest geschrieben, und nie über eine vorhandene Datei.
5. **Max `n` = 5**: eine Wall-Time-Grenze, kein Kontingent.
6. **Exit-Codes**: abgestimmt mit `oma search fetch`: `0` ok, `1` general, `2` safety, `3` not-found, `4` invalid-input, `5` auth-required, `6` timeout.

---

## Wie der Agent ein Briefing auflöst {#clarification-protocol}

Der Agent verwendet, was Sie gesagt haben, und füllt Lücken mit sinnvollen kreativen Standardwerten für Setting, Stil, Beleuchtung und Seitenverhältnis. Er stellt nur dann eine Frage, wenn eine fehlende Entscheidung das Ergebnis wesentlich verändern würde, und wartet nicht auf die Freigabe eines erweiterten Prompts, sobald Sie die Generierung angefordert haben. Ausdrückliche Formulierungen, Text im Bild und die Absicht hinter Referenzen bleiben unverändert erhalten.

| Sie sagen | Was passiert |
|---|---|
| "a red apple" | Wird sofort generiert; der Agent ergänzt Setting, Stil, Beleuchtung und Größe |
| "a red apple as a flat vector icon, 512x512" | Ihr Stil und Ihre Größe werden unverändert verwendet |
| "something for the homepage" | Eine Frage zum Subjekt, weil es das Ergebnis verändert |

Was genau an den Anbieter gesendet wurde, sehen Sie im Feld `prompt` in `manifest.json` (mit `--no-prompt-in-manifest` als SHA-256 gespeichert).

---

## Konfiguration

- **Projektkonfiguration:** der Abschnitt `image:` in `.agents/oma-config.yaml`. Die mitgelieferten Standardwerte stecken in der CLI; tragen Sie daher nur die Schlüssel ein, die Sie ändern.
- **Umgebungsvariablen:**
  - `OMA_IMAGE_DEFAULT_VENDOR`: überschreibt `image.default_vendor` der Projektkonfiguration; `--vendor` überschreibt beides
  - `OMA_IMAGE_DEFAULT_OUT`: überschreibt das Standard-Output-Verzeichnis
  - `OMA_IMAGE_YES`: `1` zum Überspringen der Kostenbestätigung
  - `POLLINATIONS_API_KEY`: erforderlich für den pollinations-Vendor (kostenlose Anmeldung)

---

## Troubleshooting

| Symptom | Wahrscheinliche Ursache | Lösung |
|---|---|---|
| Exit-Code `5` (auth-required) | Ausgewählter Vendor ist nicht authentifiziert | `oma image doctor` ausführen, um zu sehen, welcher Vendor sich anmelden muss. Anschließend `codex login`, bei `agy` anmelden oder `POLLINATIONS_API_KEY` setzen. |
| Exit-Code `4` bei `--reference` | Mehr Bilder, als der Anbieter nimmt (`pollinations` nimmt keine), oder Datei zu groß / falsches Format | Weniger Bilder anhängen oder auf `--vendor codex` wechseln. Jede Referenz muss ≤ 5 MB und im Format PNG/JPEG/GIF/WebP sein. |
| `--reference` wird nicht erkannt | Lokale CLI ist veraltet | `oma update` ausführen und erneut versuchen. Nicht auf eine Beschreibung in Prosa zurückfallen. |
| Kostenbestätigung blockiert Automatisierung | Lauf ist auf ≥ `$0.20` geschätzt | `-y` übergeben oder `OMA_IMAGE_YES=1` setzen. Oder einen günstigeren Vendor verwenden: `flux` bei `pollinations` kostet 0.002 Pollen pro Bild. |
| `--vendor all` bricht sofort ab | Einer der angeforderten Vendors ist nicht gesund (Strict-Modus) | Den fehlenden Vendor installieren/anmelden oder einen spezifischen `--vendor` wählen. |
| Output wird in unerwartetes Verzeichnis geschrieben | Standard ist `.agents/results/images/{timestamp}-{shortid}/` | `--output-dir <dir>` übergeben. Pfade außerhalb von `$PWD` benötigen `--allow-external-output`. |
| `--out path "…" is outside $PWD. Use --allow-external-out to override.` (Exit 1) | `--output-dir` zeigt aus dem Projekt heraus | Mit `--allow-external-output` erneut ausführen (die Meldung nennt noch den alten Flag-Namen) oder ein Verzeichnis innerhalb des Projekts wählen. |
| Mehrere Vendors liefen und der Ordner endet auf `-compare` | `--vendor all`, oder `all` ist als Standard-Vendor gesetzt | Genau einen `--vendor` übergeben, um nur einen Vendor auszuführen. |
| Antigravity schlägt trotz bestandener Gesundheitsprüfung fehl | `agy --version` bestätigt die Installation, nicht die Anmeldung | Bei Gemini Code Assist anmelden, dann mit `oma image doctor` und `--vendor antigravity` erneut versuchen. |

---

## Nächste Schritte

- [Videogenerierung](./video-generation.md): `oma-video` nutzt `oma-image` als visuellen Anbieter
- [Content- und Research-Workflows](./content-and-research.md): weitere Content-Fähigkeiten und ihre Voraussetzungen
- [Skills](../core-concepts/skills.md): die zweischichtige Skill-Architektur, die `oma-image` antreibt
- [CLI-Befehle: image](../cli-interfaces/commands.md#image): vollständige Referenz der `oma image`-Befehle
- [CLI-Optionen](../cli-interfaces/options.md): Matrix der globalen Optionen
