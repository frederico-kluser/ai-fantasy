# VRM-04 — Conter transferências e leitores lentos

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 012 de 136.
- **Pré-requisito** — [VRM-03](<VRM-03.md>) integrada e comprovada.
- **Branch** — `feat/vrm-04-fence-transfer-rings`.
- **Título do PR** — `feat(vrm): fence transfer rings`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Páginas, revisão, direção de cópia, limite da fila e confirmações de leitura.
- **Entrega** — Anel com posições rastreáveis, empréstimos contados e retorno por evento concluído.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Criar anel limitado de blocos de RAM fixada para entrada e saída. Controlar os estados livre, em cópia, pronto e emprestado com eventos do driver. Reservar uma via para confirmação. Um consumidor atrasado recebe sinal de lacuna ou fila cheia com o cursor anterior.

## Testes obrigatórios

1. Segurar todos os empréstimos de leitura e verificar a via de confirmação.
2. Concluir cópias fora de ordem e associar cada resposta à revisão correta.
3. Cancelar uma transferência em voo e atrasar a reutilização até o evento.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] A RAM fixada fica dentro do teto e nenhum bloco emprestado é sobrescrito.
- [x] Nenhuma resposta mistura partes de duas revisões ou perde silenciosamente um intervalo.
- [x] O cancelamento devolve a posição ao conjunto livre uma única vez após a cópia, inclusive com confirmação atrasada.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-04-gpu.md>) · [PR 205](https://github.com/frederico-kluser/ai-fantasy/pull/205)

Anexar sequência de eventos e bytes nas duas direções. Em bloqueio, separar a fila de controle da fila de observação.

**Bloqueio.** Qualquer pendência em `VRM-04` impede [VRM-05](<VRM-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
