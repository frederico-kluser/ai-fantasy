# LOC-04 — Vincular localidades numa única decisão de fronteira

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 100 de 136.
- **Pré-requisito** — [LOC-03](<LOC-03.md>) integrada e comprovada.
- **Branch** — `feat/loc-04-couple-cross-town-commitments`.
- **Título do PR** — `feat(loc): couple cross town commitments`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Propostas locais ligadas por pessoas, ativos, prazos ou recibos externos.
- **Entrega** — Transação regional conjunta com prova de continuidade e intervalo protegido.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Registrar travessia, recibo, preço, data e identidades já obrigatórias numa transação compartilhada. Agrupar cidades ligadas pelo mesmo bem ou viajante e exigir continuação conjunta antes de confirmar qualquer efeito externo. Manter proposta e prova de existência separadas da história definitiva.

## Testes obrigatórios

1. Vender a mesma peça em duas cidades sem reaquisição e recusar o segundo efeito.
2. Inverter a consulta entre Vale e Porto e preservar o resultado conjunto.
3. Forçar prova inconclusiva e impedir a publicação unilateral.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada saída encontra uma entrada compatível ou um trânsito explicitamente pendente. Nenhum recurso é reservado em dois intervalos incompatíveis.
- [ ] Projeções não certificadas permanecem privadas até prova conjunta ou execução detalhada íntegra na GPU.
- [ ] Uma proposta sem continuação conjunta comprovada não altera o estado do recebedor, mesmo que o remetente seja localmente válido.

## Evidência e retomada

Anexar componente de dependências, recibos e certificado. Ampliar o detalhe ao componente inteiro se a verificação local for insuficiente.

**Bloqueio.** Qualquer pendência em `LOC-04` impede [LOC-05](<LOC-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
