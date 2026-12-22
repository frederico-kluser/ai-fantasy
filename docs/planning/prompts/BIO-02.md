# BIO-02 — Integrar alimentação, água, sono e higiene

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 058 de 136.
- **Pré-requisito** — [BIO-01](<BIO-01.md>) integrada e comprovada.
- **Branch** — `feat/bio-02-balance-daily-needs`.
- **Título do PR** — `feat(bio): balance daily needs`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Estado corporal, clima, duração da atividade, recursos e oportunidade de descanso.
- **Entrega** — Trajetória de necessidades com restos, limites e recibos para cada ação de alívio.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Evoluir necessidades por tempo de exposição, esforço e clima com parcelas inteiras e restos. Ao cruzar limiar relevante, agendar reavaliação. Associar cada alívio a duração real, insumo disponível e local acessível. Conservar a parte não atendida.

## Testes obrigatórios

1. Acumular 24 horas em uma chamada e em 24 trechos com os mesmos eventos.
2. Dividir a última porção entre duas pessoas sem duplicar o consumo.
3. Tentar descansar durante deslocamento incompatível e manter a necessidade.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] As duas discretizações coincidem em necessidades, agenda e restos. Nenhum nível ultrapassa a faixa definida.
- [ ] Cada consumo cobrado corresponde à quantidade atendida e toda carência persiste até causa verificável de alívio.
- [ ] Uma tentativa de refeição sem estoque não reduz a carência nem cria saldo de alimento consumido.

## Evidência e retomada

Guardar curvas individuais e lançamentos de insumos. Corrigir limiares pulados ou restos descartados.

**Bloqueio.** Qualquer pendência em `BIO-02` impede [BIO-03](<BIO-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
