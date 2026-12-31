# VRM-06 — Recusar estouros de filas e falta de memória

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 014 de 136.
- **Pré-requisito** — [VRM-05](<VRM-05.md>) integrada e comprovada.
- **Branch** — `feat/vrm-06-contain-capacity-failures`.
- **Título do PR** — `feat(vrm): contain capacity failures`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Contagens por produtor, capacidade declarada e sequência de erros injetados.
- **Entrega** — Plano de emissão que cabe por inteiro ou recusa informando a primeira reserva impossível.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Fazer uma passagem de contagem e reservar a saída completa antes de emitir itens. Distinguir esgotamento do perfil, memória concorrente e perda do dispositivo. Testar injeção de falha no adaptador sem pressionar a máquina real. Dispensar páginas temporárias somente quando seguro.

## Testes obrigatórios

1. Gerar 63, 64 e 65 itens para 64 posições e recusar o lote de 65 inteiro.
2. Falhar a enésima reserva, cobrindo cada uma em execuções separadas.
3. Reduzir a memória livre informada após o cálculo inicial e abortar antes da emissão.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Zero truncamentos, comandos parcialmente aceitos ou tentativas ilimitadas.
- [x] Cada ponto de falha libera as reservas já obtidas ou encerra o contexto inválido com diagnóstico.
- [x] Após cada falha recuperável o lote original cabe novamente com a capacidade restaurada e produz a saída completa.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-06-gpu.md>) · [PR 207](https://github.com/frederico-kluser/ai-fantasy/pull/207)

Publicar tabela de injeções, capacidade pedida e disponível. Corrigir o primeiro vazamento e repetir toda a matriz.

**Bloqueio.** Qualquer pendência em `VRM-06` impede [VRM-07](<VRM-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
