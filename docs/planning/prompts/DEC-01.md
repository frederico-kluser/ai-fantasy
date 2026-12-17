# DEC-01 — Unificar a avaliação remota em Decision 2

Você é responsável por DEC-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — SIM-01
- **Branch** — `feat/decision-evaluation-profile`
- **Título do PR** — `feat(eval): pin typed evaluations to the configured decision model`

## Objetivo

Garanta que todo teste da nova rodada que precise de inferência use exclusivamente o SOM solicitado. Faça o inventário dos modelos e rotas antes de alterar a configuração. D-35 já fixou o padrão do servidor.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e apps/server/src/config.ts, apps/server/src/ai.ts, packages/ai/src/openrouter/decisions.ts, packages/ai/src/answers.ts, scripts/eval/live.ts e docs/architecture/ai-integration.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Classifique usos ativos, falsos sintéticos, gravações históricas e fluxos fora do escopo. Aponte todos os casos ativos de decisão para uma configuração única. Preserve os originais com sua proveniência e separe os testes históricos. Especifique uma entrada de avaliação restrita ao processo do servidor em loopback para o Prompt Builder, com destino fixo, esquema fechado e perfil independente da encenação. Faça a correspondência entre ID solicitado, revisão resolvida e política de revisões permitidas. Atenção ao executável do Prompt Builder identificado pelo where.sh. Confira se ele respeita OPENROUTER_DECISIONS_URL e se a rota de saída é a v1. Uma configuração implícita pode apontar para alpha.

Fica fora desta tarefa trocar o modelo de texto do produto, converter testes aritméticos em consultas de rede ou usar IA real no CI.

## Entregáveis

Entregue inventário por caminho, perfil de avaliação, contrato de transporte e plano de transição de fixtures. Documente o encaminhamento para a rota v1 e o bloqueio de chamadas a chat.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Rejeite um substituto, um alias móvel, uma revisão inesperada e uma tentativa de usar chat.
- Exercite chaves de pergunta remapeadas, recusa parcial, ausência de probabilities e resposta com erro em HTTP 200.
- Confira a fronteira entre uma resposta de score já indexada no fio e a escala 2–10 do adaptador do produto.

## Critérios de aceite

- [ ] Todo caso de teste com inferência ativa usa google/gemini-decision-2 pelo servidor e POST /api/v1/decisions. Nenhum modelo auxiliar é acionado.
- [ ] Modelo, revisão, provedor disponível, versão da pergunta, uso e erro ficam rastreáveis. Falhas não alteram cenas ou hashes.
- [ ] Nenhuma chave real alcança o navegador, o motor, arquivos de teste ou os relatórios. Gravações antigas continuam atribuídas ao modelo correto.

## Cuidados

A restrição a um modelo reduz a cobertura durante indisponibilidade. Encerre a célula sem resultado válido e preserve a execução simbólica.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
