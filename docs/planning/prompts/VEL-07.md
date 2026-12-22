# VEL-07 — Demonstrar estabilidade sob criação e descarte repetidos

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 127 de 136.
- **Pré-requisito** — [VEL-06](<VEL-06.md>) integrada e comprovada.
- **Branch** — `test/vel-07-soak-test-world-memory`.
- **Título do PR** — `test(vel): soak test world memory`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Ciclos de criação e descarte, carga de duas horas e pontos de observação em repouso.
- **Entrega** — Séries de memória e diagnóstico por proprietário, fase e tipo de recurso.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Executar um ciclo supervisionado de criação, consulta, ramificação, gravação, interrupção e reabertura. Medir separadamente bytes vivos próprios, reservas reutilizáveis, RAM fixada, RSS, VRAM observada e espaço em disco. A cada ciclo conferir os donos restantes contra o conjunto esperado.

## Testes obrigatórios

1. Completar 1.000 ciclos de base pequena e duas horas de carga representativa em série.
2. Alternar respostas pequenas e páginas grandes com leitores lentos.
3. Cancelar a cada fase em ciclos separados e aguardar a conclusão dos eventos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero bytes próprios órfãos após fechamento, zero uso após liberação e deriva residual dentro dos limites do protocolo.
- [ ] Nenhum ciclo excede teto, perde capacidade de parar ou usa o arquivo para ocultar crescimento sem limite.
- [ ] Cada uma das 1.000 liberações deixa a contagem de recursos próprios no nível esperado e nenhuma tendência excede o limite de deriva.

## Evidência e retomada

Anexar séries e contagem por dono. Ao primeiro crescimento sustentado, encerrar a carga, preservar telemetria e corrigir a origem.

**Bloqueio.** Qualquer pendência em `VEL-07` impede [VEL-08](<VEL-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
