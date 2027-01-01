---
title: Benchmarks
description: Juiste antwoorden, tijd en geheugen van oma-code, Serena en Gortex op 883 vragen over code, plus de MVP-buildproef met 5 Claude Code-harnesses.
---

# Benchmarks

Vijf Claude Code-harnessen bouwden op basis van één ruwe prompt een MVP voor een creatief 3D-leerplatform voor kinderen. Een rubriek met 5 assen beoordeelt de resultaten (functionaliteit, specificatie, visualisatie, engineering en efficiëntie).

**Dit is een proef, geen ranglijst.** De tabel bevat één build per harness, en een nieuwe build kan elke score veranderen. Of oh-my-agent betere resultaten geeft dan kale Claude Code is nog niet gemeten.

> Uitvoeringscondities: `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth via de ingelogde `claude` CLI van de gebruiker (zonder `ANTHROPIC_API_KEY`).


---

## Vergeleken harnessen

| Harness | Mechanisme |
|---|---|
| `vanilla` | Kale Claude Code, zonder plugin of skill (baseline) |
| `oma` | `oh-my-agent` source-seeded (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` via `--plugin-dir` |
| `ecc` | `everything-claude-code` geïnstalleerd in `~/.claude/` |
| `superpowers` | `superpowers` via `--plugin-dir` |


---

## Scores

| Harness | **Totaal** | Func/35 | Spec/15 | Visueel/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Uitvoeringseconomie

| Harness | Beurten | Duur | Kosten | Bestanden (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## Vergelijking landingspagina

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Volledige vergelijkingen per scherm (world builder, AI-paneel, gallery, save→reload state) staan in het [GitHub-benchmarkrapport](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).


---

## Hoe de assen worden berekend

| As | Gewicht | Belangrijkste signalen | Tooling |
|---|---|---|---|
| **Functioneel** | 35 | build-exitcode, opstartende dev-server (HTTP 200 ≤45s), 5 user-journey-checks, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Spec** | 15 | 13 expliciete prompt-deliverables, real-API bonus | LLM-judge met brace-balanced JSON-extractor |
| **Visueel** | 20 | anti-patronen, kindvriendelijke UX, consistentie van designsysteem, toegankelijkheid | LLM-judge over screenshots |
| **Engineering** | 20 | codebreedte, TS strict, max bestandsgrootte + folderdiepte, deferred-stub markers, geen hardcoded keys | statische analyse (jq + grep + find) |
| **Efficiëntie** | 10 | beurten tot voltooiing, wall-clockduur, kosten per bestand | `claude -p` resultaat-JSON |

Spec- en visuele judges draaien 3 keer per harness via `judge-multi.sh` en de scores per item worden gemiddeld over de rondes. De implementatie staat in [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).


---

## Kanttekeningen

1. **superpowers prompt-override** — noodzakelijk om de harness in niet-interactieve modus te laten functioneren (de `<HARD-GATE>` brainstorming-skill blokkeert single-shot-runs). Het resultaat weerspiegelt "wat superpowers kan zodra de gate is omzeild", en is dus geen zuivere appels-met-appels-vergelijking.
2. **Multi-judge averaging op spec + visueel, single-run journey** — journey-judging vereist een live dev-server en blijft daarom single-run. Behandel journey-verschillen onder ~2 punten als ruis. De steekproefomvang is 1 build per harness, en bij oma is dat de laatste van 4: ze scoorden 88.0, 75.5, 77.1 en 80.0 punten en kostten $6.57, $8.19, $6.24 en $4.04. Tussen die builds zijn de skills van oma aangepast, en vóór de laatste beoordeling (80.6) is met de hand een kleurverloop uit de herotitel gehaald.
3. **Kostennormalisatie** — de efficiëntie-as gebruikt kosten per bestand; de absolute kosten ($1.28–$4.04 in de tabel) zijn niet in de score verwerkt.
4. **De lint-punten van oma zijn zonder controle gegeven** — de build heeft een `next lint`-script zonder configuratie, dus lint heeft nooit gedraaid, en de beoordeling geeft dan de volle 5 punten. vanilla, ecc en superpowers kregen 0 omdat hun lint wel draaide en faalde.


---

## Reproduceren

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

De volledige beschrijving per harness, ruwe scores en screenshots staan in [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md). Dat bestand wordt door `build-report.sh` gegenereerd op basis van de `multiaxis/*.json` van elke run en blijft daardoor afgestemd op de nieuwste score-artefacten.

---

## Code-intelligence (`oma-code`)

Dit is een afzonderlijke test. Op 27 december 2026 beantwoordden drie tools dezelfde 883 vragen over negen openbare repositories in TypeScript of JavaScript, Python en Dart: `oma-code 0.3.1`, Serena 2.1.0 en Gortex 0.64.14. Geen enkele tool had eerder een van deze vragen gekregen. Elke tool werd één keer gevraagd en het eerste antwoord telt. Serena kreeg de Python-vragen in twee opstellingen, elk één keer, en de beste telt.

### Juiste antwoorden

| | Gevraagd | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 van 265 |
| **Alles** | **883** | **874** | **869** | **677 van 853** |
| Juist, zonder de 30 vragen die Gortex niet aanbiedt | | 98.9% | 98.4% | 79.4% |
| Juist, wanneer elk soort vraag zo vaak telt als agenten ze stellen | | 99.2% | **99.97%** | 91.6% |
| Fout, of onvolledig zonder dat te melden | | 9 | **7** | 98 |

`oma-code` ligt voor in TypeScript en JavaScript, bij gebruiken en definities, waar het alles goed heeft. Serena heeft alles goed in Python en Dart, en ligt voor wanneer elk soort vraag zo vaak telt als agenten ze stellen. Over alle soorten samen liggen beide zo dicht bij elkaar dat het verschil toeval kan zijn. Van 100 van hun aanroepen zoeken er 89 naar tekst, en daar hebben beide alles goed. 4 vragen naar bestanden op naam en 4 naar fouten, en daar heeft alleen Serena alles goed. De negen foute antwoorden van `oma-code` zijn acht bestandslijsten met enkele bestanden te veel en één fout die de compiler van het project niet meldt. `0.3.2` herstelt de lijsten. `0.3.3` herstelt die fout, die uit een configuratie in een andere map kwam.

### Tijd en geheugen

De mediaan voor één vraag wanneer alles warm is, en tussen haakjes de waarde waar 95 van de 100 onder blijven.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Tekst zoeken | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Bestanden op naam | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Gebruiken van een symbool | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Definitie | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Fouten van een bestand | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` start voor elke vraag een nieuw proces, heeft geen index en houdt tussendoor geen geheugen vast. De andere twee zijn servers met een index. Op drie andere repositories gaf Serena zijn eerste antwoord na 5 tot 22 s en Gortex na 16 tot 47 s wanneer niets was voorbereid, tegenover 0.1 s voor `oma-code 0.3.0`. Aan het einde hielden de servers 0.2 tot 2.8 GB geheugen vast.

### In handen van een agent

Deze vragen laten zien of een antwoord klopt, niet of een agent er beter mee werkt. Een kleine proef op 27 december 2026 keek daarnaar: Claude Code met Sonnet 5.6 deed drie taken in drie openbare projecten, elk twee keer met alleen tekst zoeken, met `oma-code 0.3.1`, met Serena 2.1.0 en met Gortex 0.64.14. Alle 24 runs losten hun taak op, dus de proef zegt niets over welke tool helpt om er meer op te lossen. Ook verlaagde geen enkele tool de prijs van het model. Die prijs hangt af van hoeveel tekst het model tijdens een taak leest en schrijft, niet van hoe snel een tool antwoordt. Vergeleken met alleen tekst zoeken was die prijs 1.12 keer zo hoog met `oma-code`, 1.10 keer met Serena en 1.63 keer met Gortex. Voor `oma-code` en Serena kan dit toeval zijn. Gortex meldde na een wijziging nauwelijks ooit een fout op de Windows-computer van de proef, dus zijn getal kan elders anders uitvallen.

### Wat niet eerlijk of niet zeker is

- Wij hebben de vragen zelf geschreven en de antwoorden zelf beoordeeld. De vragen worden niet gepubliceerd omdat latere versies ze opnieuw krijgen, dus niemand anders kan deze test nu al herhalen.
- Serena en Gortex draaiden in de beste van meerdere gedocumenteerde opstellingen, met hun index klaar en met ruimere tijdslimieten dan een gebruiker heeft. Voor Python kreeg Serena twee opstellingen: met Pyright had het 297 antwoorden goed, met `ty` 287. De soorten vragen komen van agenten die Serena als tool gebruikten.
- De juiste antwoorden voor gebruiken, definities en fouten komen uit dezelfde engines die de tools gebruiken. Pyright, `tsserver` en de Dart-analyseserver, die Serena draait, leverden de eerste lijst. TypeScript 7 en `ty`, die in `oma-code` zitten, controleerden die voor TypeScript en Python. Waar ze verschilden, lazen we de code.
- `oma-code` was hersteld na een eerdere test van hetzelfde soort. Alleen de drie talen die het kent werden bevraagd. De andere twee kennen er veel meer, en kunnen ook bewerken, hernoemen en aanroepen volgen.
- De drie tools werden niet om beurten bevraagd en de computer was met ander werk bezig. Kleine tijdsverschillen betekenen niets.

Alle soorten vragen, de eerdere test en de omstandigheden: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). Wat `oma-code` beantwoordt en hoe je het instelt: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
