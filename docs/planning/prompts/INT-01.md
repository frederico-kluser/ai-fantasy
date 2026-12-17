# INT-01 — Manter intenções e mudar de estratégia

Você é responsável por INT-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MAT-01
- **Branch** — `feat/short-social-intentions`
- **Título do PR** — `feat(engine): carry short social intentions across turns`
- **Alternativas do caderno** — Q02-A, Q02-B, Q02-C, Q02-D, Q02-E, Q02-F, Q02-G

## Objetivo

Permita que um pedido de desculpas sobreviva à entrada de uma terceira pessoa. O interesse pode competir com vergonha e receio de rejeição. Um silêncio passageiro e uma negativa definitiva precisam produzir oportunidades distintas.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/build.ts, decision/biases.ts, acts/obligations.ts e scene/state.ts em packages/engine/src/, Q02 e S03. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Defina objetivo, alvo, motivo, contexto de privacidade, evidência de reação, prazo e encerramentos. Dê peso à retomada somente quando o NPC puder agir. Compare insistir, adiar, esclarecer e desistir. Modele autocontrole como limite recuperável e preferências de perfil como influência limitada. Registre a transição e a estratégia sem ler o futuro.

Fica fora desta tarefa criar roteiros de fala, garantir uma reconciliação ou tratar a intenção como obrigação do destinatário.

## Entregáveis

Entregue ciclo de vida da intenção, condições de fim, alteração de utilidade e compatibilidade de estado, hash e replay. Documente campos novos antes da implementação.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Interrompa Iara com a chegada de Nilo e depois libere a conversa privada.
- Compare uma resposta definitiva com um adiamento e com a ausência de oportunidade até o prazo.
- Aplique provocações sucessivas com e sem pausa. Compare dois perfis nos mesmos termos.

## Critérios de aceite

- [ ] Uma intenção possui origem e prazo finito. Resolução, recusa definitiva ou expiração encerram a retomada automática.
- [ ] O motivo da estratégia se reconstrói a partir das pistas do autor. Mudanças privadas de outro NPC isoladamente não alteram a previsão.
- [ ] As obrigações de resposta continuam com a regra vigente. O histórico da intenção é reproduzível e não força repetição.

## Cuidados

Persistência dá continuidade e pode virar insistência. Registre quantas oportunidades ainda eram válidas a cada retorno.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
