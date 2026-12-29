---
title: "Gids: Probleemoplossing"
sidebar_label: Probleemoplossing
description: Diagnoseer fouten bij installatie, configuratie, vendors, hooks, planning, evaluatie en agentresultaten op symptoom of exacte foutmelding, met controles en oplossingen die door de bron worden onderbouwd.
---

# Probleemoplossing {#troubleshooting}

Start vanuit de project- of installatieroot met een machineleesbare diagnose:

```bash
oma doctor --json
```

Het commando hoort JSON op te leveren met bevindingen over de installatie, vendor, configuratie en integraties. Voeg `--profile` toe wanneer het probleem met model- of agentresolutie te maken heeft. Voeg de JSON toe aan een bugmelding; die bevat de geselecteerde paden en controles.

## Vind je symptoom {#find-your-symptom}

| Symptoom | Ga naar |
|---------|-------|
| OMA leest de verkeerde configuratie, of een update heeft je instellingen vervangen | [De CLI of installatie gebruikt de verkeerde bestanden](#the-cli-or-install-is-using-the-wrong-files) |
| `oma install` of `oma update` kan een release niet downloaden | [Een installatie of update kan de release niet downloaden](#an-install-or-update-cannot-download-the-release) |
| Een vendor-CLI of model start niet | [Een vendor start niet](#a-vendor-does-not-start) |
| Hooks zijn geïnstalleerd, maar er gebeurt niets | [Hooks zijn geïnstalleerd maar voeren niet uit](#hooks-are-installed-but-do-not-run) |
| Een geplande job ontbreekt of is mislukt | [Een planning ontbreekt of is niet uitgevoerd](#a-schedule-is-missing-or-did-not-run) |
| Skill-evaluatie of -optimalisatie meldt geen dekking | [Evaluatie- of optimalisatierapporten geen dekking](#evaluation-or-optimization-reports-no-coverage) |
| Een agentrun wil niet verifiëren, afronden of hervatten | [Een resultaat kan niet worden afgerond of hervat](#a-result-cannot-finish-or-resume) |
| De CLI heeft een foutmelding geprint | [Vind je foutmelding](#find-your-error) |

## Vind je foutmelding {#find-your-error}

Elke onderstaande melding wordt door de CLI geprint. Zoek op het begin van de melding.

| Melding | Oorzaak | Oplossing |
|---------|-------|-----|
| `Unknown plan task: <id>` | De taak-ID (uit `--task-id`, of standaard de agent-ID) is geen taak-`id` in `.agents/results/plan-<session>.json` | Geef `--task-id` mee met een taak-ID uit het plan |
| `Plan is immutable after dispatch; ...` | Het sessieplan is gewijzigd na de eerste dispatch | Zet het plan terug, of sla het gewijzigde plan op onder een nieuwe sessie-ID (en een nieuwe `lineage_id` als je die instelt) |
| `Task acceptance contract changed before dispatch` of `Plan changed before dispatch` | Het plan werd bewerkt terwijl een run startte | Probeer het opnieuw zodra het plan stabiel is |
| `Attempt limit reached for workflow lineage and logical goal` | De `max_attempts` van het plan (standaard 3, inclusief de eerste poging) is opgebruikt | Bekijk de mislukte pogingen voordat je een nieuwe plant |
| `Cannot verify a finished run; start a new run` | `oma agent verify` werd uitgevoerd nadat de run was afgerond | Als je alleen een mislukte controle hebt opgelost, voer dan `oma agent resume SESSION_ID --no-agents` uit. Start anders een nieuwe run met `oma agent begin` |
| `Choose a command, --required, or --affected` | `oma agent verify` kreeg geen verificatiemodus, of meer dan één | Gebruik precies één van `--required`, `--affected PATH...` of `-- <argv>` |
| `No complete test selection for affected paths: ...` | De graph heeft geen volledige testselectie voor die paden | Gebruik `--required` |
| `The spawning parent finalizes managed runs; write the claim file instead` | `oma agent finish` werd aangeroepen voor een run die door `oma agent spawn` is gestart | Schrijf de claim op het geïnjecteerde pad; de parent finaliseert de run |
| `<file> is not the claim of run <id> ...` | Het claimbestand is geschreven vóór het begin van de run of is het `claimPath` van een andere run; de run blijft open | Schrijf de claim op het `claimPath` van deze run en voer `oma agent finish` opnieuw uit |
| `A recheck is due, because ...` | Een vastgezette controle is nog niet uitgevoerd, is alleen in de sessie van een agent mislukt, bestanden zijn sindsdien gewijzigd of een taak waarvan deze afhangt heeft een nieuw resultaat | Voer `oma agent resume SESSION_ID --no-agents` uit om de controles uit te voeren zonder agents te starten, of `oma agent resume SESSION_ID` |
| `The last run is failed: <check> failed with exit code <n> ...` | Een vastgezette controle is mislukt en er is sindsdien niets gewijzigd | Herstel de bestanden en voer `oma agent resume SESSION_ID --no-agents` uit. Als een sandbox, een oude aanmelding of een onbereikbare dienst de oorzaak was, los dat dan op en voer hetzelfde commando uit met `--rerun-failed` |
| `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed ...` | De controles slagen, maar een geleverd bestand (`artifacts`) is sinds de claim gewijzigd en geen latere claim noemt het in deze staat | Voer het `oma agent restore`-commando uit de reden eerst met `--dry-run` uit om het verschil te zien, daarna zonder `--dry-run` om het geclaimde bestand terug te zetten, of claim de nieuwe inhoud in een nieuwe run |
| `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold ...` | De controles slagen, maar de claim mist een vereiste beslissing, een veld of een geleverd bestand | Begin één nieuwe run met een gecorrigeerde claim |
| `Nobody has checked this: ...` | Er was een controle verschuldigd, maar OMA voerde die niet uit: door `--no-recheck`, omdat een andere run nog in dezelfde map bezig was of omdat de hercontrole werd gestopt | Voer `oma agent resume SESSION_ID --no-agents` uit zodra er geen andere run meer in de map actief is |
| `Resume requires a session plan with task contracts` | De sessie heeft geen planbestand | Hervatten werkt alleen voor sessies met een plan; spawn de taak in plaats daarvan opnieuw |
| `A resume coordinator already owns this session` | Er draait al een andere `oma agent resume` voor de sessie, of de lease komt van een andere host | Wacht tot de andere hervatting klaar is; een lease die een beëindigd proces op dezelfde host achterlaat, wordt automatisch teruggenomen |
| `No graph-backed context found for <agent>` | Er bestaat geen graph-context voor die agent | Corrigeer de taakdefinitie, of ga verder met het gedocumenteerde native zoekpad van het project |
| `Invalid DASHBOARD_PORT: ...` | `DASHBOARD_PORT` is geen geheel getal van 1 tot en met 65535 | Stel een geldige poort in, of verwijder de variabele om 9847 te gebruiken |
| `Removed option <old>. Use <new>.` | Het commando gebruikte een flagspelling die is verwijderd | Gebruik de vlag die in de melding wordt genoemd |
| `Unknown command: ... Use oma --help.` | Het commandopad is verwijderd of hernoemd | Voer `oma --help` of `oma describe` uit voor de huidige paden |
| `Git wrote <path> as a text file instead of a link ...` | Zonder de ontwikkelaarsmodus maakt Git voor Windows geen links (`core.symlinks` staat uit). Het schrijft in plaats daarvan een klein tekstbestand met het pad, en de vendor vindt daar niets. OMA laat het bestand zoals het is, want iets anders op die plek zou in plaats van de link worden gecommit | Zet de ontwikkelaarsmodus aan in de instellingen van Windows en voer daarna de commando's uit de melding uit. Het tweede commando maakt ook ongedaan wat iemand in deze bestanden heeft geschreven, dus bewaar dat eerst ergens anders. Meldt Git `unable to create symlink`, dan staat de ontwikkelaarsmodus nog uit: voer `git config core.symlinks false` uit en check de ontbrekende bestanden opnieuw uit. Heeft een oudere OMA `@AGENTS.md` aan zo'n `CLAUDE.md` toegevoegd, dan herstelt `git checkout -- CLAUDE.md` het bestand |
| `oma agent spawn` sluit af met code 3 | De vendor sloot af met 0, maar de run eindigde niet als `completed` | Lees `unresolved` in het runrecord; zie [Agentresultaten en hervatten](./agent-results-and-resume.md) |

## De CLI of installatie gebruikt de verkeerde bestanden {#the-cli-or-install-is-using-the-wrong-files}

Controleer de context expliciet:

```bash
oma doctor --json
oma doctor --profile
```

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| Een instelling wordt genegeerd, of een globale standaard wint | Commando’s lezen globale standaarden uit `$OMA_HOME/.agents/` (standaard `~/.oma/.agents/`), daarna de dichtstbijzijnde gedeelde projectconfiguratie en één lokale overlay. Verschillende bovenliggende projectroots worden niet samengevoegd | Controleer welke configuratiepaden `oma doctor --json` heeft geselecteerd en bewerk het bestand dat daadwerkelijk wordt gelezen |
| OMA stopt tijdens het laden van de configuratie | Een ongeldig lokaal bestand stopt het laden van de configuratie. | Herstel of verwijder `oma-config.local.yaml`. |
| De gebruikersconfiguratie is na een update vervangen | De update draaide met `--force`. Gewone updates behouden de configuratie van de gebruiker; force-modus kan die vervangen | Update zonder `--force` en controleer daarna de configuratie en gegenereerde paden |
| `oma doctor` waarschuwt voor `timezone: Asia/Seoul` | Oudere templates leverden `Asia/Seoul` als standaardtijdzone, en je systeem gebruikt een andere | Verwijder de regel `timezone` om de systeemtijdzone te volgen. Wil je `Asia/Seoul` houden, stel het dan in je lokale config in (`oma-config.local.yaml`) |

Zie de [Configuratiereferentie](/docs/guide/configuration-reference) voor de bestandsvolgorde. Controleer na een update de configuratie en gegenereerde paden:

```bash
oma update --ci
oma doctor --json
```

Met `oma update --ci` blijft de run niet-interactief.

## Een installatie of update kan de release niet downloaden {#an-install-or-update-cannot-download-the-release}

<!-- oma-docs:ignore-start -->
`oma install`, `oma update` en de reparatie van `oma doctor` downloaden de release die bij de draaiende CLI hoort: `oma` 25.9.0 installeert de assets van `cli-v25.9.0`, dus `bunx oh-my-agent@25.9.0 update` zet een project vast op die release. De enige bron is het asset `agent-skills.tar.gz` van de GitHub-release `cli-v<version>`, gecontroleerd tegen het bijbehorende `.sha256`-bestand. Een release zonder dat asset, een niet-overeenkomende checksum, of een payload waarvan `.agents/skills/_version.json` een andere versie noemt, stopt de run; het bronarchief van de tag wordt nooit geïnstalleerd, omdat daarvoor geen checksum wordt gepubliceerd.
<!-- oma-docs:ignore-end -->

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| De download mislukt vlak na een release | De release-assets worden nog gepubliceerd, of de release is getagd maar niet gepubliceerd | Wacht een paar minuten en probeer het opnieuw, of voer de gepubliceerde versie uit die de foutmelding noemt (`npx oh-my-agent@<version> update`) |
| `oma update` meldt dat de assets actueel zijn, terwijl er een nieuwere release bestaat | De assets volgen de CLI-versie | Werk de CLI bij en voer `oma update` opnieuw uit. Een globale CLI werkt zichzelf bij aan het einde van `oma update` en vraagt om de tweede run |
| `oma update` waarschuwt dat de geïnstalleerde assets nieuwer zijn dan de CLI | Een oudere CLI vervangt nieuwere assets door die van zijn eigen versie | Stop de run en voer het commando uit dat de melding noemt om een nieuwere CLI te gebruiken |
| Je hebt nog niet uitgebrachte inhoud van `main` nodig | Releases installeren alleen getagde inhoud | Schakel het voor één run expliciet in met `OMA_UPDATE_CHANNEL=main oma update` |

```bash
OMA_UPDATE_CHANNEL=main oma update
```

De run toont een waarschuwing: inhoud van de main-branch is geen getagde release en is niet met een checksum geverifieerd.

## Een vendor start niet {#a-vendor-does-not-start}

Voer eerst de eigen authenticatiecontrole van de vendor uit en bekijk daarna het opgeloste OMA-profiel:

```bash
oma doctor --profile
oma agent spawn AGENT "print the resolved runtime and stop" SESSION --read-only
```

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| De vendor-CLI is niet geauthenticeerd | De vendorsessie is verlopen of nooit ingesteld | Authenticeer opnieuw met exact het vendorcommando dat `oma doctor` vermeldt |
| Een modeloverride wordt geweigerd | De override gebruikt niet de door het schema geaccepteerde vorm `owner/model`, of de vendor ervan ondersteunt het geselecteerde CLI-transport niet | Gebruik de vorm `owner/model` met een vendor die het transport ondersteunt |
| `model_preset: free` bereikt zijn gateway niet | De opgeloste gateway-URL of het model klopt niet, of de geconfigureerde omgevingsvariabele voor de API-sleutel is leeg | Controleer de gateway-URL en het model met `oma doctor --profile` en zet daarna de sleutel in de omgevingsvariabele |
| Een child sluit af zonder result-artefact | De child heeft zijn claim niet op het geïnjecteerde pad geschreven | Bekijk de rundirectory en de status van de parent (zie hieronder) |
| In een Codex-sessie die je zelf start, kan een agent zijn rapport niet opslaan, of Codex vraagt het elke keer | Codex houdt `.agents` alleen-lezen | Voeg de instelling uit [Codex-rechten](./codex-permissions.md) toe |

Als je de `free`-map weglaat, zijn de standaardwaarden `http://127.0.0.1:31415/v1`, `FREELLM_API_KEY` en model `auto`; zet de API-sleutel zelf nooit in YAML.

Een gespawnde child krijgt de runidentiteit en resultinstructies, schrijft de claim op het geïnjecteerde pad en meldt zijn artefacten; de parent finaliseert de beheerde receipt nadat de exitcode is vastgelegd. Read-only children retourneren `OMA_RESULT_JSON: ...`; die regel wordt als inspectie geregistreerd en voldoet niet aan uitvoerbare verificatie.

## Hooks zijn geïnstalleerd maar voeren niet uit {#hooks-are-installed-but-do-not-run}

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| Codex voert de OMA-hooks niet uit | De hooks worden nog niet vertrouwd: dit is de eerste installatie, of een update heeft een hook-commandostring gewijzigd | Controleer `.codex/hooks.json` en voer daarna `/hooks` uit in Codex |

```bash
test -f .codex/hooks.json
codex
# inside Codex: /hooks
```

OMA’s gespawnde Codex-subprocessen geven de bypassvlag mee voor hun eigen beheerde aanroep; daarmee wordt een hook in een Codex-sessie die je zelf start niet vertrouwd. Zie [Codex Hook Trust](/docs/guide/codex-hook-trust).

## Een planning ontbreekt of is niet uitgevoerd {#a-schedule-is-missing-or-did-not-run}

Inspecteer het manifest en de schedulerstatus. De eerste twee commando’s zijn read-only; de laatste twee wijzigen de status:

```bash
oma schedule list                 # read-only: synced, stale, missing-in-os, orphan-in-os
oma schedule inspect SCHEDULE_ID  # read-only: one manifest entry
oma schedule sync                 # writes: registers missing jobs and rewrites stale ones
oma schedule run SCHEDULE_ID      # executes the job now (normally invoked by the OS scheduler)
```

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| `schedule list` toont `missing-in-os` of `stale` | De OS-registratie ontbreekt of is verouderd | `oma schedule sync` |
| Het runlog toont `Unknown command: schedule:run` | De registratie dateert van vóór de hernoeming van het commando | `oma update` synchroniseert die automatisch opnieuw; `oma schedule sync` herschrijft haar ook |
| `schedule list` toont `orphan-in-os` | Een OS-job heeft geen manifestvermelding | `oma schedule sync --prune`, alleen wanneer de verweesde jobs verwijderd moeten worden |
| Een aangemaakte planning is nooit geregistreerd | Ze is aangemaakt met `--dry-run`, wat alleen een preview toont | Maak haar opnieuw aan zonder `--dry-run` |
| Een terugkerend interval is niet geregistreerd | Het interval moet worden afgerond | Bekijk de preview en accepteer daarna de afronding met `--accept-rounded` |
| De job is uitgevoerd maar mislukt | De vendor sloot af met een niet-nul exitcode, of het log meldt `re-auth required` | Controleer het runlog onder `~/.oma/schedule/runs/<id>/` en authenticeer de vendor opnieuw |

## Evaluatie- of optimalisatierapporten geen dekking {#evaluation-or-optimization-reports-no-coverage}

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| Skill-evaluatie of -optimalisatie meldt geen dekking | Er staan minder dan vijf fixtures onder `.agents/eval/<skill>/` | Voeg fixtures toe tot het er minstens vijf zijn |
| Mockmodus weigert vastgelegde rollouts | De provenance van de vastgelegde rollout komt niet overeen met de huidige skill- en fixture-hashes | Neem opnieuw op in livemodus; kopieer geen oud `_rollouts`-bestand naar een nieuwe skillmap om het als actueel bewijs te behandelen |
| `--apply` weigert te schrijven | `--apply` vereist een strikt positief validatieresultaat en een geslaagde door de runner beheerde testverdeling | Houd de standaardmodus `--dry-run` aan terwijl je het voorgestelde diff beoordeelt, en los eerst de falende validatie op |

Een door OMA beheerde skill die door `--apply` is gewijzigd, kan door een latere `oma update` worden overschreven.

## Een resultaat kan niet worden afgerond of hervat {#a-result-cannot-finish-or-resume}

Inspecteer de run- en planbestanden:

```bash
ls ~/.oma/u/*/projects/*/agent-runs/
oma agent resume SESSION_ID --dry-run
```

| Symptoom | Oorzaak | Oplossing |
|---------|-------|-----|
| Een voltooide claim wordt afgewezen of gedegradeerd | Een mislukte controle op de huidige bestanden, een vermelding in `unresolved`, een ontbrekende vereiste beslissing, ontbrekende artefacten of een gewijzigd taakcontract | Herstel na een mislukte controle de bestanden en voer `oma agent resume SESSION_ID --no-agents` uit. Een afgeronde run behoudt zijn claim: begin voor een opgelost open punt, een ontbrekende beslissing of een ontbrekend artefact een nieuwe run met een gecorrigeerde claim. Opmerkingen die voltooiing niet blokkeren horen in `notes`, niet in `unresolved` |
| Hervatten laat een taak op `blocked` staan | Automatische herhaling kan niet starten (vereist `retry_policy: "safe"`, een herhaalbare prompt en resterende pogingen), een afhankelijkheid is geblokkeerd, mislukt of actief, een onafgemaakte taak heeft een door deze taak geleverd bestand gewijzigd, of de controles slagen maar een geleverd bestand of de claim niet (`WORKFLOW_EVIDENCE_FAILURE`) | Lees de reden in het dry-run-rapport en zoek die op onder [Wanneer een taak niet wordt geaccepteerd](./agent-results-and-resume.md#when-a-task-is-not-accepted). Voer bij een bevroren plan zonder `retry_policy: "safe"` de taak handmatig opnieuw uit of start een nieuwe sessie |
| Hervatten probeert een taak niet opnieuw | Een live proces, of een onderbroken native poging zonder duidelijk partial- of failed-resultaat, blijft ongemoeid om dubbel werk te voorkomen | Wacht op het live proces, of finaliseer eerst de native poging |

Zie [Agentresultaten en hervatten](./agent-results-and-resume.md) voor de volledige levenscyclus.

## Hulp vragen {#ask-for-help}

Neem bij het vragen om hulp de relevante uitvoer van `oma doctor --json`, het commando, session/run-ID en het onopgeloste bericht op. Neem geen credentials of de inhoud van bestanden met geheimen op. Open een issue op [github.com/first-fluke/oh-my-agent/issues](https://github.com/first-fluke/oh-my-agent/issues).

## Zie ook {#see-also}

- [OMA gebruiken](./usage.md#troubleshooting): installatieproblemen zoals ontbrekende skills, CLI’s en workspaceconflicten
- [Agentresultaten en hervatten](./agent-results-and-resume.md): runrecords, claims en herstel
- [Woordenlijst](../getting-started/glossary.md): termen zoals [runrecord en claim](../getting-started/glossary.md#run-record-and-claim)
