# TRC-01 — Conservar lotes e peças únicas em trânsito

[Etapa 10 · Fechar a economia e a transmissão de patrimônio](<../../../ROADMAP.md#trc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 073 de 136.
- **Pré-requisito** — [COG-08](<COG-08.md>) integrada e comprovada.
- **Branch** — `feat/trc-01-conserve-stock-transfers`.
- **Título do PR** — `feat(trc): conserve stock transfers`.
- **Área prevista** — `kernels/ledger`, `kernels/market`, `kernels/rights`.

## História e escopo

Quem acompanha uma família precisa conferir de onde veio cada bem, quem tinha direito de usá-lo e por que o saldo mudou.

- **Entrada** — Lotes, peças, transportador, reservas válidas e destino declarado.
- **Entrega** — Partidas por unidade e custódia única durante transporte e entrega.
- **Referências** — [Lançamentos](<../../engineering/village-ledgers.md>) · [Direitos](<../../engineering/village-rights.md>) · [Crédito](<../../engineering/village-credit.md>).

## Funcionamento

Separar conta monetária, estoque divisível, bem individual e custódia. Reservar origem e destino, registrar perdas e devolver sobras conforme a regra. Definir instante de transferência e idempotência de entrega. Reconstruir o saldo de uma revisão por lançamentos.

## Testes obrigatórios

1. Partir um lote de 11 em 4 e 7, transportar 4 e registrar perda de 1.
2. Entregar duas vezes a mesma peça e rejeitar duplicidade.
3. Reabrir enquanto a peça está em trânsito e localizar seu único responsável.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Estoque final mais consumo e perdas reconcilia origem e produção por unidade.
- [ ] Todo objeto único tem no máximo um custodiante ativo e uma cadeia completa de transferências.
- [ ] Na transferência de controle, a origem retém sete unidades, o destino recebe três e uma perda explícita completa as onze iniciais.

## Evidência e retomada

Anexar trilha física e lançamentos. Em perda sem origem, interromper antes da liquidação monetária.

**Bloqueio.** Qualquer pendência em `TRC-01` impede [TRC-02](<TRC-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
