---
title: "Przewodnik: projekty wieloagentowe"
sidebar_label: Projekty wieloagentowe
description: Kompletny przewodnik koordynowania wielu agentów domenowych w obszarach frontendu, backendu, baz danych, urządzeń mobilnych i QA — od planowania po scalanie.
---

# Przewodnik: projekty wieloagentowe

## Kiedy używać koordynacji wieloagentowej

Używaj koordynacji wieloagentowej, gdy funkcja obejmuje wiele domen, na przykład backendowe API, interfejs frontendowy, schemat bazy danych, klienta mobilnego albo przegląd QA, a te domeny mogą rozwijać się równolegle bez zmieniania tych samych plików.

Koordynacja wieloagentowa jest właściwym wyborem, gdy:

- Zadanie obejmuje co najmniej 2 domeny (frontend, backend, mobile, db, QA, debug, pm).
- Między domenami istnieją kontrakty API (np. endpoint REST używany zarówno przez aplikację webową, jak i mobilną).
- Chcesz wykonywać pracę równolegle, aby skrócić czas rzeczywisty.
- Potrzebujesz przeglądu QA po implementacji we wszystkich domenach.

Jeśli zadanie w całości mieści się w jednej domenie, użyj bezpośrednio wyspecjalizowanego agenta.

---

## Pełna sekwencja: od /plan do /review

Zalecany workflow wieloagentowy ma cztery kroki.

```mermaid
flowchart LR
  plan["/plan"] --> planFile["plan-{sessionId}.json"]
  planFile -->|"loaded by"| work["/work"]
  work -.->|"no usable plan"| plan
  work --> spawn["Agents per priority tier (Orca workers, native subagents, or oma agent spawn)"]
  spawn --> review["/review (QA)"]
```

### Krok 1: /plan — wymagania i podział zadań

Workflow `/plan` działa inline (bez uruchamiania subagentów) i tworzy ustrukturyzowany plan.

```text
/plan
```

Co się dzieje:

1. **Zebranie wymagań**: agent PM pyta o użytkowników docelowych, główne funkcje, ograniczenia i środowiska wdrożeniowe.
2. **Analiza wykonalności technicznej**: korzysta ze skonfigurowanego dostawcy inteligencji kodu, aby przeanalizować istniejącą bazę kodu pod kątem kodu do ponownego użycia i wzorców architektonicznych.
3. **Definicja kontraktów API**: projektuje kontrakty endpointów (metoda, ścieżka, schematy żądania/odpowiedzi, uwierzytelnianie, odpowiedzi błędów) i zapisuje je w `.agents/results/api-contracts/` (artefakty uruchomienia), a trwałe specyfikacje przenosi do `docs/plans/contracts/`, gdy są zatwierdzane.
4. **Podział na zadania**: rozbija projekt na zadania możliwe do wykonania, z przypisanym agentem, tytułem, kryteriami akceptacji, poziomem priorytetu (poziom 1 wykonuje się jako pierwszy) i zależnościami.
5. **Pokazanie planu**: przedstawia zadania, agentów, kolejność i kryteria ukończenia, po czym kontynuuje. Pyta tylko wtedy, gdy brakuje decyzji lub upoważnienia.
6. **Zapisanie planu**: zapisuje plan w `.agents/results/plan-{sessionId}.json`, a przy pracy Medium i Complex także tracker w `docs/plans/work/`.

Wynik `.agents/results/plan-{sessionId}.json` jest wejściem dla `/work`.

### Krok 2: /work — wykonanie

```text
/work
```

1. Wczytuje `.agents/results/plan-{sessionId}.json` albo inny plan, który został wskazany lub ma cel tego zlecenia, i podaje, który to plan. Gdy nie ma nadającego się do użycia planu, tworzy go przez `/plan` z tym samym identyfikatorem sesji; zobaczysz ten plan, zanim wystartuje jakikolwiek agent.
2. Ustala [identyfikator sesji](#session-id-strategy) przebiegu.
3. Wybiera referencje umiejętności potrzebne każdemu zadaniu i zapisuje zadania: w `task-board-{sessionId}.md` w katalogu pamięci albo, w sesji Orca, jako zadania Orca z zależnościami. Wybrane referencje to notatki koordynatora; launcher ich nie wymusza.
4. Dispatchuje agentów według poziomu priorytetu (najpierw poziom 1, potem poziom 2 i tak dalej), a zadania z tego samego poziomu działają równolegle. Każdy agent dostaje opis zadania, kontrakty API, kontekst i wybrane referencje. W Orca każdy agent jest workerem Orca; poza nią jest natywnym subagentem, gdy dostawca się zgadza, a w przeciwnym razie używany jest `oma agent spawn`.
5. Czeka na wiadomość, że agent skończył. W Orca koordynator kończy turę, a Orca budzi go, gdy worker złoży raport albo zada pytanie. Tylko gdy host nie wysyła wiadomości, odpytuje `oma agent status` w coraz dłuższych odstępach.
6. Sprawdza każde ukończone zadanie: jego potwierdzenie z wymaganymi sprawdzeniami planu, `oma verify agent` dla zakresu, sekretów i sprawdzeń roli oraz kontrakty API. Następnie scala pracę z osobnych worktree przez `oma run merge`, o co pyta raz, przed pierwszym worktree, a jeden agent QA ocenia scalony wynik (OWASP Top 10, wydajność, dostępność, jakość kodu). `WARNING` oznacza wyłącznie ustalenia MEDIUM i liczy się jako zaliczone.
7. Odsyła ustalenia CRITICAL i HIGH do właściciela kodu. Zadanie ma łącznie 3 próby, licząc pierwszą, ponowienia i hipotezy eksploracyjne, a zmiana ma 2 rundy przeglądu. Gdy przyczyna jest nieznana, **Exploration Loop** próbuje dwóch podejść równolegle i zachowuje lepsze. Po osiągnięciu limitu zadanie jest raportowane jako `partial` lub `failed`.
8. Zbiera wszystkie pliki `result-{agentId}-{taskId}-{runId}-{sessionId}.md` i kompiluje raport końcowy.

`/work` jest trwały: sesja wraca do pracy, gdy próbuje zatrzymać się za wcześnie, aż przebieg się zakończy albo powiesz „workflow done”. Zobacz [W Orca](../core-concepts/parallel-execution.md#inside-orca), aby sprawdzić, co się zmienia, gdy sesja działa w Orca.

### Krok 3: agent spawn — zarządzanie agentami na poziomie CLI

Polecenie `agent spawn` jest niskopoziomowym mechanizmem, który workflowy wywołują wewnętrznie. Możesz też użyć go bezpośrednio:

```bash
oma agent spawn backend "Implement user auth API with JWT" 20260324-143000 -w ./api
```

**Wszystkie flagi** (`oma agent spawn --help`):

| Flaga | Opis |
|:-----|:-----------|
| `--vendor <vendor>` | Nadpisanie dostawcy CLI (antigravity/claude/codex/cursor/opencode/qwen/grok/pi). Nadpisuje rozstrzyganie modelu dla tego uruchomienia. |
| `-w, --workspace <path>` | Katalog roboczy agenta. Jeśli opcję pominięto lub podano `.`, pierwszy istniejący typowy folder tej roli, np. `apps/web`, a jeśli go nie ma, bieżący katalog. |
| `--task-id <id>` | Wiąże uruchomienie z zadaniem w planie sesji; domyślnie używa identyfikatora agenta. |
| `--isolation worktree` | Tworzy git worktree dla uruchomienia; domyślnie nie ma dodatkowej izolacji. |
| `--read-only` | Dla recenzenta: agent nie zmienia żadnego pliku, a jego odpowiedź jest zapisywana jako raport. |
| `--resumed-from <run-id>` | Łączy ponowienie z poprzedzającym je uruchomieniem. |
| `--fallback-vendors <vendors>` | Uporządkowany, rozdzielony przecinkami łańcuch zapasowych dostawców dla tego uruchomienia. |

**Kolejność rozstrzygania dostawcy** (wygrywa pierwsze dopasowanie):

1. Flaga `--vendor` w wierszu polecenia
2. Nadpisanie `agents:` w `oma-config.yaml` dla tego agenta
3. Domyślne ustawienia agentów aktywnego `model_preset`

Szczegóły konfiguracji znajdziesz w [Modelach per agent](./per-agent-models.md).

**Folder domyślny:** bez `-w` agent zaczyna w pierwszym istniejącym ze swoich typowych folderów, np. `apps/web` lub `frontend` w przypadku agenta frontend. Każdy inny folder podaj przez `-w`.

**Rozstrzyganie promptu:** argument `<prompt>` może być tekstem inline albo ścieżką do pliku. Jeśli ścieżka wskazuje istniejący plik, jego zawartość jest odczytywana i używana jako prompt. Polityka wykonywania, kontrakt wyniku i to, czego potrzebuje tylko ten dostawca, są dołączane automatycznie.

### Krok 4: /review — weryfikacja QA

```text
/review
```

Workflow przeglądu uruchamia pełny potok QA:

1. **Określenie zakresu**: pobiera zakres z żądania (konkretne pliki, gałąź funkcji, PR albo cały projekt). Gdy zakres nie został podany, przegląda bieżące niezatwierdzone zmiany i zmiany na gałęzi oraz podaje to założenie; pyta tylko wtedy, gdy nie ma podstaw do określenia zakresu.
2. **Zautomatyzowane kontrole bezpieczeństwa**: uruchamia `npm audit`, `bandit` lub odpowiednik.
3. **Ręczny przegląd OWASP Top 10**: wstrzykiwanie, złamane uwierzytelnianie, dane wrażliwe, kontrola dostępu, błędna konfiguracja, niebezpieczna deserializacja, podatne komponenty, niewystarczające logowanie.
4. **Analiza wydajności**: zapytania N+1, brakujące indeksy, nieograniczona paginacja, wycieki pamięci, zbędne ponowne renderowanie, rozmiary bundli.
5. **Dostępność**: WCAG 2.2 AA, w tym semantyczny HTML, ARIA, nawigacja klawiaturą, kontrast kolorów i zarządzanie fokusem.
6. **Jakość kodu**: nazewnictwo, obsługa błędów, pokrycie testami, tryb ścisły TypeScript, nieużywane importy, wzorce async/await.
7. **Raport**: ustalenia są kategoryzowane jako CRITICAL / HIGH / MEDIUM / LOW i zawierają `file:line`, opis oraz kod naprawczy.

Dla dużych zakresów workflow deleguje zadanie do subagenta QA. Z opcją `--fix` przechodzi do pętli naprawa–weryfikacja: uruchamia agentów domenowych, aby naprawili problemy CRITICAL/HIGH, ponownie wykonuje przegląd, maksymalnie w 2 rundach.

---

## Strategia identyfikatora sesji {#session-id-strategy}

Jeden identyfikator sesji nazywa cały przebieg: jego decyzje, notatki, plan, uruchomienia agentów i raporty. `/work`, `/ultrawork` i `/oma-mode` biorą pierwszy, który pasuje:

1. Identyfikator przekazany przez wywołującego.
2. Identyfikator przerwanego przebiegu, który kontynuują po kompakcji lub w nowej sesji.
3. `sid`, który hook OMA zgłasza dla workflowu tego czatu, na przykład `2026-12-24_24b1HUqEpKUFGmAb`.
4. Bez hooka nowy identyfikator w formacie `YYYYMMDD-HHmmss`, na przykład `20260324-143052`.

Gdy inny cel ma już plan lub notatki pod `sid` albo nowym identyfikatorem, na przykład po drugim `/work` w tym samym czacie, przebieg dodaje `-2`, potem `-3`.

Identyfikator sesji służy do:

- nazywania plików pamięci (`session-work-{sessionId}.md`, `task-board-{sessionId}.md`)
- śledzenia procesów agentów za pomocą plików PID w katalogu tymczasowym systemu operacyjnego (`$TMPDIR` w macOS, zwykle `/tmp` w Linuksie, `%TEMP%` w Windows): `subagent-{session-id}-{agent-id}.pid`
- korelowania plików logów w tym samym katalogu: `subagent-{session-id}-{agent-id}.log`
- grupowania wyników w `.agents/results/parallel-{timestamp}/`

Identyfikator sesji jest ustalany w Kroku 1 `/work` i przekazywany wszystkim uruchomionym agentom. Dzięki temu wszystkie agenty, logi i pliki PID z jednego uruchomienia można prześledzić w ramach jednej sesji.

---

## Przydzielanie workspace według domeny

Każdy agent jest uruchamiany w izolowanym katalogu workspace, aby zapobiec konfliktom plików. Przydział opiera się na następujących zasadach:

### Folder domyślny

Bez `-w` (lub z `-w .`) CLI używa pierwszego istniejącego z tych folderów:

- **frontend:** `apps/web`, `apps/frontend`, `apps/client`, `packages/web`, `packages/frontend`, `frontend`, `web`, `client`
- **backend:** `apps/api`, `apps/backend`, `apps/server`, `packages/api`, `packages/backend`, `backend`, `api`, `server`
- **mobile:** `apps/mobile`, `apps/app`, `packages/mobile`, `mobile`, `app`

Jeśli nic nie pasuje, agent działa w bieżącym katalogu (`.`).

### Jawne nadpisanie

Zawsze dostępne:

```bash
oma agent spawn frontend "Build landing page" session-id -w ./packages/web-app
```

---

## Reguła contract-first

Kontrakty API są mechanizmem synchronizacji między agentami. Reguła contract-first oznacza, że:

1. **Kontrakty są definiowane przed rozpoczęciem implementacji.** Workflow `/plan` tworzy kontrakty API i zapisuje je w `.agents/results/api-contracts/` (albo w `docs/plans/contracts/` dla trwałych specyfikacji).

2. **Każdy agent otrzymuje odpowiednie kontrakty jako kontekst.** Gdy `/work` uruchamia agentów w Kroku 2, każdy dostaje „opis zadania, kontrakty API i odpowiedni kontekst”.

3. **Kontrakty definiują granicę interfejsu.** Kontrakt określa:
   - metodę HTTP i ścieżkę
   - schemat ciała żądania (z typami)
   - schemat ciała odpowiedzi (z typami)
   - wymagania uwierzytelniania
   - formaty odpowiedzi błędów

4. **Naruszenia kontraktów są wykrywane przed scaleniem.** Krok 4 `/work` korzysta ze skonfigurowanego dostawcy inteligencji kodu, aby zweryfikować zgodność API między agentami.

5. **Przegląd QA sprawdza zgodność z kontraktami.** Przegląd Alignment Review agenta QA (faza VERIFY w ultrawork) jawnie porównuje implementację z planem, w tym z kontraktami API.

Bez kontraktów agent backend może zwrócić `{ "user_id": 1 }`, podczas gdy agent frontend konsumuje `{ "userId": 1 }`. Reguła contract-first zapobiega tej klasie błędów integracji.

---

## Bramki scalania: 4 warunki

Przed uznaniem pracy wieloagentowej za ukończoną muszą zostać spełnione cztery warunki:

### 1. Zadeklarowane kontrole zakończone pomyślnie

Każde kryterium akceptacji ma odpowiednią kontrolę, a kontrole zadeklarowane w planie przechodzą. Build jest uwzględniany tylko wtedy, gdy wymaga go bramka projektu; kontrakt wyników zapisuje rzeczywiste argv i kod wyjścia.

### 2. Testy przechodzą

Testy, które plan wymienia jako kontrole, przechodzą: istniejące, które zmiana może zepsuć, i nowe dla nowego zachowania. Innych testów `/work` nie uruchamia samo z siebie. Agent QA sprawdza pokrycie testami w ramach przeglądu jakości kodu.

### 3. Zmieniono tylko zaplanowane pliki

Agenci nie mogą modyfikować plików poza przydzielonym zakresem. Krok weryfikacji sprawdza, czy zmieniono wyłącznie pliki związane z zadaniem agenta. Zapobiega to niezamierzonym skutkom ubocznym we współdzielonym kodzie.

### 4. Przegląd QA jest czysty

Po przeglądzie agenta QA nie pozostają ustalenia CRITICAL ani HIGH. Ustalenia MEDIUM i LOW można udokumentować na przyszłe sprinty, ale blokery muszą zostać usunięte.

W workflow ultrawork odpowiadają temu jawne **bramki faz** (PLAN_GATE, IMPL_GATE, VERIFY_GATE, REFINE_GATE, SHIP_GATE) z kryteriami w formie pól wyboru, które wszystkie muszą przejść przed dalszym działaniem.

---

## Przykłady uruchamiania

### Pojedynczy agent

```bash
# Spawn backend agent; the vendor comes from the resolution order above
oma agent spawn backend "Implement /api/users CRUD endpoint per API contract" 20260324-143000

# Spawn frontend agent with Claude, explicit workspace
oma agent spawn frontend "Build user dashboard with React" 20260324-143000 --vendor claude -w ./apps/web

# Spawn from a prompt file
oma agent spawn backend ./prompts/auth-api.md 20260324-143000 -w ./api
```

## Antywzorce, których należy unikać

### 1. Mechaniczne zatwierdzanie planu

`/work` może utworzyć plan przez `/plan` inline, gdy nie istnieje użyteczny plik planu. Zobaczysz plan inline, zanim wystartuje jakikolwiek agent, a rozdzielenie zadań w następnym kroku z niego korzysta. Przy dużej pracy obejmującej wiele domen uruchom `/plan` z wyprzedzeniem, aby mieć trwały rejestr w `docs/plans/work/` i miejsce na dopracowanie podziału przed uruchomieniem agentów.

### 2. Nakładające się workspace’y

Przydzielanie dwóch agentów do tego samego katalogu workspace. Powoduje konflikty plików, w których zmiany jednego agenta nadpisują zmiany drugiego. Zawsze używaj oddzielnych katalogów workspace.

### 3. Brak kontraktów API

Uruchamianie agentów backendu i frontendu bez wcześniejszego zdefiniowania kontraktów. Agenci przyjmą niezgodne założenia dotyczące formatów danych, nazw pól i obsługi błędów.

### 4. Ignorowanie ustaleń QA

Traktowanie przeglądu QA jako opcjonalnego. Ustalenia CRITICAL i HIGH oznaczają rzeczywiste błędy, które pojawią się na produkcji. Workflow wymusza usuwanie blokerów przez powtarzanie pętli do ich zniknięcia.

### 5. Ręczna koordynacja plików

Ręczne scalanie wyników agentów zamiast przekazania integracji potokowi weryfikacji i QA. Zautomatyzowany potok wychwytuje problemy, które umykają ręcznemu przeglądowi.

### 6. Nadmierna równoległość

Uruchamianie zadań poziomu 2 przed zakończeniem zadań poziomu 1. Poziomy priorytetu istnieją, ponieważ zadania z późniejszych poziomów często zależą od rezultatów wcześniejszych poziomów. Workflow automatycznie wymusza kolejność poziomów.

### 7. Pomijanie weryfikacji

Bezpośrednie używanie `agent spawn` bez zapisania kontraktu wyniku. Uruchom przypięte kontrole zadania i zakończ pracę ustrukturyzowanym zgłoszeniem; zobacz [Wyniki agentów i wznawianie](./agent-results-and-resume.md). Krok weryfikacji workflowu wychwytuje następnie nieudane kontrole i rozbieżności zakresu, zanim wyniki zostaną ponownie użyte.

---

## Weryfikacja integracji między domenami

Po ukończeniu indywidualnych zadań przez wszystkich agentów trzeba zweryfikować integrację między domenami:

1. **Zgodność kontraktów API**: skonfigurowany dostawca inteligencji kodu sprawdza, czy implementacje backendu odpowiadają kontraktom używanym przez frontend i mobile.

2. **Spójność typów**: typy TypeScript, dataclasses Pythona albo modele Dart współdzielone między domenami muszą używać spójnych nazw pól i typów.

3. **Przepływ uwierzytelniania**: jeśli backend implementuje uwierzytelnianie JWT, frontend musi poprawnie wysyłać tokeny w nagłówkach, a aplikacja mobilna musi je przechowywać i odpowiednio odświeżać.

4. **Obsługa błędów**: wszyscy konsumenci API muszą obsługiwać udokumentowane odpowiedzi błędów. Jeśli backend zwraca `{ "error": "unauthorized", "code": 401 }`, wszystkie klienty muszą obsługiwać ten format.

5. **Zgodność schematu bazy danych**: jeśli agent bazy danych tworzy migracje, modele ORM backendu muszą dokładnie odpowiadać schematowi.

Przegląd Alignment Review agenta QA (faza VERIFY w ultrawork, Krok 6 w work) systematycznie wykonuje tę walidację między domenami.

---

## Kiedy jest gotowe

Projekt wieloagentowy jest ukończony, gdy:

- Wszyscy agenci na wszystkich poziomach priorytetu ukończyli pracę pomyślnie.
- Każde ukończone zadanie przeszło wymagane kontrole i `oma verify agent`.
- Przegląd QA wykazuje zero ustaleń CRITICAL i zero HIGH.
- Potwierdzono zgodność kontraktów API między domenami.
- Po pracy w osobnych worktree kontrole z planu przechodzą także na scalonym wyniku.
- Raport końcowy został zapisany w pamięci i przedstawiony użytkownikowi.

---

## Następne kroki

- Audyt lub wznowienie wyników: [Wyniki i wznawianie](./agent-results-and-resume.md)
- Coś się nie powiodło: [Rozwiązywanie problemów](./troubleshooting.md)
- Przypinanie dostawców i modeli dla agentów: [Modele per agent](./per-agent-models.md)
- Terminy takie jak [plan](../getting-started/glossary.md#plan) i [workflow trwały](../getting-started/glossary.md#persistent-workflow): [Słownik](../getting-started/glossary.md)
