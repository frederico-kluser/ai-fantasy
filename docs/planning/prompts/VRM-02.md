# VRM-02 — Reutilizar arenas sem alocação no passo

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 010 de 136.
- **Pré-requisito** — [VRM-01](<VRM-01.md>) integrada e comprovada.
- **Branch** — `feat/vrm-02-bound-device-arenas`.
- **Título do PR** — `feat(vrm): bound device arenas`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Reserva admitida, classes de uso, tamanho e tempo de vida de cada fatia.
- **Entrega** — Arenas de tamanho fixo com mapa de regiões livres, vivas e aguardando conclusão.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Separar arenas persistentes, temporárias por fase e de transferência. Pré-reservar páginas alinhadas após admissão. Entregar fatias exclusivas e reiniciar a parte temporária apenas depois do evento de conclusão. Proibir alocação por entidade durante o avanço.

## Testes obrigatórios

1. Intercalar blocos de 1, 255 e 257 bytes com alinhamentos diferentes e verificar interseções.
2. Ocupar o último bloco e negar o próximo sem tocar nos existentes.
3. Repetir 10 mil ciclos sintéticos após aquecimento e contar alocações.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Nenhuma fatia viva se sobrepõe a outra mutável e todas respeitam o alinhamento.
- [x] Zero novas alocações do driver no ciclo aquecido e pico limitado à reserva anunciada.
- [x] O relatório discrimina bytes úteis, alinhamento, fragmentação e área livre, cuja soma coincide com cada reserva.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-02-gpu.md>) · [PR 197](https://github.com/frederico-kluser/ai-fantasy/pull/197)

Anexar mapa de ocupação e contadores. Em fragmentação, revisar classes de tamanho e repetir o caso limite.

**Bloqueio.** Qualquer pendência em `VRM-02` impede [VRM-03](<VRM-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
