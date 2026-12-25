---
title: "Przewodnik: silnik diagramów (archify i stack-diagram)"
sidebar_label: Diagramy
description: "Jak oh-my-agent kieruje diagramy strukturalne do nadrzędnej umiejętności tt-a1i/archify (z Mermaid jako tekstowym SSOT i rozwiązaniem zapasowym), a plakaty stosu technologicznego do Caru-ini/stack-diagram — w obu przypadkach wyłącznie przez routing umiejętności, bez osobnego polecenia oma i bez klucza konfiguracji."
---

# Silnik diagramów

`/architecture` (ADR-y, rekomendacje, przeglądy) i `/explain` (opcjonalny sidecar archify) mogą tworzyć interaktywne diagramy. Artefakt `/architecture` zawsze zawiera blok **Mermaid** w Markdownie: to trwały tekstowy SSOT, który można porównywać w Git. `/explain` domyślnie rysuje diagramy inline SVG.

Gdy potrzebny jest interaktywny diagram HTML, oh-my-agent korzysta z dwóch nadrzędnych umiejętności agenta, według tego samego wzorca co `oma-slide` (`ppt-master`) i `oma-explanation` (`Understand-Anything`) — **bez polecenia `oma diagram` i bez klucza konfiguracji `diagram:`**:

- **Ścieżka strukturalna — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, bez zależności runtime): zamienia typowany JSON IR w interaktywny, zwalidowany diagram HTML (motywy ciemny i jasny, przesuwanie i powiększanie, wyszukiwanie, śledzenie relacji, eksport PNG/SVG/WebM).
- **Ścieżka stack — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, dostęp do sieci dla logo): zamienia stos produktów dostawców albo topologię infrastruktury w plakat HTML z oficjalnymi logo dostawców.

Mermaid nigdy nie znika: pozostaje tekstowym SSOT w artefaktach Markdown. Pliki HTML z obu nadrzędnych umiejętności to pliki pochodne leżące obok — połączone linkiem, nigdy nie osadzone.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Wczytywanie nadrzędnych umiejętności {#load-the-upstream-skills}

Niczego nie instalujesz. Agent używa kopii zainstalowanej dla Twojego runtime’u, a w przypadku `archify` także folderu wskazanego w `ARCHIFY_HOME`. W przeciwnym razie wczytuje na potrzeby zadania [wersję sprawdzoną przez OMA](../core-concepts/skills.md#skills-from-other-repositories). Czyta `SKILL.md` w tym folderze (`$SKILL_DIR`) i stamtąd uruchamia nadrzędne skrypty.

Gdy skills CLI odrzuca `archify` z powodu swojego audytu bezpieczeństwa, agent pyta Cię tylko wtedy, gdy to Ty podasz nazwę `archify`. W pozostałych przypadkach dostajesz diagram Mermaid.

---

## Wybór ścieżki {#route-selection}

Wspólny protokół znajduje się w `.agents/skills/_shared/conditional/diagram-engine.md`:

| Sygnał (wygrywa pierwsze dopasowanie) | Ścieżka |
|---|---|
| Prompt podaje nazwę `archify` | strukturalna (`archify`) |
| Prompt prosi wyłącznie o Mermaid | strukturalna (tylko Mermaid) |
| Prompt podaje nazwę `stack-diagram` albo prosi o logo dostawców | stack |
| Większość węzłów to produkty lub usługi dostawców (AWS, Vercel, Postgres, Hono, …), a Ty chcesz topologii stosu, infrastruktury lub wdrożenia | stack |
| Granice, kolejność wywołań, przepływ danych, cykl życia albo dowolna struktura ADR | strukturalna (`archify`, gdy można go rozstrzygnąć, w przeciwnym razie Mermaid) |

---

## Ścieżka strukturalna (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` wykonuje tę sekwencję, gdy decyzja zmienia strukturę:

1. Najpierw zawsze napisz blok Mermaid.
2. Wczytaj `archify` w sposób opisany powyżej. Jeśli jest niedostępny albo brakuje Node.js ≥ 18, dostarcz tylko Mermaid i podaj przyczynę.
3. Przeczytaj `$SKILL_DIR/SKILL.md`, pasujący schemat i jeden przykład, a potem napisz `<artifact-stem>.archify.json` zgodnie ze znaczeniem topologii Mermaid.
4. Uruchom `validate` → naprawa → `deliver` bezpośrednio przez `$SKILL_DIR/bin/archify.mjs` z `ARCHIFY_UPDATE_CHECK_DISABLED=1` (umiejętność nie sprawdza wtedy aktualizacji w sieci):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Naprawa z ograniczeniem: zatrzymaj się, gdy specyfikacja przejdzie, gdy zadziała reguła zbieżności archify, po 3 próbach naprawy / 10 minutach (`/architecture`) lub 2 próbach / 5 minutach (`/explain`) albo gdy powtórzy się ta sama diagnostyka. Etykiety semantyczne nigdy nie są usuwane tylko po to, aby przejść kontrolę.
6. Połącz HTML obok artefaktu Markdown — nigdy go nie osadzaj.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

Tylko dla decyzji strukturalnych (granice, zależności, przepływ danych). Wynik obok artefaktu Markdown w `docs/decisions/` lub `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Opcjonalne: poproś o to w prompcie (`/explain 640 with archify`). Własny kontrakt objaśnienia (pojedynczy samodzielny plik, motywy oparte na zmiennych CSS) nie pozwala osadzić drugiego pełnego dokumentu HTML. Dlatego agent rozstrzyga nadrzędną umiejętność `archify` zgodnie z `diagram-engine.md`, tworzy `{date}-{slug}.archify.html` (+ `.archify.json`) z głównego diagramu `flow` lub `sequence` objaśnienia (najwyżej 2 próby / 5 minut) i łączy go zwykłą względną kotwicą. Brak umiejętności ani nieudany sidecar nigdy nie blokuje objaśnienia.

---

## Plakaty stosu (`stack-diagram`) {#stack-posters-stack-diagram}

Gdy diagram przedstawia stos technologiczny albo topologię infrastruktury, której węzłami są produkty dostawców (AWS, Vercel, Postgres, …), a Ty prosisz o logo, `/architecture` wybiera **ścieżkę stack**.

- Wczytywanie: jak opisano powyżej. Jeśli umiejętności nie da się wczytać, workflow wraca do ścieżki strukturalnej i to zgłasza.
- Wynik: `<artifact-stem>.stack.html` obok artefaktu Markdown, połączony w sekcji Diagram jako `Stack: …`. Blok Mermaid pozostaje SSOT.
- Tylko HTML. Pliki PNG i draw.io z nadrzędnej umiejętności oraz jej kontrola zrzutu ekranu wymagają Playwright + Chromium; oma nigdy ich nie instaluje ani nie uruchamia.
- Przesyłanie do galerii nadrzędnej umiejętności (`share.py`) jest pomijane, chyba że jawnie poprosisz o publikację.
- Ograniczenia: 2 próby budowania, łącznie 5 minut; akceptacją jest czyste uruchomienie `build.py`.

Napisz „archify” w prompcie, aby wymusić ścieżkę strukturalną, albo „stack-diagram” / „with logos”, aby wymusić ścieżkę stack.

---

## Tryby awarii {#failure-modes}

| Sytuacja | Wynik |
|---|---|
| Nie można rozstrzygnąć nadrzędnej umiejętności (offline, brak `bunx`, brak Node/Python) | Dostarczany jest Mermaid (albo właściwy HTML `/explain`), a przyczyna pominięcia lub błędu jest zgłaszana |
| `validate` w `archify` nigdy nie osiąga zbieżności | Dostarczony pozostaje Mermaid; ostatni `.archify.json` zostaje dla człowieka, a diagnostyka jest raportowana dosłownie |
| Brak Chrome dla `visual-check` | Raportowane jako `skipped`, nigdy jako przejście |
| `build.py` w `stack-diagram` zawodzi po 2 próbach lub 5 minutach | Dostarczony pozostaje Mermaid; źródło HTML zostaje obok, a ostatni błąd jest zgłaszany |

---

## Następne kroki {#next-steps}

- [Objaśnianie kodu](./code-explainer.md) — `/explain`, jego opcjonalny sidecar archify i ścieżka `Understand-Anything`
- [Workflow `/architecture`](../core-concepts/workflows.md#architecture) — ADR-y i przeglądy zawierające blok Mermaid
- Upstream archify: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- Upstream stack-diagram: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
