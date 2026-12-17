# VIN-02 — Avaliar saudade, reputação e mudança de personalidade

Você é responsável por VIN-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — VIN-01, GRP-01
- **Branch** — `feat/directed-social-history`
- **Título do PR** — `feat(engine): learn from directed relationships across reunions`
- **Alternativas do caderno** — Q07-C, Q07-D, Q07-E, Q07-F, Q07-G, Q07-H

## Objetivo

Verifique se a ausência muda especificamente a procura por uma pessoa. Estude como testemunhos, lealdades divididas e estratégias aprendidas alteram o reencontro.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e continuity/gap.ts, personality/tendencies.ts, personality/crystallization.ts, generation/history.ts e generation/validate.ts em packages/engine/src/, S02. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Crie pares com perfis iguais e histórias compatíveis de ajuda, ruptura ou dívida. Atribua reputação somente a observadores e destinatários de relatos. Modele preferência por estratégia por vínculo, recuperação após experiência contrária e diferença entre tendência e traço consolidado. Meça uma mudança por vez antes de combinar os fatores.

Fica fora desta tarefa propagar reputação global, cristalizar personalidade por um ato ou confundir correlação com causa.

## Entregáveis

Entregue indicadores dirigidos de procura e confiança, controles de histórico inicial, exemplo de lealdade conflitante e relatório de estabilização de traços.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare três dias juntos e separados, com uma terceira pessoa no reencontro.
- Alterne testemunha, ausente informado e ausente sem acesso a uma quebra de confiança.
- Compare recusas repetidas com experiências corretivas. Distribua o mesmo padrão por uma ou várias fatias.

## Critérios de aceite

- [ ] A análise distingue primeira divergência de evidência específica de saudade e aponta alvo, iniciativa e motivo.
- [ ] Um ausente sem informação não recebe a reputação do fato. A atualização dirigida pode diferir entre os dois lados.
- [ ] Um episódio isolado não consolida um traço. Aprendizado com uma pessoa não é generalizado sem a evidência e o limiar especificados.

## Cuidados

Vínculos fortes podem monopolizar a iniciativa. Registre também o efeito sobre relações secundárias e perfis com pouca história.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
