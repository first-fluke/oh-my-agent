---
title: "Gids: Inhouds- en onderzoeksworkflows"
sidebar_label: Overzicht
description: Kies het juiste oh-my-agent-pad, met de bijbehorende vereisten, voor PDF-, HWP- en Office-extractie, spraak, wetenschappelijk en webonderzoek, dia's, afbeeldingen, video, code-uitleggers, diagrammen, marktonderzoek, recaps, vertaling en academisch schrijven.
---

# Inhouds- en onderzoeksworkflows {#content-and-research-workflows}

Kies op basis van het artefact dat je nodig hebt en gebruik daarna het kleinste commando of skill-entrypoint dat een controleerbaar resultaat oplevert. Gebruik de gekoppelde gids wanneer een capability een eigen pagina heeft.

| Behoefte | Entry point | Vereisten | Eerste resultaat | Gids |
|---|---|---|---|---|
| Een PDF extraheren | Skill `oma-pdf` of de onderstaande commando's van `uvx opendataloader-pdf` | `uv` (voor `uvx`), Java 11+; Bun voor Koreaanse en Engelse scans | Markdown, tekst, JSON of een kort extractierapport | [hieronder](#extract-pdf-content) |
| HWP-, Word-, Excel- of PowerPoint-bestanden extraheren | Skill `oma-hwp` en `bunx kordoc@latest` | Bun | Markdown of gestructureerde JSON/chunks | [hieronder](#extract-hwp-family-documents) |
| Audio inspreken of transcriberen | `/oma-voice`, `oma voice` | Voicebox-app op `127.0.0.1:17493`, of VoiceStudio op `127.0.0.1:3900` | Audio plus een manifest, of `transcript.md` plus een manifest | [hieronder](#generate-speech-or-transcribe-audio) |
| Papers vinden en valideren | `oma scholar` | geen; optioneel `S2_API_KEY`, `OPENALEX_API_KEY` | Zoekresultaten, een opgehaald sidecar-bestand of een lint-rapport | [hieronder](#search-and-validate-scholarly-material) |
| Het web doorzoeken of een pagina ophalen | Skill `oma-search`, `oma search` | optioneel Chrome, Python `curl_cffi`, `yt-dlp`, `gh` (controleer met `oma search doctor`) | JSON op stdout | [CLI-commando's: search](../cli-interfaces/commands.md#search) |
| Een presentatie bouwen | Skill `oma-slide` en `oma slide` | Chrome, of `OMA_CHROME_PATH` | Gevalideerde HTML-dia's en optionele exports | [hieronder](#slides-and-presentations) |
| Afbeeldingen genereren | Skill `oma-image`, `oma image generate` | een van `POLLINATIONS_API_KEY`, `codex login` of een aangemelde `agy` | Afbeeldingen plus `manifest.json` onder `.agents/results/images/` | [Afbeeldingen genereren](./image-generation.md) |
| Een korte video, uitlegvideo of demovideo maken | `/video`, `oma video` | Node.js 22+, FFmpeg, daarna `oma video doctor --install` | Een runmap onder `.agents/results/videos/`; een MP4 na `oma video render` | [Video genereren](./video-generation.md) |
| Een wijziging of onderwerp op één pagina uitleggen | `/explain`, `oma explain` | git voor de wijzigingsmodus; `gh` voor PR-refs | Zelfstandige HTML onder `.agents/results/explain/` | [Code-uitlegger](./code-explainer.md) |
| Interactieve kennisgraaf van een codebase of wiki | `/explain` (route `understand-anything`) | bestaande `.ua/knowledge-graph.json` voor vragen; Bun (en Node.js 22+) om de plugin te bouwen | Kennisgraaf onder `.ua/`, onboardinggids, diff-overlay of dashboard op `127.0.0.1` | [Code-uitlegger](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Interactief architectuurdiagram | `/architecture` (structurele route) | Node.js 18+ | Mermaid-blok, plus `.archify.html` uit de upstream-skill `archify` | [Diagramengine](./diagram-engine.md) |
| Tech-stack-poster met vendorlogo's | `/architecture` (stack-route) | Python 3.9+, netwerk voor logo's | Mermaid-blok, plus `.stack.html` uit de upstream-skill stack-diagram | [Diagramengine](./diagram-engine.md#stack-posters-stack-diagram) |
| Marktonderzoek in communities | Skill `oma-market`, `oma market` | Python 3.12+ | Een brief onder `.agents/results/market/` | [Marktonderzoek](./market-research.md) |
| Agentgesprekken samenvatten | `/recap`, `oma recap` | geen | Recap-JSON van de CLI; een gedateerde Markdown-recap van `/recap` | [hieronder](#recap-agent-conversations) |
| Producttekst reviewen of herschrijven | `/unslop` | Skill `oma-unslop` | Bevindingen of herschreven tekst | [Tekstreview](../core-concepts/workflows.md#unslop) |
| Gelokaliseerde tekst vertalen of reviewen | Skill `oma-translation` | geen | Tekst in de doeltaal of een review met onderbouwd bewijs | [hieronder](#translate-or-review-localized-content) |
| Academische tekst opstellen of auditen | Skill `oma-academic-writing` | geen | Concept, revisie of compliance-rapport met een Claim-Evidence Map | [hieronder](#draft-or-audit-academic-writing) |

De `oma`-commandonamen op deze pagina zijn geregistreerde publieke commando's. `uvx`, `bunx` en `bun` zijn externe conversietools die door hun eigen skills worden gedocumenteerd. De overige [skills](../getting-started/glossary.md#skill) zijn entrypoints in natuurlijke taal of slash-commando's; er is geen zelfstandig commando `oma pdf`, `oma hwp`, `oma translation` of `oma academic-writing`.

## PDF-inhoud extraheren {#extract-pdf-content}

Gebruik de skill `oma-pdf` wanneer de invoer een PDF is en de uitvoer leesbare structuur nodig heeft voor een persoon, een LLM of een retrieval-pipeline. De skill onderzoekt eerst de tekstlaag en kiest daarna standaard- of getagde extractie, of een OCR-route voor een scan.

Voer voor een snelle controle van de tekstlaag een klein paginabereik uit zonder een uitvoerbestand te maken:

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Gebruik voor Markdown-extractie:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Kies voor grote documenten een paginabereik met `--pages`. Als de tekstlaag leesbaar is, blijf je bij standaardextractie. Als er getagde structuur aanwezig is maar de leesvolgorde slecht is, probeer je opnieuw met `--use-struct-tree`; probeer voor kapotte tabellen kordoc (`--ocr-mode off`), `--table-method cluster` of `--markdown-with-html` voordat je naar OCR overschakelt.

Zonder Java of `uv` kun je een PDF met tekst toch met kordoc converteren. Daarbij kunnen koppen verloren gaan en kan de tekstvolgorde op pagina's met meerdere kolommen en kaders door elkaar raken, dus gebruik de Java-route als dat kan. Houd `--ocr-mode off` erbij: als het OCR-model is gedownload, leest de standaardinstelling ook afbeeldingen en kan het 100 seconden duren in plaats van 1,5.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

Controleer bij een gescande of op afbeeldingen gebaseerde PDF eerst de taal. kordoc leest Koreaanse en Engelse scans zonder server. Bij andere schriften geeft het onzin terug en eindigt het toch succesvol. Koreaanse tekst verliest veel spaties tussen woorden.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Start voor elk ander schrift, of voor formules en beeldbeschrijvingen, eerst de hybride server en voer daarna de hybride converter uit:

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

Definieer in een tweede terminal de uitvoermap en voer de converter uit:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

Het geslaagde artefact is het Markdown- of tekstbestand in de gekozen map, samen met het aantal pagina's en eventuele kwaliteitsnotities. Voor versleutelde PDF's heb je een ontgrendelde kopie of een wachtwoord nodig. Grote bestanden kunnen afzonderlijke paginabereiken en uitvoermappen vereisen, zodat herhaalde runs niet dezelfde basename overschrijven. Behandel OCR-gissingen niet als bronfeiten; rapporteer onzekere of ontbrekende tabellen.

## HWP- en Office-documenten extraheren {#extract-hwp-family-documents}

Gebruik `oma-hwp` voor `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` en `.pptx`. De skill voert `kordoc` via Bun uit en schrijft elke tabel als GFM-pipetabel. Hij leest deze bestanden en maakt of bewerkt ze niet; een PPTX die een deck moet worden hoort bij `oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Gebruik voor een batch een expliciete uitvoermap:

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

De standaarduitvoer is Markdown. Gebruik voor een gestructureerde AST `bunx kordoc@latest "<input.hwp>" --format json`; gebruik voor retrievalgerichte chunks `--format chunks`. De conversieopties `--dedupe-headers`, `--keep-empty-cols` en `--inline-images` sturen veelvoorkomende gevallen van tabellen en afbeeldingen. Controleer koppen, geneste of samengevoegde tabellen, lijsten, afbeeldingen, voetnoten en links in het resultaat voordat je het aan een andere skill doorgeeft.

`bun` en `bunx` zijn vereisten; de eerste uitvoering installeert ongeveer 400 MB. Lege uitvoer kan betekenen dat de inhoud alleen uit gescande afbeeldingen bestaat; voer de opdracht dan opnieuw uit met `--ocr-mode on`. OCR voor Koreaans en Engels is ingebouwd en downloadt bij het eerste gebruik een model van ongeveer 18 MB. Geef bij een HWP-document met een wachtwoord dat wachtwoord door in `KORDOC_PASSWORD`; een vergrendeld Office-bestand kan niet worden geopend. Door DRM beperkte inhoud kan onvolledig blijven. PDF-invoer hoort bij `oma-pdf`.

## Spraak genereren of audio transcriberen {#generate-speech-or-transcribe-audio}

`oma voice` maakt van tekst een WAV-bestand en van een audiobestand een transcript, met een lokale Voicebox-app of een VoiceStudio-backend:

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

In een agent kiest `/oma-voice` de stem, vraagt wat er gevraagd moet worden en voert deze commando's uit:

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

Voor spraak is een stemprofiel nodig; voor transcriptie niet. Voicebox splitst lange teksten zelf, dus tot 50.000 tekens kunnen ongewijzigd worden verstuurd. Een audiobestand wordt gemaakt zonder het af te spelen; alleen een notificatie wordt hardop uitgesproken. Transcriptie accepteert audio tot 30 minuten. Beide commando's schrijven een manifest en zetten het resultaat zonder `--output-file` onder `.agents/results/voice/`; de opties staan bij [`oma voice`](../cli-interfaces/commands.md#voice). De notificatiemodus blijft normaal in Voicebox Captures en schrijft geen lokaal audiobestand.

Notificaties en nieuwe stemmen gebruiken het lokale MCP-endpoint van Voicebox, `http://127.0.0.1:17493/mcp`. Bij het eerste gebruik wordt Voicebox bij de agent geregistreerd; de Voicebox-desktopapp levert de stemprofielen. De skill ontdekt de werkelijke MCP-toolnamen met `tools/list` en gebruikt daarna `voicebox_speak` en `voicebox_list_profiles`. Is er geen profiel, maak er dan een in Voicebox of laat de agent er een ontwerpen (een stem klonen vraagt toestemming van de eigenaar). Is de server niet beschikbaar, controleer dan het lokale health-endpoint en herstart Voicebox voordat je het opnieuw probeert.

Wil je in plaats daarvan [VoiceStudio](https://github.com/debpalash/VoiceStudio) gebruiken, zet dan `voice.backend` in `.agents/oma-config.yaml` op `voicestudio`, of laat het op `auto` staan om VoiceStudio te gebruiken wanneer Voicebox niet draait. De skill laadt de upstream-skill `voicestudio`, gebruikt VoiceStudio-profiel-ID's en vraagt toestemming voordat hij een stem kloont of ontwerpt of een model downloadt. De vertelling van `oma video` volgt dezelfde instelling.

## Wetenschappelijke literatuur zoeken en valideren {#search-and-validate-scholarly-material}

Gebruik de CLI `oma scholar` voor Knows-sidecars en paper-metadata. Search en resolve zijn discovery-bewerkingen; `get` haalt een record of geselecteerde sectie op; `lint` is de gate voor delen.

```bash
oma scholar search "vision language action" --limit 10
oma scholar search --year-min 2024 "vision language action"
oma scholar resolve "Attention Is All You Need"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
oma scholar lint --lenient paper.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml
```

`search` bevraagt Knows en OpenAlex tegelijk, en Semantic Scholar wanneer OpenAlex niets vindt. Met `--section` kun je `statements`, `evidence`, `relations`, `artifacts` of `citation` opvragen. Gebruik `--lenient` wanneer tijdens lokale samenstelling dangling cross-record-references worden verwacht; gebruik `--fail-on-warning` voor een strikte CI-gate. Een zoekresultaat of opgehaald sidecar is bewijs voor discovery, geen claim dat de paper elke conclusie ondersteunt. Genereer of herzie een sidecar in de agent en voer daarna `oma scholar lint` uit voordat je het deelt. `cite` drukt voor een DOI of `arXiv:<id>` een BibTeX-, APA- of IEEE-referentie (`--style`) af uit het record van de DOI-registratie; een veld dat daar ontbreekt, wordt weggelaten.

Als een remote service een time-out geeft, probeer dan een bredere query of laat de fallback van de CLI zijn werk doen; `--always-fallback` bevraagt Semantic Scholar ook wanneer OpenAlex resultaten heeft. Een 429 van Semantic Scholar kan een limiet van de anonieme pool zijn; probeer later opnieuw, of stel `S2_API_KEY` in. Zonder sleutel staat OpenAlex ongeveer 100 zoekopdrachten per dag toe, gedeeld met iedereen op je IP-adres; een gratis `OPENALEX_API_KEY` geeft je er 1.000 voor jezelf. Als een sidecar een fout in de provenance-enum heeft, gebruik je `tool`, `person` of `org`; als er waarschuwingen over relation density overblijven, voeg je alleen ondersteunde bewijsrelaties toe waar de bron die ondersteunt.

## Dia's en presentaties {#slides-and-presentations}

Gebruik `oma-slide` wanneer het resultaat een presentatie met een vaste afmeting is. De authoring-skill schrijft HTML-fragmenten op 1920×1080; de CLI valideert de geometrie, bundelt het deck en exporteert het.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Exporteer pas na validatie:

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Gebruik `--slide <file>` voor een controle van één dia en `--report-file <path>` met JSON-uitvoer wanneer een ander proces de bevindingen nodig heeft. `slide import pptx <file>` start een importworkflow; `slide asset fetch-video <url>` downloadt een video-asset; `slide style list|preview|get <slug>` inspecteert stijlen. Validatie en export vereisen Chrome/puppeteer; stel `OMA_CHROME_PATH` in wanneer het uitvoerbare bestand niet wordt gevonden. Als validatie na drie automatische herstelrondes niet convergeert, gebruik je de gemelde geometriebevindingen om het betrokken fragment aan te passen.

In een PPTX staat de tekst in tekstvakken boven een afbeelding van elke dia, zodat je hem kunt bewerken. Een tekst blijft in de afbeelding wanneer een tekstvak er niet uit zou zien als de dia: gedraaide, afgesneden, bedekte of uitgevulde tekst, tekst met schaduw of kleurverloop, tekst van rechts naar links en tekst in SVG, canvas of CSS-`content`. Vormen, grafieken en lijsttekens horen altijd bij de afbeelding. De export meldt hoeveel teksten je kunt bewerken, hoeveel er in de afbeelding zijn gebleven en welke lettertypen ze gebruiken. Een computer zonder die lettertypen toont een ander lettertype, waardoor regels langer worden of elders afbreken. Installeer de lettertypen daar, of exporteer met `--pictures-only`; dan blijft alle tekst in de afbeeldingen.

### Bewerkbare PowerPoint (native-pptx-route) {#editable-powerpoint-native-pptx-route}

Wanneer het resultaat een bewerkbaar PowerPoint-bestand moet zijn, schakelt `oma-slide` over naar de route `native-pptx`. Dezelfde route vult of bewerkt een bestaande PPTX met behoud van het ontwerp, maakt van een PDF, DOCX, XLSX of URL een deck, bouwt een herbruikbaar merk-, stijl-, layout- of deck-sjabloon, en levert een PPTX of MP4 met vertelling. Web-, geanimeerde en Canva-decks blijven op de HTML-route hierboven.

De route voert de upstream-skill [ppt-master](https://github.com/hugohe3/ppt-master) uit (MIT, door Hugo He) zonder die te wijzigen. `oma-slide` gebruikt de kopie die voor je runtime is geïnstalleerd; anders laadt het voor de taak [de versie die OMA heeft beoordeeld](../core-concepts/skills.md#skills-from-other-repositories).

ppt-master schrijft SVG-pagina's en exporteert native DrawingML-vormen, tekstvakken, grafieken en tabellen, zodat de PPTX in de map `exports/` van het project terechtkomt onder `.agents/results/slides/<session-id>/`. De Python-scripts hebben de pakketten in `requirements.txt` van de skill nodig; `oma-slide` vraagt toestemming voordat het die in een `uv`-virtual environment installeert. Als je weigert, biedt het in plaats daarvan de HTML-route aan. AI-afbeeldingen op deze route worden gegenereerd met `oma-image`, en de eigen gates en het bevestigingsscherm van ppt-master bepalen de rest van de flow.

## Agentgesprekken samenvatten {#recap-agent-conversations}

Gebruik `/recap` (of vraag de agent om een recap) voor evidence-based samenvattingen van werk; dat voert `oma recap` uit om de geschiedenis te verzamelen. Een kalenderdatum en een voortschrijdend venster zijn verschillende invoeren:

```bash
# A calendar day
oma recap --date "$(date +%F)" --json

# A week or any range of days, both ends included
oma recap --since 2026-12-21 --until 2026-12-25 --json

# A rolling 24-hour window ending now
oma recap --json

# A rolling multi-day window, capped at 30 days
oma recap --window 7d --tool claude,codex --json
```

Deze commando's printen de verzamelde geschiedenis (standaard als terminaltekst, als JSON met `--json` of als Mermaid-ganttdiagram met `--mermaid`), en `--graph` opent in plaats daarvan een interactieve grafiek in de browser; de CLI zelf schrijft geen bestand. `/recap` slaat de Markdown-recap op onder `.agents/results/recap/`, normaal als `{date}.md` voor een dagelijkse recap of `{start-date}~{end-date}.md` voor een periode. De recap groepeert op werk, markeert gevraagd en lopend werk afzonderlijk van afgerond werk en registreert ontbrekende toolgeschiedenis. Gebruik `--top` of `--sort` wanneer het rapport een smallere scope nodig heeft. Als de CLI niet beschikbaar is, kan de skill de gedocumenteerde fallback voor de Claude-geschiedenis gebruiken, maar de beperktere brondekking moet worden vermeld.

Gebruik `oma retro` voor een gitgebaseerde engineering-retrospective. Die beantwoordt een andere vraag dan een conversation recap en kan aangrenzende perioden vergelijken met `--compare`.

## Gelokaliseerde inhoud vertalen of reviewen {#translate-or-review-localized-content}

Gebruik `oma-translation` voor UI-strings, documentatie, rapporten, marketingtekst of academische tekst. Roep de skill aan in natuurlijke taal of met het skill-entrypoint `/oma-translation`; er is geen publiek commando `oma translation`.

Geef de skill de bron, doellocale, het contenttype en aan of het om vertaling, review of synchronisatie met bronwijzigingen gaat. De skill laadt één passend taalprofiel uit de skillresources wanneer dat beschikbaar is, bewaart placeholders, links, Markdown-structuur en beschermde syntax en volgt de siblingvertalingen en glossary. Voor een lange pagina of review past de skill ook de vertaalrubric toe. Als er geen doelprofiel is, gebruikt de skill de gedeelde regels en meldt hij die beperking één keer.

Voor documentatie vertaal je de stabiele Engelse pagina nadat anchors en commandovoorbeelden zijn vastgesteld. Houd CLI-namen, vlaggen, paden, omgevingsvariabelen en codeblokken exact; vertaal de omliggende uitleg en controleer de structuur van de doelpagina met de Engelse versie. Een onduidelijke bronbetekenis moet je markeren, niet stilzwijgend raden.

## Academische tekst opstellen of auditen {#draft-or-audit-academic-writing}

Gebruik `oma-academic-writing` voor essays, rapporten, literatuuroverzichten, analyses, executive summaries, conclusies en revisies, geschreven in de taal waarin ze worden ingeleverd. Kies één modus en geef de rubric of bronbeperkingen mee:

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` levert proza, Writing Notes en een Claim-Evidence Map op. `revise` levert oorspronkelijke en herziene blokken plus concrete wijzigingen op. `review` retourneert PASS/FAIL-bevindingen over zinsstructuur, werkwoorden, hedging, specificiteit, anti-AI-patronen, alineaduidelijkheid, ritme en claim-evidence-alignment. De skill leest een bestaande draft volledig tijdens revise/review, verzwakt of verwijdert onbewezen claims en schrijft in de taal waarin het werk wordt ingeleverd.

Gebruik `oma scholar` voor bronontdekking en sidecar-bewijs voordat je schrijft. Als een citaat of rubric ontbreekt, markeer de claim als pending of vraag naar de ontbrekende beperking; vul het gat niet met een verzonnen bron. Geef de tekst terug met de evidence map of het auditrapport, zodat lezers de claims kunnen nagaan.

## Herstelchecklist {#recovery-checklist}

| Situatie | Volgende actie |
|---|---|
| Uitvoer is leeg of structureel verminkt | Controleer het invoertype en kies voor PDF's de getagde, tabel- of OCR-modus; controleer bij HWP- en Office-bestanden of Bun werkt en verwerk pagina's die alleen uit afbeeldingen bestaan opnieuw met `--ocr-mode on`. |
| Een lokale skill kan geen verbinding maken | Controleer de lokale service of CLI van de eigenaar (`Voicebox`, `Chrome`, `uvx`, `bunx`) voordat je het contentverzoek wijzigt. |
| Een onderzoeksresultaat is mager | Maak de query breder, inspecteer de fallback-/bronstatus en bewaar de onzekerheid in het rapport. |
| Een slide-export faalt | Voer `oma slide validate --workspace <dir> --output json` uit, herstel geometrie- of fontbevindingen en exporteer daarna opnieuw. |
| Een recap overdrijft de voltooiing | Controleer receipts en artefacten opnieuw; een prompt of toolaanroep alleen is geen bewijs van voltooiing. |
| Een vertaling verandert codesyntax | Herstel beschermde namen en voer de structuurcontroles opnieuw uit voordat je de prozakwaliteit reviewt. |
| Academische tekst bevat onbewezen claims | Verwijder of nuanceer de claim, voeg bewijs toe via het scholar-pad en voer de Claim-Evidence Map opnieuw uit. |

## Volgende stappen {#next-steps}

- [Afbeeldingen genereren](./image-generation.md), [Video genereren](./video-generation.md), [Code-uitlegger](./code-explainer.md), [Diagramengine](./diagram-engine.md) en [Marktonderzoek](./market-research.md) — de gidsen voor de capabilities in de tabel hierboven
- [CLI-commando's](../cli-interfaces/commands.md) en [CLI-opties](../cli-interfaces/options.md) — de volledige geregistreerde CLI-paden en option aliases
- [Configuratiereferentie](./configuration-reference.md) — de configuratiesecties `pdf`, `hwp`, `voice` en `scholar`
