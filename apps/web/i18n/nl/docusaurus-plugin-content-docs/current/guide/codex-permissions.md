---
title: "Gids: Codex-rechten"
sidebar_label: Codex-rechten
description: Waarom agents hun rapporten niet kunnen opslaan in een Codex-sessie die je zelf start, welke instelling dat toestaat en wat die instelling nog meer verandert.
---

# Gids: Codex-rechten

Een agent schrijft zijn rapport naar `.agents/results`, en zijn notities en locks naar `.agents/state`. Codex houdt `.agents` alleen-lezen. In een Codex-sessie die je zelf start, opent alleen een instelling in je eigen Codex-configuratie deze twee mappen. oh-my-agent schrijft die instelling niet, omdat ze Codex in elk project meer rechten geeft.

Agents die oh-my-agent start, bijvoorbeeld met `oma agent spawn`, hebben geen instelling nodig: oh-my-agent opent de twee mappen voor elk van hen.

---

## Wat Codex beschermt

In een project dat je vertrouwt, kunnen agents het project en de tijdelijke mappen wijzigen, en hun commando's hebben geen netwerk. `.agents`, `.codex`, `.git` en `.aws` blijven alleen-lezen, met alles wat erin staat. De Codex-documentatie beschrijft dit onder [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Zonder de instelling gebeurt dit wanneer een agent zijn rapport opslaat:

| Codex-sessie | Resultaat |
|:-------------|:----------|
| Interactief | Codex vraagt het je voordat de agent daar een bestand bewerkt. Een shellcommando dat daar schrijft, wordt geweigerd |
| Zonder vragen: `codex exec` of `approval_policy = "never"` | Het schrijven mislukt, en het rapport staat alleen in het antwoord van de agent |

---

## De instelling

Voeg deze regels toe aan `~/.codex/config.toml`, of aan `$CODEX_HOME/config.toml` als je `CODEX_HOME` instelt. `default_permissions` moet boven de eerste `[table]` van het bestand staan.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

Vanaf de volgende sessie schrijven agents zonder vraag naar de twee mappen. De rest van `.agents` blijft alleen-lezen, net als `.codex`, `.git` en `.aws`. Commando's hebben nog steeds geen netwerk.

Deze regels zijn een [rechtenprofiel](https://learn.chatgpt.com/docs/permissions). Codex noemt profielen bèta: ze kunnen veranderen.

---

## Wat de instelling nog meer verandert

De instelling geldt in elk project, niet alleen in projecten met oh-my-agent:

- **Projecten waarover je nog niet hebt beslist.** Zonder de instelling houdt Codex zo'n project alleen-lezen. Met de instelling kunnen agents het hele project en de tijdelijke mappen wijzigen, behalve de beschermde mappen. De interactieve Codex vraagt eerst of je de map vertrouwt. `codex exec` vraagt niets.
- **Projecten die je hebt gemarkeerd met `trust_level = "untrusted"`.** Codex vraagt nog steeds toestemming voor elk commando. Een commando dat je toestaat, kan dan ook naar de twee mappen schrijven.
- **Je oudere sandbox-instellingen.** Codex gebruikt een profiel of de oudere instellingen, nooit allebei. Verwijder `sandbox_mode` en `[sandbox_workspace_write]` uit je bestand en zet je eigen mappen en netwerktoegang over naar het profiel:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Wanneer de instelling niet werkt

- **Het project kiest de oudere sandbox.** `sandbox_mode` in de `.codex/config.toml` van een vertrouwd project schakelt het profiel uit, en `--sandbox` op de opdrachtregel doet dat ook.
- **Op Linux ontbreekt een map.** Daar opent Codex een map alleen als die bestaat voordat een commando start. `oma install`, `oma update` en `oma link` maken beide mappen in een project aan. Git negeert ze, dus voer na een nieuwe clone `oma link` uit. Heb je alleen een globale installatie, maak ze dan zelf aan: `mkdir -p .agents/results .agents/state`.

`oma doctor` toont een hint zolang een project Codex gebruikt en de twee mappen niet open zijn. De hint verandert het resultaat van het commando niet.

## Zie ook

- [Codex-hookvertrouwen](./codex-hook-trust.md): de andere goedkeuring die Codex van je nodig heeft
- [Resultaten en hervatten](./agent-results-and-resume.md): wat agents in de twee mappen opslaan
