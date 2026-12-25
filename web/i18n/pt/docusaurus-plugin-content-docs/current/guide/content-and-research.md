---
title: "Guia: Workflows de conteúdo e pesquisa"
sidebar_label: Visão geral
description: Escolha o caminho certo do oh-my-agent, com seus pré-requisitos, para extração de PDF, HWP e Office, voz, pesquisa acadêmica e na web, slides, imagens, vídeo, explicações de código, diagramas, pesquisa de mercado, recaps, tradução e escrita acadêmica.
---

# Workflows de conteúdo e pesquisa

Escolha pelo artefato de que precisa e use o menor comando ou ponto de entrada de skill que produza um resultado revisável. Use o guia vinculado quando um recurso tiver uma página própria.

| Necessidade | Ponto de entrada | Pré-requisitos | Primeiro resultado | Guia |
|---|---|---|---|---|
| Extrair um PDF | Skill `oma-pdf` ou os comandos `uvx opendataloader-pdf` abaixo | `uv` (para `uvx`), Java 11+; Bun para digitalizações em coreano e inglês | Markdown, texto, JSON ou um breve relatório de extração | [abaixo](#extract-pdf-content) |
| Extrair arquivos HWP, Word, Excel ou PowerPoint | Skill `oma-hwp` e `bunx kordoc@latest` | Bun | Markdown ou JSON/chunks estruturado | [abaixo](#extract-hwp-family-documents) |
| Falar ou transcrever áudio | `/oma-voice`, `oma voice` | Aplicativo Voicebox em `127.0.0.1:17493` ou VoiceStudio em `127.0.0.1:3900` | Áudio com manifesto ou `transcript.md` com manifesto | [abaixo](#generate-speech-or-transcribe-audio) |
| Encontrar e validar artigos | `oma scholar` | nenhum; opcionalmente `S2_API_KEY`, `OPENALEX_API_KEY` | Resultados de busca, um sidecar obtido ou um relatório de lint | [abaixo](#search-and-validate-scholarly-material) |
| Pesquisar na web ou obter uma página | Skill `oma-search`, `oma search` | opcionalmente Chrome, `curl_cffi` do Python, `yt-dlp`, `gh` (verifique com `oma search doctor`) | JSON no stdout | [Comandos da CLI: search](../cli-interfaces/commands.md#search) |
| Criar uma apresentação | Skill `oma-slide` e `oma slide` | Chrome ou `OMA_CHROME_PATH` | Slides HTML validados e exportações opcionais | [abaixo](#slides-and-presentations) |
| Gerar imagens | Skill `oma-image`, `oma image generate` | um entre `POLLINATIONS_API_KEY`, `codex login` ou um `agy` autenticado | Imagens com `manifest.json` em `.agents/results/images/` | [Geração de imagens](./image-generation.md) |
| Criar um vídeo curto, explicativo ou de demonstração | `/video`, `oma video` | Node.js 22+, FFmpeg e depois `oma video doctor --install` | Um diretório de execução em `.agents/results/videos/`; um MP4 depois de `oma video render` | [Geração de vídeo](./video-generation.md) |
| Explicar uma alteração ou um tópico em uma página | `/explain`, `oma explain` | git para o modo de alteração; `gh` para referências de PR | HTML autocontido em `.agents/results/explain/` | [Explicador de código](./code-explainer.md) |
| Um grafo de conhecimento interativo de uma base de código ou wiki | `/explain` (rota `understand-anything`) | um `.ua/knowledge-graph.json` existente para consultas; Bun (e Node.js 22+) para fazer o build do plugin | Um grafo de conhecimento em `.ua/`, um guia de onboarding, uma sobreposição de diff ou um dashboard em `127.0.0.1` | [Explicador de código](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Um diagrama de arquitetura interativo | `/architecture` (rota estrutural) | Node.js 18+ | Um bloco Mermaid e um `.archify.html` da skill upstream `archify` | [Motor de diagramas](./diagram-engine.md) |
| Pôster de stack tecnológica com logos de fornecedores | `/architecture` (rota stack) | Python 3.9+, rede para os logos | Bloco Mermaid, mais `.stack.html` da skill upstream stack-diagram | [Motor de diagramas](./diagram-engine.md#stack-posters-stack-diagram) |
| Pesquisa de mercado na comunidade | Skill `oma-market`, `oma market` | Python 3.12+ | Um brief em `.agents/results/market/` | [Pesquisa de mercado](./market-research.md) |
| Resumir conversas de agentes | `/recap`, `oma recap` | nenhum | JSON de recap pela CLI; um recap Markdown datado pelo `/recap` | [abaixo](#recap-agent-conversations) |
| Revisar ou corrigir textos de produto | `/unslop` | Skill `oma-unslop` | Apontamentos ou texto revisado | [Revisão de texto](../core-concepts/workflows.md#unslop) |
| Traduzir ou revisar prosa localizada | Skill `oma-translation` | nenhum | Texto no idioma-alvo ou revisão apoiada por evidências | [abaixo](#translate-or-review-localized-content) |
| Redigir ou auditar prosa acadêmica | Skill `oma-academic-writing` | nenhum | Rascunho, revisão ou relatório de conformidade com um Claim-Evidence Map | [abaixo](#draft-or-audit-academic-writing) |

Os comandos `oma` nomeados abaixo são comandos públicos registrados. `uvx`, `bunx` e `bun` são ferramentas externas de conversão documentadas por suas skills responsáveis. As demais [skills](../getting-started/glossary.md#skill) são pontos de entrada em linguagem natural ou slash commands; não existe um comando autônomo `oma pdf`, `oma hwp`, `oma translation` ou `oma academic-writing`.

## Extrair conteúdo de PDF {#extract-pdf-content}

Use a skill `oma-pdf` quando a entrada for um PDF e a saída precisar de uma estrutura legível por uma pessoa, um LLM ou um pipeline de recuperação. A skill verifica a camada de texto antes de escolher extração padrão ou marcada, ou uma rota de OCR para digitalizações.

Para uma verificação rápida da camada de texto, imprima um pequeno intervalo de páginas sem criar um arquivo de saída:

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Para extração em Markdown:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Escolha um intervalo com `--pages` para documentos grandes. Se a camada de texto estiver legível, mantenha a extração padrão. Se houver estrutura marcada, mas a ordem de leitura estiver ruim, tente novamente com `--use-struct-tree`; para tabelas quebradas, tente kordoc (`--ocr-mode off`), `--table-method cluster` ou `--markdown-with-html` antes de mudar para OCR.

Sem Java ou `uv`, um PDF com texto ainda é convertido com o kordoc. Ele pode perder alguns títulos e embaralhar a ordem do texto em páginas com várias colunas e caixas, portanto use a rota com Java quando puder. Mantenha `--ocr-mode off`: depois de baixado o modelo de OCR, o padrão também lê as imagens e pode levar 100 segundos em vez de 1,5.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

Para um PDF digitalizado ou baseado em imagens, verifique primeiro o idioma. O kordoc lê digitalizações em coreano e inglês sem servidor. Em outras escritas ele imprime caracteres sem sentido e ainda assim termina com sucesso. O texto coreano perde muitos espaços entre palavras.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Para qualquer outra escrita, ou para fórmulas e descrições de imagens, inicie o servidor híbrido e depois execute o conversor híbrido:

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

Em um segundo terminal, defina o diretório de saída e execute o conversor:

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

O artefato bem-sucedido é o arquivo Markdown ou de texto no diretório de saída selecionado, acompanhado da contagem de páginas e de eventuais observações de qualidade. PDFs criptografados exigem uma cópia desbloqueada ou uma senha. Arquivos grandes podem precisar de intervalos de páginas e diretórios de saída separados para que execuções repetidas não sobrescrevam o mesmo basename. Não trate palpites do OCR como fatos da fonte; informe tabelas incertas ou ausentes.

## Extrair documentos HWP e Office {#extract-hwp-family-documents}

Use `oma-hwp` para arquivos `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` e `.pptx`. Ele executa `kordoc` por meio do Bun e grava todas as tabelas como tabelas GFM com barras verticais. Ele lê esses arquivos e não os cria nem edita; um PPTX que vai virar apresentação pertence à `oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Use um diretório de saída explícito para um lote:

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

A saída padrão é Markdown. Para uma AST estruturada, use `bunx kordoc@latest "<input.hwp>" --format json`; para chunks orientados à recuperação, use `--format chunks`. As opções de conversão `--dedupe-headers`, `--keep-empty-cols` e `--inline-images` controlam casos comuns de tabelas e imagens. Verifique títulos, tabelas aninhadas ou mescladas, listas, imagens, notas de rodapé e links no resultado antes de passá-lo a outra skill.

`bun` e `bunx` são pré-requisitos; a primeira execução instala cerca de 400 MB. Uma saída vazia pode indicar conteúdo de imagem digitalizada; execute novamente com `--ocr-mode on`, que já traz OCR em coreano e inglês e baixa um modelo de cerca de 18 MB no primeiro uso. Para um documento HWP protegido por senha, passe a senha em `KORDOC_PASSWORD`; um arquivo do Office bloqueado não pode ser aberto. Material limitado por DRM pode continuar incompleto. Entradas PDF pertencem à `oma-pdf`.

## Gerar fala ou transcrever áudio {#generate-speech-or-transcribe-audio}

`oma voice` transforma texto em um arquivo WAV e um arquivo de áudio em uma transcrição, com o aplicativo local Voicebox ou um backend VoiceStudio:

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

Em um agente, `/oma-voice` escolhe a voz, pergunta o que precisa perguntar e executa estes comandos:

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

A fala precisa de um perfil de voz; a transcrição não. O Voicebox divide sozinho textos longos, então até 50.000 caracteres podem ser enviados como estão. Um arquivo de áudio é gerado sem ser reproduzido; somente a notificação é falada em voz alta. A transcrição aceita áudio de até 30 minutos. Os dois comandos gravam um manifest e, sem `--output-file`, colocam o resultado em `.agents/results/voice/`; as opções estão em [`oma voice`](../cli-interfaces/commands.md#voice). O modo de notificação normalmente fica no Voicebox Captures e não grava um arquivo de áudio local.

Notificações e vozes novas usam o endpoint MCP local do Voicebox, `http://127.0.0.1:17493/mcp`. A configuração do primeiro uso registra o Voicebox no agente, e o aplicativo desktop do Voicebox fornece os perfis de voz. A skill descobre os nomes reais das ferramentas MCP com `tools/list` e então usa `voicebox_speak` e `voicebox_list_profiles`. Se não houver perfil, crie um no Voicebox ou peça ao agente para desenhar um (clonar uma voz exige a permissão do dono). Se o servidor estiver indisponível, verifique o endpoint de saúde local e reinicie o Voicebox antes de tentar novamente.

Para usar o [VoiceStudio](https://github.com/debpalash/VoiceStudio), defina `voice.backend` como `voicestudio` em `.agents/oma-config.yaml`, ou mantenha `auto` para usar o VoiceStudio sempre que o Voicebox não estiver em execução. A skill carrega a skill upstream `voicestudio`, usa IDs de perfil do VoiceStudio e pede confirmação antes de clonar ou criar uma voz ou de baixar um modelo. A narração do `oma video` segue a mesma configuração.

## Pesquisar e validar material acadêmico {#search-and-validate-scholarly-material}

Use a CLI `oma scholar` para sidecars Knows e metadados de artigos. Search e resolve são operações de descoberta; `get` recupera um registro ou seção selecionada; `lint` é o gate de compartilhamento.

```bash
oma scholar search "vision language action" --limit 10
oma scholar search --year-min 2024 "vision language action"
oma scholar resolve "Attention Is All You Need"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
oma scholar lint --lenient paper.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml
```

`search` consulta o Knows e o OpenAlex juntos, e o Semantic Scholar quando o OpenAlex não tem resultado. `--section` pode solicitar `statements`, `evidence`, `relations`, `artifacts` ou `citation`. Use `--lenient` quando referências cruzadas pendentes forem esperadas durante uma montagem local; use `--fail-on-warning` para um gate estrito de CI. Um resultado de busca ou sidecar obtido é evidência de descoberta, não uma afirmação de que o artigo apoia cada conclusão. Gere ou revise um sidecar no agente e execute `oma scholar lint` antes de compartilhá-lo. `cite` imprime uma referência BibTeX, APA ou IEEE (`--style`) para um DOI ou `arXiv:<id>` a partir do registro da agência do DOI; um campo ausente no registro é omitido.

Se um serviço remoto atingir o tempo limite, tente uma consulta mais ampla ou permita o fallback da CLI; `--always-fallback` consulta o Semantic Scholar mesmo quando o OpenAlex tem resultados. Um 429 do Semantic Scholar pode ser um limite do pool anônimo; tente mais tarde ou defina `S2_API_KEY`. Sem chave, o OpenAlex permite cerca de 100 buscas por dia, compartilhadas por todos no seu endereço IP; uma `OPENALEX_API_KEY` gratuita dá 1.000 só para você. Se um sidecar tiver um erro de enum de proveniência, use `tool`, `person` ou `org`; se os avisos de densidade de relações permanecerem, adicione relações de evidência suportadas somente onde a fonte as sustenta.

## Slides e apresentações {#slides-and-presentations}

Use `oma-slide` quando o entregável for uma apresentação em palco fixo. A skill de autoria escreve fragmentos HTML em 1920×1080; a CLI valida a geometria, empacota o deck e o exporta.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Exporte somente depois da validação:

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Use `--slide <file>` para uma verificação de um único slide e `--report-file <path>` com saída JSON quando outro processo precisar dos achados. `slide import pptx <file>` inicia um workflow de importação; `slide asset fetch-video <url>` baixa um ativo de vídeo; `slide style list|preview|get <slug>` inspeciona estilos. A validação e a exportação exigem Chrome/puppeteer; defina `OMA_CHROME_PATH` quando o executável não for encontrado. Se a validação não convergir após três iterações de correção automática, use os achados de geometria informados para editar o fragmento afetado.

Em um PPTX, o texto fica em caixas de texto sobre uma imagem de cada slide, então você pode editá-lo. Um texto permanece na imagem quando uma caixa de texto não ficaria igual ao slide: texto girado, cortado, coberto, com sombra, justificado ou com gradiente, texto da direita para a esquerda e texto em SVG, canvas ou `content` do CSS. Formas, gráficos e marcadores de lista sempre fazem parte da imagem. A exportação informa quantos textos podem ser editados, quantos permaneceram na imagem e quais fontes eles usam. Um computador sem essas fontes mostra outra, e as linhas ficam mais longas ou quebram em outro ponto. Instale as fontes nele ou exporte com `--pictures-only`, que deixa todo o texto nas imagens.

### PowerPoint editável (rota native-pptx)

Quando o entregável precisa ser um arquivo PowerPoint editável, `oma-slide` muda para a rota `native-pptx`. A mesma rota preenche ou edita um PPTX existente preservando o design, transforma um PDF, DOCX, XLSX ou URL em um deck, monta uma marca, um estilo, um layout ou um template de deck reutilizável, e produz PPTX narrado ou MP4. Decks web, animados e do Canva continuam na rota HTML acima.

A rota executa a skill upstream [ppt-master](https://github.com/hugohe3/ppt-master) (MIT, de Hugo He) sem modificá-la. `oma-slide` usa a cópia instalada para o seu runtime; caso contrário, carrega para a tarefa [a versão que a OMA revisou](../core-concepts/skills.md#skills-from-other-repositories).

O ppt-master escreve páginas SVG e exporta formas DrawingML nativas, caixas de texto, gráficos e tabelas, então o PPTX fica na pasta `exports/` do projeto, em `.agents/results/slides/<session-id>/`. Os scripts Python precisam dos pacotes do `requirements.txt` da skill; `oma-slide` pergunta antes de instalá-los em um ambiente virtual `uv`. Se você recusar, ele oferece a rota HTML. As imagens de IA nessa rota são geradas com `oma-image`, e os gates e a tela de confirmação do próprio ppt-master decidem o restante do fluxo.

## Fazer recap de conversas de agentes {#recap-agent-conversations}

Use `/recap` (ou peça um recap ao agente) para resumos de trabalho baseados em evidências; ele executa `oma recap` para coletar o histórico. Uma data do calendário e uma janela móvel são entradas diferentes:

```bash
# A calendar day
oma recap --date "$(date +%F)" --json

# A week or any range of days, both ends included
oma recap --since 2026-12-21 --until 2026-12-25 --json

# A rolling 24-hour window ending now
oma recap --json

# A rolling multi-day window, capped at 30 days
oma recap --window 7d --tool claude,codex --json
```

Esses comandos imprimem o histórico coletado (texto no terminal por padrão, JSON com `--json` ou um gráfico de Gantt em Mermaid com `--mermaid`), e `--graph` abre um grafo interativo no navegador; a CLI em si não grava nenhum arquivo. O `/recap` salva o recap Markdown em `.agents/results/recap/`, normalmente como `{date}.md` para um recap diário ou `{start-date}~{end-date}.md` para um intervalo. O recap agrupa por conteúdo de trabalho, separa trabalho solicitado e em andamento de trabalho concluído e registra histórico ausente de ferramentas. Use `--top` ou `--sort` quando o relatório precisar de uma visão mais restrita. Se a CLI estiver indisponível, a skill pode usar o fallback documentado do histórico do Claude, mas a cobertura reduzida da fonte deve ser informada.

Use `oma retro` para uma retrospectiva de engenharia baseada em Git. Ela responde a uma pergunta diferente do recap de conversas e pode comparar janelas adjacentes com `--compare`.

## Traduzir ou revisar conteúdo localizado {#translate-or-review-localized-content}

Use `oma-translation` para strings de UI, documentação, relatórios, texto de marketing ou prosa acadêmica. Invoque-a em linguagem natural ou com o ponto de entrada da skill `/oma-translation`; não existe um comando público `oma translation`.

Forneça à skill a fonte, o locale de destino, o tipo de conteúdo e se a tarefa é tradução, revisão ou sincronização de diff da fonte. Ela carrega um perfil de idioma correspondente nos recursos da skill quando disponível, preserva placeholders, links, estrutura Markdown e sintaxe protegida e segue as traduções irmãs e o glossário do projeto. Para um documento longo ou uma revisão, também aplica a rubrica de tradução. Se não houver perfil para o destino, usa as regras compartilhadas e informa essa limitação uma vez.

Para documentação, traduza a página inglesa estável depois que seus anchors e exemplos de comando estiverem definidos. Mantenha nomes de CLI, flags, caminhos, variáveis de ambiente e blocos de código exatos; traduza a explicação ao redor e compare a estrutura da página-alvo com a inglesa. Um significado ambíguo da fonte deve ser sinalizado, não adivinhado silenciosamente.

## Redigir ou auditar escrita acadêmica {#draft-or-audit-academic-writing}

Use `oma-academic-writing` para ensaios, relatórios, revisões de literatura, análises, resumos executivos, conclusões e revisões, escritos no idioma em que serão entregues. Selecione um modo e forneça a rubrica ou as restrições da fonte:

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` retorna prosa, Writing Notes e um Claim-Evidence Map. `revise` retorna os blocos original e revisado com alterações concretas. `review` retorna achados PASS/FAIL sobre estrutura de frases, verbos, modalização, especificidade, padrões anti-IA, clareza de parágrafos, ritmo e alinhamento entre afirmações e evidências. A skill lê um rascunho existente inteiro para revise/review, enfraquece ou remove afirmações sem suporte e escreve no idioma em que o trabalho será entregue.

Use `oma scholar` para descoberta de fontes e evidências de sidecar antes de redigir. Se faltar uma citação ou rubrica, marque a afirmação como pendente ou peça a restrição ausente; não preencha a lacuna com uma fonte inventada. Devolva a prosa com o mapa de evidências ou o relatório de auditoria para que os leitores possam rastrear as afirmações.

## Lista de recuperação {#recovery-checklist}

| Sintoma | Próxima ação |
|---|---|
| A saída está vazia ou estruturalmente corrompida | Verifique o tipo de entrada e escolha o modo tagged, table ou OCR para PDFs; para HWP e Office, verifique o Bun e processe novamente as páginas apenas com imagens usando `--ocr-mode on`. |
| Uma skill local não consegue conectar | Verifique o serviço ou a CLI local responsável (`Voicebox`, `Chrome`, `uvx`, `bunx`) antes de alterar a solicitação de conteúdo. |
| Um resultado de pesquisa é superficial | Amplie a consulta, inspecione o estado do fallback/fonte e preserve a incerteza no relatório. |
| Uma exportação de slide falha | Execute `oma slide validate --workspace <dir> --output json`, corrija achados de geometria ou fonte e exporte novamente. |
| Um recap exagera a conclusão | Verifique novamente recibos e artefatos; um prompt ou uma chamada de ferramenta isolada não é evidência de conclusão. |
| Uma tradução altera a sintaxe do código | Restaure os nomes protegidos e execute novamente as verificações estruturais antes de revisar a qualidade da prosa. |
| A prosa acadêmica tem afirmações sem suporte | Remova ou modalize a afirmação, adicione evidência pelo caminho scholar e execute novamente o Claim-Evidence Map. |

## Próximos passos

- [Geração de imagens](./image-generation.md), [Geração de vídeo](./video-generation.md), [Explicador de código](./code-explainer.md), [Motor de diagramas](./diagram-engine.md) e [Pesquisa de mercado](./market-research.md) — os guias dos recursos da tabela acima
- [Comandos da CLI](../cli-interfaces/commands.md) e [Opções da CLI](../cli-interfaces/options.md) — os caminhos completos de CLI registrados e os aliases de opções
- [Referência de configuração](./configuration-reference.md) — as seções de configuração `pdf`, `hwp`, `voice` e `scholar`
