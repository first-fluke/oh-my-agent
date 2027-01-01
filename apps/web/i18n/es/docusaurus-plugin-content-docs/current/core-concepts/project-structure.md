---
title: Estructura del proyecto
description: Mapa orientado al lector de una instalación de oh-my-agent, con la SSOT bajo .agents/, recursos representativos de habilidades, flujos de trabajo, definiciones de agentes versionadas, estado del runtime, capas de integración de proveedores y la estructura del repositorio fuente.
---

# Estructura del proyecto

Después de instalar oh-my-agent, tu proyecto obtiene dos árboles de directorios principales: `.agents/` (la única fuente de verdad, incluido el almacén de coordinación `.agents/state/memories/`) y las capas de integración del runtime (por ejemplo, `.claude/`, `.cursor/` y `.codex/`).

---

## Árbol de directorios representativo

El árbol siguiente muestra en detalle los recursos compartidos y las habilidades de dominio representativas. Las habilidades omitidas siguen el mismo patrón de `SKILL.md` más `resources/`, `stack/` o un directorio específico de la habilidad, todos opcionales. Trata el árbol activo de `.agents/` como la autoridad cuando un archivo generado u opcional no esté presente.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: la fuente de verdad {#agents-the-source-of-truth}

Este es el directorio central. Todo lo que los agentes necesitan vive aquí. Es el único directorio que importa para el comportamiento de los agentes. Todos los demás directorios se derivan de él.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: archivo de configuración central con:
- `language`: código de idioma de respuesta (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl).
- `date_format`: cadena de formato de marca de tiempo (`ISO`, `US` o `EU`; predeterminado `ISO`).
- `timezone`: identificador de zona horaria IANA; los valores omitidos usan la zona horaria del sistema.
- `model_preset`: clave del preset de modelos activo (`auto` por defecto o un preset integrado fijo).
- `providers`: proveedores de capacidades para documentación, web, inteligencia de código y memoria semántica.
- `auto_update_cli`: comprobación de actualizaciones en segundo plano (predeterminado `true`, se desactiva con `false`).
- `telemetry`: activación de telemetría del proveedor (predeterminado `false`).
- `mcp.devtools_browsers`: lista opcional de navegadores; omitirla conserva las entradas existentes.
- `agents`: sobrescrituras opcionales por agente (`AgentSpec` solo de objeto).
- `models`: slugs de modelos opcionales definidos por el usuario.

Esta lista cubre las claves más comunes. Consulta la [referencia de configuración](../guide/configuration-reference.md) para ver las claves admitidas, sus tipos y valores predeterminados, y la [semántica de oma-config](../guide/oma-config-semantics.md) para saber cómo se combinan los archivos `oma-config.yaml` y la sobrecarga local.

### skills/

Aquí vive la experiencia de las habilidades. Contiene los directorios de habilidades además de los recursos `_shared`; el preset `all` se deriva de este árbol activo.

**`_shared/`**: recursos usados por todos los agentes:
- `core/`: política de ejecución, reglas de inteligencia de código, enrutamiento, carga de contexto, protocolo de aclaración, enfoque de pruebas y plantillas de contratos API.
- `runtime/`: protocolo de memoria, especificación de eventos y contrato de resultados.
- `conditional/`: experimentos y lecciones aprendidas y motor de diagramas (solo se carga cuando se activa).

**`oma-{skill}/`**: directorios de cada habilidad. Cada uno contiene:
- `SKILL.md`: capa 1, cargada cuando se enruta la habilidad; identidad, enrutamiento y reglas principales.
- `resources/`: capa 2, bajo demanda; protocolos de ejecución, ejemplos, listas de comprobación, playbooks de errores, stacks tecnológicos, snippets y plantillas.
- Algunas habilidades tienen subdirectorios adicionales: `stack/` (la variante de backend elegida durante la instalación o las referencias generadas por `/stack-set`), `variants/` (las referencias de stack incluidas; una habilidad instalada sin una variante elegida conserva su directorio `variants/` y lee la que corresponde) y scripts/configuración propios de la habilidad.

**`{workflow}/`**: Una carpeta por cada flujo de trabajo de OMA (`SKILL.md` con `disable-model-invocation: true` y `metadata.oma-kind: workflow`, además de `resources/` opcional para `oma-mode` y `ultrawork`). Como `SKILL.md` es un archivo real, cada host, incluidos Codex y Antigravity, muestra el flujo de trabajo de forma nativa sin duplicados. OMA no cuenta las carpetas de flujos de trabajo como habilidades.

### workflows/ (opcional, flujos de trabajo personalizados) {#workflows}

OMA entrega sus flujos de trabajo integrados en `.agents/skills/{workflow}/SKILL.md`. Si mantienes flujos de trabajo personalizados del proyecto como archivos Markdown independientes en `.agents/workflows/{name}.md`, `oma link` sigue enlazándolos a `.agents/skills/{name}/SKILL.md` y los conserva en actualizaciones y desinstalaciones.

Flujos de trabajo persistentes: `oma-mode`, `work` y `ultrawork`.
Los flujos de trabajo no persistentes incluyen `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` y `video`.

### agents/

Archivos de definición de subagentes que se usan al lanzar agentes mediante la herramienta Agent (Claude Code) o la CLI, además de los ajustes por proveedor en `variants/`. Cada archivo define:
- frontmatter: `name`, `description` y `skills` (qué habilidad cargar).
- referencia al protocolo de ejecución (contrato de resultados y archivo de resultados del ámbito de la ejecución).
- resumen de arquitectura.
- reglas numeradas específicas del dominio.
- declaración: "Never modify `.agents/` files".

### plan-\{sessionId\}.json

Generado por el flujo de trabajo `/plan`. Contiene el desglose estructurado con asignaciones de agentes, prioridades, dependencias y criterios de aceptación. `/work` lo consume. El tracker legible por humanos asociado vive en `docs/plans/work/{NNN}-{name}.md` (su ciclo de vida usa el campo `Status`). Las propuestas de enfoque y las decisiones que se conservan viven en `docs/decisions/{NNN}-{name}.md`.

### state/

Archivos de estado activos de flujos de trabajo persistentes. Estos JSON solo existen mientras se ejecuta un flujo de trabajo persistente. Eliminarlos (o decir "workflow done") desactiva el flujo de trabajo.

El subdirectorio `state/memories/` es el almacén canónico de memoria de coordinación: estado de la sesión del orquestador, tablero de tareas, archivos de progreso y resultados por agente, métricas de sesión y telemetría de coste. Es la ruta que la CLI resuelve primero (los proyectos antiguos recurren a la ubicación heredada `.serena/memories/`). Consulta [.agents/state/memories/: estado en tiempo de ejecución](#agentsstatememories-runtime-state) más abajo.

### results/

Archivos de resultados de agentes. Los crean los agentes completados con estado (`completed`/`failed`), resumen, archivos modificados y lista de criterios de aceptación. El orquestador los lee durante la recopilación.

### mcp.json

Configuración de servidores MCP que incluye:
- definiciones de servidor (`oma-code`, etc.).
- configuración de memoria: `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (nombres de herramientas read/write/edit).

---

## .claude/: integración con el IDE

Este directorio conecta oh-my-agent con Claude Code y otros IDEs.

### settings.json

Registra hooks y permisos para Claude Code. Cada entrada de evento usa ahora la ABI canónica `oma hook run`:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

La entrada `statusLine` conserva una ruta directa `bun` (visualización de ruta rápida, no pasa por `oma hook run`).

### hooks/

El directorio `hooks/` de un proveedor contiene **solo los archivos que algo ejecuta o lee de ese directorio durante el runtime**. La cadena de handlers (detección de palabras clave, modo persistente, inyección de habilidades, …) se ejecuta dentro del binario `oma` mediante `oma hook run`; los archivos `.ts` de los handlers se incluyen en la CLI durante el build y NO se materializan en los directorios de proveedores.

**`oma-hook.sh`**: script wrapper generado por `oma link`/`oma install`/`oma update`. Cada evento de hook del proveedor pasa por este archivo. El orden de resolución en runtime es `$OMA_BIN` (sobrescritura explícita) → `command -v oma` (PATH) → directorios de instalación conocidos como `$HOME/.bun/bin` y `$HOME/.local/share/mise/shims` (los agentes iniciados desde una GUI heredan un PATH mínimo) → `exit 0` (fail-open, nunca bloquea al agente). No se escribe nada específico de la máquina en el script, así que el archivo es idéntico byte a byte para cada desarrollador y se puede hacer commit con seguridad. Pasa `"$@"` literalmente para que los argumentos `--vendor`, `--event` y `--matcher` lleguen sin cambios a `oma hook run`.

**`hud.ts`**: renderiza el indicador `[OMA]` en la barra de estado con el nombre del modelo, el uso de contexto (codificado por color: verde/amarillo/rojo) y el estado del flujo de trabajo activo. Se registra directamente bajo `statusLine` (no se enruta por `oma hook run`) para conservar la latencia de renderizado de la ruta rápida.

**`filter-test-output.sh`**: Filtro de shell que recorta la salida ruidosa de los ejecutores de pruebas. El manejador interno test-filter reescribe los comandos de prueba Bash detectados para canalizarlos a través de la copia en `.agents/hooks/core/` del proyecto, o de la instalación global (`~/.oma`) cuando el proyecto no tiene una. El paquete npm de opencode y el mod de Command Code usan la copia que incluyen.

#### Dónde vive realmente la lógica de los handlers

Las fuentes de los handlers son la SSOT en `.agents/hooks/core/` y se ejecutan en proceso mediante `oma hook run`:

**`keyword-detector.ts`**: handler puro (`run(input, ctx): HandlerResult | null`) para la detección de palabras clave. Lógica:
1. Sanitiza la entrada (elimina bloques de código, cadenas entrecomilladas y bloques de eco del sistema pegados).
2. Analiza la entrada limpia contra `keywords` de activación.
3. Comprueba patrones informativos en una ventana de 60 caracteres alrededor de cada coincidencia y si la frase llama al flujo (`workflow-call.ts`).
4. Devuelve un resultado `context` que inyecta `[OMA WORKFLOW: ...]`.


**`persistent-mode.ts`**: handler puro (`run()`) que comprueba archivos de estado activos en `.agents/state/` y refuerza la ejecución de flujos de trabajo persistentes. Se llama en proceso mediante `oma hook run` en eventos `Stop`.

**`scm-guard.ts`**: Manejador puro (`run()`) en `PreToolUse` (herramientas Bash/shell) que rechaza `git add`, `git stage` y `git commit -a` cuando añadirían al área de preparación un archivo con probables secretos. Aplica `scm.forbidden_patterns` menos `scm.allowed_exceptions` de `.agents/oma-config.yaml` (con valores predeterminados integrados cuando faltan); `*.env.schema` (Varlock) siempre está permitido. Se ejecuta antes que `test-filter` en la cadena para claude, codex, cursor, grok, kimi, kiro y qwen, así como en el puente de opencode (`tool.execute.before` lanza un error para bloquear) y el puente de pi (`tool_call` devuelve `{ block: true, reason }`); un comando con el prefijo `OMA_SCM_ALLOW_SECRETS=1` omite la protección tras la aprobación explícita del usuario. La preparación amplia (`git add -A`, `git add .`, `git add <folder>`) no se bloquea por ser amplia, ya que esa regla depende del consentimiento del usuario que el hook no puede observar. La protección pregunta a Git qué archivos nuevos o modificados se prepararían y solo bloquea cuando alguno coincide. Una búsqueda, un `echo` o un mensaje de commit que solo cita ese comando no se toca. El mismo manejador bloquea `git commit` mientras sigue ejecutándose un subagente de la sesión, porque un hook pre-commit que guarda cambios no preparados en stash puede descartar las ediciones que el subagente está escribiendo. Los subagentes abiertos proceden de los hooks `SubagentStart` / `SubagentStop` del host (Claude Code, Codex, Copilot) y se registran en archivos individuales bajo `.agents/state/open-subagents/`; un inicio sin detención caduca a las dos horas, y se ignoran dos tipos de agentes: los integrados de solo lectura `Explore` y `Plan`, y en Claude Code un subagente de la sesión cuya definición retira `Write`, `Edit`, `NotebookEdit` y `Agent` (los revisores). Un commit con el prefijo `OMA_SCM_ALLOW_BUSY=1` omite la comprobación después de que el usuario confirme que los agentes no están editando el árbol.

**`code-intelligence-guard.ts`**: Manejador puro (`run()`) en `PreToolUse` que aplica mecánicamente la regla «Code Search». Mientras `providers.code_intelligence` se resuelva a `oma-code`, `gortex` o `serena` y `providers.code_intelligence_guard` no sea `off`, bloquea las herramientas de búsqueda nativas (`Grep`, `Glob` en Claude Code) y los comandos de shell que solo buscan en el proyecto (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), e indica en el motivo del rechazo la herramienta del proveedor que debe usarse (para `oma-code`: `code_search`, `code_files` o `code_symbols`). Cuando un comando también realiza otro trabajo, como `npm test && grep -rn total src`, rechazarlo haría perder ese trabajo. Por eso el comando se ejecuta y el agente recibe una pista breve con la herramienta para la próxima búsqueda. Leer un archivo cuenta como otro trabajo; `cd`, `echo` o `| head` no. La protección lee toda la línea de comando, incluidos bucles, grupos, `$(…)` y `bash -c '…'`. El `grep` no recursivo (filtros en tubería, archivos individuales), `rg` filtrando una tubería, una búsqueda solo en archivos nombrados, una búsqueda cuya salida va a otro programa o a un archivo (`| xargs sed -i`, `> list.txt`), `find` sin predicado de nombre y las lecturas nunca se bloquean. Se registra justo después de `scm-guard` para claude, codex, cursor, grok, kimi, kiro y qwen; el instalador une los matchers de la cadena, de modo que la entrada `PreToolUse` de Claude pasa a ser `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`.

**`role-guard.ts`**: handler puro (`run()`) en `PreToolUse` que mantiene a un subagente dentro de los límites de su rol, en los hosts que nombran el rol en el evento (Claude Code y Codex). Deniega las ediciones del proyecto por parte de `qa-reviewer`, `design-reviewer`, `judge` y `research-explorer`, y las de `.agents/` por parte de cualquier rol que defina la instalación. `.agents/results/`, `.agents/state/`, la carpeta de notas que fija `.agents/mcp.json` y los archivos fuera del proyecto siguen permitidos. Donde `.agents/` es la fuente y no se instaló (`_version.json` no tiene `mode`), se puede editar. El guard lee las rutas de las herramientas de edición y de `apply_patch`; no ve un archivo que escriba un comando de shell. `role_guard.enabled: false` lo desactiva.

**`triggers.json`**: mapa de palabra clave a flujo de trabajo, integrado estáticamente en el binario `oma` durante el build (fuente: `.agents/hooks/core/triggers.json`). Define:
- `workflows`: mapa del nombre de flujo de trabajo a `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` enumera los nombres que inician el flujo de trabajo.
- `informationalPatterns`: frases que indican preguntas (se filtran de la autodetección).

Las secciones de idioma de `keywords` e `informationalPatterns` siguen esta convención:
- `*`: universal/inglés.
- `en`: funcionalmente equivale a `*`.
- `ko`/`ja`/`zh`/etc.: formulación específica del idioma.

Todas las secciones se cargan siempre; el ajuste `language` de `.agents/oma-config.yaml` solo controla el idioma de las respuestas. Los límites de palabra dependen de la propia palabra clave: las palabras clave ASCII coinciden como palabras completas, y las que contienen texto no ASCII coinciden como subcadenas.

#### Depurar una cadena de handlers de forma aislada

Puedes ejecutar cualquier cadena de handlers contra un payload real sin activar la sesión de agente en vivo:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` siempre termina con 0 (fail-open). Una salida stdout vacía significa que la cadena no produjo ninguna operación para ese evento. El JSON con el dialecto del proveedor (o texto plano para los prompts de kiro) se escribe en stdout cuando se activa un handler.

#### Actualizar instalaciones anteriores a oma 8.43.0 {#migration-from-pre-019-installs}

Las instalaciones anteriores a oma 8.43.0 que tengan las entradas antiguas `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` se migran automáticamente la próxima vez que ejecutes `oma install`, `oma update` o `oma link`. El instalador usa reemplazo basado en marcadores: solo sustituye los grupos de hooks gestionados por OMA (identificados por sus patrones `name`/`command`); los grupos que hayas añadido tú se conservan en su orden original. La ruta `statusLine`/HUD no cambia. El puente en proceso de pi no se ve afectado. Consulta `apps/cli/commands/hook/command.ts` para la implementación del router y `apps/cli/platform/hooks-composer/` para la lógica de materialización por proveedor.

### skills/

Enlaces simbólicos a cada habilidad y flujo de trabajo disponible en `.agents/skills/`. Claude Code solo lee esta carpeta; `.agents/` sigue siendo la única fuente de verdad. La mayoría de las demás herramientas leen `.agents/skills/` directamente y no necesitan esta carpeta.

### agents/

Definiciones de subagentes formateadas para la herramienta Agent de Claude Code, generadas a partir de `.agents/agents/`. Referencian los archivos de habilidades.

---

## .agents/state/memories/: estado en tiempo de ejecución {#agentsstatememories-runtime-state}

Aquí escriben los agentes su progreso durante las sesiones de orquestación. Este es el almacén canónico de memoria de coordinación; la CLI lo resuelve primero y recurre a `.serena/memories/` para proyectos creados antes del traslado. Los archivos de sesión y del tablero incluyen el ID de sesión; los archivos de progreso y resultado incluyen los IDs de agente, tarea, ejecución y sesión.

| Archivo | Propietario | Propósito |
|------|-------------|----------|
| `task-board-{sessionId}.md` | Orquestador | Asignaciones de tareas: agente, tarea, prioridad, estado y dependencias. |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Esa ejecución | Una entrada cuando algo cambió: una parte terminada, un bloqueo u otro enfoque. |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Esa ejecución | Salida final: estado de finalización, resumen, archivos modificados y criterios de aceptación. |
| `session-metrics.md` | Orquestador | Correcciones relevantes y evidencia de experimentos. |
| `experiment-ledger-{sessionId}.md` | Orquestador/QA | Filas de evidencia de experimentos reales. |
| `lessons-{sessionId}.md` | Orquestador | Lecciones respaldadas por evidencia de experimentos (condicional). |
| `session-work-{sessionId}.md` | Flujo de trabajo Work | Estado específico de la sesión de Work. |
| `session-ultrawork-{sessionId}.md` | Flujo de trabajo Ultrawork | Seguimiento de fases específico de Ultrawork. |
| `session-oma-mode-{sessionId}.md` | Flujo de trabajo oma-mode | Criterios, registros de iteración y resultados del juez de una ejecución. |
| `session-cost-{sessionId}.md` | Sistema | Telemetría de coste de spawns por sesión. |
| `archive/metrics-{date}.md` | Sistema | Métricas de sesión archivadas (retención de 30 días). |

Las rutas de archivos de memoria y los nombres de herramientas se configuran en `.agents/mcp.json` mediante `memoryConfig`.

---

## Estructura del repositorio fuente de oh-my-agent

Si trabajas en oh-my-agent mismo (no solo lo usas), el repositorio es un monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

En el repositorio fuente, se permite modificar `.agents/` (es la excepción SSOT para el propio repositorio fuente). Las reglas de `.agents/` sobre no modificar este directorio se aplican a los proyectos consumidores, no al repositorio de oh-my-agent.

Comandos de desarrollo (ejecutados desde la raíz del repositorio):
- `bun run test`: pruebas de la CLI (vitest).
- `bun run lint`: lint de los workspaces de CLI y web.
- `bun run build`: build de la CLI.
- `bun run typecheck`: comprobación de tipos de CLI y web.
- Los commits deben seguir el formato conventional commit (commitlint aplicado).

---

## Ver también

- [Flujos de trabajo](./workflows.md): qué hace cada flujo de trabajo de `.agents/skills/`
- [Ejecución en paralelo](./parallel-execution.md): cómo se generan los archivos de memoria del ámbito de la ejecución
- [Instalación global](../guide/global-install.md): modo proyecto y modo global
- [Referencia de configuración](../guide/configuration-reference.md)
- [Semántica de oma-config](../guide/oma-config-semantics.md)
- [Solución de problemas](../guide/troubleshooting.md)
- [Glosario](../getting-started/glossary.md)
