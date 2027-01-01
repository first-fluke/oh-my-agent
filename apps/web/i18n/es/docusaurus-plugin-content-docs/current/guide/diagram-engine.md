---
title: "Guía: Motor de diagramas (archify y stack-diagram)"
sidebar_label: Diagramas
description: "Cómo oh-my-agent dirige los diagramas estructurales a la habilidad upstream tt-a1i/archify (con Mermaid como SSOT textual y alternativa) y los pósteres de stack tecnológico a Caru-ini/stack-diagram, ambos solo mediante enrutamiento de habilidades, sin comando propio de oma ni clave de configuración."
---

# Motor de diagramas

`/architecture` (ADR, recomendaciones y revisiones) y `/explain` (sidecar opcional de archify) pueden generar diagramas visuales interactivos. El artefacto de `/architecture` siempre incluye un bloque **Mermaid** en Markdown: es la SSOT textual duradera, que se puede comparar en Git. `/explain` dibuja por defecto diagramas SVG en línea.

Cuando hace falta un diagrama HTML interactivo, oh-my-agent recurre a dos habilidades de agente upstream con el mismo patrón que usan `oma-slide` (`ppt-master`) y `oma-explanation` (`Understand-Anything`), **sin comando `oma diagram` ni clave de configuración `diagram:`**:

- **Ruta estructural: [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, sin dependencias de runtime): convierte un IR JSON tipado en un diagrama HTML interactivo y validado (temas oscuro y claro, paneo y zoom, búsqueda, trazado de relaciones, exportación PNG/SVG/WebM).
- **Ruta stack: [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, acceso a red para los logotipos): convierte un stack de productos de proveedores o una topología de infraestructura en un póster HTML con los logotipos oficiales.

Mermaid nunca desaparece: sigue siendo la SSOT textual dentro de los artefactos Markdown. Las salidas HTML de ambas habilidades upstream son archivos derivados que quedan al lado, enlazados y nunca incrustados.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Cargar las habilidades upstream {#load-the-upstream-skills}

No instalas nada. El agente usa una copia que esté instalada para tu runtime y, en el caso de `archify`, también la carpeta de `ARCHIFY_HOME`. Si no hay ninguna, carga para la tarea [la versión que OMA ha revisado](../core-concepts/skills.md#skills-from-other-repositories). Lee `SKILL.md` en esa carpeta (`$SKILL_DIR`) y ejecuta desde allí los scripts upstream.

Cuando la skills CLI rechaza `archify` por su auditoría de seguridad, el agente te pregunta solo si nombraste `archify`. En los demás casos recibes el diagrama Mermaid.

---

## Selección de ruta {#route-selection}

El protocolo compartido vive en `.agents/skills/_shared/conditional/diagram-engine.md`:

| Señal (gana la primera coincidencia) | Ruta |
|---|---|
| El prompt nombra `archify` | estructural (`archify`) |
| El prompt pide solo Mermaid | estructural (solo Mermaid) |
| El prompt nombra `stack-diagram` o pide logotipos de proveedores | stack |
| La mayoría de los nodos son productos o servicios de proveedores (AWS, Vercel, Postgres, Hono, …) y quieres una topología de stack, infraestructura o despliegue | stack |
| Límites, orden de llamadas, flujo de datos, ciclo de vida o cualquier estructura de un ADR | estructural (`archify` si se puede resolver; si no, Mermaid) |

---

## Ruta estructural (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` sigue esta secuencia cuando una decisión cambia la estructura:

1. Escribe primero el bloque Mermaid (siempre).
2. Carga `archify` como se describe arriba. Si no está disponible o falta Node.js ≥ 18, entrega solo Mermaid e informa del motivo.
3. Lee `$SKILL_DIR/SKILL.md`, el esquema correspondiente y un ejemplo; después escribe `<artifact-stem>.archify.json` según el significado de la topología Mermaid.
4. Ejecuta `validate` → reparar → `deliver` directamente con `$SKILL_DIR/bin/archify.mjs` y `ARCHIFY_UPDATE_CHECK_DISABLED=1` (así la habilidad no consulta en línea si hay actualizaciones):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Reparación acotada: se detiene cuando la especificación pasa, cuando se activa la regla de convergencia de archify, después de 3 intentos de reparación / 10 minutos (`/architecture`) o 2 intentos / 5 minutos (`/explain`), o cuando se repite el mismo diagnóstico. Las etiquetas semánticas nunca se eliminan solo para pasar.
6. Enlaza el HTML junto al artefacto Markdown; nunca lo incrustes.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

Solo para decisiones estructurales (límites, dependencias y flujo de datos). La salida se guarda junto al artefacto Markdown bajo `docs/decisions/` o `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Es opcional: se activa cuando lo pides en el prompt (`/explain 640 with archify`). El contrato del explicador (un único archivo autocontenido con temas basados en variables CSS) no permite incrustar un segundo documento HTML completo. Por eso el agente resuelve la habilidad upstream `archify` según `diagram-engine.md`, crea `{date}-{slug}.archify.html` (+ `.archify.json`) a partir del diagrama `flow` o `sequence` principal del explicador (con un límite de 2 intentos / 5 minutos) y lo enlaza con un ancla relativa sencilla. Que falte la habilidad o que falle el sidecar nunca bloquea el explicador.

---

## Pósteres de stack (`stack-diagram`) {#stack-posters-stack-diagram}

Cuando el diagrama es una topología de stack tecnológico o de infraestructura cuyos nodos son productos de proveedores (AWS, Vercel, Postgres, …) y pides logotipos, `/architecture` toma la **ruta stack**.

- Carga: como se describe arriba. Si la habilidad no se carga, el flujo de trabajo recurre a la ruta estructural y lo indica.
- Salida: `<artifact-stem>.stack.html` junto al artefacto Markdown, enlazado en la sección Diagrama como `Stack: …`. El bloque Mermaid sigue siendo la SSOT.
- Solo HTML. Las salidas PNG y draw.io del upstream y su comprobación de capturas de pantalla necesitan Playwright + Chromium; oma nunca los instala ni los ejecuta.
- La subida a la galería del upstream (`share.py`) se omite salvo que pidas publicar explícitamente.
- Límites: 2 intentos de build, 5 minutos en total; una ejecución limpia de `build.py` es el criterio de aceptación.

Escribe «archify» en el prompt para forzar la ruta estructural, o «stack-diagram» / «with logos» para forzar la ruta stack.

---

## Modos de fallo {#failure-modes}

| Situación | Resultado |
|---|---|
| La habilidad upstream no se puede resolver (sin conexión, falta `bunx`, falta Node/Python) | Se entrega Mermaid (o el HTML principal de `/explain`) y se informa del motivo de la omisión o del fallo |
| `validate` de `archify` nunca converge | Mermaid sigue siendo el diagrama entregado; el último `.archify.json` queda para una persona y los diagnósticos se informan literalmente |
| Falta Chrome para `visual-check` | Se informa como `skipped`, nunca como aprobado |
| `build.py` de `stack-diagram` falla después de 2 intentos o 5 minutos | Mermaid sigue siendo el diagrama entregado; la fuente HTML queda al lado y se informa del último error |

---

## Próximos pasos {#next-steps}

- [Explicador de código](./code-explainer.md): `/explain`, su sidecar opcional de archify y la ruta `Understand-Anything`
- [Flujo de trabajo `/architecture`](../core-concepts/workflows.md#architecture): ADR y revisiones que incluyen el bloque Mermaid
- upstream de archify: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- upstream de stack-diagram: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
