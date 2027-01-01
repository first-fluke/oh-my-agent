---
title: "Anleitung: Diagramm-Engine (archify und stack-diagram)"
sidebar_label: Diagramme
description: "So leitet oh-my-agent Strukturdiagramme an den Upstream-Skill tt-a1i/archify weiter (mit Mermaid als Text-SSOT und Ausweichlösung) und Tech-Stack-Poster an Caru-ini/stack-diagram — beides als reines Skill-Routing, ohne eigenen oma-Befehl und ohne Konfigurationsschlüssel."
---

# Diagramm-Engine

`/architecture` (ADRs, Empfehlungen, Reviews) und `/explain` (optionales archify-Sidecar) können interaktive Diagramme erzeugen. Das Artefakt von `/architecture` enthält immer einen **Mermaid**-Block im Markdown: Er ist die dauerhafte Text-SSOT, die sich in Git vergleichen lässt. `/explain` zeichnet standardmäßig Inline-SVG-Diagramme.

Wird ein interaktives HTML-Diagramm gebraucht, leitet oh-my-agent an zwei Upstream-Agenten-Skills weiter, nach demselben Muster wie `oma-slide` (`ppt-master`) und `oma-explanation` (`Understand-Anything`) — **ohne einen CLI-Befehl `oma diagram` und ohne einen Konfigurationsschlüssel `diagram:`**:

- **Strukturelle Route — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, keine Laufzeitabhängigkeiten): macht aus einem typisierten JSON-IR ein interaktives, validiertes HTML-Diagramm (dunkles/helles Theme, Pan-Zoom, Suche, Nachverfolgung von Beziehungen, PNG-/SVG-/WebM-Export).
- **Stack-Route — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, Netzwerkzugriff für Logos): macht aus einem Stack von Vendor-Produkten oder einer Infrastrukturtopologie ein HTML-Poster mit offiziellen Vendor-Logos.

Mermaid bleibt immer erhalten: Es ist die Text-SSOT in den Markdown-Artefakten. Die HTML-Ausgaben beider Upstream-Skills sind abgeleitete Dateien daneben — verlinkt, nie eingebettet.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Die Upstream-Skills laden {#load-the-upstream-skills}

Sie installieren nichts. Der Agent verwendet eine Kopie, die für Ihre Laufzeit installiert ist, bei `archify` auch den Ordner in `ARCHIFY_HOME`. Sonst lädt er für die Aufgabe [die von OMA geprüfte Version](../core-concepts/skills.md#skills-from-other-repositories). Er liest `SKILL.md` in diesem Ordner (`$SKILL_DIR`) und führt die Upstream-Skripte von dort aus.

Wenn die skills CLI `archify` wegen ihrer Sicherheitsprüfung ablehnt, fragt der Agent Sie nur dann, wenn Sie `archify` genannt haben. Sonst bekommen Sie das Mermaid-Diagramm.

---

## Auswahl der Route {#route-selection}

Das gemeinsame Protokoll liegt in `.agents/skills/_shared/conditional/diagram-engine.md`:

| Signal (der erste Treffer gewinnt) | Route |
|---|---|
| Der Prompt nennt `archify` | strukturell (`archify`) |
| Der Prompt verlangt nur Mermaid | strukturell (nur Mermaid) |
| Der Prompt nennt `stack-diagram` oder fragt nach Vendor-Logos | Stack |
| Die meisten Knoten sind Vendor-Produkte oder -Dienste (AWS, Vercel, Postgres, Hono, …), und Sie möchten eine Stack-, Infrastruktur- oder Deployment-Topologie | Stack |
| Grenzen, Aufrufreihenfolge, Datenfluss, Lebenszyklus oder eine beliebige ADR-Struktur | strukturell (`archify`, wenn auflösbar, sonst Mermaid) |

---

## Strukturelle Route (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` geht so vor, wenn eine Entscheidung die Struktur ändert:

1. Zuerst den Mermaid-Block schreiben (immer).
2. `archify` laden, wie oben beschrieben. Ist es nicht verfügbar oder fehlt Node.js ≥ 18, nur Mermaid ausliefern und den Grund melden.
3. `$SKILL_DIR/SKILL.md`, das passende Schema und ein Beispiel lesen, dann `<artifact-stem>.archify.json` nach der Bedeutung der Mermaid-Topologie schreiben.
4. `validate` → reparieren → `deliver` direkt mit `$SKILL_DIR/bin/archify.mjs` und `ARCHIFY_UPDATE_CHECK_DISABLED=1` ausführen (damit fragt der Skill nicht online nach Updates):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Begrenzte Reparatur: Stoppen, wenn die Spezifikation besteht, wenn archifys Konvergenzregel greift, nach 3 Reparaturversuchen / 10 Minuten (`/architecture`) oder 2 Versuchen / 5 Minuten (`/explain`) oder wenn sich dieselbe Diagnose wiederholt. Semantische Labels werden nie nur zum Bestehen gelöscht.
6. Das HTML neben dem Markdown-Artefakt verlinken — niemals einbetten.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

Nur für strukturelle Entscheidungen (Grenzen, Abhängigkeiten, Datenfluss). Ausgabe neben dem Markdown-Artefakt unter `docs/decisions/` oder `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Opt-in, wenn Sie es im Prompt verlangen (`/explain 640 with archify`). Der eigene Vertrag des Explainers (eine eigenständige Datei mit CSS-Variablen-Theming) lässt das Einbetten eines zweiten vollständigen HTML-Dokuments nicht zu. Deshalb löst der Agent den Upstream-Skill `archify` nach `diagram-engine.md` auf, erstellt `{date}-{slug}.archify.html` (+ `.archify.json`) aus dem wichtigsten `flow`- oder `sequence`-Diagramm des Explainers (begrenzt auf 2 Versuche / 5 Minuten) und verlinkt es mit einem einfachen relativen Anker. Ein fehlender Skill oder ein fehlgeschlagenes Sidecar blockiert den Explainer nie.

---

## Stack-Poster (`stack-diagram`) {#stack-posters-stack-diagram}

Wenn das Diagramm eine Tech-Stack- oder Infrastrukturtopologie ist, deren Knoten Vendor-Produkte sind (AWS, Vercel, Postgres, …), und Sie nach Logos fragen, nimmt `/architecture` die **Stack-Route**.

- Laden: wie oben beschrieben. Lässt sich der Skill nicht laden, nimmt der Workflow die strukturelle Route und meldet das.
- Ausgabe: `<artifact-stem>.stack.html` neben dem Markdown-Artefakt, im Diagramm-Abschnitt als `Stack: …` verlinkt. Der Mermaid-Block bleibt die SSOT.
- Nur HTML. Die PNG- und draw.io-Ausgabe des Upstreams und seine Screenshot-Prüfung benötigen Playwright + Chromium; oma installiert oder startet sie nie.
- Der Galerie-Upload des Upstreams (`share.py`) wird übersprungen, sofern Sie nicht ausdrücklich um eine Veröffentlichung bitten.
- Grenzen: 2 Build-Versuche, insgesamt 5 Minuten; ein sauberer `build.py`-Lauf gilt als Abnahme.

Schreiben Sie „archify“ in den Prompt, um die strukturelle Route zu erzwingen, oder „stack-diagram“ / „with logos“, um die Stack-Route zu erzwingen.

---

## Fehlerfälle {#failure-modes}

| Situation | Ergebnis |
|---|---|
| Der Upstream-Skill lässt sich nicht auflösen (offline, `bunx` fehlt, Node/Python fehlt) | Mermaid (bei `/explain` das eigentliche HTML) wird ausgeliefert und der Grund für das Überspringen oder den Fehler gemeldet |
| `validate` von `archify` konvergiert nie | Mermaid bleibt das ausgelieferte Diagramm; die letzte `.archify.json` bleibt für eine manuelle Prüfung liegen und Diagnosen werden wörtlich gemeldet |
| Chrome fehlt für `visual-check` | Als `skipped` gemeldet, niemals als bestanden |
| `build.py` von `stack-diagram` schlägt nach 2 Versuchen oder 5 Minuten fehl | Mermaid bleibt das ausgelieferte Diagramm; die HTML-Quelle bleibt daneben liegen und der letzte Fehler wird gemeldet |

---

## Nächste Schritte {#next-steps}

- [Code-Erklärer](./code-explainer.md) — `/explain`, sein optionales archify-Sidecar und die Route `Understand-Anything`
- [`/architecture`-Workflow](../core-concepts/workflows.md#architecture) — ADRs und Reviews, die den Mermaid-Block enthalten
- archify upstream: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram upstream: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
