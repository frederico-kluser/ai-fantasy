# GRP-01 — Modelar a oportunidade de falar e o silêncio

Você é responsável por GRP-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — OBS-02
- **Branch** — `feat/group-speaking-opportunities`
- **Título do PR** — `feat(engine): account for social opportunities to speak`
- **Alternativas do caderno** — Q05-A, Q05-B, Q05-C, Q05-F

## Objetivo

Investigue quando Cid decide falar diante de uma autoridade. Separe inibição, atenção, incerteza, interrupção, falta de vez e recusa.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e turns/actor.ts, turns/urge.ts, turns/end.ts, acts/obligations.ts e context/presence.ts em packages/engine/src/, S04. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Calcule o efeito de uma pergunta aberta, pausa, familiaridade do tema, risco percebido e hierarquia conhecida. Diferencie a vontade de falar da seleção do turno. Dê às testemunhas interpretações próprias de uma interrupção. Registre escuta, hesitação ou recusa apenas quando houver um sinal ou estado correspondente.

Fica fora desta tarefa distribuir turnos por cota, premiar todo silêncio ou confundir um NPC calado com o encerramento da cena.

## Entregáveis

Entregue regras de oportunidade, decomposição do turno, distribuição da iniciativa por perfil e exemplos de consequências públicas e privadas.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare Cid em dupla, diante da superior e em uma reunião sobre seu assunto de domínio.
- Interrompa para avisar sobre risco observável por uma testemunha e desconhecido por outra.
- Examine a obrigação em torno de 12 ticks e o encerramento em 59 e 60 ticks de silêncio real.

## Critérios de aceite

- [ ] Os contadores distinguem presente, elegível, candidato, escolhido e ação realizada. Um participante sem atos continua no denominador adequado.
- [ ] Oportunidade e risco influem nos fatores declarados sem garantir igualdade de falas. Uma informação inacessível não muda o julgamento da testemunha.
- [ ] O prazo vigente de obrigação e as condições ALONE e SILENCE permanecem válidos, inclusive quando um único participante se cala.

## Cuidados

Dar espaço à timidez torna o comportamento mais plausível. Uma regra que premia apenas a quantidade de falas mascara a personalidade.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
