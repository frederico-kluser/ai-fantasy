# VEL-02 — Determinar onde tempo e memória são gastos

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 122 de 136.
- **Pré-requisito** — [VEL-01](<VEL-01.md>) integrada e comprovada.
- **Branch** — `perf/vel-02-profile-device-hotspots`.
- **Título do PR** — `perf(vel): profile device hotspots`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Capturas separadas do calendário esparso e de disputas densas.
- **Entrega** — Lista dos custos dominantes com hipótese mensurável e economia máxima estimada.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Associar eventos da GPU a fases do domínio e capturar duração, número de lançamentos, bytes, esperas e períodos ociosos. Medir acessos, divergência e pressão de registradores quando o equipamento expuser os contadores. Ordenar oportunidades pelo ganho máximo possível na carga completa.

## Testes obrigatórios

1. Separar caso de calendário esparso de caso de mercado denso.
2. Identificar uma transferência redundante introduzida apenas na versão de diagnóstico.
3. Negar acesso a um contador opcional e distinguir indisponível de zero.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O relatório atribui pelo menos 95% do tempo de parede a intervalos classificados, sem somar duas vezes sobreposições.
- [ ] Os três maiores custos possuem hipótese, unidade, teste de refutação e impacto estimado no total.
- [ ] A transferência redundante introduzida no controle aparece com direção, volume e intervalo corretamente identificados.

## Evidência e retomada

Anexar rastros e classificação das fases. Se o resíduo exceder 5%, completar a instrumentação antes de escolher otimizações.

**Bloqueio.** Qualquer pendência em `VEL-02` impede [VEL-03](<VEL-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
