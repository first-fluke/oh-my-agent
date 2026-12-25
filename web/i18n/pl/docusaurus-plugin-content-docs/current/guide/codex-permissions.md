---
title: "Przewodnik: uprawnienia Codex"
sidebar_label: Uprawnienia Codex
description: Dlaczego agenci nie mogą zapisać raportów w samodzielnie uruchomionej sesji Codex, które ustawienie na to pozwala i co jeszcze ono zmienia.
---

# Przewodnik: uprawnienia Codex

Agent zapisuje raport w `.agents/results`, a notatki i blokady w `.agents/state`. Codex utrzymuje `.agents` w trybie tylko do odczytu. W sesji Codex uruchomionej samodzielnie te dwa foldery otwiera tylko ustawienie w konfiguracji Codex użytkownika. oh-my-agent nie zapisuje tego ustawienia, ponieważ daje ono Codex więcej uprawnień w każdym projekcie.

Agenci uruchamiani przez oh-my-agent, na przykład przez `oma agent spawn`, nie potrzebują ustawienia: oh-my-agent otwiera oba foldery dla każdego z nich.

---

## Co chroni Codex

W zaufanym projekcie agenci mogą zmieniać projekt i foldery tymczasowe, a ich polecenia nie mają dostępu do sieci. `.agents`, `.codex`, `.git` i `.aws` pozostają tylko do odczytu wraz z całą zawartością. Dokumentacja Codex opisuje to w części [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Bez tego ustawienia zapis raportu przez agenta przebiega tak:

| Sesja Codex | Wynik |
|:------------|:------|
| Interaktywna | Codex pyta o zgodę, zanim agent zmieni tam plik. Polecenie powłoki, które tam zapisuje, zostaje odrzucone |
| Bez pytań: `codex exec` albo `approval_policy = "never"` | Zapis się nie udaje, a raport znajduje się tylko w odpowiedzi agenta |

---

## Ustawienie

Dodaj te wiersze do `~/.codex/config.toml` albo do `$CODEX_HOME/config.toml`, jeśli zmienna `CODEX_HOME` jest ustawiona. `default_permissions` musi znajdować się nad pierwszą sekcją `[table]` w pliku.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

Od następnej sesji agenci zapisują w obu folderach bez pytania. Reszta `.agents` pozostaje tylko do odczytu, podobnie jak `.codex`, `.git` i `.aws`. Polecenia nadal nie mają dostępu do sieci.

Te wiersze to [profil uprawnień](https://learn.chatgpt.com/docs/permissions). Codex oznacza profile jako wersję beta: mogą się zmienić.

---

## Co jeszcze zmienia to ustawienie

Ustawienie obowiązuje w każdym projekcie, nie tylko w projektach z oh-my-agent:

- **Projekty bez decyzji o zaufaniu.** Bez ustawienia Codex utrzymuje taki projekt w trybie tylko do odczytu. Z ustawieniem agenci mogą zmieniać cały projekt i foldery tymczasowe z wyjątkiem folderów chronionych. Interaktywny Codex najpierw pyta, czy ufasz folderowi. `codex exec` nie pyta.
- **Projekty oznaczone jako `trust_level = "untrusted"`.** Codex nadal pyta przed każdym poleceniem. Dozwolone polecenie może wtedy zapisywać także w tych dwóch folderach.
- **Starsze ustawienia piaskownicy.** Codex używa albo profilu, albo starszych ustawień, nigdy obu naraz. Usuń `sandbox_mode` i `[sandbox_workspace_write]` z pliku użytkownika, a własne foldery i dostęp do sieci przenieś do profilu:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Gdy ustawienie nie działa

- **Projekt wybiera starszą piaskownicę.** `sandbox_mode` w pliku `.codex/config.toml` zaufanego projektu wyłącza profil, podobnie jak `--sandbox` w wierszu poleceń.
- **Na Linuksie brakuje folderu.** Codex otwiera tam folder tylko wtedy, gdy istnieje on przed startem polecenia. `oma install`, `oma update` i `oma link` tworzą oba foldery w projekcie. Git je ignoruje, więc po świeżym klonowaniu uruchom `oma link`. Przy samej instalacji globalnej utwórz je samodzielnie: `mkdir -p .agents/results .agents/state`.

`oma doctor` pokazuje wskazówkę, dopóki projekt używa Codex, a oba foldery nie są otwarte. Wskazówka nie zmienia wyniku polecenia.

## Zobacz także

- [Zaufanie hookom Codex](./codex-hook-trust.md): druga zgoda, której Codex wymaga od użytkownika
- [Wyniki i wznawianie](./agent-results-and-resume.md): co agenci zapisują w tych dwóch folderach
