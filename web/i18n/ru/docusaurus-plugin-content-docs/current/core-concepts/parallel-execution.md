---
title: Параллельное выполнение
description: Параллельный запуск нескольких ролей dispatch OMA с актуальным синтаксисом CLI, файлами задач, инлайн-режимом, изоляцией рабочих пространств, определением модели и вендора, мониторингом, ID сессий и паттернами восстановления.
---

# Параллельное выполнение

oh-my-agent параллельно запускает нескольких специализированных агентов. Например, бэкенд-, фронтенд- и мобильные агенты могут работать над разными частями приложения, пока оркестратор координирует их через сохраняемое состояние запусков и квитанции.

---

## oma agent spawn: запуск одного агента {#agentspawn-single-agent-spawning}

### Базовый синтаксис {#basic-syntax}

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Параметры

| Параметр | Обязательный | Описание |
|----------|--------|---------------|
| `agent-id` | Да | Каноническая роль dispatch: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` или `explore` |
| `prompt` | Да | Описание задачи (строка в кавычках или путь к файлу промпта) |
| `session-id` | Да | Группирует агентов, работающих над одной фичей. Формат: `YYYYMMDD-HHmmss` или любая уникальная строка |
| `options` | Нет | См. таблицу опций ниже |

### Опции

| Флаг | Сокращение | Описание |
|------|-------|--------|
| `--workspace <path>` | `-w` | Рабочая директория агента. Агенты модифицируют файлы только в этой директории |
| `--vendor <vendor>` | | Переопределение CLI-вендора для этого запуска (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` или `pi`) |
| `--resumed-from <run-id>` | | Связывает повторный запуск с предыдущим запуском, подтверждённым evidence |
| `--fallback-vendors <vendors>` | | Упорядоченные fallback-вендоры через запятую, если основной запуск невозможен |
| `--task-id <id>` | | Привязывает запуск к ID задачи из плана сессии |
| `--isolation <mode>` | | `worktree` создаёт новый git worktree во временном каталоге OMA; он остаётся с незакоммиченными изменениями агента, чтобы их можно было просмотреть, закоммитить и слить или отбросить |
| `--read-only` | | Для ревьюера: агент не изменяет ни одного файла, а его ответ сохраняется как отчёт. |
| `--edit-only` | | Разрешает правку файлов и ничего больше. Агент не запускает команды, поэтому проверки выполняет родительский процесс. Вендор без такого режима отклоняет запуск. |
| `--model-id <id>` | | Запускает указанную модель в том написании, которого ждёт целевой CLI. Заменяет настроенный план для этого запуска, включая effort и маршрут провайдера. |

`--read-only`, `--edit-only` и отсутствие обоих флагов образуют три уровня прав запуска. Без обоих флагов агент работает с флагом автоматического подтверждения вендора.

| Вендор | `--edit-only` передаёт | Эффект |
|--------|------------------------|--------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Правки применяются; оболочка недоступна |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Правки применяются; оболочка отклоняется |
| Antigravity | `--mode accept-edits` | Правки применяются; оболочка отклоняется |
| Qwen Code | `--approval-mode auto-edit` | Правки применяются; оболочка недоступна. Qwen сбрасывает режим в папке, которой не доверяет |
| Kiro | `--trust-tools=fs_read,fs_write` | Правки применяются; оболочка отклоняется |
| Codex | `--sandbox workspace-write` | У Codex нет правила на уровне инструментов: оболочка работает в песочнице, запись ограничена рабочим пространством, а сеть отключена |
| pi | `--exclude-tools bash,powershell` | Инструменты оболочки удаляются |
| Cursor, OpenCode, Kilo, Kimi | (нет) | Отклоняется, если `vendors.<id>.edit_only_flag` не задаёт ограничение |

Первые шесть строк проверены на установленных CLI 2026-11-16 (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor отклоняется, потому что его инструмент оболочки запускался без `--force`, как с `--sandbox enabled`, так и без него. Собственные правила разрешения пользователя у вендора по-прежнему действуют поверх этих флагов.

### Примеры

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## Параллельный запуск через фоновые процессы {#parallel-spawning-with-background-processes}

Чтобы запустить нескольких агентов одновременно, используйте фоновые процессы shell:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

Символ `&` запускает каждый процесс в фоне, а `wait` блокирует shell до завершения всех фоновых процессов.

### Паттерн с рабочими пространствами {#workspace-aware-pattern}

Всегда назначайте отдельные рабочие пространства при параллельном запуске, чтобы избежать конфликтов файлов:

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch: одна сессия на элемент списка {#agentbatch-worklist}

Используйте пакетный режим, когда много элементов имеют одинаковую форму, например файлы для перевода или модули для миграции. Элемент считается готовым, когда это подтверждает команда, а не агент.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` — файл с одним элементом на строку (`-` читает stdin). Пустые строки и комментарии `#` пропускаются, дубликаты удаляются.
- `--check` — команда, которая завершается с кодом 0, когда элемент готов. `{item}` подставляется вместо элемента в каждом аргументе; команда выполняется без оболочки.
- `<prompt-template>` — файл, содержащий `{item}`. Каждая сессия получает заполненный шаблон, команду проверки и текущий вывод проверки.

Пакет сначала запускает проверку для каждого элемента и пропускает те, что уже проходят. Каждый оставшийся элемент получает одну сессию агента на попытку, а родительский процесс снова запускает проверку после сессии. Успешный выход агента сам по себе не засчитывается: решает только проверка. Повторный запуск той же команды продолжает пакет, потому что проверка определяет, что осталось.

| Флаг | Описание |
|------|----------|
| `--vendor <vendor>` | CLI-вендор для всех элементов |
| `--fallback-vendors <vendors>` | Вендоры для последовательного переключения, если текущий продолжает падать |
| `--model-id <id>` | Модель для основного вендора; резервные вендоры используют собственную конфигурацию |
| `--edit-only` | Разрешить правку файлов и ничего больше |
| `--concurrency <count>` | Число одновременных сессий (по умолчанию 3) |
| `--max-attempts <count>` | Число сессий на элемент до отметки об ошибке (по умолчанию 2) |
| `--dry-run` | Выполнить проверки и показать, что было бы запущено |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | То же значение, что у `oma agent spawn` |

Сбой вендора — это запуск, завершившийся с кодом, отличным от 0 и 3, что означает ошибку самого CLI вендора (квота, авторизация, аварийное завершение). Он не расходует попытку. После двух сбоев вендора подряд пакет переходит к следующему резервному вендору; если их не осталось, он останавливается и помечает оставшиеся элементы как `not-run`, чтобы исчерпанный вендор не получал остаток списка.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

Отчёт записывается в `.agents/results/batch-<timestamp>/report.json` с одной записью на элемент: `already-passing`, `fixed`, `failed` или `not-run`. Команда завершается с кодом 1, если хотя бы один элемент имеет статус `failed` или `not-run`.

---

## Мульти-CLI конфигурация {#multi-cli-configuration}

oh-my-agent направляет каждого агента в подходящий CLI через `model_preset` в `.agents/oma-config.yaml`. Выберите встроенный пресет для своего вендора и при необходимости переопределите отдельных агентов.

### Пример конфигурации {#configuration-example}

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Встроенные пресеты: `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` и `mixed`. Подробности — [Модели по агентам](../guide/per-agent-models.md).

### Определение вендора {#vendor-resolution}

Когда `oma agent spawn` определяет, какой CLI использовать:

| Приоритет | Источник | Пример |
|----------|--------|---------|
| 1 (высший) | флаг `--vendor` | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | переопределение `agents:` в `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | значения агента из активного `model_preset` | поиск роли агента в пресете |

Флаг `--vendor` всегда побеждает. Если флага нет, система смотрит переопределения `agents:`, затем значения пресета, затем настроенный fallback CLI. При `model_preset: auto` модель определяется нативными настройками текущего runtime.

---

## Внутри Orca {#inside-orca}

Внутри [Orca](https://github.com/stablyai/orca) oma сохраняет содержание запуска (роли, планы, правила ревью и judge, квитанции с доказательствами), а Orca запускает воркеров. Сессия считается сессией Orca, если в её окружении есть `ORCA_CLI_COMMAND` или `ORCA_TERMINAL_HANDLE`; Orca задаёт их для каждого запускаемого агента. Ни один ключ конфигурации oma этот путь не выбирает.

| Что | Вне Orca | Внутри Orca |
|---|---|---|
| Dispatch | Нативный субагент, если вендор совпадает, иначе `oma agent spawn` | Каждый агент — воркер Orca: `orca orchestration worker-start --agent <vendor>`, с `--model` и `--effort`, если конфигурация закрепляет модель. Роль может выполнять любой вендор, установленный в Orca |
| Состояние задач | Файлы `task-board-*.md` и `progress-*.md` | Задачи Orca, созданные через `orca orchestration task-create --deps` |
| Ожидание | Уведомления о завершении либо опрос `oma agent status` и файлов прогресса | Координатор завершает ход; Orca будит его, когда воркер отправляет `worker_done` или задаёт вопрос. Без опроса |
| Преждевременная остановка | Stop-хук возвращает постоянный рабочий процесс к работе | Stop-хук не вмешивается, потому что не видит воркеров. Если координатор остановился слишком рано, скажите ему продолжать |
| Доказательства | Квитанции `oma agent begin`/`verify`/`finish` | Без изменений. Каждый воркер сам выполняет эти команды, а квитанция фиксирует вендора воркера |
| Ревьюеры только для чтения | `oma agent spawn --read-only` | Только инструкцией: в спецификации воркера сказано «do not edit files» |
| Лимиты стоимости и времени | `session.quota_cap`, `session.execution` | Не применяются. Оба учитывают только запуски `oma agent spawn` |
| Расписания | `oma schedule` | `orca automations`; `oma schedule` выводит подсказку, которая туда указывает |

Два случая внутри Orca остаются на `oma agent spawn`: рабочие списки `oma agent batch` и агенты под `model_preset: free`, потому что маршрутизация FreeLLMAPI есть только в пути spawn.

Агент читает процедуру работы с воркерами из `orca skills get orchestration` во время выполнения, поэтому следует установленной версии Orca. Само правило находится в `.agents/skills/_shared/core/dispatch.md`.

---

## Вендор-специфичные методы запуска {#vendor-specific-spawn-methods}

Механизм запуска зависит от IDE/CLI:

| Вендор | Как запускаются | Обработка результатов |
|--------|----------------|----------------------|
| **Claude Code** | Задачи того же вендора используют Agent tool с `.claude/agents/{name}.md`; межвендорные задачи переходят к `oma agent spawn` | Уведомление для каждого агента |
| **Codex CLI** | Задачи того же вендора используют нативных custom agents из `.codex/agents/{name}.toml`; межвендорные задачи переходят к `oma agent spawn` | Вывод JSON |
| **Antigravity CLI/IDE** | `oma agent spawn` через runtime `agy`; нативные пользовательские субагенты не требуются | Сохраняемая квитанция и опрос файла результата |
| **Cursor** | Использует сгенерированную интеграцию Cursor, если доступна; иначе `oma agent spawn` | Опрос файла результата |
| **OpenCode / pi** | Использует встроенный extension bridge, когда выбран; межвендорная работа выполняется через `oma agent spawn` | Опрос файла результата |
| **CLI Fallback** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Опрос результатов, подтверждённых evidence |

В Claude Code рабочий процесс напрямую использует инструмент `Agent`:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Несколько вызовов `Agent` в одном сообщении выполняются действительно параллельно, без последовательного ожидания.

То же правило dispatch применяется между вендорами:

1. Разрешите `target_vendor_for_agent` из `.agents/oma-config.yaml`
2. Если он совпадает с вендором текущего runtime, используйте нативный файл агента этого вендора
3. Если не совпадает, для этого агента используйте только `oma agent spawn`

---

## Мониторинг агентов {#monitoring-agents}

### Проверка статуса отдельного агента {#checking-individual-agent-status}

```bash
oma agent status <session-id> <agent-id>
```

Выводит `{agent-id}:{status}`, например `backend:running`.

---

## Стратегия ID сессий {#session-id-strategy}

ID сессий группируют агентов, работающих над одной фичей. Рекомендации:

- **Одна сессия на фичу:** Все агенты, работающие над «аутентификацией пользователей», делят `session-auth-01`
- **Формат:** Используйте описательные ID: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **Автогенерация:** `/work` использует `sid` хука, а без хука — ID в формате `YYYYMMDD-HHmmss`
- **Повторное использование при итерациях:** Используйте тот же ID сессии при повторном запуске агентов с уточнениями

ID сессии определяет:
- какие run-scoped файлы памяти агенты читают и записывают (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- как группируются результаты в итоговом отчёте

---

## Советы по параллельному выполнению {#tips-for-parallel-execution}

### Делайте {#do}

1. **Сначала зафиксируйте API-контракты.** Запустите `/plan` до запуска агентов реализации, чтобы фронтенд- и бэкенд-агенты согласовали эндпоинты, схемы запросов и ответов и форматы ошибок.

2. **Используйте один ID сессии на фичу.** Так результаты агентов остаются сгруппированными.

3. **Назначайте отдельные рабочие пространства.** Всегда используйте `-w` для изоляции агентов:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Активно отслеживайте работу.** Проверяйте `oma agent status`, чтобы рано замечать проблемы. Сбойный агент тратит ходы впустую, если его вовремя не заметить.

5. **Запускайте QA после реализации.** Запускайте QA-агента последовательно, после завершения всех агентов реализации:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Итерируйте через перезапуски.** Если результат агента нужно доработать, перезапустите его с исходной задачей и контекстом коррекции. Не начинайте новую сессию.

7. **Начинайте с `/oma-mode`, если сомневаетесь.** Он выбирает маршрут по вашей цели. Выбирайте `/work`, когда нужен процесс под руководством PM с одним проходом QA по всему результату.

### Не делайте {#do-not}

1. **Не позволяйте двум агентам менять одни и те же файлы.** Они перезаписывают работу друг друга. Дайте каждому агенту свои файлы или отдельный worktree: `--isolation worktree` для одного запуска, [`oma run worktrees` и `oma run merge`](../cli-interfaces/commands.md#run-worktrees) для задач плана.

2. **Не запускайте больше 3 агентов одновременно.** Больше одновременных агентов не всегда означает более быстрый результат. Каждому агенту нужны память и ресурсы CPU. Значение по умолчанию 3 подобрано для большинства систем.

3. **Не пропускайте этап планирования.** Запуск агентов без плана приводит к несогласованным реализациям, когда фронтенд строится под одну форму API, а бэкенд — под другую.

4. **Не игнорируйте проваленных агентов.** Работа проваленного агента не завершена. Найдите причину сбоя в его структурированном claim или run-scoped файле результата, исправьте промпт и перезапустите агента.

5. **Не смешивайте ID сессий для связанной работы.** Если бэкенд- и фронтенд-агенты работают над одной фичей, у них должен быть общий ID сессии, чтобы оркестратор мог их координировать.

---

## Комплексный пример {#end-to-end-example}

Полный рабочий процесс параллельного выполнения для создания фичи аутентификации пользователей:

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## См. также {#see-also}

- [Результаты агентов и возобновление](../guide/agent-results-and-resume.md): квитанции запусков, claims и `oma agent resume`
- [Руководство по мультиагентному проекту](../guide/multi-agent-project.md)
- [Модели по агентам](../guide/per-agent-models.md)
- [Рабочий процесс /work](./workflows.md#work)
- [Справочник команд CLI](../cli-interfaces/commands.md)
