---
title: Padrões importantes
description: Os padrões do oh-my-agent que influenciam roteamento, seleção de modelos, providers, atualizações, telemetria, MCP do navegador, transporte Serena e recuperação de workflows.
---

# Padrões importantes

Esses padrões se aplicam ao runtime OMA instalado. Carregar uma skill com
`skills use` fornece instruções sem configurar hooks do projeto, providers
ou serviços. Comece por [Escolher uma configuração](./choose-setup.md) para selecionar esse caminho
de tarefa ou uma instalação do runtime.

Os padrões são escolhidos para tornar o primeiro projeto utilizável e manter estável a configuração pertencente ao usuário. Eles são resolvidos em runtime, portanto uma chave omitida pode se comportar de forma diferente de um valor vazio explícito. Comece aqui quando o harness funciona, mas se comporta de maneira inesperada.

## Padrões que influenciam a primeira execução

| Área | Padrão | Consequência | Substituição |
|---|---|---|---|
| Idioma das respostas | Idioma salvo; caso contrário, o idioma do sistema; fallback `en` | A instalação detecta o idioma sem perguntar. Locales regionais são mapeados para um idioma base compatível, como `ko_KR.UTF-8` → `ko`; locales sem suporte usam `en`. O idioma do prompt do usuário tem prioridade sobre essa configuração. | `language` em `.agents/oma-config.yaml` |
| Roteamento de modelos ([preset de modelo](./glossary.md#model-preset)) | `auto` | Usa a configuração nativa de agente do runtime atual. Runtimes desconhecidos recorrem a `agents.default.cli` quando definido. | `model_preset`, `agents.default.cli` ou `agents.<id>` |
| Conteúdo de skills ([preset de skills](./glossary.md#skill-preset)) | Seleção interativa; `all` para configuração sem supervisão, salvo se `--preset` for informado | Um preset seleciona skills. Arquivos compartilhados, todas as definições de workflows e agentes, hooks e a configuração de providers continuam fazendo parte da instalação do runtime; as demais skills existentes são mantidas. | `oma install --preset <name>`; consulte [limites dos presets](./installation.md#presets) |
| Inteligência de código ([provider de capacidade](./glossary.md#capability-provider)) | `serena` | Uma instalação nova tenta instalar Serena e configura sua integração MCP. | `providers.code_intelligence: gortex` ou `serena` |
| Guard de busca de código | `block` | Enquanto um provider de inteligência de código estiver configurado, um hook PreToolUse nega `Grep`/`Glob` nativos e buscas recursivas no shell (`rg`, `grep -r`, `find -name`) e direciona o agente para as ferramentas do provider. Buscas restritas a exclusões confirmadas ou a caminhos fora do projeto são permitidas. O hook não divulga nenhuma forma de contornar a regra para o código-fonte do projeto. | `providers.code_intelligence_guard: off` |
| Role guard | ativado | No Claude Code e no Codex, um hook PreToolUse recusa edições do projeto por papéis que só revisam ou pesquisam, e edições de `.agents/` por qualquer papel. Os arquivos de resultado deles são permitidos. Uma edição feita por um comando de shell não é vista. | `role_guard.enabled: false` |
| Memória semântica | `agentmemory` | A instalação e a atualização reutilizam um endpoint AgentMemory saudável ou instalam e iniciam o serviço local gerenciado. Se a instalação, a inicialização ou a verificação de integridade do AgentMemory falhar, `oma install` e `oma update` mostram um aviso e ainda assim terminam; execute `oma memory status` e `oma memory setup --start` para repará-lo. Endpoints personalizados explícitos são verificados sem substituição. | `providers.semantic_memory: honcho` ou `none`; `OMA_NO_AGENTMEMORY=1` pula a configuração do AgentMemory. |
| Busca web | `native` | A busca usa o canal web nativo do runtime, a menos que um provider seja selecionado. | `providers.web` |
| Provider de documentação | `context7` | A consulta de documentação usa o provider Context7 quando uma skill solicita isso. | `providers.docs` |
| Telemetria | desabilitada | O OMA escreve configurações de opt-out do vendor durante o link. | `telemetry: true` |
| Atualização automática da CLI | habilitada | A CLI verifica atualizações, salvo se desabilitada. Quando os recursos do projeto são mais novos que a CLI, os hooks avisam o agente e atualizam apenas a CLI em segundo plano. | `auto_update_cli: false` |
| Formato de data | `ISO` | Datas usam formato ISO quando o projeto não define formato. | `date_format: US` ou `EU` |
| Fuso horário | fuso do sistema | Horários agendados e informados seguem o host quando `timezone` é omitido. | `timezone: Australia/Sydney` (ou outro nome IANA) |
| Transporte Serena | `bridge` | Sessões compartilham um servidor Serena por projeto. A bridge é o único caminho: ela reinicia sozinha um daemon que morre no meio da sessão e não há fallback automático para stdio. | `serena.mode: stdio` |
| Atualização automática do Serena | habilitada | `oma update` atualiza a ferramenta Serena local quando possível. | `serena.auto_update: false` |
| Confiança de projetos do Serena | confiar em todos os projetos | Em configurações novas do Serena 2.x em que `trusted_project_path_patterns` está ausente ou vazio, o OMA define `["**"]` para que os `ls_specific_settings` do projeto sejam aplicados. Confiar em um projeto também permite seu `activation_command`; padrões definidos pelo usuário nunca são sobrescritos. | `serena.trust_all_projects: false` |
| MCP do Browser DevTools | não definido | Entradas existentes do navegador são preservadas; uma instalação interativa nova oferece `aside`. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]` ou `[]` |
| Serena Reaper | caminho agendado desabilitado | `serena_reaper.enabled: false` mantém a limpeza periódica inativa. `oma serena reap` interativo continua funcionando. | `serena_reaper.enabled: true` e `oma serena reaper enable` |

Os nomes e padrões dos providers vêm dos loaders de runtime e dos prompts do instalador. O arquivo de configuração gerado pelo instalador inclui comentários para as seções disponíveis; use esses comentários como guia do schema da versão.

## Precedência da configuração

O OMA carrega os padrões globais de `$OMA_HOME/.agents/` (padrão `~/.oma/.agents/`) e, em seguida, sobrepõe a configuração compartilhada do `.agents/` de projeto mais próximo e seu arquivo local. Raízes de projeto ancestrais diferentes não são mescladas. `OMA_MODEL_PRESET` substitui `model_preset` depois do carregamento dos arquivos. Uma configuração local inválida interrompe o carregamento. Em cada escopo, `oma-config.local.yaml` tem prioridade sobre `oma-config.yaml`.

O roteamento de modelos tem dois casos especiais antes da ordem de presets fixos:

- Com `model_preset: auto`, usa-se a configuração nativa de agente/modelo do runtime atual. Substituições explícitas em `agents.<id>` continuam tendo precedência; um runtime desconhecido pode usar `agents.default.cli`.
- Com `model_preset: free` (ou qualquer outro provider de LLM `providers.<name>`), os spawns filhos usam esse gateway. `providers.free.default_model` seleciona o modelo do gateway e substitui os pins de modelo por agente; quando omitido, usa-se `FREELLM_MODEL` ou o fallback `auto` do provider.

Para um preset fixo, a ordem efetiva é:

1. Substituição explícita em `agents.<id>`.
2. Entrada do preset integrado para o papel. Um papel que o preset não lista segue o runtime, como em `auto`.

`agents.default.cli` é lido apenas por `oma agent spawn`: indica o vendor a iniciar quando o runtime é desconhecido. `custom_presets` e `agents.orchestrator` não são mais lidos; `oma doctor` os aponta quando um arquivo de configuração ainda os contém.

O preset `free` fornece padrões para as três configurações de provider: `base_url` é `http://127.0.0.1:31415/v1`, `api_key_env` é `FREELLM_API_KEY` (com `FREELLMAPI_API_KEY` aceito como alias de compatibilidade) e `model` é `auto`. Ainda é necessária uma chave utilizável na variável selecionada; não há fallback de vendor. Defina esses valores em `oma-config.local.yaml` quando devem ficar na máquina, ou use `FREELLM_BASE_URL` e `FREELLM_MODEL` para substituições no nível do processo.

## Padrões com consequências inesperadas

Uma chave `mcp.devtools_browsers` omitida significa “deixar as entradas atuais do navegador como estão”. Uma lista vazia explícita remove as entradas durante a reconciliação. Processos MCP de navegador rodam por sessão de agente; habilite-os somente quando a tarefa controlar um navegador.

O modo Serena padrão `bridge` reduz processos duplicados do servidor de linguagem quando vários agentes trabalham no mesmo projeto. Não há fallback automático para stdio: a bridge é o único caminho e se recupera sozinha — se o daemon compartilhado morre no meio da sessão, ela inicia outro e reinicializa a sessão, e enquanto o Serena está indisponível o guard de busca de código deixa de bloquear a busca nativa. `stdio` continua sendo uma opção explícita para isolamento estrito de processos. O Serena recupera sozinho os processos filhos do language server na próxima tool call; o memory reaper é separado e não precisa ser habilitado no uso normal.

O Serena 2.x deixa `trusted_project_path_patterns` vazio em configurações novas, o que significa que os `ls_specific_settings` no nível do projeto (incluindo as configurações de SDK do Dart e análise preguiçosa do OMA) são ignorados. O OMA confia em todos os projetos por padrão, escrevendo `trusted_project_path_patterns: ["**"]` apenas quando a chave está ausente ou vazia; os padrões existentes do usuário são preservados. Como projetos confiáveis também podem executar um `activation_command`, defina `serena.trust_all_projects: false` em `oma-config.yaml` se quiser que o OMA não gerencie a confiança.

A configuração padrão de telemetria é opt-out. Definir `telemetry: true` remove as entradas de opt-out do OMA no próximo link/update, o que pode reativar recursos do vendor que dependem de telemetria. Essa configuração controla alterações da integração do vendor; não altera os arquivos de custo da sessão que o OMA grava para sua própria contabilidade.

O relatório de uso do Serena é separado e vem desativado por padrão: o OMA define `SERENA_USAGE_REPORTING=false` para o Serena que ele inicia e nas entradas MCP `stdio` que grava. Para manter o relatório, defina a variável como `true` no seu ambiente ou no bloco `env` da entrada MCP do Serena, que tem precedência ali.

## Caminhos de recuperação

| Sintoma | Verificar primeiro | Recuperação |
|---|---|---|
| Arquivos do vendor estão desatualizados | `oma doctor` e `oma link --dry-run` | Execute `oma link <vendor>` depois de editar `.agents/`; mantenha o SSOT como fonte. |
| Um modelo não é aceito | `oma doctor --profile` | Troque para `auto`, use um preset integrado ou defina um slug sob `models:`. |
| Ferramentas Serena expiram | `oma doctor` e a seção do provider | Tente `serena.mode: stdio`; se o problema for pressão de memória, faça preview com `oma serena reap --dry-run`. |
| Um [workflow persistente](./glossary.md#persistent-workflow) não para | `.agents/state/*-state.json` | Diga `workflow done`; inspecione o arquivo de estado somente se o workflow não tiver feito a limpeza. |
| Um reaper agendado não faz nada | Seção Serena Reaper do `oma doctor` | Defina `serena_reaper.enabled: true` e execute `oma serena reaper enable`. |
| A configuração local quebra a inicialização | Caminho do erro exibido por `oma doctor` | Corrija ou remova o overlay local. |

Continue com [Instalação](./installation.md), [Modelos por agente](../guide/per-agent-models.md) ou [Semântica de configuração OMA](../guide/oma-config-semantics.md). Para problemas não listados aqui, consulte [Solução de problemas](../guide/troubleshooting.md).
