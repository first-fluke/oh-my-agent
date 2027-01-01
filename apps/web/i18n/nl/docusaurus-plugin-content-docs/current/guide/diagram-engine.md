---
title: "Gids: Diagramengine (archify en stack-diagram)"
sidebar_label: Diagrammen
description: "Hoe oh-my-agent structurele diagrammen doorstuurt naar de upstream-skill tt-a1i/archify (met Mermaid als tekstuele SSOT en terugvaloptie) en tech-stack-posters naar Caru-ini/stack-diagram — beide alleen via skill-routing, zonder eigen oma-commando en zonder configuratiekey."
---

# Diagramengine {#diagram-engine}

`/architecture` (ADR's, aanbevelingen, reviews) en `/explain` (optionele archify-sidecar) kunnen interactieve diagrammen opleveren. Het `/architecture`-artefact bevat altijd een **Mermaid**-blok in Markdown: dat is de duurzame tekstuele SSOT, die je in git kunt vergelijken. `/explain` tekent standaard inline SVG-diagrammen.

Is er een interactief HTML-diagram nodig, dan gebruikt oh-my-agent twee upstream agent-skills, volgens hetzelfde patroon als `oma-slide` (`ppt-master`) en `oma-explanation` (`Understand-Anything`) — **zonder commando `oma diagram` en zonder configuratiekey `diagram:`**:

- **Structurele route — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, geen runtime-afhankelijkheden): maakt van een getypeerde JSON IR een interactief, gevalideerd HTML-diagram (thema's voor donker/licht, pan-zoom, zoeken, relaties volgen, PNG/SVG/WebM-export).
- **Stack-route — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, netwerktoegang voor logo's): maakt van een stack van vendorproducten of een infrastructuurtopologie een HTML-poster met officiële vendorlogo's.

Mermaid verdwijnt nooit: het blijft de tekstuele SSOT in de Markdown-artefacten. De HTML-uitvoer van beide upstream-skills bestaat uit afgeleide bestanden ernaast — gekoppeld, nooit ingebed.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## De upstream-skills laden {#load-the-upstream-skills}

Je installeert niets. De agent gebruikt een kopie die voor jouw runtime is geïnstalleerd, bij `archify` ook de map in `ARCHIFY_HOME`. Anders laadt hij voor de taak [de versie die OMA heeft beoordeeld](../core-concepts/skills.md#skills-from-other-repositories). Hij leest `SKILL.md` in die map (`$SKILL_DIR`) en voert de upstream-scripts daar uit.

Als de skills CLI `archify` weigert vanwege de beveiligingsaudit, vraagt de agent het je alleen als je `archify` hebt genoemd. Anders krijg je het Mermaid-diagram.

---

## Routekeuze {#route-selection}

Het gedeelde protocol staat in `.agents/skills/_shared/conditional/diagram-engine.md`:

| Signaal (de eerste overeenkomst wint) | Route |
|---|---|
| De prompt noemt `archify` | structureel (`archify`) |
| De prompt vraagt alleen om Mermaid | structureel (alleen Mermaid) |
| De prompt noemt `stack-diagram` of vraagt om vendorlogo's | stack |
| De meeste knooppunten zijn vendorproducten of -diensten (AWS, Vercel, Postgres, Hono, …) en je wilt een stack-, infrastructuur- of deploymenttopologie | stack |
| Grenzen, volgorde van aanroepen, datastroom, levenscyclus of een willekeurige ADR-structuur | structureel (`archify` als die kan worden opgelost, anders Mermaid) |

---

## Structurele route (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` volgt deze reeks wanneer een beslissing de structuur verandert:

1. Schrijf eerst het Mermaid-blok (altijd).
2. Laad `archify` zoals hierboven beschreven. Is de skill niet beschikbaar of ontbreekt Node.js ≥ 18, lever dan alleen Mermaid op en meld de reden.
3. Lees `$SKILL_DIR/SKILL.md`, het bijbehorende schema en één voorbeeld en schrijf daarna `<artifact-stem>.archify.json` naar de betekenis van de Mermaid-topologie.
4. Voer `validate` → herstel → `deliver` rechtstreeks uit met `$SKILL_DIR/bin/archify.mjs` en `ARCHIFY_UPDATE_CHECK_DISABLED=1` (zo zoekt de skill niet online naar updates):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Begrensd herstel: stop wanneer de specificatie slaagt, wanneer de convergentieregel van archify afgaat, na 3 herstelpogingen / 10 minuten (`/architecture`) of 2 pogingen / 5 minuten (`/explain`), of wanneer dezelfde diagnose terugkeert. Semantische labels worden nooit alleen verwijderd om de controle te laten slagen.
6. Link naar de HTML naast het Markdown-artefact — embed die nooit.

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

Alleen voor structurele beslissingen (grenzen, afhankelijkheden, datastroom). Output staat naast het Markdown-artefact onder `docs/decisions/` of `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Opt-in, als je er in de prompt om vraagt (`/explain 640 with archify`). Het eigen contract van de explainer (één zelfstandig bestand, thematisering met CSS-variabelen) staat het insluiten van een tweede volledig HTML-document niet toe. Daarom lost de agent de upstream-skill `archify` op volgens `diagram-engine.md`, maakt hij `{date}-{slug}.archify.html` (+ `.archify.json`) uit het belangrijkste `flow`- of `sequence`-diagram van de explainer (begrensd op 2 pogingen / 5 minuten) en koppelt hij het met een gewone relatieve anchor. Een ontbrekende skill of een mislukte sidecar blokkeert de explainer nooit.

---

## Stack-posters (`stack-diagram`) {#stack-posters-stack-diagram}

Wanneer het diagram een tech-stack- of infrastructuurtopologie is waarvan de knooppunten vendorproducten zijn (AWS, Vercel, Postgres, …) en je om logo's vraagt, neemt `/architecture` de **stack-route**.

- Laden: zoals hierboven beschreven. Als de skill niet laadt, valt de workflow terug op de structurele route en meldt dat.
- Output: `<artifact-stem>.stack.html` naast het Markdown-artefact, gekoppeld onder de sectie Diagram als `Stack: …`. Het Mermaid-blok blijft de SSOT.
- Alleen HTML. De PNG- en draw.io-uitvoer van upstream en de screenshotcontrole hebben Playwright + Chromium nodig; oma installeert of draait ze nooit.
- De upload naar de upstream-galerij (`share.py`) wordt overgeslagen, tenzij je expliciet vraagt om te publiceren.
- Grenzen: 2 build-pogingen, 5 minuten in totaal; een schone run van `build.py` geldt als acceptatie.

Zeg "archify" in de prompt om de structurele route af te dwingen, of "stack-diagram" / "with logos" om de stack-route af te dwingen.

---

## Foutmodi {#failure-modes}

| Situatie | Resultaat |
|---|---|
| De upstream-skill kan niet worden opgelost (offline, `bunx` ontbreekt, Node/Python ontbreekt) | Mermaid (of de eigenlijke HTML van `/explain`) wordt opgeleverd en de reden van het overslaan of de fout wordt gemeld |
| `validate` van `archify` convergeert nooit | Mermaid blijft het opgeleverde diagram; de laatste `.archify.json` blijft voor een mens liggen; diagnostics worden letterlijk gerapporteerd |
| Chrome ontbreekt voor `visual-check` | Gerapporteerd als `skipped`, nooit als geslaagd |
| `build.py` van `stack-diagram` faalt na 2 pogingen of 5 minuten | Mermaid blijft het opgeleverde diagram; de HTML-bron blijft ernaast liggen en de laatste fout wordt gemeld |

---

## Volgende stappen {#next-steps}

- [Code-uitlegger](./code-explainer.md) — `/explain`, de optionele archify-sidecar en de route `Understand-Anything`
- [`/architecture`-workflow](../core-concepts/workflows.md#architecture) — ADR's en reviews met het Mermaid-blok
- upstream van archify: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- upstream van stack-diagram: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
