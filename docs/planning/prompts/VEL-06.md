# VEL-06 — Medir aceleração real da criação da base

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 126 de 136.
- **Pré-requisito** — [VEL-05](<VEL-05.md>) integrada e comprovada.
- **Branch** — `perf/vel-06-quantify-world-throughput`.
- **Título do PR** — `perf(vel): quantify world throughput`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Referência congelada, candidata otimizada, pares de sementes e mesma política de arquivo.
- **Entrega** — Razões pareadas, tempos brutos e vazão de bases prontas por perfil.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Comparar o modo inicial correto e a revisão otimizada na mesma placa e com mesmas sementes, formação, retenção e pontos de auditoria. Intercalar pares em ordens opostas e calcular ganho de parede, mundos por hora e pessoas-dia por segundo. Separar abertura de base pronta de geração inédita.

## Testes obrigatórios

1. Usar pares em rotina e crise com os extremos de população.
2. Contar a geração fria incluindo persistência final e reabertura verificável.
3. Apresentar uma versão que omite fatos e comprovar sua eliminação antes de comparar velocidade.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O perfil mínimo satisfaz os limites absolutos e a razão de ganho exigida no protocolo com todas as saídas equivalentes.
- [ ] Amostras interrompidas permanecem declaradas e nenhuma melhoria de uma etapa esconde regressão proibida de outra.
- [ ] A revisão com fatos deliberadamente omitidos é recusada antes do cálculo de ganho, ainda que seja a mais rápida.

## Evidência e retomada

Publicar razões por par, percentis e pior caso. Se faltar ganho real, voltar ao maior custo medido e repetir com nova revisão.

**Bloqueio.** Qualquer pendência em `VEL-06` impede [VEL-07](<VEL-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
