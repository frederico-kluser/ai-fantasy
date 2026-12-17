# SIM-01 — Fixar o contrato da simulação social

Você é responsável por SIM-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Base
- **Dependências diretas** — nenhuma
- **Branch** — `docs/social-simulation-contract`
- **Título do PR** — `docs(engine): define the autonomous social evaluation contract`

## Objetivo

Defina o que conta como uma melhora antes de comparar versões. Use a diferença entre guardar um segredo por cautela e ficar sem oportunidade para separar uma decisão plausível de uma conclusão sem evidência.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/product.md, docs/planning/decisions.md (D-09, D-27, D-32 e D-35), docs/architecture/simulation-model.md e docs/engineering/evaluation.md. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Especifique fatias inteiramente autônomas, estado inicial, passos observados, causas de parada e comparação de pares. Separe fatos verificáveis, hipóteses sociais com vários desfechos e rótulos externos. Fixe as famílias de cena, divisão dos dados, métricas primárias, limites e regra de inconclusão das seções 2 a 7 do ROADMAP. Concilie a referência histórica de modelo em docs/product.md com D-35 sem alterar a definição de produto.

Fica fora desta tarefa alterar regras, implementar o executor ou registrar uma aprovação do maintainer que ainda não ocorreu.

## Entregáveis

Proponha docs/engineering/social-simulation.md com ficha de caso, matriz de responsabilidades, contrato de versão e dois exemplos completos. Registre em ADR qualquer mudança estrutural após a decisão correspondente.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Reveja um silêncio sem oportunidade e outro após recusa explícita.
- Reveja uma fatia interrompida em 40 passos com dois NPCs ainda presentes.
- Compare um empurrão possível entre vizinhos com uma proposta de combate contínuo.

## Critérios de aceite

- [ ] Cada exemplo informa quem conhece o quê, entradas variáveis, invariantes e conclusões proibidas.
- [ ] O limite experimental fica separado de ALONE e SILENCE. A simulação não espera entrada de jogador.
- [ ] A especificação estabelece zero chamadas dentro de step e replay, distingue gasto desconhecido de zero e mantém a avaliação humana histórica pendente.

## Cuidados

Critérios explícitos limitam ajustes oportunistas. Uma hipótese sem dados suficientes termina inconclusiva.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
