# oh-my-agent

**Entregue mais de 400 contribuições por dia.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [한국어](./README.ko.md) | [中文](./README.zh.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## Instalação

### Para pessoas

Execute isto na raiz do seu projeto.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### Para agentes de IA

Cole isto no seu agente de código:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

O [guia de instalação por agente](./agent-install.md) cobre a configuração não interativa e a verificação. Se você é o agente, leia esse guia e faça a instalação.

Depois abra o seu agente e digite `/oma-mode build a TODO app with login`.

O oh-my-agent (`oma`) transforma o Claude Code, o Codex CLI, o Cursor e outros agentes de código em um time. Um planejador divide o trabalho, engenheiros constroem em paralelo, um revisor confere o resultado e um depurador corrige a causa raiz.

## Comece pela sua tarefa

Escolha uma tarefa. Carregue uma skill no agente que você já usa, ou instale o time inteiro.

| Sua tarefa | Comece aqui | Primeiro pedido |
|---|---|---|
| [Revisar código escrito por IA](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "Review this diff for bugs and missing checks. Cite the affected lines." |
| [Projetar uma tela de admin](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "Review the hierarchy and table density of our admin page." |
| [Corrigir um teste que falha](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "Reproduce this test failure, fix its cause, and run the affected checks." |
| Revisar limites de sistema | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "Review the boundary between our API and worker." |
| Rodar o time inteiro | [Instalar o oma](#install) | `/oma-mode add login to this app` |

Execute o comando `skills use` no terminal do seu agente. Ele carrega só essa skill. Para o time inteiro, com workflows, [instale o oma](#install). As outras opções estão em [Escolher uma configuração](../web/docs/getting-started/choose-setup.md).

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

Depois de instalar, execute `oma doctor`. [Seus primeiros 5 minutos](#your-first-5-minutes) começam com uma tarefa somente leitura, antes dos workflows de time.

## O que você ganha

**Workflows** são o que você digita (ou simplesmente diz). Eles convocam os **papéis**, os especialistas. **Skills** são o know-how: cada papel traz as suas, e o seu agente carrega as demais sempre que uma tarefa precisa delas.

| | O que oferece | Experimente |
|---|---|---|
| **Papéis especialistas** | PM, arquiteto, engenheiros de backend, frontend, mobile, banco de dados e infra, revisor de QA, depurador, refatorador, curador de docs, pesquisador ([conheça o time](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **Workflows** | Slash commands de `/brainstorm` e `/plan` até `/review`, `/debug` e `/scm`. Os modos persistentes também começam quando um pedido em linguagem natural os chama pelo nome | "ultrawork: add rate limiting" |
| **Skills** | Know-how de domínio que só é carregado quando uma tarefa precisa: UI, APIs, schemas, Terraform, CI, segurança, git, observabilidade | carrega sozinha, por exemplo "add a Terraform S3 bucket" |
| **Arquivos que você pode abrir** | Planos, design docs, contratos de API, ADRs, notas de bug, resultados por agente, evidências de segurança, explicadores HTML, recaps | `ls .agents/results` |
| **Pesquisa e conteúdo** | Busca com fontes citadas, pesquisa de mercado, artigos acadêmicos, apresentações, vídeos MP4, imagens, voz local, PDF/HWP/Office para Markdown | `/video`, `/convert` |
| **Uma pasta, muitos runtimes** | Um único diretório `.agents/` portátil, gravado nos próprios arquivos de configuração de cada runtime | `oma link cursor` |

**[Instalação](#install)** · **[Primeiros 5 minutos](#your-first-5-minutes)** · **[O time](#meet-the-team)** · **[Qual workflow?](#how-the-team-works-together)** · **[Tudo o que vem na caixa](#everything-in-the-box)** · **[Funciona com](#works-with)** · **[FAQ](#faq)** · **[Docs](https://firstfluke.com/oh-my-agent/)**

## Detalhes da instalação

O script instala o [bun](https://bun.sh) se ele estiver faltando, instala o comando `oma` globalmente (`bun install --global oh-my-agent`, etapa pulada quando `oma` já está no seu PATH) e então inicia a configuração interativa. Os hooks (detecção de palavras-chave e o Stop gate) e vários workflows chamam o comando `oma` instalado globalmente. Os hooks simplesmente não fazem nada se não o encontrarem. Se você pular o script, instale-o por conta própria com `bun install --global oh-my-agent` (`npm install --global oh-my-agent` ou `brew install oh-my-agent` também funcionam).

<details>
<summary>Windows, ou sem o script de instalação</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# Qualquer OS com bun instalado: a mesma configuração, mais o comando global `oma`
bun install --global oh-my-agent
oma
```

No Windows, o instalador oculta Antigravity, Hermes e Kimi, e o wrapper de hooks é um script bash. O browser MCP padrão, Aside, é instalado via `bash`, então desmarque-o se você não tiver bash.

</details>

A configuração mantém o idioma de resposta já salvo ou o detecta a partir do sistema. Ela pergunta quais runtimes de agente conectar, os providers de capacidade, um browser MCP, um preset de modelo e um preset de skills. **Escolha `All` para as referências de skills usadas em todos os workflows**: os presets de domínio omitem algumas dessas skills. A disponibilidade dos providers e a verificação da tarefa continuam sendo checagens separadas.

Escolha um preset explicitamente quando quiser as skills de um domínio:

```bash
oma install --preset frontend --yes
```

Isso seleciona as oito skills do preset de frontend. O instalador ainda configura o runtime, os providers e os arquivos compartilhados de workflow, e mantém as skills já instaladas. A seleção personalizada fica disponível no instalador interativo. Veja os [valores de preset](../web/docs/getting-started/installation.md#presets) e as [dependências de workflow](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

<details>
<summary>O que o instalador também faz por padrão</summary>

- Instala o **bun** (obrigatório). Tenta instalar o **uv**, de que as skills de PDF, slides e mercados precisam, e baixa o **`oma-code`** para `~/.oma/tools/`, conferindo seu SHA-256. Segue com um aviso se algum deles falhar.
- Pré-seleciona o browser MCP **Aside** na configuração interativa e só o instala com `curl -fsSL https://releases.aside.com/install.sh | bash` se você o mantiver selecionado. Desmarque-o na etapa de browser MCP ou troque depois com `oma update mcp`.
- Usa o **AgentMemory** para memória semântica, o que executa `bun install -g @agentmemory/agentmemory` e o registra como serviço de login (launchd, unidade de usuário do systemd ou tarefa agendada do Windows). Escolha o provedor `none` ou defina `OMA_NO_AGENTMEMORY=1` para pular essa etapa.
- Pergunta antes de vincular skills à pasta do Hermes no seu diretório home. Em `$HOME` sem `--global`, ele pede confirmação.
- Grava alguns arquivos fora do projeto sem perguntar: `~/.claude.json` (marca o projeto como workspace confiável do Claude Code), `~/.cursor/cli-config.json` (desativa a atribuição de commits do Cursor), `~/.grok/config.toml` (telemetria) e `~/.gemini/antigravity-cli/` (HUD), cada um só para um vendor que você selecionou.
- Grava **opt-outs de telemetria** nas configurações dos vendors (Claude `DISABLE_TELEMETRY=1`, que também desativa o Claude Code Remote Control; estatísticas de uso de Gemini, Qwen, Codex e Grok). Defina `telemetry: true` para manter os padrões dos vendors.
- Desativa o **salvamento automático de memória do Qwen Code** adicionando `memory.enableManagedAutoMemory: false` quando a configuração está ausente. Preferências explícitas `true` ou `false` e as outras configurações de memória são preservadas.
- Adiciona ao `.claude/settings.json` as configurações do Claude Code ainda não definidas, incluindo `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` e flags de env que desativam auto memory, adaptive thinking, relatório de erros e as instruções de git embutidas. Os valores que você já definiu são mantidos.
- Permite que o Claude Code execute `git add`, `ls`, `oma` e as ferramentas do `oma-code` **sem perguntar** (`permissions.allow` em `.claude/settings.json`), e o Qwen Code `ls` e `oma` (`.qwen/settings.json`). Para que ele volte a perguntar, repita a entrada em `permissions.ask`; uma entrada que você só apaga volta no próximo `oma update`.
- Adiciona um **trailer de coautoria**: a atribuição de commits do Claude Code passa a ser `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>` e os PRs recebem uma linha "Generated with oh-my-agent". Defina `scm.co_author.enabled: false` para desativar.
- Instala em `.githooks/` uma **guarda de commit-msg** que rejeita endereços `Co-authored-by` fora da lista. Só a primeira instalação de um projeto define `git config --local core.hooksPath .githooks`, e só quando nada mais gerencia os hooks. Defina `scm.co_author.enforce_hook: false` para desativar.
- `oma update` atualiza a CLI `oma` em segundo plano (`auto_update_cli: false` ou `OMA_SKIP_VERSION_CHECK=1` para interromper) e baixa o `oma-code` correspondente. Se a CLI for mais antiga que os assets do projeto, `oma update` atualiza a CLI e para para que você o execute de novo; se não puder, termina sem alterar nada (`--allow-downgrade` substitui isso).
- Quando os recursos do projeto são mais novos que a CLI `oma`, o `oma hook` avisa o agente uma vez por sessão de que hooks podem ser ignorados até a CLI ser atualizada e, salvo `auto_update_cli: false`, atualiza apenas a CLI em segundo plano (no máximo a cada seis horas; o resultado fica em `.agents/state/cli-self-update.json`). Um hook nunca executa `oma update`. `OMA_SKIP_VERSION_CHECK=1` desativa a verificação.
- Execuções não interativas (`-y`, `OMA_YES=1`, `CI=true`) usam o preset de skills `All`, salvo se `--preset` selecionar outro, além de `model_preset: auto` e Python como linguagem de backend. Elas não selecionam nenhum browser MCP (e pulam o script de instalação do Aside), a menos que `mcp.devtools_browsers` já liste um.

</details>

<details>
<summary>Presets de skills</summary>

| Preset | Skills |
|--------|--------|
| **All** | **Todas as skills** (recomendado) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack sem mobile e tf-infra |
| Fullstack Mobile | Fullstack sem frontend e tf-infra |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | Escolha as skills uma a uma |

Dos presets nomeados, só o `All` inclui docs, security, refactor, explanation, recap, video, slide e skill-creation (ou escolha-as em `Custom`). Research e Content não têm as skills por trás de `/plan`, `/review`, `/debug`, `/architecture` e `/brainstorm`. Veja [Workflows que precisam de skills fora de um preset](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset).

</details>

<a id="your-first-5-minutes"></a>
## Seus primeiros 5 minutos

1. **Escolha a configuração.** Para a tarefa abaixo, carregue `oma-scm` com `bunx skills use first-fluke/oh-my-agent@oma-scm`, ou use o comando de instalação do runtime acima. [Escolher uma configuração](../web/docs/getting-started/choose-setup.md) explica os dois caminhos.
2. **Em uma instalação de runtime, confira a instalação:**

   ```bash
   oma doctor
   ```

   O relatório mostra o status da CLI e dos arquivos de skill. As contagens de skills refletem os arquivos presentes, inclusive skills mantidas; elas podem diferir da seleção do preset atual. Se `oma` não for encontrado, abra um novo terminal ou execute `bun install --global oh-my-agent`.
3. **Abra um repositório Git existente e execute uma tarefa somente leitura.** `oma-scm` está em todos os presets nomeados; inclua-a quando usar a seleção Custom.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **Confira o resultado.** O branch e as mudanças informados devem corresponder à saída do Git. Carregar instruções ou concluir a instalação não prova que essa tarefa rodou.

Para um trabalho maior, escolha um workflow cujas skills referenciadas estejam instaladas. O `/oma-mode` recebe um objetivo em linguagem natural e escolhe o workflow por você; [Como o time trabalha junto](#how-the-team-works-together) compara os workflows de time.

<a id="meet-the-team"></a>
## Conheça o time

O seu próprio agente lidera o time. No `/work` e no `/ultrawork`, ele entrega cada tarefa ao especialista certo, que roda como um subagente próprio. `/plan`, `/architecture` e `/docs` rodam na sua sessão atual com a skill desse papel, e `/review` e `/debug` chamam o especialista deles quando o escopo é grande. Quando um papel está na CLI de outro vendor, `oma agent spawn` o executa lá. Dentro do [Orca](https://github.com/stablyai/orca), cada especialista roda como um worker do Orca, no vendor para o qual o papel está configurado.

| Seu especialista | Carrega | Chame com | Deixa para trás |
|---|---|---|---|
| **Product manager** (`pm-planner`) | oma-pm | `/plan` | Um JSON de plano e um tracker em `docs/plans/work/` para trabalhos médios e complexos (pedidos simples recebem uma recomendação direta) |
| **Arquiteto** (`architecture-reviewer`) | oma-architecture | `/architecture` | Um ADR ou uma recomendação em `.agents/results/architecture/` |
| **Engenheiros de backend, frontend, mobile, banco de dados e infra** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work`, `/ultrawork` | Código, testes e um arquivo `result-<agent>` por tarefa |
| **Revisor de QA** (`qa-reviewer`) | oma-qa | `/review` | Achados classificados de CRITICAL a LOW, cada um com file:line e código de correção |
| **Depurador** (`debug-investigator`) | oma-debug | `/debug` | Uma correção mínima, um teste de regressão e um relatório de bug em `.agents/results/bugs/` |

<details>
<summary>Os outros papéis, e as skills sem papel</summary>

| Seu especialista | Carrega | Chame com | Deixa para trás |
|---|---|---|---|
| **Refatorador** (`refactor-engineer`) | oma-refactor | a fase REFINE do `/ultrawork` | Mudanças em passos pequenos que preservam o comportamento e um arquivo `result-<agent>` por tarefa |
| **Curador de docs** (`docs-curator`) | oma-docs | `/docs`, ou "verify docs" | `docs/generated/doc-refs.json` e os patches de documentação que você aprovar |
| **Pesquisador** (`research-explorer`) | oma-search, oma-market, oma-scholar | um pedido de pesquisa | Fontes citadas com a procedência de cada uma; briefings de mercado em `.agents/results/market/` |
| **Engenheiro** (`engineer`) | as skills que a mudança exige | `/oma-mode`, `/work` | Uma mudança que abrange várias skills, como uma API com a sua tela, e um arquivo `result-<agent>` |
| **Juiz** (`judge`) | — | `/oma-mode` | Um veredito para cada critério de conclusão, em `.agents/results/` |

O engenheiro de infra (`tf-infra-engineer`) é instruído a perguntar antes de qualquer `apply` ou `destroy` destrutivo ou em produção. As demais skills (brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, conteúdo e mídia) não têm um papel dedicado. O seu agente as carrega por conta própria e, para a maioria delas, o skill injector sugere a skill certa a partir do seu prompt.

</details>

<a id="how-the-team-works-together"></a>
## Como o time trabalha junto

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

Cada etapa passa um arquivo para a seguinte. O `/brainstorm` salva um design que o `/plan` lê, e o `/plan` grava um plano em que cada tarefa tem um agente, dependências, critérios de aceitação e um comando de checagem. O `/work` carrega um `plan-*.json` existente (ou cria um via PM se não houver nenhum), inicia engenheiros em paralelo nível por nível, verifica as tarefas e roda os ciclos de revisão e correção de QA. O `/ultrawork` acrescenta cinco fases com portões e revisões isoladas, tantas quantas a mudança precisar. Pule qualquer etapa de que você não precise; cada etapa também funciona sozinha.

**Qual workflow deve comandar o time?**

| Você quer | Execute | Como termina |
|---|---|---|
| Informar um objetivo e deixar o oma conduzir | `/oma-mode` | Escolhe a rota, executa sem perguntar qual usar e continua até que um juiz com contexto novo aprove todos os critérios de conclusão; para com um relatório parcial quando há critérios bloqueados ou depois de 5 iterações |
| Só um plano | `/plan` | Um arquivo de plano para trabalho em várias áreas, ou uma recomendação direta para trabalho pequeno |
| Uma funcionalidade que abrange várias áreas, ou executar um arquivo de `/plan` existente | `/work` | Carrega um `plan-*.json` existente ou cria um via PM, inicia engenheiros em paralelo nível por nível, verifica os checks de cada tarefa (até 3 tentativas) e roda os ciclos de revisão e correção de QA (achados CRITICAL e HIGH, até 2 rodadas de revisão) |
| A mesma build com revisões isoladas | `/ultrawork` | Cinco fases com gates (PLAN, IMPL, VERIFY, REFINE, SHIP) e até 10 revisões, tantas quantas a mudança precisar, sempre em uma sessão de revisor nova |
| O time em um agendamento | `oma schedule create qa-reviewer "review open PRs" --every 2h` | Um log em Markdown por execução em `~/.oma/schedule/runs/<id>/` |

Um slash command inicia um workflow: `/work` na maioria dos runtimes, `/skill:work` no Kimi Code e no Pi. O OpenCode usa `@work` e o ZCode `$work`; no Codex, cite o workflow na sua mensagem ([detalhes](./SUPPORTED_AGENTS.md#skills-and-workflows)). Um pedido em linguagem natural não inicia nenhum, mas, em runtimes com prompt hook, ele ainda recebe uma dica de skill: bancos de palavras-chave multilíngues são comparados com o prompt e apontam para o seu agente as skills correspondentes ("run a security audit" traz a `oma-qa`). A dica é apenas uma sugestão, e palavras-chave dentro de blocos de código são ignoradas.

`/oma-mode`, `/work` e `/ultrawork` são **persistentes** quando você os invoca pelo nome, como slash command ou em texto simples ("ultrawork: add rate limiting"). A partir daí, o agente é mandado de volta ao trabalho quando tenta parar antes da hora (até 5 vezes depois de cada mensagem sua), até você dizer **"workflow done"** ou simplesmente "stop". Esses são os únicos workflows que uma frase em linguagem natural pode iniciar, e só pelo nome.

**Ainda não medido.** Ainda não se sabe se o oma dá resultados melhores que o Claude Code sem complementos. Um [teste com um único prompt](../benchmarks/README.md) mostra como ele trabalha e quanto custa: de US$ 4,04 a US$ 8,19 em cada uma das quatro builds com o oma, US$ 2,37 na única build com o Claude Code sem complementos. Tão poucas builds não permitem classificar as ferramentas.

<details>
<summary>Todos os workflows</summary>

| Comando | O que faz |
|---------|--------------|
| `/architecture` | Pesa trade-offs de design e produz uma recomendação, revisão ou ADR |
| `/brainstorm` | Explora ideias e restrições e produz um design aprovado antes do planejamento |
| `/convert` | Converte PDF/HWP/Office para Markdown, ou transcodifica imagens, vídeo e áudio com ffmpeg |
| `/debug` | Reproduz um bug, corrige a causa raiz, escreve um teste de regressão e procura padrões semelhantes |
| `/deepinit` | Escreve o AGENTS.md de que uma base de código existente precisa; outros documentos sob pedido |
| `/design` | Define o escopo de uma tarefa de design e entrega achados, DESIGN.md ou tokens por meio da oma-design |
| `/docs` | Encontra referências quebradas na documentação e propõe patches para os docs que um diff afetou |
| `/explain` | Transforma um diff, PR, branch ou tema em um explicador HTML interativo e autônomo |
| `/oma-mode` | Recebe um objetivo, escolhe a rota, executa e continua até o objetivo ser atingido ou um limite ser alcançado (persistente) |
| `/plan` | Quebra uma feature em tarefas priorizadas com contratos de API |
| `/recap` | Resume seu histórico de conversas com IA de um dia ou período |
| `/review` | Revisa segurança (OWASP Top 10), performance, acessibilidade (WCAG 2.2 AA) e qualidade de código |
| `/schedule` | Registra um job de agente que roda em intervalos recorrentes |
| `/scm` | Cuida de branches, merges, conflitos, worktrees e Conventional Commits |
| `/security` | Varre código-fonte, skills de agentes e componentes MCP, valida os achados e configura gates de CI |
| `/stack-set` | Detecta sua stack e gera referências específicas dela para as skills de domínio |
| `/ultrawork` | Cinco fases (PLAN, IMPL, VERIFY, REFINE, SHIP), cada revisão em uma sessão de revisor nova (persistente) |
| `/video` | Transforma um briefing em um MP4 finalizado por um pipeline que funciona mesmo sem chaves |
| `/work` | Workflow canônico de time multiagente: carrega ou cria um plano, roda especialistas em paralelo, verifica as tarefas e executa a revisão de QA (persistente) |

Um teste avalia a precisão da detecção com um corpus rotulado de 212 prompts em inglês e coreano. O CI falha se false-fire passar de 10% ou missed-fire passar de 20%. Na última medição, os valores foram **0% de missed-fire e 0% de false-fire**. Referência completa: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## Tudo o que vem na caixa

<details>
<summary><strong>Planejar e projetar</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| Comando | O que faz | Grava |
|---|---|---|
| `/brainstorm` | Faz uma pergunta de esclarecimento por vez e propõe 2-3 abordagens que funcionam de maneiras diferentes, depois passa o bastão para o `/plan`. Não escreve código | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | Classifica o trabalho como simples, médio ou complexo; para trabalho médio e complexo, divide-o em tarefas, cada uma com um agente, dependências, critérios de aceitação e um comando de checagem, e define contratos de API quando o trabalho cruza uma fronteira | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, contratos em `.agents/results/api-contracts/` quando necessário |
| `/architecture` | Lê primeiro as decisões anteriores, compara pelo menos 2 opções e marca como superseded os ADRs substituídos | Um ADR ou uma recomendação em `.agents/results/architecture/` |
| `/design` | Estabelece o escopo e o contexto, seleciona as diretrizes de design para a tarefa e então entrega achados de auditoria, o `DESIGN.md` ou tokens mapeados para o sistema de tokens que o projeto já tem | Achados, `DESIGN.md`, design tokens |

</details>

<details>
<summary><strong>Construir</strong>: as skills de domínio, mais o <code>/stack-set</code> para ajustá-las à sua stack</summary>

| Skill | Constrói |
|---|---|
| oma-frontend | UI em React/Next.js ou Angular que segue seus tokens e suas regras de i18n e acessibilidade |
| oma-backend | APIs, autenticação e acesso a dados, em camadas router → service → repository |
| oma-mobile | Apps em Flutter, React Native ou Swift |
| oma-db | Schemas, migrations, tuning de queries, planos de recuperação vetorial/RAG |
| oma-tf-infra | Terraform para qualquer nuvem, apontando riscos de drift, de mudanças destrutivas e de custo |
| oma-dev-workflow | Tasks do mise, lint/format/typecheck, commitlint, git hooks, CI/CD e releases |
| oma-observability | OpenTelemetry, SLOs, alertas e forense de incidentes |

O `/stack-set` lê seus manifests e grava referências específicas da stack para as skills de backend, frontend e mobile. Em um monorepo, os engenheiros de frontend, backend e mobile começam na primeira pasta usual que existir, como `apps/web` ou `apps/api`; use `-w` para qualquer outra.

</details>

<details>
<summary><strong>Revisar, corrigir e entregar</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| Comando ou skill | O que faz | Grava |
|---|---|---|
| `/review` | Uma auditoria de dependências, depois OWASP Top 10, performance, WCAG 2.2 AA e qualidade de código. Cada achado vem com file:line e código de correção | O relatório no chat e em `.agents/results/result-review-<session>.md` |
| `/security` | Varre seu código-fonte, skills de agentes e servidores MCP (Cisco Skill and MCP Scanner; Deepsec ou Cloudflare `security-audit` sob pedido) e valida os achados. Pen tests rodam só a pedido explícito, contra uma plataforma de execução que você fornece e já revisou. O workflow exige que um motor que não conseguiu rodar seja reportado como falho, não como limpo | `.agents/results/security/<run-id>/` |
| `/debug` | Reproduz a falha, corrige a causa raiz com uma mudança mínima, adiciona um teste de regressão e procura o mesmo padrão em outros lugares | A correção e o teste, e um relatório de bug em `.agents/results/bugs/` |
| oma-refactor | Muda a estrutura sem mudar o comportamento: primeiro testes de caracterização, depois passos pequenos apenas de refactor | `.agents/results/refactor/` |
| `/scm` | Conventional Commits divididos por mudança lógica; branches, merges, rebases e worktrees | Commits e branches |

</details>

<details>
<summary><strong>Docs e conhecimento</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, tradução</summary>

| Comando ou skill | O que faz | Grava |
|---|---|---|
| `/deepinit` | Registra o que o código não diz, para os agentes trabalharem direito em um repo existente | `AGENTS.md` |
| `/docs` | Encontra referências quebradas, aplica patches nos docs que um diff afetou (só os patches que você aprovar) e encontra traduções desatualizadas | `docs/generated/doc-refs.json`, docs corrigidos |
| `/explain` | Transforma um PR, branch ou mudança em staging em um walkthrough HTML com um quiz de 5 perguntas, ou um tema em um explicador visual de uma página | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | Resume suas conversas com IA em todas as ferramentas, de um dia ou de um período | `.agents/results/recap/<date>.md` |
| oma-translation | Tradução que soa nativa; placeholders, código e chaves de locale ficam inalterados | Texto traduzido |

</details>

<details>
<summary><strong>Pesquisa</strong>: busca, mercado, artigos, escrita acadêmica</summary>

| Skill | O que faz | Grava |
|---|---|---|
| oma-search | Busca em docs, na web e em código, indicando o que foi lido e o que foi só citado em trechos | Resultados com fontes citadas |
| oma-market | Dores, tendências e concorrentes a partir de sinais de comunidade, estruturados com SWOT, as 5 Forças de Porter e PESTEL | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | Busca de artigos que lê um arquivo compacto de afirmações (formato Knows, cerca de 700 tokens) em vez do PDF completo (cerca de 10K tokens) | `<paper>.knows.yaml` |
| oma-academic-writing | Redige e audita prosa acadêmica com base em uma rubrica | Seu arquivo |

</details>

<details>
<summary><strong>Conteúdo e mídia</strong>: <code>/video</code>, <code>/convert</code>, slides, imagens, voz</summary>

| Comando ou skill | O que produz | Grava |
|---|---|---|
| `/video` | Shorts, explicativos ou demos como um MP4 finalizado; provedores que exigem chave têm alternativas sem chave | `.agents/results/videos/<run>/` com um manifest |
| oma-slide | Decks HTML em 1920×1080, exportados para PDF, PNG ou PPTX | `.agents/results/slides/<session>/` |
| oma-image | Imagens pelas CLIs de vendors em que você está autenticado, lado a lado se você quiser comparar | `.agents/results/images/<run>/` |
| oma-voice | Text-to-speech e transcrição locais pelo app Voicebox | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP ou Office para Markdown; conversão de imagem, vídeo e áudio via ffmpeg | Ao lado do arquivo de entrada |

Esses pipelines avisam quando falta uma fonte ou uma chave de vendor, em vez de devolver um resultado silenciosamente mais pobre.

</details>

<details>
<summary><strong>Hooks que rodam sem você pedir</strong></summary>

| Hook | O que faz | Como desligar / limite |
|---|---|---|
| Início por palavra-chave | Inicia `/oma-mode`, `/work` ou `/ultrawork` quando um pedido em linguagem natural o chama pelo nome | Perguntas, frases que só mencionam o nome, texto colado e blocos de código são ignorados |
| Skill injector | Aponta para o seu agente as skills certas para o prompt | Pausado enquanto um workflow persistente está ativo |
| Stop gate | Manda um workflow persistente de volta ao trabalho, exceto dentro do Orca ou enquanto os subagentes dele ainda rodam; com `oma goal set --gate test`, a parada é liberada quando esse script sai com código 0 em até 25 s | Diga "workflow done"; ele também libera depois de 5 bloqueios sem uma mensagem sua |
| Refactor guard | Na parada, sinaliza para o `refactor-engineer` os arquivos editados com mais de 500 linhas | Opt-in: `refactor_guard.enabled` |
| Role guard | No Claude Code e no Codex, impede que os papéis que só revisam ou pesquisam editem o projeto e que qualquer papel edite `.agents/` | `role_guard.enabled: false`; não vê uma edição feita pelo shell |
| Secret guard | Bloqueia `git add` de `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` e arquivos semelhantes | Prefixe só esse comando com `OMA_SCM_ALLOW_SECRETS=1` |
| Code-search guard | Bloqueia a busca recursiva nativa no projeto para que o agente use `oma-code`, Serena ou Gortex. Um comando que também faz outro trabalho é executado, com uma dica | `providers.code_intelligence_guard: off` |
| Filtro de testes | Mantém só as falhas e os resumos da saída dos testes, para gastar menos tokens | `OMA_TEST_FILTER=0` |
| Memória de sessão | Quando você troca ou retoma uma sessão (ou depois de uma compactação), reinjeta os eventos recentes da sessão ativa mais o recall do AgentMemory | O provedor de memória `none` ou `OMA_NO_AGENTMEMORY=1` desliga o recall; o snapshot local de eventos continua |

`oma hook probe` confere se os prompt hooks do oma aceitam a entrada de hook de cada runtime (ele não inicia o runtime). Quais hooks cada runtime conecta está em [Diferenças entre hosts](#host-differences).

</details>

<details>
<summary><strong>Agentes em paralelo e sessões</strong></summary>

- `oma agent spawn <role> "<task>" <sid>` executa um papel no Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi ou Qwen Code, com `--isolation worktree` e `--fallback-vendors`. Esses destinos de dispatch são um subconjunto das integrações do instalador.
- `oma run worktrees` dá a cada tarefa de um plano sua própria pasta. `oma run merge` pede sua confirmação, faz commit e merge das tarefas concluídas e executa as verificações do plano no resultado.
- Adicione `--read-only` para uma revisão: o agente não altera nenhum arquivo, e a resposta dele é salva como relatório. Claude Code, Codex, Grok e Qwen Code iniciam como no `oma agent review`, e o Pi inicia sem `edit`, `write`, `bash` e `powershell`. As outras CLIs exigem um `read_only_flag` explícito; flags ausentes, vazias ou conhecidas como conflitantes interrompem o dispatch. Flags personalizadas declaram o suporte na sua CLI ou no wrapper. As exclusões de ferramentas do Pi não restringem ferramentas arbitrárias de extensão ou de MCP; o OMA não acrescenta um sandbox de sistema operacional.
- `oma state list --all-projects` e `oma state get <sid>`: sessões e cada evento registrado.
- `oma stats get` (métricas de produtividade), `oma retro` (uma retrospectiva do git), `oma recap --window 7d` (o que você fez nas ferramentas de IA).
- `oma visualize --affected <paths>`: quais skills, workflows, agentes e checagens dependem dos arquivos de `.agents/` que você alterou.

</details>

<details>
<summary><strong>Code intelligence, memória e MCP</strong></summary>

| Slot | Padrão | Alternativas |
|---|---|---|
| Docs | Context7 | — |
| Busca na web | Busca nativa do runtime | Brave Search |
| Code intelligence | `oma-code` | Serena, Gortex (experimental) |
| Memória semântica | AgentMemory | Honcho (experimental), none |
| Browser MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code` é o programa do próprio OMA para perguntas sobre código. Ele busca em todos os arquivos e encontra símbolos, definições, usos e erros em TypeScript, JavaScript, Python e Dart. Nos hosts compatíveis, o agente também fica sabendo, após cada edição e cada comando de shell, quais erros são novos. Uma pergunta inicia o que precisa e o encerra em seguida, então nada continua em execução. A seleção do provedor é independente do runtime do agente; os recursos variam conforme o provedor e o host.

Em 883 novas perguntas sobre código em TypeScript, Python e Dart, o `oma-code 0.3.1` deu 874 respostas certas, o Serena 869 e o Gortex 677 das 853 que oferece. O `oma-code` está à frente em TypeScript e JavaScript. O Serena está à frente em Dart e quando cada tipo de pergunta conta na proporção em que agentes o pedem. No conjunto de todos os tipos, a diferença entre os dois pode ser acaso. Nós mesmos escrevemos as perguntas. Todos os números e o que não é justo neles: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

Os agentes se coordenam por arquivos simples em `.agents/state/`, sem nenhum serviço externo. Detalhes: [Provedores de Capacidade](./capability-providers.md).

</details>

<details>
<summary><strong>Melhorando com o tempo</strong></summary>

- `oma skill eval` mede o ganho de uma skill contra um baseline em tarefas held-out ([guia de skill-eval](../web/docs/guide/skill-eval.md)).
- `oma emit` exporta o código-fonte de `.agents/` como um pacote de Agent Skills, um pacote de Agent Plugins, um marketplace de plugins do Claude Code ou `AGENTS.md`.

</details>

<details>
<summary><strong>Configuração e travas de segurança</strong></summary>

- Um único `.agents/oma-config.yaml`, de propriedade do usuário, sobrevive às atualizações (só `oma update --force` o redefine); overlays privados `.local.yaml` podem ficar por cima dele. `language` define o idioma das respostas.
- As regras de projeto (backend, commit, database, debug, design e outras) são carregadas como regras nativas no Claude Code e no Cursor, e indexadas no bloco gerenciado do `AGENTS.md` gravado para Codex, Qwen Code e Pi.
- As atualizações mantêm backups de configuração e de migração em `.agents/backup/`; as skills e os workflows distribuídos são substituídos no lugar, então mantenha as mudanças locais fora deles. `oma uninstall --dry-run` mostra o que seria removido. `first-fluke/oma-update-action@v1` roda `oma update` no CI e abre um PR.

</details>

<details>
<summary><strong>Todas as skills</strong></summary>

| Skill | O que faz |
|---|---|
| **oma-academic-writing** | Redige, revisa e audita prosa acadêmica |
| **oma-architecture** | Avalia trade-offs de arquitetura e define limites de módulos com análise ADR/ATAM/CBAM |
| **oma-backend** | Constrói APIs, autenticação e acesso a dados em Python, Node.js ou Rust |
| **oma-brainstorm** | Explora ideias com você antes de partir para a construção |
| **oma-db** | Projeta schemas, migrations, índices e vector stores |
| **oma-debug** | Encontra a causa raiz, corrige o bug e escreve um teste de regressão |
| **oma-design** | Constrói design systems com tokens, acessibilidade e layouts responsivos |
| **oma-dev-workflow** | Automatiza CI/CD, releases e tarefas de monorepo |
| **oma-docs** | Verifica referências quebradas na documentação, sincroniza-a com mudanças de código e sinaliza divergências de tradução |
| **oma-explanation** | Transforma um diff, PR, branch ou tópico em um explicador HTML autônomo, com quiz para mudanças de código |
| **oma-frontend** | Constrói UI em React/Next.js ou Angular |
| **oma-hwp** | Lê arquivos HWP, HWPX, HWPML, Word, Excel e PowerPoint como Markdown |
| **oma-image** | Gera imagens e variações guiadas por referência, muda uma coisa em uma imagem e pode comparar provedores de IA lado a lado |
| **oma-market** | Pesquisa seu mercado a partir de sinais de comunidade e estrutura os resultados com SWOT, 5F e PESTEL |
| **oma-mobile** | Constrói apps mobile com Flutter, React Native ou Swift nativo |
| **oma-observability** | Roteia trabalho de observabilidade entre métricas, logs, traces, SLOs e forense de incidentes |
| **oma-orchestration** | Executa múltiplos agentes em paralelo via CLI |
| **oma-pdf** | Converte arquivos PDF para Markdown |
| **oma-pm** | Planeja tarefas, detalha requisitos e define contratos de API |
| **oma-qa** | Revisa mudanças quanto a correção, segurança OWASP, performance e acessibilidade |
| **oma-recap** | Resume seu histórico de conversas em resumos de trabalho por tema |
| **oma-refactor** | Refatora sem mudar o comportamento, com seleção de hotspots, testes de caracterização e passos pequenos só de refactor |
| **oma-scholar** | Busca literatura acadêmica e gera sidecars de artigos Knows com afirmações, evidências e revisão por pares |
| **oma-scm** | Gerencia branches, merges, worktrees e Conventional Commits |
| **oma-search** | Roteia cada consulta para a melhor fonte e informa de onde veio cada resultado e se ele foi de fato lido |
| **oma-security** | Varre código-fonte, skills de agentes e componentes MCP e valida achados; pen tests rodam só em uma plataforma fornecida e revisada pelo usuário |
| **oma-skill-creation** | Escreve e audita novas skills do OMA |
| **oma-slide** | Gera decks de apresentação HTML e exporta para PDF/PNG/PPTX |
| **oma-tf-infra** | Provisiona infraestrutura multi-cloud com Terraform |
| **oma-translation** | Traduz para que o resultado pareça escrito por um falante nativo |
| **oma-unslop** | Revê e simplifica o texto de interfaces e páginas de destino. |
| **oma-video** | Gera vídeos curtos, explicativos e demos por um pipeline HyperFrames que funciona mesmo sem chaves |
| **oma-voice** | Gera voiceovers e transcreve áudio no próprio dispositivo |

</details>

<a id="works-with"></a>
## Funciona com

Alvos de instalação: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode e ZCode. Conecte um runtime que você pulou com `oma link <vendor>`. Os runtimes diferem nos hooks que oferecem; a matriz completa está em [Agentes Suportados](./SUPPORTED_AGENTS.md).

- **Orca IDE:** o [OMA for Orca](../integrations/orca/README.md) adiciona um painel lateral e ações na paleta de comandos (Orca 1.4.197+ com plugins experimentais).
- **DeepSeek Harness:** o [OMA for DeepSeek Harness](../integrations/dsh/README.md) conecta as checagens do OMA por meio de um plugin do Cordis. Ele precisa de `oma` no seu `PATH`.

<details>
<summary>Logos dos runtimes (alvos de instalação mais Amp e DeepSeek Harness)</summary>

nativo = o oma grava os próprios arquivos de configuração do runtime; adaptador = o oma também adiciona shims de hook ou de agente. O Amp lê `.agents/skills/` por conta própria e não é um alvo de instalação.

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
<sub>compatível nativamente</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>compatível nativamente</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>lê .agents/skills</sub>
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

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& mais</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>Diferenças entre hosts: quais runtimes têm detecção de palavras-chave e o Stop gate</summary>

| Runtime | Detecção de palavras-chave | Stop gate |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | sim | sim |
| Cursor | sim | sim (volta como mensagem de follow-up) |
| Antigravity | sim | sim (roda os handlers via bun, não pelo wrapper `oma`) |
| OpenCode, Pi | sim | best-effort (o Pi precisa de uma build com `agent_settled`) |
| Kiro | sim | não: o Kiro ignora a saída do Stop hook |
| CommandCode | sem prompt hook | sim |
| GitHub Copilot | em parte: o Copilot descarta o texto do prompt hook | sim |
| Hermes, ZCode | sem hooks | sem hooks |

</details>

<a id="per-agent-models"></a>
<details>
<summary>Modelos por agente</summary>

O `model_preset` em `.agents/oma-config.yaml` escolhe qual modelo cada papel de agente usa. O padrão, `auto`, segue as próprias configurações de agente e de modelo do runtime em execução.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed` usa Claude para arquitetura, QA, PM e docs, e o `gpt-6.1-terra` do Codex para os papéis de implementação, então precisa tanto do Claude Code quanto do Codex CLI.
- `free` passa por um gateway FreeLLMAPI e precisa de `FREELLM_API_KEY` e de um servidor em execução.
- `kiro` não aparece no menu do instalador; defina-o no arquivo de configuração.
- `oma doctor --profile` imprime o modelo resolvido para cada papel.
- Guia completo: [Modelos por agente](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>Preciso de todas as skills?</strong></summary>

Não. Veja [Presets de skills](#install); `All` é o padrão seguro.

</details>

<details>
<summary><strong>Como sei que está funcionando?</strong></summary>

`oma doctor` mostra as skills instaladas e avisa quando os hooks não encontram o `oma`. Durante um workflow persistente, `oma state list` mostra a sessão ativa e `oma state get <sid>` mostra os eventos de gate dela. Também avisa quando a CLI é mais antiga que os assets do projeto.

</details>

<details>
<summary><strong>Ele gasta mais tokens?</strong></summary>

Normalmente, sim. As skills só são carregadas quando uma tarefa precisa delas, mas workflows multiagente e revisões com contexto novo gastam mais. No [teste com um único prompt](../benchmarks/README.md), uma build com o oma custou de 1,7x a 3,5x o Claude Code puro.

</details>

<details>
<summary><strong>O Stop hook continua bloqueando. Como eu saio?</strong></summary>

Envie "stop", "cancel" ou "workflow done" como a mensagem inteira (os outros idiomas suportados também funcionam), ou apague `.agents/state/<workflow>-state-<sid>.json`. Se você não fizer nenhum dos dois, ele se libera sozinho depois de 5 bloqueios sem uma mensagem sua e registra que o workflow falhou.

</details>

<details>
<summary><strong>Como atualizo ou desinstalo?</strong></summary>

`oma update` atualiza skills, workflows e hooks e mantém sua configuração (`--with-new-skills` adiciona as skills novas da release; `oma update mcp` escolhe de novo o browser MCP). `oma uninstall --dry-run` mostra o que seria removido; `oma uninstall` remove e mantém `oma-config.yaml`, `mcp.json` e as skills que você escreveu. Mais soluções: [Solução de problemas](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>O que o oh-my-agent deixa a cargo do modelo?</strong></summary>

O planejamento e a escolha do próximo passo ficam com o modelo do seu agente; o oma não tem um grafo de workflow fixo. O que o oma impõe fora do modelo: proteções de ferramentas (os guards de segredos e de busca), orçamentos, limites de retry e de parada, um event log e, quando você define um gate, uma parada que espera as suas próprias checagens passarem.

</details>

## Saiba mais

- **[Site de documentação](https://first-fluke.github.io/oh-my-agent/)**: guias, tutoriais e referência da CLI. Comece pelo [Início rápido](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/) e pela [Instalação](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/).
- **[Por que oh-my-agent](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: quando escolhê-lo e quais são os trade-offs
- **[Relatório de Benchmark](../benchmarks/README.md)**: builds de teste com oma, Claude Code puro, superpowers, ECC e oh-my-claudecode em um prompt, com método, pontuações, capturas e ressalvas
- **[Agentes Suportados](./SUPPORTED_AGENTS.md)**: matriz de suporte entre runtimes
- **[Documentação Detalhada](./AGENTS_SPEC.md)**: spec técnica e arquitetura
- **[Provedores de Capacidade](./capability-providers.md)**: `oma-code`, Serena, e configuração, roteamento e limites experimentais do Gortex e do Honcho

> Marque o projeto com uma estrela no GitHub:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> Template starter: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## Referências

<details>
<summary>Pesquisas em que este projeto se baseia (6 artigos)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## Licença

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
