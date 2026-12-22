# BIO-06 — Encerrar uma vida preservando obrigações

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 062 de 136.
- **Pré-requisito** — [BIO-05](<BIO-05.md>) integrada e comprovada.
- **Branch** — `feat/bio-06-close-deceased-actors`.
- **Título do PR** — `feat(bio): close deceased actors`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Evento de óbito válido, agenda, bens e dívidas da pessoa.
- **Entrega** — Histórico encerrado para novas ações e espólio com obrigações encaminhadas.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Resolver a morte no instante autorizado pelo perfil. Encerrar presença e ofertas futuras, liberar recursos, conservar memória em terceiros e encaminhar direitos e dívidas a um espólio identificável. Revalidar eventos concorrentes sem apagar o passado.

## Testes obrigatórios

1. Resolver uma morte e um início de turno no mesmo instante pela ordem publicada.
2. Repetir o aviso e impedir segundo espólio ou segunda baixa.
3. Consultar salário anterior e manter a origem e o titular daquela data.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Após o encerramento não há ação nova do falecido. Cada compromisso possui cancelamento, sucessão pendente ou liquidação registrada.
- [ ] Exatamente uma saída do censo e preservação integral dos saldos em trânsito.
- [ ] Uma segunda notificação de morte não altera contagem, agenda, direitos ou saldo do espólio.

## Evidência e retomada

Entregar lista de eventos retirados e encaminhados. Em ação póstuma, reconstruir os índices afetados e repetir o instante.

**Bloqueio.** Qualquer pendência em `BIO-06` impede [BIO-07](<BIO-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
