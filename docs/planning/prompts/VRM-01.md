# VRM-01 — Calcular o custo completo de um lote

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 009 de 136.
- **Pré-requisito** — [RIG-08](<RIG-08.md>) integrada e comprovada.
- **Branch** — `feat/vrm-01-price-buffer-layouts`.
- **Título do PR** — `feat(vrm): price buffer layouts`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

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

- [ ] A previsão cobre todas as alocações próprias em cada fase e distingue RAM de VRAM.
- [ ] Um byte além do menor teto aplicável produz recusa anterior à primeira reserva.
- [ ] O exemplo com 400 MiB do processo e 6.100 MiB livres aceita até 4.052 MiB adicionais e recusa 4.053 MiB.

## Evidência e retomada

Para a [conferência v2](<../../engineering/functional-qualification.md#registro-funcional>), registrar o cálculo de T1, as recusas de T2 e os casos funcionais das fases de T3 no PTX revisado, inclusive os controles negativos. Manter os picos físicos de T3 e a supervisão pendentes. A regra de bloqueio abaixo se aplica ao aceite.

Anexar memória por campo e fase. Se o pico exceder a previsão, localizar e contabilizar o custo omitido.

**Bloqueio.** Qualquer pendência em `VRM-01` impede [VRM-02](<VRM-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
