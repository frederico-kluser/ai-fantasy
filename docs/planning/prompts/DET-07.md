# DET-07 — Selar fatos e estado futuro no dispositivo

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 023 de 136.
- **Pré-requisito** — [DET-06](<DET-06.md>) integrada e comprovada.
- **Branch** — `feat/det-07-seal-causal-revisions`.
- **Título do PR** — `feat(det): seal causal revisions`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Revisão candidata, mapa de fatos, pendências, agenda e domínio dos sorteios.
- **Entrega** — Selo lógico canônico e índice de causas independente do arranjo físico.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Cada efeito recebe causa, evento, tempo, versão de regra e escopo de leitura. Canonizar colunas vivas, agenda, restos e posições de sorteio em ordem lógica. Calcular na GPU o resumo de estado independente de endereço, cache e metadados do observador. Manter o resumo do arquivo separado.

## Testes obrigatórios

1. Reordenar páginas e observar a mesma identidade lógica.
2. Alterar apenas um vencimento futuro e detectar a mudança.
3. Inserir referência causal inexistente e recusar a revisão antes do selo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O resumo cobre todo dado necessário para continuar e exclui memória não inicializada.
- [ ] Todo efeito remete a uma causa válida ou à fundação e o verificador identifica referências quebradas.
- [ ] O mesmo mundo com outra ordem física de armazenamento tem um único selo lógico, ainda que o arquivo tenha bytes de organização distintos.

## Evidência e retomada

Documentar a lista de campos e duas revisões canônicas anotadas. Em omissão, invalidar o esquema e repetir os vetores.

**Bloqueio.** Qualquer pendência em `DET-07` impede [DET-08](<DET-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
