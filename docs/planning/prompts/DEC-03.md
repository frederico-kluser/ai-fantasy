# DEC-03 — Coletar respostas de referência com custo limitado

Você é responsável por DEC-03 no AI Fantasy. Execute esta tarefa na rodada autorizada pelo maintainer assim que suas dependências estiverem integradas. Use apenas as verificações remotas previstas no plano.

- **Frente** — Decisão
- **Dependências diretas** — DEC-02, OBS-02
- **Branch** — `test/remote-decision-reference`
- **Título do PR** — `test(eval): capture budgeted decision reference responses`

## Objetivo

Obtenha um conjunto auditável de respostas do Decision 2, com repetições para medir variação, sem interferir nas cenas. Trata-se de uma etapa remota condicionada à liberação de gasto.

## Leia antes

Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, as seções pertinentes do ROADMAP e anexo B do ROADMAP, configuração de DEC-02, manifesto de PAR-01, packages/ai/src/record.ts, apps/server/src/config.ts e guia decisions do Prompt Builder. Confira o contrato atual no código e a integração das dependências em main. Faça a recuperação CoALA com o ID e o objetivo desta tarefa.

## Escopo

Verifique o perfil, a rota v1, a revisão, a projeção e a partição. Use exclusivamente o executor remoto autorizado e o servidor de avaliação em loopback. Faça prévia com o mesmo orçamento e parâmetros, depois um piloto em desenvolvimento. Colete desenvolvimento e calibração em lotes separados. Armazene pedidos, probabilidades disponíveis, resultados, recusa, duração, custo e repetição. Mantenha a reserva final fechada até MAT-03.

Fica fora desta tarefa efetuar chamadas sem autorização e teto, acionar escalada automática, gravar chaves ou enviar rótulos esperados.

## Entregáveis

Entregue o relatório do Prompt Builder, contabilidade por tentativa, índice de respostas e resumo anonimizado de divergências e instabilidade. Sem autorização, entregue somente o plano e marque coleta pendente.

## Lista de testes

Planeje antes de implementar. Em tarefas documentais, trate estes itens como casos de revisão.

- Repita o mesmo estado com IDs distintos de repetição e meça a troca de classe.
- Considere uma recusa, distribuição ausente e resposta parcialmente válida.
- Simule no desenho de controle uma cobrança ambígua, um 429 e esgotamento do orçamento durante um lote.

## Critérios de aceite

- [ ] A única origem de inferência é o modelo prescrito. Cada tentativa se liga a uma chave, custo ou custo desconhecido, pergunta e revisão.
- [ ] O contador de orçamento é compartilhado. A reserva não foi consultada e uma interrupção não gera cobrança duplicada automática.
- [ ] O relatório diferencia classificações válidas, recusas, instabilidade e faltas por família. O replay da simulação continua idêntico.

## Cuidados

Respostas repetidas ajudam a detectar instabilidade e custam mais. Para uma cobrança incerta, pause o lote e concilie antes de repetir.

Esta etapa prevê coleta em executor remoto controlado. Exija autorização de gasto e teto, prévia com os mesmos parâmetros e somente o SOM por OpenRouter via servidor. Se a coleta estiver suspensa, deixe os resultados em aberto. O motor decide com inteiros, ordem explícita e sorteios registrados. Preserve a perspectiva de cada NPC, a ausência de jogador e o replay sem IA.

## Encerramento

Na execução autorizada, use uma worktree própria e uma branch por tarefa. Para código, planeje o ciclo vermelho, verde e refatoração pelo executor remoto, priorizando o comportamento principal e as invariantes da D-32. Registre no backlog os casos adicionais. Atualize especificação, versão e ADR quando aplicável. Informe arquivos, evidência de cada critério, riscos, custo, pendências e como reverter. Só marque a tarefa concluída com evidência e referência ao PR.
