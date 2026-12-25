---
title: "Przewodnik: badania rynku (silnik last30days)"
sidebar_label: Badania rynku
description: Jak umiejętność oma-market prowadzi badania sygnałów społecznościowych na upstreamowym silniku mvanhorn/last30days, instalowanym jako umiejętność przez CLI skills — sekcja konfiguracji market, oma market resolve / update / run, bramka detect-trap, mapowanie intencji na frameworki i tryby awarii.
---

# Badania rynku

`oma-market` odpowiada na pytanie „co ludzie naprawdę mówią o X w ciągu ostatnich N dni” — o problemach, trendach, nastawieniu wobec konkurencji i odkrywaniu — korzystając ze źródeł społecznościowych z rzeczywistymi liczbami zaangażowania: Reddit (upvoty i najpopularniejsze komentarze), X, transkrypcje YouTube, TikTok, Instagram, Hacker News, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, sieć i inne.

Same badania działają na upstreamowym silniku [**last30days**](https://github.com/mvanhorn/last30days-skill) (MIT, Python 3.12+). oh-my-agent nie tworzy jego forka: silnik jest instalowany jako umiejętność agenta przez [CLI skills](https://github.com/vercel-labs/skills), a oh-my-agent zabezpiecza każde uruchomienie bramką i dodaje warstwę frameworków strategicznych. Częstotliwość wydań, liczba gwiazdek i pokrycie dostawców należą do projektu upstream i mogą się zmieniać.

---

## Szybki start

Poproś agenta zwykłym językiem. Frazy takie jak „badania rynku”, „problemy użytkowników”, „analiza konkurencji”, „głos klienta” albo „wykrywanie trendów” (ang. „market research”, „pain points”, „competitor analysis”, „voice of customer”, „trend detection”) aktywują umiejętność `oma-market`:

```text
Find the top pain points developers report about VS Code remote containers in the last 30 days.
Compare Cursor vs Windsurf community sentiment over the last 90 days, frameworks swot,5f.
```

| Sterowanie | Efekt |
|---|---|
| „A vs B” albo `--vs B` | Intencja competitor: upstreamowy przepływ porównania + SWOT + Porter’s 5F |
| `--days 7`, `30`, `90` albo `180` | Okno badania |
| `--intent pain`, `trend`, `competitor` albo `discovery` | Nadpisuje automatyczną klasyfikację intencji |
| `--frameworks none` albo lista taka jak `swot,5f,pestel` | Wyłącza sekcje frameworków albo je wybiera |

Wynikiem jest jeden raport w `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`. Jego pierwsza linia to odznaka silnika (`🌐 last30days · <topic> · <window> · v<version>`), a po niej następują napisane przez silnik podsumowanie z linkami w tekście, sekcje frameworków i stopka silnika wymieniająca pominięte źródła.

| Działa bez kluczy | Wymaga upstreamowego kreatora konfiguracji (klucze albo cookies) |
|---|---|
| Reddit, Hacker News, GitHub, Polymarket, sieć; arXiv, Techmeme i Digg po zainstalowaniu ich pomocniczych CLI (robi to kreator konfiguracji) | X, transkrypcje YouTube, TikTok, Instagram i inne źródła z kluczami; pominięte źródła są wymienione w stopce |

---

## Zainstaluj silnik (wymagany Python 3.12+) {#always-the-latest-engine--nothing-to-install}

```bash
oma market update   # asks, then installs the version that OMA has reviewed, or moves an installed one to it
```

```bash
# Illustrative output; the version, install path, and Python version vary.
oma market resolve
# engine:   last30days
# reason:   last30days 3.21.1 via home:~/.agents/skills
# root:     ~/.agents/skills/last30days
# skill:    ~/.agents/skills/last30days/SKILL.md
# version:  3.21.1
# python:   python3.14 (3.14.7, PATH)
# save_dir: <workspace>/.agents/results/market/raw
```

- `resolve` czyta wyłącznie katalogi zainstalowanych umiejętności i nigdy nie łączy się z siecią. Gdy nic nie jest zainstalowane, zwraca stan negatywny i podaje `oma market update`.
- `oma market update` pyta przed instalacją, ponieważ silnik jest programem innego autora. Gdy polecenie uruchamia agent albo podano `--json`, nikt nie może odpowiedzieć: niczego wtedy nie instaluje i o tym informuje. Agent pyta wówczas Ciebie i uruchamia `oma market update --yes`.
- `oma update` nie rusza silnika. Uruchom potem `oma market update`: nowe wydanie OMA może przynieść [nowszą sprawdzoną wersję](../core-concepts/skills.md#skills-from-other-repositories).
- Python: `LAST30DAYS_PYTHON` → `market.python` → `python3.14`, `python3.13`, `python3.12`, `python3`, `python` w PATH (musi być ≥ 3.12) → `uv python find '>=3.12'`. Jeśli nie ma żadnego interpretera, `resolve` nie jest poprawne i wypisuje wskazówkę instalacji; umiejętność zatrzymuje się zamiast zredukować badanie do samego wyszukiwania w sieci.
- Konfiguracja silnika i klucze API znajdują się w `~/.config/last30days/` (zapisywane za zgodą użytkownika przez kreator upstream), więc przetrwają aktualizacje silnika.

Kolejność rozstrzygania (wygrywa pierwsze trafienie): `market.path` → `LAST30DAYS_HOME` → katalogi zainstalowanych umiejętności (`.agents|.claude|.codex|.cursor|.qwen|.kiro|.gemini|.copilot/skills/last30days` w projekcie, następnie pod `~`, a potem `~/.config/agents/skills/last30days` i cache wtyczki Claude Code). Instalacja wtyczki Claude Code jest aktualizowana przez `/plugin`, a nie `oma market update`.

```bash
oma market run -- --help     # the engine's own flags (without `--`, oma prints its own help)
```

Wcześniejsze wydania trzymały własną kopię w `~/.cache/oma-market/`. Nie jest już odczytywana; możesz ją usunąć.

---

## Konfiguracja

```yaml
market:
  path: null                      # explicit engine dir (pin)
  python: null                    # interpreter override
  save_dir: .agents/results/market/raw
```

`managed`, `channel` i `check_interval_min` są przestarzałe: nadal przechodzą walidację, ale są ignorowane, a `resolve` wypisuje ostrzeżenie, dopóki są ustawione.

---

## Jak działa uruchomienie

```mermaid
flowchart TD
  trap["oma market detect-trap"] -->|"exit 2: refused"| reframe["Show the reframe; engine not run"]
  trap -->|ok| resolve["oma market resolve --json"]
  resolve -->|"ok: false"| stopNode["Stop with the update or Python hint"]
  resolve -->|"ok: true"| contract["Read the engine SKILL.md"]
  contract --> run["oma market run (same args as upstream)"]
  run --> synth["Synthesize per OUTPUT CONTRACT + frameworks"]
  synth --> check["Write the brief, then self-check the written file"]
```

1. `oma market detect-trap "<topic>"` — odrzuca tematy będące pułapką słów kluczowych albo zakupami demograficznymi (kod wyjścia 2) i proponuje przeformułowanie. Pusty temat albo temat dłuższy niż 200 znaków kończy się kodem wyjścia 4.
2. `oma market resolve --json` — silnik i Python; zatrzymuje się przy `ok: false`.
3. Agent czyta od początku do końca `SKILL.md` rozstrzygniętego silnika i postępuje zgodnie z nim: kreator pierwszej konfiguracji, rozstrzygnięcie uchwytów / subredditów / hashtagów przed badaniem (gdy dostępne jest WebSearch), planowanie zapytań i bramka warunku wstępnego.
4. `oma market run "<topic>" <flags> --emit=compact` — identyczne argumenty jak w upstreamowym wywołaniu `python3 scripts/last30days.py`; `--save-dir` jest dodawane z `market.save_dir`.
5. Synteza podąża za upstreamowym OUTPUT CONTRACT (odznaka w pierwszej linii, szablon prozy silnika, jego numerowane LAWs), a następnie oma dopisuje sekcje frameworków, umieszczane między treścią silnika a stopką silnika, które odwołują się wyłącznie do klastrów silnika:

| Intencja | Kształtowanie silnika | Frameworki |
|---|---|---|
| pain | temat ukształtowany jak skarga, `--days 30`, `--deep` przy małej ilości danych | SWOT |
| trend | `--days 7/30/90/180`; „co jest na topie” to discovery | SWOT |
| competitor | `"A vs B"` → upstreamowy przepływ porównania | SWOT + Porter’s 5F |
| discovery | `--discover`, następnie kolejne `--drill` | SWOT + PESTEL |

6. Zapisz `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`, a następnie uruchom samokontrolę względem zapisanego pliku; popraw i sprawdź ponownie przed dostarczeniem raportu.

---

## Tryby awarii

| Sytuacja | Wynik |
|---|---|
| Temat odrzucony przez detect-trap | Pokazane przeformułowanie; silnik nie jest uruchamiany. `--force` dopiero po jawnym ponownym potwierdzeniu użytkownika |
| Silnik nie jest zainstalowany | `ok: false`; agent pyta Ciebie, a potem uruchamia `oma market update --yes` (instaluje go przez CLI skills) |
| Brak Pythona 3.12+ | `ok: false` ze wskazówką instalacji (brew / apt / `uv python install 3.12`) albo ustaw `LAST30DAYS_PYTHON` / `market.python`; brak zastępstwa w postaci samego wyszukiwania w sieci |
| `oma market update` kończy się niepowodzeniem | Pokazywany jest błąd CLI skills; istniejąca instalacja nadal działa |
| Źródła bez kluczy | Pomijane wewnątrz silnika i wymienione w stopce; włącz je przez upstreamowy kreator konfiguracji |

---

## Następne kroki

- [Workflowy treści i badań](./content-and-research.md) — wybierz właściwą możliwość dla innych zadań badawczych i dokumentowych
- [Umiejętności z innych repozytoriów](../core-concepts/skills.md#skills-from-other-repositories) — którą wersję zewnętrznej umiejętności dostajesz
- [Semantyka oma-config.yaml](./oma-config-semantics.md) — jak scalana jest sekcja `market:`
- [Polecenia CLI: market](../cli-interfaces/commands.md#market) — pełna lista opcji
- Upstream: [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill)
