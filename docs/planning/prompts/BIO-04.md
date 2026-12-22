# BIO-04 — Disputar tempo de cuidado no domicílio

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 060 de 136.
- **Pré-requisito** — [BIO-03](<BIO-03.md>) integrada e comprovada.
- **Branch** — `feat/bio-04-allocate-care-time`.
- **Título do PR** — `feat(bio): allocate care time`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Pedidos de cuidado, pessoas disponíveis, capacidades e duração de deslocamento.
- **Entrega** — Cuidado prestado por intervalo, custo de oportunidade e necessidades não cobertas.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Gerar pedidos com dependente, urgência, prazo e competências. Reunir cuidadores elegíveis por parentesco ou compromisso, custo de trajeto e disponibilidade. Reservar tempo e insumos. Quando faltar ajuda, registrar demanda não atendida e próxima oportunidade real.

## Testes obrigatórios

1. Um cuidador recebe duas solicitações simultâneas incompatíveis e aceita apenas uma.
2. Outro morador cobre o restante de uma ausência parcial.
3. Remover todos os elegíveis e manter registro de carência sem atribuir ajuda invisível.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Minutos de cuidado prestados conferem nos dois lados e não excedem a disponibilidade individual.
- [ ] A soma de tempo atendido e descoberto fecha a necessidade expressa em cada intervalo.
- [ ] Se o substituto cobrir só metade da ausência, a fração não atendida permanece atribuída ao dependente correto.

## Evidência e retomada

Anexar matriz de disponibilidade e demandas. Se um intervalo se sobrepuser, corrigir a reserva conjunta.

**Bloqueio.** Qualquer pendência em `BIO-04` impede [BIO-05](<BIO-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
