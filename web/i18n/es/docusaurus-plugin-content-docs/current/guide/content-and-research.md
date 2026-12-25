---
title: "Guía: Flujos de contenido e investigación"
sidebar_label: Descripción general
description: Elige la ruta adecuada de oh-my-agent, con sus requisitos previos, para extraer PDF, HWP y Office, trabajar con voz, investigar bibliografía y la web, crear diapositivas, imágenes, vídeo, explicaciones de código, diagramas, investigación de mercado, resúmenes, traducción y redacción académica.
---

# Flujos de contenido e investigación

Elige según el artefacto que necesitas y después usa el comando o punto de entrada de habilidad más pequeño que produzca un resultado revisable. Usa la guía enlazada cuando una capacidad tenga una página propia.

| Necesidad | Punto de entrada | Requisitos previos | Primer resultado | Guía |
|---|---|---|---|---|
| Extraer un PDF | habilidad `oma-pdf` o los comandos `uvx opendataloader-pdf` de abajo | `uv` (para `uvx`), Java 11+; Bun para escaneos en coreano e inglés | Markdown, texto, JSON o un informe breve de extracción | [abajo](#extract-pdf-content) |
| Extraer archivos HWP, Word, Excel o PowerPoint | habilidad `oma-hwp` y `bunx kordoc@latest` | Bun | Markdown o JSON/chunks estructurados | [abajo](#extract-hwp-family-documents) |
| Generar voz o transcribir audio | `/oma-voice`, `oma voice` | App Voicebox en `127.0.0.1:17493` o VoiceStudio en `127.0.0.1:3900` | Audio con manifest, o `transcript.md` con manifest | [abajo](#generate-speech-or-transcribe-audio) |
| Buscar y validar artículos | `oma scholar` | ninguno; opcionales `S2_API_KEY`, `OPENALEX_API_KEY` | Resultados de búsqueda, un sidecar recuperado o un informe de lint | [abajo](#search-and-validate-scholarly-material) |
| Buscar en la web u obtener una página | habilidad `oma-search`, `oma search` | opcionales Chrome, `curl_cffi` de Python, `yt-dlp`, `gh` (compruébalo con `oma search doctor`) | JSON en stdout | [Comandos CLI: search](../cli-interfaces/commands.md#search) |
| Crear una presentación | habilidad `oma-slide` y `oma slide` | Chrome u `OMA_CHROME_PATH` | Diapositivas HTML validadas y exportaciones opcionales | [abajo](#slides-and-presentations) |
| Generar imágenes | habilidad `oma-image`, `oma image generate` | uno de `POLLINATIONS_API_KEY`, `codex login` o un `agy` con sesión iniciada | Imágenes y `manifest.json` bajo `.agents/results/images/` | [Generación de imágenes](./image-generation.md) |
| Crear un vídeo corto, explicativo o de demostración | `/video`, `oma video` | Node.js 22+, FFmpeg y después `oma video doctor --install` | Un directorio de ejecución bajo `.agents/results/videos/`; un MP4 tras `oma video render` | [Generación de vídeo](./video-generation.md) |
| Explicar un cambio o un tema en una sola página | `/explain`, `oma explain` | git para el modo de cambios; `gh` para referencias de PR | HTML autocontenido bajo `.agents/results/explain/` | [Explicador de código](./code-explainer.md) |
| Grafo de conocimiento interactivo de una base de código o una wiki | `/explain` (ruta `understand-anything`) | `.ua/knowledge-graph.json` existente para las consultas; Bun (y Node.js 22+) para compilar el plugin | Grafo de conocimiento en `.ua/`, guía de onboarding, superposición de diffs o panel en `127.0.0.1` | [Explicador de código](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Diagrama de arquitectura interactivo | `/architecture` (ruta estructural) | Node.js 18+ | Bloque Mermaid y `.archify.html` de la habilidad upstream `archify` | [Motor de diagramas](./diagram-engine.md) |
| Póster de stack tecnológico con logotipos de proveedores | `/architecture` (ruta stack) | Python 3.9+, red para los logotipos | Bloque Mermaid y `.stack.html` de la habilidad upstream stack-diagram | [Motor de diagramas](./diagram-engine.md#stack-posters-stack-diagram) |
| Investigación de mercado en comunidades | habilidad `oma-market`, `oma market` | Python 3.12+ | Un informe bajo `.agents/results/market/` | [Investigación de mercado](./market-research.md) |
| Resumir conversaciones de agentes | `/recap`, `oma recap` | ninguno | JSON de recap desde el CLI; un recap en Markdown fechado desde `/recap` | [abajo](#recap-agent-conversations) |
| Revisar o corregir textos de producto | `/unslop` | habilidad `oma-unslop` | Hallazgos o texto revisado | [Revisión de textos](../core-concepts/workflows.md#unslop) |
| Traducir o revisar prosa localizada | habilidad `oma-translation` | ninguno | Texto en el idioma de destino o revisión respaldada por evidencia | [abajo](#translate-or-review-localized-content) |
| Redactar o auditar prosa académica | habilidad `oma-academic-writing` | ninguno | Borrador, revisión o informe de cumplimiento con Claim-Evidence Map | [abajo](#draft-or-audit-academic-writing) |

Cada comando `oma` nombrado abajo es un comando público registrado. `uvx`, `bunx` y `bun` son herramientas externas de conversión documentadas por las habilidades que las gestionan. Las demás [habilidades](../getting-started/glossary.md#skill) son puntos de entrada de lenguaje natural o de comando de barra; no existe un comando independiente `oma pdf`, `oma hwp`, `oma translation` ni `oma academic-writing`.

## Extraer contenido PDF {#extract-pdf-content}

Usa la habilidad `oma-pdf` cuando la entrada sea un PDF y la salida necesite una estructura legible para una persona, un LLM o un pipeline de recuperación. La habilidad examina primero la capa de texto antes de elegir extracción estándar o etiquetada, o una ruta de OCR si es un escaneo.

Para comprobar rápidamente la capa de texto, muestra un rango pequeño de páginas sin crear un archivo de salida:

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Para extraer Markdown:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Elige un rango con `--pages` para documentos grandes. Si la capa de texto es legible, mantén la extracción estándar. Si existe estructura etiquetada pero el orden de lectura es incorrecto, vuelve a intentarlo con `--use-struct-tree`; para tablas rotas, prueba kordoc (`--ocr-mode off`), `--table-method cluster` o `--markdown-with-html` antes de cambiar a OCR.

Sin Java o `uv`, un PDF con texto se convierte igualmente con kordoc. Puede perder algunos títulos y mezclar el orden del texto en páginas con varias columnas y recuadros, así que usa la ruta con Java cuando puedas. Mantén `--ocr-mode off`: una vez descargado el modelo de OCR, el valor por defecto también lee las imágenes y puede tardar 100 segundos en lugar de 1,5.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

Con un PDF escaneado o basado en imágenes, comprueba primero el idioma. kordoc lee escaneos en coreano e inglés sin servidor. Con otras escrituras imprime caracteres sin sentido y aun así termina con éxito. El texto coreano pierde muchos espacios entre palabras.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Para cualquier otra escritura, o para fórmulas y descripciones de imágenes, inicia el servidor híbrido y después ejecuta el conversor híbrido:

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

En un segundo terminal, define el directorio de salida y ejecuta el conversor:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

El artefacto correcto es el archivo Markdown o de texto del directorio de salida elegido, acompañado por el número de páginas y cualquier nota de calidad. Los PDF cifrados requieren una copia desbloqueada o una contraseña. Los archivos grandes pueden necesitar rangos de páginas y directorios de salida separados para que las ejecuciones repetidas no sobrescriban el mismo nombre base. No trates las conjeturas del OCR como hechos de la fuente; informa de las tablas inciertas o ausentes.

## Extraer documentos HWP y Office {#extract-hwp-family-documents}

Usa `oma-hwp` para archivos `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` y `.pptx`. Ejecuta `kordoc` mediante Bun y escribe todas las tablas como tablas GFM con barras verticales. Lee estos archivos y no los crea ni los edita; un PPTX que vaya a convertirse en presentación corresponde a `oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Usa un directorio de salida explícito para un lote:

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

La salida predeterminada es Markdown. Para un AST estructurado usa `bunx kordoc@latest "<input.hwp>" --format json`; para fragmentos orientados a recuperación usa `--format chunks`. Las opciones de conversión `--dedupe-headers`, `--keep-empty-cols` y `--inline-images` controlan casos habituales de tablas e imágenes. Comprueba encabezados, tablas anidadas o combinadas, listas, imágenes, notas al pie y enlaces antes de entregar el resultado a otra skill.

`bun` y `bunx` son requisitos previos; la primera ejecución instala unos 400 MB. Una salida vacía puede indicar contenido escaneado como imagen; vuelve a ejecutar con `--ocr-mode on`, que incluye OCR en coreano e inglés y descarga un modelo de unos 18 MB la primera vez. Para un documento HWP protegido con contraseña, pásala en `KORDOC_PASSWORD`; un archivo de Office bloqueado no se puede abrir. El material limitado por DRM puede quedar incompleto. Las entradas PDF corresponden a `oma-pdf`.

## Generar voz o transcribir audio {#generate-speech-or-transcribe-audio}

`oma voice` convierte texto en un archivo WAV y un archivo de audio en una transcripción, con la aplicación local Voicebox o un backend VoiceStudio:

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

En un agente, `/oma-voice` elige la voz, pregunta lo que tenga que preguntar y ejecuta estos comandos:

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

La voz necesita un perfil de voz; la transcripción no. Voicebox divide él mismo los textos largos, así que se pueden enviar tal cual hasta 50.000 caracteres. Un archivo de audio se genera sin reproducirlo; solo las notificaciones suenan en voz alta. La transcripción acepta audio de hasta 30 minutos. Los dos comandos escriben un manifest y, sin `--output-file`, dejan el resultado bajo `.agents/results/voice/`; las opciones están en [`oma voice`](../cli-interfaces/commands.md#voice). El modo de notificación normalmente se queda en Voicebox Captures y no escribe un archivo de audio local.

Las notificaciones y las voces nuevas usan el endpoint MCP local de Voicebox, `http://127.0.0.1:17493/mcp`. La configuración de primer uso registra Voicebox en el agente y la aplicación de escritorio de Voicebox proporciona los perfiles de voz. La skill descubre los nombres reales de las herramientas MCP con `tools/list` y después usa `voicebox_speak` y `voicebox_list_profiles`. Si no hay ningún perfil, crea uno en Voicebox o pide al agente que diseñe uno (clonar una voz requiere el permiso de su propietario). Si el servidor no está disponible, comprueba el endpoint de salud local y reinicia Voicebox antes de reintentarlo.

Para usar [VoiceStudio](https://github.com/debpalash/VoiceStudio) en su lugar, establece `voice.backend` como `voicestudio` en `.agents/oma-config.yaml`, o déjalo en `auto` para usar VoiceStudio siempre que Voicebox no esté en ejecución. La skill carga la skill upstream `voicestudio`, usa los ID de perfil de VoiceStudio y pregunta antes de clonar o diseñar una voz o de descargar un modelo. La narración de `oma video` sigue la misma configuración.

## Buscar y validar material académico {#search-and-validate-scholarly-material}

Usa el CLI `oma scholar` para sidecars de Knows y metadatos de artículos. Search y resolve son operaciones de descubrimiento; `get` recupera un registro o una sección seleccionada; `lint` es el control previo a compartir.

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

`search` consulta Knows y OpenAlex a la vez, y Semantic Scholar cuando OpenAlex no tiene resultados. `--section` puede solicitar `statements`, `evidence`, `relations`, `artifacts` o `citation`. Usa `--lenient` cuando durante el ensamblado local esperes referencias cruzadas colgantes; usa `--fail-on-warning` como gate estricto de CI. Un resultado de búsqueda o un sidecar recuperado es evidencia de descubrimiento, no una afirmación de que el artículo respalde todas las conclusiones. Genera o revisa el sidecar en el agente y ejecuta `oma scholar lint` antes de compartirlo. `cite` imprime una referencia BibTeX, APA o IEEE (`--style`) para un DOI o `arXiv:<id>` a partir del registro de su agencia DOI; un campo que falte en ese registro se omite.

Si un servicio remoto agota el tiempo, reintenta una consulta más amplia o permite el fallback del CLI; `--always-fallback` consulta Semantic Scholar incluso cuando OpenAlex tiene resultados. Un 429 de Semantic Scholar puede ser un límite del grupo anónimo; reintenta más tarde o define `S2_API_KEY`. Sin clave, OpenAlex permite unas 100 búsquedas al día, compartidas por todos los que usan tu dirección IP; una `OPENALEX_API_KEY` gratuita te da 1.000 propias. Si un sidecar tiene un error de enum de procedencia, usa `tool`, `person` u `org`; si persisten advertencias de densidad de relaciones, añade relaciones de evidencia respaldadas solo donde la fuente las admita.

## Diapositivas y presentaciones {#slides-and-presentations}

Usa `oma-slide` cuando el entregable sea una presentación de escenario fijo. La skill de autoría escribe fragmentos HTML a 1920×1080; el CLI valida la geometría, empaqueta el deck y lo exporta.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Exporta solo después de validar:

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Usa `--slide <file>` para comprobar una sola diapositiva y `--report-file <path>` con salida JSON cuando otro proceso necesite los hallazgos. `slide import pptx <file>` inicia un flujo de importación; `slide asset fetch-video <url>` descarga un recurso de vídeo; `slide style list|preview|get <slug>` inspecciona estilos. La validación y la exportación necesitan Chrome/puppeteer; define `OMA_CHROME_PATH` cuando el ejecutable no se pueda descubrir. Si la validación no converge después de tres iteraciones de autocorrección, usa los hallazgos de geometría informados para editar el fragmento afectado.

En un PPTX, el texto está en cuadros de texto sobre una imagen de cada diapositiva, así que puedes editarlo. Un texto se queda en la imagen cuando un cuadro de texto no se vería como la diapositiva: texto girado, recortado, tapado, con sombra, justificado o con degradado, texto de derecha a izquierda y texto en SVG, canvas o `content` de CSS. Las formas, los gráficos y las marcas de lista siempre forman parte de la imagen. La exportación indica cuántos textos se pueden editar, cuántos se quedaron en la imagen y qué fuentes usan. Un ordenador sin esas fuentes muestra otra, de modo que las líneas se alargan o se cortan en otro sitio. Instala allí las fuentes o exporta con `--pictures-only`, que deja todo el texto en las imágenes.

### PowerPoint editable (ruta native-pptx) {#editable-powerpoint-native-pptx-route}

Cuando el entregable debe ser un archivo PowerPoint editable, `oma-slide` cambia a su ruta `native-pptx`. La misma ruta cubre rellenar o editar un PPTX existente conservando su diseño, convertir un PDF, DOCX, XLSX o una URL en un deck, crear una marca, un estilo, un layout o una plantilla de deck reutilizables, y la salida PPTX o MP4 narrada. Los decks web, animados y de Canva siguen en la ruta HTML de arriba.

La ruta ejecuta la habilidad upstream [ppt-master](https://github.com/hugohe3/ppt-master) (MIT, de Hugo He) sin modificarla. `oma-slide` usa la copia instalada para tu runtime; si no hay ninguna, carga para la tarea [la versión que OMA ha revisado](../core-concepts/skills.md#skills-from-other-repositories).

ppt-master redacta páginas SVG y exporta formas DrawingML nativas, cuadros de texto, gráficos y tablas, así que el PPTX queda en la carpeta `exports/` del proyecto, bajo `.agents/results/slides/<session-id>/`. Sus scripts de Python necesitan los paquetes del `requirements.txt` de la habilidad; `oma-slide` pregunta antes de instalarlos en un entorno virtual de `uv`. Si lo rechazas, ofrece en su lugar la ruta HTML. Las imágenes de IA de esta ruta se generan con `oma-image`, y las puertas y la pantalla de confirmación propias de ppt-master deciden el resto del flujo.

## Recaps de conversaciones de agentes {#recap-agent-conversations}

Usa `/recap` (o pide un recap al agente) para resúmenes de trabajo basados en evidencia; ejecuta `oma recap` para recopilar el historial. Una fecha de calendario y una ventana móvil son entradas diferentes:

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

Estos comandos imprimen el historial recopilado (texto en la terminal por defecto, JSON con `--json` o un diagrama de Gantt de Mermaid con `--mermaid`), y `--graph` abre en su lugar un grafo interactivo en el navegador; el CLI en sí no escribe ningún archivo. `/recap` guarda el recap en Markdown bajo `.agents/results/recap/`, normalmente como `{date}.md` para un recap diario o `{start-date}~{end-date}.md` para un rango. El recap agrupa por contenido del trabajo, separa el trabajo solicitado y en curso del completado y registra la falta de historial de herramientas. Usa `--top` o `--sort` cuando el informe necesite una vista más acotada. Si el CLI no está disponible, la habilidad puede usar el fallback de historial de Claude documentado, pero debe indicar la cobertura reducida de la fuente.

Usa `oma retro` para una retrospectiva de ingeniería basada en Git. Responde a una pregunta distinta de la recapitulación de conversaciones y puede comparar ventanas contiguas con `--compare`.

## Traducir o revisar contenido localizado {#translate-or-review-localized-content}

Usa `oma-translation` para strings de UI, documentación, informes, copy de marketing o prosa académica. Invócala en lenguaje natural o con el punto de entrada `/oma-translation`; no existe un comando público `oma translation`.

Indica a la habilidad la fuente, el locale de destino, el tipo de contenido y si se trata de traducción, revisión o sincronización con un diff de fuente. Carga un perfil de idioma coincidente cuando existe, conserva placeholders, enlaces, estructura Markdown y sintaxis protegida, y sigue las traducciones hermanas y el glosario del proyecto. Para un documento largo o una revisión también aplica la rúbrica de traducción. Si no existe un perfil para el destino, usa las reglas compartidas e informa de ese límite una vez.

Para documentación, traduce la página estable en inglés después de fijar sus anclas y ejemplos de comandos. Mantén exactos los nombres de CLI, flags, rutas, variables de entorno y bloques de código; traduce la explicación que los rodea y comprueba la estructura de la página de destino frente a la inglesa. Un significado ambiguo de la fuente debe marcarse, no adivinarse en silencio.

## Redactar o auditar prosa académica {#draft-or-audit-academic-writing}

Usa `oma-academic-writing` para ensayos, informes, revisiones bibliográficas, análisis, resúmenes ejecutivos, conclusiones y revisiones, escritos en el idioma en que se entregan. Selecciona un modo y proporciona la rúbrica o las restricciones de la fuente:

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` devuelve prosa, Writing Notes y un Claim-Evidence Map. `revise` devuelve los bloques original y revisado junto con cambios concretos. `review` devuelve hallazgos PASS/FAIL sobre estructura de frases, verbos, hedging, especificidad, patrones anti-IA, claridad de párrafos, ritmo y alineación entre claims y evidencia. La skill lee por completo un borrador existente para revise/review, debilita o elimina claims sin respaldo y escribe en el idioma en que se entrega el trabajo.

Usa `oma scholar` para descubrir fuentes y evidencia del sidecar antes de redactar. Si falta una cita o una rúbrica, marca el claim como pendiente o solicita la restricción que falta; no llenes el hueco con una fuente inventada. Devuelve la prosa con su mapa de evidencia o informe de auditoría para que quien lea pueda rastrear los claims.

## Lista de recuperación

| Síntoma | Siguiente acción |
|---|---|
| La salida está vacía o tiene una estructura incorrecta | Comprueba el tipo de entrada y elige el modo etiquetado, de tablas u OCR para PDF; en HWP y Office verifica Bun y vuelve a procesar las páginas de solo imagen con `--ocr-mode on`. |
| Una habilidad local no puede conectarse | Comprueba el servicio o CLI local propietario (`Voicebox`, `Chrome`, `uvx`, `bunx`) antes de cambiar la solicitud de contenido. |
| Un resultado de investigación es escaso | Amplía la consulta, inspecciona el estado del fallback o la fuente y conserva la incertidumbre en el informe. |
| Falla una exportación de diapositivas | Ejecuta `oma slide validate --workspace <dir> --output json`, corrige los hallazgos de geometría o fuentes y exporta de nuevo. |
| Un recap exagera la finalización | Vuelve a comprobar registros de verificación y artefactos; un prompt o una invocación de herramienta por sí solos no demuestran finalización. |
| Una traducción cambia la sintaxis del código | Restaura los nombres protegidos y vuelve a ejecutar las comprobaciones de estructura antes de revisar la calidad de la prosa. |
| La prosa académica contiene claims sin respaldo | Elimina o matiza el claim, añade evidencia por la ruta de scholar y vuelve a ejecutar el Claim-Evidence Map. |

## Próximos pasos

- [Generación de imágenes](./image-generation.md), [Generación de vídeo](./video-generation.md), [Explicador de código](./code-explainer.md), [Motor de diagramas](./diagram-engine.md) e [Investigación de mercado](./market-research.md): las guías de las capacidades de la tabla anterior
- [Comandos CLI](../cli-interfaces/commands.md) y [Opciones CLI](../cli-interfaces/options.md): todas las rutas de CLI registradas y sus alias de opciones
- [Referencia de configuración](./configuration-reference.md): las secciones de configuración `pdf`, `hwp`, `voice` y `scholar`
