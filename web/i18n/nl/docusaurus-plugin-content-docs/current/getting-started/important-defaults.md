---
title: Belangrijke standaardinstellingen
description: De standaardinstellingen van oh-my-agent die routing, modelselectie, providers, updates, telemetrie, browser-MCP, Serena-transport en workflowherstel beïnvloeden.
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
| Code-intelligence ([capability-provider](./glossary.md#capability-provider)) | `serena` | Een nieuwe installatie probeert Serena te installeren en de MCP-configuratie ervan te koppelen. | `providers.code_intelligence: gortex` of `serena` |
| Code-search guard | `block` | Zolang een code-intelligenceprovider is geconfigureerd, weigert een PreToolUse-hook de native `Grep`/`Glob` en recursief zoeken via de shell (`rg`, `grep -r`, `find -name`) en verwijst die de agent naar de tools van de provider. Zoekopdrachten die beperkt blijven tot bevestigde uitsluitingen of paden buiten het project zijn toegestaan. De hook vermeldt geen bypass voor de broncode van het project. | `providers.code_intelligence_guard: off` |
| Rol-guard | aan | In Claude Code en Codex weigert een PreToolUse-hook wijzigingen aan het project door rollen die alleen reviewen of onderzoek doen, en wijzigingen aan `.agents/` door elke rol. Hun resultaatbestanden zijn toegestaan. Een wijziging via een shellcommando wordt niet gezien. | `role_guard.enabled: false` |
| Semantisch geheugen | `agentmemory` | Installatie en update hergebruiken een gezond AgentMemory-endpoint of installeren en starten de beheerde lokale service. Als de installatie, het opstarten of de health check van AgentMemory mislukt, geven `oma install` en `oma update` een waarschuwing en worden ze toch voltooid; voer `oma memory status` en `oma memory setup --start` uit om dit te herstellen. Expliciete aangepaste endpoints worden gecontroleerd zonder ze te vervangen. | `providers.semantic_memory: honcho` of `none`; `OMA_NO_AGENTMEMORY=1` slaat de AgentMemory-setup over. |
| Web search | `native` | Search gebruikt het native webkanaal van de runtime tenzij je een provider selecteert. | `providers.web` |
| Documentatieprovider | `context7` | Documentatie wordt opgezocht via de Context7-provider wanneer een skill daar om vraagt. | `providers.docs` |
| Telemetrie | uitgeschakeld | OMA schrijft opt-out-instellingen voor vendors tijdens het linken. | `telemetry: true` |
| Automatische CLI-update | ingeschakeld | De CLI controleert op updates tenzij je dit uitschakelt. Zijn de projectassets nieuwer dan de CLI, dan melden hooks dat aan de agent en werken ze alleen de CLI op de achtergrond bij. | `auto_update_cli: false` |
| Datumnotatie | `ISO` | Datums gebruiken ISO-notatie als het project geen formaat instelt. | `date_format: US` of `EU` |
| Tijdzone | systeemtijdzone | Geplande en gerapporteerde tijden volgen de host wanneer `timezone` ontbreekt. | `timezone: Australia/Sydney` (of een andere IANA-naam) |
| Serena-transport | `bridge` | Sessies delen één Serena-server per project. De bridge is het enige pad: hij start een daemon die midden in een sessie sterft zelf opnieuw op, en er is geen automatische stdio-fallback. | `serena.mode: stdio` |
| Automatische Serena-update | ingeschakeld | `oma update` werkt de lokale Serena-tool indien mogelijk bij. | `serena.auto_update: false` |
| Serena-projectvertrouwen | alle projecten vertrouwen | In verse Serena 2.x-configuraties waar `trusted_project_path_patterns` ontbreekt of leeg is, zet OMA `["**"]` zodat de `ls_specific_settings` van het project gelden. Een project vertrouwen staat ook zijn `activation_command` toe; door de gebruiker gedefinieerde patronen worden nooit overschreven. | `serena.trust_all_projects: false` |
| Browser DevTools MCP | niet ingesteld | Bestaande browservermeldingen blijven behouden; een nieuwe interactieve installatie biedt `aside` aan. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` of `[]` |
| Serena Reaper | gepland pad uitgeschakeld | `serena_reaper.enabled: false` houdt periodiek opruimen uitgeschakeld. Interactief uitvoeren met `oma serena reap` blijft mogelijk. | `serena_reaper.enabled: true` plus `oma serena reaper enable` |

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

De standaardmodus `bridge` van Serena beperkt het aantal dubbele language-serverprocessen wanneer meerdere agenten in één project werken. Er is geen automatische stdio-fallback: de bridge is het enige pad en herstelt zichzelf — sterft de gedeelde daemon midden in een sessie, dan start de bridge een vervanger en initialiseert hij de sessie opnieuw, en zolang Serena niet beschikbaar is blokkeert de codezoek-guard native zoeken niet meer. `stdio` blijft een expliciete keuze voor strikte procesisolatie. Serena herstelt zijn language-server-kindprocessen bij de volgende toolaanroep vanzelf; de memory-reaper staat daar los van en hoeft voor normaal gebruik niet te worden ingeschakeld.

Serena 2.x laat `trusted_project_path_patterns` leeg in verse configuraties, waardoor `ls_specific_settings` op projectniveau (inclusief de Dart SDK- en lazy-analysis-instellingen van OMA) worden genegeerd. OMA vertrouwt standaard alle projecten door `trusted_project_path_patterns: ["**"]` alleen te schrijven wanneer de sleutel ontbreekt of leeg is; bestaande gebruikerspatronen blijven behouden. Omdat vertrouwde projecten ook een `activation_command` kunnen uitvoeren, stel je `serena.trust_all_projects: false` in `oma-config.yaml` in als je wilt dat OMA het vertrouwen niet beheert.

Telemetrie staat standaard op opt-out. Met `telemetry: true` verwijdert OMA bij de volgende link of update de opt-outvermeldingen van vendors. Daardoor kunnen vendorfeatures die telemetrie nodig hebben opnieuw worden ingeschakeld. Deze instelling regelt wijzigingen in vendorintegraties; ze verandert niet de sessiekostenbestanden die OMA voor zijn eigen administratie schrijft.

De gebruiksrapportage van Serena staat hier los van en is standaard uit: OMA zet `SERENA_USAGE_REPORTING=false` voor de Serena die het start en in de `stdio`-MCP-vermeldingen die het schrijft. Wil je de rapportage behouden, zet de variabele dan op `true` in je omgeving of in het `env`-blok van de Serena-MCP-vermelding, dat daar voorrang heeft.

## Herstelpaden

| Symptoom | Controleer eerst | Herstel |
|---|---|---|
| Vendorbestanden zijn verouderd | `oma doctor` en `oma link --dry-run` | Voer na het bewerken van `.agents/` `oma link <vendor>` uit; behoud de SSOT als bron. |
| Een model wordt niet geaccepteerd | `oma doctor --profile` | Schakel over naar `auto`, gebruik een ingebouwde preset of definieer een modelslug onder `models:`. |
| Serena-tools lopen een time-out | `oma doctor` en de providersectie | Probeer `serena.mode: stdio`; als geheugendruk het probleem is, bekijk je eerst `oma serena reap --dry-run`. |
| Een [persistente workflow](./glossary.md#persistent-workflow) stopt niet | `.agents/state/*-state.json` | Zeg `workflow done`; inspecteer het statusbestand alleen als de workflow niet heeft opgeruimd. |
| Een geplande reaper doet niets | `oma doctor`-sectie Serena Reaper | Stel `serena_reaper.enabled: true` in en voer daarna `oma serena reaper enable` uit. |
| Lokale configuratie verhindert het opstarten | foutpad van `oma doctor` | Herstel of verwijder de lokale overlay. |

Ga verder met [Installatie](./installation.md), [Modellen per agent](../guide/per-agent-models.md) of [Semantiek van oma-config](../guide/oma-config-semantics.md). Zie [Probleemoplossing](../guide/troubleshooting.md) voor problemen die hier niet staan.
