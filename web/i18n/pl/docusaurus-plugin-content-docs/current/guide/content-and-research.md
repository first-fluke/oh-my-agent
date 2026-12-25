---
title: "Przewodnik: workflowy treści i badań"
sidebar_label: Przegląd
description: Wybierz właściwą ścieżkę oh-my-agent wraz z jej wymaganiami wstępnymi do ekstrakcji PDF, HWP i plików Office, głosu, badań naukowych i internetowych, slajdów, obrazów, wideo, objaśnień kodu, diagramów, badań rynku, recapów, tłumaczeń i pisania akademickiego.
---

# Workflowy treści i badań

Wybierz według artefaktu, którego potrzebujesz, a następnie użyj najmniejszego polecenia albo punktu wejścia umiejętności, który tworzy wynik możliwy do przejrzenia. Gdy możliwość ma własną stronę, użyj podlinkowanego przewodnika.

| Potrzeba | Punkt wejścia | Wymagania wstępne | Pierwszy wynik | Przewodnik |
|---|---|---|---|---|
| Wyodrębnij PDF | umiejętność `oma-pdf` albo pokazane niżej polecenia `uvx opendataloader-pdf` | `uv` (dla `uvx`), Java 11+; Bun dla skanów po koreańsku i angielsku | Markdown, tekst, JSON albo krótki raport ekstrakcji | [niżej](#extract-pdf-content) |
| Wyodrębnij pliki HWP, Word, Excel lub PowerPoint | umiejętność `oma-hwp` i `bunx kordoc@latest` | Bun | Markdown albo ustrukturyzowany JSON/chunki | [niżej](#extract-hwp-family-documents) |
| Mów albo transkrybuj dźwięk | `/oma-voice`, `oma voice` | Aplikacja Voicebox na `127.0.0.1:17493` lub VoiceStudio na `127.0.0.1:3900` | Dźwięk z manifestem albo `transcript.md` z manifestem | [niżej](#generate-speech-or-transcribe-audio) |
| Znajdź i zweryfikuj artykuły | `oma scholar` | brak; opcjonalnie `S2_API_KEY`, `OPENALEX_API_KEY` | Wyniki wyszukiwania, pobrany sidecar albo raport lint | [niżej](#search-and-validate-scholarly-material) |
| Przeszukaj sieć albo pobierz stronę | umiejętność `oma-search`, `oma search` | opcjonalnie Chrome, Python `curl_cffi`, `yt-dlp`, `gh` (sprawdź przez `oma search doctor`) | JSON na stdout | [Polecenia CLI: search](../cli-interfaces/commands.md#search) |
| Zbuduj prezentację | umiejętność `oma-slide` i `oma slide` | Chrome albo `OMA_CHROME_PATH` | Zweryfikowane slajdy HTML i opcjonalne eksporty | [niżej](#slides-and-presentations) |
| Wygeneruj obrazy | umiejętność `oma-image`, `oma image generate` | jedno z: `POLLINATIONS_API_KEY`, `codex login` albo zalogowany `agy` | Obrazy z `manifest.json` w `.agents/results/images/` | [Generowanie obrazów](./image-generation.md) |
| Zrób krótkie wideo, wideo objaśniające albo demo | `/video`, `oma video` | Node.js 22+, FFmpeg, a następnie `oma video doctor --install` | Katalog uruchomienia w `.agents/results/videos/`; plik MP4 po `oma video render` | [Generowanie wideo](./video-generation.md) |
| Objaśnij zmianę albo temat na jednej stronie | `/explain`, `oma explain` | git w trybie zmian; `gh` dla odwołań do PR | Samodzielny HTML w `.agents/results/explain/` | [Objaśnianie kodu](./code-explainer.md) |
| Interaktywny graf wiedzy bazy kodu lub wiki | `/explain` (ścieżka `understand-anything`) | istniejący `.ua/knowledge-graph.json` do zapytań; Bun (i Node.js 22+) do zbudowania wtyczki | Graf wiedzy w `.ua/`, przewodnik onboardingowy, nakładka diff albo pulpit na `127.0.0.1` | [Objaśnianie kodu](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Interaktywny diagram architektury | `/architecture` (ścieżka strukturalna) | Node.js 18+ | Blok Mermaid oraz `.archify.html` z nadrzędnej umiejętności `archify` | [Silnik diagramów](./diagram-engine.md) |
| Plakat stosu technologicznego z logo dostawców | `/architecture` (ścieżka stack) | Python 3.9+, sieć dla logo | Blok Mermaid oraz `.stack.html` z nadrzędnej umiejętności stack-diagram | [Silnik diagramów](./diagram-engine.md#stack-posters-stack-diagram) |
| Badanie rynku w społecznościach | umiejętność `oma-market`, `oma market` | Python 3.12+ | Raport w `.agents/results/market/` | [Badania rynku](./market-research.md) |
| Podsumuj rozmowy agentów | `/recap`, `oma recap` | brak | JSON recapu z CLI; datowany recap Markdown z `/recap` | [niżej](#recap-agent-conversations) |
| Przejrzyj albo popraw teksty produktu | `/unslop` | umiejętność `oma-unslop` | Uwagi albo poprawiony tekst | [Przegląd tekstu](../core-concepts/workflows.md#unslop) |
| Przetłumacz albo przejrzyj lokalizowaną prozę | umiejętność `oma-translation` | brak | Tekst w języku docelowym albo przegląd oparty na dowodach | [niżej](#translate-or-review-localized-content) |
| Napisz albo skontroluj prozę akademicką | umiejętność `oma-academic-writing` | brak | Draft, poprawiona wersja albo raport zgodności z Claim-Evidence Map | [niżej](#draft-or-audit-academic-writing) |

Każde polecenie `oma` wymienione niżej jest zarejestrowanym poleceniem publicznym. `uvx`, `bunx` i `bun` to zewnętrzne narzędzia konwersji opisane przez ich właścicielskie umiejętności. Pozostałe [umiejętności](../getting-started/glossary.md#skill) są punktami wejścia w języku naturalnym albo poleceniami slash; nie ma samodzielnych poleceń `oma pdf`, `oma hwp`, `oma translation` ani `oma academic-writing`.

## Wyodrębnij treść PDF {#extract-pdf-content}

Użyj umiejętności `oma-pdf`, gdy wejściem jest PDF, a wynik ma mieć czytelną strukturę dla człowieka, LLM-a albo potoku retrieval. Umiejętność sprawdza warstwę tekstową przed wyborem ekstrakcji standardowej lub tagowanej, a dla skanu — ścieżki OCR.

Aby szybko sprawdzić warstwę tekstową, wypisz niewielki zakres stron bez tworzenia pliku wynikowego:

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Aby wyodrębnić Markdown:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Dla dużych dokumentów wybierz zakres stron przez `--pages`. Jeśli warstwa tekstowa jest czytelna, pozostań przy ekstrakcji standardowej. Jeśli istnieje struktura tagowana, ale kolejność czytania jest zła, ponów próbę z `--use-struct-tree`; przy uszkodzonych tabelach wypróbuj kordoc (`--ocr-mode off`), `--table-method cluster` albo `--markdown-with-html` przed przejściem do OCR.

Bez Javy lub `uv` PDF z tekstem i tak da się przekonwertować przez kordoc. Może przy tym zgubić nagłówki i pomieszać kolejność tekstu na stronach z kilkoma kolumnami i ramkami, więc w miarę możliwości korzystaj ze ścieżki z Javą. Zostaw `--ocr-mode off`: po pobraniu modelu OCR ustawienie domyślne czyta też obrazy i może trwać 100 sekund zamiast 1,5.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

W przypadku zeskanowanego albo opartego na obrazach PDF najpierw sprawdź język. kordoc czyta skany po koreańsku i angielsku bez serwera. Dla innych pism wypisuje bełkot, a mimo to kończy się powodzeniem. Tekst koreański traci wiele spacji między słowami.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Dla każdego innego pisma oraz dla wzorów i opisów obrazów uruchom serwer hybrydowy, a następnie konwerter hybrydowy:

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

W drugim terminalu zdefiniuj katalog wyniku i uruchom konwerter:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

Udanym artefaktem jest plik Markdown albo tekstowy w wybranym katalogu wyniku, wraz z liczbą stron i ewentualnymi uwagami jakościowymi. Zaszyfrowane PDF-y wymagają odblokowanej kopii albo hasła. Duże pliki mogą wymagać osobnych zakresów stron i katalogów wyników, aby kolejne uruchomienia nie nadpisywały tej samej nazwy bazowej. Nie traktuj zgadywania OCR jako faktów źródłowych; zgłaszaj niepewne albo brakujące tabele.

## Wyodrębnij dokumenty HWP i Office {#extract-hwp-family-documents}

Użyj `oma-hwp` dla plików `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` i `.pptx`. Uruchamia `kordoc` przez Bun i zapisuje każdą tabelę jako tabelę GFM z pionowymi kreskami. Tylko czyta te pliki, nie tworzy ich ani nie edytuje; PPTX, który ma stać się prezentacją, należy do `oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Dla partii użyj jawnego katalogu wynikowego:

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

Domyślny wynik to Markdown. Dla ustrukturyzowanego AST użyj `bunx kordoc@latest "<input.hwp>" --format json`; dla fragmentów do retrieval użyj `--format chunks`. Opcje konwersji `--dedupe-headers`, `--keep-empty-cols` i `--inline-images` obsługują typowe przypadki tabel i obrazów. Przed przekazaniem wyniku innej umiejętności sprawdź nagłówki, tabele zagnieżdżone i scalone, listy, obrazy, przypisy i linki.

`bun` i `bunx` są wymaganiami wstępnymi; pierwsze uruchomienie instaluje około 400 MB. Pusty wynik może oznaczać treść zeskanowaną jako obraz; uruchom wtedy ponownie z `--ocr-mode on`. OCR dla koreańskiego i angielskiego jest wbudowany i przy pierwszym użyciu pobiera model o rozmiarze około 18 MB. W przypadku dokumentu HWP chronionego hasłem przekaż hasło w `KORDOC_PASSWORD`; zablokowanego pliku Office nie da się otworzyć. Materiał ograniczony DRM może pozostać niekompletny. Pliki PDF należą do `oma-pdf`.

## Generuj mowę lub transkrybuj audio {#generate-speech-or-transcribe-audio}

`oma voice` zamienia tekst w plik WAV, a plik audio w transkrypt, z lokalną aplikacją Voicebox lub backendem VoiceStudio:

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

W agencie `/oma-voice` wybiera głos, pyta o to, o co trzeba, i uruchamia te polecenia:

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

Mowa wymaga profilu głosowego, transkrypcja nie. Voicebox sam dzieli długie teksty, więc do 50 000 znaków można wysłać bez zmian. Plik audio powstaje bez odtwarzania; na głos wypowiadane jest tylko powiadomienie. Transkrypcja przyjmuje audio do 30 minut. Oba polecenia zapisują manifest, a bez `--output-file` umieszczają wynik w `.agents/results/voice/`; opcje opisuje [`oma voice`](../cli-interfaces/commands.md#voice). Tryb powiadomień zwykle pozostaje w Voicebox Captures i nie zapisuje lokalnego pliku audio.

Powiadomienia i nowe głosy korzystają z lokalnego endpointu MCP Voicebox, `http://127.0.0.1:17493/mcp`. Pierwsza konfiguracja rejestruje Voicebox u agenta, a aplikacja desktopowa Voicebox udostępnia profile głosowe. Skill wykrywa rzeczywiste nazwy narzędzi MCP przez `tools/list`, a następnie używa `voicebox_speak` i `voicebox_list_profiles`. Jeśli nie ma profilu, utwórz go w Voicebox lub poproś agenta o zaprojektowanie (klonowanie głosu wymaga zgody jego właściciela). Jeśli serwer jest niedostępny, sprawdź lokalny endpoint health i uruchom ponownie Voicebox przed kolejną próbą.

Aby zamiast tego używać [VoiceStudio](https://github.com/debpalash/VoiceStudio), ustaw `voice.backend` w `.agents/oma-config.yaml` na `voicestudio` albo pozostaw `auto`, aby VoiceStudio był używany zawsze, gdy Voicebox nie działa. Umiejętność ładuje nadrzędną umiejętność `voicestudio`, używa identyfikatorów profili VoiceStudio i pyta przed sklonowaniem lub zaprojektowaniem głosu albo pobraniem modelu. Narracja `oma video` korzysta z tego samego ustawienia.

## Wyszukuj i waliduj materiały naukowe {#search-and-validate-scholarly-material}

Użyj CLI `oma scholar` do sidecarów Knows i metadanych artykułów. Search i resolve służą do odkrywania; `get` pobiera rekord albo wybraną sekcję; `lint` jest bramką udostępnienia.

```bash
oma scholar search "vision language action" --limit 10
oma scholar search --year-min 2024 "vision language action"
oma scholar resolve "Attention Is All You Need"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
oma scholar lint --lenient paper.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml
```

`search` odpytuje jednocześnie Knows i OpenAlex, a Semantic Scholar wtedy, gdy OpenAlex nic nie znajdzie. `--section` może żądać `statements`, `evidence`, `relations`, `artifacts` albo `citation`. Użyj `--lenient`, gdy podczas lokalnego składania oczekiwane są wiszące odwołania między rekordami; użyj `--fail-on-warning` dla ścisłej bramki CI. Wynik wyszukiwania albo pobrany sidecar jest dowodem odkrycia, a nie twierdzeniem, że artykuł wspiera każdy wniosek. Wygeneruj albo popraw sidecar w agencie, a następnie przed udostępnieniem uruchom `oma scholar lint`. `cite` wypisuje dla DOI lub `arXiv:<id>` wpis bibliograficzny BibTeX, APA albo IEEE (`--style`) z rekordu rejestru DOI; pole, którego tam brakuje, jest pomijane.

Jeśli zdalna usługa przekroczy limit czasu, ponów szersze zapytanie albo pozwól CLI użyć zapasowej ścieżki; `--always-fallback` odpytuje Semantic Scholar także wtedy, gdy OpenAlex zwraca trafienia. Kod 429 z Semantic Scholar może oznaczać limit anonimowej puli; spróbuj później albo ustaw `S2_API_KEY`. Bez klucza OpenAlex pozwala na około 100 wyszukiwań dziennie, wspólnych dla wszystkich pod Twoim adresem IP; darmowy `OPENALEX_API_KEY` daje 1000 tylko dla Ciebie. Jeśli sidecar ma błąd enumu pochodzenia, użyj `tool`, `person` albo `org`; jeśli pozostają ostrzeżenia o gęstości relacji, dodaj wspierane relacje dowodowe tylko tam, gdzie pozwala na to źródło.

## Slajdy i prezentacje {#slides-and-presentations}

Użyj `oma-slide`, gdy wynikiem ma być prezentacja na stałym obszarze. Umiejętność autorska zapisuje fragmenty HTML w rozdzielczości 1920×1080; CLI sprawdza geometrię, scala deck i eksportuje go.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Eksportuj dopiero po walidacji:

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Użyj `--slide <file>` do kontroli pojedynczego slajdu i `--report-file <path>` z wynikiem JSON, gdy inny proces potrzebuje ustaleń. `slide import pptx <file>` rozpoczyna workflow importu; `slide asset fetch-video <url>` pobiera zasób wideo; `slide style list|preview|get <slug>` sprawdza style. Walidacja i eksport wymagają Chrome/puppeteer; ustaw `OMA_CHROME_PATH`, gdy plik wykonywalny nie jest znajdowany. Jeśli po trzech iteracjach automatycznych napraw walidacja nie osiągnie zbieżności, użyj zgłoszonych ustaleń geometrii do edycji właściwego fragmentu.

W pliku PPTX tekst znajduje się w polach tekstowych nad obrazem każdego slajdu, więc można go edytować. Tekst zostaje w obrazie, gdy pole tekstowe nie wyglądałoby jak slajd: tekst obrócony, przycięty, zasłonięty, z cieniem, wyjustowany lub z gradientem, tekst pisany od prawej do lewej oraz tekst w SVG, canvas lub CSS `content`. Kształty, wykresy i znaki list zawsze są częścią obrazu. Eksport podaje, ile tekstów można edytować, ile zostało w obrazie i jakich czcionek używają. Komputer bez tych czcionek pokazuje inną, więc wiersze się wydłużają lub łamią w innym miejscu. Zainstaluj tam te czcionki albo wyeksportuj plik z `--pictures-only`, co pozostawia cały tekst w obrazach.

### Edytowalny PowerPoint (ścieżka native-pptx) {#editable-powerpoint-native-pptx-route}

Gdy wynik musi być edytowalnym plikiem PowerPoint, `oma-slide` przełącza się na ścieżkę `native-pptx`. Ta sama ścieżka obsługuje wypełnianie albo edycję istniejącego PPTX z zachowaniem jego projektu, zamianę PDF, DOCX, XLSX albo URL w deck, budowę wielokrotnego użytku marki, stylu, układu albo szablonu decku oraz wynik PPTX albo MP4 z narracją. Decki webowe, animowane i Canva zostają na ścieżce HTML powyżej.

Ścieżka uruchamia nadrzędną umiejętność [ppt-master](https://github.com/hugohe3/ppt-master) (MIT, Hugo He) bez jej modyfikowania. `oma-slide` używa kopii zainstalowanej dla Twojego runtime; w przeciwnym razie ładuje na potrzeby zadania [wersję sprawdzoną przez OMA](../core-concepts/skills.md#skills-from-other-repositories).

ppt-master tworzy strony SVG i eksportuje natywne kształty DrawingML, pola tekstowe, wykresy i tabele, więc PPTX trafia do katalogu `exports/` projektu pod `.agents/results/slides/<session-id>/`. Jego skrypty Pythona potrzebują pakietów z `requirements.txt` umiejętności; `oma-slide` pyta przed ich instalacją w wirtualnym środowisku `uv`. Jeśli odmówisz, proponuje zamiast tego ścieżkę HTML. Obrazy AI na tej ścieżce generuje `oma-image`, a własne bramki ppt-master i ekran potwierdzenia decydują o reszcie przebiegu.

## Odtwarzaj rozmowy agentów {#recap-agent-conversations}

Użyj `/recap` (albo poproś agenta o recap) do podsumowań pracy opartych na dowodach; uruchamia on `oma recap`, aby zebrać historię. Data kalendarzowa i okno kroczące są różnymi wejściami:

```bash
# A calendar day
oma recap --date "$(date +%F)" --json

# A week or any range of days, both ends included
oma recap --since 2026-12-21 --until 2026-12-25 --json

# A rolling 24-hour window ending now
oma recap --json

# A rolling multi-day window, capped at 30 days
oma recap --window 7d --tool claude,codex --json
```

Te polecenia wypisują zebraną historię (domyślnie jako tekst w terminalu, jako JSON z `--json` albo jako wykres Gantta Mermaid z `--mermaid`), a `--graph` zamiast tego otwiera interaktywny graf w przeglądarce; samo CLI nie zapisuje żadnego pliku. `/recap` zapisuje recap Markdown w `.agents/results/recap/`, zwykle jako `{date}.md` dla dziennego recap albo `{start-date}~{end-date}.md` dla zakresu. Recap grupuje wpisy według treści pracy, osobno oznacza pracę żądaną i w toku względem ukończonej oraz zapisuje brakującą historię narzędzi. Użyj `--top` albo `--sort`, gdy raport potrzebuje węższego widoku. Jeśli CLI jest niedostępne, umiejętność może użyć udokumentowanej ścieżki awaryjnej historii Claude, ale trzeba podać ograniczone pokrycie źródła.

Użyj `oma retro` do retrospektywy inżynieryjnej opartej na Git. Odpowiada na inne pytanie niż recap rozmów i może porównywać sąsiednie okna przez `--compare`.

## Tłumacz albo przeglądaj lokalizowaną treść {#translate-or-review-localized-content}

Użyj `oma-translation` dla stringów UI, dokumentacji, raportów, copy marketingowego albo prozy akademickiej. Wywołaj ją w języku naturalnym albo przez punkt wejścia `/oma-translation`; nie ma publicznego polecenia `oma translation`.

Przekaż umiejętności źródło, locale docelowe, typ treści oraz informację, czy zadanie jest tłumaczeniem, przeglądem czy synchronizacją diffu ze źródłem. Gdy istnieje pasujący profil językowy w zasobach umiejętności, zostanie załadowany; umiejętność zachowuje placeholdery, linki, strukturę Markdown i chronioną składnię oraz korzysta z tłumaczeń rodzeństwa projektu i glosariusza. Dla długiego dokumentu albo przeglądu stosuje też rubrykę tłumaczeniową. Gdy brakuje profilu docelowego, używa wspólnych reguł i raz zgłasza to ograniczenie.

W dokumentacji tłumacz stabilną stronę angielską po ustaleniu jej kotwic i przykładów poleceń. Zachowaj nazwy CLI, flagi, ścieżki, zmienne środowiskowe i bloki kodu dokładnie; przetłumacz otaczające wyjaśnienia i porównaj strukturę strony docelowej z angielską. Niejednoznaczne znaczenie źródła należy zgłosić, zamiast po cichu zgadywać.

## Pisz albo kontroluj tekst akademicki {#draft-or-audit-academic-writing}

Użyj `oma-academic-writing` do esejów, raportów, przeglądów literatury, analiz, podsumowań kierowniczych, zakończeń i rewizji, pisanych w języku, w którym są składane. Wybierz jeden tryb i podaj rubrykę albo ograniczenia źródła:

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` zwraca prozę, Writing Notes i Claim-Evidence Map. `revise` zwraca oryginalne i poprawione fragmenty wraz z konkretnymi zmianami. `review` zwraca ustalenia PASS/FAIL dotyczące struktury zdań, czasowników, hedgingu, szczegółowości, wzorców anti-AI, jasności akapitów, rytmu i zgodności twierdzeń z dowodami. Umiejętność czyta istniejący draft w całości w trybie revise/review, osłabia albo usuwa twierdzenia bez poparcia i pisze w języku, w którym praca ma zostać złożona.

Użyj `oma scholar` do odkrywania źródeł i dowodów sidecara przed pisaniem. Jeśli brakuje cytowania albo rubryki, oznacz twierdzenie jako oczekujące albo poproś o brakujące ograniczenie; nie uzupełniaj luki wymyślonym źródłem. Zwróć prozę wraz z jej mapą dowodów albo raportem audytu, aby czytelnicy mogli prześledzić jej twierdzenia.

## Lista kontrolna odzyskiwania {#recovery-checklist}

| Objaw | Następne działanie |
|---|---|
| Wynik jest pusty albo strukturalnie uszkodzony | Sprawdź typ wejścia, a następnie wybierz tryb tagowany, tabelaryczny albo OCR dla PDF; w HWP i plikach Office sprawdź Bun i przetwórz ponownie strony obrazowe z `--ocr-mode on`. |
| Lokalna umiejętność nie może się połączyć | Sprawdź lokalną usługę albo CLI właściciela (`Voicebox`, `Chrome`, `uvx`, `bunx`) przed zmianą żądania treści. |
| Wynik badania jest ubogi | Poszerz zapytanie, sprawdź status zapasowego źródła i zachowaj niepewność w raporcie. |
| Eksport slajdu nie działa | Uruchom `oma slide validate --workspace <dir> --output json`, popraw ustalenia geometrii albo fontu, a następnie eksportuj ponownie. |
| Recap zawyża stopień ukończenia | Ponownie sprawdź pokwitowania i artefakty; sam prompt albo wywołanie narzędzia nie jest dowodem ukończenia. |
| Tłumaczenie zmienia składnię kodu | Przywróć chronione nazwy i ponownie uruchom kontrole struktury przed oceną jakości prozy. |
| Proza akademicka zawiera twierdzenia bez poparcia | Usuń albo osłab twierdzenie, dodaj dowody przez ścieżkę scholar i ponownie uruchom Claim-Evidence Map. |

## Następne kroki

- [Generowanie obrazów](./image-generation.md), [Generowanie wideo](./video-generation.md), [Objaśnianie kodu](./code-explainer.md), [Silnik diagramów](./diagram-engine.md) i [Badania rynku](./market-research.md) — przewodniki po możliwościach z powyższej tabeli
- [Polecenia CLI](../cli-interfaces/commands.md) i [Opcje CLI](../cli-interfaces/options.md) — pełne zarejestrowane ścieżki CLI i aliasy opcji
- [Konfiguracja referencyjna](./configuration-reference.md) — sekcje konfiguracji `pdf`, `hwp`, `voice` i `scholar`
