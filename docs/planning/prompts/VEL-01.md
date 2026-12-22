# VEL-01 — Congelar o ponto de comparação antes de otimizar

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 121 de 136.
- **Pré-requisito** — [BAS-08](<BAS-08.md>) integrada e comprovada.
- **Branch** — `perf/vel-01-freeze-device-baselines`.
- **Título do PR** — `perf(vel): freeze device baselines`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Primeira revisão correta da formação, ambiente medido, cenários e versões fixados.
- **Entrega** — Referência de desempenho reproduzível e separada da candidata.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Preservar o primeiro binário Rust correto de formação de BAS-03 antes de otimizar e fixar na entrada desta etapa a referência completa de BAS-08, com ambiente, receitas, ordem dos ensaios e regras. Capturar custo de criação do contexto e compilação do módulo em separado. Reunir tempos na GPU e no relógio externo do experimento até o manifesto durável e a primeira leitura. Separar análise com profiler de medições sem instrumentação.

## Testes obrigatórios

1. Repetir um caso com aquecimento descartado e outro com processo novo.
2. Atribuir sincronização final ao custo total, sem medir só o enfileiramento.
3. Trocar a configuração de energia ou o driver e exigir uma série marcada como distinta.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada amostra informa identidade do binário, placa, driver, temperatura disponível, cenário, estado de cache e causa de término.
- [ ] A comparação possui base congelada antes da mudança e a soma dos intervalos exclusivos reconcilia o total com resíduo identificado.
- [ ] O custo da construção fria inclui criação de contexto e carga do módulo e pode ser separado do trecho de regime estável.

## Evidência e retomada

Depositar manifesto e cronologia de referência. Repetir séries confundidas por diferenças de ambiente sem apagar as anteriores.

**Bloqueio.** Qualquer pendência em `VEL-01` impede [VEL-02](<VEL-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
