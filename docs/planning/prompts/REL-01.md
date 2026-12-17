# REL-01 — Emitir o parecer independente do motor

Você é responsável por REL-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Síntese
- **Dependências diretas** — OBS-03
- **Branch** — `docs/social-engine-evidence`
- **Título do PR** — `docs(eval): report social simulation evidence by scenario`

## Objetivo

Entregue um parecer útil mesmo se o lote pago estiver suspenso. Explique em linguagem de produto o que passou a ser possível e o que continua sem demonstração.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e relatórios de OBS-02 e OBS-03, docs/engineering/evaluation.md, docs/evaluation/2026-12-17.md e seção 8 do ROADMAP. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Selecione para cada cenário um episódio representativo e uma exceção. Compare cegamente as versões quando houver material humano disponível, apresente critérios por família e marque conclusões sustentadas, inconclusivas e regressões. Indique como desfazer cada mudança problemática sem apagar a referência.

Fica fora desta tarefa declarar naturalidade comprovada, ativar política de roteamento ou decidir lançamento do produto.

## Entregáveis

Entregue relatório em docs/evaluation/ com decisão por regra, lista priorizada de pendências, casos reproduzíveis e situação do ramo de IA. Atualize o estado da entrega no ROADMAP.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Confira se uma melhora média esconderia uma quebra de perspectiva em S01.
- Verifique se uma saída física foi confundida com paz social.
- Revise o relatório sem dados pagos e sem notas humanas.

## Critérios de aceite

- [ ] Todas as oito famílias e os oito temas do HTML recebem resultado, limitação ou justificativa explícita de adiamento.
- [ ] Nenhum parecer favorável convive com violação de invariantes na respectiva versão. A falta de avaliação humana está visível.
- [ ] O relatório é utilizável sem Decision 2 e registra zero inferências no ciclo do motor. EVAL-03 histórica e PERF-01 conservam estados próprios.

## Cuidados

O parecer técnico pode sair antes do estudo de custo. A conclusão deve indicar exatamente quais dimensões ainda dependem de dados.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
