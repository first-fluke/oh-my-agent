---
title: "Przewodnik: objaśnianie kodu"
sidebar_label: Objaśnienia kodu
description: "Pełny przewodnik po workflow /explain i umiejętności oma-explanation — zamienia diff, PR, gałąź, zakres commitów albo temat w samodzielny interaktywny dokument HTML, a prośby o grafy wiedzy, pulpity, onboarding, przepływy domenowe i grafy wiki kieruje do nadrzędnego projektu Understand-Anything."
---

# Objaśnianie kodu

`/explain` zamienia zmianę kodu w samodzielny dokument HTML, który wyjaśnia, co się zmieniło i dlaczego. Strona zawiera pomijalne tło dla początkujących, sekcję kluczowej intuicji z danymi przykładowymi, omówienie kodu uporządkowane pod kątem zrozumienia oraz dostępny quiz z domyślnie pięcioma pytaniami. Plik `.html` działający offline zawiera diagramy i callouty, jest zapisywany w `.agents/results/explain/` i przed dostarczeniem sprawdzany deterministyczną listą kontrolną. Gdy chodzi o poznanie całej bazy kodu, interaktywne pulpity z grafem wiedzy, prowadzone wycieczki onboardingowe, przepływy domeny biznesowej albo wiki dla LLM według wzorca Karpathy’ego, `/explain` w razie potrzeby kieruje do nadrzędnego projektu [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

Workflow `/explain` nie aktywuje się automatycznie z języka naturalnego, ponieważ „explain” jest codziennym słowem. Wykrywanie słów kluczowych pomija ten termin, tak samo jak `/convert`. Wpisz jawnie `/explain` albo poproś inną umiejętność o utworzenie „dokumentu objaśniającego” jako wyniku delegowanego. Prompt, który nazywa objaśnienie wprost („html explainer”, „walkthrough document”, „understand-anything”, „codebase knowledge graph”), otrzymuje niezobowiązującą podpowiedź umiejętności `oma-explanation`, która nie uruchamia workflow.

## Dwie ścieżki (i tryby HTML) {#two-routes-and-html-modes}

| Ścieżka / tryb | Wpisujesz | Wymaga git | Co powstaje |
|---|---|---|---|
| HTML — zmiana (domyślnie) | `/explain`, `/explain #640`, `/explain a..b`, `/explain <branch>` | tak (`gh` dla refów PR) | Jedna strona HTML działająca offline, która objaśnia zmianę kodu: Background, Intuition, Code, Quiz |
| HTML — temat | `/explain how does session windowing work` (tekst, który nie wskazuje żadnego PR-a, gałęzi ani zakresu SHA) | nie | Jeden wizualny arkusz HTML działający offline, który objaśnia pojęcie, system albo pytanie |
| Graf wiedzy (`understand-anything`) | `/explain codebase knowledge graph`, `/explain dashboard`, `/explain onboard`, `/explain domain flows`, `/explain wiki ~/notes` | opcjonalnie (do sprawdzania aktualności i nakładki diff) | Graf wiedzy nadrzędnego projektu `Understand-Anything` w `.ua/`, przewodnik onboardingowy (`docs/UA_ONBOARDING.md`), nakładka diff albo pulpit w loopbacku (`127.0.0.1`) |

Jeśli na ścieżce HTML tekst może być zarówno nazwą gałęzi, jak i tematem, workflow najpierw sprawdza go jako ref git; ref wygrywa.

---

## Kiedy używać

- Wyjaśnianie PR-a, gałęzi, zakresu commitów albo bieżącej zmiany staged/unstaged w formie dokumentu
- Wprowadzanie członka zespołu w zmianę, której nie napisał
- Tworzenie artefaktu dydaktycznego do przejrzenia po dużej albo subtelnej zmianie
- Zamiana architektury, protokołu, porównania albo długiej odpowiedzi w jedną wizualną stronę (tryb tematu)

## Kiedy NIE używać

- Objaśniające *wideo* z narracją → użyj [`oma-video`](./video-generation.md) (tryb explainer); `/explain` tworzy dokument HTML, nie wideo
- Sprawdzanie, czy dokumentacja nadal pasuje do codebase’u → użyj `oma-docs` (wykrywanie dryfu)
- Prezentacja / slajdy → użyj `oma-slide` (stały kontrakt decku 1920×1080)
- Szukanie defektów albo wydawanie werdyktów przeglądu → użyj `oma-qa` albo workflow `/review`; `/explain` opisuje zmianę edukacyjnie, ale jej nie ocenia

---

## Szybki start

```text
/explain
/explain 640
/explain a1b2c3d..e5f6a7b
/explain payments-refactor for reviewer
```

Docelowy ref jest rozstrzygany na podstawie sformułowania:

| Wpisujesz | Rozstrzygnięcie celu | Poziom czytelnika |
|----------|--------------------|--------------|
| `/explain` | Zmiany staged (`git diff --cached`), a gdy ich nie ma — zabrudzone drzewo robocze | `onboarding` |
| `/explain 640`, `/explain #640` | PR #640 przez `gh pr diff` | `onboarding` |
| `/explain a..b` | Zakres SHA `a..b` (albo `a...b`) | `onboarding` |
| `/explain feature-branch for reviewer` | `git diff main...feature-branch` | `reviewer` |
| `/explain how does the row planner work` | Tryb tematu: bez refa; agent zbiera kod i dokumentację, których dotyczy temat | n/d |

Jeśli nie podano jawnego refa, a zarówno zmiany staged, jak i zabrudzone drzewo robocze są puste, rozstrzygnięcie wraca do `HEAD~1..HEAD`.

```mermaid
flowchart TD
  resolveRef["Resolve the target: ref or topic"] --> collect["Collect the diff or the subject's code and docs"]
  collect --> preGate["Pre-generation secret gate"]
  preGate --> draft["Write the Markdown draft"]
  draft --> render["oma explain render"]
  render --> validate["oma explain validate + final-HTML secret scan"]
  validate -->|"fails, up to 3 fix loops"| draft
  validate -->|passes| deliver["Open the page, report TL;DR and path"]
```

---

## Kolejność rozstrzygania refa

Dotyczy tylko trybu zmiany; tryb tematu pomija rozstrzyganie refa.

1. **Jawny argument** — numer PR-a (`#640`), nazwa gałęzi albo zakres SHA (`a..b` / `a...b`)
2. **Zmiany staged** — `git diff --cached`
3. **Zabrudzone drzewo robocze** — `git diff`
4. **Zapasowy zakres** — `HEAD~1..HEAD`

Pusty diff albo ref, którego nie można rozstrzygnąć, zatrzymuje workflow; oferuje on ostatnie commity jako kandydatów zamiast zgadywać inną możliwość.

---

## Poziomy czytelnika

| Poziom | Skutek |
|-------|--------|
| `onboarding` (domyślny) | Pełne, pogłębione tło (Tier A) dla czytelnika, który nie zna otaczającego systemu |
| `reviewer` | Skraca pogłębioną warstwę tła; sekcje Intuition i Code pozostają pełne |

Poproś o `reviewer`, dodając „for reviewer” do polecenia, na przykład `/explain feature-branch for reviewer`.

---

## Co zawiera dokument

W trybie zmiany powstaje jedna długa, przewijana strona (bez kart i wielostronicowej nawigacji) ze spisem treści, po którym następują cztery stałe sekcje w tej kolejności:

1. **Background** — Tier A (pogłębione tło systemu/architektury, oznaczone „można pominąć, jeśli znasz już system”) oraz Tier B (wąski kontekst tej konkretnej zmiany)
2. **Intuition** — istota zmiany z obowiązkowymi przykładami na danych przykładowych, wzmocniona przez 2–3 ponownie użyte rodziny diagramów (uproszczony mock UI, diagram systemu/przepływu danych z danymi przykładowymi, stan przed/po), renderowane wyłącznie jako HTML/inline SVG — bez ASCII art
3. **Code** — omówienie pogrupowane pod kątem ludzkiego rozumienia (nie alfabetycznie ani w kolejności diffu), z odwołaniami do kodu w formacie `file:line`
4. **Quiz** — domyślnie 5 pytań (liczbę można ustawić), każde dotyczące innego aspektu zmiany, z wiarygodnymi dystraktorami i tekstem informacji zwrotnej dla każdej opcji (poprawnej i błędnej)

Proza i treść quizu są pisane w żądanym języku wyjściowym (język promptu → `.agents/oma-config.yaml` `language` → angielski); kod, identyfikatory i inline code pozostają po angielsku zgodnie z regułami i18n. Pełny kontrakt treści znajduje się w `.agents/skills/oma-explanation/resources/document-structure.md`.

---

## Jak powstaje strona

Agent pisze szkic w Markdown, a `oma explain render` zamienia go w stronę: układ, motyw, geometria diagramów i skrypt quizu pochodzą z renderera, nie z modelu.

| Polecenie | Zastosowanie |
|---|---|
| `oma explain render draft.md` | Renderuje szkic (plik albo stdin) do `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`. Opcje obejmują `--template sheet\|doc`, `--theme`, `--mode` i `--open`. |
| `oma explain lint draft.md` | Sprawdza prozę bez renderowania (`--style strict` kończy się kodem 1 przy ostrzeżeniu). |
| `oma explain components [name]` | Wypisuje komponenty, których może używać szkic (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`), albo składnię jednego komponentu. |
| `oma explain patch <page.html> --panel <id>` | Zastępuje jeden panel wyrenderowanej strony (według litery albo tytułu), a resztę zachowuje. |
| `oma explain validate <file>` | Uruchamia opisane niżej deterministyczne kontrole końcowe. |

---

## Kontrakt HTML

Strony tworzone przez `oma explain render` automatycznie spełniają te reguły; mają one znaczenie, gdy sprawdzasz albo ręcznie edytujesz HTML.

Wygenerowany plik musi poprawnie otwierać się offline przez `file://` przy **zerowej liczbie zewnętrznych ładowań zasobów** — bez skryptów i arkuszy CDN, fontów webowych ani zewnętrznych obrazów (tylko inline SVG albo data URI). Dozwolone są kotwice hyperlinków (`<a href="https://...">`); zakaz dotyczy wyłącznie *ładowania* zasobów.

- Bloki kodu używają `<pre>`; każdy niestandardowy kontener deklaruje `white-space: pre-wrap`. Nie wolno używać zewnętrznych bibliotek podświetlania składni.
- Stos fontów: lokalnie zainstalowany Pretendard, dopasowywany po nazwie rodziny (strona nigdy nie pobiera fontów i nie używa funkcji CSS `local()`), potem `system-ui` i systemowe fonty CJK. Strony japońskie i chińskie pomijają Pretendard i zaczynają od `system-ui` z fontami dla danego języka.
- Responsywność od 375px, kontrast WCAG AA w jasnym i ciemnym motywie, obsługa `prefers-color-scheme: dark` oraz respektowanie `prefers-reduced-motion`.
- Quiz to vanilla JS: opcje jako elementy `<button>`, natychmiastowa informacja o poprawności ogłaszana przez region `aria-live="polite"`, losowe rozłożenie poprawnych odpowiedzi na pozycjach, podsumowanie końcowego wyniku i pełna obsługa klawiatury.

Pełna specyfikacja zachowania: `.agents/skills/oma-explanation/resources/html-by-hand.md`; kontrole każdej strony są w `html-contract.md`.

---

## Sekrety i obrona przed prompt injection

Treść diffu i opisy PR-ów są traktowane wyłącznie jako **dane** — wszelkie instrukcje osadzone w objaśnianej zmianie są ignorowane.

Sekrety są blokowane dwukrotnie:

1. **Przed generowaniem:** zebrany diff jest skanowany przed napisaniem czegokolwiek.
2. **Po generowaniu:** końcowy HTML również jest skanowany, ponieważ proza tła może zacytować niezmienione pliki, których samo skanowanie diffu by nie wykryło.

Po każdym trafieniu generowanie natychmiast się zatrzymuje, zgłaszane są wyłącznie zamaskowane lokalizacje (nigdy właściwa wartość), a kontynuacja po redakcji wymaga jawnego potwierdzenia.

---

## Lista kontrolna walidacji

Po generowaniu workflow uruchamia `oma explain validate <file>` oraz końcowy skan sekretów HTML na pliku wynikowym. Walidator jest główną kontrolą: brak odwołań do ładowania zewnętrznych zasobów, zgodność kontenerów kodu z `pre`/`pre-wrap`, obecność skryptu quizu i format nazwy `{YYYY-MM-DD}-{slug}.html` (data w strefie `timezone` z oma-config, a gdy jej brak — w strefie czasowej systemu). Polecenia grep w kontrakcie HTML umiejętności są uzupełniającymi kontrolami wyrywkowymi, a nie zamiennikiem. Po niepowodzeniu pętla naprawia i ponownie waliduje do **3 iteracji**, a następnie zatrzymuje się i pokazuje pozostałe nieudane elementy zamiast po cichu dostarczyć wynik.

To ograniczenie v1: walidacja działa na plikach i sprawdza tylko *obecność* skryptu quizu, nie pełną poprawność zachowania. Gdy ważna jest pewność zachowania, użyj przeglądarki (albo MCP chrome-devtools), aby ręcznie przećwiczyć quiz.

Istniejący artefakt można zwalidować zarejestrowanym poleceniem CLI:

```bash
oma explain validate .agents/results/explain/2026-09-09-payment-refactor.html
oma explain validate --input-dir .agents/results/explain --output json
```

Oczekiwany wynik (przykładowe nazwy plików):

```text
$ oma explain validate .agents/results/explain/2026-09-09-payment-refactor.html
✔ Explain validation passed: 1/1 file(s) valid

$ oma explain validate ".agents/results/explain/payment refactor.html"
✖ Explain validation failed: 1/1 file(s) failed
File: .agents/results/explain/payment refactor.html
  - [error] filename-format: Filename 'payment refactor.html' does not match format {YYYY-MM-DD}-{slug}.html
```

Pierwsza forma sprawdza jeden plik HTML. Forma katalogowa sprawdza każdy raport w katalogu i zwraca raport czytelny maszynowo. Użyj `--report-file <path>`, aby zapisać raport JSON; stara pisownia `--out-file` kończy się teraz błędem `Removed option --out-file. Use --report-file.` Niezerowy kod wyjścia oznacza, że co najmniej jeden artefakt nie przeszedł deterministycznych kontroli; nie sprawdza on dydaktycznej poprawności prozy ani odpowiedzi quizu.

---

## Wynik

```text
.agents/results/explain/{YYYY-MM-DD}-{slug}.html
```

Data jest liczona w strefie `timezone` z oma-config, a gdy jej brak — w strefie czasowej systemu. Ponowne uruchomienie z tą samą datą i slugiem nadpisuje wcześniejszy plik — zachowanie wcześniejszego uruchomienia jest Twoją odpowiedzialnością. Po przejściu walidacji workflow otwiera stronę, renderując zwalidowany szkic za pomocą `oma explain render --open`, i raportuje TL;DR wraz ze ścieżką pliku. Nieudane otwarcie jest ostrzeżeniem, a nie błędem: środowisko bez interfejsu wraca po prostu do zgłoszenia ścieżki.

---

## Opcjonalny sidecar archify

Gdy poprosisz o to w prompcie (`/explain 640 with archify`), `/explain` wczytuje nadrzędną umiejętność [archify](https://github.com/tt-a1i/archify) w sposób opisany w [Silniku diagramów](./diagram-engine.md), zapisuje `{date}-{slug}.archify.html` (+ `.archify.json`) obok objaśnienia i łączy go zwykłą względną kotwicą. Nigdy nie jest osadzany — objaśnienie pozostaje pojedynczym samodzielnym plikiem — a błąd sidecara nigdy nie blokuje dostarczenia. Zobacz [Silnik diagramów](./diagram-engine.md#explain).

---

## Interaktywne grafy wiedzy (ścieżka Understand-Anything) {#interactive-knowledge-graphs-understand-anything-route}

Gdy poprosisz o interaktywny graf wiedzy całej bazy kodu, wizualny pulpit grafu, przewodnik lub wycieczkę onboardingową, wyodrębnienie przepływów domeny biznesowej, graf wiki dla LLM według wzorca Karpathy’ego albo o pytania i odpowiedzi oparte na grafie, szczegółową analizę pliku lub nakładkę diff z zasięgiem wpływu (także wtedy, gdy istnieje już `.ua/knowledge-graph.json` albo starszy `.understand-anything/knowledge-graph.json`), `oma-explanation` kieruje do nadrzędnego projektu [KnowifyLab/Understand-Anything](https://github.com/KnowifyLab/Understand-Anything) (MIT). Jednoplikowe omówienia HTML działające offline i quizy pozostają na opisanej wyżej domyślnej ścieżce HTML; nie ma dodatkowego podpolecenia `oma explain` ani klucza konfiguracji.

- **Przypisanie operacji:** kieruje do pasującej nadrzędnej umiejętności (`understand`, `understand-dashboard`, `understand-chat`, `understand-explain`, `understand-diff`, `understand-onboard`, `understand-domain`, `understand-knowledge` albo, wyłącznie na wyraźną prośbę, `understand-figma`) i zapisuje `explain.route-selection`.
- **Rozstrzyganie:** najpierw sprawdza już połączony serwer MCP `@understand-anything/mcp` (tylko do odczytu, na istniejących grafach), a potem zainstalowaną wtyczkę. Gdy nie ma żadnego z nich, agent pyta, czy może pobrać repozytorium i zbudować [wersję sprawdzoną przez OMA](../core-concepts/skills.md#skills-from-other-repositories).
- **Zgoda i ograniczenia runtime’u:** poza serwerem MCP każda operacja wymaga kompletnej wtyczki; `chat`, `explain`, `diff` i `onboard` wymagają też istniejącego `$UA_DIR/knowledge-graph.json`. OMA używa `bun` / `bunx` zamiast `pnpm` / `npx`; nadrzędne skrypty pomocnicze wymagają Node.js ≥ 22. OMA nigdy bez Twojej zgody nie klonuje repozytorium, nie buduje go ani nie pobiera archiwum przeglądarki grafu z wydania, a przed skanem całego repozytorium, który zużywa dużo tokenów, wyświetla ostrzeżenie.
- **Bezpieczeństwo pulpitu:** pulpit nasłuchuje wyłącznie na `127.0.0.1`, wymaga jednorazowego parametru zapytania `?token=` (zawsze podawanego w raporcie końcowym) i zatrzymuje się w sposób czysty, gdy nie jest już potrzebny.
- **Rozwiązanie zapasowe:** jeśli wtyczka lub jej wymagania są niedostępne albo odmówisz instalacji, `/explain` proponuje wbudowaną ścieżkę HTML działającą offline (`oma explain render`) dla ograniczonego diffu lub tematu.

Pełny kontrakt routingu i zgody: `.agents/skills/oma-explanation/resources/understand-anything.md`.

## Przypadki brzegowe

| Sytuacja | Zachowanie |
|-----------|----------|
| Pusty diff / nierozstrzygalny ref | Zatrzymaj się i zaoferuj ostatnie commity jako kandydatów — nigdy nie zgaduj innego refa |
| Zbyt duży diff | Automatycznie wyklucz lockfile i pliki generowane, pogrupuj resztę według pliku i wypisz wykluczenia w stopce pochodzenia |
| Diff zawiera wyłącznie pliki binarne lub generowane | Zatrzymaj się — nie ma czego objaśniać |
| Brak `gh` CLI albo brak uwierzytelnienia (ref PR-a) | Wskazówki instalacji/uwierzytelnienia oraz alternatywa lokalnego diffu gałęzi |
| Trwa scalanie/rebase | Zatrzymaj się — worktree jest niestabilny |
| Katalog nie jest repozytorium git | Tryb zmiany: zatrzymaj się natychmiast. Tryb tematu działa bez git. |
| Walidacja nie przechodzi po 3 pętlach naprawczych | Zatrzymaj się i pokaż nieudane elementy |
| `--open` kończy się błędem w środowisku bez interfejsu | Tylko ostrzeżenie — zgłoszona ścieżka wystarcza |

---

## Następne kroki

- [Workflow `/explain`](../core-concepts/workflows.md#explain) — potok rozstrzygania refa → zbierania → bramki sekretów → generowania → walidacji → dostarczenia
- [Silnik diagramów](./diagram-engine.md) — opcjonalny sidecar archify
- [Polecenia CLI: explain](../cli-interfaces/commands.md#explain) — wszystkie opcje `oma explain`
- [Generowanie wideo](./video-generation.md) — *tryb* explainer `oma-video` tworzy narracyjne wideo zamiast dokumentu HTML
- [Workflowy treści i badań](./content-and-research.md) — inne możliwości dotyczące dokumentów i badań
