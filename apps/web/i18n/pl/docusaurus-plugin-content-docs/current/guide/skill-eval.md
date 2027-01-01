---
title: "Ewaluacja użyteczności umiejętności"
sidebar_label: Ewaluacja umiejętności
description: Jak pisać fixture’y zadań ewaluacyjnych dla oma skill eval, konwencję katalogu .agents/eval/, typy checkerów, tryby wykonania mock/live oraz rozwiązania typowych błędów.
---

# Ewaluacja użyteczności umiejętności

`oma skill eval` porównuje wyniki zadań z jedną umiejętnością i bez niej. `oma skill audit` sprawdza, czy dwa opisy umiejętności są redundantne.

Projekt opiera się na wyniku badań SkillLens (arXiv:2605.23899): użyteczność umiejętności jest niezależna od odrębności opisu. Odrębna umiejętność może być bezużyteczna, a nakładająca się umiejętność może nadal pomagać.

---

## Jak to działa

Dla każdego fixture’a zadania polecenie uruchamia dwa warianty:

1. **Wariant bazowy** — prompt zadania jest wysyłany do agenta bez udostępnionej umiejętności.
2. **Wariant badany** — `SKILL.md` jest dodawany na początku promptu, a następnie wysyłane jest to samo zadanie. Pliki umiejętności leżą w folderze, który podaje prompt.

Oba warianty mogą otwierać pliki we własnym folderze. [`--against`](#compare-two-texts) dodaje trzeci wariant z innym tekstem umiejętności.

Każdy wariant jest oceniany przez checker zadania (0 = porażka, 1 = sukces). Główna metryka to:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Umiejętność przechodzi, gdy `utilityLift ≥ 5%`, każdy wariant uruchomiono co najmniej dwa razy (`--trials`), a 95% przedział przyrostu leży powyżej zera. Jeśli brakuje któregoś z tych warunków, pojawia się ostrzeżenie; brak przyrostu oznacza porażkę. Do wydania werdyktu wymaganych jest co najmniej 5 zadań z możliwym wynikiem.

---

## Szybki start {#a-minimal-working-fixture-set}

Do wydania werdyktu wymaganych jest pięć fixture’ów (`MIN_TASKS = 5`). Oto minimalny zestaw dla wymyślonej umiejętności `oma-scholar`. Cztery z nich używają domyślnego sędziego; `structured-output` używa deterministycznego checkera `assert`.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Następnie uruchom:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

Uruchomienie live wyświetla podgląd przed dispatchem. Przy tych pięciu fixture’ach pokazuje dwa warianty na zadanie oraz dwa wywołania sędziego na każde zadanie z sędzią (dostawca zależy od konfiguracji):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Jedno uruchomienie na zadanie daje co najwyżej `[WARN]`. Dodaj `--trials 3`, aby werdykt mógł być pozytywny.

Następnie odczytaj wynik zgodnie z opisem w sekcji [Odczytywanie raportu](#reading-the-report).

---

## Konwencja `.agents/eval/<skill>/`

Umieść fixture’y zadań w `.agents/eval/<skill>/`. Ta ścieżka znajduje się wewnątrz `.agents/`, ale poza samym katalogiem umiejętności, więc przetrwa `oma update` bez nadpisania ewaluacji napisanych przez użytkownika.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

Pliki zaczynające się od `_` są pomijane podczas ładowania fixture’ów zadań. Podkatalog `_rollouts/` przechowuje zapisane wyniki wariantów z wcześniejszych uruchomień `--live --record`.

---

## Schemat fixture’a zadania

Każdy fixture jest plikiem YAML z następującymi polami:

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Pole | Wymagane | Opis |
|:------|:---------|:-----------|
| `id` | Tak | Unikatowy identyfikator zadania (używany w nazwach plików rolloutów i raportach) |
| `skill` | Tak | Oceniana umiejętność (pasuje do nazwy katalogu nadrzędnego) |
| `domain` | Tak | Etykieta domeny używana do grupowania i wyboru zadań sąsiednich dla negative transfer |
| `prompt` | Tak | Prompt zadania wysyłany do obu wariantów |
| `project` | Nie | Folder z małym projektem, który zmieniają oba warianty (zobacz [command](#command)) |
| `replace_in_skill` | Nie | Słowa z umiejętności, każde ze zmyślonym słowem, które zastępuje je na czas uruchomienia. Dla nazw, które modele znają na pamięć z publicznego repozytorium: zmyśloną nazwę może podać tylko agent, który przeczytał umiejętność. |
| `checker` | Nie | Sposób oceniania wyniku wariantu. Gdy pominięty, domyślnie `{ type: judge }`. |
| `weight` | Tak | Względna waga ważonego średniego wyniku (użyj `1`, chyba że zadania mają różne znaczenie) |

### Typy checkerów

#### judge (domyślny) {#judge-default}

LLM w roli [sędziego](../getting-started/glossary.md#judge) ocenia wynik wariantu według rubryki i zwraca PASS albo FAIL. To wartość domyślna, gdy `checker` jest pominięty albo gdy brakuje `checker.type`.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

Pole `rubric` jest opcjonalne; gdy je pominięto, używana jest domyślna rubryka: „Czy odpowiedź poprawnie i kompletnie spełnia prompt zadania?”.

Dla zwięzłości rubrykę można też zapisać na poziomie głównym:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Ważne:** W trybie `--mock` zadania typu judge wymagają wcześniej zapisanego werdyktu w `_rollouts/`. Jeśli dla zadania nie istnieje zapisany werdykt, zadanie zostaje wyłączone z raportu z ostrzeżeniem. Najpierw uruchom `--live --record`, aby wypełnić rollouty.

To samo dotyczy każdego typu checkera, gdy brakuje całego wariantu: zadanie jest wyłączane, a nie oceniane jako 0. Brak danych nie jest nieudaną odpowiedzią — ocenienie go ustawiłoby oba warianty na 0, a zerowy przyrost odczytano by jako `decision: "fail"`. Wyłączenia, które obniżą liczbę ocenionych zadań poniżej `MIN_TASKS`, ujawniają się jako `coverage: "insufficient"`.

#### assert (opcjonalny)

Deterministyczne sprawdzenie podciągu. Używaj do weryfikacji kontraktu, formatu albo wywołania narzędzia, gdy oczekiwany wynik jest dokładny.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Checker przechodzi, gdy każdy string z `expect_contains` występuje w wyniku wariantu.

#### regex (opcjonalny)

Deterministyczne dopasowanie regexu. Używaj, gdy potrzebny jest wzorzec, a nie dokładny string.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Wzorce dłuższe niż 200 znaków otrzymują 0 (ograniczenie zapobiegające ReDoS). Przed dopasowaniem wynik jest obcinany do 10 000 znaków.

#### command (zadania z projektem) {#command}

Ocenia pracę zamiast odpowiedzi. Agent zmienia kopię małego projektu, a potem polecenie sprawdza wynik. Kod wyjścia 0 oznacza zaliczenie.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

Agent może w swojej kopii edytować pliki i uruchamiać polecenia. Claude uruchamia polecenia w swojej [piaskownicy](https://code.claude.com/docs/en/sandboxing) (macOS, Linux i WSL2), a Codex w `workspace-write`. Inne CLI nie mogą uruchamiać tych zadań. Sprawdzenie działa potem na Twoim komputerze bez piaskownicy, więc wykonuje kod napisany przez agenta. Odpowiedź agenta znajduje w `hidden/answer.md`.

Checker `judge` też działa z projektem. Sędzia widzi wtedy również zmiany.

---

## Tryby wykonania

### --mock (domyślny)

Odtwarza zapisane rollouty z `_rollouts/`. Jest w pełni deterministyczny i działa offline — żaden LLM nie jest wywoływany.

- Dla checkerów `assert`/`regex`: wyniki są obliczane na podstawie zapisanych stringów wyników.
- Dla checkerów `judge`: odtwarzane jest pole `score` zapisane przez `--live --record`.

Jeśli zadanie judge nie ma zapisanego wyniku w `_rollouts/`, zostaje wyłączone z raportu (z ostrzeżeniem w konsoli). Dzięki temu tryb mock pozostaje całkowicie offline.

Przed użyciem sprawdzana jest też nieaktualność nagrań. Zmienione pliki umiejętności, prompty, kontrakty zadań/checkerów, efektywne rubryki sędziów i rewizje protokołu ewaluatora unieważniają dotknięte nimi wpisy. Wpisy bez pochodzenia są również odrzucane, a ostrzeżenie podaje nazwę pliku i liczbę. Gdy pozostanie mniej niż `MIN_TASKS` zadań z wynikiem, uruchomienie zgłasza `coverage: "insufficient"` zamiast werdyktu.

Bezpieczne dla CI.

```bash
oma skill eval --skill oma-scholar
```

### --live

Wysyła każdy wariant w trybie tylko do odczytu do CLI roli agenta `eval` (zobacz [Wybór modelu ewaluacji](#choose-the-evaluation-model)). W [projekcie](#command) wariant może też zmieniać pliki. Każdy wariant zadania działa we własnym tymczasowym workspace’ie, więc pliki utworzone przez jeden wariant nie wpływają na drugi. Błędy procesu, opakowania błędów API i błędy sędziego wyłączają tę próbę zadania z oceny i zapisu, dla wszystkich wariantów; wynik częściowy to dane diagnostyczne.

Przed dispatch’em polecenie wyświetla podgląd kosztu z liczbą zadań, dispatchów wariantów, dispatchów sędziów oraz rozstrzygniętym dostawcą i modelem. Potwierdź przez `y` albo pomiń pytanie, używając `--yes`.

Pozostałe opcje są przydatne w CI i przy analizie pokrycia:

| Opcja | Skutek |
| --- | --- |
| `--against <path>` | Uruchamia też inny tekst umiejętności i porównuje go z zainstalowanym (zobacz [Porównanie dwóch tekstów](#compare-two-texts)). |
| `--task-dir <path>` | Oceniaj fixture’y z katalogu innego niż `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Ogranicz liczbę fixture’ów w ograniczonym uruchomieniu live. |
| `--trials <n>` | Powtórz każdy wariant `n` razy (1-10). Wariant uruchamiany jako pierwszy zmienia się naprzemiennie między próbami, wyniki poszczególnych zadań są uśredniane, a raport zyskuje wariancję wewnątrz zadania. Zadania sąsiednie z `--neg-transfer` są uruchamiane raz. `pass` wymaga co najmniej 2. |
| `--neg-transfer` | Zmierz umiejętność kandydata na zadaniach z tej samej domeny należących do innych umiejętności; domyślnie wyłączone. |
| `--routing` | Zmierz aktywację: dla każdego zadania zapytaj, która zainstalowana umiejętność zostałaby załadowana na podstawie `description` każdej umiejętności. Tryb live wykonuje pomiar (jeden dodatkowy dispatch na zadanie); tryb mock odtwarza nagranie kierowania wykonane dla tego samego katalogu. |
| `--require-coverage` | Zakończ kodem niezerowym, gdy pozostanie mniej niż pięć ocenionych sparowanych zadań albo żądana kontrola negative transfer jest niekompletna. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Wybór modelu ewaluacji {#choose-the-evaluation-model}

Warianty zadań, sędziowie i sondy kierowania rozstrzygają rolę agenta `eval`. Przypnij ją w `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Bez `agents.eval` rola `eval` podąża za aktywnym `model_preset` albo za `agents.default.cli` przy `model_preset: auto`. Tylko chroniony profil Claude zapewnia `isolation: enforced` (zobacz [Izolacja umiejętności](#skill-isolation-keeping-the-baseline-honest)).

#### Porównanie dwóch tekstów {#compare-two-texts}

`--against <path>` uruchamia każde zadanie po raz trzeci z innym tekstem umiejętności: z plikiem zamiast `SKILL.md` albo z folderem, który ma własne `SKILL.md` i pliki. Wymaga `--live` i `--skill`. Raport pokazuje wtedy, co osiągnął i ile kosztował każdy tekst:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Zadania z kilku domen dostają po jednej kolumnie na domenę. Raport nie wybiera tekstu: przedział zawierający zero oznacza, że te zadania nie pokazują różnicy. `No room left` oznacza, że z umiejętnością przechodzą wszystkie zadania. Lepszy tekst nie może się tam wyróżnić, więc dodaj trudniejsze zadania.

#### Pomiar workflowu {#measure-a-workflow}

`--skill` przyjmuje też nazwę workflowu, na przykład `review`. Jego zadania leżą w `.agents/eval/<workflow>/`. Wariant badany dostaje tekst workflowu oraz kopię wszystkich zainstalowanych umiejętności, workflowów i ról. Wariant bazowy to jeden agent bez nich.

W [projekcie](#command) workflow może też uruchamiać role z `.agents/agents/`, wszystkie na modelu, który mierzysz. Potrzebny jest do tego model Claude oraz `oma` w zmiennej `PATH`.

`--against` przyjmuje tu plik, a nie folder. `--routing` nie ma zastosowania, bo workflow uruchamia się po nazwie.

#### Pomiar negative transfer

Z `--neg-transfer` każde wybrane zadanie sąsiednie jest uruchamiane dwukrotnie: najpierw świeży wariant bazowy bez kandydata, potem wariant badany ze wstrzykniętym dokładnym ciałem kandydata. Sąsiadami są zadania innych umiejętności z tej samej `domain`, oprócz tych, które potrzebują `project` lub `replace_in_skill`. Gdy żadna inna umiejętność nie dzieli domeny, używana jest zamiast tego ograniczona próbka międzydomenowa (do sześciu zadań, rozłożonych między pozostałe umiejętności), a `negativeTransferCoverage.scope` zgłasza `cross-domain`; zakłócenia powodowane przez wstrzyknięte ciało nie ograniczają się do jego własnej domeny, a domena występująca tylko u jednej umiejętności nie może uniemożliwiać tej kontroli. Oba warianty używają tego samego ewaluatora i oddzielnych workspace’ów. Delta to wynik wariantu badanego minus wynik bazowy; wartość ujemna oznacza, że kandydat zaszkodził temu zadaniu sąsiedniemu. Podgląd live obejmuje te dodatkowe dispatche wariantów i sędziów. `--max-tasks` ogranicza także próbkę sąsiadów, z ostrzeżeniem, gdy zadania są pomijane.

Użyj `--live --neg-transfer --record`, aby zapisać porównania specyficzne dla kandydata w `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. Odtwarzanie mock wymaga zgodnej tożsamości kandydata, skrótu ciała, pełnego skrótu zadania/checkera oraz wspólnego ID porównania dla obu wariantów. Zwykłe nagrania ewaluacji sąsiada nie mogą zastąpić tego pomiaru.

Każdy wpis `negativeTransfer` zawiera `trials` (sparowane porównania stojące za `delta`). `oma skill eval --neg-transfer` raportuje pojedyncze porównanie. Raport zawiera `negativeTransferCoverage` z polami `status`, `expected` i `scored`. Status to `not-requested`, gdy brak flagi, `measured`, gdy każdy wybrany sąsiad ma prawidłowy sparowany wynik, a próbka nie jest pusta, oraz `insufficient` przy zerowej liczbie sąsiadów lub braku któregokolwiek porównania. Pusta tablica `negativeTransfer` nie dowodzi więc braku regresji. JSON `ok` ma wartość false, gdy żądane pokrycie negative transfer jest niewystarczające.

#### Izolacja umiejętności (uczciwa baza) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` ma znaczenie tylko wtedy, gdy **wariant bazowy działa bez docelowej umiejętności**. Problem polega na tym, że wysłany
agent automatycznie ładuje każdą umiejętność zainstalowaną w swoim runtime’ie, więc naiwny wariant bazowy nadal pobrałby umiejętność, która miała być mierzona
*bez* niej — zanieczyszczając porównanie (baseline ≈ treatment, lift ≈ 0).

Aby temu zapobiec, `--live` uruchamia **oba warianty w oddzielnych tymczasowych workspace’ach**. Chroniony profil Claude wyłącza automatyczne wykrywanie umiejętności i instrukcji, a jego narzędzia plikowe nie otwierają niczego poza folderem uruchomienia. Wariant badany otrzymuje docelową umiejętność **wyłącznie** przez wstrzyknięte `SKILL.md` i skopiowane obok pliki. Profile eksploracyjne używają przefiltrowanego katalogu umiejętności bez docelowej, ale samo to nie dowodzi izolacji.

Czysty katalog roboczy ukrywa lokalne dla projektu wykrywanie umiejętności, ale izolacja w runtime zależy też od profilu dostawcy. Raport podaje zweryfikowany poziom w polu `isolation`:

| Stan | Znaczenie |
|---|---|
| `enforced` | Chroniony Claude z prawidłowym ID umiejętności docelowej i bez kopii w HOME. |
| `best-effort` | Runtime bez chronionego profilu tekstowego, nieprawidłowe ID umiejętności docelowej albo kopia Claude w HOME; izolacja nie jest zweryfikowana. |
| `unavailable` | **hermes**, który odczytuje swoje umiejętności z HOME (`~/.hermes/skills/oma`); czysty cwd nie może ich ukryć. Wypisywane jest ostrzeżenie, a wynik ma niską pewność. |
| n/a | Tryb mock — brak dispatchu live. |

Inne profile runtime pozostają dostępne do ewaluacji eksploracyjnej. Dostawca ewaluacji podąża za rolą agenta `eval`. Codex działa jako `codex exec` w swoim sandboxie tylko do odczytu, z Twoim logowaniem, modelem i dostawcą. Nadal wczytuje instrukcje i umiejętności z HOME, więc jego status to `best-effort`.

Sędziowie działają w świeżych katalogach tymczasowych z wyłączonym AgentMemory. Używają tego samego transportu co warianty ewaluacji. Konfiguracja dostawcy sędziego jest stała na czas uruchomienia.

### --live --record

Uruchamia warianty live i zapisuje przechwycone wyniki (w tym werdykty sędziów dla zadań typu judge-checker) w `_rollouts/<hash>.json`. Nazwa pliku jest deterministycznym skrótem SHA-256 zbioru ID zadań — nie zależy od daty ani losowania.

Użyj tego, aby zasilić uruchomienia `--mock` na własnym komputerze i zachować offline przy kolejnych powtórzeniach.

Każdy wpis zawiera pochodzenie, dzięki czemu późniejsze odtworzenie może sprawdzić, czy nadal obowiązuje:

| Pole | Zapisywane dla | Porównywane z |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | SKILL.md i pliki obok niego |
| `promptHash` | oba warianty | bieżący `prompt` fixture’a |
| `taskHash` | oba warianty | pełne zadanie, efektywny checker/domyślna rubryka sędziego oraz `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | oba warianty | CLI i model roli `eval`; różnica jest zgłaszana, ale wpis pozostaje ważny |
| `trial` | oba warianty (`--trials` > 1) | łączy w parę wariant bazowy i badany jednego powtórzenia; nieobecne przy pojedynczej próbie |
| `judgeResponse` | zadania typu judge | rozpakowany tekst werdyktu sędziego (ograniczony), zachowany, aby zapisany `score` można było zweryfikować |

Wyniki wariantów są zapisywane jako tekst odpowiedzi. Gdy CLI dostawcy zwraca opakowanie wyniku JSON, pole `result` jest zapisywane i oceniane; dane pomocnicze opakowania nigdy nie są dopasowywane przez checkery `assert`/`regex` ani odczytywane przez parser sędziego.

Wariant bazowy ukrywa umiejętność, więc sama edycja SKILL.md nie unieważnia jego nagrania. Zmiany kontraktu zadania lub ewaluatora unieważniają oba warianty. Nagrywanie live uruchamia oba warianty ponownie.

Nagrania sprzed pełnego pochodzenia zadania/ewaluatora trzeba wygenerować ponownie przez `--live --record` (oraz `--neg-transfer` dla porównań sąsiadów); dodanie nowych skrótów do starych wyników nie pozwala ich zweryfikować. Utrzymuj `SKILL_EVAL_PROTOCOL_REVISION`, podbijając go, gdy zmienia się zachowanie scorera, prompty sędziego/parsowanie werdyktów lub inne niejawne zachowanie ewaluatora.

:::caution `_rollouts/` jest tylko lokalne — nie commituj go
Nagranie odtwarza się tylko dla dokładnie tych plików umiejętności, z których powstało. Po edycji
umiejętności jej nagrania wariantu badanego są odrzucane przy następnym uruchomieniu `--mock`, więc
zapisane nagranie stanie się nieaktualne po kolejnej zmianie SKILL.md i zacznie ostrzegać
wszystkich, którzy je pobiorą. Katalog jest ignorowany przez Git; nagrywaj lokalnie.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

Po udanym uruchomieniu live raport zawiera liczbę wyników bazowych i badanych, `utilityLift`, `coverage: "ok"`, stan izolacji oraz decyzję pass/warn/fail. Późniejsze uruchomienie mock używa ponownie tylko nagrań, których prompty zadań i pliki umiejętności wariantu badanego nadal pasują.

---

### Współbieżność i limity czasu dispatchu

Warianty live, warianty sąsiadów, wywołania sędziów i sondy kierowania korzystają z jednej wspólnej puli podprocesów, której rozmiar określa `OMA_SKILL_EVAL_CONCURRENCY` (domyślnie 4, maksymalnie 16). Dwa warianty jednej próby startują jeden po drugim w oddzielnych katalogach, przy czym wariant uruchamiany jako pierwszy zmienia się naprzemiennie między próbami, a wyniki zachowują kolejność zadań, więc nagrania i wyniki są takie same jak przy uruchomieniu szeregowym. Ustaw zmienną na 1, aby wymusić wykonanie szeregowe.

Każde uruchomienie wariantu live i każde wywołanie sędziego jest przerywane po `OMA_SKILL_EVAL_TIMEOUT_MS` (domyślnie 180000). Dispatch, który przekroczył limit czasu, jest ponawiany raz, zanim próba zostanie wyłączona z raportu, ponieważ jedna wolna odpowiedź jest awarią transportu, a nie odpowiedzią; drugie przekroczenie limitu wyłącza próbę. Zwiększ limit dla fixture’ów, które zasadnie wymagają długich odpowiedzi. Uruchomienie w projekcie dostaje 900000, a z workflowem 3600000, i nie jest ponawiane, bo pierwsza próba już zmieniła projekt.

## Kierowanie: czy umiejętność zostaje wybrana?

Przyrost użyteczności mierzy, co robi ciało umiejętności po jej załadowaniu. Dostawcy decydują, czy załadować umiejętność, na podstawie jej frontmatter `description`, więc lepsze ciało, które nigdy nie zostaje wybrane, nie jest poprawą. `--routing` wysyła prompt każdego zadania wraz z nazwą i opisem każdej zainstalowanej umiejętności do tego samego chronionego modelu i prosi o wskazanie jednej umiejętności, którą by załadował (albo `NONE`). Wybranie umiejętności docelowej to aktywacja; wybranie innej to błędne skierowanie; `NONE` to chybienie.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

Raport JSON zawiera `routing` z polami `status`, liczniki, `activationRate`, `misroutedTo` i `catalogSize`; każdy wpis w `findings` zawiera `routing: target | other | none | unparsed`. Z `--record` wybory są zapisywane w `_rollouts/<hash>.routing.json` razem ze skrótem katalogu. Późniejsze `--mock --routing` odtwarza je tylko wtedy, gdy każdy opis i każde zadanie pozostały niezmienione; w przeciwnym razie `status` ma wartość `stale` i nic nie jest liczone.

Mierzy to opis względem katalogu przez chroniony transport. Nie sprawdza własnego mechanizmu wykrywania dostawcy, który chroniony profil celowo wyłącza, i nie mierzy, czy procedura załadowanej umiejętności jest przestrzegana; to pozostaje pomiarem użyteczności.

---

## Odczytywanie raportu {#reading-the-report}

**Wynik tekstowy:**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**Wynik JSON** (przez `--json`):

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` podaje dla każdego tekstu liczbę zaliczeń i uruchomień (także według domen), rozmiar w tokenach (po cztery bajty) oraz średni koszt i czas uruchomienia. Z `--against` pole `draft` zawiera ważoną różnicę względem zainstalowanego tekstu i jej 95-procentowy przedział.

`models` podaje CLI i model ocenianych wariantów: model zgłoszony przez dostawcę, a w razie jego braku skonfigurowany.

`usage` sumuje to, co dostawca zgłosił dla ocenianych wariantów oraz osobno dla ich wywołań sędziów: liczbę dispatchów, tokeny wejściowe i wyjściowe (w tym odczyty i zapisy cache) oraz koszt w USD. `status` ma wartość `actual`, gdy każdy dispatch zgłosił zużycie, `partial`, gdy część go nie zgłosiła, oraz `unknown`, gdy nie zgłosił żaden (transport wyłącznie tekstowy, taki jak Codex, nic nie zgłasza). Zapisane rollouty zawierają `usage` i `judgeUsage` w każdym wpisie, więc odtworzenie mock raportuje koszt ponownie używanego nagrania, a nie zero.

`repeatability` oddziela zmienność na poziomie zadań od zmienności między powtórzeniami. `liftCi95` to sparowany 95% przedział ufności oparty na rozkładzie t dla przyrostów poszczególnych zadań, ważony tak samo jak sam przyrost (null, gdy ocenione są mniej niż dwa zadania). Przy `--trials` równym dwa lub więcej `withinTaskStdDev` to średnie, liczone po zadaniach, odchylenie standardowe przyrostu między próbami, a `status` ma wartość `stable` tylko wtedy, gdy przedział wyklucza zero po stronie, na której leży przyrost; w przeciwnym razie ma wartość `unstable`. Uruchomienie z jedną próbą raportuje `single-trial`: może pokazać przyrost, ale nie może pokazać, że przyrost się powtarza. Tylko przyrost o statusie `stable` może dać `pass`; każdy inny co najwyżej `warn`.

`ok` ma wartość `true` tylko wtedy, gdy `coverage === "ok"`, `decision === "pass"` i każda żądana kontrola negative transfer ma wystarczające pokrycie. Pole `isolation` informuje, czy
wariant bazowy rzeczywiście działał bez docelowej umiejętności (zobacz [Izolacja umiejętności](#skill-isolation-keeping-the-baseline-honest));
`isolation` ma wartość `"n/a"` w trybie `--mock`.

---

## Integracja z CI

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Kody wyjścia:
- `0` — przejście albo ostrzeżenie
- `1` — porażka albo niewystarczające pokrycie zadań/negative transfer z `--require-coverage`

---

## Wybór trybu live albo mock

Używaj `--live` z checkerami judge, aby mierzyć rzeczywistą użyteczność na otwartych zadaniach. Używaj `--mock`, aby offline odtwarzać wcześniej zapisane werdykty sędziów albo wykonywać deterministyczne kontrole kontraktu `assert`/`regex`.

Deterministyczność mock zachowuje się przez zapisanie binarnego werdyktu sędziego (PASS/FAIL) we wpisie rolloutu podczas `--live --record`, a następnie odtworzenie zapisanego wyniku w kolejnych uruchomieniach `--mock` — bez ponownego wywoływania LLM.

**Eksport danych:** podczas `--live` sędzia przekazuje wynik wariantu kandydata skonfigurowanemu dostawcy do oceny. Na początku każdego uruchomienia live wypisywane jest jednorazowe ostrzeżenie.

Jeśli uruchomienie mock zgłosi niewystarczające pokrycie, sprawdź ostrzeżenie pod kątem odrzuconych albo brakujących wpisów `_rollouts`, a następnie po poprawieniu fixture’a lub umiejętności wykonaj nagranie live.

---

## Dostarczanie zadań ewaluacyjnych z umiejętnością

Umiejętności mogą zawierać zestaw zadań ewaluacyjnych przez umieszczenie fixture’ów w `.agents/eval/<skill>/`. Są to pliki napisane przez użytkownika poza katalogiem umiejętności, więc przetrwają `oma update`. Przy tworzeniu nowej umiejętności za pomocą `oma-skill-creation` dodaj pasujący zestaw fixture’ów `eval/`, aby przyszli autorzy mogli sprawdzać wpływ umiejętności. Workflow authoringu umiejętności opisano w `.agents/skills/oma-skill-creation/SKILL.md`.

---

## Rozwiązywanie problemów {#troubleshooting}

Te komunikaty pochodzą z `oma skill eval`.

| Komunikat albo objaw | Przyczyna | Poprawka |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | W fixture’ze brakuje `id`, `skill`, `domain`, `prompt` albo liczbowego `weight`. Albo `checker.type` nie jest `judge`, `assert`, `regex` ani `command`, albo brakuje `expect_contains` lub `pattern`. | Dodaj lub popraw pole, na przykład `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | Umiejętność nie zawiera już tych słów. | Popraw `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | Rola `eval` prowadzi do CLI, które nie zatrzymuje agenta w jego folderze. | Ustaw `agents.eval` na model Claude lub Codex. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Nie powiódł się proces, wywołanie API, sędzia albo sprawdzenie. | Przeczytaj powód. Pozostałe próby zadania nadal się liczą. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | Od czasu nagrania zmieniło się ciało umiejętności, prompt, checker albo protokół ewaluatora. | Ponownie uruchom `--live --record`. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Po pominięciach i wykluczeniach ocenionych zostało mniej niż pięć zadań. | Napraw ostrzeżenia wypisane nad tym komunikatem, a następnie nagraj ponownie. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | Rola `eval` rozstrzyga się na dostawcę bez chronionego profilu. | Ustaw `agents.eval` na model Claude (zobacz [Wybór modelu ewaluacji](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Wywołanie wariantu albo sędziego przekroczyło `OMA_SKILL_EVAL_TIMEOUT_MS`. | Zwiększ `OMA_SKILL_EVAL_TIMEOUT_MS` dla fixture’ów wymagających długich odpowiedzi. |
| `[oma skill eval] recorded with <model>; the eval role now runs <model>.` | `agents.eval` albo preset zmienił się po nagraniu. | Uruchom ponownie `--live --record`, zanim porównasz wyniki. |
| `Choose either --live or --mock` | Przekazano obie flagi. | Przekaż tylko jedną z nich. |
