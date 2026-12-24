---
title: Benchmarks
description: Cinco harnesses de Claude Code construyeron el mismo MVP de plataforma de aprendizaje 3D para niños a partir de un prompt idéntico. La prueba muestra cómo trabajan y cuánto cuestan, no cuál es mejor.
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
