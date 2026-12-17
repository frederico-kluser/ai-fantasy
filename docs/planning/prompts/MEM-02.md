# MEM-02 — Distinguir dúvida, engano, mentira e retratação

Você é responsável por MEM-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MEM-01
- **Branch** — `feat/social-belief-revision`
- **Título do PR** — `feat(engine): revise conflicting beliefs by source and evidence`
- **Alternativas do caderno** — Q04-B, Q04-D, Q04-E, Q04-F, Q04-G

## Objetivo

Permita que uma pessoa sustente versões incompatíveis até obter evidência suficiente. A mesma notícia falsa pode vir de erro sincero ou distorção deliberada.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e acts/lies.ts, acts/appraisal.ts, memory/fact.ts, memory/record.ts e continuity/gap.ts em packages/engine/src/, S01 e S06. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Separe crença privada, versão comunicada e impressão do ouvinte. Pese independência da fonte, credibilidade por assunto e recência com inteiros limitados. Preveja revisão, retratação dirigida e esquecimento de detalhe antes da impressão emocional. Defina limite para versões concorrentes e desempate estável. Use uma nova evidência para reabrir uma controvérsia encerrada.

Fica fora desta tarefa introduzir um detector infalível de mentiras ou alterar toda a rede de crenças ao corrigir uma pessoa.

## Entregáveis

Entregue política de revisão e descarte, trilha por versão e efeito observado de uma correção que alcança apenas parte do grupo.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Troque a intenção privada do informante mantendo o testemunho perceptível idêntico.
- Inverta a ordem de duas versões e acrescente uma fonte independente.
- Envie uma retratação só a Lina. Compare a memória dela e a de Nilo após o intervalo.

## Critérios de aceite

- [ ] Nenhum observador detecta uma mentira por acesso à intenção oculta ou por um sinal isolado.
- [ ] A contribuição de rumores com a mesma origem é limitada. Toda alteração de confiança aponta para uma evidência disponível e assunto pertinente.
- [ ] A correção alcança somente destinatários informados. A memória respeita limites, conserva rastreabilidade e não recria detalhes esquecidos.

## Cuidados

Hipóteses demais aumentam o custo e a chance de discussões circulares. Faça os limites aparecerem no diagnóstico.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
