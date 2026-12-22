# VEL-08 — Certificar a revisão otimizada em reserva inédita

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 128 de 136.
- **Pré-requisito** — [VEL-07](<VEL-07.md>) integrada e comprovada.
- **Branch** — `test/vel-08-certify-reference-performance`.
- **Título do PR** — `test(vel): certify reference performance`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Artefatos finais, limites de execução, matrizes de segurança e partição inédita.
- **Entrega** — Certificação vinculada aos bytes do produto e aos limites reais da máquina.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Fixar a revisão final de desempenho e abrir a partição independente. Repetir criação, consulta, continuação, paginação e teste de memória sob o mesmo protocolo. Reexecutar controles de sincronização, propriedade global e determinismo com os arranjos finais. Diferenciar limite comprovado de projeção.

## Testes obrigatórios

1. Verificar os perfis mínimos e uma tentativa acima da capacidade com recusa planejada.
2. Trocar a geometria de execução e repetir o caso mais sensível.
3. Omitir uma amostra lenta em cópia do relatório e exigir rejeição pelo contador de tentativas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada linha obrigatória da matriz tem evidência da mesma revisão, passa a regra de aprovação e não apresenta divergência nem erro de memória.
- [ ] A deriva, a latência de pausa e os custos de abertura permanecem no orçamento em conjunto, sem compensação entre critérios.
- [ ] O relatório sem a amostra lenta é rejeitado mesmo quando o conjunto restante cumpre todas as metas.

## Evidência e retomada

Entregar parecer por perfil e ligação de cada resultado ao artefato. Em falha, invalidar o parecer e requalificar a correção fora da reserva já vista.

**Bloqueio.** Qualquer pendência em `VEL-08` impede [LIB-01](<LIB-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
