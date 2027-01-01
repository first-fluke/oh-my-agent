---
title: "Comandos CLI"
description: Referencia completa de cada comando CLI de oh-my-agent, con sintaxis, opciones y ejemplos organizados por categoría.
---

# Comandos CLI

Después de instalar globalmente (`bun install --global oh-my-agent`), usa `oma` o `oh-my-agent`. Para usarlo una sola vez sin instalarlo, ejecuta `npx oh-my-agent`.

La variable de entorno `OH_MY_AG_OUTPUT_FORMAT` se puede establecer en `json` para que JSON sea la salida predeterminada en los comandos que usan las opciones compartidas `--json` / `--output`. Un `--output text` explícito sigue teniendo prioridad.

Si un comando falla con `Unknown command`, `Unexpected argument` o `Removed option`, consulta [Formas eliminadas](#aliases) en esta página; para problemas de instalación, hooks y runtime, consulta [Solución de problemas](../guide/troubleshooting.md).

## Comenzar con una tarea {#start-with-a-task}

Elige el comando más pequeño que responda a tu pregunta. Cada comando de abajo imprime una ruta o un informe que puedes revisar antes de pasar al siguiente paso.

| Tarea | Empieza aquí | Resultado esperado |
|:-----|:-----------|:----------------|
| Instalar o reparar un proyecto | `oma install` y luego `oma doctor` | Recursos instalados y un informe de salud; usa `oma doctor --profile` cuando la duda sea la resolución del modelo. |
| Encontrar un comando u opción desde un agente | `oma describe` o `oma describe "image generate"` | JSON con los argumentos, las opciones y los comandos anidados. |
| Generar una imagen | `oma image generate "<prompt>" --output json` | Rutas de imágenes y un manifiesto en `.agents/results/images/`. |
| Planificar o renderizar un video | `oma video generate "<brief>" --dry-run` | Un directorio de ejecución con artefactos de planificación; ejecuta compose y render después de escribir la composición. |
| Generar voz o transcribir audio | `oma voice say "<text>" --profile <name>` u `oma voice transcribe <file>` | Un archivo WAV o una transcripción en Markdown, cada uno con manifest, bajo `.agents/results/voice/`. |
| Crear un explicador de código interactivo | `/explain` | Un artefacto HTML autocontenido y validado en `.agents/results/explain/`. |
| Validar un explicador HTML | `oma explain validate <file>` | Comprobación determinista del HTML autocontenido. |
| Investigar señales de la comunidad | `oma market detect-trap "<topic>"` | Un resultado de preflight; continúa con `oma market resolve --output json` y la ejecución upstream solo si pasa. |
| Convertir o inspeccionar un artículo | `oma scholar search "<query>"` | Resultados de búsqueda de Knows, OpenAlex o Semantic Scholar; obtén un sidecar con `oma scholar get`. |
| Crear una presentación | `oma slide create --output-dir <dir>` | Un directorio de trabajo que se puede escribir, validar, empaquetar y exportar. |
| Revisar el drift de la documentación | `oma docs verify --json` | Un informe estructurado de referencias rotas y un índice de referencias regenerado. |
| Programar un agente recurrente | `oma schedule create backend "<task>" --every 2h --dry-run` | La expresión cron resuelta; no se registra nada hasta que lo vuelvas a ejecutar sin `--dry-run`. |
| Comprobar la calidad de las habilidades | `oma skill lint` o `oma skill audit` | Informes offline; consulta [Elegir un comando de habilidad](#choosing-a-skill-command) antes de usar cualquier comando que llame a modelos. |

Los nombres canónicos de abajo proceden de `oma describe`. Solo se aceptan estas rutas separadas por espacios: las formas antiguas como `slide new`, `slide viewer`, `image list-vendors` y `video list-providers`, las formas con dos puntos como `agent:spawn` y los nombres cortos `viz`, `s` e `img` fallan con `Unknown command` o `Unexpected argument`. Consulta [Alias y formas eliminadas](#aliases).

## Superficie actual de comandos {#current-command-surface}

Usa el `--help` de cada familia o `oma describe <path>` para la gramática exacta de los argumentos; [Opciones del CLI](./options.md) enumera los flags del registro para cada ruta de comando.

| Familia | Rutas registradas |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

Otros procesos de OMA llaman a algunos puntos de entrada internos (`hook script`, `hook cli-update`, `schedule inspect`). Siguen funcionando, pero la ayuda y `oma describe` los ocultan; no hace falta ejecutarlos a mano.

Cuando un comando delega los argumentos restantes a otra herramienta, el registro deja sus opciones abiertas de forma deliberada. Esto se aplica a `market run` y `profile run`; lee la ayuda upstream resuelta antes de ejecutar una operación que modifique datos o use la red.

---

## Configuración e instalación {#setup-installation}

### install

`oma` sin argumentos inicia el instalador de runtime interactivo. `oma install` es la forma explícita y acepta un preset de habilidades además de opciones para seleccionar proveedores. Para cargar instrucciones temporales en una sola tarea, consulta [Elegir una configuración](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Opción | Valores aceptados |
|:-------|:----------------|
| `--preset <name>` | Un preset de instalación por rol (`all`, `engineer`, `researcher` o `marketing`) o un preset heredado solo de habilidades (`frontend`, `research`, `fullstack` y los demás [presets de habilidades con nombre](../getting-started/installation.md#presets)). La selección Custom individual usa el menú interactivo. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origen de la API de Honcho (predeterminado para conexiones nuevas: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID del workspace de Honcho (predeterminado para conexiones nuevas: `oma`) |

Si omites `--web-search`, `--code-intelligence` y `--semantic-memory`, se conserva la selección de proveedor guardada. `--honcho-url` y `--honcho-workspace` configuran una conexión nueva de Honcho cuando se selecciona ese proveedor. El flag raíz `-y, --yes` omite los prompts y usa los valores predeterminados; `--global` apunta a `$OMA_HOME/.agents/` (predeterminado: `~/.oma/.agents/`). La instalación de proyecto permanece en `<cwd>/.agents/` aunque `OMA_HOME` esté establecido.

`--preset` tiene prioridad sobre el prompt interactivo de presets y sobre el valor predeterminado `all` en modo desatendido. Los nombres desconocidos, los valores vacíos y `custom` se rechazan antes de la instalación. Un paquete de rol inicializa la lista de habilidades, la selección del MCP de navegador DevTools y el proveedor de inteligencia de código, y se guarda en el nivel superior como `preset:` en `.agents/oma-config.yaml`; cada valor inicializado puede cambiarse igualmente en su propio prompt. Un nombre heredado solo de habilidades selecciona únicamente contenido de habilidades. Ninguna de las dos capas filtra archivos compartidos, definiciones de flujo de trabajo/agente ni hooks, y ambas conservan otras habilidades instaladas. Por ello, las [dependencias de flujos de trabajo](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) pueden diferir del paquete seleccionado.

**Qué hace:**
1. Ejecuta las migraciones que no requieren seleccionar un proveedor.
2. En modo interactivo, detecta otras herramientas de agentes y pregunta si deseas desinstalarlas (por defecto: conservar). `--yes`, `OMA_YES` y las instalaciones en CI las conservan; `oma update` no ofrece eliminarlas.
3. Usa `--preset` cuando se indica; en caso contrario, solicita primero un preset de instalación en modo interactivo (sus habilidades iniciales pueden ajustarse o sustituirse mediante selección Custom) y reutiliza el `preset:` guardado en una reinstalación desatendida. Una configuración desatendida nueva sin `--preset` instala todas las habilidades.
4. Si se selecciona backend, solicita la variante del lenguaje (Python, Node.js, Rust, Other).
5. Pregunta qué herramientas CLI configurar.
6. Descarga el tarball más reciente del registro.
7. Instala recursos compartidos, flujos de trabajo, configuraciones y las habilidades seleccionadas.
8. Instala adaptaciones para los proveedores seleccionados. Consulta [efectos de la instalación](../getting-started/installation.md#what-the-installer-also-does-by-default) para ver los cambios a nivel de proyecto y HOME.
9. Crea symlinks del CLI.
10. Ofrece la configuración **global** recomendada de git (requiere confirmación explícita):
    - `rerere.enabled=true` — reutilización de conflictos de merge entre agentes
    - `init.defaultBranch=main` — rama predeterminada coherente para repositorios nuevos
    - Se omite por completo con `--yes` / CI (muestra indicaciones para corregirlo manualmente)
11. Ofrece configurar MCP cuando corresponde.
12. Solicita la estrella de GitHub si `gh` está autenticado.

El resumen final lista las habilidades seleccionadas y comprueba los manifests de habilidades referenciados usando los archivos realmente presentes, incluidas las habilidades conservadas y las ramas condicionales. Informa de referencias a habilidades de flujos de trabajo o agentes faltantes o ilegibles y remite al comando doctor de esa raíz de instalación. Se trata de cobertura estática de manifests; no se verifican contenidos de recursos, herramientas, proveedores ni ejecución.

**Ejemplo:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Comprobación de salud de las instalaciones del CLI, las configuraciones MCP y el estado de las habilidades.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON. El comando termina con `1` cuando el recuento `issues` del informe es mayor que cero. |
| `--output <format>` | Formato de salida (`text` o `json`) |
| `--profile` | Muestra la matriz de salud del perfil. Presenta el slug del modelo resuelto, el CLI y el estado de autenticación de cada agente a partir de `model_preset` y las sobrescrituras `agents:` activas. Consulta [Modelos por agente](../guide/per-agent-models.md). |

**Qué verifica:**
- Instalaciones del CLI: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` y `pi` (versión y ruta). Un CLI ausente cuenta como problema solo si `vendors:` en `oma-config.yaml` lo incluye.
- Estado de autenticación de cada CLI.
- Configuración MCP de cada CLI instalado: el primer archivo que lee el host y que nombra un servidor, primero el del proyecto y luego el del usuario.
- Skills instaladas: cuáles están presentes y cuál es su estado.
- Directorio del almacén de memoria: existencia y cantidad de archivos de `.agents/state/memories/` (los proyectos antiguos usan como fallback la ruta legacy `.serena/memories/`).
- Marcadores de instalación duplicados (proyecto frente a global) y advertencias relacionadas.
- Configuración **global** recomendada de git (`gitRecommended` en JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Cada discrepancia cuenta para el total de incidencias (`issues` en JSON)
- Archivo de contexto del proveedor del proyecto (bloque OMA de `AGENTS.md` cuando está instalado Codex, Qwen o Claude Code ≥ 2.1.277).
- Salud de AgentMemory y de state/hooks, los lenguajes para los que responde `oma-code` y contadores de incidencias relacionados.
- Habilidades y flujos de trabajo de los proveedores que figuran en `vendors` (`hostSkills` en JSON): lo que falta en la carpeta que lee cada uno, que es `.agents/skills` para la mayoría y una carpeta propia para Claude Code, Hermes y Kiro. Cada carpeta incompleta cuenta en el total de incidencias, y `oma link` la completa.
- Entradas antiguas en las carpetas de los proveedores: enlaces y archivos que escribió oma, para un proveedor seleccionado o no. Las de un flujo de trabajo o una habilidad que ya no existe en `.agents/` (`danglingWrappers` en JSON) abren un archivo inexistente, y cada una cuenta en el total de incidencias. Las que muestran una habilidad o un flujo de trabajo por segunda vez (`secondEntries` en JSON) son solo un aviso. `oma link` elimina ambas.
- Enlaces que Git escribió como archivos de texto (`linkTexts` en JSON), como ocurre en Windows sin el modo de desarrollador: el proveedor no encuentra nada ahí y OMA deja el archivo como está. El informe los nombra junto con los comandos que ayudan; consulta [Solución de problemas](../guide/troubleshooting.md#find-your-error). Todos juntos cuentan como una sola incidencia.
- Habilidades retiradas (`retiredSkills` en JSON): habilidades que oma instaló y que esta versión ya no distribuye. Se conservan, porque nada en el disco indica si las modificaste, y el informe muestra el comando que elimina cada una. Es un aviso y no cuenta como incidencia.
- Skills listadas dos veces (`pluginDuplicates` en JSON): el plugin oh-my-agent de Claude Code o de Codex está activo y `oma install` dio las mismas skills al proyecto o a ti. El informe nombra las skills y explica cómo desactivar el plugin para este proyecto. No se desactiva nada y no cuenta como problema.
- Informes en Codex (`codexReports` en JSON): el proyecto usa Codex, pero tu configuración de Codex mantiene `.agents/results` y `.agents/state` en solo lectura. El informe nombra la página con el ajuste, [Permisos de Codex](../guide/codex-permissions.md). No cuenta como problema.

**Reparación automática:** Si detecta habilidades ausentes, `doctor` ofrece instalarlas de forma interactiva. Si falta la configuración de git recomendada o es incorrecta, ofrece las mismas correcciones globales opt-in que install/update. Sin una terminal, o con `CI=true` u `OMA_YES=1`, no pregunta nada e informa de estos hallazgos con el comando que corrige cada uno.

**Ejemplos:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Actualiza las habilidades a la versión más reciente del registro.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `-f, --force` | Sobrescribe los archivos de configuración personalizados (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Instala las habilidades nuevas de esta versión; sin este flag, decide el preset de instalación guardado (`all` incorpora las habilidades nuevas, los paquetes de rol curados no); en caso contrario, solo se actualizan las habilidades ya instaladas. |
| `--ci` | Ejecuta en modo CI no interactivo (omite prompts y usa salida de texto plano) |
| `-y, --yes` | Omite los prompts. El alcance de proveedores no cambia: solo se actualizan los directorios de proveedores existentes, salvo que se indique `--all` o `--vendor`. |
| `--allow-downgrade` | Sustituye los assets instalados más nuevos por la versión de esta CLI más antigua. Sin la opción, `oma update` primero actualiza la CLI y se detiene, o termina con un error y el comando que debes ejecutar, sin escribir assets (en modo interactivo puede preguntar). |
| `--all` | Crea o actualiza todos los proveedores compatibles con alcance de proyecto. |
| `--vendor <vendors>` | Crea o actualiza proveedores concretos. Acepta una lista separada por comas, como `claude,qwen`. |
| `--preset <name>` | Preset de instalación que se vuelve a aplicar y se guarda (`all`, `engineer`, `researcher` o `marketing`). Sin él, el `preset:` guardado decide la política para habilidades nuevas. También se acepta como `oma update mcp --preset <name>`, donde vuelve a aplicar la selección inicial de navegador del paquete. |

**Qué hace:**
1. Toma la versión de la CLI en ejecución como la release que se instala (`bunx oh-my-agent@25.9.0 update` instala la 25.9.0).
2. La compara con la versión local en `.agents/skills/_version.json`.
3. Si ya está actualizada, termina.
4. Descarga el asset `agent-skills.tar.gz` de esa release y verifica su checksum antes de extraerlo. Una release sin ese asset detiene la ejecución.
5. Conserva los archivos personalizados por el usuario (salvo que se use `--force`).
6. Copia los archivos nuevos sobre `.agents/`.
7. Restaura los archivos conservados.
8. Actualiza las adaptaciones de proveedores y refresca los symlinks. De forma predeterminada, solo toca los directorios de proveedores que ya existen en el proyecto. El mismo paso elimina los wrappers de oma cuyo flujo de trabajo o habilidad ya no existe en `.agents/`, en todas las carpetas de proveedores, incluidos los proveedores no seleccionados y la carpeta retirada `.gemini/`. Esta limpieza también se ejecuta cuando la instalación ya está actualizada.
9. Ofrece la configuración **global** recomendada de git (el mismo opt-in que en install: `rerere.enabled`, `init.defaultBranch`). Se omite con `--yes` / `--ci` y cuando no hay una terminal.

**Ejemplos:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` tiene sus propias opciones `--yes`, `--ci`, `--all`, `--vendor <vendors>` y `--preset <name>`. Selecciona servidores MCP de navegador compatibles (Aside, Chrome DevTools o Firefox DevTools) o el CLI ego lite para los proveedores elegidos con alcance de proyecto. También sincroniza la entrada MCP de `providers.code_intelligence`.

### uninstall

Previsualiza o elimina archivos propiedad de OMA del directorio raíz de instalación seleccionado:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` enumera las eliminaciones sin cambiar archivos. `--yes` omite el prompt de confirmación. El comando conserva `oma-config.yaml`, `mcp.json` y las habilidades, agentes, flujos de trabajo y reglas que hayas escrito.

En las carpetas de host elimina los hooks, plugins, agentes y reglas generados de OMA, las entradas MCP que inician `oma` y el bloque OMA en `AGENTS.md`. Tus propias entradas en esos mismos archivos permanecen; la previsualización marca esos archivos con `~`. Otros ajustes que añadió OMA, como permisos, `env`, servidores MCP de navegador, líneas en `.gitignore` y `.githooks/`, también permanecen.

El servicio AgentMemory, `oma-code` y los temporizadores que versiones anteriores configuraron para Serena dan servicio a todos los proyectos de la máquina, así que solo `oma uninstall --global` los elimina.

Si la previsualización incluye un archivo que todavía necesitas, detente y conserva la salida de dry-run para revisarla.

### link

Regenera los archivos nativos de los proveedores a partir de la fuente de verdad `.agents/` sin reinstalar.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` previsualiza lo que se escribiría sin cambiar archivos.

**Ejemplos:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Sin `--global`, link apunta a `<cwd>/.agents/`; con él, apunta a `~/.oma/.agents/` (o `$OMA_HOME/.agents/`). `OMA_HOME` no cambia el destino del proyecto. Consulta [Instalación global](../guide/global-install.md).

**Qué hace:**
1. Reconstruye los archivos de agentes nativos de los proveedores a partir de `.agents/agents/`.
2. Refresca los hooks y la configuración local de los proveedores seleccionados.
3. Regenera el bloque de integración de `AGENTS.md` para cada proveedor configurado, incluido Claude Code. `CLAUDE.md` y `GEMINI.md` nunca se crean ni reciben un bloque OMA. Claude Code ≥ 2.1.277 lee `AGENTS.md` de forma nativa, pero lo ignora siempre que existe un `CLAUDE.md`, así que, cuando hay un `CLAUDE.md` propiedad del usuario, link añade una única línea de importación `@AGENTS.md`; `oma update` también elimina el bloque OMA legacy de `CLAUDE.md` en cuanto se detecta esa versión, o cuando `vendors` no incluye `claude`.
4. Enlaza cada workflow en `.agents/skills`, la carpeta que lee la mayoría de los proveedores. Claude Code, Hermes y Kiro no la leen, así que el comando pone enlaces a las habilidades y los workflows en la carpeta propia de cada uno y la crea si falta. La de Hermes está en tu HOME y solo se crea cuando Hermes figura en `vendors`.
5. Elimina las entradas antiguas de oma de todas las carpetas de proveedores, no solo de los proveedores que se enlazan: enlaces y archivos generados cuyo flujo de trabajo o habilidad ya no existe, y todos ellos cuando el proveedor lee `.agents/skills` por sí mismo. Un archivo que escribiste o modificaste se conserva. Si todavía lleva a un flujo de trabajo que ya no existe, un aviso lo nombra. `--dry-run` lista lo que se eliminaría.
6. Escribe cada servidor con una dirección (`url`) de `.agents/mcp.json` en el archivo MCP de cada proveedor, en la forma que ese proveedor espera, e indica dónde iniciar sesión en él. Un proveedor conserva el servidor que ya tenga con ese nombre; Cursor y Antigravity siguen el archivo compartido. Un servidor que OMA copió a Claude Code, Cursor o Antigravity se elimina cuando sale del archivo compartido, salvo que hayas cambiado su entrada. Un servidor cuyas cabeceras o dirección contienen una clave o una referencia no pasa a ningún otro proveedor; link indica a cuáles les falta.

Úsalo después de editar `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` o las definiciones de hooks.

**Comportamiento del modelo:**
- El dispatch nativo del mismo proveedor usa el modelo definido en el archivo de agente generado por el proveedor.
- El dispatch de fallback externo usa el `default_model` de cada proveedor en `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Comportamiento del dispatch:**
- Si el proveedor de destino coincide con el runtime actual y ese runtime admite agentes de rol nativos, OMA usa el dispatch nativo.
- De lo contrario, OMA recurre a `oma agent spawn`.

### Reconfigurar una instalación existente {#setup-workflow}

No existe un flujo de trabajo `/setup`. Para cambiar un proyecto instalado, vuelve a ejecutar `oma install` o usa `oma update mcp` para elegir los servidores MCP de navegador. Comprueba la resolución de modelos por agente con `oma doctor --profile`; los modelos fijados por agente se configuran en `agents:` de `.agents/oma-config.yaml` ([Modelos por agente](../guide/per-agent-models.md)).

---

## Supervisión y métricas {#monitoring-metrics}

### stats {#stats}

Muestra las métricas de productividad.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Métricas registradas:**
- Cantidad de sesiones
- Skills usadas (con su frecuencia)
- Tareas completadas
- Tiempo total de sesión
- Archivos modificados, líneas añadidas y líneas eliminadas
- Marca de tiempo de la última actualización

**Telemetría de costes** (agregada a partir de todos los archivos `session-cost-*.md` bajo `.agents/state/memories/`):
- Tokens registrados, distinguiendo el uso nativo real de las estimaciones basadas en la longitud del prompt
- Total de spawns
- Spawns reservados y ejecuciones con cobertura parcial de uso nativo
- USD estimados mediante una tabla de tarifas por proveedor; esta estimación es independiente de los conteos reales de tokens
- Desglose por proveedor (tokens · spawns · USD)

La estimación en USD no es un importe exacto de facturación. Configura `session.quota_cap` en `.agents/oma-config.yaml` para bloquear el siguiente spawn cuando el uso de tokens registrado o el recuento de spawns alcancen un límite. Si falta el uso nativo, se mantiene una estimación explícita y los subprocesos en ejecución no se interrumpen. Consulta [Límites de cuota de sesión](../guide/configuration-reference.md#session-quota-caps).

Las métricas se almacenan en `.agents/state/metrics.json`; cuando existe, también se lee el archivo legacy `.serena/metrics.json`. Los datos se recopilan de las estadísticas de git y de los archivos de memoria.

**Ejemplos:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap {#recap}

Resume el historial de conversaciones de herramientas de IA entre sesiones de Claude, Codex, Antigravity, Qwen, Cursor y Grok.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `--window <period>` | Ventana temporal: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Fecha específica (`YYYY-MM-DD`); tiene precedencia sobre `--window` | |
| `--since <date>` | Primer día de un periodo (`YYYY-MM-DD`); no se combina con `--window` ni `--date` | |
| `--until <date>` | Último día del periodo, incluido (`YYYY-MM-DD`); requiere `--since` | hoy |
| `--tool <tools>` | Filtro separado por comas: `grok,claude,codex,qwen,cursor,antigravity` | todas |
| `--top <n>` | Muestra los N proyectos o temas principales | |
| `--sort <metric>` | Ordena por `count` o `duration` | `count` |
| `--mermaid` | Genera un gráfico de Gantt de Mermaid | |
| `--graph` | Abre un gráfico interactivo en el navegador | |
| `--json` / `--output <format>` | Salida legible por máquina | `text` |

**Ejemplos:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Últimos 7 días
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro {#retro}

Retrospectiva de ingeniería con métricas y tendencias.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Argumentos:**

| Argumento | Descripción | Predeterminado |
|:---------|:-----------|:--------|
| `window` | Ventana temporal `<n>h`, `<n>d` o `<n>w` (por ejemplo, `24h`, `7d`, `2w`). No se aceptan meses; usa `30d`. | Últimos 7 días |

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |
| `--compare` | Compara la ventana actual con la ventana anterior de la misma duración |

**Qué muestra:**
- Resumen apto para un tuit (métricas en una línea)
- Tabla de resumen (commits, archivos modificados, líneas añadidas/eliminadas y contribuidores)
- Tendencias frente a la última retrospectiva (si existe una instantánea anterior)
- Clasificación de contribuidores
- Distribución horaria de los commits (histograma por hora)
- Sesiones de trabajo
- Desglose de tipos de commit (feat, fix, chore, etc.)
- Hotspots (archivos con más cambios)

En un clon parcial (`git clone --filter=blob:none`) se omiten los recuentos de líneas (`null` en JSON), porque Git tendría que descargar para ellos el contenido antiguo de los archivos.

**Ejemplos:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## Home global, sesiones y perfiles locales {#global-home-sessions-and-local-profiles}

### home migrate {#home-migrate}

Copia las definiciones globales propiedad de OMA y los metadatos de runtime en el home unificado:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` selecciona la raíz de almacenamiento global; su valor predeterminado es `~/.oma`. Las definiciones
usan su `.agents/`; las programaciones usan `schedule/`; el índice de nombres de claves del vault
usa `state/`. El almacenamiento de perfiles usa `u/`, salvo que `OMA_STATE_HOME` seleccione explícitamente
otra raíz de perfiles.

La migración conserva el contenido original, omite las copias idénticas, combina los nombres de
claves del vault e informa de los conflictos de destino o de los datos en uso. Los directorios de habilidades
verificados como propiedad de OMA se pueden archivar en `$OMA_HOME/backup/legacy-global-skills/`
antes de que sus antiguas rutas de descubrimiento se conviertan en enlaces gestionados hacia las copias migradas.
Las habilidades del usuario y los enlaces ajenos permanecen en su sitio. No mueve la autenticación
de los proveedores, los secretos del llavero del sistema operativo ni los datos de memoria externos. La instalación
y la actualización globales ejecutan esta migración automáticamente. El registro de trabajos del sistema operativo es independiente:
ejecuta `oma schedule sync` después de la migración cuando existan programaciones.

### state list {#state-list}

Enumera las sesiones de flujo de trabajo de OMA del proyecto actual. El descubrimiento global explícito
enumera las sesiones de todos los proyectos del perfil local seleccionado:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` es de solo lectura. No se puede combinar con la activación ni el
mantenimiento de sesiones. Las lecturas y escrituras normales de sesiones conservan el alcance del proyecto.
Las sesiones legacy de otros repositorios primero deben migrar al almacenamiento de HOME para
aparecer en el listado agregado.

### profile {#profile}

Gestiona los perfiles de almacenamiento local en `~/.oma/u/<slot>/`. Los slots son
enteros decimales no negativos; son independientes de los presets de modelos y
de las cuentas de inicio de sesión de los proveedores.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` imprime la activación del shell; al evaluarla se establece `OMA_PROFILE` en el
shell actual. Ejecutarlo por sí solo no modifica el shell padre, no cambia las
aplicaciones ya ejecutándose ni guarda un valor predeterminado separado solo para el CLI. Los comandos del CLI
y los hooks del proveedor iniciados desde el shell activado heredan el mismo perfil.
El perfil predeterminado es `0`; el almacenamiento sigue a `OMA_HOME` (predeterminado: `~/.oma`). Un `OMA_STATE_HOME` explícito solo sobrescribe el almacenamiento de perfiles.
`profile run <slot> -- <command> [args...]` selecciona el perfil únicamente para ese
comando y sus hijos. El separador mantiene opciones del hijo como `--help`
y `--json` asociadas al comando hijo.

---

## Gestión de agentes {#agent-management}

### agent spawn {#agent-spawn}

Inicia un proceso de subagente.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Argumentos:**

| Argumento | Obligatorio | Descripción |
|:---------|:---------|:-----------|
| `agent-id` | Sí | Tipo de agente. Uno de: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Sí | Descripción de la tarea. Puede ser texto inline o una ruta a un archivo. |
| `session-id` | Sí | Identificador de sesión, por ejemplo `20260324-143000` o el `sid` de la ejecución de un flujo |

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--vendor <vendor>` | Sobrescritura del proveedor CLI: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Directorio de trabajo del agente. Si se omite o es `.`, la primera carpeta habitual del rol que exista, como `apps/web`; si no hay ninguna, el directorio actual. |
| `--resumed-from <run-id>` | Vincula un reintento con el ID de la ejecución anterior. |
| `--task-id <id>` | ID de la tarea del plan de sesión. Por defecto, el ID del agente. |
| `--isolation <mode>` | Modo de aislamiento por spawn. Actualmente admite `worktree`: crea un worktree git nuevo en `${tmpdir}/oma-worktrees/{sessionId}/{agentId}`, en la rama `oma/{sessionId}/{agentId}`, y ejecuta allí el agente. El worktree se conserva después de terminar, con los cambios del agente sin confirmar; se imprimen los comandos para revisarlos, confirmarlos, fusionarlos o descartarlos (sin merge automático). |
| `--read-only` | Para un revisor: el agente no cambia ningún archivo y su último mensaje se guarda como informe en `.agents/results/`. `claude`, `codex`, `grok` y `qwen` arrancan con las opciones de [`agent review`](#agent-review); esa sección indica qué puede hacer un agente así y qué versión necesita. `pi` arranca sin sus herramientas de edición y de shell. Cualquier otro proveedor necesita un `read_only_flag` en su configuración y se rechaza sin él. |
| `--fallback-vendors <vendors>` | Activa una cadena ordenada y separada por comas de hasta tres proveedores CLI configurados. La continuación requiere un fallo reconocido de cuota, límite de tasa o carácter transitorio, y un checkpoint nuevo de transferencia segura. |
| `--no-recheck` | Omite ejecutar comprobaciones faltantes o desactualizadas al finalizar la ejecución. Sin esta opción, el proceso padre las ejecuta con tus permisos fuera del entorno aislado del agente. |

**Orden de resolución del proveedor:** flag `--vendor` > sobrescritura `agents:` en `oma-config.yaml` > valores predeterminados de agentes del `model_preset` activo.

**Resolución del prompt:** Si el argumento del prompt es la ruta de un archivo existente, se usa el contenido del archivo como prompt. En caso contrario, el argumento se usa como texto inline. La política de ejecución, el contrato de resultados y lo que solo necesita ese proveedor se añaden automáticamente.

**Códigos de salida:**

| Código | Significado |
|:-----|:--------|
| `0` | El registro de ejecución terminó como `completed`. |
| `3` | El proceso del proveedor terminó con 0, pero la ejecución no terminó como una ejecución `completed` verificada (por ejemplo, `partial`, `blocked` o `failed`), y se registra un evento `blocker.raised` con el código `spawn.incomplete-result`. También se devuelve cuando no puede iniciarse un sucesor de `--fallback-vendors`. No consideres completado el spawn. Se imprimen los motivos y la ruta del archivo de resultado. |
| `130` | Interrumpido (Ctrl+C o SIGTERM). |
| otro | El proceso del proveedor falló; se propaga su código de salida. |

Consulta [Resultados y reanudación de agentes](../guide/agent-results-and-resume.md) para conocer el registro de ejecución y la declaración de resultados que deciden `completed`.

**Ejemplos:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Failover de proveedores:** los candidatos de fallback deben tener una entrada de proveedor en la
configuración del CLI instalado. Cada intento usa la configuración de modelo de su proveedor de destino
y pasa por las comprobaciones de cuota de sesión existentes. El proxy multi-proveedor `pi`
queda excluido de esta primera función de fallback de proveedores.
No se crean credenciales de proveedor ni rutas de API de pago adicionales.

Cuando se habilita el failover, la tarea recibe instrucciones para preparar un
registro de transferencia segura específico de la ejecución en `.agents/results/`. El sucesor lee
ese registro y comprueba el workspace antes de continuar el trabajo pendiente.
El agotamiento de cuota sin un checkpoint utilizable termina con un
registro needs-review. La cancelación, los fallos normales de tareas y las ejecuciones completadas no inician
otro intento. `--read-only` no exime del requisito de checkpoint.

Los eventos de sesión registran el motivo de la transición y los proveedores de origen y destino; cada
intento tiene su propia identidad de ejecución y el sucesor enlaza con su predecesor.
Esto se aplica a los subprocesos iniciados por `oma agent spawn`; no
cambia automáticamente una conversación interactiva existente en una aplicación de proveedor.
Si omites `--fallback-vendors`, se conserva la ejecución habitual con un solo proveedor.

### agent status {#agent-status}

Comprueba el estado de uno o más subagentes.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Argumentos:**

| Argumento | Obligatorio | Descripción |
|:---------|:---------|:-----------|
| `session-id` | Sí | El ID de la sesión que se comprobará |
| `agent-ids` | No | Lista de IDs de agentes separados por espacios. Si se omite, no hay salida. |

**Opciones:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `--project-root <path>` | Proyecto cuyos registros de ejecución, memorias y archivos PID se comprueban | Directorio actual |

**Valores de estado:**
- `running`, `completed`, `partial`, `blocked`, `failed`: el estado del registro de ejecución más reciente de ese agente en la sesión. `running` también aparece mientras OMA ejecuta las comprobaciones faltantes o desactualizadas de una declaración al final de `finish` y `spawn`. Un registro `running` cuyo proceso runner ya no existe se informa como `failed`. El nombre corto y el largo de un rol (`backend`, `backend-engineer`) encuentran las mismas ejecuciones.
- `stale`: la ejecución está registrada como `completed`, pero su evidencia ya no se valida.
- `legacy-<status>`, `unverified`, `legacy-completed`: se leen de un archivo `result-<agent>.md` antiguo o de un archivo de estado temporal cuando no existe un registro de ejecución.
- `running` / `crashed` a partir de un archivo PID: el proceso está activo o ya no existe.
- `not-found`: no se encontró ningún registro de ejecución, archivo de resultado, archivo de estado ni archivo PID.

**Formato de salida:** Una línea por agente: `{agent-id}:{status}`

**Ejemplos:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review {#agent-review}

Ejecuta una revisión de código mediante un CLI externo de IA (codex, claude, qwen o grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--vendor <vendor>` | Proveedor CLI que se usará: `codex`, `claude`, `qwen` o `grok`. Usa `codex` cuando el proveedor resuelto en la configuración no es compatible. |
| `-p, --prompt <prompt>` | Prompt de revisión personalizado. Si se omite, se usa un prompt de revisión de código predeterminado. |
| `-w, --workspace <path>` | Ruta que se revisará. De forma predeterminada es el directorio de trabajo actual. |
| `--no-uncommitted` | Revisa solo los cambios confirmados: los commits que la rama predeterminada no tiene o, si no hay ninguno, el último commit. |

**Qué hace:**
- Se ejecuta en una sesión nueva o en la que se indique con `--session-id`.
- Para `codex`: usa el subcomando nativo `codex review`.
- Para `claude`, `qwen` y `grok`: construye una solicitud de revisión basada en un prompt e invoca el CLI con el prompt de revisión.
- De forma predeterminada, revisa los cambios sin commit del directorio de trabajo, incluidos los archivos que Git aún no conoce.
- Con `--no-uncommitted`, revisa los commits hechos desde que la rama se separó de la rama predeterminada (`origin/HEAD` o, en su defecto, `main` o `master`). Si no hay ninguno, por ejemplo en la rama predeterminada después de un push, revisa el último commit. Los cambios sin commit quedan fuera.

**Qué puede hacer un revisor:**

Una revisión no cambia ningún archivo. Cada CLI se inicia en el modo más restringido en el que todavía lee todo el repositorio y ejecuta `git diff`, `git show`, `git log` y `git status` sin preguntar. Nunca se usa el `auto_approve_flag` del proveedor. Una versión anterior a la de la tabla se rechaza con un error.

| Proveedor | Desde la versión | Qué impide la escritura |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | El sandbox de solo lectura, sea cual sea la configuración de Codex. Las apps y los plugins están desactivados. |
| `claude` | 2.1.323 | No hay herramientas de edición. Los comandos se ejecutan en el sandbox de Claude Code, donde el repositorio es de solo lectura y la red está cerrada. |
| `qwen` | 0.21.5 | El modo plan sin herramientas de edición, en el que solo se ejecutan comandos de lectura. |
| `grok` | 1.0.114 | El sandbox de solo lectura. No hay herramientas de edición. Es la versión de npm, que el Grok del instalador muestra como `public`. |

- El revisor solo puede usar las herramientas MCP de solo lectura de `oma-code`. Con `gortex` o `serena`, busca con `rg`, `grep` y `find`.
- En Linux, el sandbox de `claude` necesita `bubblewrap` y `socat`, y el de `grok` necesita `bubblewrap`. Sin `bubblewrap`, Grok no se inicia. Claude Code avisa de que su sandbox está desactivado y entonces solo ejecuta comandos de lectura y los que permite la configuración del usuario.
- En Windows, `claude` y `grok` no tienen ese sandbox: un comando que permite la configuración del usuario todavía puede cambiar archivos. OMA lo indica al iniciar la revisión.
- Quedan dos huecos. Claude Code ejecuta un comando fuera de su sandbox cuando la configuración del usuario lo nombra en `sandbox.excludedCommands` y una regla lo permite. En Linux, un comando de Grok todavía puede cambiar los permisos de un archivo.
- Grok termina una revisión en el primer comando que requiere una pregunta, por ejemplo uno que escribe en un archivo con `>`. OMA indica entonces que la revisión no está completa y termina con el código de salida 1.

**Ejemplos:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set {#goal-set}

Asocia un contrato de objetivo a un flujo de trabajo persistente activo (oma-mode, ultrawork, work). El hook Stop del modo persistente aplica el contrato de forma mecánica: la finalización deja de depender del criterio del modelo.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Pasa al menos uno de `--gate`, `--budget-minutes`, `--end` o `--description`; de lo contrario, el comando falla con `Nothing to set`. Consulta [Flujo de trabajo persistente](../getting-started/glossary.md#persistent-workflow) y [Puerta de parada](../getting-started/glossary.md#stop-gate) en el glosario.

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--gate <keyword>` | Puerta de parada determinista: `typecheck`, `test` o `lint`. Se asigna al script de package.json con el mismo nombre y se ejecuta como un array argv sin shell. Mientras esté definida, el hook Stop solo permite terminar el flujo de trabajo **cuando el script pasa**; si falla, bloquea la salida con el final del resultado para que el agente sepa qué corregir. Se rechazan los comandos libres: el valor de la puerta vive en un archivo de estado escribible por el agente, por lo que ejecutar cadenas arbitrarias desde él eludiría la capa de permisos. |
| `--budget-minutes <n>` | Presupuesto de tiempo de reloj medido desde la activación del flujo de trabajo. Al superarlo, el hook Stop desactiva el flujo de trabajo y permite una parada parcial honesta (veredicto de la máquina, registrado como `gate.failed` con `gate: "budget"` en el historial de eventos de sesión). |
| `--end <status>`, `--reason <text>` | Termina una ejecución incompleta como `partial` o `failed` e indica qué la terminó. La siguiente parada termina el flujo de trabajo sin ejecutar ninguna puerta, también dentro de Orca, y lo registra como fallido con el motivo. Una ejecución completa se demuestra con `--gate`. |
| `--description <text>` | Descripción humana del objetivo. Solo informativa. |
| `--workflow <name>` | Flujo de trabajo de destino cuando hay varios flujos de trabajo persistentes activos. |
| `--session-id <id>` | La ejecución a la que se aplica: su ID de sesión o el sufijo del ID de sesión del proveedor en el archivo de estado. Es necesario con `--end` y cuando hay varios flujos de trabajo persistentes activos. |

**Notas de comportamiento:**
- Si la puerta pasa, el flujo de trabajo se desactiva, se emite `gate.passed` y se permite la parada.
- Cada ejecución de la puerta tiene un presupuesto de 25 segundos (`OMA_GATE_TIMEOUT_MS` solo puede reducirlo). El fallo de la puerta y el timeout cuentan para el límite de refuerzo (5), de modo que una puerta permanentemente roja no puede bloquear las paradas para siempre. Usa `--gate test` solo cuando el script `test` termine holgadamente dentro de ese presupuesto.
- Mientras la sesión espera a sus subagentes o comandos en segundo plano, y siempre [dentro de Orca](../core-concepts/parallel-execution.md#inside-orca), la parada se permite y la puerta no se ejecuta. `--budget-minutes` sigue contando.
- Antes de que una puerta superada o `--end` termine el flujo de trabajo, el hook Stop pregunta una vez por las decisiones obligatorias que la ejecución no ha registrado. [`state verify`](#state) muestra la misma lista.
- Sin un contrato de objetivo, el modo persistente se comporta exactamente igual que antes (solo prompts de refuerzo): el contrato es completamente opt-in.

**Ejemplos:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle {#goal-cycle}

Indica si una revisión puede hacerse una vez más. Un cambio tiene dos rondas de revisión, y una corrección necesita la segunda. La respuesta sale de los recibos de ejecución de esa revisión: nadie tiene que contar, y preguntar no cambia nada. `/work`, `/ultrawork` y `/review` preguntan antes de mandar corregir un hallazgo.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--session-id <id>` | Sesión en la que se ejecuta la revisión; en `/ultrawork` y `/review` es `{sessionId}-reviews`. Obligatorio. |
| `--task-id <id>` | ID de tarea de la revisión. Obligatorio. |
| `--max <n>` | Rondas de revisión que puede tener el cambio. Predeterminado: `2`. |

**Notas de comportamiento:**
- Cada ejecución terminada de la revisión es una ronda. Una ejecución interrumpida no lo es, pero tras 3 intentos (o `max_attempts` del plan) tampoco queda ninguna ronda.
- Una sesión nueva que continúa el plan (`lineage_id`) no reinicia la cuenta.

**Códigos de salida:** `0` si puede empezar otra ronda; `3` si no queda ninguna; `1` si no hay respuesta, por ejemplo porque el plan no tiene esa tarea.

**Ejemplo:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees {#run-worktrees}

Da a cada tarea de un plan su propia carpeta y su propia rama, para que los agentes puedan trabajar a la vez sin tocar los archivos de los demás. Recibe una cada tarea que puede empezar ahora. Ejecuta el comando de nuevo después de cada `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--session-id <id>` | Sesión del plan `.agents/results/plan-{sessionId}.json`. Obligatorio. |
| `--task-id <ids...>` | Solo estas tareas, también cuando su trabajo ya está fusionado y necesita una corrección. |

**Notas de comportamiento:**
- La carpeta está junto al repositorio, `{repository}-{sessionId}-{taskId}`, en la rama `oma/{sessionId}/{taskId}`, y parte del último commit de tu rama. No contiene los cambios sin confirmar; el comando los nombra.
- Contiene el plan y lo que Git ignora en `docs/plans/` y `.agents/results/api-contracts/`, pero no paquetes instalados ni un archivo `.env`.
- Los roles `qa`, `design`, `judge` y `explore` no cambian archivos y no reciben carpeta. Una tarea fallida conserva su carpeta para el siguiente intento.

### run merge {#run-merge}

Confirma lo que las tareas terminadas dejaron en sus carpetas, las fusiona en tu rama actual en el orden de sus dependencias y ejecuta las comprobaciones del plan sobre el resultado.

```text
oma run merge --session-id <id> [--yes]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--session-id <id>` | Sesión del plan. Obligatorio. |
| `-y, --yes` | Escribe los commits sin preguntar. Un agente solo puede usar esta opción cuando has dado tu consentimiento. Sin ella, el comando muestra lo que haría y pregunta; donde no hay terminal, no cambia nada y termina con `1`. |

**Notas de comportamiento:**
- También fusiona los worktrees que crearon `oma agent spawn --isolation worktree`, Claude Code u Orca: la ejecución de una tarea indica dónde trabajó.
- El título de la tarea se convierte en el mensaje del commit. Los commits llevan tu identidad de Git, pasan por los hooks de Git del proyecto y por `scm.merge_invariants`, y solo reciben una línea de coautor cuando `scm.co_author` la pide. No se hace push de nada.
- Se detiene antes del primer commit y nombra los archivos cuando tienes cambios propios sin confirmar, cuando un archivo nuevo existe en ambos lados o cuando una tarea dejó un posible secreto o un archivo fuera de su `scope`.
- Un conflicto queda abierto en tu carpeta. Resuélvelo, confírmalo y ejecuta el comando otra vez: continúa con las tareas que quedan. O deshaz la fusión con `git merge --abort`.
- Los informes, planes y contratos que escribieron los agentes se copian al proyecto. Tras la fusión se elimina la carpeta creada por `oma run worktrees`, salvo que un archivo ignorado exista solo allí.

**Códigos de salida:** `0` si todo el trabajo terminado está fusionado y pasan todas las comprobaciones; `1` si queda algo abierto, como una tarea sin terminar, un conflicto o una comprobación fallida.

**Ejemplo:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Agentes programados {#scheduled-agents}

### Ciclo de vida de una programación {#schedule-lifecycle}

Un trabajo programado pasa por los comandos de abajo. Cada ejecución la dispara el planificador del sistema operativo, no un proceso `oma` en ejecución.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Etapa | Desencadenada por | Qué ocurre | Dónde se registra |
|:------|:-------------|:-------------|:------------|
| Previsualización | `schedule create ... --dry-run` | Resuelve la expresión cron e imprime cualquier nota de redondeo de `--every` | solo stdout |
| Registro | `schedule create` | Escribe el archivo de `--env` cuando se solicita, registra el trabajo del sistema operativo y después escribe la entrada del manifiesto | planificador del sistema operativo; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Disparo | planificador del sistema operativo | Ejecuta `oma schedule run <id>`; un trabajo recurrente que superó su antigüedad de `--expires-after` se elimina en lugar de ejecutarse | — |
| Ejecución | `schedule run` | Ejecuta `oma agent spawn` para el trabajo con un timeout de 1 hora | `~/.oma/schedule/runs/<id>/` |
| Registro del resultado | `schedule run` | Actualiza `lastFiredAt`; elimina un trabajo `--once` solo después de una ejecución que termina con 0 | manifiesto |
| Inspección y reparación | `schedule list`, `schedule sync` | Compara el manifiesto con el planificador del sistema operativo y repara el drift | — |
| Eliminación | `schedule delete <id>` | Elimina el trabajo del manifiesto y del planificador del sistema operativo | — |

`~/.oma` es el `OMA_HOME` predeterminado. Para síntomas como un trabajo que nunca se dispara, consulta [Solución de problemas](../guide/troubleshooting.md).

### schedule create {#schedule-create}

Registra un trabajo de agente programado. Se requiere exactamente uno de `--cron` o `--every`.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Argumentos:**

| Argumento | Obligatorio | Descripción |
|:---------|:---------|:-----------|
| `agent-id` | Sí | ID del agente que se pasa a `oma agent spawn` cuando se dispara el trabajo, por ejemplo `backend`, `frontend`, `qa` o un alias de archivo de agente como `qa-reviewer`. No se valida hasta que se dispara el trabajo. |
| `prompt` | Sí | Descripción de la tarea que se pasa al agente cuando se ejecuta |

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--cron "<expr>"` | Expresión cron de 5 campos (por ejemplo, `"0 9 * * *"`). Es mutuamente excluyente con `--every`. |
| `--every "<phrase>"` | Intervalo en lenguaje natural: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Un valor que no es un paso cron exacto (por ejemplo, `7m`) se redondea, y el trabajo **no** se registra salvo que añadas `--accept-rounded`. Es mutuamente excluyente con `--cron`. |
| `--vendor <vendor>` | Sobrescritura del proveedor CLI que se pasa a `oma agent spawn`: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Se autodetecta de forma predeterminada. |
| `-w, --workspace <path>` | Directorio de trabajo del agente. De forma predeterminada es el directorio actual en el momento del registro. |
| `--once` | Modo de una sola ejecución: se ejecuta una vez y luego se elimina tras una ejecución correcta. |
| `--expires-after <duration>` | Elimina un trabajo recurrente en su primer disparo después de esta antigüedad. Indica días completos con la unidad `d`, por ejemplo `30d`; `0` significa nunca. Se rechazan un número sin unidad como `30` y valores como `12h` o `2w`. |
| `--env <KEY1,KEY2>` | Captura variables de entorno con nombre en `~/.oma/schedule/env/<id>` (0600) para inyectarlas al ejecutarse. Solo se capturan las claves indicadas; nunca se vuelca todo el entorno. |
| `--dry-run` | Imprime el cron resuelto y cualquier nota de redondeo sin crear un trabajo del sistema operativo, una entrada de manifiesto ni un archivo de entorno. |
| `--accept-rounded` | Registra un intervalo que `--every` redondeó, después de revisar la previsualización. |

**Qué hace:**
1. Analiza y valida la expresión cron (o convierte la frase de `--every` a cron). Con `--dry-run`, se detiene aquí.
2. Con `--env`, escribe las variables indicadas en `~/.oma/schedule/env/<id>`.
3. Registra el trabajo en el planificador del sistema operativo: launchd en macOS; en Linux, un temporizador `--user` de systemd o, si systemd no está disponible, el crontab del usuario; Task Scheduler (`schtasks`) en Windows; crontab en otros sistemas POSIX. El trabajo del sistema llama a `oma schedule run <id>` en el intervalo configurado.
4. Escribe el trabajo en `~/.oma/schedule/schedules.json` (manifiesto global, permisos 0600).

**Ejemplos:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

La previsualización de `--every 7m` imprime:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Consulta la [guía de agentes programados](../guide/scheduled-agents.md) para ver el recorrido completo.

### schedule list {#schedule-list}

Enumera todos los trabajos programados de todos los proyectos, agrupados por proyecto y con el estado de drift del sistema operativo.

```text
oma schedule list [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Estados de drift:**

| Estado | Significado | Reparación |
|:------|:--------|:-------|
| `synced` | La entrada del manifiesto y el trabajo del sistema operativo coinciden | — |
| `stale` | El registro del sistema operativo invoca un comando que el CLI actual ya no acepta | `oma schedule sync` (`oma update` también lo hace) |
| `missing-in-os` | Una entrada del manifiesto no tiene trabajo en el sistema operativo | `oma schedule sync` |
| `orphan-in-os` | El sistema operativo tiene un trabajo que no está en el manifiesto | `oma schedule sync --prune` |

**Ejemplos:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete {#schedule-delete}

Elimina un trabajo programado tanto del manifiesto como del planificador del sistema operativo.

```text
oma schedule delete <id>
```

**Argumentos:**

| Argumento | Obligatorio | Descripción |
|:---------|:---------|:-----------|
| `id` | Sí | ID del trabajo obtenido de `schedule list` (formato: `sch_` seguido de 12 caracteres de `a-z` y `2-7`) |

**Ejemplo:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run {#schedule-run}

Ejecuta un trabajo programado por ID. Este es el punto de entrada que llama el planificador del sistema operativo cuando llega la hora de ejecución. Normalmente no se invoca a mano, pero se puede usar para depurar un trabajo.

```text
oma schedule run <id>
```

**Qué hace:**
1. Busca `<id>` en el manifiesto (termina con un valor distinto de cero si no lo encuentra).
2. Elimina un trabajo recurrente cuya antigüedad de `--expires-after` ya ha pasado, en lugar de ejecutarlo.
3. Carga las variables de entorno capturadas desde `~/.oma/schedule/env/<id>` y las inyecta.
4. Llama a `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` con un timeout de 1 hora. `--vendor` solo se pasa cuando el trabajo tiene uno.
5. Escribe el resultado en `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Actualiza `lastFiredAt` en el manifiesto. Un trabajo `--once` solo se elimina después de una ejecución que termina con 0; un trabajo de una sola ejecución que falla se vuelve a disparar en su siguiente hora coincidente.
7. Falla de forma explícita cuando caduca la autenticación: termina con un valor distinto de cero e imprime `re-auth required: <vendor>` en stderr. Los demás fallos también terminan con un valor distinto de cero. Nunca termina correctamente en silencio.

**Ejemplo:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync {#schedule-sync}

Vuelve a sincronizar el manifiesto con el planificador del sistema operativo. Repara el drift después de migraciones del sistema o reinicios del planificador.

```text
oma schedule sync [--prune]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--prune` | También elimina los trabajos del sistema operativo que no están en el manifiesto (orphan-in-os). Sin `--prune`, los huérfanos se informan, pero no se eliminan. |

**Ejemplos:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Gestión de memoria {#memory-management}

### memory init {#memory-init}

Inicializa el esquema del almacén de memoria de coordinación.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |
| `--force` | Sobrescribe los archivos de esquema vacíos o existentes |

**Qué hace:** Crea la estructura de directorios `.agents/state/memories/` con los archivos de esquema iniciales que los agentes y workflows usan para leer y escribir el estado de coordinación.

**Ejemplos:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Integración y utilidades {#integration-utilities}

### auth status {#auth-status}

Comprueba el estado de autenticación de todos los CLI compatibles.

```text
oma auth status [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Comprobaciones:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi y OpenCode CLI. `--json` imprime un booleano por clave, por ejemplo `{ "github": true, "claude": true, "codex": false, ... }`.

**Ejemplos:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Enumera, a partir de los manifiestos, las partes backend, frontend y mobile de un proyecto. Solo lee: los archivos que Git sigue o no ignora, sin las carpetas de dependencias ni de compilación. `/stack-set` empieza con él.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Sin `dir` lee la raíz del proyecto. Cada parte tiene su `path`, `language`, `framework`, `skill` (cuyo `stack/` la describe), `from` (los archivos que dieron la respuesta) y `details` (versiones y bibliotecas). Una carpeta sin una respuesta clara aparece en `unsure` con el motivo, por ejemplo cuando `package.json` y `pyproject.toml` están juntos.

**Ejemplo:**
```bash
oma stack detect --json
```

### verify {#verify}

Verifica la salida del subagente frente a los criterios esperados.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Argumentos de `verify agent`:**

| Argumento | Obligatorio | Descripción |
|:---------|:---------|:-----------|
| `agent-type` | Sí | Un rol: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, o el nombre completo del agente (`db-engineer`) |

**Opciones:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Ruta del workspace que se verificará | Directorio actual |
| `--session-id <id>` | Selecciona el plan de sesión y los informes | |
| `--task-id <id>` | Selecciona el alcance y el informe de una tarea; requiere un ID de sesión o de ejecución | |
| `--run-id <id>` | Selecciona el informe exacto de la ejecución; infiere la sesión y la tarea a partir de su registro de verificación local | |
| `--json` | Salida como JSON | |
| `--output <format>` | Formato de salida (`text` o `json`) | |

**Qué hace:** Ejecuta las comprobaciones configuradas para el tipo de agente indicado, incluidas pruebas, inspecciones estáticas y cumplimiento del alcance. Las comprobaciones de código del workspace siguen inspeccionando el workspace cuando se selecciona una tarea o una ejecución.

Cuando coinciden varios planes de sesión o registros de verificación de ejecución, la verificación falla y pide una identidad explícita en lugar de seleccionar un archivo por nombre. Una ejecución nueva sin informe no puede reutilizar el informe de una ejecución anterior. `--run-id` comprueba el agente y el workspace del registro de verificación antes de usar su sesión/tarea. Sin un registro de verificación local, proporciona los tres IDs. Los informes TDD legacy sin alcance solo se aceptan con el plan legacy `.agents/plan.json`.

`verify judge` es la compuerta del juez de `/oma-mode`. Solo lee artefactos y termina con `0` cuando `.agents/results/result-judge-{sessionId}-iter{N}.md` está vinculado, mediante hash de contenido, a un recibo de ejecución `judge` (o `qa-reviewer`) finalizado en la sesión `{sessionId}-judge` cuya huella del workspace sigue coincidiendo, o cuando el archivo de sesión registra `judge-inline-fallback at iteration {N}`. Comprueba la última iteración salvo que `--iteration` indique una, y en caso contrario termina con `1` con el motivo y una corrección —también para cualquier iteración posterior a la quinta, el límite de `/oma-mode`—, añadiendo un evento `gate.failed` a la sesión activa salvo que se indique `--no-emit`. Cada línea `warning:` no bloquea: una informa de un juez inline y otra de un juez que comparte proveedor y modelo con el implementador.

`verify reviews` es la puerta de revisiones de `/ultrawork`. Lee `.agents/results/reviews-{sessionId}.json`, el registro de las revisiones que corresponden, y los recibos de ejecución. Termina con `0` solo cuando cada revisión que corresponde (`plan`, `verify`, `refine`, `flow`, `release`) tiene una ejecución `qa-reviewer` terminada con ese id de tarea en la sesión `{sessionId}-reviews`. `verify` siempre corresponde, cada revisión necesita su entrada y un motivo, y cuenta la ejecución más reciente de cada revisión. Un recibo no nombra al agente, así que no se detecta a un agente que inicia y termina varias ejecuciones él mismo. Si falla, añade un evento `gate.failed` a la sesión activa salvo que se use `--no-emit`.

La ruta registrada es `verify agent`; la forma antigua de nivel superior `oma verify <agent-type>` se rechaza con `Unexpected argument`.

**Comprobaciones comunes (todos los tipos de agente):**
- **Comprobación de alcance**: Lee los alcances de tarea de `.agents/results/plan-{sessionId}.json` en la raíz del proyecto, también cuando `--workspace` es una subcarpeta o un worktree propio. Falla ante un archivo que muestra `git diff`, o uno nuevo sin seguimiento, fuera del alcance del agente. No cuentan los archivos de otra tarea del plan, los archivos nuevos anteriores al plan ni los propios de OMA.
- **Evidencia TDD**: Requiere que el informe seleccionado de cada tarea aplicable contenga su ID de tarea exacto y sus propias entradas `red:` y `green:` no vacías. Los informes de otra sesión o de un reintento no pueden sustituir al informe seleccionado.
- **Secretos hardcodeados**: Busca en archivos `.py`, `.ts`, `.tsx`, `.js`, `.dart` patrones como `password = "..."`, `api_key = "..."` (excluye archivos de prueba o ejemplo). Solo se leen los archivos que Git sigue o no ignora.
- **Test Smells**: Analiza los archivos de test que el árbol de trabajo cambia respecto a `HEAD` (más los no rastreados) y falla ante tests que pasan haga lo que haga el código. No se ejecuta nada. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) se analiza con `oxc-parser`: sin aserción (`JS001`), test enfocado (`JS002`), test omitido (`JS003`), título duplicado (`JS004`), hook duplicado (`JS005`), promesa flotante (`JS006`), aserción tautológica (`JS007`). Python (`test_*.py`, `*_test.py`) se analiza con el `ast` de la biblioteca estándar mediante `uv run --no-project python`, con respaldo en `python3`: sin aserción (`TS001`), aserciones solo bajo `if`/`for`/`while`/`except` (`TS002`), excepción silenciada (`TS003`), omisión incondicional o `xfail` no estricto (`TS004`), tautología (`TS005`). Un test que solo comprueba que no hay un fallo crítico lo indica en su título o en un comentario (`smoke`, `does not throw`); cualquier otro caso deliberado lleva `test-smell: ignore[CODE] <reason>` en un comentario en la línea informada o en la anterior. Se omite si no cambió ningún archivo de test; avisa si no se pudo analizar un archivo de test modificado. `--json` enumera cada hallazgo en `details`.
- **Comentarios TODO/FIXME**: Cuenta los comentarios `TODO`, `FIXME`, `HACK`, `XXX` (muestra una advertencia si encuentra alguno).

**Comprobaciones específicas del agente:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Tipo de agente | Comprobaciones adicionales |
|:-----------|:-----------------|
| `backend` | Validación de sintaxis, búsqueda de posibles inyecciones SQL (en Python con la regla `S608` de ruff mediante `uvx`; en los demás casos, con patrones de texto) y pruebas, todo a partir de los comandos `verify` de `.agents/skills/oma-backend/stack/stack.yaml` (generado por `/stack-set`). Se omiten si ese archivo no existe |
| `frontend` | Validación de sintaxis y pruebas a partir de los comandos `verify` de `.agents/skills/oma-frontend/stack/stack.yaml` (o de `.agents/skills/angular-developer/stack/stack.yaml` si esa habilidad está instalada); sin ese archivo, compilación de TypeScript (`tsc --noEmit`) y pruebas de frontend (`vitest`). Siempre: detección de estilos inline (`style={{`, solo advierte), uso del tipo `any` (falla si supera 3) |
| `mobile` | Validación de sintaxis y pruebas a partir de los comandos `verify` de `.agents/skills/oma-mobile/stack/stack.yaml`; sin ese archivo, análisis de Flutter/Dart (`flutter analyze` o `dart analyze`) y pruebas de Flutter (`flutter test`) |
| `engineer` | Los chequeos de `backend`, `frontend` y `mobile` de cada dominio que toca el cambio: los dominios cuyas skills nombra la tarea del plan (`oma-backend`, `oma-frontend`, `oma-mobile`) o, sin plan o sin ese nombre, las partes de `oma stack detect` que contienen archivos cambiados. Cada chequeo indica su dominio, y un dominio sin archivos cambiados se omite |
| `qa` | Falla si la sesión no tiene informe de QA (`.agents/results/result-qa-*.md`) o si este no indica un veredicto (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Ejecuta pruebas Python o de frontend según el tipo de proyecto detectado |
| `pm` | Valida que exista `.agents/results/plan-{sessionId}.json` y que sea JSON válido |
| `refactor` | Advierte cuando se modificó o eliminó un archivo de pruebas que ya existía |
| `db` | Falla cuando una migración nueva de Alembic, Prisma Migrate, SQLx o sea-orm-migration no tiene vuelta atrás ni un comentario `irreversible: <reason>` |
| `docs` | Falla si hay referencias rotas en los documentos que cambió esta tarea, tal como las encuentra `oma docs verify` |
| `tf-infra` | `terraform fmt -check` sobre los archivos cambiados y `terraform validate` sobre sus módulos; se omite si falta terraform o `terraform init` |
| `architecture` | Advierte sobre archivos cambiados fuera de `docs/decisions/` y `.agents/results/` |
| otros roles | Solo los chequeos comunes |
<!-- oma-docs:ignore-end -->

`stack.yaml` se lee del workspace o, si no está, de la raíz del proyecto. Sus comandos se ejecutan en la carpeta que contiene ese `.agents/`, o en `verify.cwd` dentro de ella, por ejemplo una parte de un monorepo.

Los chequeos de `engineer`, `refactor`, `db`, `docs`, `tf-infra` y `architecture` miran lo que ese rol cambió desde que se escribió el plan, commits incluidos; sin plan, lo que no está en un commit. Los archivos del alcance de otra tarea se dejan a esa tarea.

**Formato de salida:**
Cada comprobación informa `PASS`, `FAIL`, `WARN` o `SKIP` con un mensaje detallado. El resultado general es `ok: true` solo si no falla ninguna comprobación.

**Ejemplos:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Envía un evento hook de proveedor a través del único punto de entrada de hooks de oma. Es la ABI canónica que invoca el wrapper `oma-hook.sh` generado para cada proveedor. También se puede usar directamente para depurar o probar cadenas de handlers de forma aislada.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Opciones:**

| Flag | Obligatorio | Descripción |
|:-----|:---------|:-----------|
| `--vendor <v>` | Sí | Identidad del proveedor. Uno de: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` o `qwen`. |
| `--event <e>` | Sí | Nombre del evento hook nativo registrado en la configuración del proveedor (por ejemplo, `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | No | Nombre de herramienta o matcher opcional reenviado desde el registro del hook (por ejemplo, `Bash`) |
| `--raw` | No | Imprime el resultado de los handlers como JSON. Lo usan los puentes en proceso; además acepta `pi`, `opencode` y `kilo` como `--vendor` |

**Contrato de stdin / stdout:**
- **stdin**: payload JSON nativo del proveedor (el mismo objeto que el proveedor pasa a los procesos hook).
- **stdout**: JSON del dialecto del proveedor (o texto plano para los prompts de kiro) cuando se activa un handler; vacío cuando ningún handler produce salida.
- **exit code**: siempre `0` (fail-open: los errores se escriben en stderr y el agente nunca queda bloqueado).

**Flujo de datos en runtime:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Depuración aislada de cadenas de handlers:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Un stdout vacío significa que la cadena no produjo ninguna operación para ese evento. Un nombre de evento que la tabla de rutas del proveedor no registra (por ejemplo, `BeforeTool` para `antigravity`) ejecuta una cadena vacía y no imprime nada. Un objeto JSON en stdout es el dialecto del proveedor que recibiría la sesión del agente.

**Notas de alcance:**
- Las entradas `statusLine`/hud no pasan por `oma hook run` (la visualización del hot path permanece en una ruta directa de `bun`).
- Si una instalación de proyecto y otra global registran el mismo evento, la global no hace nada en `oma hook run`; lo atienden los hooks del proyecto.

Consulta `apps/cli/commands/hook/command.ts` para la implementación del router y `apps/cli/commands/hook/probe/` para la matriz de compatibilidad por proveedor.

**Ejemplos:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` ejecuta un handler de hook instalado mediante el adaptador de memoria del CLI.

---

### hook probe {#hook-probe}

Sondea la compatibilidad de hooks por proveedor e imprime una matriz de cobertura.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Opciones:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `--vendor <list>` | Proveedores que se sondearán, separados por comas | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Formato de salida: `text`, `md` o `json` | `text` |
| `--hooks-dir <dir>` | Sobrescribe el directorio `.agents/hooks/core` | Autodetectado |

**Qué verifica:** Para cada proveedor, comprueba si están presentes los scripts de hook principales (`keyword-detector`, `persistent-mode`, etc.) y si el JSON de variante asigna correctamente los eventos a las cadenas de handlers. El código de salida es `1` si algún proveedor informa del estado `failed`.

**Ejemplos:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault {#vault}

Gestiona claves de API y otros secretos en el llavero del sistema operativo (macOS Keychain, Linux Secret Service o Windows Credential Manager), respaldado por `@napi-rs/keyring`. Los valores nunca aparecen en el historial del shell ni en archivos de entorno; solo se registran los nombres de las claves en `~/.oma/state/vault-index.json`, de modo que `oma vault list` puede enumerarlas sin exponer sus valores.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Subcomandos:**

| Subcomando | Descripción |
|:------------|:-----------|
| `store <name>` | Solicita un valor secreto (entrada oculta) y lo escribe bajo `name` en el llavero del sistema operativo. `--value <value>` acepta el valor inline para uso no interactivo (visible en el historial del shell; se recomienda el prompt). |
| `get <name>` | Imprime el valor guardado en stdout sin decoración para poder usarlo en el shell: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Termina con el código `2` cuando la clave no existe. |
| `list` | Enumera los nombres de las claves guardadas con sus marcas de tiempo `createdAt`. Los valores nunca se muestran. |
| `delete <name>` | Elimina el secreto del llavero y del índice. La forma antigua `vault rm` se rechaza. |

**Reglas para nombres de claves:** de 1 a 64 caracteres de `[A-Za-z0-9._-]`. Ejemplos: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Dependencia nativa:** El módulo nativo `@napi-rs/keyring` se carga de forma diferida; si no se puede cargar (por ejemplo, en Linux sin interfaz y sin `libsecret` o `gnome-keyring`), el comando muestra un error explícito con una indicación de instalación en lugar de usar un fallback silencioso.

**Ejemplos:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup {#cleanup}

Limpia procesos de subagentes huérfanos y archivos temporales.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--dry-run` | Muestra lo que se limpiaría sin hacer cambios |
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Qué limpia:**
- Archivos `subagent-*.pid` huérfanos en el directorio temporal del sistema operativo (`os.tmpdir()`: normalmente `/tmp` en Linux, `$TMPDIR` en macOS y `%TEMP%` en Windows).
- Archivos `subagent-*.log` huérfanos en el mismo directorio.

**Ejemplos:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code {#code}

Prepara `oma-code`, el programa que responde a las preguntas de tus agentes sobre el código, y comprueba con él un paquete Dart.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Subcomandos:**

| Comando | Descripción |
|:--------|:-----------|
| `code install` | Descarga el `oma-code` de esta versión de OMA en `$OMA_HOME/tools/oma-code/` (predeterminado `~/.oma/tools/oma-code/`), verificado con su SHA-256. `oma install` y `oma update` hacen lo mismo. |
| `code check` | Analiza un paquete Dart con el SDK de Dart del proyecto, por ejemplo en un hook de Git. `--project` es `apps/mobile` de forma predeterminada; `--timeout` (predeterminado `60s`) se aplica a cada pregunta; `--staged` rechaza las entradas que difieren del índice de Git. |

Qué puede responder `oma-code` y para qué lenguajes: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Ordena los archivos de código que cambian a menudo y son complejos: los primeros candidatos para una refactorización.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Argumentos:**

| Argumento | Descripción | Predeterminado |
|:---------|:-----------|:--------|
| `path` | Carpeta cuyos archivos se clasifican | Directorio actual |

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--limit <n>` | Número de archivos que se muestran (predeterminado: `30`) |
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Qué muestra:** para cada archivo, `changes` (commits del último año), `complexity` (la complejidad ciclomática de todas sus funciones en conjunto) y `score` (el producto de ambos), de mayor a menor. Mide los 300 archivos de código que más han cambiado.

Requiere [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` o `pip install lizard`.

**Ejemplo:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize {#visualize}

Visualiza la estructura del proyecto como un grafo de dependencias.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--focus <node-or-path>` | Selecciona solo las referencias que requiere el nodo o la ruta (de forma transitiva) |
| `--affected <paths...>` | Encuentra las definiciones, los flujos de trabajo y las comprobaciones afectados por cambios en estas rutas |
| `--json` | Salida como JSON |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Qué hace:** Analiza la estructura del proyecto y genera un grafo de dependencias que muestra las relaciones entre habilidades, agentes, flujos de trabajo y recursos compartidos.

**Ejemplos:**
```bash
oma visualize
oma visualize --json
```

### search {#search}

Primitivas mecánicas de búsqueda para fetch, metadatos, RSS, medios, código y puntuación de confianza. La mayoría de los subcomandos escriben JSON en stdout (con formato legible mediante `--pretty`); `rss google` imprime una URL.

```text
oma search <subcommand> ...
```

**Subcomandos:**

| Subcomando | Propósito |
|:-----------|:--------|
| `fetch <url>` | Obtiene una URL mediante un pipeline de estrategias con escalado automático (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Obtiene contenido mediante el handler de API de plataforma correspondiente (la primera estrategia que prueba `fetch`) |
| `api search <query>` | Distribuye la búsqueda de palabras clave entre las plataformas que la admiten (`--platforms <list>`) |
| `meta <url>` | Extrae metadatos OGP / JSON-LD / Schema.org |
| `rss fetch <url>` | Descubre y analiza un feed RSS / Atom |
| `rss google <query>` | Construye una URL RSS de Google News para una consulta (`--locale`, predeterminado `en-US`) |
| `web <query>` | Busca con el proveedor web seleccionado (`--provider`, `--limit`, `--timeout`) |
| `providers` | Enumera los proveedores registrados sin hacer ninguna solicitud de red |
| `media <url>` | Extrae metadatos de medios mediante `yt-dlp` (1858 sitios) |
| `archive <url>` | Obtiene contenido mediante el fallback AMP / archive.today / Wayback |
| `trust <domain>` | Resuelve el nivel o la puntuación de confianza de un dominio |
| `code <query>` | Busca código mediante `gh` (GitHub) o `glab` (GitLab) |
| `doctor` | Comprueba dependencias (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Opciones comunes de los subcomandos de URL/consulta:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Timeout por estrategia, por ejemplo `15s` (no lo aceptan `trust` ni `code`) | `15s` (`30s` para `media`) |
| `--locale <value>` | Cabecera `Accept-Language` | `en-US,en;q=0.9` |
| `--pretty` | Imprime el JSON con formato legible | `false` |

**Opciones adicionales de `fetch`:**

| Flag | Descripción |
|:-----|:-----------|
| `--only <strategies>` | Estrategias que se ejecutarán, separadas por comas (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Estrategias que se omitirán, separadas por comas |
| `--include-archive` | Añade la estrategia archive como último fallback |

**Opciones adicionales de `media`:**

| Flag | Descripción |
|:-----|:-----------|
| `--subs` | Escribe subtítulos |
| `--sub-lang <list>` | Idiomas de los subtítulos, separados por comas (predeterminado: `en`) |
| `--format <spec>` | Especificación de formato de yt-dlp |

**Opciones adicionales de `code`:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Host | `github` |
| `--language <lang>` | Filtro de lenguaje | |
| `--repo <owner/repo>` | Limita la búsqueda a un repositorio | |
| `--limit <n>` | Máximo de resultados | `20` |

**Códigos de salida:** `0` correcto, `1` error, `2` bloqueado, `3` no encontrado, `4` entrada no válida, `5` autenticación requerida, `6` timeout.

**Ejemplos:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

El registro también expone estos helpers explícitos de descubrimiento:

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` emite JSON incluso sin `--json` (excepto `rss google`, que imprime una URL). `--pretty` solo cambia la presentación; no cambia el esquema del resultado. `search web` acepta `--provider`, `--limit`, `--timeout`, `--json` y `--pretty`. Si una estrategia está bloqueada o falta una dependencia, usa la tabla de códigos de salida de arriba y vuelve a ejecutar `oma search doctor` antes de cambiar de estrategia.

### image {#image}

Generación de imágenes con IA mediante el proveedor en el que tienes la sesión iniciada, o con varios para compararlos.

```text
oma image <subcommand> ...
```

**Subcomandos:**

| Subcomando | Propósito |
|:-----------|:--------|
| `generate <prompt...>` | Genera imágenes mediante `codex` (tu plan de ChatGPT), `antigravity` (CLI `agy`, gratis al iniciar sesión en Gemini Code Assist) o `pollinations` (clave de API, se paga con su saldo de pollen) |
| `edit <picture> <change...>` | Cambia una cosa en una imagen con `codex` o `antigravity`; el original queda como está |
| `doctor` | Muestra por proveedor si está listo, qué puede hacer y cuánto cuesta una imagen |
| `vendor list` | Enumera los proveedores registrados y los modelos compatibles |

**Opciones de `image generate`:**

| Flag | Descripción | Predeterminado |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (primer proveedor disponible) \| `codex` \| `antigravity` \| `pollinations` \| `all` (comparar) | `image.default_vendor` o, en su defecto, `auto` |
| `--size <size>` | Cualquier `WxH` cuyos bordes sean divisibles por 16, estén entre 16 y 3840 y tengan una relación de aspecto de 1:3 a 3:1; también se acepta `auto`. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Número de imágenes (1..5) | `1` |
| `--output-dir <path>` | Directorio de salida | `.agents/results/images/{timestamp}-{shortid}/` (sufijo `-compare` con `--vendor all`) |
| `--allow-external-output` | Permite rutas de salida fuera de `$PWD` | `false` |
| `--model <name>` | Modelo del proveedor `pollinations`; `codex` y `antigravity` eligen el suyo por sí mismos. | `flux` |
| `--timeout <duration>` | Timeout por imagen | `180s` |
| `-r, --reference <path>` | Imagen o imágenes de referencia; repetible o separada por comas. `codex` admite hasta 5, `antigravity` hasta 3 y `pollinations` ninguna. Cada archivo debe ser PNG/JPEG/GIF/WebP de ≤5 MB (validado por magic bytes). | |
| `-y, --yes` | Omite la confirmación del coste | `false` |
| `--no-prompt-in-manifest` | Guarda el SHA256 del prompt en lugar del texto sin procesar | `false` |
| `--dry-run` | Imprime el plan y la estimación de coste; no ejecuta nada | `false` |
| `--output <format>` | Formato de salida del CLI: `text` \| `json` | `text` |

Cada ejecución escribe un `manifest.json` junto a las imágenes generadas, con el proveedor, el modelo, el prompt (o su hash), el tamaño, la calidad y el coste. No reemplaza ninguno: en una carpeta que ya tiene uno, escribe `manifest-2.json`, `manifest-3.json`, etc., y muestra la ruta.

**Opciones de `image edit`:** `--vendor auto|codex|antigravity` (`auto` usa `codex` y después `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` y `--output`, como en `generate`. El resultado se guarda como `<name>-edit.<ext>` sin reemplazar ningún archivo; `pollinations` y `--vendor all` se rechazan con el código de salida 4. El proveedor vuelve a dibujar la imagen completa y elige el tamaño y el formato; consulta [Editar una imagen](../guide/image-generation.md#editing-a-picture).

**Ejemplos:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Cambia una cosa en una imagen; cup.png se queda, out/cup-edit.png es nuevo
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video {#video}

Planifica, escribe y renderiza videos cortos, explicativos y de demostración. `generate` crea el brief, el guion, la especificación de render y el manifiesto de ejecución; antes de renderizar un MP4 real se necesita una composición y un compositor operativo.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` acepta `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` y `--capture-stop duration:<seconds>|selector:<css>`. Una demo toma una grabación que tú aportas con `--capture`; `--source file` es el valor predeterminado, y `--source web --url <url>` solo añade la URL como contexto (el CLI no abre ni graba un navegador). `--polish` pasa la captura por la composición `Demo`, donde se enmascara la información personal; sin él, el MP4 de salida es la captura sin procesar y sin enmascarar. `--visual stock` selecciona el proveedor Pexels cuando su clave está definida, y un visual de diapositiva necesita que `visual.ref` en el script apunte a un directorio de deck existente. `--output-dir` selecciona la raíz de ejecución, `--allow-external-output` permite una ruta fuera de `$PWD`, `--max-usd` establece un límite de coste, `-y, --yes` omite la confirmación del coste, `--seed` estabiliza las entradas de planificación, `--timeout` limita cada llamada a un proveedor visual o de música, `--script` inyecta un `script.json` escrito por el agente y `--no-brief-in-manifest` guarda el hash del brief en lugar de su texto. `--dry-run` se detiene después de planificar. `--output text|json` controla el envoltorio del CLI. `--force` vuelve a generar todas las imágenes; sin esta opción se conservan las imágenes de una ejecución anterior cuando lo pedido no ha cambiado.

`doctor` comprueba la toolchain almacenada en caché de HyperFrames/MPT y acepta `--install`, `--upgrade`, `--install-mpt` y `--install-strudel`. `provider list` informa de la disponibilidad del proveedor y del estado de sus claves. `compose` crea o refresca la composición de la ejecución e informa del contrato de autoría; `render` ejecuta lint, renderiza y sondea la salida. La falta de compositor, composición o dependencias de la toolchain son errores. La ruta exclusiva de pruebas `OMA_VIDEO_MOCK=1` es el único modo placeholder; una ejecución normal nunca sustituye el MP4 por un archivo de texto o diminuto.

La salida JSON correcta contiene `runDir`, `manifestPath`, `scriptPath` y `renderSpecPath`; el manifiesto registra los proveedores seleccionados, las entradas y los recursos generados. Después de `compose`, escribe la composición generada según su `AUTHORING.md` y vuelve a ejecutar `render`. Si no hay una clave de proveedor disponible, ejecuta `oma video doctor`; si una ejecución de demo se detiene con instrucciones de grabación, aporta la grabación con `--capture`; si falla el render, corrige los diagnósticos de la composición antes de reintentarlo.

### voice {#voice}

Convierte texto en un archivo WAV, o un archivo de audio en una transcripción, con la aplicación local Voicebox o un backend VoiceStudio (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` admite `--profile`, `--output-file`, `--language`, `--engine`, `--force` y `--no-manifest`. Sin `--profile` toma `voice.asset_profile`; `--language` y `--engine` solo funcionan con Voicebox, y no reproduce nada. `transcribe` admite `--output-file`, `--language`, `--model` y `--force`. Sin `--output-file` el resultado va a una carpeta nueva bajo `.agents/results/voice/`. Los dos escriben un `manifest.json` y conservan un archivo existente salvo que se pase `--force`. Voicebox se niega cuando falta un modelo; VoiceStudio puede descargar los pesos de un motor de voz en su primer uso.

### star {#star}

Da una estrella a oh-my-agent en GitHub.

```text
oma star
```

No tiene opciones. Requiere que el CLI `gh` esté instalado y autenticado. Da una estrella al repositorio `first-fluke/oh-my-agent`.

**Ejemplo:**
```bash
oma star
```

### describe {#describe}

Describe los comandos CLI como JSON para la introspección en runtime.

```text
oma describe [command-path]
```

**Argumentos:**

| Argumento | Obligatorio | Descripción |
|:---------|:---------|:-----------|
| `command-path` | No | Comando que se describirá. Si se omite, describe el programa raíz. |

**Qué hace:** Produce un objeto JSON con el nombre, la descripción, los argumentos, las opciones y los subcomandos del comando. Los agentes de IA lo usan para comprender las capacidades disponibles del CLI. Las rutas usan espacios, por ejemplo `skill eval`; las formas con dos puntos y las demás formas eliminadas devuelven `Unknown command`. Se acepta `--json` y no cambia nada, porque la respuesta siempre es JSON.

**Ejemplos:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Comandos de investigación y artefactos {#research-and-artifact-commands}

Estas familias son útiles cuando la salida es un artefacto de investigación, una presentación o un informe. Aquí se mantienen deliberadamente breves; las guías enlazadas explican el flujo de trabajo y las decisiones de recuperación.

### intel suggest {#intel-suggest}

Sugiere trabajo de producto a partir de señales del mercado y del repositorio:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` proporciona la configuración completa. Para ejecuciones puntuales, `--topic`, `--target`, `--repos`, `--since` y `--last-commits` seleccionan las entradas. `--output-dir` controla los informes locales y `--fixture` proporciona un fixture JSON local para una revisión determinista. `--create-issue` crea en GitHub los candidatos aceptados y requiere un destino configurado y confirmación; combínalo con `--base-repo <owner/name>` para seleccionar el repositorio y usa `--yes` solo en un contexto de automatización ya aprobado. `--dry-run` y `--json` son rutas seguras de inspección.

### market {#market}

La familia market delega en el motor upstream `last30days` resuelto. Empieza por la puerta y el resolver:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` devuelve el código de salida 2 con una reformulación para temas keyword-trap o demasiado amplios; `--force` omite esa puerta solo cuando el usuario quiere continuar de forma explícita. `market resolve` acepta `--refresh` y `--offline`, y `market update` instala la versión de last30days que OMA ha revisado, o lleva a ella una ya instalada. Pregunta antes; sin terminal, o con `--json`, no instala nada sin `--yes`. `market run` pasa sus argumentos restantes al motor Python resuelto y añade `--save-dir` de `market.save_dir` cuando se proporciona un tema. Lee [Investigación de mercado](../guide/market-research.md) antes de elegir flags upstream; su salida de `--help` pertenece al motor gestionado y cambia con cada versión.

### docs {#docs}

Usa la familia docs para inspeccionar el drift de la documentación. Los comandos están orientados a informes; `sync` enumera candidatos para el agente anfitrión y no edita archivos por sí mismo.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` comprueba las referencias locales y regenera `docs/generated/doc-refs.json`; `--urls-sync` espera la pasada opcional de URLs con `lychee`. `sync` usa por defecto los cambios staged y después `HEAD~1..HEAD`, y emite candidatos `{doc, changedFiles, matchedRefs}`. `i18n` informa del drift estructural entre los documentos de origen y sus traducciones, mientras que `lint` informa de problemas de estilo en los documentos traducidos (`cjk-em-dash`, `wrong-language`, `broken-bold`). Ambos leen `web/docs` y las carpetas de Docusaurus en `web/i18n`; otras ubicaciones se indican con [`docs.i18n` en `oma-config.yaml`](../guide/configuration-reference.md). Una comprobación que no encuentra ningún documento termina con un error. Ninguno de estos subcomandos edita automáticamente los docs.

### slide {#slide}

`oma slide` opera sobre un directorio de trabajo con fragmentos de diapositivas HTML de 1920×1080. El recorrido mínimo es:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

La puerta de calidad informa de desbordamientos, solapamientos y problemas de tamaño de fuente. Usa `--slide <file>` para comprobar una sola diapositiva y `--report-file <path>` con salida JSON. Exporta solo después de validar:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

La exportación PPTX es experimental: el texto está en cuadros de texto sobre una imagen de cada diapositiva, y `--pictures-only` deja todo el texto en las imágenes. `slide import pptx <file>`, `slide asset fetch-video <url>` y `slide style list|preview|get <slug>` cubren los recursos de entrada y el descubrimiento de estilos. Usa [oma-slide](../guide/content-and-research.md#slides-and-presentations) para las decisiones de autoría y las restricciones del escenario fijo.

### scholar {#scholar}

Busca artículos y metadatos de trabajos; después valida los sidecars antes de compartirlos:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` puede limitar los resultados de OpenAlex con `--year-min` y añadir Semantic Scholar con `--always-fallback`. `get --section` acepta `statements`, `evidence`, `relations`, `artifacts` o `citation`. `lint --lenient` convierte las referencias entre registros sin destino en advertencias; `--fail-on-warning` hace que las advertencias fallen en CI. El CLI busca a la vez en Knows y OpenAlex, recurre a Semantic Scholar cuando OpenAlex no tiene resultados y muestra una sola vez un artículo con el mismo título; no envía sidecars upstream. `cite` imprime una referencia BibTeX, APA o IEEE (`--style`) para un DOI o `arXiv:<id>` a partir del registro de su agencia DOI; un campo que falte en ese registro se omite.

### explain {#explain}

`/explain` es el flujo de trabajo de autoría. La CLI renderiza el borrador que escribe el flujo y valida el resultado:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` convierte un borrador en Markdown (un archivo, o stdin con `-`) en una página HTML autocontenida en `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; `--output-file` elige otra ruta. El borrador solo contiene contenido: un panel por cada encabezado `## ` y, dentro, bloques de componentes (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). El renderizador calcula la disposición de los diagramas, reparte los paneles en filas y aplica el tema (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` fija la revisión de la prosa; con `strict`, una sola advertencia hace fallar el renderizado. `components [name]` muestra la sintaxis de un componente. `patch` sustituye un solo panel usando el borrador incrustado en la página. `render --template sheet|doc` elige entre una cuadrícula de paneles y una columna con índice. `lint` revisa solo la prosa de un borrador, sin renderizar.

Pasa un archivo o `--input-dir`, pero no ambos. La validación cubre el contrato HTML autocontenido e informa de fallos legibles por máquina; no juzga la precisión de la explicación. Consulta [Explicador de código](../guide/code-explainer.md).

## Inspección del estado, los modelos y la memoria {#state-model-and-memory-inspection}

Las siguientes familias exponen el estado persistente de los flujos de trabajo y diagnósticos de modelos y proveedores. Prefiere `--dry-run` en acciones de estilo cleanup y `--json` cuando otro programa vaya a consumir el resultado.

### state {#state}

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` muestra las decisiones que una ejecución de `work`, `ultrawork` u `oma-mode` debería haber registrado y no registró; sus recibos de ejecución indican cuáles hacían falta. Con `--checkpoint` e `--instance` comprueba una sola decisión de cualquier flujo de trabajo; enumera los checkpoints de un flujo de trabajo con `state decisions list <workflow>`. `state summary [session-id]` exporta un resumen de la sesión al almacén de coordinación.

`state emit` registra un evento [L1](../getting-started/glossary.md#l1-and-l2-memory) con categoría y metadatos de sesión explícitos. Rechaza una decisión que un flujo de trabajo exige si no lleva `instanceId`, que indica sobre qué se decide. `state migrate` mueve las sesiones legacy al perfil seleccionado. `state repair` repara los archivos de estado malformados. `state decisions list` y `state inject-log list|get` inspeccionan las decisiones requeridas y las entradas de auditoría de inyección. `state trajectory` combina los eventos L1 de una sesión con las transcripciones de las sesiones de proveedor en las que se ejecutó. El resultado es un único registro, turno a turno, de prompts, respuestas del modelo, llamadas a herramientas, duraciones y uso de tokens; `--open` lo muestra en el dashboard web, en `/trajectory`. Las transcripciones se leen del almacén de sesiones de cada proveedor: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness y Cursor. Se respetan `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` y `DSH_HOME`. Kiro solo registra la hora de los prompts, y Cursor no registra ni horas ni resultados de herramientas, por lo que una transcripción de Cursor se muestra completa en lugar de recortarse a la sesión. Un proveedor sin transcripción legible aparece solo con sus eventos L1. `state activate`, `state archive` y `state purge` son acciones explícitas; los antiguos flags booleanos de acción se rechazan. Archiva o purga solo después de revisar un dry-run, porque estos comandos cambian el estado local.

### model {#model}

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` compara el registro con las listas activas de los proveedores y puede sondear candidatos nuevos. `model probe` prueba un slug contra el CLI de su proveedor. `model propose` emite un parche de `oma-config` con `models:`; usa `--write` solo cuando tengas intención de cambiar la configuración. La disponibilidad y la cuota del proveedor pueden hacer que los sondeos fallen aunque la entrada del registro sea válida.

### comandos de evidencia de agentes {#agent-evidence-commands}

Las ejecuciones nativas de agentes usan una secuencia respaldada por evidencias:

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context`: carga el contexto seleccionado por el grafo para el rol.
- `agent begin`: inicia una ejecución, imprime un ID de ejecución generado y `claimPath`, y avisa si no encuentra un plan para la sesión en este checkout.
- `agent verify`: ejecuta las comprobaciones fijadas (`--required`), las limita con `--affected` o ejecuta el comando que sigue a `--`. En stdout imprime solo los recibos en JSON; la salida de las comprobaciones va a stderr.
- `agent finish`: registra la declaración y ejecuta las comprobaciones faltantes o desactualizadas antes de decidir. Rechaza un archivo escrito antes de `begin` o el `claimPath` de otra ejecución, dejando la ejecución abierta.
- `agent resume`: con `--dry-run`, clasifica cada tarea como `reused`, `ready` (con `due`: `recheck` o `agent`), `running` o `blocked`. Con `--no-agents`, ejecuta las recomprobaciones pendientes y decide sin iniciar agentes. `--rerun-failed` también vuelve a ejecutar las comprobaciones fallidas aunque no haya cambiado ningún archivo. `--max-attempts <n>` (predeterminado: `3`) limita los reintentos de agente permitidos por el plan.
- `agent restore <run-id> [files...]`: devuelve los archivos entregados byte a byte desde la copia guardada en `finish`, conservando una copia de lo que reemplaza. `--dry-run` imprime JSON en stdout y el diff en stderr sin escribir. Un archivo cuyo contenido actual necesite otra declaración aceptada se deja intacto salvo que lo nombres explícitamente.

Pasa `--no-recheck` a `agent finish`, `agent resume` o `agent spawn` para omitir las comprobaciones automáticas. De lo contrario se ejecutan con los permisos de quien invoca el comando: fuera del entorno aislado del agente en `spawn`, y dentro de él cuando un agente nativo llama a `finish` por sí mismo. `agent verify`, `agent finish`, `agent restore` y `agent resume` aceptan `--project-root <path>` para apuntar a otro proyecto.

Consulta [Resultados de agentes y reanudación](../guide/agent-results-and-resume.md) para ver la forma del plan y la declaración. Estos comandos pertenecen al contrato de ejecución de OMA; para el trabajo normal del usuario se pueden usar `agent spawn` o `agent review`.

### memory {#memory}

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` acepta `all` (predeterminado), `sessions` o `serena`. `--max-age <duration>` necesita una unidad, por ejemplo `50d`; `0` desactiva la poda por antigüedad. Al podar sesiones, `memory gc` también elimina las copias de archivos entregados y las instantáneas del árbol de trabajo que solo nombran ejecuciones de sesiones eliminadas (`prunedRunFiles` en el JSON); los registros de ejecución se conservan.

`memory keys` configura la conexión de Honcho o las credenciales de embeddings; `--dry-run` previsualiza los destinos sin leer ni escribir claves. `memory setup` prepara un endpoint de AgentMemory y opcionalmente puede `--install` o `--start`. `memory daemon` y `memory service` gestionan la integración con procesos locales o servicios del sistema operativo. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` y `memory gc` son acciones de mantenimiento; inspecciona su JSON o la salida de dry-run antes de aplicarlas. Una copia de seguridad incluye `~/.agentmemory` y, si AgentMemory guarda su almacén en otra carpeta, también esa carpeta como `data-dir/`.

La [continuación del trabajo entre dispositivos](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) está desactivada de forma predeterminada. Guarda las credenciales de cada dispositivo fuera del repositorio. `oma memory hub scope --namespace <id>` muestra qué copia de trabajo, rama exacta y valor opcional de `OMA_HANDOFF_WORK` se vincularán. En el servidor, ejecuta `oma memory hub serve` detrás de un acceso HTTPS privado de la tailnet. La puerta de enlace solo escucha en la interfaz de bucle local. Antes de abrir la CLI de otro proveedor, ejecuta `oma memory hub sync` para intercambiar resúmenes depurados y guardarlos en la caché local como referencia.

## Gestión de habilidades {#skill-management}

### Elegir un comando de habilidad {#choosing-a-skill-command}

Empieza por los comandos offline. Los comandos marcados como **en vivo** llaman a modelos mediante los CLI de proveedor que tengas configurados, lo que consume cuota o dinero; la mayoría imprime una estimación de coste y pide confirmación salvo que pases `--yes`.

| Objetivo | Comando | Llamadas a modelos | Escribe | Requisito previo |
|:-----|:--------|:------------|:-------|:-------------|
| Comprobar el solapamiento de descripciones entre habilidades | `oma skill audit` | Ninguna | Nada | Habilidades instaladas |
| Analizar la autoría de SKILL.md | `oma skill lint [--skill <id>]` | Ninguna | Nada | Habilidades instaladas |
| Reproducir veredictos de utilidad registrados | `oma skill eval --skill <id>` (mock, el predeterminado) | Ninguna | Nada | Fixtures de tareas en `.agents/eval/<id>/` con `_rollouts/` registrados; al menos 5 tareas puntuables para una decisión |
| Medir la utilidad de una habilidad | `oma skill eval --skill <id> --live [--record]` | **En vivo**: un brazo baseline y otro treatment por tarea (repetidos con `--trials`), más llamadas al juez | `_rollouts/` solo con `--record` | Fixtures de tareas |

Para resultados "no coverage" o "insufficient", consulta [Solución de problemas](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Comprueba si las habilidades instaladas tienen descripciones solapadas, generalismo de tipo agujero negro o degradación del enrutamiento por el tamaño de la biblioteca.

```text
oma skill audit [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--json` | Salida como JSON para CI/CD |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Qué comprueba:**
- **Similitud por pares de descripciones**: similitud coseno TF-IDF entre cada par de habilidades instaladas. Advierte a partir de ≥ 60 % y falla a partir de ≥ 75 %.
- **Detección de agujero negro**: marca cualquier habilidad cuya similitud media con las demás sea un valor atípico positivo (≥ media + 1,5 × desviación estándar), lo que indica una descripción demasiado genérica que podría secuestrar el enrutamiento.
- **Degradación por tamaño de biblioteca**: advierte cuando hay más de 60 habilidades instaladas (la precisión del enrutamiento cae logarítmicamente a medida que crece la biblioteca).
- **Comprobación de enfoque**: advierte cuando una habilidad se convierte en un paquete: más de 20 documentos de referencia (archivos `.md` aparte de `SKILL.md`, excluyendo árboles vendorizados) o un cuerpo de `SKILL.md` de más de 25.000 caracteres. Las habilidades enfocadas rinden mejor que los paquetes (SkillsBench, arXiv:2602.12670); la solución es dividir, no eliminar.

**Códigos de salida:** `0` si todos los hallazgos están en la banda de advertencia o no hay hallazgos; `1` si al menos un par está en la banda de fallo.

**Ejemplos:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Detecta problemas de autoría por habilidad: defectos de calidad dentro de un solo `SKILL.md`, a diferencia de `skill audit`, que comprueba las relaciones *entre* habilidades. Se basa en la taxonomía de problemas de habilidades de arXiv:2607.01456 (más del 99 % de los archivos SKILL.md reales presentan al menos uno).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--skill <id>` | Analiza una sola habilidad |
| `--json` | Salida como JSON para CI/CD |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Problemas:**

| Problema | Gravedad | Significado |
|:------|:---------|:--------|
| `missing-name` | fail | falta `name` en el frontmatter o está vacío |
| `missing-description` | fail | falta `description` en el frontmatter o está vacío; el enrutamiento depende de ella |
| `weak-description` | warn | descripción de menos de 40 caracteres; es demasiado escasa para enrutar |
| `body-too-long` | warn | cuerpo de SKILL.md de más de 500 líneas; mueve los detalles a `resources/` mediante divulgación progresiva |
| `template-placeholder` | warn | queda texto `{Placeholder}` fuera de spans de código |
| `broken-reference` | fail | referencia un archivo de `resources/`, `config/`, `scripts/` o `assets/` que no existe |
| `verbose-description` | warn | descripción de más de 350 caracteres; conserva en ella los desencadenantes de enrutamiento y las exclusiones, y mueve los detalles operativos a las referencias |
| `malformed-frontmatter` | fail | SKILL.md no empieza con un mapeo de frontmatter YAML válido |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | la habilidad seleccionada con `--skill` no es un directorio, no tiene SKILL.md o no se puede leer |

**Códigos de salida:** `0` si no hay problemas de gravedad fail; `1` si hay al menos uno.

**Ejemplos:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Mide la utilidad de cada habilidad: ¿cargar una habilidad mejora realmente los resultados de tareas reservadas? Es la contraparte de *utility* de `skill audit` (que mide el solapamiento de límites de descripciones). Mientras `audit` pregunta «¿son redundantes dos habilidades?», `eval` pregunta «¿esta habilidad ayuda?».

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Opciones:**

| Flag | Descripción |
|:-----|:-----------|
| `--skill <id>` | Habilidad o flujo de trabajo que se evaluará (nombre simple, sin separadores de ruta). Predeterminado: `_all`. |
| `--mock` | Reproduce rollouts registrados desde `_rollouts/` (predeterminado; determinista y sin dispatch de LLM). Seguro para CI. |
| `--live` | Dispatch de agentes en vivo: ejecuta dos brazos (baseline y treatment) por tarea mediante dispatch interno. Muestra una estimación de coste y solicita confirmación salvo que se indique `--yes`. |
| `--against <path>` | Ejecuta además otro `SKILL.md`, o una carpeta que contenga uno, y compara los textos. Necesita `--live` y `--skill`. |
| `--record` | Escribe los rollouts en vivo capturados (incluidos los veredictos del juez) en `_rollouts/` para reproducirlos después con `--mock`. Solo tiene efecto con `--live`. |
| `--yes` | Omite el prompt de confirmación de la estimación de coste. Solo tiene efecto con `--live`. |
| `--task-dir <path>` | Sobrescribe el directorio de fixtures de tareas (debe estar dentro de la raíz del workspace). Predeterminado: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Limita la cantidad de tareas evaluadas (aplicado en orden de clasificación determinista). |
| `--trials <n>` | Repite cada brazo n veces en orden alterno (de 1 a 10; solo con `--live`). |
| `--neg-transfer` | También muestrea tareas vecinas del mismo dominio para detectar transferencia negativa (desactivado de forma predeterminada). |
| `--routing` | Mide la activación: qué habilidad instalada cargaría el modelo para cada tarea (`--live` mide; mock reproduce la grabación). |
| `--require-coverage` | Termina con un valor distinto de cero cuando encuentra menos de 5 tareas (evita un resultado verde silencioso en CI). |
| `--json` | Salida como JSON para CI/CD |
| `--output <format>` | Formato de salida (`text` o `json`) |

**Cómo funciona:**

Para cada fixture de tarea en `.agents/eval/<skill>/`:
1. **Brazo baseline**: el prompt de la tarea se envía sin cargar la habilidad.
2. **Brazo treatment**: se antepone `SKILL.md` al prompt y después se envía. Los archivos de la habilidad están en una carpeta que el prompt nombra.
3. Cada brazo recibe una puntuación de su checker (judge de forma predeterminada; assert o regex para opt-ins deterministas; command para tareas que modifican un proyecto).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Decisiones:**

| Decisión | Condición |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` con al menos 2 ensayos y un intervalo del 95 % por encima de cero |
| `warn` | `utilityLift > 0%`, pero no lo suficiente para un `pass` |
| `fail` | `utilityLift ≤ 0%` (código de salida 1) |
| `insufficient` | Menos de 5 tareas puntuables (código de salida 1 solo con `--require-coverage`) |

**Modo recomendado:** Usa `--live` con checkers de juez para medir la utilidad real de la habilidad. Usa `--mock` para reproducir offline veredictos de juez registrados o ejecutar comprobaciones deterministas del contrato con `assert`/`regex`.

**Selección de modo:** solo los flags eligen el modo. Una ejecución es en vivo únicamente cuando se pasa `--live`; la reproducción mock es la opción predeterminada. Ninguna variable de entorno lo sobrescribe, así que no incluyas `--live` en los comandos de CI.

**Códigos de salida:** `0` para pass o warn; `1` para fail o insufficient con `--require-coverage`.

**Ejemplos:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

Consulta la [guía de evaluación de utilidad de habilidades](../guide/skill-eval.md) para conocer el formato de fixtures de `.agents/eval/` y los tipos de checker.

---

### help {#help}

Muestra información de ayuda.

```text
oma help
```

Muestra el texto completo de ayuda con todos los comandos disponibles.

### version {#version}

Muestra el número de versión.

```text
oma version
```

Imprime la versión actual del CLI y termina.

---

## Solución de problemas {#troubleshooting}

| Síntoma | Causa | Solución |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Un alias corto (`viz`, `s`, `img`), una forma con dos puntos (`agent:spawn`, `memory:init`) o un plural `skills audit` / `lint` / `eval` | Usa la ruta canónica de [Alias y formas eliminadas](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Un subcomando renombrado, como `vault rm`, `search api <url>` o `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (también `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | La opción se renombró | Usa la forma que imprime el mensaje: `--project-root`, `--session-id`, `--timeout`, `--expires-after` o `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Una opción de duración como `--expires-after` o `--max-age` recibió un número sin unidad | Añade una unidad, por ejemplo `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | El valor de `--every` no es un paso cron exacto | Previsualiza con `--dry-run` y después añade `--accept-rounded` o usa `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` se ejecutó sin contrato | Añade `--gate`, `--budget-minutes`, `--end` o `--description` |

Para problemas de instalación, proveedores, hooks y programaciones, consulta la [guía de solución de problemas](../guide/troubleshooting.md).

---

## Variables de entorno {#environment-variables}

| Variable | Descripción | Usada por |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Establece `json` para que JSON sea la salida predeterminada; un `--output text` explícito tiene prioridad | Comandos que usan las opciones compartidas `--json` / `--output` |
| `MEMORIES_DIR` | Sobrescribe la ruta del directorio de memorias | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Reduce el presupuesto de 25 segundos de la puerta de parada establecido por `oma goal set --gate` | hook Stop del modo persistente |

`oma skill eval` no tiene ninguna sobrescritura de entorno para su modo; solo `--live` hace que una ejecución sea en vivo.

---

## Alias y formas eliminadas {#aliases}

`oma` es el único alias: es el nombre corto del binario de `oh-my-agent`, y ambos se instalan con el paquete.

Las formas antiguas se rechazan con `Unknown command`, `Unexpected argument` o `Removed option`. Usa la forma canónica:

| Forma antigua | Usa |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Formas con dos puntos como `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Sin sustituto: se eliminó la lectura del historial de Gemini CLI; Antigravity tiene la suya (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Indica la URL directamente en el cliente MCP |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) o `--max-age <duration>` (`memory gc`) |

Lo que las versiones anteriores escribieron en programadores, archivos MCP y hooks de Git sigue funcionando: `schedule:run`, `bridge`, `serena check`, `serena reap` y `serena daemon:gc` se siguen resolviendo.
