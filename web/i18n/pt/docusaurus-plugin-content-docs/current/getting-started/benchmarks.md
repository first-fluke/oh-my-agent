---
title: Benchmarks
description: Respostas certas, tempo e memória de oma-code, Serena e Gortex em 883 perguntas sobre código, além do teste de construção de MVP com 5 harnesses do Claude Code.
---

# Benchmarks

Cinco harnesses do Claude Code construíram o mesmo MVP de plataforma 3D criativa de aprendizagem infantil a partir do mesmo prompt bruto. Uma rubrica de 5 eixos pontua os resultados (funcional, especificação, visual, engenharia e eficiência).

**Isto é um teste, não um ranking.** A tabela tem uma build por harness, e uma nova build pode mudar todas as pontuações. Ainda não foi medido se o oh-my-agent dá resultados melhores que o Claude Code puro.

> Condições de execução: `claude-opus-4-6`, esforço `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth pelo CLI `claude` conectado à conta do usuário (sem `ANTHROPIC_API_KEY`).


---

## Harnesses comparados

| Harness | Mecanismo |
|---|---|
| `vanilla` | Claude Code sem plugin ou skill (baseline) |
| `oma` | `oh-my-agent` preparado a partir do código-fonte (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` via `--plugin-dir` |
| `ecc` | `everything-claude-code` instalado em `~/.claude/` |
| `superpowers` | `superpowers` via `--plugin-dir` |


---

## Pontuações

| Harness | **Total** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Economia de execução

| Harness | Turnos | Duração | Custo | Arquivos (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |


---

## Comparação da landing page

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

As comparações completas por tela (construtor de mundos, painel de IA, galeria e estado após salvar→recarregar) estão no [relatório de benchmarks do GitHub](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).


---

## Como os eixos são calculados

| Eixo | Peso | Sinais principais | Ferramentas |
|---|---|---|---|
| **Funcional** | 35 | saída do build, servidor de desenvolvimento inicia (HTTP 200 ≤45s), 5 verificações de jornada do usuário, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Spec** | 15 | 13 entregáveis explícitos do prompt, bônus por API real | Juiz LLM com extrator JSON balanceado por chaves |
| **Visual** | 20 | anti-patterns, UX adequada para crianças, consistência do sistema de design, acessibilidade | Juiz LLM sobre capturas de tela |
| **Engenharia** | 20 | amplitude do código, TS strict, tamanho máximo de arquivo + profundidade de pasta, marcadores de stub adiado, ausência de chaves codificadas | análise estática (jq + grep + find) |
| **Eficiência** | 10 | turnos até concluir, duração em tempo real, custo por arquivo | JSON de resultado de `claude -p` |

Os juízes de especificação e visual executam 3 vezes por harness via `judge-multi.sh`; as pontuações por item são calculadas pela média das rodadas. A implementação está em [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).


---

## Ressalvas

1. **Sobrescrita de prompt do superpowers**: foi necessária para o harness funcionar em modo não interativo (a skill de brainstorming `<HARD-GATE>` bloqueia execuções de uma única rodada). O resultado representa “o que o superpowers consegue fazer depois que o gate é contornado”, e não uma comparação perfeitamente equivalente.
2. **Média de vários juízes em spec + visual, jornada em uma única execução**: a avaliação da jornada exige um servidor de desenvolvimento ativo, por isso é executada uma única vez. Trate lacunas de jornada menores que aproximadamente 2 pontos como ruído. O tamanho da amostra é 1 build por harness e, no caso do oma, é a última de 4: elas marcaram 88.0, 75.5, 77.1 e 80.0 pontos e custaram $6.57, $8.19, $6.24 e $4.04. As skills do oma foram alteradas entre essas builds, e um degradê foi removido à mão do título principal antes da última avaliação (80.6).
3. **Normalização de custo**: o eixo de eficiência usa o custo por arquivo; o custo absoluto ($1.28–$4.04 na tabela) não aparece na pontuação.
4. **Os pontos de lint do oma foram dados sem verificação**: a build dele tem um script `next lint` sem configuração, então o lint nunca foi executado, e a avaliação dá os 5 pontos completos nesse caso. vanilla, ecc e superpowers receberam 0 porque o lint deles foi executado e falhou.


---

## Reproduzir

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

A narrativa completa por harness, as pontuações brutas e as capturas de tela são mantidas em [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md). Esse arquivo é gerado por `build-report.sh` a partir de cada `multiaxis/*.json`, portanto permanece sincronizado com os artefatos de pontuação mais recentes.

---

## Inteligência de código (`oma-code`) {#code-intelligence-oma-code}

Este é um teste separado. Em 27 de dezembro de 2026, três ferramentas responderam às mesmas 883 perguntas sobre nove repositórios públicos em TypeScript ou JavaScript, Python e Dart: `oma-code 0.3.1`, Serena 2.1.0 e Gortex 0.64.14. Nenhuma ferramenta havia recebido antes qualquer uma delas. Cada uma foi consultada uma vez, e vale a primeira resposta. Serena recebeu as perguntas de Python em duas configurações, uma vez cada, e vale a melhor.

### Respostas certas

| | Perguntas | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 223 de 265 |
| **Todas** | **883** | **874** | **869** | **677 de 853** |
| Certas, sem as 30 perguntas que o Gortex não oferece | | 98.9% | 98.4% | 79.4% |
| Certas, quando cada tipo pesa conforme a frequência com que agentes o pedem | | 99.2% | **99.97%** | 91.6% |
| Erradas, ou incompletas sem avisar | | 9 | **7** | 98 |

`oma-code` está à frente em TypeScript e JavaScript, em usos e definições, onde acerta tudo. Serena acerta tudo em Python e em Dart, e fica à frente quando cada tipo pesa na proporção em que agentes o pedem. Somando todos os tipos, os dois ficam tão próximos que a diferença pode ser acaso. De cada 100 chamadas deles, 89 buscam texto, e aí ambos acertam tudo. 4 pedem arquivos pelo nome e 4 pedem erros, e aí só o Serena acerta tudo. As nove respostas erradas do `oma-code` são oito listas de arquivos com alguns arquivos a mais e um erro que o compilador do projeto não reporta. `0.3.2` corrige as listas. `0.3.3` corrige esse erro, que vinha de uma configuração em outra pasta.

### Tempo e memória

A mediana para uma pergunta com tudo aquecido, e entre parênteses o tempo abaixo do qual ficam 95 de 100.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| Busca de texto | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| Arquivos por nome | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| Usos de um símbolo | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| Definição | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| Erros de um arquivo | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code` inicia um novo processo para cada pergunta, não tem índice e não mantém memória entre uma e outra. Os outros dois são servidores com índice. Em três outros repositórios, Serena deu a primeira resposta após 5 a 22 s e Gortex após 16 a 47 s sem nada preparado, enquanto `oma-code 0.3.0` levou 0.1 s. No fim, os servidores mantinham de 0.2 a 2.8 GB de memória.

### Nas mãos de um agente

Estas perguntas mostram se uma resposta está certa, não se um agente trabalha melhor com ela. Um pequeno teste em 27 de dezembro de 2026 observou isso: o Claude Code com Sonnet 5.6 fez três tarefas em três projetos públicos, duas vezes cada apenas com busca de texto, com `oma-code 0.3.1`, com Serena 2.1.0 e com Gortex 0.64.14. Todas as 24 execuções resolveram sua tarefa, então o teste não diz nada sobre qual ferramenta ajuda a resolver mais. Nenhuma ferramenta reduziu tampouco o preço do modelo. Esse preço vem de quanto texto o modelo lê e escreve durante uma tarefa, não da rapidez com que uma ferramenta responde. Com `oma-code`, esse preço foi 1.12 vezes o da busca de texto sozinha, com Serena 1.10 vezes e com Gortex 1.63 vezes. Para `oma-code` e Serena isso pode ser acaso. O Gortex quase nunca reportou um erro após uma mudança no computador Windows do teste, então seu número pode diferir em outro ambiente.

### O que não é justo ou não é certo

- Nós escrevemos as perguntas e corrigimos as respostas. As perguntas não foram publicadas porque versões futuras vão respondê-las de novo, então ninguém mais pode repetir este teste ainda.
- Serena e Gortex rodaram na melhor de várias configurações documentadas, com o índice pronto e com limites de tempo maiores do que um usuário tem. Em Python, Serena rodou em duas configurações: com Pyright acertou 297, com `ty` acertou 287. Os tipos de pergunta vêm de agentes que usavam Serena como ferramenta.
- As respostas certas para usos, definições e erros vêm dos mesmos motores usados pelas ferramentas. Pyright, `tsserver` e o servidor de análise do Dart, que o Serena executa, deram a primeira lista. TypeScript 7 e `ty`, que o `oma-code` traz dentro de si, conferiram a lista para TypeScript e Python. Onde divergiram, lemos o código.
- `oma-code` havia sido corrigido depois de um teste anterior do mesmo tipo. Só foram testadas as três linguagens que ele conhece. Os outros dois conhecem muitas outras e também editam, renomeiam e rastreiam chamadas.
- Os três não foram consultados em rodízio, e o computador estava ocupado com outras tarefas. Pequenas diferenças de tempo não significam nada.

Todos os tipos de pergunta, o teste anterior e as condições: [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark). O que o `oma-code` responde e como configurá-lo: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).
