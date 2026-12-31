# VRM-05 — Publicar uma revisão inteira por vez

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 013 de 136.
- **Pré-requisito** — [VRM-04](<VRM-04.md>) integrada e comprovada.
- **Branch** — `feat/vrm-05-isolate-candidate-writes`.
- **Título do PR** — `feat(vrm): isolate candidate writes`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Raiz publicada, conjunto de alterações propostas e leitores ainda ativos.
- **Entrega** — Nova raiz indivisível ou descarte integral da candidata, com motivo de recusa.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Manter leitura estável da revisão aceita e escrever em páginas privadas de uma candidata. Marcar colunas sujas e validar contagens, limites e erros de kernel no dispositivo. Uma barreira libera a troca da raiz. Um erro descarta a candidata e preserva a raiz anterior.

## Testes obrigatórios

1. Alterar duas colunas e consultar entre as duas escritas, vendo apenas a revisão antiga.
2. Falhar imediatamente antes da troca e comparar os bytes aceitos.
3. Manter um leitor antigo durante duas publicações e respeitar o limite de páginas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Uma publicação altera a raiz exatamente uma vez e somente após validação coletiva.
- [x] Todas as falhas parciais conservam a revisão, inclusive as páginas não copiadas e os índices.
- [x] A revisão anterior continua acessível ao leitor até a liberação do último empréstimo ou encerramento explícito da sessão.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-05-gpu.md>) · [PR 206](https://github.com/frederico-kluser/ai-fantasy/pull/206)

Arquivar diagrama de posse e resumos antes e depois. Em leitura mista, corrigir a barreira e o tempo de vida das raízes.

**Bloqueio.** Qualquer pendência em `VRM-05` impede [VRM-06](<VRM-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
