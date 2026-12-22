# BIO-07 — Mover residentes entre localidades sem dupla contagem

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 063 de 136.
- **Pré-requisito** — [BIO-06](<BIO-06.md>) integrada e comprovada.
- **Branch** — `feat/bio-07-reconcile-migration`.
- **Título do PR** — `feat(bio): reconcile migration`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Origem, destino, dependentes, motivo da mudança e capacidade de recepção.
- **Entrega** — Transferência rastreável por pessoa com residência e situação de trânsito sem sobreposição.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Separar viagem de migração, residência de presença e transferência pendente de adesão confirmada. Identificar saída, percurso, recepção, mudança de casa e efeitos contratuais por ID global. Lidar com destino lotado sem duplicar ou desaparecer com o viajante.

## Testes obrigatórios

1. Transferir três moradores entre duas vilas e reconciliar o total global.
2. Impedir recepção por falta de vaga e manter a situação de trânsito explícita.
3. Reabrir depois da saída e antes da chegada e finalizar uma única vez.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada pessoa viva tem um estado demográfico único. Saída e entrada compartilham o mesmo recibo de transferência.
- [ ] Os tempos de presença e de trânsito fecham a exposição e não criam acesso simultâneo a lugares incompatíveis.
- [ ] Os três migrantes do controle têm três pares íntegros de transferência e nenhuma duplicação após reinício.

## Evidência e retomada

Anexar livros das duas localidades e itinerários. Se o total divergir, localizar o primeiro recibo sem par.

**Bloqueio.** Qualquer pendência em `BIO-07` impede [BIO-08](<BIO-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
