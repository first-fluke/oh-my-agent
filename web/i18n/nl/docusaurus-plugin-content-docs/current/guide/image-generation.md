---
title: "Gids: Afbeeldingen genereren"
sidebar_label: Afbeeldingen genereren
description: Complete gids voor het genereren van afbeeldingen met oh-my-agent, met multi-vendor-dispatch via Codex, Pollinations en Antigravity via Gemini Code Assist, plus referentiebeelden, afbeeldingen aanpassen, kostenbeveiliging, uitvoerindeling, probleemoplossing en gedeelde aanroeppatronen.
---

# Afbeeldingen genereren

`oma-image` is de multi-vendor afbeeldingsrouter voor oh-my-agent. De skill genereert afbeeldingen vanuit prompts in natuurlijke taal, verandert één ding in een bestaande afbeelding, stuurt de opdracht naar de vendor-CLI waarvoor je geauthenticeerd bent en schrijft naast de uitvoer een manifest met de invoer en providerkeuzes die nodig zijn om een run te auditen of te herhalen. Live provideruitvoer kan nog steeds variëren.

De skill activeert bij zinnen zoals "generate an image", "create an image", "make a picture", "draw me …" of "image of …", bij een vendornaam (`gpt-image`, `nano-banana`, `pollinations`), of wanneer een andere skill een afbeelding als bijeffect nodig heeft (hero-afbeelding, thumbnail, productfoto).

> **TL;DR** Je hebt een van deze nodig: `POLLINATIONS_API_KEY` (afbeeldingen worden betaald uit je pollen-tegoed), `codex login` (via je ChatGPT-plan) of een aangemelde `agy`. Voer `oma image doctor` uit en daarna `oma image generate "<prompt>"`. Afbeeldingen en `manifest.json` komen terecht in `.agents/results/images/{timestamp}-{shortid}/`.

---

## Wanneer gebruiken

- Afbeeldingen, illustraties, productfoto's, concept art en hero-/landingvisuals genereren
- Dezelfde prompt naast elkaar met meerdere modellen vergelijken (`--vendor all`)
- Eén ding in een bestaande afbeelding veranderen ([`oma image edit`](#editing-a-picture))
- Assets produceren vanuit elke runtime die oma-skills laadt (Claude Code, Codex CLI, Antigravity, Cursor en andere)
- Een andere skill (design, marketing, docs) de imagepipeline als gedeelde infrastructuur laten aanroepen

## Wanneer NIET gebruiken

- Maskers, bijsnijden, compositing of een wijziging waarbij alle andere pixels gelijk moeten blijven (gebruik een beeldbewerker)
- Video's of audio genereren (buiten scope)
- Inline SVG/vectorcompositie vanuit gestructureerde data (gebruik een templatingskill)
- Eenvoudig formaat wijzigen of converteren (gebruik een imagelibrary, geen generatiepipeline)

---

## Vendors in één oogopslag

De skill is CLI-first: wanneer de native CLI van een vendor ruwe afbeeldingsbytes kan teruggeven, heeft het subprocesspad de voorkeur boven een directe API-key.

| Vendor | Strategie | Modellen | Trigger | Kosten |
|---|---|---|---|---|
| `pollinations` | Direct HTTP | `flux` (standaard), `zimage`, `klein`, `kontext`. Alleen met gekochte pollen: `gptimage`, `gptimage-large`, `qwen-image`, `wan-image`, `gpt-image-2` | `POLLINATIONS_API_KEY` ingesteld (gratis registratie via https://enter.pollinations.ai) | Uit je pollen-tegoed (1 pollen = $1). Per afbeelding: `flux` 0.002, `zimage` 0.004, de andere ongeveer 0.005 tot 0.04 |
| `codex` | CLI-first via `codex exec` (ChatGPT OAuth) | Model wordt intern door Codex geselecteerd | `codex login` (geen API-key nodig) | Telt mee voor de gebruikslimieten van je ChatGPT-plan; het Free-plan bevat geen beeldgeneratie in Codex |
| `antigravity` | `agy`-CLI via het Gemini Code Assist-abonnement | Model wordt intern door `agy` geselecteerd | `agy` geïnstalleerd en aangemeld | Geen kosten per afbeelding via Code Assist |

Zo kiest `--vendor` de vendors voor een run:

| `--vendor` | Vendors die draaien | Uitvoermap | Exit 5 wanneer |
|---|---|---|---|
| `auto` (standaard) | de eerste beschikbare vendor in de volgorde `codex`, `antigravity`, `pollinations`; de volgende alleen als die mislukt | `{timestamp}-{shortid}/` | geen enkele vendor gezond is |
| `all` | elke ingeschakelde vendor | `{timestamp}-{shortid}-compare/` wanneer er twee of meer draaien | een aangevraagde vendor niet gezond is |
| `codex`, `pollinations` of `antigravity` | die vendor | `{timestamp}-{shortid}/` | die vendor niet gezond is |

De ingebouwde vendormodus is `auto`: één vendor maakt de afbeelding, en de volgende neemt het alleen over als de eerste mislukt, bijvoorbeeld omdat `agy` niet is aangemeld. Gebruik `--vendor all` om vendors te vergelijken, of stel `image.default_vendor` in `.agents/oma-config.yaml` in om altijd dezelfde te gebruiken. De Pollinations-key is gratis, maar elke afbeelding wordt betaald uit je pollen-tegoed; Codex en Antigravity vereisen elk hun eigen aanmelding. Betaalde schattingen gebruiken nog steeds de kostenbevestigingsbeveiliging.

---

## Snelle start

Controleer vóór de eerste generatie welke provider klaarstaat en authenticeer een van de ondersteunde paden: `oma image doctor` zegt ook per provider wat die kan (referentieafbeeldingen, formaat, keuze van het model) en wat een afbeelding kost; met `--output json` heeft elke provider naast `health` de velden `capabilities` en `cost`.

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

Een geslaagde run in tekstmodus toont voortgang zoals deze (de paden zijn illustratief):

```text
[oma image] using: pollinations
[oma image] pollinations generating... 5s
[oma image] pollinations ok (7.4s) -> /path/to/project/.agents/results/images/20261014-101500-ab12cd/pollinations-flux-ab12cd.jpg
[oma image] manifest: /path/to/project/.agents/results/images/20261014-101500-ab12cd/manifest.json
```

---

## Als skill gebruiken

`oma-image` is een skill die automatisch activeert vanuit natuurlijke taal en ook expliciet kan worden aangeroepen. Er zijn drie ingangspunten.

### 1. Natuurlijke taal (auto-activatie)

Beschrijf in elke runtime die oma-skills laadt (Claude Code, Codex CLI, Antigravity, Cursor en andere) gewoon de gewenste afbeelding. Zinnen zoals "generate an image", "make a picture", "draw me …" of "image of …" activeren de skill; runtimes die skills op hun beschrijving matchen, kunnen hem ook oppikken voor verzoeken als "concept art" of "hero shot".

Je hoeft CLI-vlaggen niet te onthouden. Beschrijf het in gewone taal; de skill vertaalt dit naar de juiste opties:

| Wat je zegt | Wat de skill afleidt |
|---|---|
| "gebruik codex" / "met flux" | `--vendor codex` / `--vendor pollinations` |
| "vergelijk vendors" / "naast elkaar" | `--vendor all` |
| "portret" / "landschap" / "1024×1536" | `--size 1024x1536` / `--size 1536x1024` |
| "hoge kwaliteit" / "kladversie" | `--quality high` / `--quality low` |
| "drie varianten" / "geef me 3" | `-n 3` |
| "opslaan naar ./hero" / "uitvoer naar docs/assets" | `--output-dir <dir>` |
| Bijgevoegde afbeelding + "dezelfde otter bij nacht" | `-r <attached path>` |
| Bijgevoegde afbeelding + "verander het bord in OPEN" | `oma image edit <attached path>` |
| "schat alleen de kosten" / "dry run" | `--dry-run` |

Voorbeelden:

> "Genereer een minimalistische zonsopgang boven bergen voor de hero van de landingspagina, liggend formaat, hoge kwaliteit."
> "Vergelijk een productfoto van een keramische mok bij alle vendors, met drie varianten per vendor."
> "Gebruik codex om een dramatische nachtscène te maken met de otter van deze foto." (met een bijgevoegde referentie)

De agent [werkt de briefing uit](#clarification-protocol), vult ontbrekende onderdelen aan met standaardwaarden en roept `oma image generate` aan met de afgeleide vlaggen. Gebruik het slashcommando wanneer je expliciete controle over de exacte flagwaarden wilt.

### 2. Expliciet slashcommando

```text
/oma-image a red apple on white background
/oma-image --vendor all --size 1536x1024 jeju coastline at sunset
/oma-image -n 3 --quality high --output-dir ./hero "minimalist dashboard hero illustration"
```

Elke CLI-vlag (`--vendor`, `-n`, `--size`, `-r`, `--dry-run` enzovoort) werkt in het slashcommando en wordt doorgestuurd naar dezelfde pipeline als `oma image generate`.

### 3. Vanuit een andere skill (gedeelde infrastructuur)

Andere skills (design, marketing, docs) roepen de pipeline als gedeelde infrastructuur aan met JSON-uitvoer:

```bash
oma image generate "<prompt>" --output json
```

Met `--output json` is stdout één JSON-object `{exitCode, manifestPath, runs}`; elk item in `runs` meldt de vendor, de status en de uitvoerbestanden. Lees `manifestPath` voor het volledige record. `--dry-run` drukt vóór het plan de tekstheader `[oma image] dry-run plan:` af, dus sla die regel over wanneer je de uitvoer parset.

---

## CLI-referentie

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

### Belangrijke vlaggen

| Vlag | Doel |
|---|---|
| `--vendor <name>` | `auto`, `pollinations`, `codex`, `antigravity` of `all`. Met `all` moet elke aangevraagde vendor gezond zijn (strikt). Standaard: `image.default_vendor`, anders `auto`. |
| `-n, --count <n>` | Aantal afbeeldingen per vendor, 1–5 (begrensde wandeltijd). Standaard 1. |
| `--size <size>` | `WxH` waarbij elke zijde een veelvoud van 16 tussen 16 en 3840 is en de beeldverhouding tussen 1:3 en 3:1 ligt (bijvoorbeeld `512x512`, `1024x1024`, `1024x1536`, `1536x1024`), of `auto`. Standaard `1024x1024`. |
| `--quality <level>` | `low`, `medium`, `high` of `auto` (standaard). |
| `--output-dir <dir>` | Uitvoermap; bestanden komen er rechtstreeks in. Standaard `.agents/results/images/{timestamp}-{shortid}/`. Paden buiten `$PWD` vereisen `--allow-external-output`. |
| `--allow-external-output` | Staat een uitvoermap buiten `$PWD` toe. |
| `--model <name>` | Model van de vendor `pollinations`, bijvoorbeeld `--vendor pollinations --model zimage`. `codex` en `antigravity` kiezen hun model zelf en negeren dit. |
| `-r, --reference <path>` | Referentieafbeeldingen (PNG/JPEG/GIF/WebP, elk ≤ 5 MB). Herhaalbaar of kommagescheiden. `codex` neemt er hoogstens 5, `antigravity` hoogstens 3, `pollinations` geen. |
| `-y, --yes` | Slaat de kostenbevestiging over voor runs met een schatting van ≥ `$0.20`. Ook via `OMA_IMAGE_YES=1`. |
| `--no-prompt-in-manifest` | Slaat de SHA-256 van de prompt op in plaats van de ruwe tekst in `manifest.json`. |
| `--dry-run` | Toont het plan en de kostenraming zonder uitgaven. |
| `--output text\|json` | Uitvoerformaat van de CLI. JSON is de integratie-interface voor andere skills. |
| `--timeout <duration>` | Timeout per afbeelding. Standaard 180 seconden. |

---

## Referentiebeelden

Voeg referentieafbeeldingen toe om stijl, identiteit van het onderwerp of compositie te sturen. Een bij naam gevraagde provider die er minder of geen aanneemt, wordt geweigerd met exitcode 4; `--vendor auto` slaat hem over.

```bash
oma image generate -r ~/Downloads/otter.jpeg "same otter in dramatic lighting" --vendor codex
oma image generate -r a.png -r b.png "blend these styles" --vendor antigravity
oma image generate -r a.png,b.png "blend these styles" --vendor antigravity
```

| Vendor | Ondersteuning voor referenties | Hoe |
|---|---|---|
| `codex` | Hoogstens 5 | Geeft `-i <path>` door aan `codex exec` |
| `antigravity` | Hoogstens 3 | Kopieert referenties naar een directory per run en geeft `agy` er toegang toe |
| `pollinations` | Nee | Afgewezen met exitcode 4 (vereist hosting via een URL) |

### Waar bijgevoegde afbeeldingen staan

- **Claude Code:** `~/.claude/image-cache/<session>/N.png`, in systeemberichten getoond als `[Image: source: <path>]`. Sessiespecifiek; kopieer het bestand naar een duurzame locatie als je het opnieuw wilt gebruiken.
- **Antigravity:** uploadmap van de workspace (de IDE toont het exacte pad).
- **Codex CLI als host:** moet expliciet worden doorgegeven; bijlagen uit het gesprek worden niet doorgestuurd.

Wanneer de gebruiker een afbeelding bijvoegt en op basis daarvan om een nieuwe vraagt, **moet** de aanroepende agent deze doorgeven met `--reference <path>` in plaats van de afbeelding in proza te beschrijven; moet de afbeelding zelf veranderen, dan geeft de agent het pad aan `oma image edit`. Als de lokale CLI `--reference` nog niet ondersteunt, voer je `oma update` uit en probeer je opnieuw.

---

## Een afbeelding aanpassen {#editing-a-picture}

`oma image edit` verandert één ding in een afbeelding die je hebt. `codex` en `antigravity` kunnen dat; `pollinations` kan het niet en wordt met exitcode 4 geweigerd voordat er iets draait.

```bash
oma image edit cup.png "make only the background light gray, keep the cup" --output-dir out
oma image edit banner.png "change 40% to 60%" --vendor antigravity
```

Het resultaat wordt opgeslagen als `<name>-edit.<ext>` (daarna `-edit-2`, enzovoort) met `manifest.json` ernaast. Het origineel en de bestanden die er al stonden, blijven zoals ze zijn. Het commando toont grootte en formaat van het resultaat en het origineel, en wat er naast jouw wijziging verschilt; met `--output json` zijn dat de velden `source`, `result` en `differences`.

De vendor tekent de hele afbeelding opnieuw op basis van de jouwe. In proeven met getekende posters en een stilleven bleven indeling, voorwerpen en tekst behouden, terwijl kleuren en fijne korrel iets verschoven. Grootte en formaat kiest de vendor: Codex gaf PNG-bestanden van ongeveer 1,6 megapixel terug en Antigravity JPEG-bestanden van ongeveer 1 megapixel, dus een grote foto komt kleiner terug. Gezichten en meerdere wijzigingen tegelijk zijn niet geprobeerd. Vergelijk de twee afbeeldingen voordat je het resultaat gebruikt.

`--vendor auto` neemt `codex`, daarna `antigravity`. `--vendor all` wordt geweigerd, omdat één vendor een wijziging maakt; is `all` je standaardvendor, dan werkt `edit` zoals `auto`. De overige opties zijn die van `generate`.

---

## Uitvoerindeling

Standaard schrijft elke run naar een map met timestamp en hash-suffix onder `.agents/results/images/`; met `--output-dir` komen de bestanden rechtstreeks in die directory:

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

`manifest.json` registreert vendor, model, prompt (of de SHA-256 ervan), formaat, kwaliteit en kosten, zodat het verzoek kan worden geaudit en herhaald. Het dwingt geen identieke pixels af bij een live provider. Voor Pollinations legt het ook de seed van elke afbeelding vast. Een run vervangt er nooit een: in een map die al een `manifest.json` heeft, zoals de `public/` van een webapp, schrijft hij `manifest-2.json`, `manifest-3.json`, enzovoort, en toont hij het pad.

---

## Kosten, veiligheid en annuleren

1. **Kostenbeveiliging:** runs met een schatting van ≥ `$0.20` vragen om bevestiging; zonder interactieve terminal stopt de run met exitcode 1 en een melding die `--yes` noemt. Omzeil dit met `-y` of `OMA_IMAGE_YES=1`. Bij `auto` telt de duurste beschikbare vendor, omdat elk van hen de afbeelding uiteindelijk kan maken.
2. **Padveiligheid:** uitvoerpaden buiten `$PWD` vereisen `--allow-external-output` om onverwachte schrijfacties te voorkomen.
3. **Annuleerbaar:** `Ctrl+C` (SIGINT/SIGTERM) breekt elke lopende provideraanroep en de orchestrator samen af.
4. **Stabiele runregistratie**: naast de afbeeldingen wordt altijd een manifest geschreven, en nooit over een bestaand bestand heen.
5. **Maximaal `n` = 5:** een begrenzing van de wandeltijd, geen quotum.
6. **Exitcodes:** gelijk aan `oma search fetch`: `0` ok, `1` algemeen, `2` safety, `3` niet gevonden, `4` ongeldige invoer, `5` auth vereist, `6` timeout.

---

## Hoe de agent een briefing uitwerkt {#clarification-protocol}

De agent gebruikt wat je zei en vult ontbrekende onderdelen aan met redelijke creatieve standaardwaarden voor setting, stijl, belichting en beeldverhouding. Hij stelt alleen een vraag wanneer een ontbrekende keuze het resultaat wezenlijk zou veranderen, en wacht niet op goedkeuring van een uitgebreide prompt zodra je om generatie hebt gevraagd. Expliciete formuleringen, tekst op de afbeelding en de bedoeling van referenties blijven zoals opgegeven.

| Wat je zegt | Wat er gebeurt |
|---|---|
| "een rode appel" | Wordt direct gegenereerd; de agent vult setting, stijl, belichting en formaat aan |
| "een rode appel als flat vector-icoon, 512x512" | Je stijl en formaat worden gebruikt zoals opgegeven |
| "iets voor de homepage" | Eén vraag over het onderwerp, omdat dat het resultaat verandert |

Wil je precies zien wat naar de provider is gestuurd, controleer dan het veld `prompt` in `manifest.json` (opgeslagen als SHA-256 met `--no-prompt-in-manifest`).

---

## Configuratie

- **Projectconfiguratie:** de sectie `image:` van `.agents/oma-config.yaml`. Meegeleverde standaarden staan in de CLI, dus schrijf alleen de sleutels die je wijzigt.
- **Omgevingsvariabelen:**
  - `OMA_IMAGE_DEFAULT_VENDOR`: overschrijft `image.default_vendor` van de projectconfiguratie; `--vendor` gaat voor beide
  - `OMA_IMAGE_DEFAULT_OUT`: overschrijft de standaarduitvoermap
  - `OMA_IMAGE_YES`: `1` om kostenbevestiging over te slaan
  - `POLLINATIONS_API_KEY`: vereist voor de Pollinations-vendor (gratis registratie)

---

## Probleemoplossing

| Symptoom | Waarschijnlijke oorzaak | Oplossing |
|---|---|---|
| Exitcode `5` (auth vereist) | De geselecteerde vendor is niet geauthenticeerd | Voer `oma image doctor` uit om te zien welke vendor login nodig heeft. Voer daarna `codex login` uit, meld je aan bij `agy` of stel `POLLINATIONS_API_KEY` in. |
| Exitcode `4` op `--reference` | Meer afbeeldingen dan de provider aanneemt (`pollinations` neemt er geen), of bestand is te groot/verkeerd formaat | Voeg minder afbeeldingen toe of schakel over naar `--vendor codex`. Elke referentie moet ≤ 5 MB zijn en PNG/JPEG/GIF/WebP. |
| `--reference` wordt niet herkend | Lokale CLI is verouderd | Voer `oma update` uit en probeer opnieuw. Val niet terug op een beschrijving in proza. |
| Kostenbevestiging blokkeert automatisering | Run wordt geschat op ≥ `$0.20` | Geef `-y` door of stel `OMA_IMAGE_YES=1` in. Of gebruik een goedkopere vendor: `flux` bij `pollinations` kost 0.002 pollen per afbeelding. |
| `--vendor all` breekt direct af | Een van de aangevraagde vendors is niet gezond (strikte modus) | Installeer of meld je aan bij de ontbrekende vendor, of kies een specifieke `--vendor`. |
| Uitvoer staat in een onverwachte directory | Standaard is `.agents/results/images/{timestamp}-{shortid}/` | Geef `--output-dir <dir>` door. Paden buiten `$PWD` vereisen `--allow-external-output`. |
| `--out path "…" is outside $PWD. Use --allow-external-out to override.` (exit 1) | `--output-dir` wijst naar een locatie buiten het project | Voer opnieuw uit met `--allow-external-output` (de melding toont nog de oude flagnaam), of kies een directory binnen het project. |
| Er draaiden meerdere vendors en de map eindigt op `-compare` | `--vendor all`, of `all` is ingesteld als standaardvendor | Geef één `--vendor` mee om één vendor te draaien. |
| Antigravity mislukt nadat de health check slaagde | `agy --version` bewijst installatie, geen aanmelding | Meld je aan bij Gemini Code Assist en probeer opnieuw met `oma image doctor` en `--vendor antigravity`. |

---

## Volgende stappen

- [Video genereren](./video-generation.md): `oma-video` hergebruikt `oma-image` als visuele provider
- [Inhouds- en onderzoeksworkflows](./content-and-research.md): andere contentmogelijkheden en hun vereisten
- [Skills](../core-concepts/skills.md): de two-layer skillarchitectuur achter `oma-image`
- [CLI-commando's: image](../cli-interfaces/commands.md#image): volledige referentie voor het commando `oma image`
- [CLI Options](../cli-interfaces/options.md): matrix met globale opties
