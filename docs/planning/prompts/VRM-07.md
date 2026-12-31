# VRM-07 — Interromper carga com trabalho pendente

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 015 de 136.
- **Pré-requisito** — [VRM-06](<VRM-06.md>) integrada e comprovada.
- **Branch** — `feat/vrm-07-stop-on-device-pressure`.
- **Título do PR** — `feat(vrm): stop on device pressure`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Sinais do monitor, duração observada dos lotes e estado da fila.
- **Entrega** — Supervisor capaz de impedir novas submissões e apontar a última revisão recuperável.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Dividir despachos longos em unidades limitadas, consultar o monitor entre submissões e limitar a profundidade em voo. Ao receber alerta, parar a fila e terminar apenas o trecho seguro. Em falha crítica, invalidar a candidata e encerrar o executor isolado se o driver não responder.

## Testes obrigatórios

1. Simular queda de VRAM no meio do lote e impedir o despacho seguinte.
2. Congelar uma conclusão com adaptador de teste e observar o supervisor.
3. Oscilar ao redor do limite de RAM e verificar que o trabalho não reinicia sozinho.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Nenhuma submissão nova após o alerta. O supervisor registra a última revisão confirmada mesmo com o executor sem resposta.
- [x] O ensaio distingue pedido de parada, término medido e eventual demora do driver sem declarar sucesso prematuro.
- [x] O ensaio de executor travado termina sob controle do supervisor e não ordena reinicialização global da placa.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-07-gpu.md>) · [PR 208](https://github.com/frederico-kluser/ai-fantasy/pull/208)

Entregar cronologia das três interrupções. Reduzir a janela em voo se houver submissão após o sinal.

**Bloqueio.** Qualquer pendência em `VRM-07` impede [VRM-08](<VRM-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
