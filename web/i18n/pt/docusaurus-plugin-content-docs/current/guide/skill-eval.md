---
title: "Avaliação da utilidade de skills"
sidebar_label: Avaliação de skills
description: Como escrever fixtures de tarefas de avaliação para oma skill eval, a convenção do diretório .agents/eval/, os tipos de verificador, os modos de execução mock/live e correções para erros comuns.
---

# Avaliação da utilidade de skills

`oma skill eval` mede como carregar uma skill altera os resultados das tarefas do agente; `oma skill audit` verifica se as descrições de duas skills são redundantes.

O design segue uma descoberta do SkillLens (arXiv:2605.23899): a utilidade de uma skill é independente da distinção da descrição. Uma skill distinta ainda pode ser inútil, e uma skill sobreposta ainda pode ajudar.

---

## Como funciona

Para cada fixture de tarefa, o comando executa dois braços:

1. **Braço de baseline** — o prompt da tarefa é enviado a um agente sem a skill.
2. **Braço de tratamento** — `SKILL.md` é colocado no início do prompt e a mesma tarefa é enviada. Os arquivos da skill ficam em uma pasta que o prompt informa.

Os dois braços podem abrir os arquivos da própria pasta. [`--against`](#compare-two-texts) acrescenta um terceiro braço com outro texto da skill.

Cada braço recebe uma pontuação (0 = falha, 1 = aprovação) pelo verificador da tarefa. A métrica principal é:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Uma skill passa quando `utilityLift ≥ 5%`, cada braço foi executado pelo menos duas vezes (`--trials`) e o intervalo de 95% do lift fica acima de zero. Se faltar uma dessas condições, ela recebe aviso; sem lift, falha. São necessárias pelo menos 5 tarefas pontuáveis para obter um veredicto.

---

## Início rápido {#a-minimal-working-fixture-set}

São necessárias cinco fixtures para um veredicto (`MIN_TASKS = 5`). Este é um conjunto mínimo para uma skill imaginária `oma-scholar`. Quatro usam o juiz padrão; `structured-output` usa um verificador `assert` determinístico.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Depois, execute:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

A execução live imprime uma prévia antes do dispatch. Com essas cinco fixtures, ela mostra dois braços por tarefa, mais duas chamadas do juiz por tarefa judge (o vendor depende da sua configuração):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Uma única execução por tarefa dá no máximo `[WARN]`. Acrescente `--trials 3` para um veredicto que possa passar.

Em seguida, leia o resultado conforme descrito em [Ler o relatório](#reading-the-report).

---

## Convenção `.agents/eval/<skill>/`

Coloque as fixtures de tarefas em `.agents/eval/<skill>/`. Esse caminho fica dentro de `.agents/`, mas fora do próprio diretório da skill, portanto sobrevive a `oma update` sem substituir avaliações escritas pelo usuário.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

Arquivos que começam com `_` são ignorados ao carregar fixtures de tarefas. O subdiretório `_rollouts/` guarda saídas registradas de execuções anteriores com `--live --record`.

---

## Esquema de uma fixture de tarefa

Cada fixture é um arquivo YAML com os campos a seguir:

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Campo | Obrigatório | Descrição |
|:------|:---------|:-----------|
| `id` | Sim | Identificador único desta tarefa (usado nos nomes de arquivo de rollouts e relatórios) |
| `skill` | Sim | Skill avaliada (corresponde ao nome do diretório pai) |
| `domain` | Sim | Rótulo de domínio usado para agrupamento e para selecionar tarefas vizinhas de transferência negativa |
| `prompt` | Sim | Prompt da tarefa enviado aos dois braços |
| `project` | Não | Pasta com um projeto pequeno que os dois braços alteram (consulte [command](#command)) |
| `replace_in_skill` | Não | Palavras da skill, cada uma com uma inventada que a substitui durante a execução. Para nomes que os modelos sabem de cor por causa de um repositório público: só um agente que leu a skill consegue dar o nome inventado. |
| `checker` | Não | Como pontuar a saída do braço. O padrão é `{ type: judge }` quando omitido. |
| `weight` | Sim | Peso relativo para a pontuação média ponderada (use `1`, salvo quando tarefas tiverem importâncias diferentes) |

### Tipos de verificador

#### judge (padrão) {#judge-default}

Um [juiz](../getting-started/glossary.md#judge) LLM avalia a saída do braço contra uma rubrica e retorna PASS ou FAIL. Esse é o padrão quando `checker` é omitido ou quando `checker.type` não está presente.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

O campo `rubric` é opcional; quando omitido, usa-se a rubrica padrão: "Does the answer correctly and completely satisfy the task prompt?"

Também é possível escrever a rubrica no nível superior por brevidade:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Importante:** no modo `--mock`, tarefas judge exigem um veredicto previamente registrado em `_rollouts/`. Se não houver veredicto registrado para uma tarefa, ela será excluída do relatório com um aviso. Execute `--live --record` para preencher os rollouts primeiro.

O mesmo vale para qualquer tipo de verificador quando faltar completamente um braço: a tarefa é excluída em vez de receber 0. Dados ausentes não são uma resposta falha; pontuá-los faria os dois braços valerem 0 e um lift zero aparecer como `decision: "fail"`. Exclusões que reduzem a contagem pontuada abaixo de `MIN_TASKS` aparecem como `coverage: "insufficient"`.

#### assert (opcional)

Verificação determinística por substring. Use para verificar contratos, formatos ou chamadas de ferramenta quando a saída esperada for exata.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Passa quando cada string em `expect_contains` está presente na saída do braço.

#### regex (opcional)

Correspondência determinística por regex. Use quando for necessário um padrão em vez de uma string exata.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Padrões com mais de 200 caracteres recebem 0 (barreira contra ReDoS). A saída é truncada para 10.000 caracteres antes da correspondência.

#### command (tarefas com um projeto) {#command}

Pontua trabalho em vez de uma resposta. O agente altera uma cópia de um projeto pequeno e, depois, um comando verifica o resultado. O código de saída 0 aprova.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

O agente pode editar arquivos e executar comandos na sua cópia. O Claude executa os comandos no seu [sandbox](https://code.claude.com/docs/en/sandboxing) (macOS, Linux e WSL2), e o Codex em `workspace-write`. Outras CLIs não conseguem executar essas tarefas. A verificação roda depois no seu computador, sem sandbox, e portanto executa código escrito pelo agente. Ela encontra a resposta do agente em `hidden/answer.md`.

Um verificador `judge` também funciona com um projeto. Nesse caso, o juiz vê também as alterações.

---

## Modos de execução

### --mock (padrão)

Reproduz rollouts registrados de `_rollouts/`. É totalmente determinístico e offline: nenhum LLM é chamado.

- Para verificadores `assert`/`regex`, as pontuações são calculadas a partir das strings de saída registradas.
- Para verificadores `judge`, reproduz o campo `score` registrado por `--live --record`.

Se uma tarefa judge não tiver uma pontuação registrada em `_rollouts/`, ela será excluída do relatório (com um aviso no console). Assim, o modo mock continua estritamente offline.

As gravações também são verificadas quanto à obsolescência antes do uso. Alterações nos arquivos da skill, nos prompts, nos contratos de tarefa/verificador, nas rubricas efetivas do juiz e nas revisões do protocolo do avaliador invalidam as entradas afetadas. Entradas sem proveniência também são descartadas, com um aviso que informa o arquivo e a quantidade. Quando isso deixa menos que `MIN_TASKS` tarefas pontuáveis, a execução informa `coverage: "insufficient"` em vez de um veredicto.

Seguro para CI.

```bash
oma skill eval --skill oma-scholar
```

### --live

Envia cada braço, em modo somente leitura, para a CLI do papel de agente `eval` (consulte [Escolher o modelo de avaliação](#choose-the-evaluation-model)). Em um [projeto](#command), um braço também pode alterar arquivos. Cada braço de tarefa é executado em seu próprio workspace temporário, de modo que os arquivos produzidos por um braço não afetam outro. Falhas de processo, envelopes de erro de API e falhas do juiz excluem essa tentativa da tarefa da pontuação e da gravação, em todos os braços; a saída parcial é um dado de diagnóstico.

Antes do dispatch, o comando imprime uma prévia de custo com a quantidade de tarefas, dispatches de braços, dispatches do juiz, além do vendor e do modelo resolvidos. Confirme com `y` ou ignore com `--yes`.

Os outros controles são úteis no CI e em investigações de cobertura:

| Opção | Efeito |
| --- | --- |
| `--against <path>` | Executa também outro texto da skill e o compara com o instalado (consulte [Comparar dois textos](#compare-two-texts)). |
| `--task-dir <path>` | Avalia fixtures de um diretório diferente de `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Limita a quantidade de fixtures em uma execução live delimitada. |
| `--trials <n>` | Repete cada braço `n` vezes (1-10). O braço iniciado primeiro alterna entre as tentativas, as pontuações de cada tarefa são calculadas pela média e o relatório passa a incluir a variância dentro da tarefa. As tarefas vizinhas de `--neg-transfer` são executadas uma única vez. Um `pass` exige pelo menos 2. |
| `--neg-transfer` | Mede a skill candidata em tarefas do mesmo domínio que pertencem a outras skills; desativado por padrão. |
| `--routing` | Mede a ativação: para cada tarefa, pergunta qual skill instalada seria carregada, com base no `description` de cada skill. O modo live realiza a medição (um dispatch extra por tarefa); o mock reproduz uma gravação de roteamento feita sob o mesmo catálogo. |
| `--require-coverage` | Sai com código diferente de zero quando restarem menos de cinco tarefas emparelhadas pontuáveis ou quando uma verificação de transferência negativa solicitada estiver incompleta. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Escolher o modelo de avaliação {#choose-the-evaluation-model}

Os braços de tarefa, os juízes e as sondagens de roteamento resolvem o papel de agente `eval`. Fixe-o em `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Sem `agents.eval`, o papel `eval` segue o `model_preset` ativo, ou `agents.default.cli` com `model_preset: auto`. Somente o perfil protegido do Claude oferece `isolation: enforced` (consulte [Isolamento da skill](#skill-isolation-keeping-the-baseline-honest)).

#### Comparar dois textos {#compare-two-texts}

`--against <path>` executa cada tarefa uma terceira vez com outro texto da skill: um arquivo no lugar de `SKILL.md`, ou uma pasta com seu próprio `SKILL.md` e seus arquivos. Requer `--live` e `--skill`. O relatório mostra então o que cada texto alcançou e quanto custou:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Tarefas de vários domínios ganham uma coluna por domínio. O relatório não escolhe um texto: um intervalo que contém zero significa que essas tarefas não mostram diferença. `No room left` significa que todas as tarefas passam com a skill. Um texto melhor não consegue se destacar ali, então adicione tarefas mais difíceis.

#### Medir um workflow {#measure-a-workflow}

`--skill` também aceita o nome de um workflow, por exemplo `review`. As tarefas ficam em `.agents/eval/<workflow>/`. O braço de tratamento recebe o texto do workflow e uma cópia de todas as skills, workflows e papéis instalados. O braço de baseline é um único agente sem eles.

Em um [projeto](#command), o workflow também pode iniciar os papéis de `.agents/agents/`, todos no modelo que você mede. Isso requer um modelo Claude e `oma` no `PATH`.

Aqui `--against` aceita um arquivo, não uma pasta. `--routing` não se aplica, porque um workflow é iniciado pelo nome.

#### Medição de transferência negativa

Com `--neg-transfer`, cada tarefa vizinha selecionada é executada duas vezes: um baseline novo, sem o candidato, e depois um tratamento com o corpo candidato exato injetado. As vizinhas são as tarefas de outras skills no mesmo `domain`, exceto as que precisam de um `project` ou de `replace_in_skill`. Quando nenhuma outra skill compartilha o domínio, usa-se em seu lugar uma amostra delimitada entre domínios (até seis tarefas, distribuídas entre as outras skills) e `negativeTransferCoverage.scope` informa `cross-domain`; a interferência de um corpo injetado não se limita ao próprio domínio, e um domínio único não deve inviabilizar a verificação. Os dois braços usam o mesmo avaliador e workspaces separados. O delta é a pontuação do tratamento menos a do baseline; um valor negativo significa que o candidato prejudicou aquela tarefa vizinha. A prévia live inclui esses dispatches extras de braço e do juiz. `--max-tasks` também limita a amostra de vizinhas, com um aviso quando tarefas são omitidas.

Use `--live --neg-transfer --record` para salvar comparações específicas do candidato em `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. A reprodução mock exige correspondência da identidade do candidato, do hash do corpo e do hash completo de tarefa/verificador, além de um ID de comparação compartilhado pelos dois braços. As gravações de avaliação comuns de uma tarefa vizinha não podem substituir esta medição.

Cada entrada de `negativeTransfer` carrega `trials` (as comparações emparelhadas por trás de `delta`). `oma skill eval --neg-transfer` reporta a comparação única. O relatório inclui `negativeTransferCoverage` com `status`, `expected` e `scored`. O status é `not-requested` quando a flag está ausente, `measured` quando toda tarefa vizinha selecionada tem um resultado emparelhado válido e a amostra não está vazia, e `insufficient` para zero vizinhas ou qualquer comparação ausente. Um array `negativeTransfer` vazio, portanto, não estabelece a ausência de regressões. O `ok` do JSON é falso quando a cobertura de transferência negativa solicitada é insuficiente.

#### Isolamento da skill (mantendo o baseline honesto) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` só é significativo se o **braço de baseline executar sem a skill-alvo**. O problema é que um agente enviado automaticamente carrega todas as skills instaladas em seu runtime; um baseline ingênuo ainda carregaria a skill que deveria ser medida *sem* ela, contaminando a comparação (baseline ≈ tratamento, lift ≈ 0).

Para evitar isso, `--live` executa **os dois braços em workspaces temporários separados**. O perfil protegido do Claude desativa a descoberta automática de skills/instruções, e suas ferramentas de arquivo não abrem nada fora da pasta da execução. O tratamento recebe a skill-alvo **somente** por meio do `SKILL.md` injetado e dos arquivos copiados ao lado dele. Perfis exploratórios usam um diretório de skills filtrado, sem a skill-alvo, mas isso, por si só, não comprova o isolamento.

Um diretório de trabalho limpo oculta a descoberta de skills locais do projeto, mas o isolamento em runtime também depende do perfil do vendor. O relatório declara o nível verificado por meio de `isolation`:

| Status | Significado |
|---|---|
| `enforced` | Claude protegido com um ID de skill-alvo válido e sem cópia em HOME. |
| `best-effort` | Um runtime sem perfil de texto protegido, um ID de skill-alvo inválido ou uma cópia em HOME no Claude; o isolamento não é verificado. |
| `unavailable` | **hermes**, que lê as próprias skills no HOME (`~/.hermes/skills/oma`); um cwd limpo não consegue ocultá-las. Um aviso é impresso e o resultado é marcado com baixa confiança. |
| n/a | Modo mock: não há dispatch live. |

Outros perfis de runtime continuam disponíveis para avaliação exploratória. O vendor da avaliação segue o papel de agente `eval`. O Codex é executado como `codex exec` em seu sandbox somente leitura, com seu login, modelo e provider. Ele ainda carrega instruções e skills de HOME, portanto seu status é `best-effort`.

Os juízes são executados em diretórios temporários novos, com a AgentMemory desativado. Eles usam o mesmo transporte dos braços de avaliação. A configuração de vendor do juiz é fixa durante a execução.

### --live --record

Executa braços live e grava as saídas capturadas (incluindo veredictos do juiz para tarefas com verificador judge) em `_rollouts/<hash>.json`. O nome do arquivo é um hash SHA-256 determinístico do conjunto de IDs de tarefas, não baseado em data nem aleatoriedade.

Use isso para preparar execuções `--mock` na sua máquina, para que repetições permaneçam offline.

Cada entrada carrega proveniência para que uma reprodução posterior possa verificar se ainda se aplica:

| Campo | Registrado em | Comparado com |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | o SKILL.md e os arquivos ao lado dele |
| `promptHash` | os dois braços | o `prompt` atual da fixture |
| `taskHash` | os dois braços | a tarefa completa, o verificador efetivo ou a rubrica padrão do juiz e `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | os dois braços | a CLI e o modelo do papel `eval`; uma diferença é avisada, mas a entrada continua válida |
| `trial` | os dois braços (`--trials` > 1) | emparelha o baseline e o tratamento de uma mesma tentativa; ausente quando há uma única tentativa |
| `judgeResponse` | tarefas judge | o texto do veredicto do juiz, desempacotado (com tamanho limitado), mantido para que um `score` armazenado possa ser auditado |

As saídas dos braços são registradas como o texto da resposta. Quando uma CLI de vendor retorna um envelope de resultado em JSON, o campo `result` é armazenado e pontuado; os metadados do envelope nunca são avaliados pelos verificadores `assert`/`regex` nem lidos pelo parser do juiz.

O braço de baseline não recebe a skill, portanto editar apenas SKILL.md não invalida a respectiva gravação. Alterações no contrato da tarefa ou do avaliador invalidam os dois braços. A gravação live executa os dois braços novamente.

As gravações anteriores à proveniência completa de tarefa/avaliador precisam ser regeneradas com `--live --record` (e `--neg-transfer` para as comparações de tarefas vizinhas); acrescentar novos hashes a pontuações antigas não permite verificá-las. Mantenha `SKILL_EVAL_PROTOCOL_REVISION` incrementando-o quando o comportamento do pontuador, os prompts e a análise de veredicto do juiz ou outro comportamento implícito do avaliador mudar.

:::caution `_rollouts/` é somente local — não faça commit
Uma gravação só é reproduzida para os arquivos exatos da skill a partir dos quais foi criada. Edite uma skill e suas gravações de tratamento serão descartadas na próxima execução `--mock`; um arquivo gravado em Git ficaria obsoleto na próxima alteração do SKILL.md e emitiria avisos para todas as pessoas que o baixassem. O diretório é ignorado pelo Git; grave localmente.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

Depois de uma execução live bem-sucedida, o relatório inclui as contagens de baseline e tratamento, `utilityLift`, `coverage: "ok"`, o estado de isolamento e uma decisão pass/warn/fail. Uma execução mock posterior reutiliza somente gravações cujos prompts de tarefa e arquivos da skill de tratamento ainda correspondam.

---

### Concorrência e timeouts de dispatch

Braços live, braços de tarefas vizinhas, chamadas do juiz e sondas de roteamento compartilham um único pool de `OMA_SKILL_EVAL_CONCURRENCY` subprocessos (padrão 4, no máximo 16). Os dois braços de uma tentativa começam um logo após o outro, em diretórios separados, com o braço iniciado primeiro alternando entre as tentativas, e os resultados mantêm a ordem das tarefas, de modo que as gravações e as pontuações são as mesmas de uma execução serial. Defina a variável como 1 para serializar.

Os braços live e as chamadas do juiz são encerrados após `OMA_SKILL_EVAL_TIMEOUT_MS` (padrão 180000). Um dispatch que excede o tempo limite é tentado novamente uma vez antes de a tentativa ser excluída do relatório, porque uma resposta lenta é uma falha de transporte, não uma resposta; um segundo timeout exclui a tentativa. Aumente o limite para fixtures que legitimamente precisam de respostas longas. Uma execução em um projeto recebe 900000, com um workflow 3600000, e nenhuma segunda chance, porque a primeira já alterou o projeto.

## Roteamento: a skill é selecionada?

O lift de utilidade mede o que o corpo faz depois de carregado. Os vendors decidem se carregam uma skill com base no `description` do frontmatter dela, portanto um corpo melhor que nunca é selecionado não é uma melhoria. `--routing` envia o prompt de cada tarefa, junto com o nome e a descrição de cada skill instalada, ao mesmo modelo protegido e pede a única skill que ele carregaria (ou `NONE`). Quando a skill escolhida é a alvo, há uma ativação; quando é outra skill, um roteamento incorreto; `NONE` é uma falha de ativação.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

O relatório JSON traz `routing` com `status`, contagens, `activationRate`, `misroutedTo` e `catalogSize`; cada finding traz `routing: target | other | none | unparsed`. Com `--record`, as escolhas são salvas em `_rollouts/<hash>.routing.json`, junto com um hash do catálogo. Um `--mock --routing` posterior as reproduz somente enquanto todas as descrições e tarefas permanecerem inalteradas; caso contrário, `status` é `stale` e nada é contado.

Isso mede a descrição em relação ao catálogo por meio do transporte protegido. Não exercita o mecanismo próprio de descoberta do vendor, que o perfil protegido desativa deliberadamente, e não mede se o procedimento da skill carregada é seguido; isso continua sendo a medição de utilidade.

---

## Ler o relatório {#reading-the-report}

**Saída de texto:**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**Saída JSON** (com `--json`):

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` lista cada texto com suas aprovações e execuções (também por domínio), seu tamanho em tokens (de quatro bytes) e o custo e o tempo médios de uma execução. Com `--against`, `draft` traz a diferença ponderada em relação ao texto instalado e seu intervalo de 95%.

`models` informa a CLI e o modelo dos braços pontuados: o modelo que o vendor reportou ou, na falta dele, o configurado.

`usage` soma o que o vendor reportou para os braços pontuados e, separadamente, para as respectivas chamadas do juiz: contagem de dispatches, tokens de entrada e de saída (incluindo leituras e gravações de cache) e custo em USD. `status` é `actual` quando todo dispatch reportou uso, `partial` quando alguns não reportaram e `unknown` quando nenhum reportou (um transporte somente de texto, como o Codex, não reporta nada). Os rollouts registrados carregam `usage` e `judgeUsage` por entrada, de modo que uma reprodução mock informa o custo da gravação que reutiliza, e não zero.

`repeatability` separa a variação entre tarefas da variação entre repetições. `liftCi95` é um intervalo t emparelhado de 95% sobre os lifts por tarefa, ponderado como o próprio lift (null com menos de duas tarefas pontuadas). Com `--trials` igual a dois ou mais, `withinTaskStdDev` é o desvio-padrão médio por tarefa do lift por tentativa, e `status` é `stable` somente quando o intervalo exclui o zero no mesmo lado do lift; caso contrário, é `unstable`. Uma execução de tentativa única reporta `single-trial`: ela pode mostrar lift, mas não pode mostrar que o lift se repete. Só um lift `stable` pode dar `pass`; qualquer outro dá no máximo `warn`.

`ok` é `true` somente quando `coverage === "ok"`, `decision === "pass"` e qualquer verificação de transferência negativa solicitada tem cobertura suficiente. O campo `isolation` informa se o braço de baseline realmente executou sem a skill-alvo (consulte [Isolamento da skill](#skill-isolation-keeping-the-baseline-honest)); `isolation` é `"n/a"` no modo `--mock`.

---

## Integração CI

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Códigos de saída:
- `0` — aprovação ou aviso
- `1` — falha ou cobertura insuficiente de tarefas/transferência negativa com `--require-coverage`

---

## Escolher o modo live ou mock

Use `--live` com verificadores judge para medir a utilidade real em tarefas abertas. Use `--mock` para reproduzir offline veredictos do juiz registrados anteriormente ou executar verificações determinísticas de contrato `assert`/`regex`.

O determinismo do mock é preservado gravando o veredicto binário do juiz (PASS/FAIL) na entrada do rollout durante `--live --record` e reproduzindo essa pontuação registrada em execuções `--mock` posteriores: não há uma nova chamada ao LLM.

**Saída de dados:** durante `--live`, o dispatch do juiz envia a saída do braço candidato ao vendor configurado para avaliação. Um aviso único é impresso no início de cada execução live.

Se uma execução mock informar cobertura insuficiente, inspecione o aviso em busca de entradas `_rollouts` descartadas ou ausentes e execute uma gravação live depois de corrigir a fixture ou a skill.

---

## Publicar tarefas de avaliação com uma skill

Skills podem incluir um conjunto de tarefas de avaliação colocando fixtures em `.agents/eval/<skill>/`. Esses são arquivos escritos pelo usuário fora do diretório da skill, portanto sobrevivem a `oma update`. Ao criar uma nova skill com `oma-skill-creation`, adicione um conjunto correspondente de fixtures em `eval/` para oferecer às futuras pessoas autoras uma forma de verificar o efeito da skill. Consulte `.agents/skills/oma-skill-creation/SKILL.md` para o fluxo de autoria de skills.

---

## Solução de problemas {#troubleshooting}

Estas mensagens vêm de `oma skill eval`.

| Mensagem ou sintoma | Causa | Correção |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | Falta em uma fixture `id`, `skill`, `domain`, `prompt` ou um `weight` numérico. Ou `checker.type` não é `judge`, `assert`, `regex` nem `command`, ou falta `expect_contains` ou `pattern`. | Adicione ou corrija o campo, por exemplo `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | A skill não contém mais essas palavras. | Corrija `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | O papel `eval` aponta para uma CLI que não mantém o agente na própria pasta. | Defina `agents.eval` como um modelo Claude ou Codex. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Um processo, uma chamada de API, um juiz ou uma verificação falhou. | Leia o motivo. As outras tentativas da tarefa continuam valendo. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | O corpo da skill, o prompt, o verificador ou o protocolo do avaliador mudou desde a gravação. | Execute `--live --record` novamente. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Menos de cinco tarefas foram pontuadas depois das omissões e exclusões. | Corrija os avisos impressos acima dela e grave novamente. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | O papel `eval` resolve para um vendor sem perfil protegido. | Defina `agents.eval` como um modelo Claude (consulte [Escolher o modelo de avaliação](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Uma chamada de braço ou do juiz excedeu `OMA_SKILL_EVAL_TIMEOUT_MS`. | Aumente `OMA_SKILL_EVAL_TIMEOUT_MS` para fixtures que precisam de respostas longas. |
| `[oma skill eval] recorded with <modelo>; the eval role now runs <modelo>.` | `agents.eval` ou o preset mudou depois da gravação. | Execute `--live --record` novamente antes de comparar pontuações. |
| `Choose either --live or --mock` | As duas flags foram passadas. | Passe apenas uma delas. |
