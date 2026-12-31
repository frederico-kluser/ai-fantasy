# VRM-03 — Impedir acesso a posições recicladas

[Etapa 02 · Garantir memória limitada e recuperação](<../../../ROADMAP.md#vrm>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 011 de 136.
- **Pré-requisito** — [VRM-02](<VRM-02.md>) integrada e comprovada.
- **Branch** — `feat/vrm-03-invalidate-reused-handles`.
- **Título do PR** — `feat(vrm): invalidate reused handles`.
- **Área prevista** — `crates/memory`, `kernels/memory`, `xtask`.

## História e escopo

Quem cria um mundo precisa conhecer o pico antes de ocupar a placa e conservar o último estado válido mesmo sob pressão.

- **Entrada** — Referência da fatia, operação, intervalo pedido e última geração conhecida.
- **Entrega** — Acesso com permissão e validade delimitadas ou erro antes da formação do endereço.
- **Referências** — [Memória, pressão e interrupção](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>).

## Funcionamento

Identificar cada fatia por arena, posição, geração, comprimento e permissões. Verificar faixas antes de formar endereço. A invalidação espera as leituras em voo. Ao esgotar a geração, aposentar a posição até reconstrução controlada da arena.

## Testes obrigatórios

1. Liberar A, reutilizar o mesmo endereço em B e rejeitar a chave de A.
2. Pedir intervalo que transborda na soma ou aponta para outra arena.
3. Simular último valor de geração e confirmar aposentadoria sem retorno a zero.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] Todas as referências expiradas falham sem modificar B ou suas bordas.
- [x] Nenhum endereço é derivado de soma sem verificação de capacidade e geração.
- [x] Uma chave de escrita inválida não pode ser aceita por uma operação de leitura indireta nem por conversão de tipo.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-31-vrm-03-gpu.md>) · [PR 199](https://github.com/frederico-kluser/ai-fantasy/pull/199)

Registrar o histórico de vida das fatias. Em acesso tardio, corrigir o dono e o evento que libera a posição.

**Bloqueio.** Qualquer pendência em `VRM-03` impede [VRM-04](<VRM-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
