# VEL-05 — Sobrepor cópias e gravação com cálculo independente

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 125 de 136.
- **Pré-requisito** — [VEL-04](<VEL-04.md>) integrada e comprovada.
- **Branch** — `perf/vel-05-overlap-bounded-io`.
- **Título do PR** — `perf(vel): overlap bounded io`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Páginas modificadas, fila de gravação, consumidores e eventos de conclusão.
- **Entrega** — Plano de sobreposição com limite de trabalho em voo e custo de drenagem medido.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Planejar eventos entre fila de cálculo, cópia e gravação. Exportar apenas páginas alteradas ou solicitadas em blocos limitados. Medir amplificação de escrita e transferências por revisão. Impedir que o trabalho em voo ultrapasse a capacidade de retornar à última raiz segura.

## Testes obrigatórios

1. Atrasar artificialmente o armazenamento e observar a contrapressão.
2. Solicitar um indicador pequeno num mundo grande e medir os bytes trazidos ao host.
3. Desconectar um leitor durante uma cópia e continuar com os demais.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhuma consulta escalar transfere o mundo completo e nenhum avanço normal lê de volta todas as colunas só para decidir.
- [ ] Todos os modos mantêm o limite de páginas em voo e a publicação durável reconhece apenas conteúdo confirmado.
- [ ] O tempo total inclui a gravação da última página suja e sua confirmação pelo armazenamento.

## Evidência e retomada

Arquivar diagrama de sobreposição e bytes por direção. Se o ganho vier de escrita adiada, incluir a drenagem final e medir novamente.

**Bloqueio.** Qualquer pendência em `VEL-05` impede [VEL-06](<VEL-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
