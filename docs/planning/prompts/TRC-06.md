# TRC-06 — Transferir patrimônio mantendo direitos independentes

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 078 de 136.
- **Pré-requisito** — [TRC-05](<TRC-05.md>) integrada e comprovada.
- **Branch** — `feat/trc-06-transfer-independent-rights`.
- **Título do PR** — `feat(trc): transfer independent rights`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Bem identificado, títulos atuais, cláusulas independentes e ofertas com revisão esperada.
- **Entrega** — Cronologia dos direitos transferidos e preservados, com proveniência dos efeitos.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Dar intervalos próprios a propriedade, posse, uso, aluguel, residência e emprego. Modelar oferta, aceite, transporte, liquidação, deterioração e contestação como fatos distintos. Validar revisão esperada e transferir só os direitos enumerados. Manter afeto individual separado do preço.

## Testes obrigatórios

1. Vender o moinho preservando emprego e uso definidos na cláusula.
2. Disputar o mesmo bem com duas ofertas incompatíveis e efetivar apenas uma.
3. Doar uma peça estimada e impedir que o destinatário descubra o valor afetivo privado.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Em qualquer data de prova é possível identificar dono, usuário e possuidor. Uma disputa não revoga direito independente sem regra.
- [ ] Uma transferência confirmada tem contrapartidas completas e nenhuma exposição indevida de afeto.
- [ ] O emprego conservado na venda continua disponível ao trabalhador pelo prazo contratual, inclusive depois de reabrir a campanha.

## Evidência e retomada

Publicar cronologia dos títulos e duas visões da venda. Corrigir o título indevidamente encerrado e repetir a consulta histórica.

**Bloqueio.** Qualquer pendência em `TRC-06` impede [TRC-07](<TRC-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
