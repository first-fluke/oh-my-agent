---
title: "Guía: Semántica de oma-config.yaml"
sidebar_label: Carga de configuración
description: Cómo OMA carga la configuración YAML global y del proyecto y aplica los ajustes locales.
---

## Visión general

OMA lee los valores predeterminados globales de `$OMA_HOME/.agents/` (por defecto `~/.oma/.agents/`)
y después aplica encima el `.agents/` de proyecto más cercano que encuentre por encima del directorio de trabajo.
Cada ámbito puede tener estas capas:

- **Compartida**: `oma-config.yaml`.
- **Local**: `oma-config.local.yaml`.

La configuración compartida y local del proyecto sobrescribe la configuración global. Nunca se combinan
raíces de proyecto ancestrales distintas; un `.agents/` vacío más cercano sigue siendo un límite
de proyecto. Los valores predeterminados globales no cambian la identidad del proyecto. Consulta la
[referencia de configuración](/docs/guide/configuration-reference) para ver las claves admitidas y sus valores predeterminados.

## Flujo de resolución

OMA ejecuta los mismos pasos para el ámbito global y para el ámbito de proyecto más cercano, y después combina los dos resultados:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Cuando no se encuentra ningún `.agents/` de proyecto, o el recorrido llega al propio directorio `.agents/` global, solo se usa el resultado global.

## Tabla de precedencia {#precedence-table}

Las filas posteriores tienen prioridad. Los mapas normales se combinan de forma recursiva; los arrays, escalares y `null` sustituyen al valor anterior.

| Orden | Capa | Regla |
|:-----:|-------|------|
| 1 | `oma-config.yaml` global| OMA lee la configuración compartida de `.agents/oma-config.yaml`. |
| 2 | `oma-config.local.yaml` global| Un archivo local no válido impide cargar la configuración. |
| 3 | `oma-config.yaml` del proyecto | El `.agents/` de proyecto más cercano en el directorio de trabajo o por encima de él. |
| 4 | `oma-config.local.yaml` del proyecto| Un archivo local no válido impide cargar la configuración. |
| 5 | `OMA_MODEL_PRESET` | Un valor no vacío sustituye a `model_preset` para ese proceso. Un valor vacío es un error. |

:::tip[¿Qué archivo edito?]
OMA lee la configuración compartida de `.agents/oma-config.yaml`. Dentro de cada ámbito, `oma-config.local.yaml` tiene prioridad sobre `oma-config.yaml`. `oma doctor --profile` enumera los archivos que cargó en **Configuration sources**.
:::

Para una sobrescritura local del proyecto, incluye solo las hojas que cambian en el archivo local. Por ejemplo, puedes mantener fuera del archivo compartido una elección local de modelo:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Ejecuta el comando desde el proyecto para que se seleccione el directorio `.agents/` más cercano. Si el archivo local está mal formado, la operación falla de forma explícita; corrígelo o elimínalo antes de volver a intentarlo.

## Comprobar la configuración

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Ejecuta `oma update` para migrar una configuración CUE antigua. OMA guarda una copia de los archivos originales y convierte los ajustes editados si `cue` está disponible. Si la conversión falla, conserva el archivo anterior. Traslada sus ajustes al archivo YAML compartido o local correspondiente.

| Síntoma o mensaje | Causa | Solución |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | La variable está exportada pero vacía | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Errata o un nombre definido bajo la clave eliminada `custom_presets` | Usa un preset que aparezca en el mensaje de error |
| `Legacy preset name "..." is no longer valid` | Una clave anterior al cambio de nombre, como `claude-only` | Cámbiale el nombre como indica el mensaje o ejecuta `oma update` |
| `[model-registry] User inline model "..." failed validation` | Una entrada de `models:` incompleta o no válida | Consulta [Insertar slugs de modelos](/docs/guide/per-agent-models#inlining-model-slugs) |

## Valores predeterminados

| Clave | Valor predeterminado | Cuándo se aplica |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Faltan ambos archivos o falta la clave |
| `serena.mode` | `bridge` | Faltan ambos archivos o falta la clave |
| `serena.auto_update` | `true` | Faltan ambos archivos o falta la clave |
| `telemetry` | `false` | Faltan ambos archivos o falta la clave |
| `vendor_auto_update` | sin definir | Faltan ambos archivos o falta la clave; en ese caso no se tocan los ajustes de actualización de los proveedores |
| `language` | `en` | Faltan ambos archivos o falta la clave |
| `model_preset` | Obligatorio | La plantilla de proyecto distribuida usa `auto`; el esquema exige un valor no vacío. |
| `translation_voice` | `balanced` | Faltan ambos archivos o falta la clave |
| `timezone` | Zona horaria del sistema | Faltan ambos archivos o falta la clave |

## Motivo del orden de lectura

Edita `~/.oma/.agents/oma-config.yaml` (con `OMA_HOME` definido: `<OMA_HOME>/.agents/oma-config.yaml`)
para los valores predeterminados de todo el usuario. Los archivos compartidos y locales del proyecto sobrescriben esos valores
sin heredar proyectos ancestrales no relacionados. Si un proyecto selecciona `none`
para la memoria semántica, esa elección sobrescribe la selección global de AgentMemory.

## Notas {#notes}

- `language` en `oma-config.yaml` controla el idioma de las respuestas del agente. La instalación conserva un valor guardado tanto en modo interactivo como desatendido. Las instalaciones nuevas leen `LC_ALL`, `LC_MESSAGES` y después `LANG`, y recurren a la locale del runtime cuando ninguna está definida. Los sufijos de región, escritura y codificación se asignan a un idioma base admitido; las locales no admitidas, `C` y `POSIX` usan `en`. No hay pregunta de idioma. Los mensajes de advertencia de instalación y actualización usan la locale del sistema (`$LANG`).
- `auto_update_cli` usa las sobrescrituras del proyecto antes que los valores predeterminados globales y queda activado por defecto cuando ningún ámbito lo define.
- `telemetry` (valor predeterminado `false`) se asigna a la exclusión de telemetría propia de cada proveedor, escrita por `oma install` / `oma update` / `oma link`: Claude `DISABLE_TELEMETRY` + `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen `privacy.usageStatisticsEnabled`, Codex `analytics.enabled` + `feedback.enabled`, Grok `[features] telemetry` y Antigravity (agy) `enableTelemetry` en `~/.gemini/antigravity-cli/settings.json`. Establecer `telemetry: true` vuelve a aceptar la telemetría al eliminar la exclusión de oma para ese proveedor.
- `vendor_auto_update` no está definido por defecto, y oma deja entonces intactos los ajustes de actualización de cada proveedor. `false` escribe en `oma install` / `oma update` / `oma link` la exclusión propia de cada proveedor: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` y Qwen `general.enableAutoUpdate` en la configuración del proyecto; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` y Copilot `autoUpdate` en la configuración de usuario de cada CLI, una vez que esa CLI ha creado su directorio de configuración. `true` quita las exclusiones que escribió oma. Antigravity, Cursor, pi, Command Code, ZCode y Hermes no tienen una exclusión en un archivo de configuración y no se modifican.
- `diagram` está retirada y se ignora: `archify` y `stack-diagram` se resuelven ahora directamente como habilidades de agente upstream, sin comando propio en la CLI ni sección de configuración. Consulta [Motor de diagramas](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` limita las comprobaciones de la última versión de la toolchain de HyperFrames por ejecución (`oma video compose`, `oma update`); las skills heygen-com/hyperframes son instalaciones de la CLI de skills.
- `market` (`path|python|save_dir`) configura el motor `last30days` instalado que hay detrás de `oma market`; `managed|channel|check_interval_min` están obsoletos y se ignoran. Consulta [Investigación de mercado](/docs/guide/market-research).
- El esquema tipado del runtime cubre `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` y las secciones dispersas de skills. Las plantillas distribuidas también contienen bloques propiedad de los consumidores, como `scm`, `memory`, `serena_reaper` y `mcp`; cada consumidor es responsable de sus claves anidadas. No deduzcas una clave a partir de esta lista: usa la [referencia de configuración](/docs/guide/configuration-reference) y la guía de la funcionalidad para ese bloque.
- Editar `oma-config.yaml` directamente es seguro. `oma install` y `oma update` usan reemplazos de campos a nivel de regex y conservan las claves editadas por el usuario que no gestionan (por ejemplo, las sobrescrituras personalizadas de `agents:` y `session.quota_cap`).
- `oma update` también añade las claves de nivel superior que define la plantilla distribuida pero que faltan en tu archivo (con los valores predeterminados de la plantilla), bajo un marcador `# Added by oma update`. Las claves que ya tienes nunca se modifican: el contenido existente permanece idéntico byte por byte. Las claves que hayas eliminado de forma deliberada volverán a aparecer con el valor predeterminado de la plantilla; establece el valor explícitamente en lugar de eliminar la clave si quieres excluirla.
