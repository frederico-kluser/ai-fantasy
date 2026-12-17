# DEC-02 — Preparar perguntas tipadas e gabaritos independentes

Você é responsável por DEC-02 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — CEN-01, DEC-01
- **Branch** — `test/social-decision-cases`
- **Título do PR** — `test(eval): specify observer-bound social judgment cases`

## Objetivo

Transforme a interpretação de sinais ambíguos em classificação auditável. O avaliador recebe apenas indícios acessíveis ao observador, jamais a solução da cena.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/engineering/social-simulation.md, packages/ai/src/prompts/questions.ts, packages/ai/src/answers.ts, seção 6 e anexo B do ROADMAP, guia decisions da CLI do Prompt Builder. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Parta de decisions example em modo eval. Crie fichas sintéticas por família, critérios fechados, classes raras e opção de evidência insuficiente. Use os textos integrais do anexo B e compare com os exemplos difíceis. Separe os gabaritos das entradas. Faça duas leituras independentes e registre divergências antes de qualquer chamada. Separe treino, calibração e reserva por famílias de história. Use o tipo choice para a atitude, noul para um limite expresso e score somente para a intensidade observada. Mantenha a escala externa documentada e separada do estado do motor.

Fica fora desta tarefa pedir ao modelo que se dê notas, gerar dados por outro modelo, enviar segredos ou iniciar uma execução paga.

## Entregáveis

Entregue em eval/social/decisions/ o esquema jev-config@1, catálogo de perguntas, casos com expected, registro de versão e divisão congelada. Distinga exemplos pedagógicos do banco de avaliação.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Troque a culpa real mantendo idênticas as pistas públicas de um boato.
- Compare o mesmo silêncio com e sem pergunta percebida. Inclua uma recusa de contato e uma aproximação amistosa.
- Revise se paráfrases e os dois lados A/B ficaram na mesma partição e se o gabarito está ausente de state.

## Critérios de aceite

- [ ] A configuração informa somente models.decision com google/gemini-decision-2 e usa mode eval. Cada pergunta possui instructions, classe ou régua e exemplos-limite.
- [ ] A projeção pública é idêntica quando só o fato oculto muda. Os rótulos independentes são anteriores às respostas do modelo.
- [ ] A tabela de classes e partições inclui totais, desacordos e casos sem consenso. Um conjunto pequeno é identificado como piloto.

## Cuidados

Rótulos humanos custam revisão. Um consenso artificial contaminaria tanto o cálculo quanto a avaliação final.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
