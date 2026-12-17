# MEM-01 — Limitar o conhecimento ao que cada NPC percebeu

Você é responsável por MEM-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — OBS-02
- **Branch** — `feat/partial-fact-perspectives`
- **Título do PR** — `feat(engine): track partial knowledge and report provenance`
- **Alternativas do caderno** — Q04-A, Q04-C, Q04-H

## Objetivo

Represente separadamente o que Lina ouviu, quem ela reconheceu e o que só pode supor. Conserve a origem quando um episódio volta por outro caminho.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e acts/perspectives.ts, memory/copy.ts, memory/record.ts e scene/events.ts em packages/engine/src/, Q04 e S01. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Distinga campos conhecidos, desconhecidos e inferidos para cada cópia local. Propague apenas detalhes disponíveis ao transmissor e perceptíveis pelo ouvinte. Separe a raiz técnica de um boato dos elos que o NPC conhece. Limite ou compacte cadeias sem criar fontes independentes. Priorize, entre as 12 lembranças do evento, a referência discutida quando o autor tiver uma cópia pertinente.

Fica fora desta tarefa conceder acesso ao estado global, confundir omissão no evento com esquecimento ou reescrever versões anteriores.

## Entregáveis

Entregue esquema de perspectiva com regra de propagação e limites, seleção de lembranças e relatório de omissões e deslocamentos. Atualize o contrato de versão se houver novo estado.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Altere o autor oculto de uma acusação sem mudar o trecho ouvido por Lina.
- Reconte A para B, de B para C e de C de volta para A. Compare com duas testemunhas independentes.
- Use um fato conhecido fora das 12 primeiras posições e outro desconhecido pelo autor.

## Critérios de aceite

- [ ] Nenhuma cópia ganha um detalhe oculto sem evidência. DIRECT, FRAGMENT, SEEN e TOLD têm tratamento documentado.
- [ ] A cadeia circular preserva uma única origem técnica e não revela elos privados ao ouvinte.
- [ ] O limite de 12 é preservado. A cópia conhecida em discussão é recuperável e sua ausência no estado não é preenchida pela visão global.

## Cuidados

Registrar detalhes custa memória. Quantifique a retenção por pessoa e quais lembranças saem da seleção.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
