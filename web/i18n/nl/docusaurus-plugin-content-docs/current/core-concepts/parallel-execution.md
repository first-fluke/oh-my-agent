---
title: Parallelle uitvoering
description: Meerdere OMA-dispatchrollen parallel uitvoeren met de actuele CLI-syntax, taakbestanden, inline-modus, werkruimte-isolatie, model- en vendorresolutie, monitoring, sessie-ID's en herstelpatronen.
---

# Parallelle uitvoering

oh-my-agent voert meerdere gespecialiseerde agenten parallel uit. Backend-, frontend- en mobile-agenten kunnen bijvoorbeeld aan afzonderlijke delen van een applicatie werken, terwijl de orchestrator ze coördineert via duurzame runstate en receipts.

---

## oma agent spawn: één agent spawnen {#agentspawn-single-agent-spawning}

### Basissyntax

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Parameters

| Parameter | Verplicht | Beschrijving |
|-----------|----------|-------------|
| `agent-id` | Ja | Canonieke dispatchrol: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` of `explore` |
| `prompt` | Ja | Taakomschrijving (tussen quotes of een pad naar een promptbestand) |
| `session-id` | Ja | Groepeert agenten die aan dezelfde feature werken. Formaat: `YYYYMMDD-HHmmss` of een andere unieke string. |
| `options` | Nee | Zie de optietabel hieronder |

### Opties

| Vlag | Kort | Beschrijving |
|-------|-------|-------------|
| `--workspace <path>` | `-w` | Werkdirectory voor de agent. Agenten wijzigen alleen bestanden binnen deze directory. |
| `--vendor <vendor>` | | Overschrijf de CLI-vendor voor deze spawn (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` of `pi`). |
| `--resumed-from <run-id>` | | Koppel een retry aan de voorafgaande run met evidence. |
| `--fallback-vendors <vendors>` | | Geordende, komma-gescheiden vendor-fallbacks wanneer de primaire vendor niet kan draaien. |
| `--task-id <id>` | | Koppel de spawn aan een task-ID uit het sessieplan. |
| `--isolation <mode>` | | `worktree` maakt een verse git-worktree onder de tijdelijke OMA-worktreemap. De worktree blijft beschikbaar, met de niet-gecommitte wijzigingen van de agent, om ze te bekijken, te committen en te mergen of weg te gooien. |
| `--read-only` | | Voor een reviewer: de agent wijzigt geen enkel bestand en het antwoord wordt als rapport opgeslagen. |
| `--edit-only` | | Keurt bestandsbewerkingen goed en niets anders. De agent voert geen commando's uit, dus het bovenliggende proces draait de controles. Een vendor zonder zo'n modus weigert de start. |
| `--model-id <id>` | | Draait op dit model, gespeld zoals de doel-CLI het verwacht. Vervangt het geconfigureerde plan voor deze spawn, inclusief effort en providerroute. |

`--read-only`, `--edit-only` en geen van beide zijn de drie machtigingsniveaus van een spawn. Zonder beide draait de agent met de auto-approve-vlag van de vendor.

| Vendor | `--edit-only` geeft door | Effect |
|--------|--------------------------|--------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Bewerkingen worden toegepast; shell is niet beschikbaar |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Bewerkingen worden toegepast; shell wordt geweigerd |
| Antigravity | `--mode accept-edits` | Bewerkingen worden toegepast; shell wordt geweigerd |
| Qwen Code | `--approval-mode auto-edit` | Bewerkingen worden toegepast; shell is niet beschikbaar. Qwen zet de modus terug in een map die het niet vertrouwt |
| Kiro | `--trust-tools=fs_read,fs_write` | Bewerkingen worden toegepast; shell wordt geweigerd |
| Codex | `--sandbox workspace-write` | Codex heeft geen regel op toolniveau: de shell draait in de sandbox, schrijfacties blijven in de workspace en het netwerk staat uit |
| pi | `--exclude-tools bash,powershell` | Shelltools worden verwijderd |
| Cursor, OpenCode, Kilo, Kimi | (geen) | Geweigerd tenzij `vendors.<id>.edit_only_flag` een beperking opgeeft |

De eerste zes rijen zijn op 2026-11-16 getest tegen de geïnstalleerde CLI's (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor wordt geweigerd omdat zijn shelltool zonder `--force` draaide, zowel met als zonder `--sandbox enabled`. Eigen allow-regels van de gebruiker bij een vendor blijven bovenop deze vlaggen gelden.

### Voorbeelden

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## Parallel spawnen met achtergrondprocessen

Meerdere agenten tegelijk uitvoeren kan met shell-backgroundprocessen:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

Met `&` draait elke agent op de achtergrond. `wait` blokkeert totdat alle achtergrondprocessen klaar zijn.

### Werkruimtebewust patroon {#workspace-aware-pattern}

Wijs bij parallelle agenten altijd aparte werkruimtes toe om bestandsconflicten te voorkomen:

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch: één sessie per item op de werklijst {#agentbatch-worklist}

Gebruik een batch wanneer veel items dezelfde vorm hebben, zoals bestanden om te vertalen of modules om te migreren. Elk item is klaar wanneer een commando dat zegt, niet wanneer een agent dat zegt.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` is een bestand met één item per regel (`-` leest stdin). Lege regels en `#`-commentaar worden overgeslagen en duplicaten verwijderd.
- `--check` is een commando dat eindigt met 0 wanneer een item klaar is. `{item}` wordt in elk argument vervangen door het item; het commando draait zonder shell.
- `<prompt-template>` is een bestand dat `{item}` bevat. Elke sessie krijgt het ingevulde sjabloon, het controlecommando en de huidige uitvoer van de controle.

De batch voert eerst de controle uit voor elk item en slaat de geslaagde over. Elk overgebleven item krijgt één agentsessie per poging, waarna het bovenliggende proces de controle opnieuw uitvoert. Een foutloze exit van de agent telt niet: alleen de controle telt. Hetzelfde commando opnieuw uitvoeren hervat de batch, omdat de controle bepaalt wat er nog over is.

| Vlag | Beschrijving |
|------|--------------|
| `--vendor <vendor>` | CLI-vendor voor elk item |
| `--fallback-vendors <vendors>` | Vendors om op volgorde naar over te schakelen wanneer de huidige blijft falen |
| `--model-id <id>` | Model voor de primaire vendor; fallback-vendors gebruiken hun eigen configuratie |
| `--edit-only` | Bestandsbewerkingen goedkeuren en niets anders |
| `--concurrency <count>` | Sessies tegelijk (standaard 3) |
| `--max-attempts <count>` | Sessies per item voordat het als mislukt wordt gemeld (standaard 2) |
| `--dry-run` | De controles uitvoeren en melden wat zou worden gestart |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Zelfde betekenis als bij `oma agent spawn` |

Een vendorfout is een spawn die eindigt met een andere code dan 0 of 3, wat betekent dat de vendor-CLI zelf faalde (quotum, authenticatie, crash). Die kost geen poging. Na twee vendorfouten op rij schakelt de batch over naar de volgende fallback-vendor; als er geen over is, stopt hij en meldt de resterende items als `not-run`, zodat een uitgeputte vendor niet de rest van de werklijst krijgt.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

Het rapport wordt geschreven naar `.agents/results/batch-<timestamp>/report.json` met één vermelding per item: `already-passing`, `fixed`, `failed` of `not-run`. Het commando eindigt met 1 wanneer een item `failed` of `not-run` is.

---

## Multi-CLI-configuratie

oh-my-agent routeert elke agent via `model_preset` in `.agents/oma-config.yaml` naar de passende CLI. Kies een ingebouwde preset voor de vendor die je gebruikt en overschrijf eventueel individuele agenten.

### Configuratievoorbeeld

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Ingebouwde presets: `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` en `mixed`. Zie [Modellen per agent](../guide/per-agent-models.md) voor details.

### Vendorresolutie

Wanneer `oma agent spawn` bepaalt welke CLI wordt gebruikt:

| Prioriteit | Bron | Voorbeeld |
|---------|------|---------|
| 1 (hoogst) | `--vendor`-vlag | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | `agents:`-override in `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | Standaardagenten van actieve `model_preset` | preset-lookup voor de agentrol |

De vlag `--vendor` wint altijd. Zonder vlag controleert het systeem eerst overrides onder `agents:`, daarna de presetdefaults en daarna de geconfigureerde fallback-CLI. Met `model_preset: auto` leveren de native settings van de huidige runtime het model.

---

## Binnen Orca {#inside-orca}

Binnen [Orca](https://github.com/stablyai/orca) houdt oma de inhoud van een run bij (rollen, plannen, review- en judge-regels, bewijsbonnen) en voert Orca de workers uit. Een sessie telt als Orca-sessie wanneer de omgeving `ORCA_CLI_COMMAND` of `ORCA_TERMINAL_HANDLE` bevat; Orca stelt die in voor elke agent die het start. Geen enkele oma-configuratiesleutel kiest dit pad.

| Wat | Buiten Orca | Binnen Orca |
|---|---|---|
| Dispatch | Native subagent als de vendor overeenkomt, anders `oma agent spawn` | Elke agent is een Orca-worker: `orca orchestration worker-start --agent <vendor>`, met `--model` en `--effort` wanneer de configuratie een model vastlegt. Elke vendor die Orca heeft geïnstalleerd kan een rol uitvoeren |
| Taakstatus | `task-board-*.md`- en `progress-*.md`-bestanden | Orca Tasks, aangemaakt met `orca orchestration task-create --deps` |
| Wachten | Voltooiingsmeldingen, of pollen van `oma agent status` en voortgangsbestanden | De coördinator beëindigt zijn beurt; Orca wekt hem wanneer een worker `worker_done` stuurt of een vraag stelt. Geen polling |
| Te vroeg stoppen | De Stop-hook zet een persistente workflow weer aan het werk | De Stop-hook grijpt niet in, omdat hij de workers niet kan zien. Stopt de coördinator te vroeg, zeg dan dat hij verder moet gaan |
| Bewijs | Bonnen van `oma agent begin`/`verify`/`finish` | Ongewijzigd. Elke worker voert die commando's zelf uit, en de bon legt de vendor van de worker vast |
| Alleen-lezen reviewers | `oma agent spawn --read-only` | Alleen via instructie: de spec van de worker zegt "do not edit files" |
| Kosten- en tijdslimieten | `session.quota_cap`, `session.execution` | Niet toegepast. Beide tellen alleen `oma agent spawn`-runs |
| Schema's | `oma schedule` | `orca automations`; `oma schedule` drukt een hint af die daarnaar verwijst |

Twee dingen blijven binnen Orca op `oma agent spawn`: `oma agent batch`-werklijsten en agents onder `model_preset: free`, omdat FreeLLMAPI-routering alleen in het spawn-pad bestaat.

De agent leest de workerprocedure tijdens de run uit `orca skills get orchestration` en volgt dus de geïnstalleerde Orca-versie. De regel zelf staat in `.agents/skills/_shared/core/dispatch.md`.

---

## Vendor-specifieke spawnmethoden

De spawnmechaniek verschilt per IDE/CLI:

| Vendor | Hoe agenten worden gespawnd | Resultaatverwerking |
|---------|----------------------|-----------------|
| **Claude Code** | Taken binnen dezelfde vendor gebruiken de Agent-tool met `.claude/agents/{name}.md`; cross-vendor taken vallen terug op `oma agent spawn`. | Een melding per agent |
| **Codex CLI** | Taken binnen dezelfde vendor gebruiken native custom agenten uit `.codex/agents/{name}.toml`; cross-vendor taken vallen terug op `oma agent spawn`. | JSON-output |
| **Antigravity CLI/IDE** | `oma agent spawn` via de `agy`-runtime; native custom subagenten zijn niet vereist | Duurzame receipt en poll van resultaatbestand |
| **Cursor** | Gebruikt waar beschikbaar de gegenereerde Cursor-integratie; anders `oma agent spawn` | Poll van resultaatbestand |
| **OpenCode / pi** | Gebruikt de in-process extension bridge wanneer geselecteerd; cross-vendor werk gebruikt `oma agent spawn` | Poll van resultaatbestand |
| **CLI-fallback** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Poll van een op bewijs gebaseerd resultaat |

Binnen Claude Code gebruikt de workflow direct de `Agent`-tool:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Meerdere Agent-tool-calls in hetzelfde bericht draaien echt parallel, zonder sequentieel te wachten.

Dezelfde dispatchregel geldt voor alle vendors:

1. Los `target_vendor_for_agent` op uit `.agents/oma-config.yaml`.
2. Komt die overeen met de vendor van de huidige runtime, gebruik dan het native agentbestand van die vendor.
3. Komt die niet overeen, gebruik dan alleen voor die agent `oma agent spawn`.

---

## Agenten monitoren

### Individuele agentstatus controleren

```bash
oma agent status <session-id> <agent-id>
```

Drukt `{agent-id}:{status}` af, bijvoorbeeld `backend:running`.

---

## Sessie-ID-strategie

Sessie-ID's groeperen agenten die aan dezelfde feature werken. Best practices:

- **Eén sessie per feature:** alle agenten voor "user authentication" delen `session-auth-01`
- **Formaat:** gebruik beschrijvende ID's: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **Automatisch gegenereerd:** `/work` gebruikt de `sid` van de hook, of zonder hook een ID in formaat `YYYYMMDD-HHmmss`
- **Herbruikbaar voor iteratie:** gebruik dezelfde sessie-ID wanneer je agenten opnieuw spawnt voor verfijningen

Sessie-ID's bepalen:
- welke rungebonden geheugenbestanden agenten lezen en schrijven (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`);
- hoe resultaten in het eindrapport worden gegroepeerd.

---

## Tips voor parallelle uitvoering

### Wel doen

1. **Leg API-contracten eerst vast.** Draai `/plan` vóór je implementatieagenten spawnt, zodat frontend- en backendagenten endpoints, request/response-schema's en foutformaten delen.

2. **Gebruik één sessie-ID per feature.** Zo blijft agentoutput gegroepeerd.

3. **Wijs aparte werkruimtes toe.** Gebruik altijd `-w` om agenten te isoleren:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Monitor actief.** Controleer `oma agent status` om problemen vroeg te zien; een falende agent verspilt beurten als je hem niet snel opmerkt.

5. **Draai QA na implementatie.** Spawn de QA-agent sequentieel wanneer alle implementatieagenten klaar zijn:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Itereer met respawns.** Als output verfijning nodig heeft, spawn je de agent opnieuw met de oorspronkelijke taak plus correctiecontext. Begin geen nieuwe sessie.

7. **Start bij twijfel met `/oma-mode`.** De modus kiest de route op basis van je doel. Kies `/work` wanneer je de door de PM geleide flow met één QA-ronde over het hele resultaat wilt.

### Niet doen

1. **Laat geen twee agenten dezelfde bestanden wijzigen.** Ze overschrijven elkaars werk. Geef elke agent eigen bestanden, of een eigen worktree: `--isolation worktree` voor één spawn, [`oma run worktrees` en `oma run merge`](../cli-interfaces/commands.md#run-worktrees) voor de taken van een plan.

2. **Draai niet meer dan 3 agenten tegelijk.** Meer gelijktijdige agenten zijn niet altijd sneller. Elke agent heeft geheugen en CPU nodig. De standaard 3 is voor de meeste systemen afgestemd.

3. **Sla de planstap niet over.** Agenten spawnen zonder plan leidt tot misalignment, bijvoorbeeld wanneer frontend en backend verschillende API-vormen bouwen.

4. **Negeer mislukte agenten niet.** Het werk van een mislukte agent is onvolledig. Controleer de gestructureerde claim of het rungebonden resultaatbestand op de faalreden, pas de prompt aan en spawn opnieuw.

5. **Meng sessie-ID's voor gerelateerd werk niet.** Backend- en frontendagenten voor dezelfde feature moeten één sessie-ID delen zodat de orchestrator kan coördineren.

---

## End-to-end voorbeeld

Een complete parallelle workflow voor een authenticatiefunctie:

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## Zie ook

- [Agentresultaten en hervatten](../guide/agent-results-and-resume.md): runreceipts, claims en `oma agent resume`
- [Gids voor multi-agentprojecten](../guide/multi-agent-project.md)
- [Modellen per agent](../guide/per-agent-models.md)
- [De workflow /work](./workflows.md#work)
- [Referentie van CLI-commando's](../cli-interfaces/commands.md)
