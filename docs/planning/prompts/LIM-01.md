# LIM-01 — Observar o limite entre hostilidade e contato físico

Você é responsável por LIM-01 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Social
- **Dependências diretas** — MED-01
- **Branch** — `test/social-contact-boundaries`
- **Título do PR** — `test(engine): cover contact limits and de-escalation`

## Objetivo

Verifique quando a hostilidade pode culminar em contato físico e quais consequências sociais aparecem. Preserve alternativas de defesa verbal, interrupção, recuo, saída e reconciliação.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e docs/architecture/dialogue-acts.md §2, packages/engine/src/acts/validate.ts, packages/engine/src/decision/candidates.ts, packages/engine/src/presets/acts.ts e S08. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Use TOUCH com AGGRESSIVE como contato já definido. Confira o papel do alcance e da presença no gerador e no validador. Compare aproximação amistosa e hostil com a mesma distância. Analise oportunidade de mediação antes do contato e consequências depois, inclusive quando o terceiro chega tarde. Registre separadamente elegibilidade, sorteio e contato observado.

Fica fora desta tarefa criar combate, dano, armas, pontos de vida, perseguição ou uma meta mínima de agressões.

## Entregáveis

Entregue cenários de fronteira e observação espontânea, relatório de interpretações por testemunha e trajetória do vínculo após o episódio. Registre lacunas como propostas separadas.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Compare alvo presente a uma célula, alvo a duas células e alvo ausente.
- Compare contato amistoso, confronto verbal e contato agressivo com a mesma proximidade.
- Alterne testemunha informada e testemunha sem acesso. Observe recuo, perda de confiança e reencontro.

## Critérios de aceite

- [ ] Há zero contatos inválidos. Um candidato inadmissível permanece excluído mesmo com tensão alta.
- [ ] A proximidade por si só não implica agressão. A ausência de empurrão numa série espontânea não reprova a cena.
- [ ] O evento tem autor, alvo, alcance e sinais verificáveis. Cada efeito posterior é atribuído a uma percepção disponível e é reproduzível.

## Cuidados

Um caso controlado verifica a fronteira física. Somente a amostra espontânea permite estimar a frequência social do contato.

Na etapa futura de execução, use verificações remotas sem rede externa no CI. Não faça inferência nesta tarefa. Qualquer coleta paga pertence às tarefas DEC-03 e MAT-03. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
