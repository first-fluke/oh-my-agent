---
title: Wykonywanie równoległe
description: Uruchamiaj równolegle wiele ról dispatchu OMA z bieżącą składnią CLI, plikami zadań, trybem inline, izolacją workspace'ów, rozstrzyganiem modeli i dostawców, monitorowaniem, identyfikatorami sesji oraz wzorcami odzyskiwania.
---

# Wykonywanie równoległe {#parallel-execution}

oh-my-agent uruchamia równolegle wielu wyspecjalizowanych agentów. Na przykład agenci backendu, frontendu i mobile mogą pracować nad osobnymi częściami aplikacji, a orkiestrator koordynuje ich przez trwały stan uruchomienia i potwierdzenia.

---

## oma agent spawn: uruchamianie pojedynczego agenta {#agentspawn-single-agent-spawning}

### Podstawowa składnia {#basic-syntax}

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Parametry {#parameters}

| Parametr | Wymagany | Opis |
|-----------|----------|-------------|
| `agent-id` | Tak | Kanoniczna rola dispatchu: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` lub `explore` |
| `prompt` | Tak | Opis zadania (ciąg w cudzysłowie albo ścieżka do pliku promptu) |
| `session-id` | Tak | Grupuje agentów pracujących nad tą samą funkcją. Format: `YYYYMMDD-HHmmss` albo dowolny unikatowy ciąg. |
| `options` | Nie | Zobacz tabelę opcji poniżej |

### Opcje {#options}

| Flaga | Skrót | Opis |
|------|-------|-------------|
| `--workspace <path>` | `-w` | Katalog roboczy agenta. Agent modyfikuje pliki tylko w tym katalogu. |
| `--vendor <vendor>` | | Nadpisuje dostawcę CLI dla tego uruchomienia (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` lub `pi`). |
| `--resumed-from <run-id>` |  | Łączy retry z poprzednim uruchomieniem opartym na dowodach. |
| `--fallback-vendors <vendors>` |  | Uporządkowane, rozdzielone przecinkami fallbacki dostawców, gdy główny dostawca nie może działać. |
| `--task-id <id>` |  | Wiąże uruchomienie z identyfikatorem zadania z planu sesji. |
| `--isolation <mode>` |  | `worktree` tworzy świeży git worktree w tymczasowym katalogu worktree OMA. Worktree pozostaje z niezatwierdzonymi zmianami agenta, aby można było je przejrzeć, zatwierdzić i scalić albo odrzucić. |
| `--read-only` |  | Dla recenzenta: agent nie zmienia żadnego pliku, a jego odpowiedź jest zapisywana jako raport. |
| `--edit-only` |  | Zatwierdza edycje plików i nic więcej. Agent nie uruchamia żadnych poleceń, więc sprawdzenia wykonuje proces nadrzędny. Dostawca bez takiego trybu odmawia uruchomienia. |
| `--model-id <id>` |  | Uruchamia na tym modelu, zapisanym tak, jak oczekuje docelowe CLI. Zastępuje skonfigurowany plan dla tego uruchomienia, łącznie z poziomem wysiłku i trasą dostawcy. |

`--read-only`, `--edit-only` i brak obu to trzy poziomy uprawnień uruchomienia. Bez obu agent działa z flagą automatycznego zatwierdzania dostawcy.

| Dostawca | `--edit-only` przekazuje | Skutek |
|----------|--------------------------|--------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Edycje są stosowane; powłoka jest niedostępna |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Edycje są stosowane; powłoka jest odrzucana |
| Antigravity | `--mode accept-edits` | Edycje są stosowane; powłoka jest odrzucana |
| Qwen Code | `--approval-mode auto-edit` | Edycje są stosowane; powłoka jest niedostępna. Qwen resetuje tryb w folderze, któremu nie ufa |
| Kiro | `--trust-tools=fs_read,fs_write` | Edycje są stosowane; powłoka jest odrzucana |
| Codex | `--sandbox workspace-write` | Codex nie ma reguły na poziomie narzędzi: powłoka działa w piaskownicy, zapisy pozostają w workspace, a sieć jest wyłączona |
| pi | `--exclude-tools bash,powershell` | Narzędzia powłoki są usunięte |
| Cursor, OpenCode, Kilo, Kimi | (brak) | Odrzucane, chyba że `vendors.<id>.edit_only_flag` wskazuje ograniczenie |

Pierwsze sześć wierszy uruchomiono na zainstalowanych CLI 2026-11-16 (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor jest odrzucany, ponieważ jego narzędzie powłoki uruchamiało się bez `--force`, zarówno z `--sandbox enabled`, jak i bez niego. Własne reguły zezwoleń użytkownika u dostawcy nadal działają niezależnie od tych flag.

### Przykłady {#examples}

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

## Równoległe uruchamianie z procesami w tle {#parallel-spawning-with-background-processes}

Aby uruchomić wielu agentów jednocześnie, użyj procesów powłoki działających w tle:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

Znak `&` uruchamia każdego agenta w tle. `wait` blokuje działanie do czasu zakończenia wszystkich procesów działających w tle.

### Wzorzec uwzględniający workspace {#workspace-aware-pattern}

Zawsze przydzielaj osobne workspace'y podczas równoległego uruchamiania, aby zapobiec konfliktom plików:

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

## oma agent batch: jedna sesja na pozycję z listy zadań {#agentbatch-worklist}

Użyj przetwarzania wsadowego, gdy wiele pozycji ma tę samą postać, na przykład pliki do przetłumaczenia albo moduły do migracji. Pozycja jest gotowa wtedy, gdy potwierdzi to polecenie, a nie agent.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` to plik z jedną pozycją w wierszu (`-` czyta stdin). Puste wiersze i komentarze `#` są pomijane, a duplikaty usuwane.
- `--check` to polecenie, które kończy się kodem 0, gdy pozycja jest gotowa. `{item}` jest zastępowane pozycją w każdym argumencie; polecenie uruchamia się bez powłoki.
- `<prompt-template>` to plik zawierający `{item}`. Każda sesja otrzymuje wyrenderowany szablon, polecenie sprawdzające i bieżący wynik sprawdzenia.

Wsad najpierw uruchamia sprawdzenie dla każdej pozycji i pomija te, które już przechodzą. Każda pozostała pozycja dostaje jedną sesję agenta na próbę, a proces nadrzędny ponownie uruchamia sprawdzenie po sesji. Czyste zakończenie agenta się nie liczy: liczy się wyłącznie sprawdzenie. Ponowne uruchomienie tego samego polecenia wznawia wsad, bo sprawdzenie rozstrzyga, co jeszcze zostało.

| Flaga | Opis |
|-------|------|
| `--vendor <vendor>` | Dostawca CLI dla każdej pozycji |
| `--fallback-vendors <vendors>` | Dostawcy, na których należy przełączać się po kolei, gdy bieżący ciągle zawodzi |
| `--model-id <id>` | Model dla głównego dostawcy; dostawcy rezerwowi używają własnej konfiguracji |
| `--edit-only` | Zatwierdzaj edycje plików i nic więcej |
| `--concurrency <count>` | Liczba sesji działających jednocześnie (domyślnie 3) |
| `--max-attempts <count>` | Liczba sesji na pozycję przed zgłoszeniem niepowodzenia (domyślnie 2) |
| `--dry-run` | Uruchom sprawdzenia i wypisz, co zostałoby uruchomione |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Takie samo znaczenie jak w `oma agent spawn` |

Awaria dostawcy to uruchomienie kończące się kodem innym niż 0 lub 3, co oznacza błąd samego CLI dostawcy (limit, uwierzytelnianie, awaria). Nie zużywa ona próby. Po dwóch awariach dostawcy z rzędu wsad przechodzi do kolejnego dostawcy rezerwowego; gdy żaden nie został, zatrzymuje się i zgłasza pozostałe pozycje jako `not-run`, aby wyczerpany dostawca nie dostawał reszty listy.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

Raport trafia do `.agents/results/batch-<timestamp>/report.json` z jednym wpisem na pozycję: `already-passing`, `fixed`, `failed` albo `not-run`. Polecenie kończy się kodem 1, gdy dowolna pozycja ma status `failed` lub `not-run`.

---

## Konfiguracja wielu CLI {#multi-cli-configuration}

oh-my-agent kieruje każdego agenta do odpowiedniego CLI przez `model_preset` w `.agents/oma-config.yaml`. Wybierz wbudowany preset dla używanego dostawcy i opcjonalnie nadpisz poszczególnych agentów.

### Przykład konfiguracji {#configuration-example}

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Wbudowane presety: `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` i `mixed`. Szczegóły znajdziesz w [Modelach per agent](../guide/per-agent-models.md).

### Rozstrzyganie dostawcy {#vendor-resolution}

Gdy `oma agent spawn` ustala, którego CLI użyć:

| Priorytet | Źródło | Przykład |
|----------|-------|---------|
| 1 (najwyższy) | Flaga `--vendor` | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | Nadpisanie `agents:` w `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | Domyślne wartości agenta aktywnego `model_preset` | wyszukiwanie presetu dla roli agenta |

Flaga `--vendor` zawsze wygrywa. Jeśli nie podano flagi, system sprawdza nadpisania `agents:`, następnie domyślne wartości presetu, a potem skonfigurowane CLI zapasowe. Przy `model_preset: auto` model dostarczają natywne ustawienia bieżącego runtime'u.

---

## W Orca {#inside-orca}

W [Orca](https://github.com/stablyai/orca) oma zachowuje treść przebiegu (role, plany, reguły przeglądu i sędziego, potwierdzenia dowodów), a Orca uruchamia workery. Sesja liczy się jako sesja Orca, gdy jej środowisko zawiera `ORCA_CLI_COMMAND` albo `ORCA_TERMINAL_HANDLE`; Orca ustawia je dla każdego uruchamianego agenta. Żaden klucz konfiguracji oma nie wybiera tej ścieżki.

| Co | Poza Orcą | W Orca |
|---|---|---|
| Dispatch | Natywny subagent, gdy dostawca się zgadza, w przeciwnym razie `oma agent spawn` | Każdy agent jest workerem Orca: `orca orchestration worker-start --agent <vendor>`, z `--model` i `--effort`, gdy konfiguracja przypina model. Rolę może wykonać dowolny dostawca zainstalowany w Orca |
| Stan zadań | Pliki `task-board-*.md` i `progress-*.md` | Zadania Orca tworzone przez `orca orchestration task-create --deps` |
| Oczekiwanie | Powiadomienia o ukończeniu albo odpytywanie `oma agent status` i plików postępu | Koordynator kończy turę; Orca budzi go, gdy worker wyśle `worker_done` albo zada pytanie. Bez odpytywania |
| Zbyt wczesne zatrzymanie | Hook Stop odsyła workflow trwały do pracy | Hook Stop nie interweniuje, bo nie widzi workerów. Jeśli koordynator zatrzyma się zbyt wcześnie, powiedz mu, żeby kontynuował |
| Dowody | Potwierdzenia `oma agent begin`/`verify`/`finish` | Bez zmian. Każdy worker sam uruchamia te polecenia, a potwierdzenie zapisuje dostawcę workera |
| Recenzenci tylko do odczytu | `oma agent spawn --read-only` | Tylko przez instrukcję: specyfikacja workera mówi „do not edit files” |
| Limity kosztu i czasu | `session.quota_cap`, `session.execution` | Nie są stosowane. Oba liczą tylko uruchomienia `oma agent spawn` |
| Harmonogramy | `oma schedule` | `orca automations`; `oma schedule` wypisuje wskazówkę, która tam odsyła |

Dwie rzeczy pozostają w Orca przy `oma agent spawn`: listy robocze `oma agent batch` oraz agenci pod `model_preset: free`, ponieważ routing FreeLLMAPI istnieje tylko w ścieżce spawn.

Agent odczytuje procedurę workerów z `orca skills get orchestration` w czasie działania, więc podąża za zainstalowaną wersją Orca. Sama reguła znajduje się w `.agents/skills/_shared/core/dispatch.md`.

---

## Metody uruchamiania właściwe dla dostawcy {#vendor-specific-spawn-methods}

Mechanizm uruchamiania zależy od IDE/CLI:

| Dostawca | Sposób uruchamiania agentów | Obsługa wyników |
|--------|----------------------|-----------------|
| **Claude Code** | Zadania tego samego dostawcy używają narzędzia Agent z `.claude/agents/{name}.md`; zadania między dostawcami przechodzą do `oma agent spawn`. | Powiadomienie dla każdego agenta |
| **Codex CLI** | Zadania tego samego dostawcy używają natywnych agentów niestandardowych z `.codex/agents/{name}.toml`; zadania między dostawcami przechodzą do `oma agent spawn`. | Wyjście JSON |
| **Antigravity CLI/IDE** | `oma agent spawn` przez runtime `agy`; niestandardowi natywni subagenci nie są wymagani | Trwałe potwierdzenie i odpytywanie pliku wyniku |
| **Cursor** | Używa wygenerowanej integracji Cursor, jeśli jest dostępna; w przeciwnym razie `oma agent spawn` | Odpytywanie pliku wyniku |
| **OpenCode / pi** | Przy wybraniu korzysta z mostka rozszerzeń działającego w procesie; praca między dostawcami używa `oma agent spawn` | Odpytywanie pliku wyniku |
| **CLI Fallback** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Odpytywanie wyniku opartego na dowodach |

Podczas pracy w Claude Code workflow korzysta bezpośrednio z narzędzia `Agent`:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Wiele wywołań narzędzia Agent w tej samej wiadomości wykonuje się naprawdę równolegle, bez sekwencyjnego oczekiwania.

Ta sama reguła dispatchu dotyczy wszystkich dostawców:

1. Rozstrzygnij `target_vendor_for_agent` z `.agents/oma-config.yaml`
2. Jeśli pasuje do dostawcy bieżącego runtime'u, użyj natywnego pliku agenta tego dostawcy
3. Jeśli nie pasuje, użyj `oma agent spawn` tylko dla tego agenta

---

## Monitorowanie agentów {#monitoring-agents}

### Sprawdzanie statusu pojedynczego agenta {#checking-individual-agent-status}

```bash
oma agent status <session-id> <agent-id>
```

Wypisuje `{agent-id}:{status}`, na przykład `backend:running`.

---

## Strategia identyfikatorów sesji {#session-id-strategy}

Identyfikatory sesji grupują agentów pracujących nad tą samą funkcją. Dobre praktyki:

- **Jedna sesja na funkcję:** wszyscy agenci pracujący nad „user authentication” współdzielą `session-auth-01`
- **Format:** używaj opisowych ID: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **Generowanie automatyczne:** `/work` używa `sid` hooka, a bez hooka identyfikatora w formacie `YYYYMMDD-HHmmss`
- **Możliwość ponownego użycia w iteracji:** użyj tego samego ID sesji przy ponownym uruchamianiu agentów z poprawkami

Identyfikatory sesji określają:
- które pliki pamięci przypisane do uruchomienia agenci odczytują i zapisują (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- jak wyniki są grupowane w raporcie końcowym

---

## Wskazówki dotyczące wykonywania równoległego {#tips-for-parallel-execution}

### Rób {#do}

1. **Najpierw zablokuj kontrakty API.** Uruchom `/plan` przed agentami implementacji, aby agenci frontendu i backendu uzgodnili endpointy, schematy żądań/odpowiedzi oraz formaty błędów.

2. **Używaj jednego ID sesji na funkcję.** Dzięki temu wyniki agentów są zgrupowane.

3. **Przydziel osobne workspace'y.** Zawsze używaj `-w`, aby odizolować agentów:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Aktywnie monitoruj.** Sprawdzaj `oma agent status`, aby wcześnie wychwytywać problemy. Agent, który zawiedzie, marnuje tury, jeśli nie zostanie szybko zauważony.

5. **Uruchom QA po implementacji.** Uruchom agenta QA sekwencyjnie, gdy wszyscy agenci implementacji zakończą pracę:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Iteruj przez ponowne uruchomienia.** Jeśli wynik agenta wymaga dopracowania, uruchom go ponownie z pierwotnym zadaniem i kontekstem korekty. Nie rozpoczynaj nowej sesji.

7. **Zacznij od `/oma-mode`, jeśli nie masz pewności.** Wybiera trasę na podstawie Twojego celu. Wybierz `/work`, gdy chcesz przepływu prowadzonego przez PM z jednym przebiegiem QA dla całego wyniku.

### Nie rób {#do-not}

1. **Nie pozwalaj dwóm agentom zmieniać tych samych plików.** Nadpisują sobie pracę. Daj każdemu agentowi własne pliki albo własny worktree: `--isolation worktree` dla pojedynczego uruchomienia, [`oma run worktrees` i `oma run merge`](../cli-interfaces/commands.md#run-worktrees) dla zadań planu.

2. **Nie uruchamiaj więcej niż 3 agentów naraz.** Większa liczba równoległych agentów nie zawsze oznacza szybszą pracę. Każdy agent potrzebuje pamięci i CPU. Domyślna wartość 3 jest dostrojona do większości systemów.

3. **Nie pomijaj etapu planu.** Uruchamianie agentów bez planu prowadzi do rozbieżnych implementacji: frontend buduje się wtedy przeciwko jednemu kształtowi API, a backend przeciwko innemu.

4. **Nie ignoruj agentów, którzy zawiedli.** Praca nieudanego agenta jest nieukończona. Sprawdź jego ustrukturyzowane zgłoszenie albo wynik przypisany do uruchomienia, znajdź przyczynę i popraw prompt, a następnie uruchom agenta ponownie.

5. **Nie mieszaj identyfikatorów sesji dla powiązanych zadań.** Jeśli agenci backendu i frontendu pracują nad tą samą funkcją, muszą współdzielić ID sesji, aby orkiestrator mógł ich koordynować.

---

## Przykład od początku do końca {#end-to-end-example}

Kompletny workflow równoległego wykonywania dla funkcji uwierzytelniania użytkownika:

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

## Zobacz także {#see-also}

- [Wyniki agentów i wznawianie](../guide/agent-results-and-resume.md): potwierdzenia uruchomień, zgłoszenia i `oma agent resume`
- [Przewodnik po projekcie wieloagentowym](../guide/multi-agent-project.md)
- [Modele per agent](../guide/per-agent-models.md)
- [Workflow /work](./workflows.md#work)
- [Referencja poleceń CLI](../cli-interfaces/commands.md)
