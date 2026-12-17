# VIN-01 — Separar reparação, perdão e confiança

Você é responsável por VIN-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — INT-01, MEM-02
- **Branch** — `feat/repair-and-commitments`
- **Título do PR** — `feat(engine): distinguish forgiveness from trust and obligations`
- **Alternativas do caderno** — Q07-A, Q07-B

## Objetivo

Faça uma reconciliação permitir proximidade sem restaurar automaticamente a confiança para um segredo. Diferencie promessa aceita, oferta vaga e cobrança já encerrada.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e character/bonds.ts, acts/appraisal-effects.ts, continuity/end.ts, continuity/gap.ts e continuity/schema.ts em packages/engine/src/, S02 e S03. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Registre compromisso com partes, objeto, aceite, origem, validade e condições de quitação. Separe o alívio de uma mágoa da recuperação de confiança. Transporte apenas informações legítimas entre fatias e mantenha pendências sociais distintas das obrigações breves. Documente o que muda pelo intervalo sem inventar atos fora da cena.

Fica fora desta tarefa simular ações durante a lacuna, impor perdão ou fundir compromisso persistente com prazo de resposta.

## Entregáveis

Entregue esquema de compromisso, deltas dirigidos, encerramentos possíveis, regra de continuidade e duas fichas de reencontro comparáveis.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare pedido de desculpas aceito, recusado e acompanhado de reparação posterior.
- Compare uma promessa aceita com uma sugestão vaga e com uma promessa já cumprida.
- Reabra após 72 horas e examine carinho, escolha de confidente e lembranças de cada lado.

## Critérios de aceite

- [ ] Um perdão pode elevar a disposição para conversar sem recuperar a confiança anterior. Cada efeito tem motivo identificável.
- [ ] Somente quem conhece o compromisso pode cobrá-lo. Cumprimento ou cancelamento impede uma segunda quitação.
- [ ] A continuidade preserva os vínculos dirigidos e o replay entre fatias. O intervalo não produz acontecimentos fictícios.

## Cuidados

Guardar mais pendências fortalece a continuidade e pode saturar a memória. Defina descarte e tratamento de versões anteriores.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
