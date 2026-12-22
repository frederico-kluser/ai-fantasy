# BIO-05 — Registrar nascimento e continuidade familiar

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 061 de 136.
- **Pré-requisito** — [BIO-04](<BIO-04.md>) integrada e comprovada.
- **Branch** — `feat/bio-05-evolve-family-cohorts`.
- **Título do PR** — `feat(bio): evolve family cohorts`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Vínculos adultos elegíveis, eventos familiares pendentes, datas e capacidade planejada.
- **Entrega** — Novas identidades com relações de cuidado, descendência e registro de todas as transições.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Modelar elegibilidade adulta, compromisso recíproco, gestação e parto como eventos sintéticos versionados. No nascimento, alocar nova identidade e vínculos sem mover responsabilidades retroativamente. Usar sorteios endereçados e manter predisposição distinta de traço adquirido. Revalidar capacidade antes do lote.

## Testes obrigatórios

1. Acompanhar uma gestação até mudança de ano e reabrir na véspera do nascimento.
2. Gerar duas crianças no mesmo evento com identidades e vínculos distintos.
3. Esgotar a arena no momento do parto e preservar o compromisso pendente.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O censo cresce exatamente pelo número de nascidos vivos confirmados, inclusive acima de 300 quando houver capacidade.
- [ ] Uma recusa técnica mantém o evento devido, sem substituir nascimento por perda ou alterar sorteios.
- [ ] A execução com capacidade restaurada recria exatamente as identidades previstas para as crianças do lote interrompido.

## Evidência e retomada

Publicar vínculos antes e depois, capacidade e recibos. Repetir com capacidade suficiente e comparar com controle sem interrupção.

**Bloqueio.** Qualquer pendência em `BIO-05` impede [BIO-06](<BIO-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
