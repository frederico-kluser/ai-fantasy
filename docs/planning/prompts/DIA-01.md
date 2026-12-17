# DIA-01 — Reduzir ecos sem perder avisos úteis

Você é responsável por DIA-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — INT-01, MEM-01
- **Branch** — `feat/audience-topic-progress`
- **Título do PR** — `feat(engine): weigh topic progress for each listener`
- **Alternativas do caderno** — Q03-A, Q03-B, Q03-C, Q03-D, Q03-E, Q03-F, Q03-G

## Objetivo

Faça o motor distinguir repetir uma notícia para quem chegou agora, cobrar uma resposta importante e reproduzir a mesma versão sem efeito.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/topics.ts, decision/facts.ts, decision/utility.ts e decision/choice.ts em packages/engine/src/, S04 e S07. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Construa um indicador de novidade por ouvinte com base no que o autor viu o outro ouvir ou reconhecer. Considere raiz do relato, informação nova, discordância, correção, urgência e pendência. Compare variantes de agrupamento de candidatos e o custo de encerrar um tema cedo. Preserve a penalidade de repetição vigente como referência e faça comparações de um fator por vez.

Fica fora desta tarefa impor cotas de atos, forçar mudança de assunto ou chamar um modelo para medir igualdade de IDs.

## Entregáveis

Entregue política de pontuação, vida de um assunto, contagem de ecos e avisos úteis, e tabela de diversidade dos cinco finalistas. Documente quais definições permitem contar um relato como eco.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Troque o destinatário por quem acabou de chegar e depois por quem confirmou entendimento.
- Compare uma cadeia de TELL sem novidade com uma correção da causa e uma interpretação diferente.
- Interrompa um tema antes e depois da resposta. Repita uma cobrança com urgência crescente.

## Critérios de aceite

- [ ] A mudança de peso decorre de pistas do autor. Um fato conhecido pelo ouvinte sem sinal público não entrega esse conhecimento ao autor.
- [ ] Um eco idêntico perde prioridade no caso controlado. Reconto a recém-chegado, correção e cobrança justificada continuam elegíveis.
- [ ] O relatório separa taxa de ecos, avisos úteis, tópicos resolvidos reabertos e diversidade. O sorteio permanece reproduzível.

## Cuidados

Punir todos os relatos reduziria uma métrica às custas da transmissão útil. Preserve o controle de novidade e o denominador elegível.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
