---
title: "Руководство: справочник конфигурации"
sidebar_label: Справочник конфигурации
description: Поддерживаемые расположения конфигурации OMA, приоритеты, типизированные ключи, значения по умолчанию и правила владения при обновлении.
---

# Справочник конфигурации

OMA читает конфигурацию из `.agents/oma-config.yaml`. Локальный overlay — `.agents/oma-config.local.yaml` — предназначен для настроек конкретной машины, которые не должны попадать в общий файл.

Запустите эту команду в проекте, конфигурацию которого хотите проверить:

```bash
oma doctor --profile
```

Ожидаемый результат — вычисленный профиль с выбранным preset и планом моделей по агентам. Если команда сообщает об ошибке разбора, сначала исправьте ближайший слой конфигурации, затем меняйте настройки моделей.

## Какой файл имеет приоритет

Загрузчик читает глобальные значения по умолчанию из `$OMA_HOME/.agents/` (по умолчанию
`~/.oma/.agents/`), затем поднимается от текущего каталога вверх и останавливается на
ближайшем каталоге `.agents/` проекта. В каждом выбранном каталоге:

1. `oma-config.yaml` задаёт общие значения.
2. Один локальный файл (`oma-config.local.yaml`) сливается поверх общего результата.

Общий/локальный результат проекта переопределяет общий/локальный глобальный результат.
Установленный `OMA_MODEL_PRESET` переопределяет `model_preset` после всех файловых слоёв.
Полный порядок, схема потока и устранение неполадок описаны в разделе
[Загрузка конфигурации](/docs/guide/oma-config-semantics#precedence-table).

Карты сливаются рекурсивно. Массивы, скаляры и `null` заменяют общее значение. Одновременное наличие обоих локальных форматов является ошибкой. Ошибка в локальном файле завершает загрузку, чтобы частное переопределение не было молча проигнорировано.

Корни разных проектов-предков не объединяются. Пустой ближайший каталог проекта
`.agents/` всё равно устанавливает эту границу. Выведенная из употребления установка `~/.agents/`
служит входными данными для миграции и не читается как fallback проекта. Глобальные значения по умолчанию не
меняют идентичность текущего проекта и область его памяти.

## Ключи верхнего уровня {#top-level-keys}

Следующие ключи читаются текущей runtime-схемой или поставляемыми потребителями OMA. Ключ с пометкой sparse намеренно частичный: пропустите вложенное значение, чтобы сохранить значение по умолчанию в коде.

`oma update` и `oma doctor` перечисляют каждый неизвестный ключ и каждое значение неверного типа вместе с файлом, в котором они находятся. OMA игнорирует такую строку, поэтому опечатка не вызывает иных последствий.

| Ключ | Тип или допустимые значения | По умолчанию при отсутствии | Назначение |
| --- | --- | --- | --- |
| `language` | string | `en` | Язык ответов, используемый workflow и skills. Установка сохраняет существующее значение или инициализирует его из системного языка без запроса. |
| `translation_voice` | `formal`, `balanced`, `interpreter` | `balanced` в поставляемом шаблоне | Выбор голоса для `oma-translation`. |
| `date_format` | `ISO`, `US`, `EU` | `ISO` в поставляемом шаблоне; отсутствие ключа не задаёт явное переопределение | Предпочтительный формат даты. |
| `timezone` | имя IANA | системный часовой пояс | Даты, используемые расписаниями и отчётами. |
| `auto_update_cli` | boolean | `true` | Фоновые обновления CLI: в конце `oma update` и из `oma hook`, когда assets проекта новее, чем CLI (только CLI, не чаще раза в шесть часов); для отказа задайте `false`. |
| `telemetry` | boolean | `false` | Включение телеметрии вендора, используемое при install, update и синхронизации link. |
| `vendor_auto_update` | boolean | не задано | Один переключатель самообновления всех выбранных CLI вендоров: `false` записывает отказ от обновлений каждого вендора, `true` убирает отказы, записанные OMA, а без этого ключа настройки обновления вендоров не меняются. Ключи для каждого вендора приведены в [примечаниях](/docs/guide/oma-config-semantics#notes). |
| `model_preset` | непустой string | `auto` в новых шаблонах | `auto`, встроенный preset моделей или ключ `providers.<name>`. `OMA_MODEL_PRESET` переопределяет его для одного процесса. |
| `free` | `base_url`, `api_key_env`, `model` | не задано | Устаревшее написание `providers.free` (там `model` — это `default_model`); всё ещё читается, и `oma update` переносит его. |
| `providers` | `docs`, `web`, `code_intelligence`, `code_intelligence_guard`, `semantic_memory`; разделы учётных данных `brave`, `exa`, `honcho`; любой другой `<name>` → объект LLM-провайдера | `context7`, `native`, `oma-code`, `block`, `agentmemory`; без учётных данных и LLM-провайдеров | Выбор провайдеров документации, поиска, code intelligence и semantic memory, хранение ссылок на их учётные данные и объявление LLM endpoint, через которые можно направлять агентов. См. [Провайдеры](#providers). |
| `brave`, `exa`, `honcho` | как в `providers` | не задано | Устаревшие написания верхнего уровня для `providers.brave`, `providers.exa` и `providers.honcho`; всё ещё читаются, и `oma update` переносит их. |
| `agents` | ID агента → `model`, необязательные `effort`, `thinking`, `memory`; `default` → `cli`, `effort`, `thinking`, `memory` | разрешение preset; `default.cli` переходит к `claude` (`codex` для маршрута провайдера) | Переопределения по агентам поверх выбранного preset. effort — `none`, `low`, `medium`, `high` или `xhigh`; memory — `user`, `project` или `local`. `agents.default` заполняет эти поля для каждой роли, которая их не задаёт, а его `cli` (один из `claude`, `codex`, `cursor`, `antigravity`, `qwen`, `grok`, `kimi`, `kiro`, `opencode`, `pi`) читается только командой `oma agent spawn`; это vendor, используемый, когда ничто другое его не выбирает: необнаруженный runtime при `auto` или маршрут провайдера после `--vendor`, `OMA_RUNTIME_VENDOR` и обнаруженного runtime. Модель `<provider>/<model-id>` направляет роль через этого LLM-провайдера. |
| `models` | slug модели → отображение CLI | не задано | Встроенные определения моделей для поддерживаемых CLI-вендоров. `cli_model` и `supports.native_dispatch_from` читает только `oma agent spawn`. |
| `custom_presets`, `agents.orchestrator` | любое | игнорируется | Удалены. Ни один из ключей не читается; файл, в котором такой ключ остался, разбирается как раньше, а `oma doctor` его называет. Используйте `auto` или встроенный `model_preset`, а отличия задайте в `agents.<id>`. |
| `serena`, `serena_reaper` | любое | игнорируется | Удалены. Ни один из ключей не читается; файл, в котором такой ключ остался, разбирается как раньше, а `oma doctor` его называет. |
| `vendors` | `string[]` выбранных ID vendor | при отсутствии: `oma link` использует все vendor, доступные для link, `oma update` — vendor, у которых есть каталоги проекта | Выбор интеграций vendor, которые проектируют `oma install` и `oma update`. Карта capabilities dispatch находится в управляемой конфигурации orchestration; см. [выбор vendor и метаданные dispatch](#vendor-selection-and-dispatch-metadata). |
| `default_cli` | ID vendor | не задано | Устаревшее написание `agents.default.cli`; всё ещё читается, и `oma update` переносит его. |
| `session.quota_cap` | `tokens`, `spawn_count`, `per_vendor: map<string, integer>` | каждый пропущенный размер не ограничен | Записанное использование token и лимиты spawn, проверяемые перед следующим `oma agent spawn`; нативные субагенты и воркеры Orca не учитываются. См. [лимиты квоты сессии](#session-quota-caps). |
| `diagnostic_feedback` | `enabled`, `host_diagnostics`, `timeout_ms` | автоматически для поддерживаемых терминальных host, `false`, `3000` | Сравнение диагностики `oma-code` до и после нативных правок файлов и команд оболочки; см. [диагностическую обратную связь](#diagnostic-feedback). |
| `docs` | `auto_verify`, `check_urls`, `exclude`, `i18n` | `false`, `true`, `[]`, папки Docusaurus в `web/` | Поведение `oma docs verify` и исключения сканирования. `i18n` указывает командам `oma docs i18n` и `oma docs lint`, где лежат документы и их переводы, например `{ locales: [ko], paths: { docs/en: "docs/{lang}", README.md: "README.{lang}.md" } }`. |
| `mcp.devtools_browsers` | `aside`, `chrome`, `ego`, `firefox` или `[]` | не задано = оставить существующую настройку | Выбор Browser DevTools MCP при reconciliation. Явный пустой список удаляет выбранные записи browser. |
| `video` | sparse-карта, принадлежащая skill | default skill; см. [Генерация видео](/docs/guide/video-generation) | Маршрутизация видео, порядок provider, output, стоимость, лимиты и настройки обновления HyperFrames. |
| `image` | sparse-карта, принадлежащая skill | default skill; см. [Генерация изображений](/docs/guide/image-generation) | Vendor изображений, размер, качество, output, сравнение и настройки стоимости. |
| `voice` | `backend`, `notification_profile`, `asset_profile`, `output_dir`, `auto_notify_after_sec`, `max_tts_chars`, `max_stt_minutes` | `backend: auto`; остальные ключи — default skill; см. [workflow контента и исследований](/docs/guide/content-and-research#generate-speech-or-transcribe-audio) | Речевой backend (`auto`, `voicebox`, `voicestudio`; его же использует narration в `oma video`), профиль, output и ограничения длины. |
| `hwp` | `format`, `version.*`, `output.*` | default skill; см. [workflow контента и исследований](/docs/guide/content-and-research#extract-hwp-family-documents) | Формат Kordoc, канал версии и расположение output. |
| `pdf` | `format`, `image_output`, `image_format`, `use_struct_tree`, `ocr.*`, `output.*` | default skill; см. [workflow контента и исследований](/docs/guide/content-and-research#extract-pdf-content) | Извлечение PDF, OCR, изображения и параметры перезаписи. |
| `scholar` | `base_url` | default skill; см. [workflow контента и исследований](/docs/guide/content-and-research#search-and-validate-scholarly-material) | Host endpoint Knows; форма протокола принадлежит skill. |
| `diagram` | *(выведено)* | — | Выведено из использования: агент сам загружает `archify` как upstream skill (см. [Diagram Engine](/docs/guide/diagram-engine)). Существующие ключи игнорируются. |
| `market` | `path`, `python`, `save_dir` | default skill; см. [Исследование рынка](/docs/guide/market-research) | Pin engine last30days, интерпретатор и расположение результатов. Устаревшие `managed`, `channel` и `check_interval_min` игнорируются с уведомлением, и `oma update` удаляет их. |

Поставляемый шаблон также содержит блоки, принадлежащие consumer. Их текущие ключи и значения по умолчанию:

| Блок | Ключи, читаемые consumer | По умолчанию | Эффект |
| --- | --- | --- | --- |
| `memory.gc` | `keep_sessions`, `max_age_days` | хранить 100 сессий; удалять артефакты запусков старше 50 дней; `0` отключает удаление по возрасту | Значения по умолчанию для `oma memory gc`; flags команды их переопределяют. `keep_sessions` также определяет, какие копии доставленных файлов и снимки рабочего дерева сохраняются; у нативных запусков нет папки сессии, поэтому учитываются самые последние такие сессии. |
| `refactor_guard` | `enabled`, `max_lines` | `false`, `500` | Включает stop-hook guard бюджета строк и задаёт бюджет кода для файла. |
| `role_guard` | `enabled` | `true` | В Claude Code и Codex не даёт ролям, которые только проверяют или исследуют (`qa-reviewer`, `design-reviewer`, `judge`, `research-explorer`), менять проект, а всем ролям — менять `.agents/`. Отключите, если ваши агенты разрабатывают содержимое `.agents/`. |
| `scm` | `conventional_commits`, `branching_strategy`, `require_pr_for_default_branch`, `co_author.*`, `forbidden_patterns`, `allowed_exceptions` | поставляемый шаблон включает conventional commits и защиту PR, используя заданные в шаблоне co-author и списки имён файлов | Управляет SCM skill, commit hook и guard паттернов секретов. Перед включением co-author trailers замените значения identity из шаблона своими. |

Эти блоки принимаются через passthrough конфигурации и интерпретируются соответствующей функцией или workflow. Перед добавлением вложенных ключей изучите руководство соответствующей функции; эта страница не добавляет ключи вне перечисленных consumer.

## Точные вложенные объекты

### Провайдеры {#providers}

`providers` выбирает одного провайдера для каждой возможности:

| Ключ | Допустимые значения | По умолчанию |
| --- | --- | --- |
| `docs` | `context7` | `context7` |
| `web` | ID провайдера поиска (строчные буквы, цифры, `_`, `-`), например `native` или `brave` | `native` |
| `code_intelligence` | `oma-code`, `gortex`, `serena` | `oma-code` |
| `code_intelligence_guard` | `block`, `off` | `block` |
| `semantic_memory` | `agentmemory`, `honcho`, `none` | `agentmemory` |

Три зарезервированных ключа хранят раздел учётных данных или подключения для селектора: `providers.brave` и `providers.exa` (`api_key_env` или `api_key_vault`) для `web` и `providers.honcho` для `semantic_memory` (см. [Семантическая память Honcho](#honcho-semantic-memory)). Их устаревшие написания верхнего уровня всё ещё читаются.

Любой другой ключ в `providers` — это **LLM-провайдер**: endpoint, совместимый с OpenAI или Anthropic, через который `oma agent spawn` может направить дочерний CLI вместо собственного аккаунта этого CLI. Значение — объект:

| Поле | Допустимые значения | Обязательно | Назначение |
| --- | --- | --- | --- |
| `base_url` | абсолютный HTTP(S) URL без учётных данных, query и fragment; `/v1` добавляется, если отсутствует | да | Endpoint. |
| `api_key_env` | имя переменной окружения | да (кроме `free`, где по умолчанию `FREELLM_API_KEY`) | Откуда читается ключ; файл никогда не хранит ключ. `base_url` тоже необязателен только для `free` (`http://127.0.0.1:31415/v1`). |
| `transport` | `chat_completions` (по умолчанию), `responses`, `anthropic_messages`, `multi` | нет | Протокол, на котором говорит endpoint. Он выбирает дочерний CLI: `chat_completions` → Codex или Qwen, `responses` → Codex, `anthropic_messages` → Claude, `multi` (шлюз, обслуживающий все три) → Codex, Claude или Qwen. |
| `default_model` | ID модели | когда провайдер используется как `model_preset` | Модель, которую использует каждая роль при `model_preset: <name>`. |

```yaml
providers:
  code_intelligence: oma-code
  exaone:
    base_url: https://api.exaone.ai/v1
    api_key_env: EXAONE_API_KEY
    transport: chat_completions
    default_model: k-exaone_v2.5
agents:
  default: { effort: medium }
  backend: { model: exaone/k-exaone_v2.5 }
```

`free` — встроенный провайдер для локального шлюза FreeLLMAPI: у каждого поля есть значение по умолчанию, `FREELLM_BASE_URL` и `FREELLM_MODEL` переопределяют файл, а устаревший блок верхнего уровня `free:` всё ещё читается (его `model` здесь — `default_model`); см. [Пользовательские LLM-провайдеры](/docs/guide/per-agent-models#custom-llm-providers).

`code_intelligence_guard` управляет защитой поиска PreToolUse. Нативный поиск, ограниченный подтверждёнными исключениями провайдера или путями вне проекта, разрешён без обхода. Защита считает исключениями пути, которые игнорирует git; она не определяет зависимости по именам каталогов.

### Semantic memory Honcho {#honcho-semantic-memory}

Карта `providers.honcho` (устаревший ключ верхнего уровня `honcho` всё ещё читается) проверяется через `HonchoConfigSchema`. Имена ключей и фактическое поведение runtime:

| Ключ | Форма | Фактическое значение по умолчанию или ограничение |
| --- | --- | --- |
| `base_url` | URL string | `https://api.honcho.dev`; HTTPS обязателен, кроме loopback HTTP. Credentials, query string и fragment отклоняются. |
| `workspace_id` | 1–128 букв, цифр, `_` или `-` | Требуется при запуске provider. Интерактивный installer задаёт `oma`, если сохранённого значения нет. |
| `project_id` | обрезанный string длиной 1–128 символов | При пропуске используется текущий корень проекта OMA. |
| `api_key_env` | имя переменной окружения | `HONCHO_API_KEY`. Endpoint вне loopback требует эту переменную или `api_key_vault`. |
| `api_key_vault` | имя vault key (`A-Z`, `a-z`, цифры, `.`, `_`, `-`; 1–64 символа) | При пропуске поиск в vault не выполняется. Если присутствуют обе ссылки credential, сначала используется значение окружения. |
| `timeout_ms` | integer `100`–`30000` | `5000` миллисекунд. Тот же deadline применяется к запросу status или memory. |
| `max_results` | integer `1`–`50` | `8` результатов recall. |
| `max_tokens` | integer `128`–`16000` | `2000` байт UTF-8 для извлечённого содержимого и выведенного контекста. |
| `recall_mode` | `messages` или `hybrid` | Installer записывает `messages` для нового выбора. Пропуск включает запрос representation provider вместе с recall сообщений. |

Например, удалённый workspace может использовать ссылку на секрет, не помещая сам секрет в YAML:

```yaml
providers:
  semantic_memory: honcho
honcho:
  base_url: https://honcho.example.com
  workspace_id: team
  project_id: product-docs
  api_key_vault: honcho-team
  timeout_ms: 5000
  max_results: 8
  max_tokens: 2000
  recall_mode: messages
```

При интерактивной или неинтерактивной настройке Honcho без сохранённого URL installer использует `http://127.0.0.1:8000` как начальный URL. Это начальное значение installer отдельно от runtime fallback provider, описанного выше. После выбора provider используйте `oma memory status`; отсутствие workspace или credential сообщается как недоступность, а не приводит к молчаливому переключению на другой memory provider.

### Лимиты квоты сессии {#session-quota-caps}

`session.quota_cap` — частичная карта. Он учитывает только запуски `oma agent spawn`: нативные субагенты и воркеры Orca не учитываются и не ограничиваются. Каждое поле необязательно; пропущенное поле оставляет соответствующее измерение без лимита. Значения должны быть неотрицательными integer, записанными без разделителей `_` (YAML читает `2_000_000` как string, и это измерение остаётся без лимита). `per_vendor` отображает ID vendor для dispatch, например `claude`, `codex` или `antigravity`, на бюджеты token:

```yaml
session:
  quota_cap:
    tokens: 2000000
    spawn_count: 30
    per_vendor:
      claude: 1500000
      codex: 500000
```

Перед spawn OMA в таком порядке проверяет `spawn_count`, общий `tokens` и `per_vendor`. Лимит считается достигнутым, когда usage больше или равен ему; OMA блокирует следующий spawn и сообщает сработавшее измерение.

OMA резервирует оценку входных token в начале запуска. Когда после запуска доступен поддерживаемый нативный transcript, записанное использование input, cache и output заменяет эту оценку и не считает ещё один spawn. Иначе запись остаётся явно оценённой по длине prompt. Наблюдаемое использование корневой сессии помечается как частичное, когда нативные субагенты вне области захвата. Поэтому лимиты token зависят от доступных наблюдений; они не прерывают уже запущенный дочерний процесс и не гарантируют лимит оплаты. `spawn_count` — самый предсказуемый лимит.

### Бюджет времени выполнения сессии {#session-execution-budget}

Задайте `session.execution`, чтобы ограничить прошедшее время управляемой OMA CLI-диспетчеризации и проверки (`oma agent spawn` и команды ниже; нативные субагенты и воркеры Orca не ограничиваются). Используйте либо положительный `timeout_seconds`, либо ISO 8601 `deadline` с часовым поясом:

```yaml
session:
  execution:
    timeout_seconds: 1800
```

Команды `oma agent spawn`, `review`, `resume`, `begin` и `verify` принимают `--timeout-seconds` или `--deadline`. Подготовка, выполнение, повторные попытки и проверки делят один абсолютный deadline. Побеждает самый ранний настроенный, унаследованный или сохранённый deadline; повторные попытки и resume не сбрасывают часы. Опустите `session.execution` и оба флага, чтобы оставить это измерение без лимита, если родитель не передал deadline.

История выполнения хранится в `.agents/state/executions/`. Отмена или timeout блокирует дальнейшее выполнение в этой сессии и записывает причину остановки. Эти средства охватывают процессы, запущенные через управляемый путь CLI. Нативным агентам поставщика и произвольным shell-заданиям нужен механизм отмены их хоста; лимиты CPU, RAM и хранилища требуют поддержки провайдера.

Управляемые дочерние CLI наследуют `OMA_EXECUTION_DEADLINE`, `OMA_EXECUTION_STATE` и `OMA_EXECUTION_ID`. Путь состояния и ID выполнения образуют связанную ссылку наследования; чужой, некорректный или несовпадающий ledger отклоняется до записи. При обёртке дочернего процесса OMA передавайте полное унаследованное окружение. Установка этих переменных не добавляет контроль deadline несвязанной программе.

При отмене OMA прекращает допуск и пытается ограниченно завершить принадлежащие ей вычисления. Она сохраняет логи, результаты, worktree и зарегистрированные метаданные ресурсов. Удаление артефактов или внешних ресурсов требует запроса или явной политики хранения. Неуспешное завершение остаётся видимым, а не сообщается как полная очистка.

### Диагностическая обратная связь {#diagnostic-feedback}

Для поддерживаемых терминальных host OMA после нативной правки файла и после команды оболочки, изменившей код, спрашивает у `oma-code`, какие ошибки и предупреждения появились, и добавляет их в следующую обратную связь инструмента. Это работает для TypeScript, JavaScript, Python и Dart, пока `oma-code` — действующий провайдер code intelligence (значение по умолчанию, если провайдер не задан). Сборку OMA никогда не выполняет.

```yaml
diagnostic_feedback:
  enabled: true
  host_diagnostics: false
  timeout_ms: 3000
```

Задайте `enabled: false`, чтобы отключить эту обратную связь. Задайте `host_diagnostics: true`, когда host уже предоставляет диагностику правок; Cursor и Antigravity пропускаются автоматически. Локальные переопределения проекта следуют обычным слоям конфигурации. Переопределения окружения: `OMA_DIAGNOSTIC_FEEDBACK`, `OMA_HOST_DIAGNOSTICS` и `OMA_DIAGNOSTIC_FEEDBACK_TIMEOUT_MS`.

После команды оболочки OMA ищет файлы кода, изменившиеся с предыдущей команды, будь то через `sed -i`, скрипт, форматировщик, `git checkout` или другого участника в той же папке. Такая проверка стоит один вызов `git status`, и если ничего не изменилось, запросы не отправляются. Для неё нужен репозиторий Git, а папки, чьи имена начинаются с точки, пропускаются. Если Git работает дольше одной шестой от `timeout_ms` (по умолчанию полсекунды), следующие десять минут новых проверок не будет. Предыдущие версии текстов OMA хранит вне проекта, в `~/.oma/u/<profile>/diagnostic-feedback/`, и удаляет через день после сессии. Некоторые host не вызывают хук после команды, завершившейся ошибкой; там агент узнает об изменениях после следующей команды.

Timeout охватывает каждый полный хук до или после инструмента и ограничен 100–10 000 миллисекундами. Медленные провайдеры могут использовать больший timeout. Неудачный или превысивший время поиск пропускает обратную связь и начинает короткий cooldown; он не считается чистым результатом диагностики. Отсутствующие или устаревшие базовые линии до правки тоже пропускают обратную связь. OMA проверяет не более трёх файлов после правки и 50 после команды оболочки, и сообщает не более восьми новых ошибок или предупреждений.

### Выбор vendor и метаданные dispatch {#vendor-selection-and-dispatch-metadata}

В принадлежащем пользователю `.agents/oma-config.yaml` `vendors` — это список выбранных ID интеграций:

```yaml
vendors:
  - claude
  - codex
  - pi
```

Список выбирает ровно эти vendor, а `vendors: []` не выбирает ни одного. Без ключа `vendors` `oma link` обращается ко всем vendor из реестра linkable vendor OMA, а `oma update` — только к vendor, каталоги проекта которых уже существуют. Список управляет проекциями install/update; это не карта возможностей команд по vendor.

Управляемый `.agents/skills/oma-orchestration/config/cli-config.yaml` содержит эту карту capabilities. Каждая запись `vendors.<id>` поддерживает поля:

| Поле | Форма | Назначение |
| --- | --- | --- |
| `command` | string executable | Запускаемый binary. |
| `subcommand` | string | Подкоманда, вставляемая перед options, например `codex exec`. |
| `prompt_flag` | string или `none`/`null` для отключения | Flag, связанный с prompt; при отключении используется positional prompt. |
| `auto_approve_flag` | string | Flag vendor для обхода запроса разрешения в writable run. В read-only mode подавляется, а `oma agent review` никогда его не использует. |
| `read_only_flag` | string | Flag vendor для read-only; его использует `oma agent spawn --read-only`. Если отсутствует, builder использует встроенные параметры для `claude`, `codex`, `grok`, `pi` и `qwen`, а любой другой vendor отказывается запускаться. |
| `edit_only_flag` | string | Flag vendor, который разрешает только правки файлов; его использует `--edit-only`. Если отсутствует, builder использует встроенный режим, а vendor без такого режима отказывается запускаться. Flag, разрешающий все инструменты, отклоняется. |
| `output_format_flag` | string | Flag для выбора machine-readable output. |
| `output_format` | string | Значение, передаваемое вместе с `output_format_flag`. |
| `model_flag` | string | Flag, передаваемый вместе с `default_model`. |
| `default_model` | string | Значение model, используемое, если resolved plan его не задаёт. |
| `isolation_env` | string `NAME=value` | Необязательное назначение окружения; небезопасные ключи loader/interpreter отклоняются, а `$$` раскрывается в ID текущего процесса. |
| `isolation_flags` | строка аргументов shell-style | Дополнительные аргументы isolation, разделённые на argv tokens. |

Управляемый файл capabilities пересоздаётся обновлениями OMA. Для выбора моделей редактируйте принадлежащие пользователю ключи `agents` и `models`; карту capabilities используйте только для сопровождения управляемых данных orchestration или отладки адаптера vendor. Закомментированный объект `vendors.pi` из старых шаблонов — fallback metadata и не заменяет список выбранных vendor или управляемый dispatch registry.

## Типовые изменения

Выберите фиксированный preset для проекта, сохранив личное переопределение локально.

**Общий файл** (коммитится):

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed
```

**Локальный overlay** (игнорируется Git):

```yaml
# .agents/oma-config.local.yaml
agents:
  backend:
    model: openai/gpt-6.1-terra
    effort: high
```

Явно выберите provider code intelligence и memory:

```yaml
providers:
  code_intelligence: oma-code
  code_intelligence_guard: block   # off → advisory primer only, no tool denial
  semantic_memory: none
```

Оставьте конфигурацию browser неизменной при обновлениях или удалите её намеренно:

```yaml
# Omit mcp.devtools_browsers to leave existing browser entries unchanged.
mcp:
  devtools_browsers: []
```

## Правила обновления и владения {#update-and-ownership-rules}

`.agents/oma-config.yaml` принадлежит пользователю. `oma update` сохраняет существующее содержимое и может добавить новые ключи верхнего уровня поставляемого шаблона под маркером `# Added by oma update`. `oma update --force` может заменить пользовательскую конфигурацию и конфигурацию MCP; используйте его только при намеренном сбросе этих настроек. Каталоги stack он сохраняет. Локальные overlay-файлы остаются приватным местом для значений конкретной машины.

Не помещайте API keys в этот файл. Используйте поля `api_key_env` или `api_key_vault`, а фактическое credential храните в указанном secret store или окружении.

Подробности разрешения моделей описаны в [конфигурации моделей по агентам](/docs/guide/per-agent-models). Семантика слоёв и поведение при ошибках описаны в [семантике конфигурации OMA](/docs/guide/oma-config-semantics).
