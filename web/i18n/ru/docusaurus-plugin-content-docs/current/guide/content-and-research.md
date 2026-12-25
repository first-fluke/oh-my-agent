---
title: "Руководство: workflow контента и исследований"
sidebar_label: Обзор
description: Выберите правильный путь oh-my-agent и его предварительные требования для извлечения PDF, HWP и Office, работы с голосом, научных и web-исследований, слайдов, изображений, видео, объяснения кода, диаграмм, исследования рынка, recap, перевода и академического письма.
---

# Workflow контента и исследований

Начните с нужного артефакта, затем используйте минимальную команду или точку входа skill, создающую результат для review. Если у возможности есть отдельная страница, откройте связанное руководство.

| Задача | Точка входа | Предварительные требования | Первый результат | Руководство |
|---|---|---|---|---|
| Извлечь PDF | skill `oma-pdf` или команды `uvx opendataloader-pdf` ниже | `uv` (для `uvx`), Java 11+; Bun для сканов на корейском и английском | Markdown, text, JSON или краткий отчёт об извлечении | [ниже](#extract-pdf-content) |
| Извлечь файлы HWP, Word, Excel или PowerPoint | skill `oma-hwp` и `bunx kordoc@latest` | Bun | Markdown или структурированный JSON/chunks | [ниже](#extract-hwp-family-documents) |
| Озвучить или транскрибировать аудио | `/oma-voice`, `oma voice` | приложение Voicebox на `127.0.0.1:17493` или VoiceStudio на `127.0.0.1:3900` | Аудио с manifest или `transcript.md` с manifest | [ниже](#generate-speech-or-transcribe-audio) |
| Найти и проверить статьи | `oma scholar` | нет; необязательно `S2_API_KEY`, `OPENALEX_API_KEY` | Результаты поиска, полученный sidecar или lint report | [ниже](#search-and-validate-scholarly-material) |
| Искать в web или получить страницу | skill `oma-search`, `oma search` | необязательно Chrome, Python `curl_cffi`, `yt-dlp`, `gh` (проверка — `oma search doctor`) | JSON в stdout | [CLI Commands: search](../cli-interfaces/commands.md#search) |
| Создать презентацию | skill `oma-slide` и `oma slide` | Chrome или `OMA_CHROME_PATH` | Проверенные HTML-слайды и необязательный экспорт | [ниже](#slides-and-presentations) |
| Сгенерировать изображения | skill `oma-image`, `oma image generate` | одно из: `POLLINATIONS_API_KEY`, `codex login` или выполненный вход в `agy` | Изображения и `manifest.json` в `.agents/results/images/` | [Генерация изображений](./image-generation.md) |
| Сделать short, explainer или demo-видео | `/video`, `oma video` | Node.js 22+, FFmpeg, затем `oma video doctor --install` | Каталог запуска в `.agents/results/videos/`; MP4 после `oma video render` | [Генерация видео](./video-generation.md) |
| Объяснить изменение или тему на одной странице | `/explain`, `oma explain` | git для режима изменений; `gh` для ссылок на PR | Автономный HTML в `.agents/results/explain/` | [Объяснение кода](./code-explainer.md) |
| Интерактивный граф знаний кодовой базы или wiki | `/explain` (route `understand-anything`) | существующий `.ua/knowledge-graph.json` для запросов; Bun (и Node.js 22+) для сборки plugin | Граф знаний в `.ua/`, руководство по onboarding, diff overlay или dashboard на `127.0.0.1` | [Объяснение кода](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Интерактивная диаграмма архитектуры | `/architecture` (структурный route) | Node.js 18+ | Mermaid block и `.archify.html` из upstream skill `archify` | [Diagram Engine](./diagram-engine.md) |
| Tech-stack-постер с логотипами вендоров | `/architecture` (stack route) | Python 3.9+, сеть для логотипов | Блок Mermaid, а также `.stack.html` из upstream skill stack-diagram | [Diagram Engine](./diagram-engine.md#stack-posters-stack-diagram) |
| Исследование рынка по сигналам сообществ | skill `oma-market`, `oma market` | Python 3.12+ | Отчёт в `.agents/results/market/` | [Исследование рынка](./market-research.md) |
| Суммировать разговоры агентов | `/recap`, `oma recap` | нет | JSON recap от CLI; датированный Markdown recap от `/recap` | [ниже](#recap-agent-conversations) |
| Проверить или переписать тексты продукта | `/unslop` | skill `oma-unslop` | Замечания или исправленный текст | [Проверка текста](../core-concepts/workflows.md#unslop) |
| Перевести или проверить локализованный текст | skill `oma-translation` | нет | Текст на целевом языке или review с evidence | [ниже](#translate-or-review-localized-content) |
| Создать или проверить академическую прозу | skill `oma-academic-writing` | нет | Draft, revision или compliance report с Claim-Evidence Map | [ниже](#draft-or-audit-academic-writing) |

Имена команд `oma` на этой странице — зарегистрированные публичные команды. `uvx`, `bunx` и `bun` — внешние инструменты конвертации, описанные в соответствующих skills. Остальные [навыки](../getting-started/glossary.md#skill) вызываются естественным языком или slash-командами; отдельных команд `oma pdf`, `oma hwp`, `oma translation` или `oma academic-writing` нет.

## Извлечение PDF {#extract-pdf-content}

Используйте skill `oma-pdf`, когда вход — PDF, а результат должен иметь читаемую структуру для человека, LLM или retrieval pipeline. Skill сначала проверяет текстовый слой, затем выбирает standard или tagged extraction, а для скана — путь с OCR.

Для быстрой проверки текстового слоя выведите небольшой диапазон страниц, не создавая файл результата:

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Для извлечения Markdown:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Для большого документа выбирайте диапазон с `--pages`. Если текстовый слой читаем, оставайтесь на standard extraction. Если структурированные теги есть, но порядок чтения плохой, повторите с `--use-struct-tree`; для повреждённых таблиц попробуйте kordoc (`--ocr-mode off`), `--table-method cluster` или `--markdown-with-html` перед переходом к OCR.

Без Java или `uv` PDF с текстом всё равно конвертируется через kordoc. При этом могут потеряться заголовки и перепутаться порядок текста на страницах с несколькими колонками и врезками, поэтому по возможности используйте путь с Java. Не убирайте `--ocr-mode off`: после загрузки модели OCR режим по умолчанию читает и картинки, и это может занять 100 секунд вместо 1,5.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

Для отсканированного или основанного на изображениях PDF сначала проверьте язык. kordoc читает сканы на корейском и английском без сервера. Для других письменностей он выдаёт бессмыслицу и всё равно завершается успешно. Корейский текст теряет много пробелов между словами.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Для любой другой письменности, а также для формул и описаний картинок сначала запустите hybrid server, затем hybrid converter:

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

Во втором терминале задайте каталог вывода и запустите converter:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

Успешный артефакт — Markdown или текстовый файл в выбранном каталоге вывода с количеством страниц и заметками о качестве. Для зашифрованных PDF нужна разблокированная копия или пароль. Большим файлам могут потребоваться отдельные диапазоны страниц и каталоги вывода, чтобы повторные запуски не перезаписывали одно и то же базовое имя. Не считайте догадки OCR фактами источника; отмечайте неопределённые или отсутствующие таблицы.

## Извлечение документов HWP и Office {#extract-hwp-family-documents}

Используйте `oma-hwp` для файлов `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` и `.pptx`. Skill запускает `kordoc` через Bun и записывает каждую таблицу как таблицу GFM. Он только читает эти файлы и не создаёт и не редактирует их; PPTX, из которого нужно сделать презентацию, относится к `oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Для batch используйте явный каталог вывода:

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

По умолчанию результатом является Markdown. Для структурированного AST используйте `bunx kordoc@latest "<input.hwp>" --format json`; для фрагментов, ориентированных на retrieval, — `--format chunks`. Параметры конвертации `--dedupe-headers`, `--keep-empty-cols` и `--inline-images` управляют распространёнными случаями таблиц и изображений. Перед передачей результата другому skill проверьте заголовки, вложенные или объединённые таблицы, списки, изображения, сноски и ссылки.

`bun` и `bunx` — обязательные зависимости; первый запуск устанавливает около 400 МБ. Пустой результат может означать отсканированное содержимое; в этом случае повторите запуск с `--ocr-mode on`. Распознавание корейского и английского текста встроено и при первом использовании загружает модель объёмом около 18 МБ. Для документа HWP с паролем передайте пароль в `KORDOC_PASSWORD`; заблокированный файл Office открыть нельзя. Ограниченный DRM материал может остаться неполным. PDF относится к `oma-pdf`.

## Генерация речи и транскрибация audio {#generate-speech-or-transcribe-audio}

`oma voice` превращает текст в WAV-файл, а аудиофайл — в транскрипт с помощью локального приложения Voicebox или backend VoiceStudio:

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

В агенте `/oma-voice` выбирает голос, спрашивает то, что нужно спросить, и запускает эти команды:

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

Для речи нужен голосовой профиль, для транскрипции — нет. Длинный текст Voicebox разбивает сам, поэтому до 50 000 символов можно отправлять как есть. Аудиофайл создаётся без воспроизведения; вслух произносится только уведомление. Транскрипция принимает аудио до 30 минут. Обе команды записывают manifest и без `--output-file` кладут результат в `.agents/results/voice/`; параметры описаны в разделе [`oma voice`](../cli-interfaces/commands.md#voice). Режим уведомлений обычно остаётся в Voicebox Captures и не записывает локальный аудиофайл.

Уведомления и новые голоса используют локальную точку MCP приложения Voicebox, `http://127.0.0.1:17493/mcp`. При первом использовании Voicebox регистрируется в агенте, а настольное приложение Voicebox предоставляет голосовые профили. Skill узнаёт фактические имена инструментов MCP через `tools/list`, затем использует `voicebox_speak` и `voicebox_list_profiles`. Если профиля нет, создайте его в Voicebox или поручите агенту спроектировать (для клонирования голоса нужно разрешение его владельца). Если сервер недоступен, проверьте локальный health и перезапустите Voicebox перед повтором.

Чтобы использовать [VoiceStudio](https://github.com/debpalash/VoiceStudio), задайте `voice.backend: voicestudio` в `.agents/oma-config.yaml` или оставьте `auto`, чтобы VoiceStudio использовался всякий раз, когда Voicebox не запущен. Skill загружает upstream-skill `voicestudio`, использует ID профилей VoiceStudio и спрашивает подтверждение перед клонированием или созданием голоса и перед загрузкой модели. Narration в `oma video` следует той же настройке.

## Поиск и проверка научных материалов {#search-and-validate-scholarly-material}

Используйте CLI `oma scholar` для Knows sidecar и метаданных статей. Search и resolve — операции поиска; `get` получает record или выбранный раздел; `lint` — проверка перед публикацией.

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

`search` опрашивает Knows и OpenAlex одновременно, а Semantic Scholar — когда в OpenAlex ничего не найдено. С помощью `--section` можно запросить `statements`, `evidence`, `relations`, `artifacts` или `citation`. Используйте `--lenient`, когда dangling cross-record references ожидаемы при локальной сборке; для строгой проверки CI используйте `--fail-on-warning`. Результат поиска или полученный sidecar — это evidence для поиска, а не утверждение, что статья подтверждает каждый вывод. Создайте или исправьте sidecar в агенте, затем выполните `oma scholar lint` перед публикацией. `cite` выводит ссылку BibTeX, APA или IEEE (`--style`) для DOI или `arXiv:<id>` по записи регистратора DOI; поле, которого в записи нет, пропускается.

Если удалённый сервис завершается по timeout, повторите более широкий запрос или разрешите fallback CLI; `--always-fallback` запрашивает Semantic Scholar, даже если у OpenAlex есть результаты. Ответ 429 от Semantic Scholar может означать лимит anonymous pool; повторите позже или задайте `S2_API_KEY`. Без ключа OpenAlex даёт около 100 поисков в день на всех пользователей вашего IP-адреса; бесплатный `OPENALEX_API_KEY` даёт 1000 лично вам. При ошибке provenance enum в sidecar используйте `tool`, `person` или `org`; если остаются предупреждения relation-density, добавляйте supported evidence relations только там, где их подтверждает источник.

## Слайды и презентации {#slides-and-presentations}

Используйте `oma-slide`, когда результатом должна быть презентация на фиксированной сцене. Authoring skill записывает HTML-фрагменты размером 1920×1080; CLI проверяет геометрию, собирает deck и экспортирует его.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Экспортируйте только после validation:

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Используйте `--slide <file>` для проверки одного слайда и `--report-file <path>` с JSON output, когда найденные проблемы нужны другому процессу. `slide import pptx <file>` начинает import workflow; `slide asset fetch-video <url>` скачивает video asset; `slide style list|preview|get <slug>` изучает стили. Validation и export требуют Chrome/puppeteer; задайте `OMA_CHROME_PATH`, если executable не найден. Если validation не сходится после трёх auto-fix итераций, по geometry findings исправьте затронутый fragment.

В PPTX текст находится в текстовых полях поверх изображения каждого слайда, поэтому его можно редактировать. Текст остаётся в изображении, если текстовое поле выглядело бы не так, как слайд: повёрнутый, обрезанный, закрытый текст, текст с тенью, с выравниванием по ширине или с градиентом, текст справа налево, а также текст в SVG, canvas или CSS `content`. Фигуры, диаграммы и маркеры списков всегда остаются частью изображения. Экспорт сообщает, сколько текстов можно редактировать, сколько осталось в изображении и какие шрифты в них используются. Компьютер без этих шрифтов покажет другой шрифт, поэтому строки станут длиннее или разорвутся в другом месте. Установите там эти шрифты или экспортируйте с `--pictures-only`: тогда весь текст останется в изображениях.

### Редактируемый PowerPoint (маршрут native-pptx) {#editable-powerpoint-native-pptx-route}

Когда результатом должен быть редактируемый файл PowerPoint, `oma-slide` переключается на маршрут `native-pptx`. Тот же маршрут заполняет или редактирует существующий PPTX, сохраняя оформление, превращает PDF, DOCX, XLSX или URL в deck, собирает переиспользуемый шаблон бренда, стиля, раскладки или deck, а также выдаёт озвученный PPTX или MP4. Web, анимированные и Canva deck остаются на HTML-маршруте выше.

Маршрут запускает upstream skill [ppt-master](https://github.com/hugohe3/ppt-master) (MIT, автор Hugo He), не изменяя его. `oma-slide` использует копию, установленную для вашего runtime; иначе загружает для задачи [версию, проверенную OMA](../core-concepts/skills.md#skills-from-other-repositories).

ppt-master создаёт SVG-страницы и экспортирует нативные фигуры DrawingML, текстовые поля, charts и tables, поэтому PPTX попадает в каталог `exports/` проекта внутри `.agents/results/slides/<session-id>/`. Python-скриптам нужны пакеты из `requirements.txt` skill; `oma-slide` спрашивает перед установкой их в виртуальное окружение `uv`. Если вы отказываетесь, skill предлагает HTML-маршрут. Изображения AI на этом маршруте создаются через `oma-image`, а собственные gates и экран подтверждения ppt-master определяют дальнейший ход.

## Recap разговоров агентов {#recap-agent-conversations}

Используйте `/recap` (или попросите агента сделать recap) для сводки работы на основе evidence; он запускает `oma recap`, чтобы собрать историю. Календарная дата и скользящее окно — разные виды входных данных:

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

Эти команды выводят собранную историю (по умолчанию текстом в терминал, JSON с `--json` или диаграммой Mermaid gantt с `--mermaid`), а `--graph` вместо этого открывает интерактивный граф в браузере; сам CLI файлов не записывает. `/recap` сохраняет Markdown recap в `.agents/results/recap/`, обычно как `{date}.md` для дневной сводки или `{start-date}~{end-date}.md` для диапазона. Recap группирует работу по содержанию, отдельно отмечает requested и in-progress work среди completed work и фиксирует отсутствующую историю tools. Используйте `--top` или `--sort`, когда отчёту нужен более узкий вид. Если CLI недоступен, skill может использовать документированный fallback истории Claude, но необходимо указать меньший охват источника.

Используйте `oma retro` для инженерной retrospective на основе Git. Она отвечает на другой вопрос, чем conversation recap, и может сравнивать соседние окна через `--compare`.

## Перевод и review локализованного контента {#translate-or-review-localized-content}

Для строк интерфейса, документации, отчётов, маркетингового текста или академической прозы используйте `oma-translation`. Вызывайте skill естественным языком или через `/oma-translation`; публичной команды `oma translation` нет.

Передайте skill исходный текст, целевую локаль, тип содержимого и режим: translation, review или source-diff synchronization. Skill загружает подходящий language profile, если он есть, сохраняет placeholders, links, структуру Markdown и protected syntax, а также учитывает sibling translations и glossary. Для длинного документа или review применяется translation rubric. Если профиля целевого языка нет, используются общие правила, и это ограничение сообщается один раз.

Для документации переводите стабильную английскую страницу после того, как anchors и примеры команд утверждены. Имена CLI, flags, paths, environment variables и code blocks должны оставаться точными; переводите окружающее объяснение и сравнивайте структуру target page с English. Неясный смысл источника нужно отметить, а не молча угадывать.

## Черновик или аудит академического письма {#draft-or-audit-academic-writing}

Используйте `oma-academic-writing` для эссе, отчётов, обзоров литературы, аналитики, резюме для руководства, выводов и revisions на том языке, на котором работа сдаётся. Выберите один mode и передайте rubric или ограничения source:

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` возвращает прозу, Writing Notes и Claim-Evidence Map. `revise` возвращает исходные и исправленные блоки с concrete changes. `review` возвращает PASS/FAIL findings по структуре предложений, глаголам, hedging, конкретности, anti-AI patterns, ясности абзацев, ритму и claim-evidence alignment. Skill полностью читает существующий draft для revise/review, ослабляет или удаляет неподтверждённые claims и пишет на том языке, на котором сдаётся работа.

Перед draft используйте `oma scholar` для поиска источников и sidecar evidence. Если citation или rubric отсутствует, отметьте claim как pending или запросите недостающее ограничение; не заполняйте пробел выдуманным source. Верните prose вместе с evidence map или audit report, чтобы читатели могли проследить claims.

## Checklist восстановления

| Симптом | Следующее действие |
|---|---|
| Результат пуст или структурно повреждён | Проверьте тип input, затем для PDF выберите tagged, table или OCR mode; для HWP и Office проверьте Bun и повторно обработайте страницы только с изображениями с `--ocr-mode on`. |
| Локальный skill не подключается | Проверьте сервис или CLI владельца (`Voicebox`, `Chrome`, `uvx`, `bunx`) до изменения content request. |
| Результат исследования слишком слабый | Расширьте query, проверьте fallback/source status и сохраните неопределённость в report. |
| Экспорт slide не удался | Запустите `oma slide validate --workspace <dir> --output json`, исправьте geometry или font findings, затем повторите export. |
| Recap преувеличивает завершённость | Повторно проверьте receipt и artifact; один prompt или tool invocation не доказывает completion. |
| Translation меняет синтаксис кода | Восстановите protected names и повторите structure checks перед review prose. |
| В академической прозе есть неподтверждённые claims | Удалите или смягчите claim, добавьте evidence через scholar path и повторите Claim-Evidence Map. |

## Дальнейшие шаги

- [Генерация изображений](./image-generation.md), [Генерация видео](./video-generation.md), [Объяснение кода](./code-explainer.md), [Diagram Engine](./diagram-engine.md) и [Исследование рынка](./market-research.md) — руководства по возможностям из таблицы выше
- [CLI Commands](../cli-interfaces/commands.md) и [CLI Options](../cli-interfaces/options.md) — полные зарегистрированные пути CLI и aliases опций
- [Справочник конфигурации](./configuration-reference.md) — разделы конфигурации `pdf`, `hwp`, `voice` и `scholar`
