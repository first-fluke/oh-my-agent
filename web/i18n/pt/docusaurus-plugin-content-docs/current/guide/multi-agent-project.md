---
title: "Guia: Projetos Multi-Agente"
sidebar_label: Projetos Multi-Agente
description: Guia completo para coordenar agentes de vários domínios entre frontend, backend, banco de dados, mobile e QA, do planejamento ao merge.
---

# Guia: Projetos Multi-Agente

## Quando usar coordenação multi-agente

Use a coordenação multiagente quando uma funcionalidade abrange vários domínios, como uma API de backend, uma UI de frontend, um schema de banco de dados, um cliente mobile ou uma revisão de QA, e esses domínios podem avançar em paralelo sem alterar os mesmos arquivos.

A coordenação multi-agente é a escolha certa quando:

- A tarefa envolve 2 ou mais domínios (frontend, backend, mobile, db, QA, debug, pm).
- Existem contratos de API entre domínios (por exemplo, um endpoint REST consumido pela web e pelo mobile).
- Você quer execução paralela para reduzir o tempo de parede.
- Precisa de revisão QA após a implementação em todos os domínios.

Se sua tarefa couber inteiramente em um domínio, use diretamente o agente específico.

---

## A sequência completa: /plan a /review

O workflow multi-agente recomendado tem quatro etapas.

```mermaid
flowchart LR
  plan["/plan"] --> planFile["plan-{sessionId}.json"]
  planFile -->|"loaded by"| work["/work"]
  work -.->|"no usable plan"| plan
  work --> spawn["Agents per priority tier (Orca workers, native subagents, or oma agent spawn)"]
  spawn --> review["/review (QA)"]
```

### Etapa 1: /plan para requisitos e decomposição da tarefa

O workflow `/plan` executa inline (sem iniciar subagentes) e produz um plano estruturado.

```text
/plan
```

**O que acontece:**

1. **Coletar requisitos:** O agente PM pergunta sobre usuários-alvo, funcionalidades principais, restrições e destinos de deploy.
2. **Analisar viabilidade técnica:** Usa o provider de inteligência de código configurado para examinar o codebase existente em busca de código reutilizável e padrões de arquitetura.
3. **Definir contratos de API:** Projeta contratos de endpoint (método, caminho, schemas de request/response, auth, respostas de erro) e os salva em `.agents/results/api-contracts/` (artefatos da execução), promovendo especificações duráveis para `docs/plans/contracts/` quando forem commitadas.
4. **Decompor em tarefas:** Divide o projeto em tarefas acionáveis, cada uma com agente atribuído, título, critérios de aceitação, tier de prioridade (o 1 é executado primeiro) e dependências.
5. **Mostrar o plano:** Apresenta tarefas, agentes, ordem e critérios de conclusão e depois continua. Só pergunta quando falta uma decisão ou uma autorização.
6. **Salvar o plano:** Escreve o plano em `.agents/results/plan-{sessionId}.json` e, para trabalho Médio e Complexo, um tracker em `docs/plans/work/`.

A saída `.agents/results/plan-{sessionId}.json` é a entrada de `/work`.

### Etapa 2: /work para execução

```text
/work
```

1. Carrega `.agents/results/plan-{sessionId}.json`, ou outro plano que você indicou ou que tem o objetivo desta solicitação, e informa qual. Quando não existe um plano utilizável, cria um via `/plan` com o mesmo ID de sessão; você vê esse plano antes de qualquer agente começar.
2. Define o [ID da sessão](#session-id-strategy) da execução.
3. Seleciona as referências de skills de que cada tarefa precisa e registra as tarefas: em `task-board-{sessionId}.md` no diretório de memória, ou como tarefas do Orca com dependências dentro de uma sessão do Orca. As referências selecionadas são notas do coordenador; o launcher não as impõe.
4. Despacha agentes por nível de prioridade (primeiro o nível 1, depois o nível 2, e assim por diante), com as tarefas do mesmo nível em paralelo. Cada agente recebe a descrição da tarefa, os contratos de API, o contexto e as referências selecionadas. Dentro do Orca todo agente é um worker do Orca; fora dele é um subagente nativo quando o vendor coincide, e `oma agent spawn` caso contrário.
5. Aguarda a mensagem de que um agente terminou. Dentro do Orca o coordenador encerra seu turno e o Orca o acorda quando um worker reporta ou faz uma pergunta. Somente quando o host não envia mensagens, consulta `oma agent status` em intervalos crescentes.
6. Verifica cada tarefa concluída: seu recibo com as verificações obrigatórias do plano, `oma verify agent` para escopo, segredos e verificações do papel, e os contratos de API. Depois mescla o trabalho das worktrees separadas com `oma run merge`, para o que consulta você uma vez antes da primeira worktree, e um agente de QA revisa o resultado mesclado (OWASP Top 10, desempenho, acessibilidade, qualidade de código). `WARNING` significa apenas achados MEDIUM e conta como aprovado.
7. Devolve os achados CRITICAL e HIGH ao responsável pelo código. Uma tarefa tem 3 tentativas no total, contando a original, as novas tentativas e as hipóteses de exploração, e uma mudança tem 2 rodadas de revisão. Se a causa é desconhecida, um **Exploration Loop** testa duas abordagens lado a lado e mantém a melhor. Ao atingir um limite, a tarefa é reportada como `partial` ou `failed`.
8. Coleta todos os arquivos `result-{agentId}-{taskId}-{runId}-{sessionId}.md` e compila um relatório final.

`/work` é persistente: a sessão é mandada de volta ao trabalho quando tenta parar cedo, até a execução terminar ou você dizer "workflow done". Veja [Dentro do Orca](../core-concepts/parallel-execution.md#inside-orca) para saber o que muda quando a sessão roda no Orca.

### Etapa 3: agent spawn para gerenciamento de agentes no nível da CLI

O comando `agent spawn` é o mecanismo de baixo nível usado internamente pelos workflows. Você também pode usá-lo diretamente:

```bash
oma agent spawn backend "Implement user auth API with JWT" 20260324-143000 -w ./api
```

**Todas as flags** (`oma agent spawn --help`):

| Flag | Descrição |
|:-----|:-----------|
| `--vendor <vendor>` | Substituição do vendor da CLI (antigravity/claude/codex/cursor/opencode/qwen/grok/pi). Substitui a resolução do modelo para esta criação. |
| `-w, --workspace <path>` | Diretório de trabalho do agente. Se omitido ou `.`, a primeira pasta usual do papel que existir, como `apps/web`; se não houver nenhuma, o diretório atual. |
| `--task-id <id>` | Vincula a criação a uma tarefa do plano da sessão; usa o ID do agente por padrão. |
| `--isolation worktree` | Cria um worktree Git para a criação; o padrão é não adicionar isolamento. |
| `--read-only` | Para um revisor: o agente não altera nenhum arquivo, e a resposta dele é salva como relatório. |
| `--resumed-from <run-id>` | Vincula uma nova tentativa à execução anterior. |
| `--fallback-vendors <vendors>` | Cadeia ordenada e separada por vírgulas de vendors de fallback para esta criação. |

**Ordem de resolução do vendor** (a primeira correspondência vence):

1. Flag `--vendor` na linha de comando
2. Substituição em `agents:` no `oma-config.yaml` para este agente
3. Defaults de agente do `model_preset` ativo

Consulte [Modelos por agente](./per-agent-models.md) para detalhes de configuração.

**Pasta padrão:** sem `-w`, o agente começa na primeira de suas pastas usuais que existir, como `apps/web` ou `frontend` para o agente de frontend. Use `-w` para qualquer outra pasta.

**Resolução do prompt:** o argumento `<prompt>` pode ser texto inline ou caminho de arquivo. Se o caminho resolver para um arquivo existente, seu conteúdo será lido e usado como prompt. A política de execução, o contrato de resultado e o que só esse vendor precisa são adicionados automaticamente.

### Etapa 4: /review para verificação QA

```text
/review
```

O workflow de revisão executa um pipeline QA completo:

1. **Identificar escopo:** Obtém o escopo a partir do pedido (arquivos específicos, uma branch de funcionalidade, um PR ou o projeto inteiro). Sem escopo informado, revisa as alterações atuais não commitadas e as da branch e declara essa suposição; só pergunta quando não há nada de onde derivar o escopo.
2. **Verificações de segurança automatizadas:** Executa `npm audit`, `bandit` ou equivalente.
3. **Revisão manual do OWASP Top 10:** Injeção, auth quebrada, dados sensíveis, controle de acesso, configuração incorreta, desserialização insegura, componentes vulneráveis e logging insuficiente.
4. **Análise de performance:** Queries N+1, índices ausentes, paginação sem limite, vazamentos de memória, re-renders desnecessários e tamanho de bundles.
5. **Acessibilidade:** WCAG 2.2 AA, incluindo HTML semântico, ARIA, navegação por teclado, contraste de cores e gerenciamento de foco.
6. **Qualidade do código:** Nomes, tratamento de erros, cobertura de testes, modo estrito do TypeScript, imports não usados e padrões async/await.
7. **Relatório:** Achados categorizados como CRITICAL / HIGH / MEDIUM / LOW com `file:line`, descrição e código de correção.

Para escopos grandes, o workflow delega ao subagente QA. Com a opção `--fix`, entra em um Fix-Verify Loop: inicia agentes de domínio para corrigir problemas CRITICAL/HIGH, revisa novamente, com no máximo 2 rodadas de revisão.

---

## Estratégia de ID de sessão {#session-id-strategy}

Um único ID de sessão nomeia uma execução inteira: suas decisões, notas, plano, execuções de agentes e relatórios. `/work`, `/ultrawork` e `/oma-mode` usam o primeiro que se aplica:

1. O ID que um chamador passou.
2. O ID da execução interrompida que eles continuam, depois de uma compactação ou em uma nova sessão.
3. O `sid` que o hook do OMA informa para o workflow deste chat, por exemplo `2026-12-24_24b1HUqEpKUFGmAb`.
4. Sem hook, um novo ID no formato `YYYYMMDD-HHmmss`, por exemplo `20260324-143052`.

Quando outro objetivo já tem um plano ou notas com o `sid` ou o ID novo, como depois de um segundo `/work` no mesmo chat, a execução acrescenta `-2`, depois `-3`.

O ID da sessão é usado para:

- Nomear arquivos de memória (`session-work-{sessionId}.md`, `task-board-{sessionId}.md`)
- Rastrear processos de agente por arquivos PID no diretório temporário do sistema operacional (`$TMPDIR` no macOS, normalmente `/tmp` no Linux, `%TEMP%` no Windows): `subagent-{session-id}-{agent-id}.pid`
- Correlacionar arquivos de log no mesmo diretório: `subagent-{session-id}-{agent-id}.log`
- Agrupar resultados em `.agents/results/parallel-{timestamp}/`

O ID da sessão é definido na Etapa 1 de `/work` e passado a todos os agentes iniciados. Isso garante que todos os agentes, logs e arquivos PID de uma execução possam ser rastreados até uma sessão.

---

## Atribuição de workspace por domínio

Cada agente é iniciado em um diretório de workspace isolado para evitar conflitos de arquivo. A atribuição segue estas regras:

### Pasta padrão

Sem `-w` (ou com `-w .`), a CLI usa a primeira destas pastas que existir:

- **frontend:** `apps/web`, `apps/frontend`, `apps/client`, `packages/web`, `packages/frontend`, `frontend`, `web`, `client`
- **backend:** `apps/api`, `apps/backend`, `apps/server`, `packages/api`, `packages/backend`, `backend`, `api`, `server`
- **mobile:** `apps/mobile`, `apps/app`, `packages/mobile`, `mobile`, `app`

Se nada corresponder, o agente executa no diretório atual (`.`).

### Substituição explícita

Sempre disponível:

```bash
oma agent spawn frontend "Build landing page" session-id -w ./packages/web-app
```

---

## Regra de contratos primeiro

Os contratos de API são o mecanismo de sincronização entre agentes. A regra de contratos primeiro significa:

1. **Os contratos são definidos antes do início da implementação.** O workflow `/plan` produz contratos de API salvos em `.agents/results/api-contracts/` (ou `docs/plans/contracts/` para especificações duráveis).

2. **Cada agente recebe seus contratos relevantes como contexto.** Quando `/work` inicia agentes na Etapa 2, cada agente recebe "descrição da tarefa, contratos de API e contexto relevante".

3. **Os contratos definem a fronteira da interface.** Um contrato especifica:
   - Método e caminho HTTP
   - Schema do corpo da requisição (com tipos)
   - Schema do corpo da resposta (com tipos)
   - Requisitos de autenticação
   - Formatos das respostas de erro

4. **Violações de contrato são detectadas antes do merge.** A Etapa 4 de `/work` usa o provider de inteligência de código configurado para verificar o alinhamento do contrato de API entre agentes.

5. **A revisão QA verifica a aderência ao contrato.** A Revisão de Alinhamento do agente QA (fase VERIFY do ultrawork) compara explicitamente a implementação com o plano, incluindo contratos de API.

Sem contratos, um agente backend pode retornar `{ "user_id": 1 }` enquanto o frontend consome `{ "userId": 1 }`. A regra de contratos primeiro evita esse tipo de bug de integração.

---

## Portões de merge: 4 condições

Antes que qualquer trabalho multi-agente seja considerado concluído, quatro condições devem ser atendidas:

### 1. As verificações declaradas passam

Cada critério de aceitação tem uma verificação relevante, e as verificações declaradas pelo plano passam. Um build só é incluído quando o portão de projeto da tarefa o exige; o contrato de resultado registra os argv e o exit code reais.

### 2. Os testes passam

Os testes que o plano define como verificações passam: os existentes que a mudança pode quebrar e novos para o comportamento novo. O `/work` não executa outros testes por conta própria. O agente QA revisa a cobertura como parte da Revisão de Qualidade do Código.

### 3. Somente arquivos planejados são modificados

Os agentes não devem modificar arquivos fora do escopo atribuído. A etapa de verificação confirma que somente arquivos relacionados à tarefa foram alterados. Isso evita efeitos colaterais não intencionais no código compartilhado.

### 4. A revisão QA está limpa

Não restam achados CRITICAL ou HIGH na revisão do agente QA. Achados MEDIUM e LOW podem ser documentados para sprints futuras, mas os bloqueadores precisam ser resolvidos.

No workflow ultrawork, isso se traduz em **portões de fase** explícitos (PLAN_GATE, IMPL_GATE, VERIFY_GATE, REFINE_GATE, SHIP_GATE) com critérios em formato de checkbox, todos obrigatórios antes de prosseguir.

---

## Exemplos de criação de agentes

### Criação de um agente único

```bash
# Spawn backend agent; the vendor comes from the resolution order above
oma agent spawn backend "Implement /api/users CRUD endpoint per API contract" 20260324-143000

# Spawn frontend agent with Claude, explicit workspace
oma agent spawn frontend "Build user dashboard with React" 20260324-143000 --vendor claude -w ./apps/web

# Spawn from a prompt file
oma agent spawn backend ./prompts/auth-api.md 20260324-143000 -w ./api
```

## Anti-padrões a evitar

### 1. Aprovar o plano sem revisão

`/work` pode criar um plano por meio de `/plan` inline quando não existe um arquivo de plano utilizável. Você vê o plano inline antes de qualquer agente começar, e a distribuição na etapa seguinte o segue. Para trabalhos grandes de vários domínios, execute `/plan` antecipadamente para ter um tracker durável em `docs/plans/work/` e espaço para refinar a decomposição antes de iniciar agentes.

### 2. Workspaces sobrepostos

Atribuir dois agentes ao mesmo diretório de workspace. Isso causa conflitos de arquivo em que as mudanças de um agente sobrescrevem as de outro. Sempre use diretórios de workspace separados.

### 3. Contratos de API ausentes

Iniciar agentes backend e frontend sem definir contratos primeiro. Eles farão suposições incompatíveis sobre formatos de dados, nomes de campos e tratamento de erros.

### 4. Ignorar achados do QA

Tratar a revisão QA como opcional. Achados CRITICAL e HIGH representam bugs reais que aparecerão em produção. O workflow aplica essa regra repetindo o processo até não restarem bloqueadores.

### 5. Coordenar arquivos manualmente

Tentar mesclar manualmente as saídas dos agentes em vez de deixar o pipeline de verificação e QA tratar a integração. O pipeline automatizado encontra problemas que a revisão manual deixa passar.

### 6. Paralelização excessiva

Executar tarefas do tier 2 antes de concluir as tarefas do tier 1. Tiers de prioridade existem porque tarefas de tiers posteriores frequentemente dependem das saídas de tiers anteriores. Os workflows impõem a ordem dos tiers automaticamente.

### 7. Pular a verificação

Usar `agent spawn` diretamente sem registrar depois o contrato de resultado. Execute as verificações fixadas da tarefa e conclua um claim estruturado; consulte [Resultados e retomada de agentes](./agent-results-and-resume.md). A etapa de verificação do workflow então detecta verificações reprovadas e deriva de escopo antes de os resultados serem reutilizados.

---

## Validação de integração entre domínios

Depois que todos os agentes concluírem suas tarefas individuais, a integração entre domínios deve ser validada:

1. **Alinhamento do contrato de API:** O provider de inteligência de código configurado verifica se as implementações do backend correspondem aos contratos consumidos pelo frontend e mobile.

2. **Consistência de tipos:** Tipos TypeScript, dataclasses Python ou modelos Dart compartilhados entre domínios devem usar nomes e tipos de campo consistentes.

3. **Fluxo de autenticação:** Se o backend implementar auth JWT, o frontend deve enviar corretamente os tokens nos headers e o app mobile deve armazená-los e atualizá-los adequadamente.

4. **Tratamento de erros:** Todos os consumidores de uma API devem tratar as respostas de erro documentadas. Se o backend retornar `{ "error": "unauthorized", "code": 401 }`, todos os clientes devem tratar esse formato.

5. **Alinhamento do schema de banco:** Se o agente de banco criar migrações, os modelos ORM do backend devem corresponder exatamente ao schema.

A Revisão de Alinhamento do agente QA (fase VERIFY do ultrawork, Etapa 6 do work) realiza essa validação entre domínios de modo sistemático.

---

## Quando está concluído

Um projeto multi-agente está concluído quando:

- Todos os agentes de todos os tiers de prioridade terminaram com sucesso.
- Cada tarefa concluída passou nas verificações obrigatórias e em `oma verify agent`.
- A revisão QA relata zero achados CRITICAL e HIGH.
- O alinhamento dos contratos de API entre domínios foi confirmado.
- Após o trabalho em worktrees separadas, as verificações do plano também passam no resultado mesclado.
- O relatório final é escrito na memória e apresentado ao usuário.

---

## Próximos passos

- Audite ou retome resultados: [Resultados e retomada](./agent-results-and-resume.md)
- Algo falhou: [Solução de problemas](./troubleshooting.md)
- Fixe vendors e modelos por agente: [Modelos por agente](./per-agent-models.md)
- Termos como [plano](../getting-started/glossary.md#plan) e [workflow persistente](../getting-started/glossary.md#persistent-workflow): [Glossário](../getting-started/glossary.md)
