---
title: Benchmarki
description: Poprawne odpowiedzi, czas i pamięć oma-code, Serena i Gortex w 883 pytaniach o kod oraz próba budowy MVP w 5 harnessach Claude Code.
---

# Benchmarki {#benchmarks}

Pięć harnessów Claude Code zbudowało ten sam MVP kreatywnej platformy edukacyjnej 3D dla dzieci na podstawie identycznego surowego promptu. Wyniki ocenia 5-osiowa rubryka (funkcjonalność, zgodność ze specyfikacją, warstwa wizualna, inżynieria, wydajność).

**To próba, a nie ranking.** Tabela zawiera jeden build na harness, a nowy build może zmienić każdy wynik. Nie zmierzono jeszcze, czy oh-my-agent daje lepsze wyniki niż czyste Claude Code.

> Warunki uruchomienia: `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth przez zalogowane CLI `claude` użytkownika (bez `ANTHROPIC_API_KEY`).


---

## Porównywane harnessy {#harnesses-compared}

| Harness | Mechanizm |
|---|---|
| `vanilla` | czyste Claude Code, bez wtyczek/umiejętności (linia bazowa) |
| `oma` | `oh-my-agent` zaszczepione ze źródła (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` przez `--plugin-dir` |
| `ecc` | `everything-claude-code` zainstalowany w `~/.claude/` |
| `superpowers` | `superpowers` przez `--plugin-dir` |


---

## Wyniki {#scores}

| Harness | **Suma** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Ekonomia uruchomienia {#run-economics}

| Harness | Tury | Czas trwania | Koszt | Pliki (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## Porównanie strony startowej {#landing-page-comparison}

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Pełne porównania ekran-po-ekranie (kreator światów, panel AI, galeria, stan save→reload) znajdują się w [raporcie benchmarka na GitHubie](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).


---

## Jak liczone są poszczególne osie {#how-the-axes-are-computed}

| Oś | Waga | Kluczowe sygnały | Narzędzia |
|---|---|---|---|
| **Funkcjonalność** | 35 | exit kompilacji, uruchomienie dev-servera (HTTP 200 ≤45s), 5 sprawdzeń ścieżek użytkownika, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Specyfikacja** | 15 | 13 jawnych wymagań z promptu, bonus za realne API | sędzia LLM z ekstraktorem JSON o zbalansowanych klamrach |
| **Warstwa wizualna** | 20 | anty-wzorce, UX przyjazny dzieciom, spójność systemu projektowego, dostępność | sędzia LLM nad zrzutami ekranu |
| **Inżynieria** | 20 | szerokość kodu, TS strict, maksymalny rozmiar pliku + głębokość folderów, znaczniki deferred-stub, brak zaszytych kluczy | analiza statyczna (jq + grep + find) |
| **Wydajność** | 10 | tury do ukończenia, czas zegarowy, koszt na plik | wynikowy JSON `claude -p` |

Sędziowie spec i visual uruchamiani są 3 razy na każdy harness przez `judge-multi.sh`, a wyniki cząstkowe są uśredniane między rundami. Implementacja znajduje się w [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).


---

## Zastrzeżenia {#caveats}

1. **Nadpisanie promptu superpowers** — niezbędne, by harness zadziałał w trybie nieinteraktywnym (jego umiejętność brainstormingu z `<HARD-GATE>` blokuje pojedyncze uruchomienia). Wynik odzwierciedla "co potrafi superpowers po obejściu bramki", a nie czyste porównanie jeden do jednego.
2. **Uśrednianie wielu sędziów dla spec + visual, pojedynczy przebieg journey** — sędziowanie ścieżek użytkownika wymaga działającego dev-servera, więc pozostaje jednoprzebiegowe. Różnice w journey poniżej ~2 punktów traktuj jako szum. Liczba próbek to 1 build na harness, a w przypadku oma jest to ostatni z 4: uzyskały 88.0, 75.5, 77.1 i 80.0 punktów i kosztowały $6.57, $8.19, $6.24 i $4.04. Między tymi buildami zmieniano umiejętności oma, a przed ostatnią oceną (80.6) ręcznie usunięto gradient z tytułu sekcji hero.
3. **Normalizacja kosztów** — oś wydajności używa kosztu na plik; absolutny koszt ($1.28–$4.04 w tabeli) nie jest odzwierciedlony w wyniku.
4. **Punkty oma za lint przyznano bez sprawdzenia**: jego build ma skrypt `next lint` bez konfiguracji, więc lint nigdy się nie uruchomił, a ocena daje w takim przypadku pełne 5 punktów. vanilla, ecc i superpowers dostały 0, bo ich lint uruchomił się i zakończył błędem.


---

## Reprodukcja {#reproduce}

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

Pełna narracja per harness, surowe wyniki i zrzuty ekranu są utrzymywane w [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md) — ten plik jest generowany przez `build-report.sh` z `multiaxis/*.json` każdego uruchomienia, więc zawsze pozostaje zsynchronizowany z najnowszymi artefaktami punktacji.

---

## Inteligencja kodu (`oma-code`) {#code-intelligence-oma-code}

To osobny test. 27 grudnia 2026 roku trzy narzędzia odpowiedziały na te same 883 pytania dotyczące dziewięciu publicznych repozytoriów w TypeScript lub JavaScript, Pythonie i Darcie: `oma-code 0.3.1`, Serena 2.1.0 oraz Gortex 0.64.14. Żadne narzędzie nie widziało wcześniej żadnego z tych pytań. Każde zapytano raz i liczy się pierwsza odpowiedź. Serenie zadano pytania o Pythona w dwóch konfiguracjach, po razie w każdej, i liczy się lepszy wynik.

### Poprawne odpowiedzi

| | Pytań | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 z 265 |
| **Wszystkie** | **883** | **874** | **869** | **677 z 853** |
| Poprawne, bez 30 pytań, których Gortex nie obsługuje | | 98.9% | 98.4% | 79.4% |
| Poprawne, gdy każdy rodzaj liczy się tak często, jak pytają o niego agenci | | 99.2% | **99.97%** | 91.6% |
| Błędne lub niepełne bez informacji o tym | | 9 | **7** | 98 |

`oma-code` prowadzi w TypeScript i JavaScript, w użyciach i definicjach, gdzie ma wszystkie odpowiedzi poprawne. Serena ma wszystkie odpowiedzi poprawne w Pythonie i Darcie i prowadzi, gdy każdy rodzaj pytania waży tyle, ile częstość zapytań agentów. Łącznie we wszystkich rodzajach oba narzędzia są tak blisko, że różnica może być dziełem przypadku. Ze 100 ich wywołań 89 dotyczy wyszukiwania tekstu i tu oba mają komplet poprawnych odpowiedzi. 4 pytają o pliki po nazwie i 4 o błędy, i tu komplet ma tylko Serena. Dziewięć błędnych odpowiedzi `oma-code` to osiem list plików z kilkoma nadmiarowymi plikami oraz jeden błąd, którego kompilator projektu nie zgłasza. `0.3.2` naprawia listy. `0.3.3` naprawia ten błąd, który pochodził z konfiguracji w innym folderze.

### Czas i pamięć

Mediana dla jednego pytania na rozgrzanym narzędziu, a w nawiasach wartość, poniżej której mieści się 95 ze 100 pytań.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Wyszukiwanie tekstu | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Pliki po nazwie | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Użycia symbolu | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Definicja | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Błędy w pliku | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` uruchamia nowy proces dla każdego pytania, nie ma indeksu i nie utrzymuje pamięci między pytaniami. Pozostałe dwa to serwery z indeksem. W trzech innych repozytoriach Serena dała pierwszą odpowiedź po 5 do 22 s, a Gortex po 16 do 47 s bez wcześniejszego przygotowania, podczas gdy `oma-code 0.3.0` po 0.1 s. Na koniec serwery zajmowały od 0.2 do 2.8 GB pamięci.

### W rękach agenta

Te pytania pokazują, czy odpowiedź jest poprawna, a nie czy agent pracuje z nią lepiej. Mała próba z 27 grudnia 2026 roku sprawdziła właśnie to: Claude Code z Sonnet 5.6 wykonał trzy zadania w trzech publicznych projektach, po dwa razy samym wyszukiwaniem tekstu, z `oma-code 0.3.1`, z Serena 2.1.0 oraz z Gortex 0.64.14. Wszystkie 24 uruchomienia rozwiązały swoje zadanie, więc próba nic nie mówi o tym, które narzędzie pomaga rozwiązać ich więcej. Żadne narzędzie nie obniżyło też opłaty za model. Ta opłata wynika z tego, ile tekstu model czyta i zapisuje podczas zadania, a nie z tego, jak szybko narzędzie odpowiada. Z `oma-code` była 1.12 razy tak wysoka jak przy samym wyszukiwaniu tekstu, z Serena 1.10 razy, a z Gortex 1.63 razy. W przypadku `oma-code` i Sereny może to być kwestia przypadku. Gortex na komputerze z Windows użytym w próbie prawie nigdy nie zgłaszał błędu po zmianie, więc gdzie indziej jego wynik może być inny.

### Co nie jest uczciwe lub pewne

- Sami napisaliśmy pytania i sami oceniliśmy odpowiedzi. Pytania nie są opublikowane, ponieważ zostaną zadane także kolejnym wersjom, więc nikt inny nie może jeszcze powtórzyć tego testu.
- Serena i Gortex działały w najlepszej z kilku udokumentowanych konfiguracji, z gotowym indeksem i dłuższymi limitami czasu niż ma użytkownik. Dla Pythona Serenie zadano pytania w dwóch konfiguracjach: z Pyright miała 297 poprawnych odpowiedzi, a z `ty` 287. Rodzaje pytań pochodzą od agentów, które używały Sereny jako narzędzia.
- Poprawne odpowiedzi dla użyć, definicji i błędów pochodzą z tych samych silników, których używają narzędzia. Pyright, `tsserver` i serwer analizy Darta, które uruchamia Serena, dały pierwszą listę. TypeScript 7 i `ty`, wbudowane w `oma-code`, sprawdziły ją dla TypeScriptu i Pythona. Tam, gdzie wyniki się różniły, czytaliśmy kod.
- `oma-code` zostało poprawione po wcześniejszym teście tego samego rodzaju. Pytano tylko o trzy języki, które zna. Pozostałe dwa narzędzia znają ich znacznie więcej, a ponadto potrafią edytować, zmieniać nazwy i śledzić wywołania.
- Trzy narzędzia nie były odpytywane na zmianę, a komputer wykonywał w tym czasie inne zadania. Niewielkie różnice czasu nic nie znaczą.

Wszystkie rodzaje pytań, wcześniejszy test i warunki: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). Na co odpowiada `oma-code` i jak je skonfigurować: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
