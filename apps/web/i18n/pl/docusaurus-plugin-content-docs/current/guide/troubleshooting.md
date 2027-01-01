---
title: "Przewodnik: rozwiązywanie problemów"
sidebar_label: Rozwiązywanie problemów
description: Diagnozuj awarie instalacji, konfiguracji, dostawcy, hooków, harmonogramu, ewaluacji i wyników agentów według objawu albo dokładnego komunikatu błędu, z kontrolami i poprawkami opartymi na źródłach.
---

# Rozwiązywanie problemów

Zacznij od diagnozy czytelnej maszynowo, uruchomionej z katalogu projektu albo katalogu instalacji:

```bash
oma doctor --json
```

Polecenie powinno zakończyć się JSON-em wskazującym ustalenia dotyczące instalacji, dostawcy, konfiguracji i integracji. Dodaj `--profile`, gdy problem dotyczy rozstrzygania modelu albo agenta. Zachowaj JSON przy zgłaszaniu problemu; zawiera wybrane ścieżki i kontrole, bez potrzeby formułowania przypuszczeń w opisie.

## Znajdź swój objaw {#find-your-symptom}

| Objaw | Przejdź do |
|---------|-------|
| OMA odczytuje niewłaściwą konfigurację albo aktualizacja zastąpiła twoje ustawienia | [CLI albo instalacja używa niewłaściwych plików](#the-cli-or-install-is-using-the-wrong-files) |
| `oma install` albo `oma update` nie może pobrać wydania | [Instalacja lub aktualizacja nie może pobrać wydania](#an-install-or-update-cannot-download-the-release) |
| CLI dostawcy albo model się nie uruchamia | [Dostawca nie uruchamia się](#a-vendor-does-not-start) |
| Hooki są zainstalowane, ale nic się nie dzieje | [Hooki są zainstalowane, ale nie działają](#hooks-are-installed-but-do-not-run) |
| Brakuje zaplanowanego zadania albo zakończyło się ono niepowodzeniem | [Harmonogramu brakuje albo nie został uruchomiony](#a-schedule-is-missing-or-did-not-run) |
| Ewaluacja albo optymalizacja umiejętności nie raportuje pokrycia | [Raport ewaluacji albo optymalizacji nie pokazuje pokrycia](#evaluation-or-optimization-reports-no-coverage) |
| Uruchomienia agenta nie da się zweryfikować, zakończyć ani wznowić | [Wyniku nie można zakończyć ani wznowić](#a-result-cannot-finish-or-resume) |
| CLI wypisało komunikat błędu | [Znajdź swój błąd](#find-your-error) |

## Znajdź swój błąd {#find-your-error}

Każdy z poniższych komunikatów jest wypisywany przez CLI. Dopasuj początek komunikatu.

| Komunikat | Przyczyna | Poprawka |
|---------|-------|-----|
| `Unknown plan task: <id>` | ID zadania (z `--task-id` albo domyślnie ID agenta) nie jest `id` zadania w `.agents/results/plan-<session>.json` | Przekaż `--task-id` z ID zadania z planu |
| `Plan is immutable after dispatch; ...` | Plan sesji zmienił się po pierwszym wysłaniu | Przywróć plan albo zapisz zmieniony plan pod nowym ID sesji (i nowym `lineage_id`, jeśli go ustawiasz) |
| `Task acceptance contract changed before dispatch` albo `Plan changed before dispatch` | Plan był edytowany w trakcie uruchamiania przebiegu | Spróbuj ponownie, gdy plan będzie stabilny |
| `Attempt limit reached for workflow lineage and logical goal` | Wyczerpano `max_attempts` planu (domyślnie 3, łącznie z pierwszą próbą) | Przejrzyj nieudane próby, zanim zaplanujesz kolejną |
| `Cannot verify a finished run; start a new run` | `oma agent verify` uruchomiono po zakończeniu przebiegu | Jeśli poprawiłeś tylko nieudane sprawdzenie, uruchom `oma agent resume SESSION_ID --no-agents`. W przeciwnym razie rozpocznij nowy przebieg za pomocą `oma agent begin` |
| `Choose a command, --required, or --affected` | `oma agent verify` nie otrzymało trybu weryfikacji albo otrzymało więcej niż jeden | Użyj dokładnie jednego z `--required`, `--affected PATH...` albo `-- <argv>` |
| `No complete test selection for affected paths: ...` | Graf nie ma pełnego wyboru testów dla tych ścieżek | Użyj `--required` |
| `The spawning parent finalizes managed runs; write the claim file instead` | `oma agent finish` wywołano dla przebiegu uruchomionego przez `oma agent spawn` | Zapisz zgłoszenie we wstrzykniętej ścieżce; rodzic finalizuje przebieg |
| `<file> is not the claim of run <id> ...` | Plik zgłoszenia został zapisany przed rozpoczęciem uruchomienia albo jest `claimPath` innego uruchomienia; uruchomienie pozostaje otwarte | Zapisz zgłoszenie w `claimPath` tego uruchomienia i uruchom ponownie `oma agent finish` |
| `A recheck is due, because ...` | Przypięte sprawdzenie jeszcze nie działało, nie powiodło się wyłącznie w sesji agenta, od jego uruchomienia zmieniły się pliki albo zadanie, od którego to zależy, ma nowy wynik | Uruchom `oma agent resume SESSION_ID --no-agents`, aby uruchomić sprawdzenia bez uruchamiania agentów, albo `oma agent resume SESSION_ID` |
| `The last run is failed: <check> failed with exit code <n> ...` | Przypięte sprawdzenie nie powiodło się i od tamtej pory nic się nie zmieniło | Popraw pliki i uruchom `oma agent resume SESSION_ID --no-agents`. Jeśli przyczyną była piaskownica, wygasłe logowanie albo niedostępna usługa, usuń tę przyczynę i uruchom to samo polecenie z `--rerun-failed` |
| `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed ...` | Sprawdzenia przechodzą, ale dostarczony plik (`artifacts`) zmienił się od zgłoszenia i żadne późniejsze zgłoszenie nie wymienia go w obecnym stanie | Uruchom polecenie `oma agent restore` z powodu z `--dry-run`, aby zobaczyć różnicę, a potem bez `--dry-run`, aby przywrócić zgłoszony plik, albo zgłoś nową zawartość w nowym uruchomieniu |
| `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold ...` | Sprawdzenia przechodzą, ale w zgłoszeniu brakuje wymaganej decyzji, pola lub dostarczonego pliku | Rozpocznij jedno nowe uruchomienie z poprawionym zgłoszeniem |
| `Nobody has checked this: ...` | Sprawdzenie było należne, ale OMA go nie uruchomiło: z powodu `--no-recheck`, innego uruchomienia pracującego w tym samym katalogu albo przerwania ponownego sprawdzenia | Uruchom `oma agent resume SESSION_ID --no-agents`, gdy żadne inne uruchomienie nie pracuje w tym katalogu |
| `Resume requires a session plan with task contracts` | Sesja nie ma pliku planu | Wznawianie działa tylko dla sesji opartych na planie; zamiast tego uruchom zadanie ponownie |
| `A resume coordinator already owns this session` | Działa inne `oma agent resume` dla tej sesji albo jego dzierżawa pochodzi z innego hosta | Poczekaj, aż drugie wznowienie się zakończy; dzierżawa pozostawiona przez martwy proces na tym samym hoście jest odzyskiwana automatycznie |
| `No graph-backed context found for <agent>` | Dla tego agenta nie istnieje kontekst grafu | Popraw definicję zadania albo kontynuuj udokumentowaną w projekcie natywną ścieżką wyszukiwania |
| `Invalid DASHBOARD_PORT: ...` | `DASHBOARD_PORT` nie jest liczbą całkowitą od 1 do 65535 | Ustaw poprawny port albo usuń zmienną, aby użyć 9847 |
| `Removed option <old>. Use <new>.` | Polecenie użyło usuniętej pisowni flagi | Użyj flagi wskazanej w komunikacie |
| `Unknown command: ... Use oma --help.` | Ścieżka polecenia została usunięta albo przemianowana | Uruchom `oma --help` albo `oma describe`, aby poznać aktualne ścieżki |
| `Git wrote <path> as a text file instead of a link ...` | Bez trybu dewelopera Git dla Windows nie tworzy dowiązań (`core.symlinks` jest wyłączone). Zapisuje zamiast nich mały plik tekstowy ze ścieżką, więc dostawca niczego tam nie znajduje. OMA zostawia ten plik bez zmian, bo cokolwiek innego w tym miejscu trafiłoby do commita zamiast dowiązania | Włącz tryb dewelopera w ustawieniach Windows, a potem uruchom polecenia z komunikatu. Drugie polecenie cofa też to, co ktoś zapisał w tych plikach, więc najpierw zachowaj to w innym miejscu. Jeśli Git wypisuje `unable to create symlink`, tryb dewelopera jest nadal wyłączony: uruchom `git config core.symlinks false` i odtwórz brakujące pliki przez `git checkout`. Jeśli starsza wersja OMA dopisała `@AGENTS.md` do takiego `CLAUDE.md`, przywróci go `git checkout -- CLAUDE.md` |
| `oma agent spawn` kończy się kodem 3 | Dostawca zakończył się kodem 0, ale przebieg nie zakończył się stanem `completed` | Przeczytaj `unresolved` w rekordzie uruchomienia; zobacz [Wyniki agentów i wznawianie](./agent-results-and-resume.md) |

## CLI albo instalacja używa niewłaściwych plików {#the-cli-or-install-is-using-the-wrong-files}

Sprawdź jawnie kontekst:

```bash
oma doctor --json
oma doctor --profile
```

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| Ustawienie jest ignorowane albo wygrywa globalna wartość domyślna | Polecenia odczytują globalne wartości domyślne z `$OMA_HOME/.agents/` (domyślnie `~/.oma/.agents/`), następnie najbliższą współdzieloną konfigurację projektu i jedną lokalną nakładkę. Różne nadrzędne katalogi główne projektów nie są scalane | Sprawdź, które ścieżki konfiguracji wybrał `oma doctor --json`, i edytuj plik, który jest faktycznie odczytywany |
| OMA zatrzymuje się podczas wczytywania konfiguracji | Nieprawidłowy plik lokalny przerywa wczytywanie konfiguracji. | Popraw lub usuń `oma-config.local.yaml`. |
| Konfiguracja użytkownika została zastąpiona po aktualizacji | Aktualizację uruchomiono z `--force`. Zwykłe aktualizacje zachowują konfigurację należącą do użytkownika; tryb wymuszony może ją zastąpić | Zaktualizuj bez `--force`, a następnie sprawdź konfigurację i wygenerowane ścieżki |
| `oma doctor` ostrzega o `timezone: Asia/Seoul` | Starsze szablony dostarczały `Asia/Seoul` jako domyślną strefę czasową, a Twój system używa innej | Usuń wiersz `timezone`, aby używać strefy czasowej systemu. Aby zachować `Asia/Seoul`, ustaw ją w konfiguracji lokalnej (`oma-config.local.yaml`) |

Kolejność plików opisuje [Konfiguracja referencyjna](/docs/guide/configuration-reference). Po aktualizacji sprawdź konfigurację i wygenerowane ścieżki:

```bash
oma update --ci
oma doctor --json
```

`oma update --ci` utrzymuje uruchomienie bez interakcji.

## Instalacja lub aktualizacja nie może pobrać wydania {#an-install-or-update-cannot-download-the-release}

<!-- oma-docs:ignore-start -->
`oma install`, `oma update` oraz naprawa wykonywana przez `oma doctor` pobierają wydanie odpowiadające uruchomionemu CLI: `oma` 25.9.0 instaluje zasoby `cli-v25.9.0`, więc `bunx oh-my-agent@25.9.0 update` przypina projekt do tego wydania. Jedynym źródłem jest zasób `agent-skills.tar.gz` z wydania GitHub `cli-v<version>`, sprawdzany względem jego pliku `.sha256`. Wydanie bez tego zasobu, niezgodność sumy kontrolnej albo payload, którego `.agents/skills/_version.json` wskazuje inną wersję, zatrzymuje uruchomienie; archiwum źródłowe tagu nigdy nie jest instalowane, ponieważ nie jest dla niego publikowana suma kontrolna.
<!-- oma-docs:ignore-end -->

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| Pobieranie kończy się niepowodzeniem tuż po wydaniu | Zasoby wydania nadal są publikowane albo wydanie zostało otagowane, ale nie opublikowane | Poczekaj kilka minut i spróbuj ponownie albo uruchom opublikowaną wersję wskazaną w błędzie (`npx oh-my-agent@<version> update`) |
| `oma update` zgłasza, że zasoby są aktualne, choć istnieje nowsze wydanie | Zasoby podążają za wersją CLI | Zaktualizuj CLI, a potem ponownie uruchom `oma update`. Globalne CLI aktualizuje się samo na końcu `oma update` i prosi o drugie uruchomienie |
| `oma update` ostrzega, że zainstalowane zasoby są nowsze niż CLI | Starsze CLI zastępuje nowsze zasoby zasobami własnej wersji | Przerwij uruchomienie i wykonaj polecenie podane w komunikacie, aby użyć nowszego CLI |
| Potrzebujesz niewydanej zawartości z `main` | Wydania instalują tylko otagowaną zawartość | Włącz to dla jednego uruchomienia za pomocą `OMA_UPDATE_CHANNEL=main oma update` |

```bash
OMA_UPDATE_CHANNEL=main oma update
```

Uruchomienie wypisuje ostrzeżenie: zawartość gałęzi main nie jest ani otagowanym wydaniem, ani zweryfikowana sumą kontrolną.

## Dostawca nie uruchamia się {#a-vendor-does-not-start}

Uruchom własną kontrolę uwierzytelnienia dostawcy, a następnie sprawdź rozstrzygnięty profil OMA:

```bash
oma doctor --profile
oma agent spawn AGENT "print the resolved runtime and stop" SESSION --read-only
```

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| CLI dostawcy nie jest uwierzytelnione | Sesja dostawcy wygasła albo nigdy nie została skonfigurowana | Uwierzytelnij się ponownie dokładnym poleceniem dostawcy wskazanym przez `oma doctor` |
| Nadpisanie modelu jest odrzucane | Nadpisanie nie ma formy `owner/model` akceptowanej przez schemat albo jego dostawca nie obsługuje wybranego transportu CLI | Użyj formy `owner/model` z dostawcą, który obsługuje ten transport |
| `model_preset: free` nie może połączyć się z bramą | Rozstrzygnięty URL bramy albo model jest błędny albo skonfigurowana zmienna środowiskowa klucza API jest pusta | Sprawdź URL bramy i model za pomocą `oma doctor --profile`, a następnie ustaw klucz w zmiennej środowiskowej |
| Dziecko kończy się bez artefaktu wyniku | Dziecko nie zapisało zgłoszenia we wstrzykniętej ścieżce | Sprawdź katalog uruchomienia i status rodzica (zobacz niżej) |
| W samodzielnie uruchomionej sesji Codex agent nie może zapisać raportu albo Codex pyta za każdym razem | Codex utrzymuje `.agents` w trybie tylko do odczytu | Dodaj ustawienie ze strony [Uprawnienia Codex](./codex-permissions.md) |

Jeśli pominiesz mapę `free`, wartości domyślne to `http://127.0.0.1:31415/v1`, `FREELLM_API_KEY` i model `auto`; nigdy nie umieszczaj samego klucza API w YAML.

Uruchomione dziecko otrzymuje tożsamość uruchomienia i instrukcje dotyczące wyniku, zapisuje zgłoszenie we wstrzykniętej ścieżce i raportuje swoje artefakty; rodzic finalizuje zarządzane pokwitowanie po zapisaniu kodu wyjścia. Dzieci tylko do odczytu zwracają `OMA_RESULT_JSON: ...`; ta linia jest zapisywana jako inspekcja i nie spełnia wymogu wykonywalnej weryfikacji.

## Hooki są zainstalowane, ale nie działają {#hooks-are-installed-but-do-not-run}

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| Codex nie uruchamia hooków OMA | Hooki nie są jeszcze zaufane: to pierwsza instalacja albo aktualizacja zmieniła ciąg polecenia hooka | Sprawdź `.codex/hooks.json`, a następnie uruchom `/hooks` wewnątrz Codex |

```bash
test -f .codex/hooks.json
codex
# inside Codex: /hooks
```

Podprocesy Codex uruchamiane przez OMA przekazują flagę obejścia dla własnego zarządzanego wywołania; nie oznacza to zaufania hookowi w sesji Codex uruchomionej samodzielnie. Zobacz [Zaufanie hookom Codex](/docs/guide/codex-hook-trust).

## Harmonogramu brakuje albo nie został uruchomiony {#a-schedule-is-missing-or-did-not-run}

Sprawdź manifest i stan harmonogramu. Pierwsze dwa polecenia są tylko do odczytu; ostatnie dwa zmieniają stan:

```bash
oma schedule list                 # read-only: synced, stale, missing-in-os, orphan-in-os
oma schedule inspect SCHEDULE_ID  # read-only: one manifest entry
oma schedule sync                 # writes: registers missing jobs and rewrites stale ones
oma schedule run SCHEDULE_ID      # executes the job now (normally invoked by the OS scheduler)
```

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| `schedule list` pokazuje `missing-in-os` albo `stale` | Rejestracji w systemie operacyjnym brakuje albo jest nieaktualna | `oma schedule sync` |
| Log uruchomienia pokazuje `Unknown command: schedule:run` | Rejestracja powstała przed zmianą nazwy polecenia | `oma update` synchronizuje ją ponownie automatycznie; `oma schedule sync` również ją przepisuje |
| `schedule list` pokazuje `orphan-in-os` | Zadanie systemu operacyjnego nie ma wpisu w manifeście | `oma schedule sync --prune`, tylko gdy osierocone zadania powinny zostać usunięte |
| Utworzony harmonogram nigdy się nie zarejestrował | Utworzono go z `--dry-run`, które tylko pokazuje podgląd | Utwórz go ponownie bez `--dry-run` |
| Cykliczny interwał nie został zarejestrowany | Interwał wymaga zaokrąglenia | Przejrzyj podgląd, a następnie zaakceptuj zaokrąglenie przez `--accept-rounded` |
| Zadanie zostało uruchomione, ale się nie powiodło | Dostawca zakończył się niezerowym kodem albo log zawiera `re-auth required` | Sprawdź log uruchomienia w `~/.oma/schedule/runs/<id>/` i ponownie uwierzytelnij dostawcę |

## Raport ewaluacji albo optymalizacji nie pokazuje pokrycia {#evaluation-or-optimization-reports-no-coverage}

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| Ewaluacja albo optymalizacja umiejętności nie raportuje pokrycia | W `.agents/eval/<skill>/` jest mniej niż pięć fixture’ów | Dodawaj fixture’y, aż będzie ich co najmniej pięć |
| Tryb mock odrzuca nagrane rollouty | Pochodzenie nagranego rolloutu nie pasuje do bieżącej umiejętności i skrótów fixture’ów | Nagraj ponownie w trybie live; nie kopiuj starego pliku `_rollouts` do nowego katalogu umiejętności i nie traktuj go jako bieżącego dowodu |
| `--apply` odmawia zapisu | `--apply` wymaga ścisłego dodatniego wyniku walidacji oraz przechodzącego podziału testów należącego do runnera | Zachowaj domyślne `--dry-run` podczas przeglądania proponowanego diffu i najpierw napraw nieudaną walidację |

Umiejętność należąca do OMA zmieniona przez `--apply` może zostać nadpisana przez późniejsze `oma update`.

## Wyniku nie można zakończyć ani wznowić {#a-result-cannot-finish-or-resume}

Sprawdź pliki uruchomień i planu:

```bash
ls ~/.oma/u/*/projects/*/agent-runs/
oma agent resume SESSION_ID --dry-run
```

| Objaw | Przyczyna | Poprawka |
|---------|-------|-----|
| Zakończone zgłoszenie zostaje odrzucone albo zdegradowane | Nieudane sprawdzenie na obecnych plikach, wpis w `unresolved`, brakująca wymagana decyzja, brakujące artefakty albo zmieniony kontrakt zadania | Po nieudanym sprawdzeniu popraw pliki i uruchom `oma agent resume SESSION_ID --no-agents`. Zakończone uruchomienie zachowuje swoje zgłoszenie: dla rozwiązanego otwartego punktu, brakującej decyzji lub brakującego artefaktu rozpocznij nowe uruchomienie z poprawionym zgłoszeniem. Uwagi, które nie blokują ukończenia, wpisuj w `notes`, nie w `unresolved` |
| Wznowienie pozostawia zadanie w stanie `blocked` | Automatyczne ponowienie nie może wystartować (wymaga `retry_policy: "safe"`, odtwarzalnego promptu i pozostałych prób), zależność jest zablokowana, nieudana lub uruchomiona, nieukończone zadanie zmieniło plik dostarczony przez to zadanie, albo sprawdzenia przechodzą, lecz dostarczony plik lub zgłoszenie nie (`WORKFLOW_EVIDENCE_FAILURE`) | Przeczytaj przyczynę w raporcie dry-run i znajdź ją w sekcji [Gdy zadanie nie zostało zaakceptowane](./agent-results-and-resume.md#when-a-task-is-not-accepted). W przypadku zamrożonego planu bez `retry_policy: "safe"` uruchom zadanie ponownie ręcznie albo rozpocznij nową sesję |
| Wznowienie nie ponawia zadania | Aktywny proces albo przerwana natywna próba bez jasnego wyniku częściowego lub nieudanego zostaje pozostawiona bez zmian, aby zapobiec zduplikowanej pracy | Poczekaj na aktywny proces albo najpierw sfinalizuj natywną próbę |

Pełny cykl życia opisuje strona [Wyniki agentów i wznawianie](./agent-results-and-resume.md).

## Poproś o pomoc {#ask-for-help}

Prosząc o pomoc, dołącz odpowiedni wynik `oma doctor --json`, polecenie, ID sesji/uruchomienia i nierozwiązany komunikat. Nie dołączaj poświadczeń ani zawartości plików zawierających sekrety. Zgłoś problem na [github.com/first-fluke/oh-my-agent/issues](https://github.com/first-fluke/oh-my-agent/issues).

## Zobacz także {#see-also}

- [Korzystanie z OMA](./usage.md#troubleshooting): problemy z konfiguracją, takie jak brakujące umiejętności, CLI i konflikty przestrzeni roboczej
- [Wyniki agentów i wznawianie](./agent-results-and-resume.md): rekordy uruchomień, zgłoszenia i odzyskiwanie
- [Słownik](../getting-started/glossary.md): terminy takie jak [rekord uruchomienia i zgłoszenie](../getting-started/glossary.md#run-record-and-claim)
