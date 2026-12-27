# oh-my-agent

**Entrega más de 400 contribuciones al día.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## Instalación

### Para personas

Ejecuta esto desde la raíz de tu proyecto.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### Para agentes de IA

Pega esto en tu agente de código:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

La [guía de instalación para agentes](./agent-install.md) cubre la configuración no interactiva y la verificación. Si eres el agente, lee esa guía y lleva a cabo la instalación.

Después abre tu agente y escribe `/oma-mode build a TODO app with login`.

oh-my-agent (`oma`) convierte Claude Code, Codex CLI, Cursor y otros agentes de código en un equipo. Un planificador desglosa el trabajo, los ingenieros construyen en paralelo, un revisor comprueba el resultado y un depurador corrige la causa raíz.

## Empieza por tu tarea

Elige una tarea. Carga una skill en el agente que ya usas, o instala el equipo completo.

| Tu tarea | Empieza aquí | Primera petición |
|---|---|---|
| [Revisar código escrito por IA](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [Diseñar una pantalla de administración](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [Corregir un test que falla](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| Revisar los límites del sistema | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| Ejecutar el equipo completo | [Instala oma](#install) | `/oma-mode add login to this app` |

Ejecuta el comando `skills use` en la terminal de tu agente. Carga esa única skill. Para el equipo completo con workflows, [instala oma](#install). Las demás opciones están en [Elegir una configuración](../web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

Tras instalar, ejecuta `oma doctor`. [Tus primeros 5 minutos](#your-first-5-minutes) empiezan con una tarea de solo lectura, antes de los workflows de equipo.

## Qué obtienes

Los **workflows** son lo que escribes (o simplemente dices). Convocan a los **roles**, los especialistas. Las **skills** son el conocimiento práctico: cada rol lleva las suyas, y tu agente carga el resto cada vez que una tarea las necesita.

| | Qué te da | Pruébalo |
|---|---|---|
| **Roles especialistas** | PM, arquitecto, ingenieros de backend, frontend, móvil, base de datos e infraestructura, revisor de QA, depurador, refactorizador, curador de docs, investigador ([conócelos](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflows** | Slash commands desde `/brainstorm` y `/plan` hasta `/review`, `/debug` y `/scm`. Los modos persistentes también arrancan cuando una petición en lenguaje natural los nombra | "ultrawork: add rate limiting" |
| **Skills** | Conocimiento de dominio que solo se carga cuando una tarea lo necesita: UI, APIs, esquemas, Terraform, CI, seguridad, git, observabilidad | se carga sola, p. ej. "add a Terraform S3 bucket" |
| **Archivos que puedes abrir** | Planes, documentos de diseño, contratos de API, ADRs, notas de bugs, resultados por agente, evidencias de seguridad, explicadores HTML, resúmenes | `ls .agents/results` |
| **Investigación y contenido** | Búsqueda con citas, investigación de mercado, artículos académicos, presentaciones, videos MP4, imágenes, voz local, PDF/HWP/Office a Markdown | `/video`, `/convert` |
| **Una carpeta, muchos runtimes** | Un único directorio `.agents/` portable, escrito en los propios archivos de configuración de cada runtime | `oma link cursor` |

**[Instalación](#install)** · **[Primeros 5 minutos](#your-first-5-minutes)** · **[El equipo](#meet-the-team)** · **[¿Qué workflow?](#how-the-team-works-together)** · **[Todo lo que incluye](#everything-in-the-box)** · **[Compatibilidad](#works-with)** · **[Preguntas frecuentes](#faq)** · **[Docs](https://firstfluke.com/oh-my-agent/)**

## Detalles de la instalación

El script instala [bun](https://bun.sh) si falta, instala el comando `oma` de forma global (`bun install --global oh-my-agent`; se omite si `oma` ya está en tu PATH) y luego inicia la configuración interactiva. Los hooks (detección de palabras clave y el Stop gate) y varios workflows llaman al comando `oma` instalado globalmente. Los hooks no hacen nada, sin avisar, cuando no lo encuentran. Si te saltas el script, instálalo tú mismo con `bun install --global oh-my-agent` (`npm install --global oh-my-agent` o `brew install oh-my-agent` también sirven).

<details>
<summary>Windows, o sin el script de instalación</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# Cualquier OS con bun instalado: la misma configuración, más el comando global `oma`
bun install --global oh-my-agent
oma
```

En Windows el instalador oculta Antigravity, Hermes y Kimi, y el wrapper de hooks es un script de bash. El MCP de navegador Aside, que viene por defecto, se instala con `bash`, así que desmárcalo si no tienes bash.

</details>

Se conserva el idioma de respuesta ya configurado o se detecta automáticamente a partir del idioma del sistema. La configuración te pide qué runtimes de agentes conectar, los proveedores de capacidades, un MCP de navegador, un preset de modelos y un preset de skills. **Elige `All` para las referencias de skills que usan todos los workflows**: los presets de dominio omiten algunas de esas skills. La disponibilidad de proveedores y la verificación de tareas siguen siendo comprobaciones aparte.

Elige un preset de forma explícita cuando quieras las skills de un dominio:

```bash
oma install --preset frontend --yes
```

Esto selecciona las nueve skills del preset de frontend. El instalador sigue configurando el runtime, los proveedores y los archivos de workflow compartidos, y conserva las skills ya instaladas. La selección Custom está disponible en el instalador interactivo. Consulta los [valores de los presets](../web/docs/getting-started/installation.md#presets) y las [dependencias de los workflows](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>Qué más hace el instalador por defecto</summary>

- Instala **bun** (obligatorio). Intenta instalar **uv**, que necesitan las skills de PDF, diapositivas y mercados, y descarga **`oma-code`** en `~/.oma/tools/`, verificado con su SHA-256. Continúa con una advertencia si alguno falla.
- Preselecciona el MCP de navegador **Aside** en la configuración interactiva y solo lo instala con `curl -fsSL https://releases.aside.com/install.sh | bash` si lo mantienes seleccionado. Desmárcalo en el paso del MCP de navegador o cámbialo más tarde con `oma update mcp`.
- Usa **AgentMemory** para la memoria semántica, lo que ejecuta `bun install -g @agentmemory/agentmemory` y lo registra como servicio de inicio de sesión (launchd, unidad de usuario de systemd o tarea programada de Windows). Elige el proveedor `none` o define `OMA_NO_AGENTMEMORY=1` para omitirlo.
- Pregunta antes de enlazar skills en la carpeta de Hermes de tu directorio personal. En `$HOME` sin `--global` pide confirmación.
- Escribe algunos archivos fuera del proyecto sin preguntar: `~/.claude.json` (marca el proyecto como espacio de trabajo de confianza de Claude Code), `~/.cursor/cli-config.json` (desactiva la atribución de commits de Cursor), `~/.grok/config.toml` (telemetría) y `~/.gemini/antigravity-cli/` (HUD), cada uno solo para un vendor que hayas seleccionado.
- Escribe **exclusiones de telemetría** en los ajustes de los vendors (Claude `DISABLE_TELEMETRY=1`, que también desactiva Claude Code Remote Control; estadísticas de uso de Gemini, Qwen, Codex y Grok). Define `telemetry: true` para conservar los valores predeterminados de los vendors.
- Desactiva el **guardado automático de memoria de Qwen Code** añadiendo `memory.enableManagedAutoMemory: false` cuando el ajuste no está. Se conservan las preferencias explícitas `true` o `false` y el resto de ajustes de memoria.
- Añade a `.claude/settings.json` los ajustes de Claude Code que no estén definidos, entre ellos `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` y flags de env que desactivan la auto memory, el adaptive thinking, el reporte de errores y las instrucciones de git integradas. Los valores que ya hayas definido se conservan.
- Permite que Claude Code ejecute `git add`, `ls`, `oma` y las herramientas de `oma-code` **sin preguntar** (`permissions.allow` en `.claude/settings.json`), y Qwen Code `ls` y `oma` (`.qwen/settings.json`). Para que vuelva a preguntar, repite la entrada en `permissions.ask`; si solo la borras, vuelve con el siguiente `oma update`.
- Añade un **trailer de coautoría**: la atribución de commits de Claude Code pasa a ser `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` y las PR reciben una línea "Generated with oh-my-agent". Define `scm.co_author.enabled: false` para desactivarlo.
- Instala en `.githooks/` una **protección commit-msg** que rechaza las direcciones `Co-authored-by` que no están en la lista. Solo la primera instalación de un proyecto configura `git config --local core.hooksPath .githooks`, y solo si nada más gestiona los hooks. Define `scm.co_author.enforce_hook: false` para desactivarla.
- `oma update` actualiza la CLI de `oma` en segundo plano (`auto_update_cli: false` u `OMA_SKIP_VERSION_CHECK=1` para detenerlo) y descarga el `oma-code` que le corresponde. Si la CLI es más antigua que los assets del proyecto, `oma update` actualiza la CLI y se detiene para que lo vuelvas a ejecutar; si no puede, termina sin cambiar nada (`--allow-downgrade` lo anula).
- Si los recursos del proyecto son más nuevos que la CLI de `oma`, `oma hook` avisa al agente una vez por sesión de que los hooks pueden omitirse hasta actualizar la CLI y, salvo `auto_update_cli: false`, actualiza solo la CLI en segundo plano (como mucho cada seis horas; el resultado queda en `.agents/state/cli-self-update.json`). Un hook nunca ejecuta `oma update`. `OMA_SKIP_VERSION_CHECK=1` desactiva la comprobación.
- Las ejecuciones no interactivas (`-y`, `OMA_YES=1`, `CI=true`) usan el preset de skills `All`, salvo que `--preset` seleccione otro, más `model_preset: auto` y Python como lenguaje de backend. No seleccionan ningún MCP de navegador (y omiten el script de instalación de Aside) salvo que `mcp.devtools_browsers` ya incluya uno.

</details>

<details>
<summary>Presets de skills</summary>

| Preset | Skills |
|--------|--------|
| **All** | **Todas las skills** (recomendado) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack sin mobile ni tf-infra |
| Fullstack Mobile | Fullstack sin frontend ni tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Elige las skills una a una |

De los presets con nombre, solo `All` incluye docs, security, refactor, explanation, recap, video, slide y skill-creation (o elígelas en `Custom`). A Research y Content les faltan las skills en las que se apoyan `/plan`, `/review`, `/debug`, `/architecture` y `/brainstorm`. Consulta [Workflows que necesitan skills fuera de un preset](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

<a id="your-first-5-minutes"></a>
## Tus primeros 5 minutos

1. **Elige tu configuración.** Para la tarea de abajo, carga `oma-scm` con `bunx skills use first-fluke/oh-my-agent@oma-scm`, o usa el comando de instalación del runtime de arriba. [Elegir una configuración](../web/docs/getting-started/choose-setup.md) explica ambos caminos.
2. **Si instalaste el runtime, comprueba la instalación:**

   ```bash
   oma doctor
   ```

   El informe muestra el estado de la CLI y de los archivos de skills. Los recuentos de skills reflejan los archivos presentes, incluidas las skills conservadas; pueden diferir de la selección del preset actual. Si no se encuentra `oma`, abre una terminal nueva o ejecuta `bun install --global oh-my-agent`.
3. **Abre un repositorio Git existente y ejecuta una tarea de solo lectura.** `oma-scm` está incluida en todos los presets con nombre; inclúyela si usas la selección Custom.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Comprueba el resultado.** La rama y los cambios que informe deben coincidir con la salida de Git. Cargar las instrucciones o terminar la instalación no demuestra que esta tarea se haya ejecutado.

Para un trabajo más grande, elige un workflow cuyas skills referenciadas estén instaladas. `/oma-mode` recibe un objetivo en lenguaje natural y elige el workflow por ti; [Cómo trabaja el equipo en conjunto](#how-the-team-works-together) compara los workflows de equipo.

<a id="meet-the-team"></a>
## Conoce al equipo

Tu propio agente dirige el equipo. En `/work` y `/ultrawork` asigna cada trabajo al especialista adecuado, que se ejecuta como su propio subagente. `/plan`, `/architecture` y `/docs` se ejecutan en tu sesión actual con la skill de ese rol, y `/review` y `/debug` llaman a su especialista cuando el alcance es grande. Cuando un rol está en la CLI de otro vendor, `oma agent spawn` lo ejecuta allí. Dentro de [Orca](https://github.com/stablyai/orca), cada especialista se ejecuta en cambio como un worker de Orca, en el vendor para el que esté configurado el rol.

| Tu especialista | Lleva | Llámalo con | Deja |
|---|---|---|---|
| **Product manager** (`pm-planner`) | oma-pm | `/plan` | Un JSON de plan y un tracker en `docs/plans/work/` para trabajo mediano y complejo (las peticiones simples reciben una recomendación directa) |
| **Arquitecto** (`architecture-reviewer`) | oma-architecture | `/architecture` | Un ADR o una recomendación en `.agents/results/architecture/` |
| **Ingenieros de backend, frontend, móvil, base de datos e infraestructura** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Código, tests y un archivo `result-<agent>` por tarea |
| **Revisor de QA** (`qa-reviewer`) | oma-qa | `/review` | Hallazgos clasificados de CRITICAL a LOW, cada uno con file:line y código de corrección |
| **Depurador** (`debug-investigator`) | oma-debug | `/debug` | Una corrección mínima, un test de regresión y un informe del bug en `.agents/results/bugs/` |

<details>
<summary>Los otros roles, y las skills sin rol</summary>

| Tu especialista | Lleva | Llámalo con | Deja |
|---|---|---|---|
| **Refactorizador** (`refactor-engineer`) | oma-refactor | la fase REFINE de `/ultrawork` | Cambios en pasos pequeños que preservan el comportamiento y un archivo `result-<agent>` por tarea |
| **Curador de docs** (`docs-curator`) | oma-docs | `/docs`, o "verify docs" | `docs/generated/doc-refs.json` y los parches de documentación que apruebes |
| **Investigador** (`research-explorer`) | oma-search, oma-market, oma-scholar | una petición de investigación | Fuentes citadas con su procedencia; informes de mercado en `.agents/results/market/` |
| **Ingeniero** (`engineer`) | las habilidades que necesita el cambio | `/oma-mode`, `/work` | Un cambio que abarca varias habilidades, como una API con su pantalla, y un archivo `result-<agent>` |
| **Juez** (`judge`) | — | `/oma-mode` | Un veredicto por cada criterio de finalización, en `.agents/results/` |

Al ingeniero de infraestructura (`tf-infra-engineer`) se le indica que pregunte antes de cualquier `apply` o `destroy` destructivo o en producción. Las skills restantes (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, contenido y medios) no tienen un rol dedicado. Tu agente las carga por sí mismo, y para la mayoría el skill injector sugiere la adecuada a partir de tu prompt.

</details>

<a id="how-the-team-works-together"></a>
## Cómo trabaja el equipo en conjunto

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Cada paso le entrega un archivo al siguiente. `/brainstorm` guarda un diseño que `/plan` lee, y `/plan` escribe un plan en el que cada tarea tiene un agente, dependencias, criterios de aceptación y un comando de comprobación. `/work` carga un `plan-*.json` existente (o crea uno mediante el PM si no hay ninguno), lanza ingenieros en paralelo nivel por nivel, verifica las tareas y ejecuta los bucles de revisión y corrección de QA. `/ultrawork` añade cinco fases con puertas y revisiones aisladas, tantas como el cambio necesite. Sáltate cualquier etapa que no necesites; cada etapa también funciona por sí sola.

**¿Qué workflow debería dirigir al equipo?**

| Lo que quieres | Ejecuta | Cómo termina |
|---|---|---|
| Plantear un objetivo y dejar que oma lo lleve | `/oma-mode` | Elige la ruta, la ejecuta sin preguntarte cuál usar y continúa hasta que un juez de contexto nuevo aprueba todos los criterios de finalización; se detiene con un informe parcial cuando hay criterios bloqueados o tras 5 iteraciones |
| Solo un plan | `/plan` | Un archivo de plan para trabajo de varias áreas, o una recomendación directa para trabajo pequeño |
| Una funcionalidad que abarca varias áreas, o ejecutar un archivo de `/plan` existente | `/work` | Carga un `plan-*.json` existente o crea uno mediante el PM, lanza ingenieros en paralelo nivel por nivel, verifica los checks de cada tarea (hasta 3 intentos) y ejecuta los bucles de revisión y corrección de QA (hallazgos CRITICAL y HIGH, hasta 2 rondas de revisión) |
| El mismo desarrollo con revisiones aisladas | `/ultrawork` | Cinco fases con gates (PLAN, IMPL, VERIFY, REFINE, SHIP) con hasta 10 revisiones, tantas como el cambio necesite, siempre en una sesión de revisor nueva |
| El equipo con temporizador | `oma schedule create qa-reviewer "review open PRs" --every 2h` | Un log en Markdown por ejecución en `~/.oma/schedule/runs/<id>/` |

Un slash command inicia un workflow: `/work` en la mayoría de los runtimes, `/skill:work` en Kimi Code y Pi. OpenCode usa `@work` y ZCode `$work`; en Codex, nombra el workflow en tu mensaje ([detalles](./SUPPORTED_AGENTS.md#skills-and-workflows)). Una petición en lenguaje natural no inicia ninguno, pero en los runtimes con prompt hook recibe igualmente una sugerencia de skills: los bancos de palabras clave multilingües se comparan con el prompt y dirigen a tu agente hacia las skills correspondientes ("run a security audit" trae `oma-qa`). La sugerencia es orientativa, y las palabras clave dentro de bloques de código se ignoran.

`/oma-mode`, `/work` y `/ultrawork` son **persistentes** cuando los invocas por su nombre, como slash command o en texto plano ("ultrawork: add rate limiting"). Entonces, cuando el agente intenta detenerse antes de tiempo, se le devuelve al trabajo (hasta 5 veces después de cada mensaje tuyo) hasta que digas **"workflow done"** o simplemente "stop". Estos son los únicos workflows que una frase en lenguaje natural puede iniciar, y solo por su nombre.

**Aún sin medir.** Todavía no se sabe si oma da mejores resultados que Claude Code sin complementos. Una [prueba con un solo prompt](../benchmarks/README.md) muestra cómo trabaja y cuánto cuesta: entre 4,04 $ y 8,19 $ cada una de las cuatro builds con oma, 2,37 $ la única build con Claude Code sin complementos. Tan pocas builds no permiten clasificar las herramientas.

<details>
<summary>Todos los workflows</summary>

| Comando | Qué hace |
|---------|--------------|
| `/architecture` | Sopesa los trade-offs de diseño y produce una recomendación, una revisión o un ADR |
| `/brainstorm` | Explora ideas y restricciones y produce un diseño aprobado antes de planificar |
| `/convert` | Convierte PDF/HWP/Office a Markdown, o transcodifica imágenes, video y audio con ffmpeg |
| `/debug` | Reproduce un bug, corrige la causa raíz, escribe un test de regresión y busca patrones similares |
| `/deepinit` | Escribe el AGENTS.md que necesita una base de código existente; otros documentos a pedido |
| `/design` | Delimita una tarea de diseño y entrega hallazgos, DESIGN.md o tokens mediante oma-design |
| `/docs` | Encuentra referencias rotas en la documentación y propone parches para los docs que tocó un diff |
| `/explain` | Convierte un diff, PR, rama o tema en un explicador HTML interactivo y autónomo |
| `/oma-mode` | Recibe un objetivo, elige la ruta, la ejecuta y continúa hasta que se cumple el objetivo o se alcanza un límite (persistente) |
| `/plan` | Desglosa una feature en tareas priorizadas con contratos de API |
| `/recap` | Resume tu historial de conversaciones con IA de un día o un periodo |
| `/review` | Revisa seguridad (OWASP Top 10), rendimiento, accesibilidad (WCAG 2.2 AA) y calidad del código |
| `/schedule` | Registra un trabajo de agente que se ejecuta en un intervalo recurrente |
| `/scm` | Gestiona ramas, merges, conflictos, worktrees y Conventional Commits |
| `/security` | Escanea código fuente, skills de agentes y componentes MCP, valida hallazgos y configura gates de CI |
| `/stack-set` | Detecta tu stack tecnológico y genera referencias específicas del stack para las skills de dominio |
| `/ultrawork` | Cinco fases (PLAN, IMPL, VERIFY, REFINE, SHIP), cada revisión en una sesión de revisor nueva (persistente) |
| `/video` | Convierte un brief en un MP4 terminado mediante un pipeline en el que las claves son opcionales |
| `/work` | Workflow canónico de equipo multiagente: carga o crea un plan, ejecuta especialistas en paralelo, verifica las tareas y ejecuta la revisión de QA (persistente) |

Una prueba evalúa la precisión de activación con un corpus etiquetado de 212 prompts en inglés y coreano. CI falla si false-fire supera el 10 % o missed-fire supera el 20 %. En la última medición, los valores fueron **0 % de missed-fire y 0 % de false-fire**. Referencia completa: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## Todo lo que incluye

<details>
<summary><strong>Planificar y diseñar</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Comando | Qué hace | Escribe |
|---|---|---|
| `/brainstorm` | Hace las preguntas aclaratorias de una en una y propone 2-3 enfoques que funcionan de forma distinta, y después pasa el relevo a `/plan`. No escribe código | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Clasifica el trabajo como simple, mediano o complejo; si es mediano o complejo, lo divide en tareas, cada una con un agente, dependencias, criterios de aceptación y un comando de comprobación, y define contratos de API cuando el trabajo cruza un límite | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, contratos en `.agents/results/api-contracts/` cuando hacen falta |
| `/architecture` | Lee primero las decisiones anteriores, compara al menos 2 opciones y marca como superseded los ADR reemplazados | Un ADR o una recomendación en `.agents/results/architecture/` |
| `/design` | Establece el alcance y el contexto, selecciona la guía de diseño para la tarea y después entrega hallazgos de auditoría, `DESIGN.md` o tokens mapeados al sistema de tokens existente del proyecto | Hallazgos, `DESIGN.md`, tokens de diseño |

</details>

<details>
<summary><strong>Construir</strong>: las skills de dominio, más <code>/stack-set</code> para adaptarlas a tu stack</summary>

| Skill | Construye |
|---|---|
| oma-frontend | UI en React/Next.js o Angular que sigue tus tokens y tus reglas de i18n y accesibilidad |
| oma-backend | APIs, autenticación y acceso a datos, en capas router → service → repository |
| oma-mobile | Apps con Flutter, React Native o Swift |
| oma-db | Esquemas, migraciones, optimización de consultas, planes de recuperación vectorial/RAG |
| oma-tf-infra | Terraform para cualquier nube, señalando los riesgos de drift, de cambios destructivos y de coste |
| oma-dev-workflow | Tareas de mise, lint/format/typecheck, commitlint, git hooks, CI/CD y releases |
| oma-observability | OpenTelemetry, SLOs, alertas y forense de incidentes |

`/stack-set` lee tus manifiestos y escribe referencias específicas del stack para las skills de backend, frontend y móvil. En un monorepo, los ingenieros de frontend, backend y móvil empiezan en la primera carpeta habitual que exista, como `apps/web` o `apps/api`; usa `-w` para cualquier otra.

</details>

<details>
<summary><strong>Revisar, corregir y entregar</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| Comando o skill | Qué hace | Escribe |
|---|---|---|
| `/review` | Una auditoría de dependencias y después OWASP Top 10, rendimiento, WCAG 2.2 AA y calidad del código. Cada hallazgo lleva file:line y código de corrección | El informe en el chat y en `.agents/results/result-review-<session>.md` |
| `/security` | Escanea tu código fuente, skills de agentes y servidores MCP (Cisco Skill and MCP Scanner; Deepsec o Cloudflare `security-audit` bajo petición) y valida los hallazgos. Las pruebas de penetración solo se ejecutan a petición explícita y contra una plataforma de ejecución que tú aportas y has revisado. El workflow exige que un motor que no llegó a ejecutarse se informe como fallido, no como limpio | `.agents/results/security/<run-id>/` |
| `/debug` | Reproduce el fallo, corrige la causa raíz con un cambio mínimo, añade un test de regresión y busca el mismo patrón en otras partes | La corrección y el test, y un informe del bug en `.agents/results/bugs/` |
| oma-refactor | Cambia la estructura sin cambiar el comportamiento: primero tests de caracterización, después pasos pequeños solo de refactor | `.agents/results/refactor/` |
| `/scm` | Conventional Commits divididos por cambio lógico; ramas, merges, rebases y worktrees | Commits y ramas |

</details>

<details>
<summary><strong>Documentación y conocimiento</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, traducción</summary>

| Comando o skill | Qué hace | Escribe |
|---|---|---|
| `/deepinit` | Anota lo que el código no dice, para que los agentes trabajen bien en un repo existente | `AGENTS.md` |
| `/docs` | Encuentra referencias rotas, aplica parches a los docs que tocó un diff (solo los parches que apruebes) y detecta traducciones desactualizadas | `docs/generated/doc-refs.json`, docs parcheados |
| `/explain` | Convierte un PR, una rama o un cambio en staging en un recorrido HTML con un cuestionario de 5 preguntas, o un tema en un explicador visual de una página | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Resume tus conversaciones con IA en todas tus herramientas para un día o un periodo | `.agents/results/recap/<date>.md` |
| oma-translation | Traducción que se lee como escrita por un nativo; los placeholders, el código y las claves de locale no cambian | Texto traducido |

</details>

<details>
<summary><strong>Investigación</strong>: búsqueda, mercado, artículos, escritura académica</summary>

| Skill | Qué hace | Escribe |
|---|---|---|
| oma-search | Búsqueda en documentación, web y código, indicando qué se leyó y qué solo se vio en extractos | Resultados con citas |
| oma-market | Puntos de dolor, tendencias y competidores a partir de señales de comunidad, enmarcados con SWOT, las 5 fuerzas de Porter y PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Búsqueda de artículos que lee un archivo compacto de afirmaciones (formato Knows, unos 700 tokens) en lugar del PDF completo (unos 10K tokens) | `<paper>.knows.yaml` |
| oma-academic-writing | Redacta y audita prosa académica según una rúbrica | Tu archivo |

</details>

<details>
<summary><strong>Contenido y medios</strong>: <code>/video</code>, <code>/convert</code>, presentaciones, imágenes, voz</summary>

| Comando o skill | Qué crea | Escribe |
|---|---|---|
| `/video` | Shorts, explicadores o demos como MP4 terminado; los proveedores con clave tienen alternativas sin clave | `.agents/results/videos/<run>/` con un manifiesto |
| oma-slide | Decks HTML de 1920×1080, exportados a PDF, PNG o PPTX | `.agents/results/slides/<session>/` |
| oma-image | Imágenes a través de las CLI de los vendors en las que tienes sesión iniciada, una junto a otra si quieres comparar | `.agents/results/images/<run>/` |
| oma-voice | Texto a voz y transcripción locales a través de la app Voicebox | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP u Office a Markdown; conversión de imagen, video y audio con ffmpeg | Junto al archivo de entrada |

Estos pipelines informan de que falta una fuente o una clave de vendor en lugar de devolver en silencio un resultado más pobre.

</details>

<details>
<summary><strong>Hooks que se ejecutan sin que se lo pidas</strong></summary>

| Hook | Qué hace | Desactivación / límite |
|---|---|---|
| Inicio por palabra clave | Inicia `/oma-mode`, `/work` o `/ultrawork` cuando una petición en lenguaje natural lo nombra | Se omiten las preguntas, las frases que solo mencionan el nombre, el texto pegado y los bloques de código |
| Skill injector | Dirige a tu agente hacia las skills adecuadas para el prompt | En pausa mientras hay un workflow persistente activo |
| Stop gate | Devuelve al trabajo un workflow persistente, salvo dentro de Orca o mientras sus subagentes sigan en marcha; con `oma goal set --gate test`, la parada se permite cuando ese script sale con código 0 en menos de 25 s | Di "workflow done"; también se libera tras 5 bloqueos sin un mensaje tuyo |
| Refactor guard | Al detenerse, marca para `refactor-engineer` los archivos editados de más de 500 líneas | Hay que activarlo: `refactor_guard.enabled` |
| Role guard | En Claude Code y Codex, impide que los roles que solo revisan o investigan editen el proyecto y que cualquier rol edite `.agents/` | `role_guard.enabled: false`; no ve una edición hecha desde el shell |
| Secret guard | Bloquea `git add` de `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` y archivos similares | Antepón `OMA_SCM_ALLOW_SECRETS=1` a ese comando concreto |
| Code-search guard | Bloquea la búsqueda recursiva nativa en el proyecto para que el agente use `oma-code`, Serena o Gortex. Un comando que también hace otro trabajo se ejecuta, con una pista | `providers.code_intelligence_guard: off` |
| Filtro de tests | Conserva solo los fallos y los resúmenes de la salida de los tests, para gastar menos tokens | `OMA_TEST_FILTER=0` |
| Memoria de sesión | Cuando cambias de sesión o la reanudas (o tras una compactación), vuelve a inyectar los eventos recientes de la sesión activa más lo que recupera AgentMemory | El proveedor de memoria `none` o `OMA_NO_AGENTMEMORY=1` desactiva la recuperación; la instantánea local de eventos se mantiene |

`oma hook probe` comprueba que los prompt hooks de oma aceptan la entrada de hooks de cada runtime (no lanza el runtime). Qué hooks conecta cada runtime se detalla en [Diferencias entre hosts](#host-differences).

</details>

<details>
<summary><strong>Agentes en paralelo y sesiones</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` ejecuta un rol en Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi o Qwen Code, con `--isolation worktree` y `--fallback-vendors`. Estos destinos de dispatch son un subconjunto de las integraciones del instalador.
- `oma run worktrees` da a cada tarea de un plan su propia carpeta. `oma run merge` te pregunta, confirma y fusiona las terminadas, y ejecuta las comprobaciones del plan sobre el resultado.
- Añade `--read-only` para una revisión: el agente no cambia ningún archivo y su respuesta se guarda como informe. Claude Code, Codex, Grok y Qwen Code arrancan igual que con `oma agent review`, y Pi arranca sin `edit`, `write`, `bash` ni `powershell`. Las demás CLI exigen un `read_only_flag` explícito; un flag ausente, vacío o que se sabe conflictivo detiene el dispatch. Los flags personalizados declaran soporte en tu CLI o wrapper. Las exclusiones de herramientas de Pi no restringen extensiones arbitrarias ni herramientas MCP; OMA no añade un sandbox del sistema operativo.
- `oma state list --all-projects` y `oma state get <sid>`: las sesiones y cada evento registrado.
- `oma stats get` (métricas de productividad), `oma retro` (una retrospectiva de git), `oma recap --window 7d` (lo que hiciste en tus herramientas de IA).
- `oma visualize --affected <paths>`: qué skills, workflows, agentes y comprobaciones dependen de los archivos de `.agents/` que cambiaste.

</details>

<details>
<summary><strong>Code intelligence, memoria y MCP</strong></summary>

| Ranura | Por defecto | Alternativas |
|---|---|---|
| Docs | Context7 | — |
| Búsqueda web | Búsqueda nativa del runtime | Brave Search |
| Code intelligence | `oma-code` | Serena, Gortex (experimental) |
| Memoria semántica | AgentMemory | Honcho (experimental), none |
| MCP de navegador | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` es el programa propio de OMA para preguntas sobre el código. Busca en todos los archivos y encuentra símbolos, definiciones, usos y errores en TypeScript, JavaScript, Python y Dart. En los hosts compatibles, el agente también sabe después de cada edición y de cada comando de shell qué errores son nuevos. Una pregunta inicia lo que necesita y lo termina después, así que nada queda en ejecución. La selección del proveedor es independiente del runtime del agente; las capacidades varían según el proveedor y el host.

En 883 preguntas nuevas sobre código en TypeScript, Python y Dart, `oma-code 0.3.1` dio 874 respuestas correctas, Serena 869 y Gortex 677 de las 853 que ofrece. `oma-code` va por delante en TypeScript y JavaScript. Serena va por delante en Dart y cuando cada tipo de pregunta cuenta con la frecuencia con la que los agentes la hacen. En el conjunto de todos los tipos, la diferencia entre ambos puede deberse al azar. Escribimos las preguntas nosotros mismos. Todos los números y lo que no es justo en ellos: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

Los agentes se coordinan mediante archivos simples en `.agents/state/`, sin ningún servicio externo. Detalles: [Proveedores de Capacidades](./capability-providers.md).

</details>

<details>
<summary><strong>Mejora con el tiempo</strong></summary>

- `oma skill eval` mide la mejora que aporta una skill frente a una baseline en tareas held-out ([guía de skill-eval](../web/docs/guide/skill-eval.md)).
- `oma emit` exporta el código fuente de `.agents/` como un paquete de Agent Skills, un paquete de Agent Plugins, un marketplace de plugins de Claude Code o `AGENTS.md`.

</details>

<details>
<summary><strong>Configuración y salvaguardas</strong></summary>

- Un único `.agents/oma-config.yaml`, propiedad del usuario, sobrevive a las actualizaciones (solo `oma update --force` lo restablece); encima pueden ir overlays privados `.local.yaml`. `language` define el idioma de respuesta.
- Las reglas de proyecto (backend, commit, database, debug, design y más) se cargan como reglas nativas en Claude Code y Cursor, y se indexan en el bloque gestionado de `AGENTS.md` que se escribe para Codex, Qwen Code y Pi.
- Las actualizaciones guardan copias de seguridad de la configuración y de las migraciones en `.agents/backup/`; las skills y los workflows incluidos se sustituyen en su sitio, así que mantén los cambios locales fuera de ellos. `oma uninstall --dry-run` muestra lo que se eliminaría. `first-fluke/oma-update-action@v1` ejecuta `oma update` en CI y abre un PR.

</details>

<details>
<summary><strong>Todas las skills</strong></summary>

| Skill | Qué hace |
|---|---|
| **oma-academic-writing** | Redacta, revisa y audita prosa académica |
| **oma-architecture** | Evalúa trade-offs arquitectónicos y define límites de módulos con análisis ADR/ATAM/CBAM |
| **oma-backend** | Construye APIs, autenticación y acceso a datos en Python, Node.js o Rust |
| **oma-brainstorm** | Explora ideas contigo antes de que te comprometas a construir |
| **oma-db** | Diseña esquemas, migraciones, índices y almacenes vectoriales |
| **oma-debug** | Encuentra la causa raíz, corrige el bug y escribe un test de regresión |
| **oma-design** | Construye sistemas de diseño con tokens, accesibilidad y layouts responsive |
| **oma-dev-workflow** | Automatiza CI/CD, releases y tareas de monorepo |
| **oma-docs** | Detecta referencias rotas en la documentación, la sincroniza con los cambios de código y señala la deriva de traducción |
| **oma-explanation** | Convierte un diff, PR, rama o tema en un explicador HTML autónomo, con cuestionario para los cambios de código |
| **oma-frontend** | Construye UI con React/Next.js o Angular |
| **oma-hwp** | Lee archivos HWP, HWPX, HWPML, Word, Excel y PowerPoint como Markdown |
| **oma-image** | Genera imágenes y variaciones guiadas por referencias, cambia una cosa en una imagen y puede comparar proveedores de IA lado a lado |
| **oma-market** | Investiga tu mercado a partir de señales de comunidad y lo encuadra con SWOT, 5F y PESTEL |
| **oma-mobile** | Construye apps móviles con Flutter, React Native o Swift nativo |
| **oma-observability** | Enruta el trabajo de observabilidad entre métricas, logs, trazas, SLOs y forense de incidentes |
| **oma-orchestration** | Ejecuta múltiples agentes en paralelo desde el CLI |
| **oma-pdf** | Convierte archivos PDF a Markdown |
| **oma-pm** | Planifica tareas, desglosa requisitos y define contratos de API |
| **oma-qa** | Revisa los cambios en cuanto a corrección, seguridad OWASP, rendimiento y accesibilidad |
| **oma-recap** | Convierte tu historial de conversaciones en resúmenes de trabajo organizados por tema |
| **oma-refactor** | Refactoriza sin cambiar el comportamiento, con selección de hotspots, pruebas de caracterización y pasos pequeños solo de refactor |
| **oma-scholar** | Busca literatura académica y genera sidecars de artículos Knows para afirmaciones, evidencias y revisión por pares |
| **oma-scm** | Gestiona ramas, fusiones, worktrees y Conventional Commits |
| **oma-search** | Dirige cada consulta a la mejor fuente e informa de dónde procede cada resultado y de si realmente se leyó |
| **oma-security** | Escanea código fuente, habilidades de agentes y componentes MCP y valida hallazgos; las pruebas de penetración solo se ejecutan en una plataforma aportada y revisada por el usuario |
| **oma-skill-creation** | Escribe y audita nuevos skills de OMA |
| **oma-slide** | Genera decks de presentación HTML y los exporta a PDF/PNG/PPTX |
| **oma-tf-infra** | Aprovisiona infraestructura multi-cloud con Terraform |
| **oma-translation** | Traduce para que el resultado parezca escrito por un hablante nativo |
| **oma-unslop** | Revisa y simplifica el texto de interfaces y páginas de destino. |
| **oma-video** | Genera videos cortos, explicativos y demos mediante un pipeline de HyperFrames en el que las claves son opcionales |
| **oma-voice** | Genera voiceovers y transcribe audio en el propio dispositivo |

</details>

<a id="works-with"></a>
## Compatibilidad

Destinos del instalador: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode y ZCode. Conecta un runtime que te saltaste con `oma link <vendor>`. Los runtimes difieren en los hooks que ofrecen; la matriz completa está en [Agentes soportados](./SUPPORTED_AGENTS.md).

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md) añade un panel lateral y acciones en la paleta de comandos (Orca 1.4.197+ con plugins experimentales).
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md) conecta las comprobaciones de OMA mediante un plugin de Cordis. Necesita `oma` en tu `PATH`.

<details>
<summary>Logos de runtimes (destinos del instalador más Amp y DeepSeek Harness)</summary>

nativo = oma escribe los propios archivos de configuración del runtime; adaptador = oma además añade shims de hooks o de agentes. Amp lee `.agents/skills/` por sí mismo y no es un destino del instalador.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>nativo + adaptador</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>nativo + adaptador</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>SSOT nativo</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>nativo + adaptador</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>dispatch nativo</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis plugin</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>compatible nativamente</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>compatible nativamente</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>lee .agents/skills</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>nativo + adaptador</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>hooks nativos</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>hooks nativos + agentes</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& más</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Diferencias entre hosts: qué runtimes tienen detección de palabras clave y Stop gate</summary>

| Runtime | Detección de palabras clave | Stop gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | sí | sí |
| Cursor | sí | sí (vuelve a entrar como mensaje de seguimiento) |
| Antigravity | sí | sí (ejecuta los handlers con bun, no con el wrapper de `oma`) |
| OpenCode, Pi | sí | best-effort (Pi necesita una build con `agent_settled`) |
| Kiro | sí | no: Kiro ignora la salida del Stop hook |
| CommandCode | sin prompt hook | sí |
| GitHub Copilot | en parte: Copilot descarta el texto del prompt hook | sí |
| Hermes, ZCode | sin hooks | sin hooks |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Modelos por agente</summary>

`model_preset` en `.agents/oma-config.yaml` elige qué modelo usa cada rol de agente. El valor por defecto, `auto`, sigue la configuración de agentes y modelos del propio runtime en ejecución.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` usa Claude para arquitectura, QA, PM y docs, y Codex `gpt-6.1-terra` para los roles de implementación, así que necesita tanto Claude Code como Codex CLI.
- `free` pasa por un gateway de FreeLLMAPI y necesita `FREELLM_API_KEY` y un servidor en ejecución.
- `kiro` no aparece en el menú del instalador; defínelo en el archivo de configuración.
- `oma doctor --profile` imprime el modelo resuelto para cada rol.
- Guía completa: [Modelos por agente](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

<a id="faq"></a>
## Preguntas frecuentes

<details>
<summary><strong>¿Necesito todas las skills?</strong></summary>

No. Consulta [Presets de skills](#install); `All` es la opción segura por defecto.

</details>

<details>
<summary><strong>¿Cómo sé que está funcionando?</strong></summary>

`oma doctor` muestra las skills instaladas y avisa cuando los hooks no encuentran `oma`. Durante un workflow persistente, `oma state list` muestra la sesión activa y `oma state get <sid>` sus eventos de gate. También avisa cuando la CLI es más antigua que los assets del proyecto.

</details>

<details>
<summary><strong>¿Gasta más tokens?</strong></summary>

Normalmente, sí. Las skills solo se cargan cuando una tarea las necesita, pero los workflows multiagente y las revisiones con contexto nuevo gastan más. En la [prueba con un solo prompt](../benchmarks/README.md), una build con oma costó entre 1,7 y 3,5 veces lo de Claude Code sin complementos.

</details>

<details>
<summary><strong>El Stop hook no deja de bloquear. ¿Cómo salgo?</strong></summary>

Envía "stop", "cancel" o "workflow done" como mensaje completo (también sirven los demás idiomas soportados), o borra `.agents/state/<workflow>-state-<sid>.json`. Si no haces ninguna de las dos cosas, se libera solo tras 5 bloqueos sin un mensaje tuyo y registra el workflow como fallido.

</details>

<details>
<summary><strong>¿Cómo actualizo o desinstalo?</strong></summary>

`oma update` actualiza skills, workflows y hooks y conserva tu configuración (`--with-new-skills` añade las skills nuevas de la release; `oma update mcp` vuelve a elegir el MCP de navegador). `oma uninstall --dry-run` muestra lo que se eliminaría; `oma uninstall` lo elimina y conserva `oma-config.yaml`, `mcp.json` y las skills que escribiste tú. Más soluciones: [Solución de problemas](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>¿Qué deja oh-my-agent en manos del modelo?</strong></summary>

La planificación y la elección del siguiente paso quedan en manos del modelo de tu agente; oma no tiene un grafo de workflow fijo. Lo que oma impone fuera del modelo: guardarraíles de herramientas (los guards de secretos y de búsqueda), presupuestos, límites de reintentos y de parada, un event log y, cuando defines un gate, una parada que espera a que pasen tus propias comprobaciones.

</details>

## Más información

- **[Sitio de documentación](https://first-fluke.github.io/oh-my-agent/)**: guías, tutoriales y referencia del CLI. Empieza por [Inicio rápido](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) e [Instalación](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Por qué oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: cuándo elegirlo y qué concesiones implica
- **[Informe de Benchmark](../benchmarks/README.md)**: builds de prueba con oma, Claude Code sin complementos, superpowers, ECC y oh-my-claudecode sobre un prompt, con método, puntuaciones, capturas y salvedades
- **[Agentes Soportados](./SUPPORTED_AGENTS.md)**: matriz de soporte entre runtimes
- **[Documentación Detallada](./AGENTS_SPEC.md)**: spec técnico y arquitectura
- **[Proveedores de Capacidades](./capability-providers.md)**: `oma-code`, Serena, y configuración experimental de Gortex y Honcho, enrutamiento y límites

> Marca el proyecto con una estrella en GitHub:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Plantilla starter: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## Referencias

<details>
<summary>Investigación en la que se basa (6 artículos)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## Licencia

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
