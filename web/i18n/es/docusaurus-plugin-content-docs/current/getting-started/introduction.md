---
title: Introducción
description: Descripción completa de oh-my-agent, el framework de orquestación multiagente que convierte asistentes de programación basados en IA en equipos de ingeniería especializados con paquetes de habilidades, definiciones de subagentes, carga progresiva de habilidades y portabilidad entre IDEs.
---

# Introducción

oh-my-agent es un framework de orquestación multiagente para IDEs y herramientas CLI con IA. En lugar de depender de un único asistente de IA para todo, oh-my-agent reparte el trabajo entre paquetes de habilidades y roles canónicos de despacho. Los archivos de definición de subagentes versionados, uno por rol, definen perfiles reutilizables para implementación, revisión, planificación, depuración, documentación, investigación e infraestructura. `research-explorer.md` se asigna al rol canónico `explore`.

OMA proporciona comprobaciones mecánicas cuando las invocas o cuando seleccionas un flujo de trabajo que las incluye. `oma verify agent <agent-type>` ejecuta las comprobaciones del tipo de agente seleccionado; `/oma-mode` añade un bucle de [juez](./glossary.md#judge) sobre criterios de finalización; los hooks Stop habilitados de los proveedores (la [puerta de parada](./glossary.md#stop-gate)) pueden mantener abierto un flujo de trabajo mientras se ejecutan sus comprobaciones configuradas. Cargar una habilidad por sí solo no establece la aceptación, y un prompt normal no ejecuta automáticamente todas las puertas del flujo de trabajo. Usa los criterios de aceptación del flujo de trabajo y los archivos resultantes para decidir qué está completo.

Todo el sistema vive en un directorio `.agents/` portable dentro de tu proyecto. Puedes cambiar entre Claude Code, Codex CLI, Antigravity CLI o IDE, Cursor, OpenCode y otras herramientas compatibles, y la configuración de tus agentes viaja con el código.

Empieza con [Elige una configuración](./choose-setup.md): carga una habilidad para una tarea en tu agente actual, selecciona un preset de habilidades del runtime para hooks y flujos de trabajo, o instala el plugin de Claude Code. La carga temporal de habilidades proporciona instrucciones y archivos de apoyo; las dependencias de CLI, de reglas de proyecto y de servicios externos siguen siendo explícitas. La instalación del runtime crea la [SSOT](./glossary.md#ssot) y las integraciones de proveedores.

Usa [Inicio rápido](./quick-start.md) para una primera tarea y sus comprobaciones observadas. `oma doctor` comprueba una instalación del runtime; [Valores predeterminados importantes](./important-defaults.md) explica sus proveedores y su configuración. Pasa a `/work` cuando haga falta coordinación y las habilidades que referencia estén instaladas.

---

## El paradigma multiagente

Los asistentes de programación tradicionales basados en IA suelen gestionar frontend, backend, base de datos, seguridad e infraestructura desde un único contexto de prompt. Esto puede causar:

- **Dilución del contexto**: cargar conocimiento de todos los dominios desperdicia la ventana de contexto.
- **Propiedad poco clara**: una tarea entre dominios no tiene un límite explícito para cada parte.
- **Coordinación manual**: las funcionalidades complejas que abarcan varios dominios necesitan handoffs elegidos por el host o el usuario.

OMA asigna dominios a habilidades y dirige el trabajo de las tareas a agentes:

1. **Cada habilidad tiene un dominio principal.** La habilidad frontend conoce React/Next.js, shadcn/ui, TailwindCSS v4 y la arquitectura FSD-lite. La habilidad backend conoce el patrón Repository-Service-Router, las consultas parametrizadas y la autenticación JWT. Los dominios pueden solaparse en sus límites, así que usa los criterios de aceptación de la tarea para decidir cuándo hace falta una segunda habilidad o un flujo de trabajo coordinador.

2. **Los agentes pueden ejecutarse en paralelo.** Mientras un agente backend construye una API, un agente frontend puede trabajar en su propio workspace. El orquestador coordina mediante archivos duraderos y acotados a la ejecución, y registros de verificación (receipts).

3. **La orientación de calidad está integrada.** Las habilidades incluyen listas de comprobación de dominio, playbooks de errores y reglas de [charter](./glossary.md#charter). El preflight del charter acota el alcance antes de escribir código; la revisión de QA se ejecuta cuando el flujo de trabajo seleccionado la incluye o cuando la solicitas.

---

## Catálogo actual: habilidades, definiciones y flujos de trabajo

El catálogo separa tres conceptos fáciles de confundir:

- **[Habilidades](./glossary.md#skill)**: los paquetes de conocimiento de dominio bajo `.agents/skills/*/SKILL.md`. Se enrutan desde la intención en lenguaje natural y cargan sus recursos progresivamente.
- **[Definiciones de agentes](./glossary.md#agent-definition)**: los archivos bajo `.agents/agents/`. Proporcionan personas de subagente nativas del proveedor y referencian una o más habilidades.
- **[Flujos de trabajo](./glossary.md#workflow)**: las definiciones de procesos bajo `.agents/skills/<name>/SKILL.md` (`metadata.oma-kind: workflow`). `oma-mode`, `work` y `ultrawork` son [persistentes](./glossary.md#persistent-workflow); los demás producen un informe y no mantienen activo el modo persistente.

Las secciones siguientes conservan el catálogo detallado de habilidades. Cuando cambia un nombre o una descripción, el frontmatter de `SKILL.md` activo es la autoridad.

Los archivos de definición versionados cubren los roles de runtime, un archivo por rol: `research-explorer.md` se asigna a `explore`, y los demás archivos de definición se asignan a los roles nombrados en [Agentes](../core-concepts/agents.md).

### Ideación, arquitectura y planificación

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-brainstorm** | Ideación centrada en el diseño | Explora la intención del usuario, propone 2-3 enfoques con análisis de compensaciones y produce documentos de diseño antes de escribir código. El flujo de trabajo `/brainstorm` ejecuta 7 pasos: Contexto, Preguntas, Enfoques, Diseño, Revisión a ciegas, Documentación (`docs/decisions/`) y transición a `/plan`. |
| **oma-architecture** | Especialista en arquitectura de sistemas | Límites de módulos, servicios y propiedad, análisis de compensaciones y síntesis de partes interesadas. Metodologías: enrutamiento diagnóstico, comparación de diseño doble, análisis de riesgo estilo ATAM, priorización estilo CBAM y registros de decisiones estilo ADR. Es consciente del coste por defecto. |
| **oma-pm** | Product manager | Descompone requisitos en tareas priorizadas con dependencias. Define contratos de API. Produce `.agents/results/plan-{sessionId}.json` como handoff para el orquestador; el orquestador crea el tablero de tareas y es su propietario. Admite conceptos de ISO 21500, marcos de riesgo ISO 31000 y gobernanza ISO 38500. |

### Implementación

| Agente | Rol | Stack y recursos |
|-------|------|-----------------|
| **oma-frontend** | Especialista en UI/UX | React, Next.js, TypeScript, TailwindCSS v4, shadcn/ui y arquitectura FSD-lite. Librerías: luxon (fechas), ahooks o @mantine/hooks (hooks), es-toolkit (utilidades), Jotai/Zustand (estado cliente), TanStack Query mediante hooks generados por orval (estado servidor), @tanstack/react-form + Zod (formularios), better-auth (auth) y nuqs (estado de URL). Recursos: `execution-protocol.md`, `tech-stack.md`, `tailwind-rules.md`, `snippets.md`, `angular-rules.md`, `error-playbook.md`, `checklist.md`. |
| **oma-backend** | Especialista en API y servidor | Arquitectura limpia (Router-Service-Repository-Models). Independiente del stack; detecta Python/Node.js/Rust/Go/Java/Elixir/Ruby/.NET a partir de los manifiestos del proyecto. JWT + Argon2id para auth. Presets incluidos: Python (Litestar con SQLAlchemy 2 (async) mediante Advanced Alchemy, modelos msgspec y auth JWT integrada), Node.js (NestJS + Prisma, probado con Vitest) y Rust (Axum + SQLx); un proyecto instalado con el preset anterior de FastAPI conserva FastAPI. Recursos: `execution-protocol.md`, `orm-reference.md`, `checklist.md`, `error-playbook.md`, además de la referencia de stack (`stack/` cuando existe; si no, el `variants/<language>/` correspondiente). Admite `/stack-set` para generar referencias `stack/` específicas del lenguaje. |
| **oma-mobile** | Móvil multiplataforma | Flutter, Dart, Riverpod/Bloc para el estado, Dio con interceptores para llamadas API y GoRouter para navegación. Arquitectura limpia: domain-data-presentation. Material Design 3 (Android) + iOS HIG. Objetivo de 60fps. También admite React Native, iOS nativo con Swift (SwiftUI + `@Observable` en iOS 17+, `swift-openapi-generator` de Apple para clientes API y estructura `App/Core/Features/Shared`) y Android nativo con Kotlin (Jetpack Compose, Hilt y clientes `*Api` generados sobre Ktor). Recursos: `execution-protocol.md`, `tech-stack.md`, `checklist.md`, `error-playbook.md`; los archivos `stack.yaml`, `tech-stack.md` y `snippets.md` de cada plataforma (patrones de pantalla, estado, capa de datos y API) están en `variants/<platform>/`. La habilidad lee `stack/` cuando `/stack-set` lo ha generado y, si no, la variante correspondiente. |
| **oma-db** | Arquitectura de bases de datos | Modelado de bases SQL, NoSQL y vectoriales. Diseño de esquemas (3NF por defecto), normalización, índices, transacciones, planificación de capacidad y estrategia de copias de seguridad. Admite diseños conscientes de ISO 27001/27002/22301. Recursos: `execution-protocol.md`, `document-templates.md`, `anti-patterns.md`, `vector-db.md`, `migration-playbook.md`, `query-tuning.md`, `iso-controls.md`, `checklist.md`, `error-playbook.md`, `examples.md`. |

### Diseño

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-design** | Sistema visual y dirección de diseño | Define o revisa un sistema visual, `DESIGN.md` o una dirección de rediseño: decisiones de tipografía, layout, color, motion e interacción. Resuelve la intención de diseño del proyecto y carga una habilidad de diseño externa por operación (Interface Design para interfaces de producto, Impeccable para crítica, auditoría y pulido, Taste para el resto de la dirección de arte web); las tareas solo de documentación y de contrato de tokens se quedan en local. Conserva la marca, el stack y la cobertura de fuentes CJK existentes, con WCAG AA como objetivo de accesibilidad predeterminado. Solo pregunta por una decisión sustancial pendiente y presenta direcciones alternativas únicamente cuando hay una abierta. No escribe código de implementación; hace el handoff a `oma-frontend` u `oma-mobile`. Entradas opcionales de Stitch y getdesign. Recursos: `execution-protocol.md`, `external-design-skills.md`, `product-interface-review.md`, `redesign-protocol.md`, `design-md-spec.md`, `design-tokens.md`, `data-grid.md`, `asset-strategy.md`, `getdesign-fetcher.md`, `stitch-integration.md`, `checklist.md`, `error-playbook.md`. |

### Infraestructura, DevOps y observabilidad

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-tf-infra** | Infraestructura como código | Terraform multi-cloud (AWS, GCP, Azure, Oracle Cloud). Auth basada en OIDC, IAM con mínimo privilegio, policy-as-code (OPA/Sentinel) y optimización de costes. Admite controles de IA ISO/IEC 42001, continuidad ISO 22301 y documentación de arquitectura ISO/IEC/IEEE 42010. Recursos: `multi-cloud-examples.md`, `cost-optimization.md`, `policy-testing-examples.md`, `iso-42001-infra.md`, `checklist.md`. |
| **oma-dev-workflow** | Automatización de tareas de monorepo | mise task runner, pipelines CI/CD, migraciones de base de datos, coordinación de releases, hooks de Git y validación pre-commit. También configura las herramientas de lint, formato y typecheck específicas del lenguaje, y commitlint. Recursos: `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md` (migraciones, generación de clientes API, builds de i18n), `release-coordination.md`, `troubleshooting.md`. |
| **oma-observability** | Router de observabilidad basado en intención | Cobertura de señales MELT+P (métricas/logs/trazas/perfiles/coste/auditoría/privacidad), ajuste de transporte (UDP/MTU, OTLP gRPC frente a HTTP, topología de Collector, muestreo), propagación de W3C Trace Context, gestión de SLO y alertas por burn rate, forense de incidentes (localización en 6 dimensiones) y metaobservabilidad (salud propia, sincronización de reloj, cardinalidad, retención). Los recursos se cargan según sus triggers; Fluentd, Fluent Bit u OTel Collector se eligen según los requisitos de carga de trabajo, de plugins y operativos. |

### Calidad y depuración

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-qa** | Aseguramiento de calidad | Auditoría de seguridad (OWASP Top 10), análisis de rendimiento, accesibilidad (WCAG 2.2 AA) y revisión de calidad de código. Severidad: CRITICAL/HIGH/MEDIUM/LOW con archivo:línea y código de remediación. Admite características de calidad ISO/IEC 25010 y alineación de pruebas ISO/IEC 29119. Los escaneos basados en escáneres y las pruebas de penetración corresponden a `oma-security`. Recursos: `execution-protocol.md`, `iso-quality.md`, `checklist.md`, `error-playbook.md`. |
| **oma-debug** | Diagnóstico y corrección de bugs | Metodología reproduce-first. Análisis de causa raíz, correcciones mínimas, pruebas de regresión obligatorias y búsqueda de patrones similares. Usa herramientas MCP de inteligencia de código (`oma-code`, Serena o Gortex) para rastrear símbolos. Recursos: `execution-protocol.md`, `bug-report-template.md`, `error-playbook.md`. |
| **oma-refactor** | Refactorización que conserva el comportamiento | Reestructuración incremental segura con redes de pruebas de caracterización. Selección de hotspots (complejidad × churn), selección de code smells/SATD, reversión con el método Mikado si falla, expand-contract para cambios con estado y pasos pequeños solo de refactorización (sin mezclar cambios de comportamiento). Transformaciones engine-first (renombrado del IDE, jscodeshift/ast-grep), métricas mediante `lizard` / `radon` ya instalados. La legibilidad es el criterio de éxito; las métricas son indicadores indirectos. |

### Localización, coordinación y git

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-translation** | Traducción contextual | El método de traducción tiene cuatro pasos: leer el significado y la sintaxis protegida, elegir el registro, reconstruir en el idioma objetivo y conservar el estilo del autor donde corresponda. Los perfiles por idioma (`resources/lang/{code}.md`) contienen reglas de registro y tipografía. Recursos: `translation-rubric.md`, `anti-ai-patterns.md`, `style-skills.md`, `lang/{ko,ja,zh,en}.md`. |
| **oma-orchestration** | Coordinador multiagente automatizado | Lanza subagentes CLI en paralelo, coordina mediante archivos duraderos de sesión, tablero, progreso y resultados, y supervisa los bucles de verificación. Límites: 3 agentes a la vez, 3 intentos por tarea (el original, los reintentos y las hipótesis de exploración juntos) y 2 rondas de revisión por cambio. Selecciona las referencias de habilidades de cada tarea y las registra como notas del coordinador. Incluye un bucle de revisión entre agentes y evidencia de sesión opcional. Recursos: `subagent-prompt-template.md`. |
| **oma-scm** | Gestión de configuración de software (SCM) + Git | Gestiona estrategias de ramas, flujos de merge/rebase/conflicto, worktrees, líneas base y seguimiento del estado de releases. También guía mensajes Conventional Commit con staging seguro; los trailers de coautor proceden de la configuración efectiva `scm.co_author` cuando está habilitada. |

### Búsqueda, retrospectiva y procesamiento de documentos

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-search** | Router de búsqueda para fuentes externas | Selecciona una ruta principal por solicitud: `docs` (Context7 y, cuando hace falta, descubrimiento del sitio oficial), `web` (el proveedor configurado: `native`, `brave` o `exa`), `code` (`oma search code` sobre `gh`/`glab`) o `fetch` (una URL conocida). Devuelve las fuentes con la ruta, el proveedor real, el estado de lectura del contenido, la evidencia de apoyo y las limitaciones; no asigna puntuaciones numéricas de confianza. Solo se añade otra ruta cuando una laguna de evidencia lo requiere, y un proveedor explícito que falla se notifica, no se sustituye en silencio. Flags: `--docs`, `--code`, `--web`, `--strict`, `--wide`, `--gitlab`. La navegación de código local usa las herramientas de código configuradas. |
| **oma-recap** | Retrospectiva de trabajo entre herramientas | Analiza historiales de conversación de Grok, Claude, Codex, Qwen, Cursor y Antigravity. Resuelve entradas de fecha/ventana en lenguaje natural, agrupa por contenido del trabajo (por proyecto en ventanas de 3 días o más), extrae temas, renderiza resúmenes diarios o por periodo y registra cuándo la CLI limita a 30 días una ventana solicitada. |
| **oma-hwp** | HWP y Office → Markdown | Conversión de HWP/HWPX/HWPML, DOCX, XLSX y PPTX mediante `bunx kordoc@latest`. Conserva headings, tablas (incluidas las anidadas), notas al pie, hipervínculos e imágenes. Escribe las tablas como tablas pipe GFM. Solo lectura. |
| **oma-pdf** | PDF → Markdown | Conversión de documentos PDF mediante `uvx opendataloader-pdf`. Conserva headings, tablas, listas e imágenes; escaneos en coreano e inglés con `kordoc`, otras escrituras con el modo híbrido OCR; necesita Java 11+. |

### Redacción académica y de investigación

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-academic-writing** | Prosa académica de nivel publicable | Redacta, revisa y audita ensayos, informes, abstracts, resúmenes ejecutivos, conclusiones y revisiones bibliográficas. Aplica la orientación sobre estructura de la oración (ritmo, comienzos, cohesión del párrafo), la orientación sobre verbos (`academic-verb-guide.md`: significado exacto y fuerza de la evidencia), hedging ajustado a la evidencia y la auditoría de prosa anti-IA. Cita las restricciones de la rúbrica proporcionada antes de juzgar, y usa un Claim-Evidence Map y reverse outlining. Modos: `draft` / `revise` / `review`. |
| **oma-scholar** | Compañero de sidecars de artículos de investigación | Busca, genera, valida, revisa y compara artículos académicos mediante la especificación de sidecars `.knows.yaml` de Knows (v0.9.0 / `paper@1`). Acceso eficiente a claims/evidencia/relaciones (~700 tokens solo para claims frente a ~10K para el PDF completo). `oma scholar search/resolve/get/lint` sobre knows.academy y OpenAlex, con Semantic Scholar cuando OpenAlex no tiene nada. Anti-fabricación: omite campos desconocidos en lugar de adivinarlos. |

### Seguridad

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-security** | Escaneo y validación de seguridad | Escanea código fuente de aplicaciones, habilidades de agentes y componentes MCP, valida hallazgos y configura gates de escaneo. Por defecto, el propio agente lee el código fuente de aplicaciones o los diffs (Cloudflare `security-audit`, Deepsec o Cisco AI Deep SAST cuando el usuario nombra uno o acepta el coste), Cisco Skill Scanner revisa los paquetes de habilidades de agentes y Cisco MCP Scanner los componentes MCP. Las pruebas de penetración en runtime no tienen motor predeterminado: una prueba de penetración de un despliegue web de prueba acotado solo se ejecuta ante una solicitud explícita de ARTEX, en una plataforma ARTEX aportada por el usuario y revisada. Usa `oma-qa` para revisiones de calidad amplias y las habilidades de dominio para la remediación. |

### Documentación y metaherramientas

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-docs** | Detector de drift documental | El modo `verify` comprueba de forma determinista `docs/**/*.md` para detectar referencias rotas (rutas de archivos y scripts) y termina con 0/1; el modo `sync` relaciona un diff de Git con documentos candidatos y prepara propuestas de parches del host LLM confirmadas por documento (nunca se aplican automáticamente). La comprobación de URL se delega en `lychee`; la CLI emite JSON estructurado y el host LLM hace toda la síntesis (sin llamadas al SDK del proveedor). Nunca modifica `.agents/`. |
| **oma-skill-creation** | Especialista en autoría de habilidades | Crea, actualiza y audita habilidades OMA. Escribe solo lo que un modelo no puede saber por sí mismo, como un único procedimiento con comandos y archivos reales, y nombra la habilidad vecina que toma el relevo. Ejecuta `oma skill lint` y `oma skill audit` para detectar referencias rotas y colisiones de descripción (aviso ≥ 60%, fallo ≥ 75% de similitud TF-IDF). Mueve el detalle largo de variantes a `resources/`. |
| **oma-explanation** | Explicador de cambios y temas | Convierte un diff, PR, rama o rango de commits en un explicador HTML autocontenido y offline con Background, Intuition, Code y Quiz, o explica un tema como una hoja visual de una página. El modelo escribe un borrador, `oma explain render` escribe la página en `.agents/results/explain/`, `oma explain validate` la comprueba y `oma explain render --open` la abre. |

### Investigación de mercado

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-market** | Inteligencia de señales de comunidad | Ejecuta el motor upstream `last30days` (Reddit con votos y comentarios reales, X, transcripciones de YouTube, TikTok, HN, Polymarket, GitHub, arXiv, Techmeme, Bluesky, web y más) mediante `oma market run`; el motor se instala con la skills CLI (`oma market update`), y oma aplica `detect-trap` en cada ejecución, clasifica la intención (pain / trend / competitor / discovery) y añade secciones SWOT / Porter's 5F / PESTEL. Emite un brief conforme a LAW en `.agents/results/market/{slug}-{YYYYMMDD}.md`. |

### Generación de medios y contenido

| Agente | Rol | Capacidades principales |
|-------|------|-------------------------|
| **oma-image** | Router de imágenes multi-proveedor | Usa el primer proveedor disponible o los compara todos: Codex (mediante ChatGPT OAuth, CLI-first), Antigravity (mediante la CLI `agy` + Gemini Code Assist) y Pollinations (clave de API, las imágenes se pagan con su saldo de pollen). Resuelve el brief a partir de los detalles proporcionados y de valores predeterminados razonables, y solo pregunta por una decisión sustancial que falte; hasta 5 imágenes de referencia con Codex y 3 con Antigravity, guardrail de coste (confirmar a partir de ≥ $0.20) y `manifest.json` para reproducibilidad. Los ajustes están bajo `image:` en `.agents/oma-config.yaml`. CLI: `oma image generate`, `oma image edit` (un cambio descrito en una imagen, con Codex o Antigravity), `oma image doctor` y `oma image vendor list`. |
| **oma-slide** | Generador de decks HTML con animaciones | Genera presentaciones distintivas y sin "AI slop" en un escenario fijo de 1920×1080, después valida la geometría de forma determinista, crea un HTML autocontenido y exporta a PDF/PNG/PPTX mediante la CLI `oma slide`. Presets de estilo + plantillas marcadas, una fuente para cada idioma CJK, foco visible obligatorio y bucle de validación con un máximo de 3 autocorrecciones. Delega las imágenes en `oma-image`; exportación/importación opcional mediante Canva MCP. CLI: `oma slide create`, `oma slide style get`, `oma slide asset fetch-video`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`. |
| **oma-video** | Router de vídeos cortos, explainers y demos | Crea shorts/reels (9:16), explainers (16:9) y demos grabadas por una persona (16:9) mediante la CLI `oma video`. El bus determinista de recursos (`script.json` → `timing.json` → `render-spec.json`) alimenta un compositor HyperFrames gestionado; los proveedores pueden usar alternativas locales, mientras que la falta de composición/toolchain o los errores de renderizado hacen fallar la ejecución. Los visuales de stock se obtienen con `--visual stock`; un visual de slide necesita que `visual.ref` apunte a un deck existente. Una demo necesita `--polish` para producir un vídeo enmascarado y entregable; sin él, la salida es la captura sin procesar. La captura humana nunca automatiza credenciales. Los ajustes están bajo `video:` en `.agents/oma-config.yaml`. |
| **oma-voice** | TTS y STT local-first | Usa un Voicebox o VoiceStudio local mediante `oma voice` para archivos de voz y transcripciones, y el MCP de Voicebox para notificaciones habladas, sin llamadas cloud ni coste por llamada. TTS usa WAV por defecto y puede transcodificarse localmente a MP3. Voicebox divide él mismo los textos TTS largos (hasta 50.000 caracteres) y las entradas STT tienen un límite de 30 minutos; los archivos de voz y las transcripciones escriben un manifiesto. |

---

## Modelo de divulgación progresiva

oh-my-agent usa una arquitectura de habilidades de dos capas para evitar agotar la ventana de contexto:

**Capa 1: SKILL.md (cargada cuando se enruta la habilidad)**
Contiene la descripción de enrutamiento, los pasos con sus comandos, las reglas principales y las habilidades que se encargan de otros trabajos. Esto es todo lo que se carga cuando el agente no está trabajando activamente.

**Capa 2: resources/ (cargados bajo demanda)**
Contiene protocolos de ejecución, referencias de stack tecnológico, snippets de código, playbooks de errores, listas de comprobación y ejemplos. Solo se cargan cuando se invoca el agente para una tarea y, aun así, solo los recursos pertinentes al tipo de tarea (`context-loading.md` indica cuándo se lee cada uno).

Cuánto contexto ahorra esto depende de las habilidades y de la tarea, así que mídelo en lugar de suponer una cifra. Consulta las [matemáticas del ahorro de tokens](../core-concepts/skills.md#token-savings-math) para ver el script y qué cubren sus estimaciones.

---

## .agents/: la única fuente de verdad (SSOT)

Todo lo que oh-my-agent necesita vive en el directorio `.agents/`:

```text
.agents/
├── oma-config.yaml   # Shared preferences and provider/model settings
├── mcp.json          # MCP server configuration
├── skills/           # Skill and workflow directories + _shared resources
│   ├── _shared/      # Core resources used by all agents
│   ├── oma-{skill}/  # Per-skill SKILL.md + resources/variants
│   └── {workflow}/   # Workflow SKILL.md (metadata.oma-kind: workflow)
├── agents/           # Subagent definitions
├── hooks/            # Hook sources, including core/triggers.json
├── rules/            # Project rules projected into vendor files
├── results/          # Plans (plan-{sessionId}.json) and agent results
└── state/            # Active workflow state files
```

El directorio `.claude/` existe únicamente como capa de integración con el IDE. Contiene symlinks que apuntan a `.agents/`, además de hooks para la detección de palabras clave y el statusline HUD. El directorio `.agents/state/memories/` contiene el estado de coordinación en tiempo de ejecución durante las sesiones de orquestación (los proyectos antiguos recurren a la ruta heredada `.serena/memories/`).

Esta arquitectura hace que la configuración del agente sea:
- **Portable**: puedes cambiar de IDE sin reconfigurar.
- **Versionada**: puedes confirmar `.agents/` junto con el código.
- **Compartible**: el equipo obtiene la misma configuración de agentes.

---

## IDEs y herramientas CLI compatibles

oh-my-agent funciona con los IDEs y CLIs con IA seleccionados mediante la carga nativa de habilidades/prompts o archivos de integración generados:

| Herramienta | Método de integración | Agentes paralelos |
|------|-------------------|----------------|
| **Claude Code** | Habilidades nativas + herramienta Agent | Herramienta Agent para paralelismo real |
| **Antigravity CLI/IDE** | Habilidades cargadas automáticamente; ajustes MCP proyectados para `agy` | `oma agent spawn` |
| **Codex CLI** | Habilidades cargadas automáticamente | Peticiones paralelas mediadas por el modelo |
| **Cursor** | Habilidades cargadas automáticamente; reglas, hooks y agentes en `.cursor/` | `Task` (`/agent-name`) + `oma agent spawn` |
| **OpenCode** | Habilidades + puente de plugin en proceso + subagentes generados (`.opencode/agents/`) | `oma agent spawn --vendor opencode` |
| **Kimi Code CLI** | Habilidades cargadas automáticamente; hooks en `~/.kimi-code/`; MCP `oma-code` acotado al proyecto | `oma agent spawn --vendor kimi` |

El spawn de agentes se adapta a cada proveedor seleccionado mediante detección de proveedor y la configuración activa. Los runtimes del mismo proveedor pueden usar subagentes nativos; el trabajo entre proveedores recurre a `oma agent spawn`. Consulta [Ejecución paralela](../core-concepts/parallel-execution.md) para las reglas de despacho.

---

## Cómo fluye una solicitud

El hook de palabras clave, el inyector de habilidades y el hook Stop solo se ejecutan en hosts que tienen habilitada la integración de hooks. El hook de palabras clave y el inyector de habilidades se ejecutan en secuencia sobre el mismo prompt, y su contexto inyectado se combina.

```mermaid
flowchart TD
  P["User prompt"] --> SL{"Starts with a /command?"}
  SL -->|yes| WF["Workflow: .agents/skills/name/SKILL.md"]
  SL -->|no| KD["Keyword hook checks triggers.json"]
  KD -->|"explicit name of oma-mode, ultrawork, or work"| CTX["Inject OMA WORKFLOW context"]
  CTX --> WF
  KD -->|"then, unless a persistent workflow is active"| SI["Skill injector adds up to 3 skill hints"]
  SI --> HOST["Host picks skills by name, most hosts also by description"]
  WF --> SK["Skills: .agents/skills/*/SKILL.md"]
  HOST --> SK
  WF --> AG["Agents: native subagent or oma agent spawn"]
  AG --> GATE["Workflow gates: verify script, QA review, oma-mode judge"]
  GATE --> STOP["Stop hook keeps a persistent workflow open until done or 'workflow done'"]
```

Fuentes: `.agents/hooks/core/keyword-detector.ts` (omisión de comandos slash, coincidencia explícita del nombre del modo), `.agents/hooks/core/skill-injector.ts`, `.agents/hooks/core/persistent-mode.ts` y los archivos de flujo de trabajo bajo `.agents/skills/*/SKILL.md`. No todos los flujos de trabajo tienen todas las puertas: `/work` ejecuta el script de verificación, `/review` ejecuta la revisión de QA y `/oma-mode` añade el [juez](./glossary.md#judge).

---

## Sistema de enrutamiento de habilidades

El host elige una habilidad a partir de los nombres de las habilidades instaladas y, en la mayoría de los hosts, también de sus descripciones. El mapa de enrutamiento de OMA (`.agents/skills/_shared/core/skill-routing.md`) define qué habilidad es responsable de cada resultado; enruta según el resultado solicitado y sus dependencias, no solo por una palabra clave. Elegir una habilidad no inicia un flujo de trabajo ni autoriza la delegación.

| Resultado solicitado | Habilidad responsable |
|---|---|
| API de aplicación, auth de servidor, lógica de servicios/acceso a datos | oma-backend |
| Esquema, diseño de migraciones, indexación, ajuste de consultas, operaciones de base de datos | oma-db |
| Componentes web, páginas, formularios, estado del cliente | oma-frontend |
| Pantallas móviles, widgets, integración con la plataforma | oma-mobile |
| Límites del sistema, compensaciones de arquitectura, ADR | oma-architecture |
| Diagnosticar y corregir un comportamiento incorrecto | oma-debug |
| Revisar corrección, seguridad, accesibilidad y rendimiento | oma-qa |
| Sistema visual, DESIGN.md, dirección de rediseño | oma-design |
| Ideación solicitada o exploración de alternativas | oma-brainstorm |
| Requisitos, dependencias, criterios de aceptación | oma-pm |
| Ejecución paralela de especialistas solicitada | oma-orchestration |
| Ramas de Git, commits, merges, historial del repositorio | oma-scm |

Para otros dominios, el host selecciona entre las habilidades instaladas. El trabajo multidominio no tiene una cadena fija: primero se resuelve cualquier decisión de arquitectura o de producto pendiente, y el trabajo de backend y de cliente puede avanzar en paralelo una vez que su contrato de API compartido es utilizable.

---

## Statusline HUD

Al ejecutarse en Claude Code, oh-my-agent muestra un indicador persistente `[OMA]` en la barra de estado con:
- El nombre del modelo (por ejemplo, Opus, Sonnet).
- El uso de contexto con colores (verde < 70%, amarillo 70-85%, rojo > 85%).
- El estado del flujo de trabajo activo (si hay uno persistente en ejecución).

El HUD usa `.agents/hooks/core/hud.ts` mediante la funcionalidad `statusLine` de Claude Code.

### Command Code

Command Code no tiene un comando libre para `statusLine`: la fila bajo la entrada es un objeto `statusline` estructurado en `~/.commandcode/settings.json` que se configura con `/statusline`. Cuando OMA instala o enlaza Command Code, siembra un diseño predeterminado **una sola vez**, únicamente cuando todavía no tienes tu propio `statusline`. Activa los elementos integrados que equivalen al HUD de OMA: modelo, contexto usado, rama de Git y las insignias de tareas en segundo plano, modo de permisos, IDE, pull request, taste y atajos, además del modelo de fase fijado a la derecha y el grupo `legacy-mods`. Un `statusline` existente nunca se sobrescribe, las demás claves de configuración se conservan y `oma uninstall` elimina la clave solo si sigue siendo exactamente la semilla de OMA; todo lo que hayas configurado o cambiado con `/statusline` queda intacto.

Los campos que los elementos integrados no pueden mostrar (coste de la sesión, límites de uso de 5 h/7 d, líneas añadidas o eliminadas, estado de subagentes y cola, flujo de trabajo activo de OMA, tokens y la etiqueta `[OMA]`) necesitarían un segmento de mod de Command Code mediante `cmd.ui.setStatus`. OMA todavía no incluye ese segmento: los datos de la barra de estado del proveedor que llevan el coste y los límites de uso no llegan a los mods, y el mod `oh-my-agent-commandcode` se instala aparte con `cmd mods add`. El grupo sembrado `legacy-mods` está activo, así que cualquier segmento de mod futuro aparecerá en la fila sin cambiar la configuración.

---

## Detección automática

Un comando slash inicia un flujo de trabajo. Para una solicitud en lenguaje natural, el sistema de hooks de oh-my-agent compara la entrada con las tablas de palabras clave de `.agents/hooks/core/triggers.json` (integradas en el binario `oma` y compartidas por todos los proveedores), que cubren inglés, coreano, japonés, chino, español, francés, alemán, portugués, ruso, neerlandés y polaco.

- **Sugerencias de habilidades** (por ejemplo, "run a security audit") → el inyector de habilidades nombra hasta tres habilidades coincidentes; la nota es orientativa y no inicia ningún flujo de trabajo.
- **Flujos de trabajo persistentes** (`oma-mode`, `work`, `ultrawork`) → se inician desde texto plano solo cuando el prompt usa el nombre explícito del flujo de trabajo (por ejemplo `ultrawork: add rate limiting`).
- **Todos los demás flujos de trabajo** → se inician solo desde su `/command`.
- **Entrada informativa** (por ejemplo, "what is ultrawork?") → se filtra y no activa ningún flujo de trabajo.
- **`/command` explícito** → el hook omite la detección para evitar duplicados.
- **Flujos de trabajo persistentes activos** → devuelven al agente al trabajo cuando intenta detenerse antes de tiempo, hasta que digas "workflow done".

Cada evento del hook se entrega mediante la ABI canónica `oma hook run`: el proveedor ejecuta `oma-hook.sh --vendor <v> --event <nativeEvent>`, que lo dirige a la cadena de handlers en proceso y emite el dialecto específico del proveedor por stdout (siempre termina con 0, fail-open).

---

## Compatibilidad entre proveedores

oh-my-agent no se limita a Claude Code. Los proveedores con hooks comparten la misma ABI `oma hook run`, mientras que los proveedores de extensiones usan su puente en proceso:

| Proveedor | Entrega del hook | StatusLine |
|--------|--------------|------------|
| **Claude Code** | `oma-hook.sh --vendor claude --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun .agents/hooks/core/hud.ts` (directo, sin cambios) |
| **Codex CLI** | `oma-hook.sh --vendor codex --event UserPromptSubmit` / `PreToolUse` / `Stop` | — |
| **Qwen Code** | `oma-hook.sh --vendor qwen --event UserPromptSubmit` / `PreToolUse` / `Stop` | Ruta `bun` mediante `ui.statusLine` |
| **Cursor** | `oma-hook.sh --vendor cursor --event beforeSubmitPrompt` / `preToolUse` / `stop`; su nuevo programa de terminal (Grok Build 2): como Grok | — |
| **Grok** | `oma-hook.sh --vendor grok --event UserPromptSubmit` / `PreToolUse` / `Stop` | — |
| **Kiro** | `oma-hook.sh --vendor kiro --event userPromptSubmit` / `preToolUse` / `stop` | — |
| **Kimi Code** | `oma-hook.sh --vendor kimi --event UserPromptSubmit` / `PreToolUse` / `Stop` (TOML global `[[hooks]]` en `~/.kimi-code/config.toml`) | — |
| **Antigravity** | `.agents/hooks.json` → `oma hook script --vendor antigravity` (`PreInvocation` / `PreToolUse` / `PostToolUse` / `Stop`) | `statusLine` → `~/.gemini/antigravity-cli/settings.json` |
| **CommandCode** | `oma-hook.sh --vendor commandcode --event SessionStart` / `PostToolUse` / `Stop` | semilla estructurada `statusline` → `~/.commandcode/settings.json` (elementos integrados; sin comando libre) |
| **OpenCode** | Puente en proceso (`installOpencodePlugin`) → `oma hook run --raw` | — |
| **pi** | Puente en proceso (`installPiExtension`) → `oma hook run --raw` | — |

El directorio `.agents/` sigue siendo la fuente de verdad. La instalación enlaza o proyecta sus habilidades, flujos de trabajo, hooks y definiciones de agentes en los proveedores seleccionados; las capacidades varían según el proveedor. Tanto los subagentes nativos del mismo proveedor como los agentes entre proveedores lanzados por CLI leen de esa fuente.

---

## Qué sigue

- **[Instalación](./installation.md)**: tres métodos de instalación, presets, configuración de CLIs y verificación.
- **[Agentes](/docs/core-concepts/agents)**: inmersión en las habilidades, los roles de despacho y la política de autorización y aclaración.
- **[Habilidades](/docs/core-concepts/skills)**: explicación de la arquitectura de dos capas.
- **[Flujos de trabajo](/docs/core-concepts/workflows)**: todos los flujos de trabajo con sus triggers y fases.
- **[Guía de uso](/docs/guide/usage)**: ejemplos reales desde tareas individuales hasta orquestación completa.
