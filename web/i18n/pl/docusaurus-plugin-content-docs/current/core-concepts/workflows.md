---
title: Workflowy
description: "Pełna referencja workflowów oh-my-agent: komendy slash, tryby trwałe i nietrwałe, wielojęzyczne słowa kluczowe wyzwalające, fazy i kroki, odczytywane i zapisywane pliki, mechanika automatycznego wykrywania przez triggers.json i keyword-detector.ts, filtrowanie wzorców informacyjnych oraz zarządzanie stanem trybu trwałego."
---

# Workflowy {#workflows}

Workflowy to uporządkowane, wielokrokowe procesy uruchamiane komendami slash; tryby trwałe uruchamiają się też wtedy, gdy zwykła prośba wymienia je po nazwie. Definiują sposób współpracy agentów nad zadaniami — od narzędzi jednofazowych po złożone, pięciofazowe bramki jakości.

Niektóre workflowy są [trwałe](../getting-started/glossary.md#persistent-workflow): utrzymują stan i nie mogą zostać przypadkowo przerwane. Tabela je oznacza.

## Workflowy w skrócie {#workflows-at-a-glance}

| Workflow | Zastosowanie | Trwały |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Tryb autonomiczny: podajesz cel, a on wybiera trasę, wykonuje ją i kontynuuje do osiągnięcia celu | Tak |
| [`/work`](#work) | Budowa obejmująca wiele domen w jednym przebiegu: wczytuje plan albo zleca PM jego napisanie, równoległa implementacja z kontrolami każdego zadania, przegląd QA, pętla poprawek | Tak |
| [`/ultrawork`](#ultrawork) | Pięciofazowy workflow jakości z maksymalnie 10 odizolowanymi przeglądami, tyloma, ilu wymaga zmiana | Tak |
| [`/plan`](#plan) | Podział zadań przez PM z zależnościami i kontraktami API | Nie |
| [`/brainstorm`](#brainstorm) | Ideacja w stylu design-first przed planowaniem | Nie |
| [`/architecture`](#architecture) | Decyzje architektoniczne, przeglądy i ADR | Nie |
| [`/deepinit`](#deepinit) | Napisanie AGENTS.md dla istniejącej bazy kodu; inne dokumenty harnessu na życzenie | Nie |
| [`/review`](#review) | Przegląd QA: bezpieczeństwo, wydajność, dostępność, jakość kodu | Nie |
| [`/security`](#security) | Skany bezpieczeństwa kodu źródłowego, umiejętności agentów i komponentów MCP; walidacja ustaleń; bramki CI | Nie |
| [`/debug`](#debug) | Diagnoza i naprawa błędu z testem regresji | Nie |
| [`/design`](#design) | Ustalenia projektowe, DESIGN.md, kierunek redesignu lub tokeny designu | Nie |
| [`/scm`](#scm) | Operacje Git i Conventional Commits | Nie |
| [`/convert`](#convert) | Konwersja dokumentów i multimediów między formatami | Nie |
| [`/docs`](#docs) | Wykrywanie dryfu dokumentacji i synchronizacja | Nie |
| [`/recap`](#recap) | Dzienne lub okresowe podsumowanie pracy z narzędzi AI | Nie |
| [`/stack-set`](#stack-set) | Referencje specyficzne dla stosu dla umiejętności domenowej | Nie |
| [`/video`](#video) | Generowanie MP4 przez umiejętność `oma-video` | Nie |
| [`/schedule`](#schedule) | Cykliczne zadania agentów uruchamiane według harmonogramu | Nie |
| [`/unslop`](#unslop) | Ocena lub poprawa tekstów interfejsu, strony docelowej albo szkicu | Nie |
| [`/explain`](#explain) | Interaktywne objaśnienie HTML dla zmiany w kodzie lub tematu | Nie |

Tabela pokazuje formę, której używa większość hostów. Kimi Code i Pi używają `/skill:work`, OpenCode `@work`, a ZCode `$work`. W Codex podaj nazwę workflowu w wiadomości: „Uruchom workflow work”. Każdy host opisuje strona [Możliwości dostawców](../guide/vendor-capabilities.md).

---

## Wybór umiejętności lub workflowu {#choosing-a-skill-or-workflow}

Wybierz na podstawie koordynacji i weryfikacji wymaganej przez zadanie. Jeśli workflow został już wybrany, postępuj zgodnie z nim; kontynuuj aktywny workflow, dopóki jawnie go nie anulujesz ani nie zmienisz. Dla nowego zadania bez wybranego workflowu użyj tego przewodnika:

| Potrzeby zadania | Wybór | Przykład |
|---|---|---|
| Jedna domena bez koordynacji agentów | [Pojedyncza umiejętność](/docs/guide/single-skill) | Dodaj endpoint API i przetestuj jego walidację |
| Cel, który chcesz doprowadzić do końca bez wybierania workflowu | `/oma-mode` | Dodaj logowanie do tej aplikacji i kontynuuj, aż kontrole przejdą |
| Wiele domen, zaplanowanych, zaimplementowanych i przejrzanych w jednym przebiegu | `/work` | Koordynuj zmianę API z jej klientami webowymi i mobilnymi |
| Jawnie zlecony kompleksowy proces jakości | `/ultrawork` | Uruchom pełny przegląd planowania, implementacji, weryfikacji, dopracowania i gotowości do wydania |

`/work` uruchamia niezależne zadania równolegle. Wczytuje nadający się do użycia plan albo zleca PM utworzenie go przez `/plan`, gdy żadnego nie ma, więc nie musisz wcześniej uruchamiać `/plan`. Zamraża ten plan przy pierwszym dispatchu, weryfikuje każde zadanie osobno, przegląda wynik z QA i kieruje ustalenia CRITICAL i HIGH do pętli poprawek; zadanie, któremu skończą się próby, jest zgłaszane jako partial albo failed. W razie wątpliwości zacznij od `/oma-mode`: wybierze za ciebie jedną z tych tras.

Kryteria akceptacji i testy należą także do zadań z pojedynczą umiejętnością. `/oma-mode` zapisuje je jako kryteria ukończenia i zleca niezależnemu sędziemu ponowne sprawdzenie każdego kryterium po każdej iteracji. Może zatrzymać się z nieukończoną albo zablokowaną pracą, gdy zadziałają jego limity.

Ta tabela jest wskazówką wyboru, a nie automatycznym routerem workflowów. Host agent może zalecić odpowiednie podejście; rekomendacja lub objaśnienie workflowu go nie uruchamia. Komenda slash wybiera go jawnie. Gdy hook wykrywania słów kluczowych jest włączony, dopasowane skonfigurowane słowa kluczowe albo wzorce również mogą go aktywować, z uwzględnieniem filtrów zapytań informacyjnych. Detektor nie klasyfikuje liczby domen, nie sprawdza gotowości planu ani nie stosuje tabeli jako algorytmu priorytetów.

Przegląd planu korzysta z autoryzacji już udzielonej dla zadania. Agenci pytają tylko o istotną brakującą decyzję albo działanie wykraczające poza ten zakres. Przegląd gotowości do wydania sam nie upoważnia do publikacji ani wdrożenia.

---

## Workflowy trwałe {#persistent-workflows}

Workflowy trwałe działają do czasu ukończenia wszystkich zadań. Utrzymują stan w `.agents/state/`, a hook Stop odsyła agenta do pracy, gdy próbuje on zatrzymać się zbyt wcześnie.

Tryb trwały uruchamia się wyłącznie przy **jawnym wywołaniu**: slash commandzie workflowu (`/ultrawork` albo formie z przestrzenią nazw, np. `/oma:ultrawork`) lub zdaniu, które wywołuje workflow jego własną nazwą: „oma-mode”, „ultrawork”/„ulw”, „work mode”/„work workflow” (także „work 모드”, „oma 모드”, „울트라워크”). Zdanie, które tylko wspomina nazwę („Add a work mode toggle”, „Delete the oma-mode state file”), niczego nie uruchamia, podobnie jak każde inne zdanie.

### /oma-mode {#oma-mode}

**Opis:** Tryb autonomiczny. Podajesz cel; tryb wybiera trasę, wykonuje ją bez pytania, którego workflowu użyć, i kontynuuje, aż niezależny sędzia zaliczy każde kryterium ukończenia albo zostanie osiągnięty limit.

**Trwały:** Tak. Plik stanu: `.agents/state/oma-mode-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "oma-mode", "oma mode", "oma 모드" |

**Kroki:**
1. **Krok 1, odczytaj cel:** Ustal oczekiwany wynik, każdy jawny wybór lub limit oraz warunek zakończenia, zapisany jako kryteria ukończenia, z których każde zawiera weryfikację możliwą do wykonania przez sędziego (wskazaną przez Ciebie kontrolę, a w przeciwnym razie kontrole wyprowadzone z opisanego zachowania). Kryteria są ustalane przed uruchomieniem pierwszej trasy.
2. **Krok 2, wybierz trasę:** Wygrywa pierwszy pasujący wiersz: workflow lub umiejętność wskazane z nazwy; odpowiedź tylko do odczytu na pytanie; `/debug` przy nieprawidłowym zachowaniu; `/review` dla przeglądu; `/plan` dla samego planu; inny workflow, który odpowiada za dany wynik; `/ultrawork` tylko na jawne żądanie; **Open-ended** (`open-ended-protocol.md`) dla dużej, wysoce niepewnej lub przekrojowej zmiany, której niewiadome uniemożliwiają wiarygodny plan z góry (najpierw najbardziej ryzykowne niewiadome, najpierw mechanizm weryfikacji, atomowe jednostki możliwe do niezależnego wdrożenia); `/work` dla zmiany, dla której żądanie chce zespołu lub pracy równoległej, albo której jeden agent nie może ukończyć: zbyt dużej na jego kontekst lub wymagającej osobnych właścicieli pracujących równolegle; jeden właściciel dla każdej innej zmiany: wyspecjalizowany subagent, którego rola ma wszystkie właściwe umiejętności, w przeciwnym razie `engineer`, a ta sesja dla zmiany w pełni opisanej w żądaniu albo gdy nie można uruchomić subagenta. Gdy `/work` jest niedostępny, zmiana trafia do właściwej umiejętności.
3. **Krok 3, podaj i zapisz:** Wypisz jedną linię `Route:` i zapisz wybór jako decyzję routingu. Tryb nie czeka na potwierdzenie.
4. **Krok 4, wykonaj:** Postępuj zgodnie z wybranym workflowem, sekwencją open-ended lub umiejętnością bez zmian. Gdy okaże się, że praca należy do innego wiersza, zmień trasę, wypisując nową linię `Route:`. Każdy krok lub jednostka trasy jest kopiowana pod swoją nazwą na listę zadań i oznaczana jako wykonana albo jako pominięta wraz z powodem.
5. **Krok 5, oceń i kontynuuj:** Osobno uruchomiony sędzia ze świeżym kontekstem wykonuje weryfikację każdego kryterium i zapisuje PASS, FAIL, REGRESSED lub BLOCKED. Same wyniki PASS kończą przebieg; kryterium z wynikiem FAIL lub REGRESSED uruchamia kolejną iterację obejmującą wyłącznie pozostałą pracę. Przebieg zatrzymuje się po 5 iteracjach (`oma verify judge` odrzuca kolejną) albo gdy trasa osiągnie własny budżet prób, limit kosztu lub termin; tryb nigdy nie uruchamia kolejnej trasy, żeby obejść ten limit. Po każdej ocenie `oma verify judge` sprawdza artefakty: raport musi być powiązany z zakończonym potwierdzeniem uruchomienia `judge`, którego dowody nadal odpowiadają workspace, albo musi istnieć zapis o fallbacku inline. Iteracja, która nie przejdzie tej kontroli, nie jest uznawana za ocenioną.
6. **Krok 6, zaraportuj:** Wykorzystane trasy, zmiany, końcowy stan każdego kryterium wraz z dowodami sędziego oraz to, co pozostało, zredagowane zgodnie z `anti-ai-prose.md` dla zwięzłego języka bez pustych frazesów. Następnie tryb kończy tryb trwały, aby sesja mogła się zatrzymać. Raport zawiera każde ostrzeżenie z końcowego uruchomienia `oma verify judge`, w tym to o sędzim, który ma tego samego dostawcę i model co implementujący.

**Kiedy używać:** Gdy chcesz przekazać cel, zamiast wybierać workflow. Na hostach z natywną pętlą `/goal` (takich jak Claude Code i Codex CLI) możesz sterować zewnętrznymi ponowieniami za pomocą `/goal`, ustawiając jako warunek zatrzymania raport sędziego `/oma-mode` zaliczający każde kryterium. Publikacja, wdrożenie, działania destrukcyjne, wydatki ponad podany budżet i buildy nadal wymagają Twojej autoryzacji.

---

### /work {#work}

**Opis:** Workflow zespołowy do pracy obejmującej wiele domen. Wczytuje nadający się do użycia plan albo zleca PM jego utworzenie, dispatchuje specjalistów według poziomu priorytetu, weryfikuje każde zadanie, uruchamia przegląd QA i iteruje po ustaleniach.

**Trwały:** Tak. Plik stanu: `.agents/state/work-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

Samo słowo „work” nie jest wyzwalaczem — to zwykłe słownictwo („Does this work on Windows?”). „step by step” i jego tłumaczenia również nie uruchamiają tego workflowu.

**Kroki:**
1. **Krok 0, czy potrzebny jest zespół?** Gdy jeden agent może dokończyć zmianę, a nikt nie prosił o zespół, robi to właściwa umiejętność lub rola. Nie powstaje sesja, plan ani notatki.
2. **Krok 1, plan:** Ustal jeden [identyfikator sesji](../guide/multi-agent-project.md#session-id-strategy) przebiegu: identyfikator wywołującego, przerwanego przebiegu, `sid` hooka albo nowy. Weź `.agents/results/plan-{sessionId}.json`, a inny plan tylko wtedy, gdy został wskazany lub jego cel jest celem tego zlecenia. W przeciwnym razie utwórz plan przez `/plan`. Każde zadanie potrzebuje agenta, poziomu priorytetu, zależności i kryteriów akceptacji. Plan jest pokazywany; pytania dotyczą tylko brakujących decyzji lub uprawnień.
3. **Krok 2, start:** Wybierz referencje umiejętności dla każdego zadania, zapisz zadania w `task-board-{sessionId}.md` lub jako Orca Tasks i uruchom każde zadanie, którego zależności są ukończone: wewnątrz Orca jako workera Orca, jako natywnego subagenta, gdy ta sesja może go uruchomić dla CLI danej roli, a w pozostałych przypadkach przez `oma agent spawn`.
4. **Krok 3, oczekiwanie:** Czekaj na wiadomość, że agent skończył. Tylko gdy host jej nie wysyła, odpytuj `oma agent status` w coraz dłuższych odstępach.
5. **Krok 4, sprawdzenie:** Dla każdego ukończonego zadania: jego potwierdzenie z wymaganymi sprawdzeniami planu, `oma verify agent` dla zakresu, sekretów i sprawdzeń roli oraz wspólne kontrakty API.
6. **Krok 5, scalanie:** `oma run merge` scala pracę z osobnych worktree w kolejności zależności i raz sprawdza ją jako całość. Ponieważ zapisuje to commity w twojej gałęzi, pytanie o zgodę pada raz, przed pierwszym worktree. Następny poziom startuje z tego commita.
7. **Krok 6, przegląd:** Jeden agent QA ocenia scalony wynik pod kątem bezpieczeństwa (OWASP), wydajności, dostępności i jakości kodu. `WARNING` oznacza wyłącznie ustalenia MEDIUM i liczy się jako zaliczone; ustalenia trafiają do raportu.
8. **Krok 7, naprawa:** Zapisz decyzję dla każdego ustalenia CRITICAL i HIGH i przekaż poprawkę właścicielowi kodu. Zadanie ma łącznie 3 próby (albo `max_attempts`), a zmiana 2 rundy przeglądu. `session.quota_cap` liczy tylko uruchomienia `oma agent spawn`, bez workerów Orca.
9. **Krok 8, raport:** Zaktualizuj tracker w `docs/plans/work/`, opcjonalnie zweryfikuj dokumentację (`docs.auto_verify`) i wypisz, co jest ukończone, częściowe i nieudane.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**W Orca:** gdy sesja działa w [Orca](https://github.com/stablyai/orca) (środowisko zawiera `ORCA_CLI_COMMAND` albo `ORCA_TERMINAL_HANDLE`), każdy agent jest workerem Orca uruchamianym przez `orca orchestration worker-start --agent <vendor>`, na dowolnym dostawcy zainstalowanym w Orca. Każdy worker zapisuje własne potwierdzenie `oma agent begin`/`verify`/`finish`, a workery QA są tylko do odczytu na mocy instrukcji. Zobacz [Wykonanie równoległe](./parallel-execution.md#inside-orca).

**Pliki odczytywane:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, pliki postępu/wyników przypisane do uruchomienia oraz ustrukturyzowane potwierdzenia uruchomień.
**Pliki zapisywane:** przypisany do uruchomienia stan sesji/tablicy zadań w skonfigurowanym magazynie pamięci, ustrukturyzowane potwierdzenia i zgłoszenia oraz raport końcowy.

**Kiedy używać:** Funkcje obejmujące wiele domen albo wykonanie planu, który `/plan` już napisał: workflow planuje w razie potrzeby, buduje równolegle, weryfikuje każde zadanie i przegląda wynik w jednym przebiegu.

---

### /ultrawork {#ultrawork}

**Opis:** Workflow skupiony na jakości: `/work` i do dziesięciu odizolowanych przeglądów, tyle, ile wymaga zmiana. Obejmuje 5 faz. Każda faza ma bramkę, która musi przejść przed kontynuacją.

**Trwały:** Tak. Plik stanu: `.agents/state/ultrawork-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "ultrawork", "ulw", "울트라워크" |

**Fazy i przeglądy:**

| Faza | Przeglądy | Kiedy są potrzebne |
|---|---|---|
| **PLAN** | Kompletność, prostota | Plan ma więcej niż jedno zadanie do wykonania |
| **IMPL** | Brak; agenci deweloperscy pracują równolegle | – |
| **VERIFY** | Zgodność, bezpieczeństwo (OWASP), regresja | Zawsze |
| **REFINE** | Ponowne użycie, spójność, jakość (lint, typy, pokrycie); potem agent refaktoryzacji porządkuje kod | Zmieniono więcej niż 50 linii |
| **SHIP** | Ścieżki użytkownika | Zmiana dotyczy ekranów, tras lub tekstów, które widzi użytkownik |
| **SHIP** | Wydanie | Zmiana dotyczy migracji, sekretów lub wdrożenia |

Przeglądy z jednego wiersza wykonuje jeden osobny subagent recenzujący ze świeżym kontekstem ([przegląd międzykontekstowy, Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` podaje dla każdego wiersza, czy jest potrzebny i dlaczego. Agent PM nie przegląda inline własnego planu. Recenzenci sami nie uruchamiają kontroli. Przed każdą fazą sesja uruchamia raz to, czego potrzebują (testy i audyt, później lint, typy i pokrycie), i przekazuje im wyjście. Przed SHIP_GATE `oma verify reviews` sprawdza, czy każdy wymagany przegląd ma własne ukończone uruchomienie.

**Definicje bramek:**
- **PLAN_GATE:** Plan udokumentowany, założenia wymienione, alternatywy rozważone, nadmierne projektowanie wykluczone, zakres autoryzowany.
- **IMPL_GATE:** Odpowiednie kontrole i testy nieemitujące przechodzą, zmodyfikowano tylko zaplanowane pliki, zapisano bazowe dowody dla rzeczywistych eksperymentów. Kontrole builda uruchamiaj tylko po jawnym zażądaniu.
- **VERIFY_GATE:** Implementacja spełnia wymagania, zero CRITICAL, zero HIGH, brak regresji, spełnione odpowiednie cele pomiarowe projektu.
- **REFINE_GATE:** Przestrzegane reguły utrzymywalności projektu, uchwycone możliwości integracji, sprawdzone efekty uboczne, kod oczyszczony, brak nierozwiązanej regresji.
- **SHIP_GATE:** Kontrole jakości przechodzą, UX zweryfikowany, powiązane problemy usunięte, checklista wdrożeniowa ukończona, odpowiednie cele pomiarowe projektu spełnione na podstawie aktualnych dowodów. Korzystaj z istniejącej autoryzacji; publikacja lub wdrożenie wymaga autoryzacji dla tej czynności.

**Zachowanie po niepowodzeniu bramki:**
- Wróć do właściwego kroku i usuń przyczynę: jedna ponowna próba z ustaleniami, jeśli przyczyna jest znana, a jeśli nie, dwie różne hipotezy równolegle.
- Limity: po niepowodzeniu PLAN plan można zmienić tylko przed pierwszym przydzieleniem zadania (potem jest niezmienny). W każdej fazie zadanie ma łącznie 3 próby (albo `max_attempts`), a zmiana 2 rundy przeglądu. `session.quota_cap` liczy tylko uruchomienia `oma agent spawn`. Po osiągnięciu limitu workflow zatrzymuje się, zachowuje wyniki i zgłasza `partial` z kontrolami, które nadal nie przechodzą.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**Ulepszenia warunkowe:** porównania zdefiniowanych metryk, decyzje i dowody z eksperymentów, eksploracja hipotez w ramach budżetu oraz wnioski poparte przyczynami nadającymi się do ponownego użycia.

**Kiedy używać:** Pełny proces przeglądu przed decyzją, czy wynik jest gotowy do wydania. Workflow zapisuje kontrole i ustalenia; nie podejmuje za Ciebie decyzji o gotowości produkcyjnej.

---

## Workflowy nietrwałe {#non-persistent-workflows}

### /plan {#plan}

**Opis:** Podział zadania sterowany przez PM. Analizuje wymagania, wybiera stos technologiczny, rozkłada zadania według priorytetów i zależności oraz definiuje kontrakty API.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/plan`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Zbierz wymagania -> przeanalizuj wykonalność techniczną (analiza kodu MCP) -> oceń złożoność (Simple/Medium/Complex) -> zdefiniuj kontrakty API (jeśli praca przekracza granice) -> rozłóż zadania -> pokaż plan -> zapisz artefakty planu (JSON maszynowy + czytelny dla człowieka tracker Markdown dla Medium/Complex).

**Wynik:** `.agents/results/plan-{sessionId}.json` oraz (dla Medium/Complex) `docs/plans/work/{NNN}-{name}.md` z tabelą zadań, dziennikiem decyzji i notatkami postępu. Cykl życia śledzi pole `Status` w nagłówku Markdown (`Active` -> `Completed`); planów nie przenosi się między katalogami. Podejścia wybrane przez `/brainstorm` są zapisywane w `docs/decisions/{NNN}-{name}.md`.

**Wykonanie:** Inline (bez uruchamiania subagentów). Workflow `/work` korzysta z planu i aktualizuje tracker raz, na końcu przebiegu.

---

### /brainstorm {#brainstorm}

**Opis:** Ideacja w stylu design-first. Bada intencję, doprecyzowuje ograniczenia, proponuje podejścia i tworzy zatwierdzony dokument designu przed planowaniem.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/brainstorm`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Zbadaj kontekst projektu (analiza MCP) -> zadawaj pytania doprecyzowujące (po jednym) -> zaproponuj 2–3 podejścia z kompromisami -> przedstaw design sekcja po sekcji (z akceptacją użytkownika na każdym etapie) -> runda ślepego przeglądu -> zapisz wybrane podejście w `docs/decisions/{NNN}-{name}.md` i zaktualizuj `docs/decisions/index.md` -> przejście: zasugeruj `/plan`.

**Reguły:** Bez implementacji ani planowania przed akceptacją designu. Bez wyjścia kodu. YAGNI.

---

### /architecture {#architecture}

**Opis:** Workflow architektury oprogramowania, który diagnozuje problemy architektury, wybiera właściwą metodę analizy (routing diagnostyczny / design-twice / ATAM / CBAM / ADR), porównuje opcje, syntetyzuje opinie interesariuszy i tworzy rekomendację, przegląd albo ADR.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/architecture`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Ujmij decyzję (nowa architektura / przegląd / analiza kompromisów / priorytetyzacja inwestycji / autorstwo ADR) -> wybierz metodologię przez routing diagnostyczny -> przeanalizuj bieżącą architekturę przez `oma-code` (`code_symbols`, `code_definition`, `code_references`) -> zsyntetyzuj opinie interesariuszy (tylko gdy przekrojowość uzasadnia koszt) -> przygotuj rekomendację z jawnymi założeniami, kompromisami, ryzykami i krokami walidacji -> przekaż do `/plan`, gdy potrzebna jest implementacja.

**Reguły:** NIE pisz w tym workflowie kodu implementacji ani planów zadań. Po decyzji architektonicznej przekaż pracę do `/plan`. Przez cały czas używaj narzędzi MCP; nie zastępuj ich surowym odczytem plików ani grepem.

**Kiedy używać:** Wybory architektury systemu, decyzje o granicach modułów/usług/własności, priorytetyzacja refaktoryzacji, autorstwo ADR, badanie problemów architektury (amplifikacja zmian, ukryte zależności, niezręczne API).

---

### /deepinit {#deepinit}

**Opis:** Pisze AGENTS.md, którego potrzebuje istniejąca baza kodu: polecenia, decyzje wraz z powodami i to, co jest zabronione. Inne dokumenty, takie jak ARCHITECTURE.md czy baza wiedzy `docs/`, powstają na życzenie.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/deepinit`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Przygotowanie -> ustalenie, czego kod nie mówi (polecenia, decyzje i ich powody, zakazane wzorce, różnice względem zwyczajów frameworka) -> napisanie AGENTS.md (poniżej 100 linii) -> napisanie innych dokumentów, o które poprosisz (ARCHITECTURE.md, graniczne AGENTS.md, `docs/`) -> sprawdzenie i raport (brak martwych linków, limity linii).

**Wynik:** AGENTS.md. Na życzenie: ARCHITECTURE.md, pliki AGENTS.md pakietów monorepo oraz dokumenty w `docs/`, takie jak decyzje, plany i CODE-REVIEW.md.

---

### /review {#review}

**Opis:** Pełny pipeline przeglądu QA. Audyt bezpieczeństwa (OWASP Top 10), analiza wydajności, kontrola dostępności (WCAG 2.2 AA) i przegląd jakości kodu.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/review`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Ustal zakres przeglądu -> automatyczne kontrole bezpieczeństwa (`npm audit`, `bandit` albo odpowiednik dla danego stosu) -> ręczny przegląd bezpieczeństwa (OWASP Top 10) -> analiza wydajności -> przegląd dostępności (WCAG 2.2 AA) -> przegląd jakości kodu -> zapisz raport QA w `.agents/results/result-review-{sessionId}.md`.

**Zakres:** Zakres wynika z żądania: konkretne pliki, branch funkcji, PR albo cały projekt. PR lub branch jest porównywany diffem z branchem bazowym. Gdy zakres nie został podany, workflow przegląda bieżące niezacommitowane zmiany i zmiany na branchu oraz podaje to założenie; pyta tylko wtedy, gdy nie ma z czego wyprowadzić zakresu.

**Opcjonalna pętla poprawka–weryfikacja** (z `--fix`): po raporcie QA uruchom agentów domenowych, aby poprawili problemy CRITICAL/HIGH, ponownie uruchom QA, maksymalnie w 2 rundach przeglądu.

**Delegowanie:** Przy dużym zakresie deleguje przegląd uruchomionemu subagentowi QA.

---

### /security {#security}

**Opis:** Uruchom umiejętność `oma-security` dla kodu źródłowego, umiejętności agentów lub komponentów MCP. Workflow wybiera odpowiedni silnik, zapisuje zakres sprawdzenia i dowody, weryfikuje ustalenia oraz stosuje skonfigurowaną bramkę CI. Test penetracyjny testowego wdrożenia webowego o określonym zakresie odbywa się tylko na wyraźne żądanie ARTEX, na platformie ARTEX, którą dostarczasz i która została sprawdzona.

**Punkt wejścia:** `/security`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania. Wewnątrz workflowu cel i intencja decydują o sposobie sprawdzenia. Skan repozytorium obejmuje tylko kod źródłowy; skany umiejętności, MCP i runtime nie są dodawane w sposób dorozumiany.

**Cele i silniki:**

| Cel | Silnik |
|--------|--------|
| Kod źródłowy | Domyślnie agent czyta kod; Cloudflare `security-audit`, Vercel Deepsec lub Cisco AI Deep SAST, gdy użytkownik wskaże jeden z nich lub zgodzi się na koszt |
| Pakiet umiejętności agenta | Cisco Skill Scanner |
| Komponent lub serwer MCP | Cisco MCP Scanner |
| Testowe wdrożenie webowe (test penetracyjny runtime) | Domyślnie brak. ARTEX tylko na wyraźne żądanie, na dostarczonej przez użytkownika i sprawdzonej platformie ARTEX, w granicach autoryzowanego celu i zakresu wykonania |

Testowanie runtime nie ma dołączonego silnika: umiejętność nie instaluje, nie buduje ani nie wdraża platformy ARTEX. Bez wyraźnego żądania ARTEX, konkretnego testowego wdrożenia webowego i sprawdzonej platformy workflow podaje brakujący warunek wstępny, zapisuje etap runtime jako `skipped` i kontynuuje pozostałe wybrane operacje.

Umiejętność `security-audit` od Cloudflare to opcjonalny silnik, używany w jednym sprawdzonym commicie; [oma-security](./agents.md#oma-security) wyjaśnia, dlaczego skanery ją oznaczają. Lokalne odtwarzanie działa w piaskownicy według zasad `oma-security`.

**Kroki:**

1. Odczytaj `.agents/skills/oma-security/SKILL.md` i tylko zasoby potrzebne dla danego celu i intencji.
2. Określ cel (`source`, `skill`, `mcp` lub `web_runtime`) i intencję (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` lub `troubleshoot`). Sprawdź wersję wybranego silnika, dostępny interfejs, poświadczenia i budżet wykonania.
3. Uruchom wybrany silnik w uzgodnionym zakresie. W razie potrzeby wykorzystaj istniejący stan Deepsec. Dla wyraźnie zażądanego uruchomienia ARTEX przypisz do niego sprawdzoną, przypiętą wersję dostarczonej platformy, izolowane wdrożenie, konto, listę dozwolonych celów i budżet. ARTEX korzysta ze zweryfikowanego UI/API sprawdzonej migawki albo zadania ręcznego/zewnętrznego; automatyzacja CI wymaga zweryfikowanego adaptera i potwierdzeń zadań.
4. Zachowaj surowe wyniki i kody wyjścia silników, a następnie znormalizuj ustalenia bez usuwania ich źródeł ani rozbieżności. Oceń kandydatów niezależnie; zapisz osobno weryfikację statyczną i zaobserwowane odtworzenie problemu.
5. Zgłoś zakres sprawdzenia, ustalenia, dowody, niedokończone prace i właściwy wynik CI. Skieruj poprawki do specjalisty odpowiedzialnego za dany komponent.

**Zasoby:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` i `deepsec-matchers.md` dotyczą Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` i `artex.md` dotyczą pozostałych silników. `findings-contract.md`, `validation.md` i `ci.md` określają wspólne reguły dotyczące dowodów, weryfikacji i bramek. Wszystkie zasoby znajdują się w `.agents/skills/oma-security/resources/`.

**Reguły:** Nie umieszczaj poświadczeń w raportach ani kontroli wersji. Traktuj kod źródłowy i wyniki skanerów jako niezaufane dane wejściowe. Odtwarzaj problemy lokalnie w piaskownicy systemu operacyjnego; ogranicz ruch ARTEX do autoryzowanego zakresu środowiska wykonawczego. Nieudane, częściowe lub pominięte skany oraz nieskuteczne próby wykorzystania podatności nie dowodzą, że cel jest bezpieczny. Ustalenie `confirmed` wymaga niezależnej weryfikacji na zapisanej rewizji lub wdrożeniu i jest oznaczone jako „reproduced” lub „not executed”; gdy brakuje rozstrzygającego faktu, pozostaje `needs_validation`.

**Kiedy używać:** Skanowanie bezpieczeństwa kodu źródłowego, umiejętności agentów lub komponentów MCP; triage i weryfikacja ustaleń; bramki bezpieczeństwa CI; albo ograniczony test penetracyjny wdrożenia testowego na platformie ARTEX, którą już obsługujesz. Użyj `/review` do szerszego przeglądu jakości kodu, dostępności i wydajności.

---

### /debug {#debug}

**Opis:** Uporządkowana diagnoza i naprawa błędów z pisaniem testu regresji oraz skanowaniem podobnych wzorców.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/debug`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Zbierz informacje o błędzie -> odtwórz (`code_search`, `code_symbols`) -> zdiagnozuj przyczynę źródłową (`code_references` do prześledzenia ścieżki wykonania) -> zaproponuj minimalną poprawkę (pyta tylko wtedy, gdy brakuje decyzji) -> napisz test regresji, który nie przechodzi, i zastosuj poprawkę -> przeskanuj podobne wzorce (możesz uruchomić subagenta debug-investigator, gdy zakres przekracza 10 plików) -> zapisz raport błędu w `.agents/results/bugs/`.

**Kryteria uruchomienia subagenta:** Błąd obejmuje wiele domen, zakres skanowania przekracza 10 plików albo potrzebne jest głębokie śledzenie zależności.

---

### /design {#design}

**Opis:** Określa zakres zadania projektowego, dobiera odpowiednie wytyczne projektowe i dostarcza ustalenia, `DESIGN.md`, kierunek redesignu lub tokeny designu za pomocą `oma-design`. Workflow nie pisze kodu implementacji; implementacja jest przekazywana do `oma-frontend` lub `oma-mobile`. Wykonuje się inline (bez uruchamiania subagentów).

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/design`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:**

1. **Załaduj umiejętność:** Odczytaj `.agents/skills/oma-design/SKILL.md` i `resources/execution-protocol.md`. Do umiejętności należą wybór dostawcy, kontrakt designu projektu i dowody dostarczenia; workflow porządkuje kolejność jej operacji i nie dodaje własnych reguł wizualnych.
2. **Ustal zakres i kontekst:** Sklasyfikuj żądany wynik: ustalenia (audyt), dokument systemu designu, kierunek redesignu albo tokeny. Odczytaj żądanie, istniejący `DESIGN.md`, `.design-context.md`, jeśli istnieje, materiały marki, obsługiwane języki i UI, którego dotyczy zadanie. Dla istniejącej strony lub aplikacji załaduj `redesign-protocol.md` i przed zaproponowaniem zmian ustal Preserve albo Overhaul. Workflow pyta tylko o wybór, który istotnie zmienia wynik i na który nie odpowiadają żądanie, artefakty ani baza kodu. `.design-context.md` jest tworzony lub aktualizowany tylko wtedy, gdy decyzję wsparł rzeczywisty etap rozpoznania.
3. **Dobierz wytyczne i zbierz referencje:** Wybierz jednego dostawcę dla operacji przez `external-design-skills.md` (Interface Design, Taste albo Impeccable). Zadanie wyłącznie dokumentacyjne lub dotyczące kontraktu tokenów pozostaje lokalne. Opcjonalne dane wejściowe ładują się tylko wtedy, gdy zadanie ich wymaga: żądany seed dostawcy (`getdesign-fetcher.md`), żądana operacja Stitch (`stitch-integration.md`), grafika i placeholdery (`asset-strategy.md`) albo powierzchnia zbudowana wokół tabeli danych lub siatki (`data-grid.md`). Niedostępna integracja jest zgłaszana jako ograniczenie dowodów, a nie po cichu zastępowana.
4. **Zdecyduj o kierunku:** Zastosuj wybrane wytyczne do dowodów z projektu. Alternatywne kierunki są przedstawiane tylko wtedy, gdy nierozstrzygnięty wybór istotnie wpływa na wynik; istniejący kierunek i autoryzacja wystarczają, gdy go rozstrzygają.
5. **Przygotuj artefakt:** System designu tworzy lub aktualizuje `DESIGN.md` zgodnie z `design-md-spec.md`: tokeny projektowe we front matter (format DESIGN.md od Google), potem jego sekcje i Agent Prompt Guide. Tokeny są zgodne z `design-tokens.md` i mapują role semantyczne na istniejący system tokenów i format motywu projektu. Audyt zwraca ustalenia ze sprawdzonym miejscem, dowodem, skutkiem i rekomendacją i niczego nie edytuje.
6. **Zweryfikuj i przekaż:** Uruchom odpowiednie kontrole z `checklist.md` i wskaż, co zostało sprawdzone. Zaraportuj dostarczone artefakty, wybraną trasę i jej pochodzenie, wyniki weryfikacji i pozostałe ograniczenia, a następnie przekaż implementację do `oma-frontend` (web) lub `oma-mobile` (natywnie).

**Ograniczenia:** Każdy kierunek mieści się w ramach marki projektu, pokrycia fontów CJK tam, gdzie te języki są obsługiwane, istniejącego stosu implementacyjnego, responsywnego zachowania od najmniejszego obsługiwanego viewportu oraz WCAG AA, chyba że projekt wyznacza ostrzejszy cel. Kontrole wymagające wyrenderowanej implementacji są określane, ale przy pracy wyłącznie na dokumentach pozostają nieuruchomione.

---

### /scm {#scm}

**Opis:** Tworzy Conventional Commits z automatycznym dzieleniem według funkcji.

**Słowa kluczowe wyzwalające:** Brak (wyłączone z automatycznego wykrywania).

**Kroki:** Przeanalizuj zmiany (git status, git diff) -> rozdziel funkcje (jeśli > 5 plików obejmujących różne zakresy/typy) -> ustal typ (feat/fix/refactor/docs/test/chore/style/perf) -> ustal zakres (zmieniony moduł) -> napisz opis (tryb rozkazujący, < 72 znaki) -> od razu wykonaj commit (bez promptu potwierdzającego).

**Reguły:** Nigdy `git add -A`. Nigdy nie commituj sekretów. Dla wiadomości wieloliniowych używaj HEREDOC. Dodaj trailer co-author tylko wtedy, gdy efektywna konfiguracja `scm.co_author` go włącza i dostarcza obie wartości.

---

### /convert {#convert}

**Opis:** Konwertuj plik z jednego formatu na inny, kierując go według kategorii mediów. **Dokumenty** (PDF przez `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML/DOCX/XLSX/PPTX przez `kordoc`/`oma-hwp`) są wyodrębniane do Markdownu. Pliki **obrazów**, **wideo** i **audio** są transkodowane do formatu docelowego przez `ffmpeg` (już dostarczone dla `oma-video`).

**Słowa kluczowe wyzwalające:** Brak (wywoływany jawnie ze ścieżką pliku wejściowego).

**Kroki:** Zweryfikuj wejście i skieruj według kategorii (dokument `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; obraz `.jpg`/`.png`/`.webp`/…; wideo `.mp4`/`.mov`/…; audio `.mp3`/`.wav`/…) -> rozstrzygnij format docelowy (dokument domyślnie = Markdown; media = jawne `--to`) -> konwertuj (PDF: `uvx opendataloader-pdf`, skany używają kordoc albo hybrydowego OCR; HWP/Office: `bunx kordoc@latest --table-format gfm`; media: `ffmpeg`) -> zweryfikuj (odczytaj Markdown / media `ffprobe`) -> zaraportuj format źródło→cel oraz wybory jakości/kodeka.

**Reguły:** Kieruj według kategorii — nigdy nie uruchamiaj konwertera dokumentów na pliku multimedialnym ani odwrotnie. Domyślna lokalizacja wyniku to ten sam katalog co plik wejściowy. Raportuj wybory jakości/kodeka dla mediów (transkodowanie nie jest bezstratne). Nigdy nie pomijaj kroków. Język odpowiedzi wynika z `.agents/oma-config.yaml`.

**Kiedy używać:** Konwersja dokumentów PDF, z rodziny HWP lub Office do Markdownu na potrzeby zasilania LLM/RAG albo transkodowanie obrazów (jpg→webp/png), wideo (mov→mp4, mp4→gif) i audio (wav→mp3) między formatami.

---

### /docs {#docs}

**Opis:** Wykrywanie dryfu dokumentacji i synchronizacja przez `oma-docs`. Tryb verify znajduje uszkodzone odwołania w całym Markdownie repozytorium (domyślne glob `**/*.{md,mdx}`); tryb sync proponuje poprawki per dokument dla stron dotkniętych diffem gita. Tryb `i18n` wypisuje nieaktualne lub brakujące tłumaczenia, a tryb `lint` sprawdza styl przetłumaczonych dokumentów. Wykonuje się inline (bez uruchamiania subagentów); wszyscy dostawcy wywołują bezpośrednio `oma docs`.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/docs`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Wykryj tryb (`verify` domyślnie; `sync`, gdy prompt wspomina sync albo podaje zakres diffu gita; `i18n` dla nieaktualnych lub brakujących tłumaczeń; `lint` dla stylu przetłumaczonych dokumentów) -> preflight (`command -v oma`; dla sync potwierdź użyteczny diff i przejdź do `HEAD~1..HEAD` jako fallbacku) -> verify: `oma docs verify --json` (wyjście `0` czyste, `1` uszkodzone odwołania), sync: `oma docs sync --json` dla zakresu, i18n: `oma docs i18n --json` albo lint: `oma docs lint --json` -> zsyntetyzuj ustalenia w kontrakcie hosta LLM (verify: grupuj według CRITICAL/HIGH/MEDIUM/LOW z konkretnymi poprawkami; sync: szkicuj minimalne poprawki unified diff) -> najpierw rozstrzygnij każdą poprawkę sync: prośba o aktualizację dokumentacji obejmuje poprawki w swoim zakresie; o pozostałe i o otwarte decyzje zapytaj (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> zapisz jedną decyzję dla całego przebiegu, zastosuj poprawki i raz wygeneruj indeks ponownie przez `oma docs verify --json` -> zaraportuj tryb, liczbę według rodzaju i odnośniki do `docs/generated/doc-refs.json` / `url-drift.json`.

**Reguły:** Stosuj poprawkę sync tylko wtedy, gdy obejmuje ją prośba albo zatwierdzi ją użytkownik. Tryby `i18n` i `lint` tylko raportują: tłumaczenia poprawia `oma-translation`, i tylko wtedy, gdy zmiany są dozwolone. Nigdy nie modyfikuj `.agents/` (SSOT). Jeśli brakuje `oma docs`, wypisz wskazówkę instalacji i zakończ — nie przechodź do ręcznych grepów.

**Pliki odczytywane:** docelowy Markdown (`**/*.{md,mdx}` albo żądany glob), `git diff` dla `changedFiles` w sync.
**Pliki zapisywane:** `docs/generated/doc-refs.json` (zawsze regenerowany przez verify), `docs/generated/url-drift.json` (gdy uruchamia się kontrola URL-i), zatwierdzone poprawki dokumentacji (w sync).

**Kiedy używać:** Sprawdzanie, czy dokumentacja nadal odpowiada bazie kodu (uszkodzone ścieżki plików, polecenia CLI, klucze konfiguracji, zmienne środowiskowe), albo proponowanie poprawek po zmianie kodu.

---

### /recap {#recap}

**Opis:** Dzienne lub okresowe podsumowanie pracy przez `oma-recap`. Rozstrzyga datę albo zakres z języka naturalnego, uruchamia `oma recap --json` dla historii wielu narzędzi AI (Grok, Claude, Codex, Qwen, Cursor, Antigravity), deleguje analizę tematów i formatowanie Markdownu do umiejętności, a następnie raportuje TL;DR oraz zapisaną ścieżkę. Wykonuje się inline (bez uruchamiania subagentów); wszyscy dostawcy wywołują bezpośrednio `oma recap`.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/recap`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Wykryj tryb i rozstrzygnij zakres (`daily` domyślnie z dzisiejszą datą; `period` dla okresu kalendarzowego, np. "this week", albo przesuwanego, np. "지난 7일") -> wyodrębnij filtr `--tool` tylko, gdy użytkownik jawnie wymienia narzędzia (`grok, claude, codex, qwen, cursor, antigravity`) -> uruchom `oma recap --json` (daily: `--date YYYY-MM-DD`; okres kalendarzowy lub zakres dat: `--since` / `--until`; okres przesuwany: `--window 7d` / `30d`) -> zsyntetyzuj i zapisz w kontrakcie umiejętności (próg tematu 15 minut, szablon dzienny albo wielodniowy) -> zaraportuj TL;DR w 3 punktach i ścieżkę zapisu.

**Reguły:** Nigdy nie modyfikuj `.agents/` (SSOT). Nigdy nie tłumacz automatycznie terminów technicznych (nazw projektu, narzędzi, flag CLI) w zapisanym podsumowaniu. Nie twórz podsumowania, gdy nie ma źródła.

**Pliki odczytywane:** historie rozmów narzędzi AI (przez `oma recap`).
**Pliki zapisywane:** `.agents/results/recap/{date}.md` albo `.agents/results/recap/{start}~{end}.md`.

**Kiedy używać:** Podsumowanie pracy wykonanej w narzędziach AI w danym dniu lub okresie (tydzień/miesiąc), opcjonalnie ograniczone do wskazanych narzędzi.

---

### /stack-set {#stack-set}

**Opis:** Automatycznie wykrywa stos technologiczny projektu i generuje referencje właściwe dla języka dla rozstrzygniętej umiejętności domenowej. Manifesty backendu kierują do `oma-backend`; stosy mobile (Swift/iOS przez `Package.swift`/`.xcodeproj`, Kotlin/Android przez `settings.gradle.kts`, Flutter przez `pubspec.yaml`, React Native przez `package.json` + react-native) kierują do `oma-mobile`; manifesty frontendu (Angular, Next.js, React, Vue, Svelte) kierują do `oma-frontend`. Gdy wykryto więcej niż jedną domenę, a żądanie żadnej nie wskazuje, workflow pyta, którą skonfigurować.

**Słowa kluczowe wyzwalające:** Brak (wyłączone z automatycznego wykrywania).

<!-- oma-docs:ignore-start -->
**Kroki:** Wykryj (`oma stack detect --json` czyta manifesty ze wszystkich folderów) -> przedstaw (pokaż każdą część i pytaj tylko o to, co niepewne) -> wygeneruj (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` z 8 wymaganymi wzorcami, a dla backendu `stack/api-template.*`; stos mobile trzyma fragment usługi API lub repozytorium w `stack/snippets.md`) -> zweryfikuj.
<!-- oma-docs:ignore-end -->

**Wynik:** Pliki w katalogu `stack/` rozstrzygniętej umiejętności domenowej (np. `.agents/skills/oma-backend/stack/` albo `.agents/skills/oma-mobile/stack/`). Nie modyfikuje SKILL.md ani `resources/`.

---

### /video {#video}

**Opis:** Przeprowadź umiejętność `oma-video` od początku do końca: brief → skrypt → narracja → wizualia → napisy → render-spec → zarządzany kompozytor HyperFrames (albo MoneyPrinterTurbo). Workflow tworzy odtwarzalny katalog uruchomienia i emituje prawdziwy `.mp4` dopiero po pomyślnym przejściu kontroli kompozytora i ffprobe. Konfiguracja dostawcy może opcjonalnie nie zawierać klucza dla obsługiwanych fallbacków zasobów; błąd kompozytora albo toolchainu nadal kończy przebieg niepowodzeniem. Wykonuje się inline (bez uruchamiania subagentów).

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/video`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:**
1. **Rozstrzygnij brief i tryb:** wybierz `shorts` (9:16), `explainer` (16:9) albo `demo` (nagranie ekranu wykonane przez człowieka i dostarczone przez `--capture`); zastosuj domyślne wartości trybu, które można nadpisać flagami.
2. **Skomponuj skrypt:** Agent pisze sceny i narrację i przekazuje je przez `--script <path>`. Bez tego pliku CLI tworzy deterministyczny zarys z briefu. CLI nie wywołuje żadnego LLM.
3. **Zsyntetyzuj zasoby:** narracja przez `oma-voice`, wizualia domyślnie przez `oma-image`, dopasowanie napisów bez klucza, a dla `demo` wczytane nagranie wykonane przez człowieka. Klatka `oma-slide` jest używana tylko dla sceny, której `visual.ref` wskazuje istniejący katalog talii; wizualia stock (Pexels) są dostępne przez `--visual stock`, gdy ustawiony jest ich klucz. `--source web --url` dodaje wyłącznie kontekst URL; CLI nie otwiera ani nie nagrywa przeglądarki. Każdy dostawca przechodzi do deterministycznego fallbacku.
4. **Zbuduj render-spec:** zapisz `render-spec.json` (granicę determinizmu) i zasoby w katalogu uruchomienia.
5. **Renderuj:** uruchom zarządzany projekt HyperFrames (albo MoneyPrinterTurbo) jako podproces. Zwykły błąd kompozytora lub toolchainu kończy przebieg niepowodzeniem; deterministyczny placeholder jest dostępny wyłącznie przez jawny tryb mock/test (`OMA_VIDEO_MOCK=1`). Przebieg `demo` wymaga `--polish`, aby przepuścić nagranie przez kompozycję `Demo`, w której dane osobowe są maskowane; bez tej opcji wynikowy plik MP4 to surowe, niezamaskowane nagranie.

**Wynik:** Katalog uruchomienia w `.agents/results/videos/{timestamp}-{shortid}-{mode}/` z plikami `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4` i `manifest.json`. Zobacz [Przewodnik generowania wideo](../guide/video-generation.md).

---

### /schedule {#schedule}

**Opis:** Rejestruj i zarządzaj zadaniami agentów zależnymi od czasu przez polecenia `oma schedule <action>`. Zadania znajdują się w globalnym rejestrze (`~/.oma/schedule/`) i uruchamiają się przez scheduler systemu operacyjnego (launchd na macOS, timery użytkownika systemd na Linuxie, schtasks na Windowsie, crontab jako fallback POSIX); każde uruchomienie ponownie wchodzi do harnessu przez `oma agent spawn`.

**Słowa kluczowe wyzwalające:** Brak (workflow wywoływany slashem dla czasowych zadań `oma schedule <action>`).

**Kroki:** Rozstrzygnij intencję (add / list / remove / sync) -> sparsuj harmonogram (jawne `--cron` albo język naturalny przez `--every`) -> zarejestruj przez `oma schedule create` (przechwytywanie zmiennych środowiskowych tylko nazw, pliki 0600) -> zweryfikuj przez `oma schedule list` (manifest × dryf OS, grupowanie według projektu) -> zaraportuj ID zadania i następny czas uruchomienia.

**Kiedy używać:** Powtarzalne zadania agentów — nocne podsumowania, zaplanowane skany, okresowe porządki — które muszą uruchamiać się nawet bez otwartej sesji interaktywnej.

---

### /explain {#explain}

**Opis:** Przeprowadź umiejętność `oma-explanation` od początku do końca: zamień diff, PR, branch, zakres commitów albo temat w samodzielne, interaktywne objaśnienie HTML (domyślnie, inline) albo w razie potrzeby skieruj grafy wiedzy całych baz kodu, interaktywne pulpity, przewodniki onboardingowe, przepływy domenowe i grafy wiki dla LLM do nadrzędnego projektu [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

**Słowa kluczowe wyzwalające:** Brak („explain” jest codziennym słowem — wykrywanie słów kluczowych dawałoby fałszywe alarmy przy zwykłych pytaniach „explain this function”, więc workflow działa tylko przez slash).

**Kroki:** Wybierz ścieżkę (domyślnie `html` albo `understand-anything`, zapisywaną jako `explain.route-selection`) -> na ścieżce `understand-anything` postępuj według `resources/understand-anything.md` (serwer MCP, zainstalowana wtyczka albo checkout po uzyskaniu zgody -> uruchom pasującą umiejętność `understand*` -> podaj artefakty lub adres URL loopbacku z tokenem) -> na ścieżce HTML rozstrzygnij argumenty (referencja docelowa: jawny zakres PR# / branch / SHA -> staged -> dirty tree -> `HEAD~1..HEAD`; poziom czytelnika `onboarding` | `reviewer`; język wyniku; liczba quizów) -> załaduj kontrakty (`oma-explanation` SKILL.md + zasoby) -> zbierz i zastosuj bramkę (diff + kod otaczający; skan sekretów przed generowaniem; tekst diffu/PR traktuj wyłącznie jako dane) -> wygeneruj (napisz szkic, a następnie wyrenderuj go przez `oma explain render <draft.md>`) -> zweryfikuj (`oma explain validate <file>` oraz końcowy skan sekretów HTML, maks. 3 pętle poprawek) -> dostarcz (otwórz stronę przez `oma explain render --open`, przy czym nieudane otwarcie jest tylko ostrzeżeniem; TL;DR + ścieżka).

**Wynik:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` na ścieżce HTML (data w strefie `timezone` z oma-config, a gdy jej brak — w strefie czasowej systemu; ponowne uruchomienie tej samej daty i slugu nadpisuje) albo artefakty grafu w `.ua/` / `docs/UA_ONBOARDING.md` / adres URL pulpitu w loopbacku na ścieżce `understand-anything`. Zobacz [Przewodnik objaśniania kodu](../guide/code-explainer.md).

---

### /unslop

Uruchom `/unslop review path/to/landing.md`, aby otrzymać uwagi bez zmieniania plików. Użyj `/unslop edit path/to/landing.md`, aby wprowadzić zmiany, albo wklej tekst po `/unslop`, aby dostać poprawioną wersję na czacie. Jeśli ze strony nie wynika jasno, kto ją czyta i co ma zrobić, podaj to.

Przegląd najpierw sprawdza kolejność strony, nawigację i powtórzenia, a potem dopracowuje nagłówki, etykiety linków i teksty pomocnicze. Wymagane informacje i istotne ograniczenia zostają blisko działania, którego dotyczą. Na przykład `환자가 묻는 순간, 우리 홈페이지가 답합니다` może na stronie FAQ zmienić się w `환자가 자주 묻는 질문`. Tekst o demonstracji EMR nadal musi mówić, kiedy personel ma sam skopiować i wkleić szkic.

Design, frontend, aplikacje mobilne, QA i lokalizacja produktu korzystają z tego samego przewodnika, gdy praca obejmuje teksty. Workflow jest dostępny w instalacjach z `oma-unslop`, w tym w presetach Frontend i Content. Jeśli host ma selektor umiejętności, wybierz `unslop`.

W checkoucie kodu źródłowego OMA polecenie `oma skill eval --skill oma-unslop --live` uruchamia syntetyczne przypadki tekstów ze skonfigurowanym agentem oceniającym. CI sprawdza punktację fixtures i wykrywanie workflowu bez wywoływania modelu.

---

## Umiejętności a workflowy {#skills-vs-workflows}

| Aspekt | Umiejętności | Workflowy |
|--------|--------|-----------|
| **Czym są** | Wiedza agenta (co agent wie) | Procesy orkiestracji (jak agenci współpracują) |
| **Lokalizacja** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Aktywacja** | Host dopasowuje nazwę umiejętności, a większość hostów także opis; skill injector może dodać podpowiedzi | Komenda slash. `oma-mode`, `ultrawork` i `work` uruchamiają się też, gdy zdanie wywołuje tryb po nazwie |
| **Zakres** | Wykonanie w jednej domenie | Wielokrokowe, często wieloagentowe |
| **Przykłady** | „Zbuduj komponent React” | „Zaplanuj funkcję -> zbuduj -> przejrzyj -> zatwierdź” |

---

## Automatyczne wykrywanie: jak działa {#auto-detection-how-it-works}

### System hooków {#the-hook-system}

oh-my-agent używa hooka `UserPromptSubmit` uruchamianego przed przetworzeniem każdej wiadomości użytkownika. Ustawienia dostawcy rejestrują jeden wpis `<hookDir>/oma-hook.sh --vendor <v> --event <e>`, który kieruje do `oma hook run`, gdzie łańcuch handlerów działa w procesie. Łańcuch składa się z:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, wbudowane w plik binarny `oma`): tabela `workflows` kieruje słowami kluczowymi wyłącznie do `oma-mode`, `ultrawork` i `work`, i to tylko po jawnej nazwie każdego trybu. Podpowiedzi słów kluczowych umiejętności znajdują się w tym samym pliku.
2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): logika TypeScript szukająca tych nazw w wejściu użytkownika i wstrzykująca kontekst aktywacji workflowu. Obok niej `workflow-call.ts` odróżnia wywołanie trybu od samej wzmianki o jego nazwie.
3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): działa przy `Stop` i egzekwuje wykonywanie workflowu trwałego: dopóki plik stanu jest aktywny, odsyła agenta do pracy.

### Przepływ wykrywania {#detection-flow}

1. Użytkownik wpisuje prompt
2. Hook sprawdza, czy prompt zaczyna się od `/command` (jeśli tak, pomija wstrzykiwanie słów kluczowych; komenda ładuje workflow). Trwała komenda slash nadal zapisuje plik stanu danego trybu
3. Hook oczyszcza wejście (usuwa bloki kodu, ciągi w cudzysłowach i wklejone bloki echo systemu), a następnie skanuje listy słów kluczowych `workflows` w `.agents/hooks/core/triggers.json`. Listy te zawierają wyłącznie jawne nazwy `oma-mode`, `ultrawork` i `work`.
4. Jeśli znaleziono dopasowanie, sprawdź, czy wejście pasuje do wzorców informacyjnych
5. Jeśli jest informacyjne (np. „what is ultrawork?”), odfiltruj je (workflow nie zostaje wyzwolony)
6. Jeśli zdanie wywołuje tryb („use ultrawork for this”, „work 모드로 고쳐줘”), wstrzyknij `[OMA WORKFLOW: {workflow-name}]` i poleć agentowi natychmiast rozpocząć ten workflow. Zdanie, które tylko wspomina nazwę („ultrawork is slow”, „Add a work mode toggle”), niczego nie wyzwala. Gdy wywołanych jest kilka nazw, wygrywa najdłuższa, a następnie ta, która występuje wcześniej
7. To samo wywołanie zapisuje plik stanu trybu trwałego. Wymienienie trybu w krótkim pytaniu nadal go uruchamia (`ultrawork로 해줄래?`). Pytanie o sam tryb (`What is ultrawork?`) go nie uruchamia
8. Agent odczytuje wstrzyknięty znacznik i ładuje odpowiadający plik workflowu z `.agents/skills/{name}/SKILL.md`

### Konwencja sekcji językowych {#language-section-convention}

`.agents/hooks/core/triggers.json` używa struktury sekcji per język dla `keywords` i `informationalPatterns`:

| Sekcja | Zachowanie |
|---------|----------|
| `*` | Uniwersalna. Używaj dla treści angielskich (lingua franca) i tokenów naprawdę międzyjęzykowych (np. nazwa workflowu `"ultrawork"`). |
| `en` | Angielska. Funkcjonalnie równoważna z `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Sformułowania właściwe dla języka. |

Każda sekcja jest zawsze ładowana: użytkownicy piszą prompty w języku, w którym myślą, a ustawienie `language` w `.agents/oma-config.yaml` steruje wyłącznie językiem odpowiedzi. Słowo kluczowe zapisane w jednym języku może pasować tylko do promptu zawierającego to pismo, więc scalenie wszystkich sekcji nie może wyzwolić workflowu w niepowiązanych promptach.

Granice słów zależą wyłącznie od samego słowa kluczowego, nigdy od `language`: słowa kluczowe ASCII dopasowują się tylko jako całe słowa (więc „work” nie pasuje do „network”, a „ulw” nie pasuje do dłuższego identyfikatora), natomiast słowa kluczowe zawierające tekst spoza ASCII dopasowują się jako podciągi, ponieważ partykuły w językach CJK doklejają się bezpośrednio do słowa („디버그해줘”). Jeśli takie słowo kluczowe zaczyna się od słowa ASCII, ta strona zachowuje granicę: „work 모드” nie zostanie znalezione w „network 모드”.

### Filtrowanie wzorców informacyjnych {#informational-pattern-filtering}

Sekcja `informationalPatterns` w `.agents/hooks/core/triggers.json` definiuje frazy wskazujące na pytania, a nie polecenia. Są sprawdzane w oknie 60 znaków wokół każdego potencjalnego dopasowania workflowu:

| Sekcja | Przykłady wzorców |
|---------|----------------------|
| `*` (uniwersalny angielski) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Jeśli wejście pasuje jednocześnie do jawnej nazwy trybu i wzorca informacyjnego, wzorzec informacyjny ma priorytet i workflow nie jest wyzwalany. To blokuje prompty takie jak:
- `"what is ultrawork?"`: `what is` w `*` blokuje słowo kluczowe `ultrawork`
- `"ultrawork 트리거 해주면 되나요?"`: `트리거` w `ko` blokuje słowo kluczowe `ultrawork`

### Workflowy, których hook słów kluczowych nie otwiera {#workflows-the-keyword-hook-does-not-open}

Każdy workflow inny niż `oma-mode`, `ultrawork` i `work` uruchamia się swoją komendą slash. Plik procedury znajduje się w `.agents/skills/{name}/SKILL.md` (z `disable-model-invocation: true` i `metadata.oma-kind: workflow`). `/explain` pozostaje dostępny tylko przez slash, ponieważ „explain” jest codziennym słowem. Podpowiedzi słów kluczowych umiejętności w tym samym pliku są osobne i nadal wstrzykują kontekst umiejętności.

---

## Mechanika trybu trwałego {#persistent-mode-mechanics}

### Pliki stanu {#state-files}

Workflowy trwałe (oma-mode, ultrawork, work) tworzą pliki stanu w `.agents/state/`, gdy zostaną wywołane jawnie (zobacz [Workflowy trwałe](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` to ID sesji hosta, więc równoległe sesje nie współdzielą pliku. Plik zapisuje nazwę workflowu, ID sesji, czas aktywacji, ostatnią aktywność i licznik wzmocnień, a po `oma goal set` także kontrakt celu. Postęp faz jest przechowywany w plikach pamięci, takich jak `session-ultrawork-*.md`, a nie tutaj.

### Wzmocnienie {#reinforcement}

Gdy aktywny jest workflow trwały, hook `persistent-mode.ts` blokuje zatrzymanie i odpowiada komunikatem `[OMA PERSISTENT MODE: {workflow-name}]`: przeczytaj workflow ponownie i kontynuuj od pierwszego kroku bez wyniku. Po 5 blokadach bez wiadomości od Ciebie pozwala sesji się zatrzymać i zapisuje workflow jako nieudany.

Nie blokuje ani nie liczy, dopóki sesja czeka: jej subagenci lub polecenia w tle jeszcze działają, sesja ustawiła sobie jednorazowe wybudzenie, użytkownik poprosił ją, żeby poczekała, albo sesja działa [w Orca](./parallel-execution.md#inside-orca), gdzie workery są osobnymi sesjami.

### Kontrakt celu (opcjonalna bramka zatrzymania + budżet) {#goal-contract-optional-stop-gate-budget}

`oma goal set` dołącza mechaniczny kontrakt ukończenia do aktywnego workflowu trwałego:

- `--gate typecheck|test|lint`: hook Stop pozwala zakończyć sesję **wyłącznie wtedy, gdy przejdzie skrypt tego pakietu w package.json** (uruchamiany jako tablica argv, bez powłoki; polecenia dowolnego formatu są celowo odrzucane). Po błędzie blokuje z końcówką wyjścia; błędy i timeouty liczą się do limitu wzmocnienia, więc czerwona bramka nie może blokować wiecznie. Bramka, która przechodzi, kończy workflow bez względu na to, w którym jest miejscu, więc ustaw ją dopiero pod koniec. `/work` i `/ultrawork` robią to w ostatnim kroku, używając `typecheck` lub `lint`, jeśli projekt ma taki skrypt i on przechodzi.
- `--budget-minutes <n>`: budżet czasu zegarowego od aktywacji. Po przekroczeniu dezaktywuje workflow i pozwala na uczciwe częściowe zatrzymanie, zapisane w śladzie zdarzeń sesji.
- `--end partial|failed --reason <text>`: kończy przebieg, który limit albo brak uprawnienia zatrzymał przed ukończeniem. Następne zatrzymanie kończy workflow bez uruchamiania bramki i zapisuje go jako nieudany, wraz z powodem. `/work` i `/ultrawork` robią to w ostatnim kroku.

Zanim bramka, która przeszła, albo `--end` zakończy workflow, hook raz pyta o decyzje, których przebieg nie zapisał, na przykład o werdykt rundy przeglądu. Które były wymagane, pokazują potwierdzenia uruchomień. To, czego brakuje jeszcze przy następnym zatrzymaniu, trafia do dziennika zdarzeń sesji jako `decision.missing`.

Bez kontraktu tryb trwały zachowuje się jak opisano wyżej — kontrakt jest opcjonalny. Zobacz `goal set` w [referencji poleceń CLI](../cli-interfaces/commands.md#goal-set).

### Dezaktywacja {#deactivation}

Aby dezaktywować workflow trwały, użytkownik wysyła „stop”, „cancel”, „workflow done” albo to samo w dowolnym obsługiwanym języku, samo lub z ostatnim krokiem („stop and commit”). „Stop the dev server” prosi o coś innego i pozostawia workflow aktywny. „Wait”, „hold on” lub „pause” wstrzymuje go tylko do następnej wiadomości. Dezaktywacja:
1. Usuwa plik stanu z `.agents/state/`
2. Pozwala sesji znów się zatrzymać
3. Przywraca zwykłe działanie

Workflow może także zakończyć się naturalnie, gdy wszystkie kroki zostaną ukończone i końcowa bramka przejdzie. Jeśli skonfigurowano bramkę przez `goal set`, przejście tej bramki dezaktywuje workflow automatycznie.

---

## Typowe sekwencje workflowów {#typical-workflow-sequences}

| Cel | Sekwencja |
|------|----------|
| Funkcja w jednej domenie | Opisz zadanie → odpowiednia umiejętność → implementacja → ukierunkowana weryfikacja |
| Cel przekazany od początku do końca | `/oma-mode` → wybór trasy → kontynuacja do spełnienia warunku zakończenia → raport |
| Złożony projekt wielodomenowy | `/work` → PM planuje → przegląd w autoryzowanym zakresie → uruchomienie agentów → przegląd QA → poprawki → raport |
| Wykonanie ustalonego planu | `/plan` → podział zadań → `/work` → rozstrzygnięcie zależności → uruchomienie niezależnych zadań → weryfikacja każdego zadania → raport |
| Dostarczenie o maksymalnej jakości | `/ultrawork` → PLAN (plan + 2 przeglądy) → IMPL → VERIFY (3 przeglądy) → REFINE (3 przeglądy + porządki) → SHIP (2 przeglądy); tylko te przeglądy, których wymaga zmiana |
| Badanie błędu | `/debug` → reprodukcja → przyczyna źródłowa → minimalna poprawka → test regresji → skan podobnych wzorców |
| Pipeline od designu do implementacji | `/brainstorm` → dokument designu → `/plan` → podział zadań → `/work` → implementacja równoległa → `/review` → `/scm` |
| Konfiguracja nowej bazy kodu | `/deepinit` → AGENTS.md |

---

## Zobacz także {#see-also}

- [Wykonywanie równoległe](./parallel-execution.md): `oma agent spawn` i monitorowanie
- [Struktura projektu](./project-structure.md): gdzie znajdują się pliki stanu workflowów i pamięci
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): bramka zatrzymania i budżet dla workflowów trwałych
- [Przewodnik po projekcie wieloagentowym](../guide/multi-agent-project.md)
- [Rozwiązywanie problemów](../guide/troubleshooting.md)
- [Słownik](../getting-started/glossary.md)
