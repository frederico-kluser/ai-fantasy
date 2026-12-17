# MAT-03 — Verificar a dispensa de consultas em dados inéditos

Você é responsável por MAT-03 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — MAT-02, OBS-03
- **Branch** — `test/held-out-decision-routing`
- **Título do PR** — `test(eval): verify selective routing on unseen social cases`

## Objetivo

Meça quanta inferência pode ser evitada sem perda social relevante. A decisão final é por família e por tipo de rótulo. O teste de reserva é único para cada versão candidata.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e política congelada de MAT-02, reserva de DEC-02, registros de DEC-03, relatório de OBS-03 e seções 6 a 8 do ROADMAP. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Congele a política e registre as previsões de roteamento antes de abrir os gabaritos. Em executor remoto autorizado, compare os três braços na mesma reserva. Capture a referência integral do Decision 2 uma vez por repetição planejada e reutilize-a para estimar a política híbrida. Separe chamadas realmente pagas da economia estimada. Audite também amostra das dispensas e casos novos das cenas integradas. Aplique os limites da seção 7.

Fica fora desta tarefa usar o modelo como seu próprio gabarito, escolher sementes favoráveis ou aplicar uma promoção automática.

## Entregáveis

Entregue relatório por família com matriz de confusão, calibração, incerteza por história, custo bruto, custo simulado e decisões manter, dispensar ou inconclusivo. Preserve os resultados anteriores.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Examine um bloco com alta acurácia global e falha em recusa de contato.
- Compare cobertura de alta confiança com uma família inédita ou de baixo suporte.
- Considere ausência de probabilidades, revisão inesperada e teto esgotado antes do fim da reserva.

## Critérios de aceite

- [ ] Não há vazamento de família ou ajuste posterior na mesma reserva. Métricas de repetição e tamanho efetivo são independentes.
- [ ] Só famílias que cumprem todos os limites recebem recomendação de dispensa. Resultados parciais, instáveis ou sem custo confiável não autorizam promoção econômica.
- [ ] O cálculo distingue inferências físicas, questões no mesmo pedido, consultas evitáveis e economia observada. O estado e o replay não dependem do classificador.

## Cuidados

Uma reserva consultada passa a ser histórica. Se for preciso ajustar algo, uma nova avaliação confirmatória exige casos independentes.

Esta etapa prevê coleta em executor remoto controlado. Exija autorização de gasto e teto, prévia com os mesmos parâmetros e somente o SOM por OpenRouter via servidor. Se a coleta estiver suspensa, deixe os resultados em aberto. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
