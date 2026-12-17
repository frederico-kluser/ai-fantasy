# OBS-03 — Comparar versões e procurar regressões em cenas longas

Você é responsável por OBS-03 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Síntese
- **Dependências diretas** — LIM-01, VIN-02
- **Branch** — `test/social-regression-cohorts`
- **Título do PR** — `test(eval): compare long social runs and isolated changes`
- **Alternativas do caderno** — Q08-G, Q08-H

## Objetivo

Descubra se a melhora se mantém nos oito pares, qual mudança a explica e onde faltam dados. Inclua cenas longas e casos raros que uma média esconderia.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/project-review.md §§4 e 8, docs/engineering/testing-strategy.md, packages/engine/src/session/replay.ts, resultados de OBS-02 e PAR-01. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Reconstrua a referência e a candidata em executores remotos isolados. Compare versões por fator e faça ablação das regras novas. Registre a primeira divergência com entradas idênticas até o ponto comparável. Execute o lote amplo em paralelo e o perfil de tempo em série. Separe duração, memória, bytes no registro e custo por passo. Inspecione caudas e retenha exemplos reproduzíveis. Registre ainda o tamanho da sessão e o crescimento do diagnóstico separado. O limite histórico para reavaliar PERF-01 é de 16 ms na média com oito presentes.

Fica fora desta tarefa misturar tempo de rede com o passo do motor, atribuir causalidade a toda a sequência ou regravar o ouro para mascarar falhas.

## Entregáveis

Produza matriz por família e por fator, pacote mínimo de cada exceção, curva de duração e parecer sobre o limite de desempenho anterior. Registre a versão de ouro pertinente sem substituição automática.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare os oito pares nos dois motores, repetindo os controles sem mudanças.
- Estenda fatias elegíveis com 2, 4 e 8 NPCs. Observe crescimento nos primeiros e últimos passos.
- Reproduza isoladamente uma anomalia de memória ou silêncio e alterne o número de trabalhadores.

## Critérios de aceite

- [ ] Todos os casos têm versão, denominador, efeito pareado, incerteza e primeiro desvio ou igualdade explícita. O replay de cada versão tem zero divergências.
- [ ] O ensaio de tempo separa média, p95 e custo do diagnóstico. A decisão sobre PERF-01 usa a média com oito NPCs conforme o contrato anterior.
- [ ] Saída precoce, corte do observador, falha técnica e falta de dados têm categorias próprias. Uma regressão crítica impede recomendação global.

## Cuidados

Uma conversa longa é cara de armazenar. Conserve manifestos e trechos mínimos suficientes para reproduzir o problema.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
