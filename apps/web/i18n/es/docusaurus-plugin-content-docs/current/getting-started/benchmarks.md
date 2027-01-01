---
title: Benchmarks
description: Respuestas correctas, tiempo y memoria de oma-code, Serena y Gortex en 883 preguntas sobre código, y la prueba de construcción de MVP con 5 harnesses de Claude Code.
---

# Benchmarks

Cinco harnesses de Claude Code construyeron el mismo MVP de plataforma de aprendizaje creativo 3D para niños a partir de un prompt crudo idéntico. Una rúbrica de 5 ejes puntúa los resultados (funcional, especificación, visual, ingeniería, eficiencia).

**Esto es una prueba, no una clasificación.** La tabla contiene una build por harness, y una build nueva puede cambiar todas las puntuaciones. Todavía no se ha medido si oh-my-agent da mejores resultados que Claude Code puro.

> Condiciones de ejecución: `claude-opus-4-6`, esfuerzo `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth mediante el CLI `claude` con sesión iniciada del usuario (sin `ANTHROPIC_API_KEY`).


---

## Harnesses comparados

| Harness | Mecanismo |
|---|---|
| `vanilla` | Claude Code puro, sin plugin/habilidad (línea base) |
| `oma` | `oh-my-agent` sembrado desde la fuente (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` vía `--plugin-dir` |
| `ecc` | `everything-claude-code` instalado en `~/.claude/` |
| `superpowers` | `superpowers` vía `--plugin-dir` |


---

## Puntuaciones

| Harness | **Total** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Economía de la ejecución

| Harness | Turnos | Duración | Costo | Archivos (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## Comparativa de la landing page

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Las comparaciones completas pantalla por pantalla (world builder, panel de IA, galería, estado save→reload) están disponibles en el [reporte de benchmark de GitHub](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).


---

## Cómo se calculan los ejes

| Eje | Peso | Señales clave | Herramientas |
|---|---|---|---|
| **Funcional** | 35 | salida del build, arranque del dev-server (HTTP 200 ≤45s), 5 verificaciones de user-journey, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Especificación** | 15 | 13 entregables explícitos del prompt, bonus por API real | juez LLM con extractor JSON con llaves balanceadas |
| **Visual** | 20 | anti-patrones, UX amigable para niños, consistencia del design system, accesibilidad | juez LLM sobre capturas de pantalla |
| **Ingeniería** | 20 | amplitud del código, TS strict, tamaño máximo de archivo + profundidad de carpetas, marcadores deferred-stub, sin claves hardcoded | análisis estático (jq + grep + find) |
| **Eficiencia** | 10 | turnos para completar, duración wall-clock, costo por archivo | JSON de resultado de `claude -p` |

Los jueces de especificación y visual se ejecutan 3 veces por harness vía `judge-multi.sh` y los puntajes por ítem se promedian a través de las rondas. La implementación reside en [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).


---

## Advertencias

1. **Override del prompt de superpowers** — necesario para que el harness funcione en modo no interactivo (su habilidad de brainstorming `<HARD-GATE>` bloquea las ejecuciones single-shot). El resultado refleja "lo que superpowers puede hacer una vez que se omite el gate", no una comparación pura entre iguales.
2. **Promedio multi-juez en spec + visual, journey de una sola ejecución** — la evaluación del journey requiere un dev server activo, por lo que se mantiene en una sola ejecución. Trata las diferencias de journey por debajo de ~2 puntos como ruido. El tamaño de la muestra es 1 build por harness, y en el caso de oma es la última de 4: obtuvieron 88.0, 75.5, 77.1 y 80.0 puntos y costaron $6.57, $8.19, $6.24 y $4.04. Entre esas builds se cambiaron las habilidades de oma, y antes de la última puntuación (80.6) se quitó a mano un degradado del título principal.
3. **Normalización del costo** — el eje de eficiencia usa costo por archivo; el costo absoluto ($1.28–$4.04 en la tabla) no se refleja en el puntaje.
4. **Los puntos de lint de oma se dieron sin comprobación** — su build tiene un script `next lint` sin configuración, así que el lint nunca se ejecutó, y en ese caso la evaluación da los 5 puntos completos. vanilla, ecc y superpowers recibieron 0 porque su lint se ejecutó y falló.


---

## Reproducir

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

La narrativa completa por harness, los puntajes brutos y las capturas de pantalla se mantienen en [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md) — ese archivo es generado por `build-report.sh` a partir de los `multiaxis/*.json` de cada ejecución, por lo que siempre está sincronizado con los artefactos de puntuación más recientes.

---

## Inteligencia de código (`oma-code`) {#code-intelligence-oma-code}

Esta es una prueba aparte. El 27 de diciembre de 2026 tres herramientas respondieron a las mismas 883 preguntas sobre nueve repositorios públicos en TypeScript o JavaScript, Python y Dart: `oma-code 0.3.1`, Serena 2.1.0 y Gortex 0.64.14. A ninguna herramienta se le había hecho antes ninguna de esas preguntas. Cada una respondió una sola vez y cuenta su primera respuesta. A Serena se le hicieron las preguntas de Python en dos configuraciones, una vez en cada una, y cuenta la mejor.

### Respuestas correctas

| | Preguntas | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 de 265 |
| **Total** | **883** | **874** | **869** | **677 de 853** |
| Correctas, sin las 30 preguntas que Gortex no ofrece | | 98.9% | 98.4% | 79.4% |
| Correctas, cuando cada tipo pesa lo mismo que las veces que los agentes lo piden | | 99.2% | **99.97%** | 91.6% |
| Incorrectas, o incompletas sin avisarlo | | 9 | **7** | 98 |

`oma-code` va por delante en TypeScript y JavaScript, en usos y definiciones, donde acierta todo. Serena acierta todo en Python y en Dart, y va por delante cuando cada tipo pesa según la frecuencia con que lo piden los agentes. En el conjunto de todos los tipos ambas están tan cerca que la diferencia puede ser azar. De cada 100 llamadas suyas, 89 buscan texto, y ahí las dos aciertan todo. 4 piden archivos por nombre y 4 piden errores, y ahí solo Serena acierta todo. Las nueve respuestas incorrectas de `oma-code` son ocho listas de archivos con algunos archivos de más y un error que el compilador del proyecto no reporta. `0.3.2` corrige las listas. `0.3.3` corrige ese error, que provenía de una configuración en otra carpeta.

### Tiempo y memoria

La mediana para una pregunta cuando todo está caliente, y entre paréntesis el valor por debajo del cual quedan 95 de cada 100.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Búsqueda de texto | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Archivos por nombre | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Usos de un símbolo | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Definición | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Errores de un archivo | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` inicia un proceso nuevo para cada pregunta, no tiene índice y no retiene memoria entre consultas. Las otras dos son servidores con índice. En otros tres repositorios Serena dio su primera respuesta tras 5 a 22 s y Gortex tras 16 a 47 s cuando no había nada preparado, mientras que `oma-code 0.3.0` tardó 0.1 s. Al final los servidores ocupaban entre 0.2 y 2.8 GB de memoria.

### En manos de un agente

Estas preguntas muestran si una respuesta es correcta, no si un agente trabaja mejor con ella. Una pequeña prueba el 27 de diciembre de 2026 miró eso: Claude Code con Sonnet 5.6 hizo tres tareas en tres proyectos públicos, dos veces cada una solo con búsqueda de texto, con `oma-code 0.3.1`, con Serena 2.1.0 y con Gortex 0.64.14. Las 24 ejecuciones resolvieron su tarea, así que la prueba no dice nada sobre qué herramienta ayuda a resolver más. Ninguna herramienta redujo tampoco el precio del modelo. Ese precio depende de cuánto texto lee y escribe el modelo durante una tarea, no de lo rápido que responda una herramienta. Con `oma-code` fue 1.12 veces el de la búsqueda de texto sola, con Serena 1.10 veces y con Gortex 1.63 veces. Para `oma-code` y Serena esto puede ser azar. Gortex casi nunca reportó un error tras un cambio en el ordenador Windows de la prueba, así que su cifra puede variar en otro entorno.

### Qué no es justo o no es seguro

- Nosotros escribimos las preguntas y corregimos las respuestas. Las preguntas no se publican porque se volverán a hacer a versiones futuras, así que nadie más puede repetir todavía esta prueba.
- Serena y Gortex corrieron en la mejor de varias configuraciones documentadas, con su índice listo y con límites de tiempo más amplios que los de un usuario. En Python, Serena se probó en dos configuraciones: con Pyright tuvo 297 aciertos y con `ty` 287. Los tipos de pregunta proceden de agentes que usaban Serena como herramienta.
- Las respuestas correctas de usos, definiciones y errores salen de los mismos motores que usan las herramientas. Pyright, `tsserver` y el servidor de análisis de Dart, que ejecuta Serena, dieron la primera lista. TypeScript 7 y `ty`, que lleva `oma-code` dentro, la comprobaron para TypeScript y Python. Donde diferían, leímos el código.
- `oma-code` se había corregido tras una prueba anterior del mismo tipo. Solo se preguntaron los tres lenguajes que conoce. Las otras dos herramientas conocen muchos más y además editan, renombran y trazan llamadas.
- Las tres no se consultaron por turnos y el equipo estaba ocupado con otras tareas. Las diferencias pequeñas de tiempo no significan nada.

Todos los tipos de pregunta, la prueba anterior y las condiciones: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). Qué responde `oma-code` y cómo configurarlo: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
