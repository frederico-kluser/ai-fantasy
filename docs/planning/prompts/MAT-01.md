# MAT-01 — Calcular alternativas sociais com regras inteiras

Você é responsável por MAT-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Motor
- **Dependências diretas** — OBS-02
- **Branch** — `feat/social-evidence-scores`
- **Título do PR** — `feat(engine): score social alternatives with bounded evidence`

## Objetivo

Crie uma base de cálculo para mediação, retomada e recuo, preservando o papel das regras de admissibilidade e da escolha ponderada existente.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e decision/choice.ts, decision/utility.ts, domain/bp.ts, rng/drawer.ts e acts/validate.ts em packages/engine/src/, seção 7 do ROADMAP. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Especifique cada variável, perspectiva, faixa, sinal, arredondamento, saturação e ordem de empate. Aplique regras físicas e de conhecimento antes da utilidade. Implemente componentes puros de comparação inicialmente observacionais, sem novo sorteio. Compare a utilidade atual com a proposta numérica da seção 7, detectando dupla contagem de laços, risco e autocontrole. Para mediar, use como proposta inicial o quociente inteiro de (3T + 2V + 2O + 2P + C) por 10. T é tensão observada, V vínculo pertinente, O oportunidade, P segurança percebida e C capacidade de se controlar. Cada termo vai de 0 a 10000. Com 8000, 6000, 7000, 5000 e 4000, a nota é 6400.

Fica fora desta tarefa transformar probabilidade do classificador em sorteio de um NPC ou substituir automaticamente o top 5.

## Entregáveis

Entregue funções tipadas puras, tabela de fatores com exemplo calculado à mão, decomposição por candidato e versão da proposta na especificação.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Verifique o exemplo da seção 7, extremos 0 e 10000, empate e diferença negativa.
- Aumente a oportunidade de mediar mantendo os demais fatores fixos. Repita sem acesso ao conflito.
- Compare a trilha antes e depois do cálculo observacional e quando nenhum candidato é admissível.

## Critérios de aceite

- [ ] Os termos são inteiros e explicam exatamente a nota. O exemplo calculado confere e os extremos permanecem na faixa.
- [ ] Uma opção inválida permanece fora da disputa, ainda que a nota seja alta. Empates conservam ordem estável.
- [ ] O modo observacional consome zero sorteios adicionais, mantém os hashes e não importa adaptador, relógio ou arquivos de modelo.

## Cuidados

Notas interpretáveis facilitam auditoria. Uma soma ingênua pode amplificar o mesmo motivo duas vezes e apagar diferenças entre perfis.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
