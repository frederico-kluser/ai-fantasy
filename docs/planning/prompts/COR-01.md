# COR-01 — Antecipar a urgência e localizar a emoção

Você é responsável por COR-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MAT-01
- **Branch** — `feat/body-and-emotion-pressure`
- **Título do PR** — `feat(engine): stage physical urgency and directed emotions`
- **Alternativas do caderno** — Q06-A, Q06-B, Q06-C, Q06-D, Q06-H

## Objetivo

Observe o que muda antes que Iara saia. A vontade de receber uma resposta compete com o desconforto até o limite físico já definido.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e character/body.ts, character/emotions.ts, character/drive-tick.ts, signals/emission.ts e turns/departures.ts em packages/engine/src/, S05. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Introduza faixas de urgência para priorizar fechamento e reduzir novos assuntos, preservando o alívio crítico. Vincule a reação ao episódio e à pessoa relevante. Separe recuperação de susto, vergonha e ressentimento. Modele o esforço de disfarce e seus sinais como evidência falível. Faça ablações entre fisiologia, emoção dirigida e sinais.

Fica fora desta tarefa substituir o sistema fisiológico, adicionar dano corporal ou tornar urgência uma despedida obrigatória.

## Entregáveis

Documente faixas, duração, alvos, recuperação e o caminho de saída. Entregue um traço da primeira decisão afetada e dos casos sem saída observada.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Varie somente o estado de Iara no par 17/18. Depois varie o valor social da resposta aguardada.
- Compare rota livre e rota bloqueada no limite crítico.
- Alterne ofensor, pessoa de apoio e pessoa alheia. Repita com o mesmo sinal de nervosismo em alguém sincero.

## Critérios de aceite

- [ ] Há uma medida anterior à saída, como redução do peso de um assunto novo. Uma execução sem partida no limite continua registrada.
- [ ] A necessidade crítica tem prioridade quando existe caminho. Um bloqueio não causa teletransporte ou ato inválido.
- [ ] Toda mudança de emoção tem causa, direção e recuperação limitadas. Um sinal involuntário isolado não prova intenção.

## Cuidados

Pressa antecipada demais empobrece a conversa. Compare duração e respostas interrompidas além da taxa de saída.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
