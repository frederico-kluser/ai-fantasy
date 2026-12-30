# VRM-01 — Calcular o custo completo de um lote

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 009 de 136.
- **Pré-requisito** — [RIG-08](<RIG-08.md>) integrada e comprovada.
- **Branch** — `feat/vrm-01-price-buffer-layouts`.
- **Título do PR** — `feat(vrm): price buffer layouts`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## O que já foi feito

O [PR #173](https://github.com/frederico-kluser/ai-fantasy/pull/173) implementa o cálculo por campo e fase, a distinção entre RAM, RAM fixada e VRAM, o maior lote admissível e a sonda de cinco fases. Na revisão com esse código, compare `cargo xtask memory 4096` e `cargo xtask memory 4096 --reader`. A fase `step` reserva 10 MiB e 12 MiB, respectivamente.

- **T1** — O desenho manual das três colunas e os alinhamentos têm teste no host.
- **T2** — Os testes verificam estouro, um elemento extra, a margem de um byte e recusa anterior ao primeiro executor.
- **T3** — A [prévia no simulador](<../../evaluation/2026-12-28-vrm-01-preview.md>) cobriu 42 combinações, 210 leituras de fase e quatro recusas. Nenhum buffer permaneceu vivo. A prévia orienta a repetição na revisão do PR.

## O que falta

1. Consulte a [linha de VRM-01](<../../../ROADMAP.md#vrm>). Se estiver em andamento, repita T1 a T3 e os controles negativos na revisão atualizada do #173 e anexe a [conferência](<../../engineering/functional-qualification.md#registro-funcional>). Com a linha em **Conferida**, a parte funcional já passou. Use o anexo da linha para a comparação física.
2. Na RTX 4070 Laptop em Linux, repetir os sete tamanhos por três blocos, com e sem leitor, mais as quatro recusas. Comparar previsão e pico em cada fase, contexto, margens, leituras do supervisor e liberação. Interromper e investigar se o pico superar o preço ou a saída divergir.
3. Cumprir os controles cumulativos, anexar o recibo físico e só então marcar os três critérios. A próxima ficha usa o cálculo para construir arenas. A [dívida DT-01](<../technical-debt.md#quando-pagar-cada-dívida>) continua aberta até o aceite.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Cardinalidade, largura, alinhamento, fases de vida e simultaneidade de cada buffer.
- **Entrega** — Cálculo de pico por fase, bytes adicionais exigidos e recusa com memória faltante.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Converter capacidades em bytes com produtos e somas verificados. Somar colunas, alinhamento, índices, revisão publicada, próxima revisão, temporários, fila de leitura e reservas de transferência. Tratar o custo do contexto medido separadamente. Exibir o maior perfil admissível sem alterar a configuração solicitada.

## Testes obrigatórios

1. Comparar o cálculo com um desenho manual de três colunas desalinhadas.
2. Pedir um elemento além da capacidade ou multiplicar dimensões que excedem o tipo e recusar.
3. Medir o pico da sonda com e sem leitor.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] A previsão cobre todas as alocações próprias em cada fase e distingue RAM de VRAM.
- [x] Um byte além do menor teto aplicável produz recusa anterior à primeira reserva.
- [x] O exemplo com 400 MiB do processo e 6.100 MiB livres aceita até 4.052 MiB adicionais e recusa 4.053 MiB.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-30-vrm-01-gpu.md>) · [PR 195](https://github.com/frederico-kluser/ai-fantasy/pull/195)

Para a [conferência v2](<../../engineering/functional-qualification.md#registro-funcional>), registrar o cálculo de T1, as recusas de T2 e os casos funcionais das fases de T3 no PTX revisado, inclusive os controles negativos. Manter os picos físicos de T3 e a supervisão pendentes. A regra de bloqueio abaixo se aplica ao aceite.

Anexar memória por campo e fase. Se o pico exceder a previsão, localizar e contabilizar o custo omitido.

**Bloqueio.** Qualquer pendência em `VRM-01` impede [VRM-02](<VRM-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
