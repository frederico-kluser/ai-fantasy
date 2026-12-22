# BIO-01 — Atualizar idade, autonomia e capacidades

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 057 de 136.
- **Pré-requisito** — [API-08](<API-08.md>) integrada e comprovada.
- **Branch** — `feat/bio-01-track-life-stages`.
- **Título do PR** — `feat(bio): track life stages`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Datas de nascimento, calendário e tabela de capacidades por condição.
- **Entrega** — Mudanças de idade e autonomia com reavaliação das atividades incompatíveis.
- **Referências** — [Estágios de vida](<../../architecture/adr/0044-village-life-stages-and-functional-capacity.md>) · [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Derivar idade de nascimento e calendário da campanha. Agendar transições quando a faixa mudar e reavaliar permissões, necessidade de cuidado e tarefas em andamento. Manter eventos históricos sob a regra que valia na data. Separar condição física de idade civil.

## Testes obrigatórios

1. Cruzar aniversário durante percurso e mudar só capacidades válidas dali em diante.
2. Fundar duas pessoas da mesma idade e condições diferentes e conservar as diferenças.
3. Reabrir na véspera e repetir a transição única.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada limite de idade só gera uma mudança por pessoa e versão. Consultas antigas preservam a capacidade anterior.
- [ ] Não sobra ação futura incompatível sem revalidação explícita.
- [ ] Uma ação incompatível decidida na véspera recebe reavaliação no instante da mudança de capacidade.

## Evidência e retomada

Anexar tabela de transições e motivos das invalidações. Corrigir o evento de fronteira quando a retomada repetir uma mudança.

**Bloqueio.** Qualquer pendência em `BIO-01` impede [BIO-02](<BIO-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
