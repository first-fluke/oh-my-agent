---
title: "Przewodnik: Wyniki agenta i wznawianie"
sidebar_label: Wyniki i wznawianie
description: Zapisuj pracę agentów za pomocą weryfikowalnych zgłoszeń, poznaj automatyczne ponowne sprawdzenia, przywracaj zmienione dostarczone pliki i wznawiaj nieukończone sesje.
---

# Wyniki agenta i wznawianie

OMA traktuje wynik agenta jako zapis dowodowy, a nie tylko kod wyjścia procesu. Rekord uruchomienia przechowuje identyfikatory zadania i sesji, hashe drzewa roboczego, pokwitowania sprawdzeń, zmienione pliki, otwarte punkty (`unresolved`), notatki (`notes`) oraz hashe dostarczonych plików.

Stosuj ten cykl życia bezpośrednio dla natywnych agentów. Przepływy pracy i `oma agent spawn` tworzą te same rekordy i pozostawiają krok końcowy procesowi nadrzędnemu. Definicje znajdziesz w słowniku: [Rekord uruchomienia i zgłoszenie](../getting-started/glossary.md#run-record-and-claim), [Ponowne sprawdzenie](../getting-started/glossary.md#recheck) oraz [Plan](../getting-started/glossary.md#plan).

## Gdy zadanie nie zostało zaakceptowane {#when-a-task-is-not-accepted}

Najpierw uruchom `oma agent resume SESSION_ID --dry-run`. Polecenie nic nie uruchamia, nic nie zmienia i podaje status oraz powód dla każdego zadania w sesji. Na tej podstawie wybierz kolejny krok:

| Status i powód | Co to oznacza | Następny krok |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Sprawdzenie jeszcze nie działało, po nim zmienił się plik lub zależność albo nie powiodło się wyłącznie w sesji agenta | Uruchom `oma agent resume SESSION_ID --no-agents`. OMA uruchomi sprawdzenia i zgłoszenie utrzyma się, jeśli przejdą |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Inne zadanie nie jest skończone i zmieniło plik dostarczony przez to zadanie | Uruchom `oma agent resume SESSION_ID`. Najpierw uruchomi agenta dla tamtego zadania. To zadanie znów będzie ważne, gdy nowe zgłoszenie wymieni ten plik |
| `ready`, `due: "agent"` | Praca nie jest skończona: sprawdzenie kończy się błędem, `unresolved` wymienia otwarty punkt albo agent zakończył się błędem | Napraw to samodzielnie lub uruchom `oma agent resume SESSION_ID`, aby uruchomić agenta |
| `ready` lub `blocked`, `... If something else than the files is the reason, ...` | Sprawdzenie nie powiodło się i od tamtej pory nic się nie zmieniło. Praca może być błędna, ale przyczyną może być też piaskownica, wygasłe logowanie albo niedostępna usługa | Jeśli to nie wina pracy, usuń przyczynę i [uruchom sprawdzenie ponownie](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | Praca nie jest skończona, a OMA nie może uruchomić agenta, bo polityka to `manual` (domyślna). Reszta powodu podaje przyczynę | Napraw to samodzielnie lub zacznij nowe uruchomienie |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | Sprawdzenia przechodzą, ale dostarczony plik się zmienił i żadne późniejsze zgłoszenie nie wymienia go w obecnym stanie | [Przywróć plik lub zgłoś jego nową zawartość](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | Sprawdzenia przechodzą, ale w zgłoszeniu brakuje wymaganej decyzji, pola lub dostarczonego pliku | Rozpocznij jedno nowe uruchomienie z poprawionym zgłoszeniem |
| `blocked`, `A dependency is blocked, failed or still running` | To zadanie czeka na inne zadanie | Najpierw rozstrzygnij tamto zadanie |
| `blocked`, `TASK has to be settled first, because ...` | Tamto zadanie zmieniło plik dostarczony przez to zadanie. Nie jest ukończone, a OMA nie może uruchomić dla niego agenta | [Najpierw rozstrzygnij tamto zadanie](#files-that-several-tasks-write). Przywróć plik tylko wtedy, gdy nikt go już nie kontynuuje |
| `blocked`, `Attempt limit reached` | Limit prób z planu został wyczerpany, więc nowe uruchomienie nie jest możliwe | Napraw to samodzielnie |
| `running`, ale nikt nad nim nie pracuje | Nikt nie zakończył natywnego uruchomienia | Zakończ je zgłoszeniem ze statusem `partial` lub `failed` |

**Aby naprawić samodzielnie**, zmień pliki i uruchom `oma agent resume SESSION_ID --no-agents`. OMA uruchomi sprawdzenie ponownie, ponieważ zmienił się plik, a stare zgłoszenie utrzyma się, jeśli sprawdzenie przejdzie. Nie wymaga to nowego zgłoszenia, nowego uruchomienia ani kolejnej próby i działa także przy `retry_policy: "manual"`.

**Uruchom ponownie nieudane sprawdzenie**, gdy pliki są poprawne, a przyczyną było coś innego, na przykład piaskownica bez dostępu do sieci albo niedostępna usługa. Usuń tę przyczynę, a następnie uruchom `oma agent resume SESSION_ID --no-agents --rerun-failed`. To również nie wymaga nowego zgłoszenia, nowego uruchomienia ani kolejnej próby.

**Rozpocznij nowe uruchomienie**, gdy żadne z tych rozwiązań nie pomoże. Zakończone uruchomienie zachowuje swoje zgłoszenie. Nowe uruchomienie jest więc potrzebne, gdy otwarty punkt został rozwiązany lub był tylko uwagą (tym razem wpisz ją do `notes`), albo gdy brakuje wymaganej decyzji.

Wznowić można tylko sesję z planem. Bez planu powód znajduje się w `unresolved` w wyniku `finish`.

## Cykl życia w skrócie

| Krok | Polecenie | Zapisuje | Zachowaj |
| --- | --- | --- | --- |
| 1. Kontrakt | Edytuj `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` i `required_checks` zadania | ID sesji, ID zadania |
| 2. Start | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Rekord uruchomienia ze statusem `running` | `runId`, `claimPath` |
| 3. Kontekst (opcjonalnie) | `oma agent context AGENT --difficulty Medium` | Nic | Kontekst promptu |
| 4. Weryfikacja | `oma agent verify RUN_ID --required` | Jedno pokwitowanie na sprawdzenie (JSON na stdout, wyjście sprawdzeń na stderr) | Kod wyjścia |
| 5. Zgłoszenie | Zapisz JSON w `claimPath` | Plik zgłoszenia | Nic |
| 6. Zakończenie | `oma agent finish RUN_ID CLAIM_PATH` | Zgłoszenie, potem brakujące lub nieaktualne sprawdzenia uruchamiane przez OMA, a następnie status końcowy | `status` |
| 7. Wznawianie | `oma agent resume SESSION_ID --dry-run`, `--no-agents` lub bez obu | Nic przy `--dry-run`; w przeciwnym razie raport postępu i podjęte decyzje | Status na zadanie |

`oma agent spawn` wykonuje kroki 2 i 6 za Ciebie: proces nadrzędny rozpoczyna uruchomienie i finalizuje je po zakończeniu procesu potomnego, łącznie z ewentualnym ponownym sprawdzeniem.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

Zgłoszenie może też bezpośrednio podać `partial`, `blocked` lub `failed`. `finish` nigdy nie podnosi statusu zgłoszenia, a niezerowy kod wyjścia oznacza `failed` dla każdego uruchomienia. Z `--no-recheck` uruchomienie bez żadnego pokwitowania kończy się jako `partial`. Uruchomienie z pokwitowaniami kończy się jako `failed`, gdy przypięte sprawdzenie brakuje, nie powiodło się lub jest starsze niż zmiana danych wejściowych. Zmiana poza zadeklarowanymi `inputs` pozostawia status `completed` z komunikatem `Nobody has checked this`.

## Rozpocznij natywne uruchomienie {#start-a-native-run}

Najpierw zdefiniuj zadanie, `acceptance_criteria` i `required_checks` w `.agents/results/plan-SESSION_ID.json`:

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Zastąp zadanie, kryterium i sprawdzenie rzeczywistym kontraktem akceptacji projektu. Opcjonalne `inputs` zawęża hashowanie do zadeklarowanych plików lub folderów względnych wobec projektu. Wymień wszystko, co czytają sprawdzenia, w tym testy, konfigurację i pliki zależności. Jeśli nie masz pewności, pomiń `inputs`; wtedy liczy się całe drzewo. Pliki ignorowane przez Gita w zadeklarowanym folderze nie liczą się (np. `__pycache__`), chyba że Git ignoruje wszystko w tym folderze. Zadeklaruj ignorowany plik lub folder jawnie, jeśli sprawdzenie od niego zależy.

Z katalogu głównego projektu rozpocznij uruchomienie:

```bash
oma agent begin docs docs demo-1 --workspace .
```

Polecenie wypisuje JSON z wygenerowanym UUID `runId` oraz `claimPath`:

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` tworzy rekord uruchomienia w `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` i zapisuje migawkę kontraktu zadania. Jeśli wcześniejsze uruchomienie pracowało już nad tym samym zadaniem, `begin` wypisuje na stderr, co tamto uruchomienie zostawiło do zrobienia.

## Załaduj kontekst i wykonaj zadanie

Załaduj referencje wybrane przez graf przed rozpoczęciem edycji:

```bash
oma agent context docs --difficulty Medium
```

Poziom trudności musi być równy `Simple`, `Medium` lub `Complex`. Jeśli brak kontekstu z grafu, popraw definicję zadania albo skorzystaj z udokumentowanej natywnej ścieżki wyszukiwania projektu; nie twórz fikcyjnego pokwitowania.

Wykonaj zadanie w obszarze roboczym zapisanym przez `begin`. Nie zmieniaj planu sesji w trakcie trwania uruchomienia. Jeśli zmienią się kryteria akceptacji lub wymagane sprawdzenia, zaktualizuj plan pod nowym ID sesji i zacznij nowe uruchomienie.

## Zapisz weryfikację

Uruchom wszystkie sprawdzenia przypięte do kontraktu akceptacji:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` wypisuje na stdout wyłącznie JSON: tablicę pokwitowań dla `--required` i `--affected`, pojedyncze pokwitowanie dla `-- <command>`. Wyjście samych sprawdzeń trafia na stderr, więc `oma agent verify RUN_ID --required | jq` działa bez przeszkód.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place` podaje agenta, w którego sesji działało sprawdzenie, wraz ze znakami jego piaskownicy, na przykład `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. Pokwitowanie sprawdzenia uruchomionego we własnym terminalu nie ma pola `place`.

Możesz też zapisać dowolne pojedyncze polecenie:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Liczy się ono do kryterium tylko wtedy, gdy jego polecenie i katalog odpowiadają przypiętemu sprawdzeniu. Inne polecenie, które zakończy się błędem na obecnych plikach, sprawi, że OMA odrzuci zgłoszenie, nawet jeśli wszystkie przypięte sprawdzenia przeszły.

Używaj `--affected PATH...` tylko wtedy, gdy graf ma kompletny wybór testów dla tych ścieżek. Sprawdzenia w ramach uruchomienia wykonują się szeregowo. Niezerowy kod wyjścia oznacza nieudane sprawdzenie. Gdy plik zmieni się w trakcie sprawdzenia lub po nim, OMA uruchomi je ponownie przed zaakceptowaniem zgłoszenia.

## Zapisz i zakończ zgłoszenie

W przypadku zadań podejmujących decyzję architektoniczną, dotyczącą API lub migracji, od której zależy późniejsza praca, zadeklaruj w zadaniu `required_decisions` przed uruchomieniem:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Pomiń to pole, gdy zadanie stosuje się do istniejącej decyzji. Sugerowane tematy wyświetlisz poleceniem `oma state decisions list --agent db-engineer --json`.

Zapisz plik zgłoszenia:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` to `completed`, `partial`, `blocked` lub `failed`.
- `changedFiles` wymienia każdy plik, który zmieniłeś, przeniosłeś lub usunąłeś. OMA zapisuje ich hashe, aby później wiedzieć, które uruchomienie odpowiada za [plik zapisywany przez kilka zadań](#files-that-several-tasks-write).
- `unresolved` wymienia to, czego zadaniu jeszcze brakuje, na przykład niespełnione kryterium lub wątpliwość co do własnej pracy. Każdy wpis w `unresolved` blokuje zgłoszenie, więc w takiej sytuacji zgłoś `partial`.
- `notes` wymienia inne informacje warte uwagi człowieka, na przykład wcześniejszy błąd na `main` lub cudzą zmianę. Notatki niczego nie blokują; `finish`, `resume` i `spawn` je wyświetlają.
- Jeśli wymagane sprawdzenie nie mogło działać albo nie powiodło się wyłącznie z powodu miejsca pracy (brak sieci, brak narzędzia, brak logowania), zgłoś `completed` i opisz to w `notes`. OMA uruchomi sprawdzenie samo. Jeśli `finish` działa w tej samej piaskownicy, sprawdzenie nie powiedzie się tam również i uruchomienie zakończy się na razie jako `failed`. Następna decyzja [w innym miejscu](#run-a-failed-check-again---rerun-failed) uruchomi je jeszcze raz. Sprawdzenie, które nie przechodzi z powodu samej pracy, nie jest takim przypadkiem.
- `artifacts` wymienia zwykłe pliki ze ścieżką od katalogu głównego projektu. `finish` zachowuje kopię każdego dostarczonego pliku do 10 MB obok rekordów uruchomień.
- Używaj `verificationSkipped` wyłącznie dla niewykonalnego przeglądu; nigdy nie nadpisuje nieudanego sprawdzenia.

Istotne decyzje umieść w opcjonalnej tablicy `decisions`:

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

Brak wymaganej decyzji pozostawia wynik jako `partial`, nawet gdy sprawdzenia przechodzą. Decyzje z innego zadania lub innej próby nie liczą się.

Zakończ natywne uruchomienie po zapisaniu zgłoszenia:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Możesz użyć `claimPath` z `begin` lub innej nazwy pliku zapisanego podczas uruchomienia. `finish` odrzuca dwa rodzaje plików i pozostawia uruchomienie otwarte:

- plik zapisany przed rozpoczęciem uruchomienia, oraz
- `claimPath` innego uruchomienia.

`finish` najpierw zapisuje zgłoszenie, a potem uruchamia brakujące lub nieaktualne przypięte sprawdzenia. Jeśli limit czasu przerwie `finish`, zgłoszenie pozostaje zapisane i kolejne `oma agent resume` kontynuuje od tego miejsca. Gdy OMA uruchamia te sprawdzenia, `oma agent status` zgłasza `running`. Jeśli w tym samym katalogu pracuje inne uruchomienie, `finish` pozostawia zmiany spoza `inputs` kolejnemu `resume`. Uruchomienie może wtedy zakończyć się jako `completed`, a `resume` mimo to odpowie `ready`.

`finish` wypisuje rekord uruchomienia z `checksRun` (liczbą sprawdzeń uruchomionych przez OMA) oraz `changed` (plikami zmienionymi od sprawdzeń zgłoszenia). Pokwitowanie takiego sprawdzenia zawiera `"recheck": true`. Pole `recheck` w rekordzie podaje, kiedy OMA zaakceptowało zgłoszenie, co było otwarte i jakie pliki się zmieniły:

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` kończy się kodem `0` tylko wtedy, gdy uruchomienie kończy się jako `completed`.

`finish` odmawia zakończenia zarządzanego uruchomienia rozpoczętego przez `oma agent spawn`; należy ono do procesu nadrzędnego.

## Zachowanie spawn i uruchomień natywnych

`oma agent spawn` tworzy uruchomienie, wstrzykuje identyfikator uruchomienia i instrukcje zgłoszenia do promptu potomnego, przechwytuje kod wyjścia potomka i po jego zakończeniu uruchamia brakujące lub nieaktualne przypięte sprawdzenia. Potomek w trybie tylko do odczytu kończy ostatnią wiadomość jedną linią `OMA_RESULT_JSON: {...}`; rodzic ją zapisuje, a resztę zachowuje jako raport w `.agents/results/`. Gdy uruchomiony agent zakończy się błędem, końcówka jego wyjścia trafia do `RUN_ID.output.txt` obok rekordu uruchomienia.

Czytelne dla człowieka raporty w `.agents/results/` i notatki w `.agents/state/memories/` pomagają śledzić postęp. Rekord uruchomienia w `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` stanowi dowód używany do ponownego użycia i wznawiania. W samodzielnie uruchomionej sesji Codex sprawdź [Uprawnienia Codex](./codex-permissions.md), aby agenci mogli zapisywać pliki w `.agents/`.

## Inspekcja i wznawianie sesji

Najpierw sprawdź, co zrobiłoby OMA, bez uruchamiania czegokolwiek:

```bash
oma agent resume demo-1 --dry-run
```

Każde zadanie otrzymuje klasyfikację `reused`, `ready`, `running` lub `blocked`. Po wykonaniu działań `resume` zwraca również `completed` (zaakceptowane właśnie teraz) oraz `failed` (nowy agent również nie dostarczył ważnego dowodu). Dla zadania `ready` pole `due` wskazuje, czy czeka ono na `recheck`, czy na `agent`:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Kluczowe zasady podczas `resume`:

- **Ponowne sprawdzenia nie wymagają `retry_policy: "safe"` i nie zużywają próby.** Sprawdzenie współdzielone przez kilka zadań uruchamia się raz dla danego stanu plików.
- **Co wywołuje ponowne sprawdzenie:** przypięte sprawdzenie jeszcze nie działało, nie powiodło się wyłącznie w innym miejscu, zmieniło się zadeklarowane wejście, zmienił się inny plik w drzewie roboczym albo zadanie nadrzędne ma nowy wynik agenta. Zadanie nadrzędne, które przeszło własne ponowne sprawdzenie, liczy się jako aktualne. Pliki zapisywane przez OMA nie liczą się, podobnie jak pliki tworzone na nowo przy każdym uruchomieniu sprawdzeń, np. raport.
- **Końcowa runda sprawdzeń:** po zakończeniu ostatniego agenta OMA wykonuje jeszcze jedną rundę ponownych sprawdzeń dla zadań ze zmienionymi plikami, a potem sprawdza stan raz jeszcze bez uruchamiania sprawdzeń. Tylko zadanie, które nadal nie przechodzi, którego pliki ciągle się zmieniają albo którego dostarczony plik zmienił się bez późniejszego zgłoszenia, staje się `blocked`.
- **Pliki zapisywane przez kilka zadań:** dostarczony plik, na przykład changelog, nie liczy się jako zmieniony, gdy późniejsze zaakceptowane zgłoszenie wymienia go w obecnym stanie. Jeśli nieukończone zadanie zostawiło go zmienionego, tamto zadanie idzie najpierw. Zobacz [niżej](#files-that-several-tasks-write).
- **Automatyczne ponowienie agenta** wymaga `retry_policy: "safe"`, powtarzalnego promptu i agenta oraz pozostałych prób. Domyślna polityka to `manual`. `max_attempts` w planie wynosi domyślnie `3` łącznie z pierwszą próbą; `--max-attempts` może tę wartość tylko obniżyć, nie podnieść.
- **Kod wyjścia:** `resume` kończy się kodem `0` tylko wtedy, gdy wszystkie zadania zostały zaakceptowane. `--dry-run` zawsze kończy się kodem `0`.

### Ponowne sprawdzenie bez uruchamiania agentów (`--no-agents`)

Aby rano sprawdzić, czy nocna praca nadal się utrzymuje, uruchom:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` wykonuje wszystkie należne ponowne sprawdzenia i rozstrzyga każde zadanie, nawet po upływie limitu czasu sesji, bez uruchamiania żadnego agenta:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

Aby uruchomić również zadania `ready` (`due: "agent"`) w kolejności zależności:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA zapisuje raport postępu w `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` i utrzymuje dzierżawę sesji, aby dwóch koordynatorów nie wznawiało tej samej sesji jednocześnie. `resume` zaczyna nową próbę; nie odtwarza przerwanej rozmowy modelu. Przerwane natywne uruchomienie zakończ przed wznowieniem zgłoszeniem ze statusem `partial` lub `failed`.

### Uruchom ponownie nieudane sprawdzenie (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Sprawdzenie może nie powieść się mimo poprawnych plików: piaskownica agenta nie ma sieci, brakuje narzędzia, wygasło logowanie albo usługa była niedostępna. Wtedy żadna zmiana pliku nie pomoże.

Najczęstszy przypadek OMA rozstrzyga samo. Sprawdzenie, które nie powiodło się w sesji agenta, uruchamia się jeszcze raz, gdy ktoś podejmuje decyzję w innym miejscu: na przykład gdy uruchamiasz `resume` w swoim terminalu albo gdy rodzic uruchomionego agenta kończy uruchomienie.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

W tym samym miejscu sprawdzenie nie uruchamia się ponownie. Niepowodzenie poza każdym agentem jest ostateczne wszędzie, podobnie jak niepowodzenie zapisane przez starsze wydanie. Dzięki temu naprawdę błędne sprawdzenie kończy się niepowodzeniem najwyżej raz w każdym miejscu, a sprawdzenie, które przeszło, liczy się wszędzie.

We wszystkich pozostałych przypadkach usuń przyczynę i poproś o ponowne sprawdzenie:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA uruchomi wtedy ponownie nieudane sprawdzenia każdego zgłoszenia, niezależnie od tego, gdzie zawiodły. Zgłoszenie utrzyma się, jeśli przejdą, a zapis odnotuje, że ktoś o to poprosił. Dodaj `--dry-run`, aby najpierw zobaczyć, o które sprawdzenia chodzi. Opcja nie łączy się z `--no-recheck`.

Nazwa miejsca pochodzi ze środowiska polecenia. Te zmienne wskazują piaskownicę:

| Agent | Zmienne |
| --- | --- |
| Codex | `CODEX_SANDBOX` (tylko na macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Bez takiej zmiennej wnętrze i zewnętrze piaskownicy są dla OMA jednym miejscem. Użyj wtedy `--rerun-failed`. OMA nigdy nie akceptuje zgłoszenia ze względu na jego miejsce.

### Pomijanie automatycznych sprawdzeń (`--no-recheck`)

Ponowne sprawdzenia działają z uprawnieniami osoby lub procesu uruchamiającego `finish`, `resume` lub `spawn`, na kodzie napisanym przez agenta. Rodzic `oma agent spawn` uruchamia je poza piaskownicą agenta; gdy natywny agent sam wywołuje `finish`, działają w jego piaskownicy. Przypinaj tylko sprawdzenia bezpieczne do wielokrotnego uruchamiania.

Przekaż `--no-recheck` do `finish`, `resume` lub `spawn`, gdy nie chcesz, aby OMA uruchamiało sprawdzenia automatycznie:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Z `--no-recheck` o ważności dowodów decydują wyłącznie zadeklarowane `inputs`, a powód wymienia pliki spoza `inputs`, których nikt nie sprawdził:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## Przywracanie zmienionego dostarczonego pliku {#restore-a-changed-delivered-file}

Gdy dostarczony plik (`artifacts`) różni się od zgłoszonego, OMA najpierw uruchamia brakujące lub starsze od zmiany sprawdzenia. Jeśli któreś nie przejdzie, praca nie jest skończona i agent lub człowiek musi nad nią popracować ponownie. Jeśli wszystkie przejdą, `resume` oznacza zadanie jako `blocked` z komunikatem `WORKFLOW_EVIDENCE_FAILURE` i podaje plik oraz oba hashe SHA-256. Dla takiego zadania nie uruchamia agenta nawet przy `retry_policy: "safe"`, aby nikt nie nadpisał ręcznej zmiany. Dopóki sprawdzenie jest jeszcze należne, `--dry-run` zgłasza `ready` (`due: "recheck"`), a powód również wymienia ten plik.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

Najpierw obejrzyj zmiany bez zapisywania czegokolwiek. Powód zawiera polecenie:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` wypisuje JSON na stdout i diff w stylu Gita na stderr:

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

Masz wtedy dwa wyjścia:

1. **Zgłoszona zawartość była właściwa:** przywróć plik bajt po bajcie z kopii zapisanej podczas `finish`:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Albo przywróć tylko wybrane pliki:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA zachowuje kopię zastąpionej zawartości i wypisuje jej ścieżkę w `replaced`. Po przywróceniu zgłoszenie znów obowiązuje (`reused`). Jeśli inne zaakceptowane zgłoszenie wymaga obecnej zawartości, `restore` pozostawia plik bez zmian i kończy się kodem `1`, chyba że wskażesz go jawnie. OMA nie ma kopii pliku powyżej 10 MB, zgłoszenia ze starszego wydania ani po usunięciu przez `oma memory gc`; `restore` informuje o tym i kończy się kodem `1`.
2. **Nowa zawartość jest właściwa:** pozostaw produkt i plan bez zmian i zgłoś nowy plik w nowym uruchomieniu (`begin` / `spawn` z `verify --required`, a plik w `artifacts` lub w `changedFiles`, jeśli zniknął). To uruchomienie może ponownie zapisać ten plik. Zakończy się jako `failed`, jeśli zmieni cokolwiek innego objętego sprawdzeniami, i jako `partial`, jeśli jego zgłoszenie pominie ten plik. Liczy się jako próba, a OMA odrzuca kolejne takie uruchomienie, dopóki zgłoszenie zadania nie zostanie znów zaakceptowane.

### Pliki zapisywane przez kilka zadań {#files-that-several-tasks-write}

Często przyczyną zmiany jest późniejsze zadanie, na przykład gdy trzy kolejne zadania dopisują po linii do `CHANGELOG.md`. Dostarczony plik nie liczy się jako zmieniony, gdy OMA zaakceptowało późniejsze zgłoszenie wymieniające go w obecnym stanie w `artifacts` lub `changedFiles`. To samo dotyczy sytuacji, gdy tamto zadanie przeniosło lub usunęło plik. Wcześniejsze zadanie pozostaje zaakceptowane, a powód wskazuje uruchomienie odpowiadające za plik:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Zniknięte linie o niczym nie rozstrzygają. Sprawdź je jednak, gdy powód o nich wspomina: późniejsze zadanie mogło nadpisać pracę wcześniejszego, a sprawdzenie nie zawsze to wykrywa.

Jeśli ktoś zmieni plik po ostatnim z tych zgłoszeń, wszystkie te zadania stają się `blocked`, a jedna decyzja rozstrzyga je wszystkie. Każdy powód wymienia uruchomienie z ostatnią zaakceptowaną wersją. Przywróć tę wersję lub zgłoś nową w nowym uruchomieniu dowolnego z tych zadań.

Ostatnie z tych zadań może być też nieukończone: jego agent dopisał linię do `CHANGELOG.md`, po czym uruchomienie zakończyło się jako `partial` albo komputer się wyłączył. Nikt nie odpowiada za plik w obecnym stanie i może to zrobić dopiero kolejne zgłoszenie tamtego zadania. Dlatego `resume` puszcza je najpierw, nawet przed zadaniami, na których ono bazuje, o ile ich sprawdzenia przechodzą. Tamte czekają jako `ready` (`due: "recheck"`), a ich powód wymienia zadanie, które idzie pierwsze.

Prompt nowego agenta wymienia pliki pozostawione jako zmienione przez ostatnie uruchomienie, a `oma agent begin` wypisuje to samo na stderr. Nowe zgłoszenie musi wymienić te pliki, chyba że agent przywróci zgłoszoną zawartość. Jeśli nie zrobi żadnej z tych rzeczy, wcześniejsze zadania kończą jako `blocked`. Stają się `blocked` również wtedy, gdy OMA nie może uruchomić agenta dla nieukończonego zadania, na przykład gdy jest `manual`. Rozstrzygnij wtedy tamto zadanie, a wcześniejsze znów będą ważne.

Raport w `.agents/results/` należy wyłącznie do swojego uruchomienia, więc jego zmiana zawsze wymaga decyzji.

## Przykłady wznawiania

| Sytuacja | Działanie | Oczekiwany wynik |
| --- | --- | --- |
| Wymagane sprawdzenie nie działało lub zmieniły się wejścia | Uruchom `oma agent finish` lub `oma agent resume SESSION_ID --no-agents`. | OMA uruchamia brakujące lub nieaktualne sprawdzenia. Jeśli przejdą, zgłoszenie utrzymuje się bez uruchamiania agenta. |
| Wymagane sprawdzenie nie powiodło się | Przed `finish`: popraw pliki i uruchom ponownie `oma agent verify RUN_ID --required`. Po `finish`: popraw pliki i uruchom `oma agent resume SESSION_ID --no-agents`. | OMA uruchamia sprawdzenie ponownie, bo zmienił się plik. Zgłoszenie utrzymuje się, jeśli przejdzie, bez nowego zgłoszenia i bez nowego uruchomienia. |
| Sprawdzenie nie powiodło się z powodu piaskownicy, wygasłego logowania albo niedostępnej usługi | Usuń tę przyczynę, a następnie uruchom `oma agent resume SESSION_ID --no-agents --rerun-failed`. | OMA uruchamia nieudane sprawdzenia ponownie na tych samych plikach. Zgłoszenie utrzymuje się, jeśli przejdą, bez nowego zgłoszenia i bez nowego uruchomienia. |
| Dostarczony plik zmienił się po zgłoszeniu | Uruchom polecenie `oma agent restore` z powodu, najpierw z `--dry-run`, albo zgłoś nową zawartość w nowym uruchomieniu. | Przywrócenie znów daje `reused`; nowe uruchomienie zgłasza nową zawartość. |
| Proces zakończył się przed zapisaniem zgłoszenia | Natywne uruchomienie: zakończ je zgłoszeniem `partial` lub `failed`. Uruchomienie przez `spawn`: nic nie trzeba robić, `resume` widzi, że proces zniknął. Potem uruchom `oma agent resume SESSION_ID --dry-run`. | Zadanie `safe` ma status `ready` (`due: "agent"`); zadanie `manual` ma status `blocked`. |
| Zależność ma nowy wynik agenta | Uruchom `oma agent resume SESSION_ID --no-agents` (lub bez `--no-agents`). | Zależne zadania są najpierw sprawdzane ponownie; agent startuje tylko po nieudanym sprawdzeniu. |
| Zmienił się kontrakt planu | Rozpocznij nową sesję i nowe uruchomienie, gdy plan będzie stabilny. | Nowe uruchomienie zapisuje nowy kontrakt; stare dowody nie są ponownie używane. |
| Zadanie wymaga decyzji | Zapisz je jako `blocked` albo wpisz otwarty punkt w `unresolved`. | Zadanie `manual` pozostaje `blocked`. Dla zadania `safe` `oma agent resume` uruchomi agenta, więc najpierw zdecyduj lub użyj `--no-agents`. |

## Następne kroki

- Komunikaty błędów z `begin`, `verify`, `finish`, `restore` i `resume`: [Rozwiązywanie problemów](./troubleshooting.md#find-your-error)
- Błędy parsowania, brakujące narzędzia dostawców, harmonogramy i nieaktualne dane ewaluacji: [Rozwiązywanie problemów](./troubleshooting.md)
- Definiowanie planów z kontraktami zadań: [Projekty wieloagentowe](./multi-agent-project.md)
