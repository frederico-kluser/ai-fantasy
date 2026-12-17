# GRP-02 — Separar conversas, atenção e privacidade

Você é responsável por GRP-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — GRP-01, MEM-01, COR-01
- **Branch** — `feat/selective-group-attention`
- **Título do PR** — `feat(engine): separate attention across nearby conversations`
- **Alternativas do caderno** — Q05-E, Q05-G, Q05-H, Q06-E, Q06-F, Q06-G

## Objetivo

Permita que dois pares compartilhem a cena, ouçam trechos diferentes e voltem a se misturar quando uma pista chamar a atenção.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e space/hearing.ts, space/sight.ts, space/movement.ts, acts/perspectives.ts, context/threat.ts e turns/departures.ts em packages/engine/src/, S06. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Separe alcance físico, atenção e retenção. Compare distância, ruído, abrigo e presença de alguém querido ou temido em pares distintos. Para assuntos reservados, pese esperar, deslocar-se ou desistir com limite de tentativas. Preserve a ordem canônica de turnos e permita dispersão gradual. Registre o que provocou uma troca de interlocutor.

Fica fora desta tarefa criar threads concorrentes dentro do estado da cena, inventar clima não suportado sem especificação ou simular um mundo contínuo.

## Entregáveis

Entregue filtros de percepção por pessoa, regras de privacidade e dispersão, custos de movimento e exemplo de cruzamento entre dois assuntos.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Posicione dois pares perto e longe com conteúdo idêntico. Deixe uma pessoa distraída ao alcance.
- Compare chuva, ruído e abrigo em controles separados, com apoio próximo ou distante.
- Remova a posição reservada disponível. Introduza uma pergunta antes e depois de uma despedida.

## Critérios de aceite

- [ ] Estar perto não concede conhecimento integral. Cada mudança de conversa é explicável por pistas disponíveis.
- [ ] A procura por privacidade tem limite e saída alternativa. Um participante ausente deixa de receber informações novas.
- [ ] Mesmo com dois assuntos simultâneos há uma ordem estável de eventos por passo. O replay conserva escolhas, destinos e perspectiva.

## Cuidados

Mais observadores aumentam comparações por turno. Meça o custo por observador e evite percorrer repetidamente o histórico inteiro.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
