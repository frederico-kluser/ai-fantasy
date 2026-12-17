# OBS-01 — Explicar atos, ausências e circulação de fatos

Você é responsável por OBS-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Medição
- **Dependências diretas** — SIM-01
- **Branch** — `feat/social-decision-traces`
- **Título do PR** — `feat(engine): expose passive traces of social decisions`
- **Alternativas do caderno** — Q08-A, Q08-B, Q08-C, Q08-E

## Objetivo

Reconstrua por que um NPC agiu ou ficou de fora sem mudar a simulação. Explique a decisão de Cid antes de ajustar sua iniciativa.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/choice.ts, turns/actor.ts, turns/urge.ts, acts/perspectives.ts, scene/events.ts e session/hash.ts em packages/engine/src/. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Exponha, sob demanda, elegibilidade, vontades, candidatos descartados por regra, até cinco finalistas, termos de utilidade, pesos, sorteio já consumido e ação escolhida. Distinga quem não podia agir, quem perdeu a vez e um silêncio sustentado por regra explícita. Vincule perspectivas, cópias de fatos e deltas dirigidos ao evento de origem. Marque como desconhecida qualquer causa ausente no motor.

Fica fora desta tarefa adicionar I/O ao motor, sortear novamente ou inferir intenção a partir da mera ausência de fala.

## Entregáveis

Defina o registro de diagnóstico versionado, sua projeção externa e dois exemplos, um de Cid e outro do segredo. A persistência fica no executor, fora do estado canônico.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare a mesma execução com diagnóstico ligado e desligado.
- Reconstrua um empate de utilidades e uma perda de vez sem consumir números adicionais.
- Rastreie a transmissão de um fato direto e um trecho ouvido à distância.

## Critérios de aceite

- [ ] Os dois modos conservam todos os hashes, eventos canônicos, sorteios e a sua ordem.
- [ ] Os pesos e o índice registrado permitem reconstituir o vencedor. Cada ausência tem evidência ou causa desconhecida.
- [ ] A visão de um observador exclui estados privados alheios. O diagnóstico integral fica separado da entrada enviada a um modelo.

## Cuidados

O registro completo cresce com os participantes. Mantenha uma opção resumida e detalhe sob demanda.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
