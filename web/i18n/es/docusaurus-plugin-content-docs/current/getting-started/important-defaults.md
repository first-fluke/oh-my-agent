---
title: Valores predeterminados importantes
description: Los valores predeterminados de oh-my-agent que afectan al enrutamiento, la selección de modelos, los proveedores, las actualizaciones, la telemetría, el MCP del navegador, el transporte de Serena y la recuperación de flujos de trabajo.
---

# Valores predeterminados importantes

Estos valores predeterminados se aplican al runtime de OMA instalado. Cargar una habilidad con
`skills use` aporta instrucciones sin configurar hooks, proveedores
ni servicios del proyecto. Empieza por [Elegir una configuración](./choose-setup.md) para seleccionar esa
ruta de tarea o una instalación del runtime.

Los valores predeterminados están pensados para que el primer proyecto sea utilizable y, a la vez, mantener estables las configuraciones propiedad del usuario. Se resuelven en tiempo de ejecución, por lo que una clave omitida puede comportarse de forma distinta de un valor vacío explícito. Empieza aquí cuando el harness funciona, pero se comporta de forma distinta de lo esperado.

## Valores que afectan a la primera ejecución

| Área | Valor predeterminado | Consecuencia | Sobrescritura |
|---|---|---|---|
| Idioma de respuesta | Idioma guardado o, si no hay, idioma del sistema; fallback `en` | La instalación detecta el idioma sin preguntar. Las configuraciones regionales se asignan a un idioma base compatible, como `ko_KR.UTF-8` → `ko`; las configuraciones no compatibles usan `en`. El idioma del prompt del usuario tiene prioridad sobre este ajuste. | `language` en `.agents/oma-config.yaml` |
| Enrutamiento de modelos ([preset de modelos](./glossary.md#model-preset)) | `auto` | Se usa la configuración nativa de agentes del runtime actual. Los runtimes desconocidos recurren a `agents.default.cli` cuando está definido. | `model_preset`, `agents.default.cli` o `agents.<id>` |
| Contenido de habilidades ([preset de habilidades](./glossary.md#skill-preset)) | Selección interactiva; `all` en una configuración desatendida, salvo que se pase `--preset` | Un preset selecciona habilidades. Los archivos compartidos, todas las definiciones de flujos de trabajo y agentes, los hooks y la configuración de proveedores siguen formando parte de la instalación del runtime; las demás habilidades existentes se conservan. | `oma install --preset <name>`; consulta [límites de los presets](./installation.md#presets) |
| Inteligencia de código ([proveedor de capacidades](./glossary.md#capability-provider)) | `serena` | Una instalación nueva intenta instalar Serena y configura su MCP. | `providers.code_intelligence: gortex` o `serena` |
| Guard de búsqueda de código | `block` | Mientras haya un proveedor de inteligencia de código configurado, un hook PreToolUse deniega `Grep`/`Glob` nativos y la búsqueda recursiva en shell (`rg`, `grep -r`, `find -name`), y dirige al agente a las herramientas del proveedor. Se permiten las búsquedas limitadas a exclusiones confirmadas o a rutas fuera del proyecto. El hook no anuncia ninguna forma de omitirlo para el código fuente del proyecto. | `providers.code_intelligence_guard: off` |
| Role guard | activado | En Claude Code y Codex, un hook PreToolUse rechaza las ediciones del proyecto por parte de los roles que solo revisan o investigan, y las de `.agents/` por parte de cualquier rol. Sus archivos de resultados están permitidos. No ve una edición hecha con un comando de shell. | `role_guard.enabled: false` |
| Memoria semántica | `agentmemory` | La instalación y la actualización reutilizan un endpoint de AgentMemory en buen estado o instalan e inician el servicio local gestionado. Si la instalación, el arranque o la comprobación de estado de AgentMemory falla, `oma install` y `oma update` muestran una advertencia y aun así terminan; ejecuta `oma memory status` y `oma memory setup --start` para repararlo. Los endpoints personalizados explícitos se comprueban sin reemplazarlos. | `providers.semantic_memory: honcho` o `none`; `OMA_NO_AGENTMEMORY=1` omite la configuración de AgentMemory. |
| Búsqueda web | `native` | La búsqueda usa el canal web nativo del runtime, salvo que se seleccione un proveedor. | `providers.web` |
| Proveedor de documentación | `context7` | Las consultas de documentación usan Context7 cuando una habilidad lo solicita. | `providers.docs` |
| Telemetría | desactivada | OMA escribe la configuración de exclusión del proveedor durante el enlazado. | `telemetry: true` |
| Actualización automática del CLI | activada | El CLI busca actualizaciones, salvo que se desactive. Si los recursos del proyecto son más nuevos que el CLI, los hooks avisan al agente y actualizan solo el CLI en segundo plano. | `auto_update_cli: false` |
| Formato de fecha | `ISO` | Las fechas usan el formato ISO cuando el proyecto no define otro formato. | `date_format: US` o `EU` |
| Zona horaria | zona horaria del sistema | Las horas programadas y mostradas siguen al host cuando se omite `timezone`. | `timezone: Australia/Sydney` (u otro nombre IANA) |
| Transporte de Serena | `bridge` | Las sesiones comparten un servidor Serena por proyecto. El bridge es el único camino: reinicia por sí mismo un demonio que muere a mitad de sesión y no hay fallback automático a stdio. | `serena.mode: stdio` |
| Actualización automática de Serena | activada | `oma update` actualiza la herramienta local de Serena cuando es posible. | `serena.auto_update: false` |
| Confianza de proyectos de Serena | confiar en todos los proyectos | En configuraciones nuevas de Serena 2.x donde `trusted_project_path_patterns` falta o está vacío, OMA establece `["**"]` para que se apliquen los `ls_specific_settings` del proyecto. Confiar en un proyecto también permite su `activation_command`; los patrones definidos por el usuario nunca se sobrescriben. | `serena.trust_all_projects: false` |
| MCP de DevTools del navegador | sin definir | Se conservan las entradas de navegador existentes; una instalación interactiva nueva ofrece `aside`. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` o `[]` |
| Serena Reaper | ruta programada desactivada | `serena_reaper.enabled: false` mantiene desactivada la limpieza periódica. `oma serena reap` interactivo sigue funcionando. | `serena_reaper.enabled: true` y `oma serena reaper enable` |

Los nombres y valores predeterminados de los proveedores proceden de los cargadores del runtime y de las preguntas del instalador. El archivo de configuración generado por el instalador incluye comentarios sobre las secciones disponibles; usa esos comentarios como guía del esquema para esa versión.

## Precedencia de configuración

OMA carga los valores predeterminados globales desde `$OMA_HOME/.agents/` (por defecto `~/.oma/.agents/`) y después superpone la configuración compartida del `.agents/` de proyecto más cercano y su archivo local. Las raíces de proyecto de distintos ancestros no se combinan. `OMA_MODEL_PRESET` sobrescribe `model_preset` después de cargar los archivos. Una configuración local no válida detiene la carga. Dentro de cada ámbito, `oma-config.local.yaml` tiene prioridad sobre `oma-config.yaml`.

El enrutamiento de modelos tiene dos casos especiales antes del orden de presets fijos:

- Con `model_preset: auto`, se usa la configuración nativa de agente o modelo del runtime actual. Las sobrescrituras explícitas de `agents.<id>` siguen teniendo prioridad; un runtime desconocido puede usar `agents.default.cli`.
- Con `model_preset: free` (o cualquier otro proveedor LLM `providers.<name>`), los hijos usan ese gateway. `providers.free.default_model` selecciona el modelo del gateway y reemplaza las asignaciones de modelo por agente; si se omite, se usa `FREELLM_MODEL` o el fallback del proveedor `auto`.

Para un preset fijo, el orden efectivo es:

1. La sobrescritura explícita `agents.<id>`.
2. La entrada del preset integrado para el rol. Un rol que el preset no incluye sigue al runtime, igual que con `auto`.

`agents.default.cli` solo lo lee `oma agent spawn`: indica el proveedor que se lanza cuando el runtime es desconocido. `custom_presets` y `agents.orchestrator` ya no se leen; `oma doctor` los nombra cuando un archivo de configuración aún los contiene.

El preset `free` proporciona valores predeterminados para los tres ajustes del proveedor: `base_url` es `http://127.0.0.1:31415/v1`, `api_key_env` es `FREELLM_API_KEY` (se acepta `FREELLMAPI_API_KEY` como alias de compatibilidad) y `model` es `auto`. Aun así, se necesita una clave API utilizable en la variable de entorno seleccionada; no existe un fallback de proveedor. Define estos valores en `oma-config.local.yaml` cuando deban permanecer locales a la máquina, o usa `FREELLM_BASE_URL` y `FREELLM_MODEL` para sobrescrituras por proceso.

## Valores con consecuencias inesperadas

Omitir la clave `mcp.devtools_browsers` significa «dejar intactas las entradas actuales del navegador». Una lista vacía explícita elimina las entradas del navegador durante la reconciliación. Los procesos MCP del navegador se ejecutan por sesión de agente, así que actívalos solo cuando la tarea controle un navegador.

El modo `bridge` predeterminado de Serena reduce los procesos duplicados del servidor de lenguaje cuando varios agentes trabajan en un proyecto. No hay fallback automático a stdio: el bridge es el único camino y se recupera solo — si el demonio compartido muere a mitad de sesión, inicia otro y reinicializa la sesión, y mientras Serena no está disponible el guard de búsqueda de código deja de bloquear la búsqueda nativa. `stdio` sigue siendo una opción explícita para el aislamiento estricto de procesos. Serena repara sus hijos del servidor de lenguaje en la siguiente llamada a una herramienta; el reaper de memoria es independiente y no hace falta activarlo para el uso normal.

Serena 2.x deja `trusted_project_path_patterns` vacío en las configuraciones nuevas, lo que significa que se ignoran los `ls_specific_settings` a nivel de proyecto (incluidos los ajustes de SDK de Dart y análisis diferido de OMA). OMA confía por defecto en todos los proyectos escribiendo `trusted_project_path_patterns: ["**"]` solo cuando la clave falta o está vacía; los patrones existentes del usuario se conservan. Como los proyectos de confianza también pueden ejecutar un `activation_command`, define `serena.trust_all_projects: false` en `oma-config.yaml` si quieres que OMA no gestione la confianza.

La telemetría está excluida por defecto. Definir `telemetry: true` elimina las entradas de exclusión del proveedor de OMA en el siguiente enlazado o actualización, lo que puede volver a activar funciones del proveedor que dependen de la telemetría. Este ajuste controla los cambios de integración del proveedor; no cambia los archivos de costo de sesión que OMA escribe para su propia contabilidad.

El informe de uso de Serena es independiente y está desactivado por defecto: OMA define `SERENA_USAGE_REPORTING=false` para el Serena que inicia y en las entradas MCP `stdio` que escribe. Para mantener el informe, defina la variable como `true` en su entorno o en el bloque `env` de la entrada MCP de Serena, que allí tiene prioridad.

## Rutas de recuperación

| Síntoma | Primera comprobación | Recuperación |
|---|---|---|
| Los archivos del proveedor están desactualizados | `oma doctor` y `oma link --dry-run` | Ejecuta `oma link <vendor>` después de editar `.agents/`; conserva el SSOT como fuente. |
| No se acepta un modelo | `oma doctor --profile` | Cambia a `auto`, usa un preset integrado o define un identificador de modelo bajo `models:`. |
| Las herramientas de Serena agotan el tiempo | `oma doctor` y la sección del proveedor | Prueba `serena.mode: stdio`; si el problema es la memoria, previsualiza con `oma serena reap --dry-run`. |
| Un [flujo de trabajo persistente](./glossary.md#persistent-workflow) no se detiene | `.agents/state/*-state.json` | Di `workflow done`; inspecciona el archivo de estado solo si el flujo no se limpió. |
| Un reaper programado no hace nada | La sección Serena Reaper de `oma doctor` | Define `serena_reaper.enabled: true` y ejecuta `oma serena reaper enable`. |
| La configuración local impide iniciar | La ruta del error de `oma doctor` | Corrige o elimina la sobrecarga local. |

Continúa con [Instalación](./installation.md), [Modelos por agente](../guide/per-agent-models.md) o [Semántica de la configuración de OMA](../guide/oma-config-semantics.md). Para problemas que no aparecen aquí, consulta [Solución de problemas](../guide/troubleshooting.md).
