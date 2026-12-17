# PAR-01 — Distribuir pares e consolidar resultados em ordem estável

Você é responsável por PAR-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Medição
- **Dependências diretas** — CEN-01, OBS-01
- **Branch** — `feat/parallel-social-evaluations`
- **Título do PR** — `feat(eval): schedule isolated simulation pairs deterministically`

## Objetivo

Distribua os pares por trabalhadores independentes. A ordem em que terminam precisa ser irrelevante para o resultado.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e scripts/eval/run.ts, scripts/eval/archive.ts, scripts/eval/transcript.ts, packages/engine/src/session/log.ts e packages/engine/src/session/replay.ts. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Construa um manifesto ordenado com chaves de caso, versão, variante, semente e repetição. Mantenha A/B na mesma unidade de trabalho, encontros de uma campanha em série, geradores independentes e uma pasta por unidade. Execute os pares independentes em paralelo, com limite configurável. Consolide por chave estável e use gravação atômica com retomada e detecção de duplicatas. A fila paga é separada. Comece com dois trabalhadores para os pares independentes. Preserve a fila restrita de inferência e isole a medição do tempo por passo.

Fica fora desta tarefa paralelizar passos da mesma conversa, misturar campanhas ou criar um job pago no CI.

## Entregáveis

Entregue plano de distribuição, executor remoto da simulação simbólica, índice de artefatos e relatório de progresso por par. Registre o procedimento de retomada.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare o mesmo manifesto com 1 e 2 trabalhadores e ordem de término invertida.
- Interrompa depois de A, retome B e preserve A, distinguindo erro de ausência de saída.
- Entregue duas respostas para a mesma chave com conteúdos conflitantes e omita um par.

## Critérios de aceite

- [ ] Os resultados simbólicos, contagens, hashes e causas de parada são idênticos entre escalas. Tempos e IDs operacionais ficam separados.
- [ ] Cada par aparece uma vez no resultado ou figura como incompleto. Duplicata divergente impede a consolidação.
- [ ] Nenhum trabalhador compartilha RNG, salva na pasta de outro ou faz chamadas pagas. O limite simultâneo é respeitado.

## Cuidados

Mais paralelismo melhora vazão e pode distorcer tempos por passo. Reserve a medição de latência para execução isolada.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
