# VEL-04 — Agrupar despachos sem perder capacidade de parar

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 124 de 136.
- **Pré-requisito** — [VEL-03](<VEL-03.md>) integrada e comprovada.
- **Branch** — `perf/vel-04-bound-dispatch-overhead`.
- **Título do PR** — `perf(vel): bound dispatch overhead`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Sequência de lançamentos, dependências, pontos de parada e custos de sincronização.
- **Entrega** — Programação de despachos aprovada por tempo total, equivalência e latência de parada.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Avaliar fusão de kernels com a mesma leitura, captura de sequências estáveis e reaproveitamento de configurações. Delimitar barreiras por dependência real e medir a maior janela sem consulta de parada. Manter os efeitos condicionados à validação de toda a candidata.

## Testes obrigatórios

1. Comparar lotes curtos e longos com a mesma agenda.
2. Pedir pausa no maior lote e verificar prazo e revisão publicada.
3. Injetar erro no último estágio de uma sequência reutilizada e rejeitar a candidata.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todo agrupamento aceito reduz custo ponta a ponta ou é descartado com resultado documentado. As barreiras necessárias permanecem verificadas.
- [ ] O maior lote aprovado respeita o prazo de recuo e conserva os selos de cada corte observável.
- [ ] O erro induzido no último kernel nunca publica as escritas anteriores do mesmo lote candidato.

## Evidência e retomada

Publicar número de lançamentos e distribuição de duração e parada. Reduzir ou rejeitar fusões que atrasem o supervisor.

**Bloqueio.** Qualquer pendência em `VEL-04` impede [VEL-05](<VEL-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
