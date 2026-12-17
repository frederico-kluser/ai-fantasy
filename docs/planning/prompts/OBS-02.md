# OBS-02 — Congelar a referência antes de mudar o comportamento

Você é responsável por OBS-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Medição
- **Dependências diretas** — PAR-01
- **Branch** — `test/social-reference-cohort`
- **Título do PR** — `test(eval): record the autonomous social baseline`
- **Alternativas do caderno** — Q08-D, Q08-F

## Objetivo

Estabeleça a referência para todos os módulos sociais. Comece pelo segredo e uma dupla sem conflito. Meça também quanto o motor já resolve com informação simbólica.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/project-review.md §§4, 7 e 11, docs/planning/engine-simulation-choices.md, docs/evaluation/2026-12-17.md e manifesto de PAR-01. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Planeje e, na rodada remota autorizada, produza os oito pares com a agenda da seção 5. Mantenha a referência anterior ao primeiro ajuste de comportamento. Para cada execução registre versão, sementes, duração, oportunidades, primeira diferença, observador e efeito dirigido. Separe o que foi medido na revisão antiga do que só será medido neste protocolo.

Fica fora desta tarefa ajustar utilidades, filtrar sementes até obter um desfecho ou aprovar a rubrica humana.

## Entregáveis

Produza um relatório de referência em docs/evaluation/ com a revisão e o resumo por família. Guarde os manifestos completos, hashes e exceções reproduzíveis nos artefatos da rodada.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Reproduza um par de S01 com a mesma perspectiva e um de S04 sem fala de Cid.
- Distinga omissão na seleção de 12 lembranças de ausência na memória interna.
- Compare S02 por seis atos e S05 até 40 passos, registrando censura quando necessário.

## Critérios de aceite

- [ ] As oito famílias têm denominadores, ausências, referência congelada e relatório de primeira divergência. Casos de fronteira não entram na taxa espontânea.
- [ ] Uma réplica idêntica preserva todos os hashes por passo. As métricas de referência usam zero chamadas a modelo.
- [ ] Para cada diferença em relação a 618de4c há causa documentada ou limitação explícita de comparabilidade. Nenhuma medida antiga é reapresentada como resultado novo.

## Cuidados

Mudar a base depois de ver os resultados compromete a comparação. Versões incompatíveis exigem uma nova referência identificada.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
