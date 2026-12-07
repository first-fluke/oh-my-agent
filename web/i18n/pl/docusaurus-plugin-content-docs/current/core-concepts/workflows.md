---
title: Workflowy
description: "Pełna referencja wszystkich 21 workflowów oh-my-agent: komendy slash, tryby trwałe i nietrwałe, słowa kluczowe wyzwalające w 11 językach, fazy i kroki, odczytywane i zapisywane pliki, mechanika automatycznego wykrywania przez triggers.json i keyword-detector.ts, filtrowanie wzorców informacyjnych oraz zarządzanie stanem trybu trwałego."
---

# Workflowy {#workflows}

Workflowy to uporządkowane, wielokrokowe procesy uruchamiane komendami slash; pięć trybów trwałych uruchamia się też wtedy, gdy zwykła prośba wymienia je po nazwie. Definiują sposób współpracy agentów nad zadaniami — od narzędzi jednofazowych po złożone, pięciofazowe bramki jakości.

Istnieje 21 workflowów, z których 5 jest [trwałych](../getting-started/glossary.md#persistent-workflow) (utrzymują stan i nie mogą zostać przypadkowo przerwane).

## Workflowy w skrócie {#workflows-at-a-glance}

| Workflow | Zastosowanie | Trwały |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Tryb autonomiczny: podajesz cel, a on wybiera trasę, wykonuje ją i kontynuuje do osiągnięcia celu | Tak |
| [`/work`](#work) | Budowa obejmująca wiele domen w jednym przebiegu: plan PM, równoległa implementacja, QA całego wyniku, pętla poprawek | Tak |
| [`/ultrawork`](#ultrawork) | Pięciofazowy workflow jakości z 12 odizolowanymi etapami przeglądu | Tak |
| [`/ralph`](#ralph) | Przestarzały alias `/oma-mode` | Tak |
| [`/orchestrate`](#orchestrate) | Wykonanie istniejącego planu: równoległe przydzielanie zadań z weryfikacją każdego zadania | Tak |
| [`/plan`](#plan) | Podział zadań przez PM z zależnościami i kontraktami API | Nie |
| [`/brainstorm`](#brainstorm) | Ideacja w stylu design-first przed planowaniem | Nie |
| [`/architecture`](#architecture) | Decyzje architektoniczne, przeglądy i ADR | Nie |
| [`/deepinit`](#deepinit) | Generowanie AGENTS.md, ARCHITECTURE.md i `docs/` dla istniejącej bazy kodu | Nie |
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
| [`/explain`](#explain) | Interaktywne objaśnienie HTML dla zmiany w kodzie lub tematu | Nie |

---

## Wybór umiejętności lub workflowu {#choosing-a-skill-or-workflow}

Wybierz na podstawie koordynacji i weryfikacji wymaganej przez zadanie. Jeśli workflow został już wybrany, postępuj zgodnie z nim; kontynuuj aktywny workflow, dopóki jawnie go nie anulujesz ani nie zmienisz. Dla nowego zadania bez wybranego workflowu użyj tego przewodnika:

| Potrzeby zadania | Wybór | Przykład |
|---|---|---|
| Jedna domena bez koordynacji agentów | [Pojedyncza umiejętność](/docs/guide/single-skill) | Dodaj endpoint API i przetestuj jego walidację |
| Cel, który chcesz doprowadzić do końca bez wybierania workflowu | `/oma-mode` | Dodaj logowanie do tej aplikacji i kontynuuj, aż kontrole przejdą |
| Wiele domen, zaplanowanych, zaimplementowanych i przejrzanych w jednym przebiegu | `/work` | Koordynuj zmianę API z jej klientami webowymi i mobilnymi |
| Jawnie zlecony kompleksowy proces jakości | `/ultrawork` | Uruchom pełny przegląd planowania, implementacji, weryfikacji, dopracowania i gotowości do wydania |
| Plan, który ma zostać wykonany tak, jak go zapisano, z osobną weryfikacją każdego zadania | `/orchestrate` | Uruchom równolegle zadania z `/plan` i uzyskaj dla każdego status: ukończone, częściowe albo nieudane |

`/work` i `/orchestrate` wykonują niezależne zadania równolegle. Różnią się tym, skąd pochodzi plan i jak sprawdzany jest wynik. W `/work` PM pisze nowy plan i go przedstawia, po implementacji QA przegląda cały wynik, a ustalenia CRITICAL i HIGH trafiają do pętli poprawek. `/orchestrate` ładuje gotowy plan albo, gdy go nie ma, tworzy go przez `/plan`, więc nie musisz najpierw uruchamiać `/plan`. Zamraża ten plan przy pierwszym przydzieleniu zadania i weryfikuje każde zadanie osobno; zadanie, któremu skończą się próby, jest raportowane jako częściowe lub nieudane. Gdy nie masz pewności, zacznij od `/oma-mode`: sam wybiera spośród tych tras. Wybierz `/work`, gdy chcesz przepływu prowadzonego przez PM z jednym przebiegiem QA dla całego wyniku, a `/orchestrate` bezpośrednio, gdy plan jest już ustalony.

Kryteria akceptacji i testy należą także do zadań z pojedynczą umiejętnością. `/oma-mode` zapisuje je jako kryteria ukończenia i zleca niezależnemu sędziemu ponowne sprawdzenie każdego kryterium po każdej iteracji. Może zatrzymać się z nieukończoną albo zablokowaną pracą, gdy zadziałają jego limity.

Ta tabela jest wskazówką wyboru, a nie automatycznym routerem workflowów. Host agent może zalecić odpowiednie podejście; rekomendacja lub objaśnienie workflowu go nie uruchamia. Komenda slash wybiera go jawnie. Gdy hook wykrywania słów kluczowych jest włączony, dopasowane skonfigurowane słowa kluczowe albo wzorce również mogą go aktywować, z uwzględnieniem filtrów zapytań informacyjnych. Detektor nie klasyfikuje liczby domen, nie sprawdza gotowości planu ani nie stosuje tabeli jako algorytmu priorytetów.

Przegląd planu korzysta z autoryzacji już udzielonej dla zadania. Agenci pytają tylko o istotną brakującą decyzję albo działanie wykraczające poza ten zakres. Przegląd gotowości do wydania sam nie upoważnia do publikacji ani wdrożenia.

---

## Workflowy trwałe {#persistent-workflows}

Workflowy trwałe działają do czasu ukończenia wszystkich zadań. Utrzymują stan w `.agents/state/` i ponownie wstrzykują kontekst `[OMA PERSISTENT MODE: ...]` przy każdej wiadomości użytkownika, dopóki nie zostaną jawnie dezaktywowane.

Tryb trwały uruchamia się wyłącznie przy **jawnym wywołaniu**: slash commandzie workflowu (`/ultrawork` albo formie z przestrzenią nazw, np. `/oma:ultrawork`) lub własnej nazwie workflowu w zwykłym tekście (lista `explicit` w `triggers.json`: „oma-mode”, „orchestrate” i wymienione tam tłumaczenia, „ultrawork”/„ulw”, „work mode”/„work workflow”, „ralph”/„랄프”). Hook słów kluczowych nie otwiera workflowu na podstawie żadnego innego zdania.

### /oma-mode {#oma-mode}

**Opis:** Tryb autonomiczny. Podajesz cel; tryb wybiera trasę, wykonuje ją bez pytania, którego workflowu użyć, i kontynuuje, aż niezależny sędzia zaliczy każde kryterium ukończenia albo zostanie osiągnięty limit.

**Trwały:** Tak. Plik stanu: `.agents/state/oma-mode-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "oma-mode" |

**Kroki:**
1. **Krok 1, odczytaj cel:** Ustal oczekiwany wynik, każdy jawny wybór lub limit oraz warunek zakończenia, zapisany jako kryteria ukończenia, z których każde zawiera weryfikację możliwą do wykonania przez sędziego (wskazaną przez Ciebie kontrolę, a w przeciwnym razie kontrole wyprowadzone z opisanego zachowania). Kryteria są ustalane przed uruchomieniem pierwszej trasy.
2. **Krok 2, wybierz trasę:** Wygrywa pierwszy pasujący wiersz: workflow lub umiejętność wskazane z nazwy; odpowiedź tylko do odczytu na pytanie; `/debug` przy nieprawidłowym zachowaniu; `/review` dla przeglądu; `/plan` dla samego planu; inny workflow, który odpowiada za dany wynik; `/ultrawork` tylko na jawne żądanie; **Open-ended** (`open-ended-protocol.md`) dla dużej, wysoce niepewnej lub przekrojowej zmiany, której niewiadome uniemożliwiają wiarygodny plan z góry (najpierw najbardziej ryzykowne niewiadome, najpierw mechanizm weryfikacji, atomowe jednostki możliwe do niezależnego wdrożenia); jeden właściciel dla zmiany, którą może ukończyć jeden agent: wyspecjalizowany subagent właściwej umiejętności albo ta sesja, gdy takiej roli nie ma; `/orchestrate` dla zmiany, której części różni specjaliści mogą budować niezależnie, albo takiej, która jest zbyt duża na kontekst jednego agenta. Gdy umiejętność `oma-orchestration` nie jest zainstalowana, zmiana trafia do `/work`, a gdy `/work` też jest niedostępny — do właściwej umiejętności.
3. **Krok 3, podaj i zapisz:** Wypisz jedną linię `Route:` i zapisz wybór jako decyzję routingu. Tryb nie czeka na potwierdzenie.
4. **Krok 4, wykonaj:** Postępuj zgodnie z wybranym workflowem, sekwencją open-ended lub umiejętnością bez zmian. Gdy okaże się, że praca należy do innego wiersza, zmień trasę, wypisując nową linię `Route:`. Każdy krok lub jednostka trasy jest kopiowana pod swoją nazwą na listę zadań i oznaczana jako wykonana albo jako pominięta wraz z powodem.
5. **Krok 5, oceń i kontynuuj:** Osobno uruchomiony sędzia ze świeżym kontekstem wykonuje weryfikację każdego kryterium i zapisuje PASS, FAIL, REGRESSED lub BLOCKED. Same wyniki PASS kończą przebieg; kryterium z wynikiem FAIL lub REGRESSED uruchamia kolejną iterację obejmującą wyłącznie pozostałą pracę. Przebieg zatrzymuje się po 5 iteracjach albo gdy trasa osiągnie własny budżet prób, limit kosztu lub termin; tryb nigdy nie uruchamia kolejnej trasy, żeby obejść ten limit. Po każdej ocenie `oma verify judge` sprawdza artefakty: raport musi być powiązany z zakończonym potwierdzeniem uruchomienia `qa-reviewer`, którego dowody nadal odpowiadają workspace, albo musi istnieć zapis o fallbacku inline. Iteracja, która nie przejdzie tej kontroli, nie jest uznawana za ocenioną.
6. **Krok 6, zaraportuj:** Wykorzystane trasy, zmiany, końcowy stan każdego kryterium wraz z dowodami sędziego oraz to, co pozostało, zredagowane zgodnie z `anti-ai-prose.md` dla zwięzłego języka bez pustych frazesów. Następnie tryb kończy tryb trwały, aby sesja mogła się zatrzymać. Raport zawiera każde ostrzeżenie z końcowego uruchomienia `oma verify judge`, w tym to o sędzim, który ma tego samego dostawcę i model co implementujący.

**Kiedy używać:** Gdy chcesz przekazać cel, zamiast wybierać workflow. Na hostach z natywną pętlą `/goal` (takich jak Claude Code i Codex CLI) możesz sterować zewnętrznymi ponowieniami za pomocą `/goal`, ustawiając jako warunek zatrzymania raport sędziego `/oma-mode` zaliczający każde kryterium. Publikacja, wdrożenie, działania destrukcyjne, wydatki ponad podany budżet i buildy nadal wymagają Twojej autoryzacji.

---

### /work {#work}

**Opis:** Workflow zespołowy do pracy obejmującej wiele domen. Najpierw PM tworzy plan, potem agenci wykonują pracę w autoryzowanym zakresie, a następnie następuje przegląd QA i usunięcie problemów.

**Trwały:** Tak. Plik stanu: `.agents/state/work-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "work mode", "work workflow" |

Samo słowo „work” nie jest wyzwalaczem — to zwykłe słownictwo („Does this work on Windows?”). „step by step” i jego tłumaczenia również nie uruchamiają tego workflowu.

**Kroki:**
1. **Krok 0, przygotowanie:** Odczytaj umiejętności, ładowanie kontekstu i protokół pamięci. Zapisz początek sesji.
2. **Krok 1, analiza wymagań:** Ustal zaangażowane domeny. Jeśli jest jedna domena, zasugeruj bezpośrednie użycie agenta.
3. **Krok 2, planowanie przez agenta PM:** PM rozkłada wymagania, definiuje kontrakty API, tworzy uporządkowany według priorytetów podział zadań i zapisuje go w `.agents/results/plan-{sessionId}.json`.
4. **Krok 3, przegląd planu:** Przedstaw plan i działaj w ramach istniejącej autoryzacji. Pytaj tylko o istotną brakującą decyzję albo nową autoryzację.
5. **Krok 4, uruchom agentów:** Uruchamiaj według poziomu priorytetu, równolegle w obrębie poziomu, w osobnych workspace'ach.
6. **Krok 5, monitoruj:** Odpytuj pliki postępu i sprawdzaj zgodność kontraktu API między agentami.
7. **Krok 6, przegląd QA:** Uruchom agenta QA do sprawdzenia bezpieczeństwa (OWASP), wydajności, dostępności i jakości kodu.
8. **Krok 6.1, pomiary** (warunkowo): Zapisz baseline, gdy potrzebne jest zdefiniowane porównanie.
9. **Krok 7, iteruj:** Jeśli znaleziono problemy CRITICAL/HIGH, ponownie uruchom odpowiedzialnych agentów. Jeśli ten sam problem wystąpi po 2 próbach, aktywuj Pętlę eksploracji.

**Kiedy używać:** Funkcje obejmujące wiele domen, gdy chcesz przepływu prowadzonego przez PM: workflow planuje, buduje równolegle i przegląda cały wynik w jednym przebiegu.

---


### /ultrawork {#ultrawork}

**Opis:** Workflow skupiony na jakości. Obejmuje 5 faz, łącznie 17 kroków i 12 odizolowanych etapów przeglądu. Każda faza ma bramkę, która musi przejść przed kontynuacją.

**Trwały:** Tak. Plik stanu: `.agents/state/ultrawork-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "ultrawork", "ulw" |

**Fazy i kroki:**

| Faza | Kroki | Agent | Perspektywa przeglądu |
|-------|-------|-------|-------------------|
| **PLAN** | 1–4 | Agent PM (autor, krok 1) + recenzenci CCR (kroki 2–4) | Kompletność, metarecenzja, nadmierne projektowanie/prostota |
| **IMPL** | 5 | Agenci deweloperscy (uruchomieni) | Implementacja |
| **VERIFY** | 6–8 | Recenzenci CCR | Zgodność, bezpieczeństwo (OWASP), zapobieganie regresji |
| **REFINE** | 9–13 | Agent refaktoryzacji (kroki 9, 11, 13) + recenzenci CCR (kroki 10, 12) | Dzielenie plików, ponowne użycie, wpływ kaskadowy, spójność, martwy kod |
| **SHIP** | 14–17 | Recenzenci CCR | Jakość kodu (lint/coverage), przepływ UX, powiązane problemy, gotowość wdrożeniowa |

Każdy etap przeglądu działa jako osobny subagent recenzujący ze świeżym kontekstem ([przegląd międzykontekstowy, Cross-Context Review](../getting-started/glossary.md#cross-context-review-ccr)). Agent PM nie przegląda inline własnego planu.

**Definicje bramek:**
- **PLAN_GATE:** Plan udokumentowany, założenia wymienione, alternatywy rozważone, przegląd nadmiernego projektowania wykonany, zakres autoryzowany.
- **IMPL_GATE:** Odpowiednie kontrole i testy nieemitujące przechodzą, zmodyfikowano tylko zaplanowane pliki, zapisano bazowe dowody dla rzeczywistych eksperymentów. Kontrole builda uruchamiaj tylko po jawnym zażądaniu.
- **VERIFY_GATE:** Implementacja spełnia wymagania, zero CRITICAL, zero HIGH, brak regresji, spełnione odpowiednie cele pomiarowe projektu.
- **REFINE_GATE:** Przestrzegane reguły utrzymywalności projektu, uchwycone możliwości integracji, sprawdzone efekty uboczne, kod oczyszczony, brak nierozwiązanej regresji.
- **SHIP_GATE:** Kontrole jakości przechodzą, UX zweryfikowany, powiązane problemy usunięte, checklista wdrożeniowa ukończona, odpowiednie cele pomiarowe projektu spełnione na podstawie aktualnych dowodów. Korzystaj z istniejącej autoryzacji; publikacja lub wdrożenie wymaga autoryzacji dla tej czynności.

**Zachowanie po niepowodzeniu bramki:**
- Pierwsze niepowodzenie: wróć do właściwego kroku, popraw i spróbuj ponownie.
- Drugie niepowodzenie tego samego problemu: oceń przyczynę ponownie; jeśli alternatywy warto przetestować w ramach pozostałego budżetu, porównaj izolowane eksperymenty z wymaganym zachowaniem i zdefiniowanymi metrykami.
- Limity: niepowodzenie PLAN wraca do kroku 1 tylko przed pierwszym przydzieleniem zadania (potem plan jest niezmienny). Retry VERIFY i REFINE kończą się, gdy liczba niepowodzeń bramek osiągnie skonfigurowane maksimum (domyślnie 5 cykli VERIFY + REFINE) albo gdy zostanie przekroczony limit kosztu sesji.

```mermaid
flowchart TD
  S1["Step 1: PM Agent writes the plan JSON"] --> PR["Steps 2-4: 3 CCR reviewers, completeness, meta-review, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S5["Step 5: implementation agents in parallel"]
  S5 --> IG{"IMPL_GATE"}
  IG -->|"fail: re-spawn failed agents"| S5
  IG -->|pass| VR["Steps 6-8: 3 CCR reviewers, alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|fail| VL{"cycle limit or cost cap reached?"}
  VL -->|"no: root-cause fix"| S5
  VG -->|pass| RF["Steps 9-13: 2 CCR reviews, then refactor actions"]
  RF --> RG{"REFINE_GATE"}
  RG -->|fail| RL{"cycle limit or cost cap reached?"}
  RL -->|"no: re-spawn Refactor Agent"| RF
  RG -->|"pass, or recorded skip"| SR["Steps 14-17: 4 CCR reviewers, quality, UX, related issues, deployment"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: re-run affected steps"| SR
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  VL -->|yes| STOP(["Stop: save step results, report unresolved items"])
  RL -->|yes| STOP
```

**Ulepszenia warunkowe:** porównania zdefiniowanych metryk, decyzje i dowody z eksperymentów, eksploracja hipotez w ramach budżetu oraz wnioski poparte przyczynami nadającymi się do ponownego użycia.

**Warunek pominięcia REFINE:** zadania Simple poniżej 50 linii.

**Kiedy używać:** Pełny proces przeglądu przed decyzją, czy wynik jest gotowy do wydania. Workflow zapisuje kontrole i ustalenia; nie podejmuje za Ciebie decyzji o gotowości produkcyjnej.

---

### /ralph {#ralph}

**Opis:** Przestarzały alias [`/oma-mode`](#oma-mode). Nie opakowuje już `/ultrawork`. Kryteria ukończenia, niezależny [sędzia](../getting-started/glossary.md#judge) i limit 5 iteracji, za które wcześniej odpowiadał, są teraz częścią `/oma-mode`.

**Trwały:** Tak. Plik stanu: `.agents/state/ralph-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "ralph", "랄프" |

**Co robi:** Uruchamia `/oma-mode` z dwoma ustawieniami na stałe: kryteria ukończenia są zawsze definiowane przed uruchomieniem pierwszej trasy, a każda iteracja, która zmieniła projekt, podlega ocenie sędziego, łącznie z pojedynczą wskazaną edycją.

**Kiedy używać:** Zamiast tego używaj `/oma-mode`. Polecenie `oma ralph verify` oraz bramka artefaktów ultrawork, którą uruchamiało, zostały usunięte wraz z tą zmianą.

---

### /orchestrate {#orchestrate}

**Opis:** Automatyczne równoległe wykonywanie agentów przez CLI. Uruchamia subagentów przez CLI, koordynuje je za pomocą trwałego stanu uruchomienia i potwierdzeń, monitoruje postęp oraz wykonuje pętle weryfikacji.

**Trwały:** Tak. Plik stanu: `.agents/state/orchestrate-state-{sessionId}.json`.

**Słowa kluczowe wyzwalające:**
| Język | Słowa kluczowe |
|----------|----------|
| Jawne (trwałe) | "orchestrate", "オーケストレート", "orquestar", "orchestrer", "orchestrieren", "orquestrar", "оркестровать", "orkestreren", "orkiestrować" |

Zdania takie jak „do everything”, „전부 해줘” czy „build me an app” nie uruchamiają tego workflowu.

**Kroki:**
1. **Krok 0, przygotowanie:** Odczytaj umiejętność koordynacji, przewodnik ładowania kontekstu i protokół pamięci. Wykryj dostawcę.
2. **Krok 1, załaduj/utwórz plan:** Sprawdź `.agents/results/plan-{sessionId}.json`, a następnie najnowszy `plan-*.json`. Jeśli nie ma planu — albo plan nie jest gotowy do wykonania (zadaniu brakuje agenta, poziomu priorytetu, zależności lub kryteriów akceptacji) — deleguj inline do `/plan`, aby utworzyć plan z tym samym ID sesji. Przedstaw plan i ponownie użyj istniejącej autoryzacji; przed delegowaniem pytaj tylko o istotną brakującą decyzję albo nową autoryzację.
3. **Krok 2, inicjalizacja sesji:** Załaduj `oma-config.yaml`, wyświetl tabelę mapowania CLI i użyj ID sesji z utworzenia planu albo wygeneruj je (`session-YYYYMMDD-HHMMSS`). Dla każdego zadania wybierz potrzebne mu referencje umiejętności, dopasowując zadanie do sygnatur intencji zainstalowanych umiejętności; wystarczy jedna pewnie dopasowana umiejętność. Utwórz `orchestrator-session-{sessionId}.md` i `task-board-{sessionId}.md` w skonfigurowanym magazynie pamięci i zapisz tam wybrane referencje każdego zadania oraz uzasadnienie wyboru. To notatki koordynatora; launcher ich nie wymusza.
4. **Krok 3, uruchom agentów:** Dla każdego poziomu priorytetu (od najniższego: najpierw poziom 1, potem poziom 2 i tak dalej) uruchamiaj agentów metodą właściwą dla dostawcy (natywni subagenci, gdy bieżący runtime i dostawca docelowy się zgadzają; `oma agent spawn` dla pracy zewnętrznej lub między dostawcami). Każdy agent otrzymuje swoje zadanie, kontrakty API i wybrane dla niego referencje wraz z warunkami ich ładowania. Nigdy nie przekraczaj MAX_PARALLEL (domyślnie 3).
5. **Krok 4, monitoruj:** Sprawdzaj stan procesów przez `oma agent status`. Preferuj powiadomienia hosta o ukończeniu; w przeciwnym razie odpytuj z ograniczonym backoffem zmienione pliki `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` przypisane do uruchomienia, odczytuj uporządkowane potwierdzenia i aktualizuj tablicę zadań. Obserwuj ukończenia, błędy i awarie.
6. **Krok 5, weryfikuj:** Dla każdego ukończonego agenta uruchom mechaniczną samokontrolę (lint, typecheck, testy, zakres diffu; do 3 cykli), następnie `verify.sh {agent-type} {workspace}` (backend, frontend, mobile, qa, debug i pm; pozostałe typy agentów zapisują `SKIP`), a potem krzyżowy przegląd QA. Po niepowodzeniu weryfikacji uruchom ponownie z kontekstem błędu. Powtarzające się niepowodzenia mogą uzasadniać alternatywne hipotezy, ale pierwotna próba, każde ponowienie i każda hipoteza zużywają ten sam łączny budżet odzyskiwania (`max_attempts`, domyślnie 3 łącznie z pierwotną próbą). Jeśli budżet nie wystarcza na rundę porównawczą, zachowaj nierozwiązane dowody.
7. **Krok 6, zbierz:** Odczytaj pliki wyników przypisane do uruchomienia i ustrukturyzowane zgłoszenia, a następnie skompiluj podsumowanie.
8. **Krok 7, raport końcowy:** Przedstaw podsumowanie sesji. Jeśli przeprowadzono eksperymenty, podsumuj dowody i decyzje; zapisuj wnioski tylko wtedy, gdy ustalono przyczynę nadającą się do ponownego użycia.

```mermaid
flowchart TD
  S1{"Step 1: usable plan JSON?"} -->|no| MK["Create the plan inline with /plan, same session ID"]
  S1 -->|yes| S2
  MK --> S2["Step 2: session ID, task references, task board"]
  S2 --> S3["Step 3: dispatch by priority tier, tier 1 first; native subagent or oma agent spawn --task-id"]
  S3 --> S4["Step 4: monitor with oma agent status and progress files"]
  S4 --> SC["Step 5: mechanical self-check, up to 3 cycles"]
  SC --> VS{"verify.sh, or SKIP for unsupported agent types"}
  VS -->|"PASS or SKIP"| QA{"QA cross-review"}
  QA -->|"FAIL: findings back to the agent"| SC
  QA -->|PASS| S6["Step 6: collect claims; emit and verify the QA verdict"]
  S6 --> S7(["Step 7: final report"])
  VS -->|FAIL| CL{"classify the failure"}
  CL -->|"workflow evidence"| EV(["one metadata-only repair, then partial handoff if it still fails"])
  CL -->|product| BG{"attempts left in max_attempts?"}
  BG -->|"yes: retry with error context or a 2-3 hypothesis round"| S3
  BG -->|no| STOP(["preserve partial evidence; report partial or failed"])
  QA -.->|"review limit reached"| STOP
```

**Pliki odczytywane:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, pliki postępu/wyników przypisane do uruchomienia oraz ustrukturyzowane potwierdzenia uruchomień.
**Pliki zapisywane:** przypisany do uruchomienia stan sesji/tablicy zadań w skonfigurowanym magazynie pamięci, ustrukturyzowane potwierdzenia i zgłoszenia oraz raport końcowy.

**Kiedy używać:** Wykonanie planu, który jest już ustalony, zwykle zaraz po `/plan`, gdy chcesz osobnej weryfikacji każdego zadania i statusu dla każdego z nich. Workflow kończy się bez przebiegu QA dla całego wyniku; gdy go potrzebujesz, uruchom potem `/review`.

---

## Workflowy nietrwałe {#non-persistent-workflows}

### /plan {#plan}

**Opis:** Podział zadania sterowany przez PM. Analizuje wymagania, wybiera stos technologiczny, rozkłada zadania według priorytetów i zależności oraz definiuje kontrakty API.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/plan`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Zbierz wymagania -> przeanalizuj wykonalność techniczną (analiza kodu MCP) -> oceń złożoność (Simple/Medium/Complex) -> zdefiniuj kontrakty API (jeśli praca przekracza granice) -> rozłóż zadania -> przejrzyj z użytkownikiem -> zapisz artefakty planu (JSON maszynowy + czytelny dla człowieka tracker Markdown dla Medium/Complex).

**Wynik:** `.agents/results/plan-{sessionId}.json`, zapis pamięci oraz (dla Medium/Complex) `docs/plans/work/{NNN}-{name}.md` z tabelą zadań, dziennikiem decyzji i notatkami postępu. Cykl życia śledzi pole `Status` w nagłówku Markdown (`Active` -> `Completed`); planów nie przenosi się między katalogami. Podejścia wybrane przez `/brainstorm` są zapisywane w `docs/decisions/{NNN}-{name}.md`.

**Wykonanie:** Inline (bez uruchamiania subagentów). Workflow `/orchestrate` lub `/work` zużywa plan, aktualizując pola zadania/statusu podczas wykonywania.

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

**Kroki:** Ujmij decyzję (nowa architektura / przegląd / analiza kompromisów / priorytetyzacja inwestycji / autorstwo ADR) -> wybierz metodologię przez routing diagnostyczny -> przeanalizuj bieżącą architekturę przez Serena REPL (`s.lsp.get_symbols_overview`, `s.lsp.find_symbol`, `s.lsp.find_referencing_symbols`) -> zsyntetyzuj opinie interesariuszy (tylko gdy przekrojowość uzasadnia koszt) -> przygotuj rekomendację z jawnymi założeniami, kompromisami, ryzykami i krokami walidacji -> przekaż do `/plan`, gdy potrzebna jest implementacja.

**Reguły:** NIE pisz w tym workflowie kodu implementacji ani planów zadań. Po decyzji architektonicznej przekaż pracę do `/plan`. Przez cały czas używaj narzędzi MCP; nie zastępuj ich surowym odczytem plików ani grepem.

**Kiedy używać:** Wybory architektury systemu, decyzje o granicach modułów/usług/własności, priorytetyzacja refaktoryzacji, autorstwo ADR, badanie problemów architektury (amplifikacja zmian, ukryte zależności, niezręczne API).

---

### /deepinit {#deepinit}

**Opis:** Pełna inicjalizacja projektu. Analizuje istniejącą bazę kodu, generuje AGENTS.md, ARCHITECTURE.md i uporządkowaną bazę wiedzy `docs/`.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/deepinit`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Przygotowanie -> analiza bazy kodu (typ projektu, architektura, niejawne reguły, domeny, granice) -> generowanie ARCHITECTURE.md (mapa domeny, poniżej 200 linii) -> generowanie bazy wiedzy `docs/` (decisions/, plans/, generated/, product-specs/, references/, dokumenty domenowe) -> generowanie głównego AGENTS.md (około 100 linii, spis treści) -> generowanie granicznych plików AGENTS.md (pakiety monorepo, każdy poniżej 50 linii) -> aktualizacja istniejącego harnessu (przy ponownym uruchomieniu) -> walidacja (brak martwych linków, limity linii).

**Wynik:** AGENTS.md, ARCHITECTURE.md, docs/decisions/, docs/plans/, docs/PLANS.md, docs/QUALITY-SCORE.md, docs/CODE-REVIEW.md oraz znalezione dokumenty właściwe dla domen.

---

### /review {#review}

**Opis:** Pełny pipeline przeglądu QA. Audyt bezpieczeństwa (OWASP Top 10), analiza wydajności, kontrola dostępności (WCAG 2.2 AA) i przegląd jakości kodu.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/review`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Ustal zakres przeglądu -> automatyczne kontrole bezpieczeństwa (`npm audit`, `bandit` albo odpowiednik dla danego stosu) -> ręczny przegląd bezpieczeństwa (OWASP Top 10) -> analiza wydajności -> przegląd dostępności (WCAG 2.2 AA) -> przegląd jakości kodu -> wygeneruj raport QA.

**Zakres:** Zakres wynika z żądania: konkretne pliki, branch funkcji, PR albo cały projekt. PR lub branch jest porównywany diffem z branchem bazowym. Gdy zakres nie został podany, workflow przegląda bieżące niezacommitowane zmiany i zmiany na branchu oraz podaje to założenie; pyta tylko wtedy, gdy nie ma z czego wyprowadzić zakresu.

**Opcjonalna pętla poprawka–weryfikacja** (z `--fix`): po raporcie QA uruchom agentów domenowych, aby poprawili problemy CRITICAL/HIGH, ponownie uruchom QA i powtórz maksymalnie 3 razy.

**Delegowanie:** Przy dużym zakresie deleguje kroki 2–7 uruchomionemu subagentowi QA.

---


### /security {#security}

**Opis:** Uruchom umiejętność `oma-security` dla kodu źródłowego, umiejętności agentów lub komponentów MCP. Workflow wybiera odpowiedni silnik, zapisuje zakres sprawdzenia i dowody, weryfikuje ustalenia oraz stosuje skonfigurowaną bramkę CI. Test penetracyjny testowego wdrożenia webowego o określonym zakresie odbywa się tylko na wyraźne żądanie ARTEX, na platformie ARTEX, którą dostarczasz i która została sprawdzona.

**Punkt wejścia:** `/security`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania. Wewnątrz workflowu Deepsec i skanery Cisco są wybierane według celu i intencji. Skan repozytorium obejmuje tylko kod źródłowy; skany umiejętności, MCP i runtime nie są dodawane w sposób dorozumiany.

**Cele i silniki:**

| Cel | Silnik |
|--------|--------|
| Kod źródłowy | Domyślnie Vercel Deepsec; Cisco AI Deep SAST na żądanie |
| Pakiet umiejętności agenta | Cisco Skill Scanner |
| Komponent lub serwer MCP | Cisco MCP Scanner |
| Testowe wdrożenie webowe (test penetracyjny runtime) | Domyślnie brak. ARTEX tylko na wyraźne żądanie, na dostarczonej przez użytkownika i sprawdzonej platformie ARTEX, w granicach autoryzowanego celu i zakresu wykonania |

Testowanie runtime nie ma dołączonego silnika: umiejętność nie instaluje, nie buduje ani nie wdraża platformy ARTEX. Bez wyraźnego żądania ARTEX, konkretnego testowego wdrożenia webowego i sprawdzonej platformy workflow podaje brakujący warunek wstępny, zapisuje etap runtime jako `skipped` i kontynuuje pozostałe wybrane operacje.

Metodyka audytu Cloudflare służy do niezależnej weryfikacji i odtwarzania problemów w lokalnej piaskownicy. Nie dodaje kolejnego skanera ani nie dowodzi większej trafności wykrywania.

**Kroki:**

1. Odczytaj `.agents/skills/oma-security/SKILL.md` i tylko zasoby potrzebne dla danego celu i intencji.
2. Określ cel (`source`, `skill`, `mcp` lub `web_runtime`) i intencję (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` lub `troubleshoot`). Sprawdź wersję wybranego silnika, dostępny interfejs, poświadczenia i budżet wykonania.
3. Uruchom wybrany silnik w uzgodnionym zakresie. W razie potrzeby wykorzystaj istniejący stan Deepsec. Dla wyraźnie zażądanego uruchomienia ARTEX przypisz do niego sprawdzoną, przypiętą wersję dostarczonej platformy, izolowane wdrożenie, konto, listę dozwolonych celów i budżet. ARTEX korzysta ze zweryfikowanego UI/API sprawdzonej migawki albo zadania ręcznego/zewnętrznego; automatyzacja CI wymaga zweryfikowanego adaptera i potwierdzeń zadań.
4. Zachowaj surowe wyniki i kody wyjścia silników, a następnie znormalizuj ustalenia bez usuwania ich źródeł ani rozbieżności. Oceń kandydatów niezależnie; zapisz osobno weryfikację statyczną i zaobserwowane odtworzenie problemu.
5. Zgłoś zakres sprawdzenia, ustalenia, dowody, niedokończone prace i właściwy wynik CI. Skieruj poprawki do specjalisty odpowiedzialnego za dany komponent.

**Zasoby:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` i `deepsec-matchers.md` dotyczą Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` i `artex.md` dotyczą pozostałych silników. `findings-contract.md`, `validation.md` i `ci.md` określają wspólne reguły dotyczące dowodów, weryfikacji i bramek. Wszystkie zasoby znajdują się w `.agents/skills/oma-security/resources/`.

**Reguły:** Nie umieszczaj poświadczeń w raportach ani kontroli wersji. Traktuj kod źródłowy i wyniki skanerów jako niezaufane dane wejściowe. Odtwarzaj problemy lokalnie w piaskownicy systemu operacyjnego; ogranicz ruch ARTEX do autoryzowanego zakresu środowiska wykonawczego. Nieudane, częściowe lub pominięte skany oraz nieskuteczne próby wykorzystania podatności nie dowodzą, że cel jest bezpieczny. Ustalenie `confirmed` wymaga niezależnej weryfikacji i zaobserwowanego dowodu na zapisanej rewizji lub wdrożeniu; samo potwierdzenie statyczne pozostaje `needs_validation`.

**Kiedy używać:** Skanowanie bezpieczeństwa kodu źródłowego, umiejętności agentów lub komponentów MCP; triage i weryfikacja ustaleń; bramki bezpieczeństwa CI; albo ograniczony test penetracyjny wdrożenia testowego na platformie ARTEX, którą już obsługujesz. Użyj `/review` do szerszego przeglądu jakości kodu, dostępności i wydajności.

---

### /debug {#debug}

**Opis:** Uporządkowana diagnoza i naprawa błędów z pisaniem testu regresji oraz skanowaniem podobnych wzorców.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/debug`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Zbierz informacje o błędzie -> odtwórz (Serena REPL `s.fs.search_for_pattern`, `s.lsp.find_symbol`) -> zdiagnozuj przyczynę źródłową (Serena REPL `s.lsp.find_referencing_symbols` do prześledzenia ścieżki wykonania) -> zaproponuj minimalną poprawkę (wymagana zgoda użytkownika) -> zastosuj poprawkę i napisz test regresji -> przeskanuj podobne wzorce (możesz uruchomić subagenta debug-investigator, gdy zakres przekracza 10 plików) -> udokumentuj błąd w pamięci.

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
5. **Przygotuj artefakt:** System designu tworzy lub aktualizuje `DESIGN.md` zgodnie z `design-md-spec.md`, zachowując wszystkie dziewięć sekcji, w tym sekcję 9 (Agent Prompt Guide). Tokeny są zgodne z `design-tokens.md` i mapują role semantyczne na istniejący system tokenów i format motywu projektu. Audyt zwraca ustalenia ze sprawdzonym miejscem, dowodem, skutkiem i rekomendacją i niczego nie edytuje.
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

**Opis:** Konwertuj plik z jednego formatu na inny, kierując go według kategorii mediów. **Dokumenty** (PDF przez `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML przez `kordoc`/`oma-hwp`) są wyodrębniane do Markdownu. Pliki **obrazów**, **wideo** i **audio** są transkodowane do formatu docelowego przez `ffmpeg` (już dostarczone dla `oma-video`).

**Słowa kluczowe wyzwalające:** Brak (wywoływany jawnie ze ścieżką pliku wejściowego).

**Kroki:** Zweryfikuj wejście i skieruj według kategorii (dokument `.pdf`/`.hwp*`; obraz `.jpg`/`.png`/`.webp`/…; wideo `.mp4`/`.mov`/…; audio `.mp3`/`.wav`/…) -> rozstrzygnij format docelowy (dokument domyślnie = Markdown; media = jawne `--to`) -> konwertuj (PDF: `uvx opendataloader-pdf`, skany używają hybrydowego OCR; HWP: `bunx kordoc@latest`; media: `ffmpeg`) -> normalizuj dokumenty (PDF: `uvx mdformat`; HWP: `flatten-tables.ts`) -> zweryfikuj (odczytaj Markdown / media `ffprobe`) -> zaraportuj format źródło→cel oraz wybory jakości/kodeka.

**Reguły:** Kieruj według kategorii — nigdy nie uruchamiaj konwertera dokumentów na pliku multimedialnym ani odwrotnie. Domyślna lokalizacja wyniku to ten sam katalog co plik wejściowy. Raportuj wybory jakości/kodeka dla mediów (transkodowanie nie jest bezstratne). Nigdy nie pomijaj kroków. Język odpowiedzi wynika z `.agents/oma-config.yaml`.

**Kiedy używać:** Konwersja dokumentów PDF lub koreańskiej rodziny HWP do Markdownu na potrzeby zasilania LLM/RAG albo transkodowanie obrazów (jpg→webp/png), wideo (mov→mp4, mp4→gif) i audio (wav→mp3) między formatami.

---

### /docs {#docs}

**Opis:** Wykrywanie dryfu dokumentacji i synchronizacja przez `oma-docs`. Tryb verify znajduje uszkodzone odwołania w całym Markdownie repozytorium (domyślne glob `**/*.md`); tryb sync proponuje poprawki per dokument dla stron dotkniętych diffem gita. Wykonuje się inline (bez uruchamiania subagentów); wszyscy dostawcy wywołują bezpośrednio `oma docs`.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/docs`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Wykryj tryb (`verify` domyślnie; `sync`, gdy prompt wspomina sync albo podaje zakres diffu gita) -> preflight (`command -v oma`; dla sync potwierdź użyteczny diff i przejdź do `HEAD~1..HEAD` jako fallbacku) -> verify: `oma docs verify --json` (wyjście `0` czyste, `1` uszkodzone odwołania) albo sync: `oma docs sync --json` dla zakresu -> zsyntetyzuj ustalenia w kontrakcie hosta LLM (verify: grupuj według CRITICAL/HIGH/MEDIUM/LOW z konkretnymi poprawkami; sync: szkicuj minimalne poprawki unified diff) -> przedstaw każdą poprawkę sync interaktywnie (`[y] apply [n] skip [d] show diff [s] show full proposal`; nigdy nie stosuj automatycznie) -> po zastosowaniu wygeneruj indeks ponownie przez `oma docs verify --json` -> zaraportuj tryb, liczbę według rodzaju i odnośniki do `docs/generated/doc-refs.json` / `url-drift.json`.

**Reguły:** Nigdy nie stosuj automatycznie poprawek sync (wymagane potwierdzenie `[y]` per dokument). Nigdy nie modyfikuj `.agents/` (SSOT). Jeśli brakuje `oma docs`, wypisz wskazówkę instalacji i zakończ — nie przechodź do ręcznych grepów.

**Pliki odczytywane:** docelowy Markdown (`**/*.md` albo żądany glob), `git diff` dla `changedFiles` w sync.
**Pliki zapisywane:** `docs/generated/doc-refs.json` (zawsze regenerowany przez verify), `docs/generated/url-drift.json` (gdy uruchamia się kontrola URL-i), zatwierdzone poprawki dokumentacji (po `[y]` w sync).

**Kiedy używać:** Sprawdzanie, czy dokumentacja nadal odpowiada bazie kodu (uszkodzone ścieżki plików, polecenia CLI, klucze konfiguracji, zmienne środowiskowe), albo proponowanie poprawek po zmianie kodu.

---

### /recap {#recap}

**Opis:** Dzienne lub okresowe podsumowanie pracy przez `oma-recap`. Rozstrzyga datę albo zakres z języka naturalnego, uruchamia `oma recap --json` dla historii wielu narzędzi AI (Grok, Claude, Codex, Qwen, Cursor, Antigravity), deleguje analizę tematów i formatowanie Markdownu do umiejętności, a następnie raportuje TL;DR oraz zapisaną ścieżkę. Wykonuje się inline (bez uruchamiania subagentów); wszyscy dostawcy wywołują bezpośrednio `oma recap`.

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/recap`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:** Wykryj tryb i rozstrzygnij zakres (`daily` domyślnie z dzisiejszą datą; `period`, gdy wyrażenia typu "this week" / "지난 7일" rozstrzygają się do `--window Nd`) -> wyodrębnij filtr `--tool` tylko, gdy użytkownik jawnie wymienia narzędzia (`grok, claude, codex, qwen, cursor, antigravity`) -> preflight (`command -v oma`) -> uruchom `oma recap --json` (daily: `--date YYYY-MM-DD` albo pominięte; period: `--window 7d` / `30d`) -> zsyntetyzuj i zapisz w kontrakcie umiejętności (próg tematu 15 minut, szablon dzienny albo wielodniowy) -> zaraportuj TL;DR w 3 punktach i ścieżkę zapisu.

**Reguły:** Nigdy nie modyfikuj `.agents/` (SSOT). Nigdy nie tłumacz automatycznie terminów technicznych (nazw projektu, narzędzi, flag CLI) w zapisanym podsumowaniu. Nie twórz podsumowania, gdy nie ma źródła.

**Pliki odczytywane:** historie rozmów narzędzi AI (przez `oma recap`).
**Pliki zapisywane:** `.agents/results/recap/{date}.md` albo `.agents/results/recap/{start}~{end}.md`.

**Kiedy używać:** Podsumowanie pracy wykonanej w narzędziach AI w danym dniu lub okresie (tydzień/miesiąc), opcjonalnie ograniczone do wskazanych narzędzi.

---

### /stack-set {#stack-set}

**Opis:** Automatycznie wykrywa stos technologiczny projektu i generuje referencje właściwe dla języka dla rozstrzygniętej umiejętności domenowej. Manifesty backendu kierują do `oma-backend`; stosy mobile (Swift/iOS przez `Package.swift`/`.xcodeproj`, Kotlin/Android przez `settings.gradle.kts`, Flutter przez `pubspec.yaml`, React Native przez `package.json` + react-native) kierują do `oma-mobile`; manifesty frontendu (Angular, Next.js, React, Vue, Svelte) kierują do `oma-frontend`. Gdy wykryto więcej niż jedną domenę, a żądanie żadnej nie wskazuje, workflow pyta, którą skonfigurować.

**Słowa kluczowe wyzwalające:** Brak (wyłączone z automatycznego wykrywania).

<!-- oma-docs:ignore-start -->
**Kroki:** Wykryj (przeskanuj manifesty: pyproject.toml, package.json, Cargo.toml, pom.xml, go.mod, mix.exs, Gemfile, *.csproj, Package.swift, *.xcodeproj, pubspec.yaml) -> potwierdź (wyświetl wykryty stos i uzyskaj potwierdzenie użytkownika) -> wygeneruj (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` z 8 wymaganymi wzorcami, a dla backendu `stack/api-template.*`; stos mobile trzyma fragment usługi API lub repozytorium w `stack/snippets.md`) -> zweryfikuj.
<!-- oma-docs:ignore-end -->

**Wynik:** Pliki w katalogu `stack/` rozstrzygniętej umiejętności domenowej (np. `.agents/skills/oma-backend/stack/` albo `.agents/skills/oma-mobile/stack/`). Nie modyfikuje SKILL.md ani `resources/`.

---

### /video {#video}

**Opis:** Przeprowadź umiejętność `oma-video` od początku do końca: brief → skrypt → narracja → wizualia → napisy → render-spec → zarządzany kompozytor HyperFrames (albo MoneyPrinterTurbo). Workflow tworzy odtwarzalny katalog uruchomienia i emituje prawdziwy `.mp4` dopiero po pomyślnym przejściu kontroli kompozytora i ffprobe. Konfiguracja dostawcy może opcjonalnie nie zawierać klucza dla obsługiwanych fallbacków zasobów; błąd kompozytora albo toolchainu nadal kończy przebieg niepowodzeniem. Wykonuje się inline (bez uruchamiania subagentów).

**Słowa kluczowe wyzwalające:** Brak. Uruchom go przez `/video`. Hook słów kluczowych nie otwiera tego workflowu na podstawie zdania.

**Kroki:**
1. **Rozstrzygnij brief i tryb:** wybierz `shorts` (9:16), `explainer` (16:9) albo `demo` (nagranie ekranu wykonane przez człowieka i dostarczone przez `--capture`); zastosuj domyślne wartości trybu, które można nadpisać flagami.
2. **Skomponuj skrypt:** wygeneruj sceny i narrację (LLM, gdy istnieje klucz, w przeciwnym razie deterministyczny zarys z briefu).
3. **Zsyntetyzuj zasoby:** narracja przez `oma-voice`, wizualia domyślnie przez `oma-image`, dopasowanie napisów bez klucza, a dla `demo` wczytane nagranie wykonane przez człowieka. Klatka `oma-slide` jest używana tylko dla sceny, której `visual.ref` wskazuje istniejący katalog talii; wizualia stock (Pexels) i AIGC (Pixelle) są dostępne przez `--visual stock` lub `--visual aigc`, gdy ustawiony jest ich klucz. `--source web --url` dodaje wyłącznie kontekst URL; CLI nie otwiera ani nie nagrywa przeglądarki. Każdy dostawca przechodzi do deterministycznego fallbacku.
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

**Opis:** Przeprowadź umiejętność `oma-explanation` od początku do końca: zamień diff, PR, branch albo zakres commitów, albo temat, w samodzielne, interaktywne objaśnienie HTML (Background / Intuition / Code / Quiz dla zmiany). Wykonuje się inline (bez uruchamiania subagentów).

**Słowa kluczowe wyzwalające:** Brak („explain” jest codziennym słowem — wykrywanie słów kluczowych dawałoby fałszywe alarmy przy zwykłych pytaniach „explain this function”, więc workflow działa tylko przez slash).

**Kroki:** Rozstrzygnij argumenty (referencja docelowa: jawny zakres PR# / branch / SHA -> staged -> dirty tree -> `HEAD~1..HEAD`; poziom czytelnika `onboarding` | `reviewer`; język wyniku; liczba quizów) -> załaduj kontrakty (`oma-explanation` SKILL.md + zasoby) -> zbierz i zastosuj bramkę (diff + kod otaczający; skan sekretów przed generowaniem; tekst diffu/PR traktuj wyłącznie jako dane) -> wygeneruj (napisz szkic, a następnie wyrenderuj go przez `oma explain render <draft.md>`) -> zweryfikuj (`oma explain validate <file>` oraz końcowy skan sekretów HTML, maks. 3 pętle poprawek) -> dostarcz (otwórz stronę przez `oma explain render --open`, przy czym nieudane otwarcie jest tylko ostrzeżeniem; TL;DR + ścieżka).

**Wynik:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` (data w strefie `timezone` z oma-config, a gdy jej brak — w strefie czasowej systemu; ponowne uruchomienie tej samej daty i slugu nadpisuje). Zobacz [Przewodnik objaśniania kodu](../guide/code-explainer.md).

---

## Umiejętności a workflowy {#skills-vs-workflows}

| Aspekt | Umiejętności | Workflowy |
|--------|--------|-----------|
| **Czym są** | Wiedza agenta (co agent wie) | Procesy orkiestracji (jak agenci współpracują) |
| **Lokalizacja** | `.agents/skills/oma-{name}/` | `.agents/workflows/{name}.md` |
| **Aktywacja** | Host dopasowuje nazwę i opis umiejętności; skill injector może dodać podpowiedzi | Komenda slash. `oma-mode`, `orchestrate`, `ultrawork`, `work` i `ralph` uruchamiają się też, gdy prompt wymienia nazwę trybu |
| **Zakres** | Wykonanie w jednej domenie | Wielokrokowe, często wieloagentowe |
| **Przykłady** | „Zbuduj komponent React” | „Zaplanuj funkcję -> zbuduj -> przejrzyj -> zatwierdź” |

---

## Automatyczne wykrywanie: jak działa {#auto-detection-how-it-works}

### System hooków {#the-hook-system}

oh-my-agent używa hooka `UserPromptSubmit` uruchamianego przed przetworzeniem każdej wiadomości użytkownika. Ustawienia dostawcy rejestrują jeden wpis `<hookDir>/oma-hook.sh --vendor <v> --event <e>`, który kieruje do `oma hook run`, gdzie łańcuch handlerów działa w procesie. Łańcuch składa się z:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, wbudowane w plik binarny `oma`): tabela `workflows` kieruje słowami kluczowymi wyłącznie do `oma-mode`, `orchestrate`, `ultrawork`, `work` i `ralph`, i to tylko po jawnej nazwie każdego trybu. Podpowiedzi słów kluczowych umiejętności znajdują się w tym samym pliku i pozostają bez zmian.
2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): logika TypeScript skanująca wejście użytkownika względem tych jawnych nazw i wstrzykująca kontekst aktywacji workflowu.
3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): egzekwuje wykonywanie workflowu trwałego przez sprawdzanie aktywnych plików stanu i ponowne wstrzykiwanie kontekstu workflowu.

### Przepływ wykrywania {#detection-flow}

1. Użytkownik wpisuje prompt
2. Hook sprawdza, czy prompt zaczyna się od `/command` (jeśli tak, pomija wstrzykiwanie słów kluczowych; komenda ładuje workflow). Trwała komenda slash nadal zapisuje plik stanu danego trybu
3. Hook oczyszcza wejście (usuwa bloki kodu, ciągi w cudzysłowach i wklejone bloki echo systemu), a następnie skanuje listy słów kluczowych `workflows` w `.agents/hooks/core/triggers.json`. Listy te zawierają wyłącznie jawne nazwy `oma-mode`, `orchestrate`, `ultrawork`, `work` i `ralph`. Strażnik wzmocnienia tłumi ponowne wyzwolenia, jeśli ten sam workflow uruchomił się co najmniej 2 razy w ostatnich 60 sekundach.
4. Jeśli znaleziono dopasowanie, sprawdź, czy wejście pasuje do wzorców informacyjnych
5. Jeśli jest informacyjne (np. „what is orchestrate?”), odfiltruj je (workflow nie zostaje wyzwolony)
6. Jeśli pasuje jawna nazwa, wstrzyknij `[OMA WORKFLOW: {workflow-name}]` i poleć agentowi natychmiast rozpocząć ten workflow. Gdy pasuje kilka jawnych nazw, wygrywa najdłuższe słowo kluczowe, a następnie kolejność deklaracji
7. To samo jawne dopasowanie zapisuje plik stanu trybu trwałego. Wymienienie trybu w krótkim pytaniu nadal go uruchamia (`ultrawork로 해줄래?`). Pytanie o sam tryb (`What is ultrawork?`) go nie uruchamia
8. Agent odczytuje wstrzyknięty znacznik i ładuje odpowiadający plik workflowu z `.agents/workflows/`

### Konwencja sekcji językowych {#language-section-convention}

`.agents/hooks/core/triggers.json` używa struktury sekcji per język dla `keywords`, `patterns` i `informationalPatterns`:

| Sekcja | Zachowanie |
|---------|----------|
| `*` | Uniwersalna. Używaj dla treści angielskich (lingua franca) i tokenów naprawdę międzyjęzykowych (np. nazwa workflowu `"orchestrate"`). |
| `en` | Angielska. Funkcjonalnie równoważna z `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Sformułowania właściwe dla języka. |

Każda sekcja jest zawsze ładowana: użytkownicy piszą prompty w języku, w którym myślą, a ustawienie `language` w `.agents/oma-config.yaml` steruje wyłącznie językiem odpowiedzi. Słowo kluczowe zapisane w jednym języku może pasować tylko do promptu zawierającego to pismo, więc scalenie wszystkich sekcji nie może wyzwolić workflowu w niepowiązanych promptach.

Granice słów zależą wyłącznie od samego słowa kluczowego, nigdy od `language`: słowa kluczowe ASCII dopasowują się tylko jako całe słowa (więc „work” nie pasuje do „network”, a „ulw” nie pasuje do dłuższego identyfikatora), natomiast słowa kluczowe zawierające tekst spoza ASCII dopasowują się jako podciągi, ponieważ partykuły w językach CJK doklejają się bezpośrednio do słowa („랄프로”).


### Pole Pattern (surowy regex) {#pattern-field-raw-regex}

Detektor nadal potrafi skompilować pole `patterns` workflowu: surowe ciągi regex z flagami `iu`, dla intencji obejmującej wiele tokenów, której nie da się wyrazić listą słów kluczowych. Dostarczana tabela `workflows` nie deklaruje `patterns`. Każda jawna nazwa występuje też w `keywords`, ponieważ dopasowanie liczy się jako jawne tylko wtedy, gdy dopasowany tekst słowa kluczowego znajduje się na liście `explicit` tego workflowu.

```jsonc
{
  "workflows": {
    "orchestrate": {
      "persistent": true,
      "explicit": ["orchestrate", "オーケストレート", "orquestar"],
      "keywords": {
        "*": ["orchestrate"],
        "ja": ["オーケストレート"],
        "es": ["orquestar"]
      }
    }
  }
}
```

Reguły autorstwa:
- Ciągi są kompilowane bezpośrednio; backslashe należy escapować raz dla JSON-a i raz dla regexu (`\\b`, `\\s+`)
- Nie ma automatycznego owijania granicami słów; autor wzorca sam obsługuje `\b`
- Nieprawidłowy regex jest po cichu pomijany w runtime (w czasie edycji konfiguracji widać to przez niepowodzenia testów)

### Filtrowanie wzorców informacyjnych {#informational-pattern-filtering}

Sekcja `informationalPatterns` w `.agents/hooks/core/triggers.json` definiuje frazy wskazujące na pytania, a nie polecenia. Są sprawdzane w oknie 60 znaków wokół każdego potencjalnego dopasowania workflowu:

| Sekcja | Przykłady wzorców |
|---------|----------------------|
| `*` (uniwersalny angielski) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Jeśli wejście pasuje jednocześnie do jawnej nazwy trybu i wzorca informacyjnego, wzorzec informacyjny ma priorytet i workflow nie jest wyzwalany. To blokuje prompty takie jak:
- `"what is orchestrate?"`: `what is` w `*` blokuje słowo kluczowe `orchestrate`
- `"orchestrate 트리거 해주면 되나요?"`: `트리거` w `ko` blokuje słowo kluczowe `orchestrate`

### Workflowy, których hook słów kluczowych nie otwiera {#workflows-the-keyword-hook-does-not-open}

Każdy workflow inny niż `oma-mode`, `orchestrate`, `ultrawork`, `work` i `ralph` uruchamia się swoją komendą slash. Plik procedury pozostaje w `.agents/workflows/`. `excludedWorkflows` wymienia `stack-set`, `schedule` i `convert`, więc bank słów kluczowych nie może kierować do tych trzech, nawet jeśli zostanie później dodany. `/explain` pozostaje dostępny tylko przez slash, ponieważ „explain” jest codziennym słowem. Podpowiedzi słów kluczowych umiejętności w tym samym pliku są osobne i nadal wstrzykują kontekst umiejętności.

---

## Mechanika trybu trwałego {#persistent-mode-mechanics}

### Pliki stanu {#state-files}

Workflowy trwałe (oma-mode, orchestrate, ultrawork, work, ralph) tworzą pliki stanu w `.agents/state/`, gdy zostaną wywołane jawnie (zobacz [Workflowy trwałe](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── orchestrate-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
├── work-state-{sessionId}.json
└── ralph-state-{sessionId}.json
```

`{sessionId}` to ID sesji hosta, więc równoległe sesje nie współdzielą pliku. Plik zapisuje nazwę workflowu, ID sesji, czas aktywacji i licznik wzmocnień, a po `oma goal set` także kontrakt celu. Postęp faz jest przechowywany w plikach pamięci, takich jak `session-ultrawork.md`, a nie tutaj.

### Wzmocnienie {#reinforcement}

Gdy aktywny jest workflow trwały, hook `persistent-mode.ts` wstrzykuje `[OMA PERSISTENT MODE: {workflow-name}]` do każdej wiadomości użytkownika. Dzięki temu workflow kontynuuje działanie także między turami rozmowy.

### Kontrakt celu (opcjonalna bramka zatrzymania + budżet) {#goal-contract-optional-stop-gate-budget}

`oma goal set` dołącza mechaniczny kontrakt ukończenia do aktywnego workflowu trwałego:

- `--gate typecheck|test|lint`: hook Stop pozwala zakończyć sesję **wyłącznie wtedy, gdy przejdzie skrypt tego pakietu w package.json** (uruchamiany jako tablica argv, bez powłoki; polecenia dowolnego formatu są celowo odrzucane). Po błędzie blokuje z końcówką wyjścia; błędy i timeouty liczą się do limitu wzmocnienia, więc czerwona bramka nie może blokować wiecznie.
- `--budget-minutes <n>`: budżet czasu zegarowego od aktywacji. Po przekroczeniu dezaktywuje workflow i pozwala na uczciwe częściowe zatrzymanie, zapisane w śladzie zdarzeń sesji.

Bez kontraktu tryb trwały zachowuje się jak opisano wyżej — kontrakt jest opcjonalny. Zobacz `goal set` w [referencji poleceń CLI](../cli-interfaces/commands.md#goal-set).

### Dezaktywacja {#deactivation}

Aby dezaktywować workflow trwały, użytkownik mówi „workflow done” (albo jego odpowiednik w skonfigurowanym języku). To:
1. Usuwa plik stanu z `.agents/state/`
2. Zatrzymuje wstrzykiwanie kontekstu trybu trwałego
3. Przywraca zwykłe działanie

Workflow może także zakończyć się naturalnie, gdy wszystkie kroki zostaną ukończone i końcowa bramka przejdzie. Jeśli skonfigurowano bramkę przez `goal set`, przejście tej bramki dezaktywuje workflow automatycznie.

---

## Typowe sekwencje workflowów {#typical-workflow-sequences}

| Cel | Sekwencja |
|------|----------|
| Funkcja w jednej domenie | Opisz zadanie → odpowiednia umiejętność → implementacja → ukierunkowana weryfikacja |
| Cel przekazany od początku do końca | `/oma-mode` → wybór trasy → kontynuacja do spełnienia warunku zakończenia → raport |
| Złożony projekt wielodomenowy | `/work` → PM planuje → przegląd w autoryzowanym zakresie → uruchomienie agentów → przegląd QA → poprawki → raport |
| Wykonanie ustalonego planu | `/plan` → podział zadań → `/orchestrate` → rozstrzygnięcie zależności → uruchomienie niezależnych zadań → weryfikacja każdego zadania → raport |
| Dostarczenie o maksymalnej jakości | `/ultrawork` → PLAN (plan + 3 przeglądy) → IMPL → VERIFY (3 przeglądy) → REFINE (2 przeglądy + 3 działania refaktoryzacyjne) → SHIP (4 przeglądy) |
| Badanie błędu | `/debug` → reprodukcja → przyczyna źródłowa → minimalna poprawka → test regresji → skan podobnych wzorców |
| Pipeline od designu do implementacji | `/brainstorm` → dokument designu → `/plan` → podział zadań → `/orchestrate` → implementacja równoległa → `/review` → `/scm` |
| Konfiguracja nowej bazy kodu | `/deepinit` → AGENTS.md + ARCHITECTURE.md + `docs/` |

---

## Zobacz także {#see-also}

- [Wykonywanie równoległe](./parallel-execution.md): `oma agent spawn`, `oma agent parallel` i monitorowanie
- [Struktura projektu](./project-structure.md): gdzie znajdują się pliki stanu workflowów i pamięci
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): bramka zatrzymania i budżet dla workflowów trwałych
- [Przewodnik po projekcie wieloagentowym](../guide/multi-agent-project.md)
- [Rozwiązywanie problemów](../guide/troubleshooting.md)
- [Słownik](../getting-started/glossary.md)
