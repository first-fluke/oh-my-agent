---
title: Belangrijke standaardinstellingen
description: De standaardinstellingen van oh-my-agent die routing, modelselectie, providers, updates, telemetrie, browser-MCP, code-intelligence en workflowherstel beïnvloeden.
---

# Belangrijke standaardinstellingen

Deze standaardinstellingen gelden voor de geïnstalleerde OMA-runtime. Eén skill laden met
`skills use` levert instructies, zonder projecthooks, providers of services te configureren.
Begin bij [Een setup kiezen](./choose-setup.md) om dat taakpad of een runtime-installatie te kiezen.

De standaardinstellingen maken een eerste project bruikbaar en houden configuratie van de gebruiker stabiel. Ze worden tijdens runtime bepaald, waardoor een ontbrekende sleutel anders kan werken dan een expliciete lege waarde. Begin hier als de harness werkt, maar zich anders gedraagt dan je verwacht.

## Standaardinstellingen die de eerste run beïnvloeden

| Onderdeel | Standaard | Gevolg | Overschrijven |
|---|---|---|---|
| Antwoordtaal | Opgeslagen taal, anders de systeemtaal; fallback `en` | De installatie detecteert de taal zonder te vragen. Regionale locales worden gekoppeld aan een ondersteunde basistaal, zoals `ko_KR.UTF-8` → `ko`; niet-ondersteunde locales gebruiken `en`. De taal van de prompt van de gebruiker heeft voorrang op deze instelling. | `language` in `.agents/oma-config.yaml` |
| Modelrouting ([modelpreset](./glossary.md#model-preset)) | `auto` | De native agentconfiguratie van de huidige runtime wordt gebruikt. Onbekende runtimes vallen terug op `agents.default.cli` wanneer die is ingesteld. | `model_preset`, `agents.default.cli` of `agents.<id>` |
| Skillinhoud ([skillpreset](./glossary.md#skill-preset)) | Interactieve selectie; `all` bij een onbeheerde setup, tenzij `--preset` is opgegeven | Een preset selecteert skills. Gedeelde bestanden, alle workflow- en agentdefinities, hooks en de providerconfiguratie blijven onderdeel van de runtime-installatie; andere bestaande skills blijven behouden. | `oma install --preset <name>`; zie [presetgrenzen](./installation.md#presets) |
| Code-intelligence ([capability-provider](./glossary.md#capability-provider)) | `oma-code` | Installatie en update halen `oma-code` op en voegen het toe aan de MCP-configuratie van elke host. Symbolen, gebruik en fouten werken voor TypeScript, JavaScript, Python en Dart; voor andere talen zijn er tekstzoeken en bestandslijsten. | `providers.code_intelligence: gortex` of `providers.code_intelligence: serena` |
| Code-search guard | `block` | Zolang een code-intelligenceprovider is geconfigureerd, weigert een PreToolUse-hook de native `Grep`/`Glob` en recursief zoeken via de shell (`rg`, `grep -r`, `find -name`) en verwijst die de agent naar de tools van de provider. Zoekopdrachten die beperkt blijven tot bevestigde uitsluitingen of paden buiten het project zijn toegestaan. De hook vermeldt geen bypass voor de broncode van het project. | `providers.code_intelligence_guard: off` |
| Rol-guard | aan | In Claude Code en Codex weigert een PreToolUse-hook wijzigingen aan het project door rollen die alleen reviewen of onderzoek doen, en wijzigingen aan `.agents/` door elke rol. Hun resultaatbestanden zijn toegestaan. Een wijziging via een shellcommando wordt niet gezien. | `role_guard.enabled: false` |
| Semantisch geheugen | `agentmemory` | Installatie en update hergebruiken een gezond AgentMemory-endpoint of installeren en starten de beheerde lokale service. Als de installatie, het opstarten of de health check van AgentMemory mislukt, geven `oma install` en `oma update` een waarschuwing en worden ze toch voltooid; voer `oma memory status` en `oma memory setup --start` uit om dit te herstellen. Expliciete aangepaste endpoints worden gecontroleerd zonder ze te vervangen. | `providers.semantic_memory: honcho` of `none`; `OMA_NO_AGENTMEMORY=1` slaat de AgentMemory-setup over. |
| Web search | `native` | Search gebruikt het native webkanaal van de runtime tenzij je een provider selecteert. | `providers.web` |
| Documentatieprovider | `context7` | Documentatie wordt opgezocht via de Context7-provider wanneer een skill daar om vraagt. | `providers.docs` |
| Telemetrie | uitgeschakeld | OMA schrijft opt-out-instellingen voor vendors tijdens het linken. | `telemetry: true` |
| Automatische CLI-update | ingeschakeld | De CLI controleert op updates tenzij je dit uitschakelt. Zijn de projectassets nieuwer dan de CLI, dan melden hooks dat aan de agent en werken ze alleen de CLI op de achtergrond bij. | `auto_update_cli: false` |
| Datumnotatie | `ISO` | Datums gebruiken ISO-notatie als het project geen formaat instelt. | `date_format: US` of `EU` |
| Tijdzone | systeemtijdzone | Geplande en gerapporteerde tijden volgen de host wanneer `timezone` ontbreekt. | `timezone: Australia/Sydney` (of een andere IANA-naam) |
| Browser DevTools MCP | niet ingesteld | Bestaande browservermeldingen blijven behouden; een nieuwe interactieve installatie biedt `aside` aan. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` of `[]` |

De providernamen en standaardwaarden komen uit de runtime-loaders en installerprompts. Het configuratiebestand dat de installer maakt, bevat opmerkingen over de beschikbare secties; gebruik die opmerkingen als schema voor de betreffende versie.

## Voorrang van configuratie

OMA laadt globale standaardwaarden uit `$OMA_HOME/.agents/` (standaard `~/.oma/.agents/`), en legt daaroverheen de gedeelde configuratie en het lokale bestand van de dichtstbijzijnde `.agents/`-map van het project. Verschillende bovenliggende projectroots worden niet samengevoegd. `OMA_MODEL_PRESET` overschrijft `model_preset` na het laden van de bestanden. Door een ongeldige lokale configuratie stopt het laden. Binnen elk bereik heeft `oma-config.local.yaml` voorrang op `oma-config.yaml`.

Voor modelrouting gelden vóór de volgorde van vaste presets twee bijzondere gevallen:

- Met `model_preset: auto` wordt de native agent-/modelconfiguratie van de huidige runtime gebruikt. Expliciete overrides via `agents.<id>` hebben nog steeds voorrang; een onbekende runtime kan `agents.default.cli` gebruiken.
- Met `model_preset: free` (of een andere LLM-provider onder `providers.<name>`) gebruiken child-spawns die gateway. `providers.free.default_model` kiest het gatewaymodel en vervangt modelpinnen per agent; als de waarde ontbreekt, wordt `FREELLM_MODEL` of de providerfallback `auto` gebruikt.

Voor een vaste preset is de effectieve volgorde:

1. Expliciete override via `agents.<id>`.
2. De invoer van de ingebouwde preset voor de rol. Een rol die de preset niet noemt, volgt de runtime, net als bij `auto`.

`agents.default.cli` wordt alleen gelezen door `oma agent spawn`: het noemt de vendor die wordt gespawnd wanneer de runtime onbekend is. `custom_presets` en `agents.orchestrator` worden niet meer gelezen; `oma doctor` noemt ze wanneer een configuratiebestand ze nog bevat.

De `free`-preset levert standaardwaarden voor alle drie de providerinstellingen: `base_url` is `http://127.0.0.1:31415/v1`, `api_key_env` is `FREELLM_API_KEY` (`FREELLMAPI_API_KEY` wordt ook als compatibiliteitsalias geaccepteerd) en `model` is `auto`. Een bruikbare API-sleutel in de geselecteerde omgevingsvariabele blijft vereist; er is geen fallback naar een vendor. Stel deze waarden in `oma-config.local.yaml` in als ze lokaal op de machine moeten blijven, of gebruik `FREELLM_BASE_URL` en `FREELLM_MODEL` als procesoverschrijvingen.

## Standaardinstellingen met onverwachte gevolgen

Als `mcp.devtools_browsers` ontbreekt, betekent dat: “huidige browservermeldingen ongemoeid laten”. Een expliciete lege lijst verwijdert browservermeldingen tijdens de reconciliatie. Browser-MCP-processen draaien per agentsessie; schakel ze dus alleen in wanneer een taak een browser bestuurt.

`oma-code` laat niets draaien: een vraag start wat ze nodig heeft en beëindigt dat met het antwoord ([Benchmarks](./benchmarks.md#code-intelligence-oma-code)). Het vervangt Serena. De eerste `oma update` vanaf een versie met Serena vervangt de MCP-vermeldingen die OMA heeft geschreven, beëindigt de gedeelde Serena-servers van OMA zodra geen sessie ze meer gebruikt, en verwijdert hun timers. Je `.serena/`-mappen, de tool `serena-agent` en een Serena die je zelf hebt ingesteld, blijven staan. Migratie 046 zet de oude standaardwaarde eenmalig om naar `oma-code`. Voer `oma install --code-intelligence serena` uit om Serena weer te gebruiken.

Telemetrie staat standaard op opt-out. Met `telemetry: true` verwijdert OMA bij de volgende link of update de opt-outvermeldingen van vendors. Daardoor kunnen vendorfeatures die telemetrie nodig hebben opnieuw worden ingeschakeld. Deze instelling regelt wijzigingen in vendorintegraties; ze verandert niet de sessiekostenbestanden die OMA voor zijn eigen administratie schrijft.

## Herstelpaden

| Symptoom | Controleer eerst | Herstel |
|---|---|---|
| Vendorbestanden zijn verouderd | `oma doctor` en `oma link --dry-run` | Voer na het bewerken van `.agents/` `oma link <vendor>` uit; behoud de SSOT als bron. |
| Een model wordt niet geaccepteerd | `oma doctor --profile` | Schakel over naar `auto`, gebruik een ingebouwde preset of definieer een modelslug onder `models:`. |
| De tools van `oma-code` ontbreken of antwoorden niet | `oma doctor`, sectie Capability providers | Voer `oma code install` uit en start daarna een nieuwe sessie. |
| Een [persistente workflow](./glossary.md#persistent-workflow) stopt niet | `.agents/state/*-state.json` | Zeg `workflow done`; inspecteer het statusbestand alleen als de workflow niet heeft opgeruimd. |
| Lokale configuratie verhindert het opstarten | foutpad van `oma doctor` | Herstel of verwijder de lokale overlay. |

Ga verder met [Installatie](./installation.md), [Modellen per agent](../guide/per-agent-models.md) of [Semantiek van oma-config](../guide/oma-config-semantics.md). Zie [Probleemoplossing](../guide/troubleshooting.md) voor problemen die hier niet staan.
