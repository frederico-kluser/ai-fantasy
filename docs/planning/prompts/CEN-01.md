# CEN-01 — Especificar os oito pares de cenários

Você é responsável por CEN-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Base
- **Dependências diretas** — SIM-01
- **Branch** — `test/social-scene-pairs`
- **Título do PR** — `test(eval): define paired autonomous social scenarios`
- **Alternativas do caderno** — Q01-A, Q01-B, Q01-C, Q01-D, Q01-E, Q01-F, Q01-G

## Objetivo

Converta as sete cenas do HTML e o limite de conflito físico em casos reproduzíveis por NPCs. Comece por S01, em que o segredo pode permanecer guardado.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e eval/README.md, eval/scenes/, scripts/eval/scenes.ts, docs/planning/engine-simulation-choices.md e docs/architecture/presets.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Crie uma descrição de cada par S01–S08 com origem, elenco, rede de vínculos inicial, posição, assunto, informação por observador, fator A/B e sinal observável. Adapte apenas condições válidas dos roteiros existentes. Desligue o controle humano nos derivados e descarte falas prescritas. Separe exemplos de fronteira com pré-condições fixas das simulações espontâneas.

Fica fora desta tarefa mudar a política de decisão para fazer as cenas acontecerem ou sobrescrever o ouro existente.

## Entregáveis

Entregue definições novas em eval/social/scenes/, índice dos pares, identificador de família e tabela de quais dados mudam. Preserve os 20 arquivos de origem e seus ouros.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare a versão de S01 em que Lina ouve um fragmento com a de acesso direto.
- Compare 72 horas juntos e separados em S02 com o mesmo passado.
- Faça S04 sem oportunidade e S08 além do alcance. Inclua um controle de S07 sem tensão.

## Critérios de aceite

- [ ] Há oito pares A/B. Um diff de entradas de cada par isola uma causa declarada, com efeitos derivados identificados.
- [ ] Nenhuma abertura exige ação humana, fala gerada ou resultado predeterminado. Casos de fronteira estão identificados separadamente.
- [ ] Todas as variantes e paráfrases da mesma família ficam numa única partição. IDs, sementes e limites bastam para reconstruir o par.

## Cuidados

Um episódio raro pode não surgir no lote. Use o caso de fronteira para verificar a regra e o espontâneo para estimar frequência.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
