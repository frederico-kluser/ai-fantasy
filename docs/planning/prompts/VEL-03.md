# VEL-03 — Reduzir bytes por entidade e acesso disperso

[Etapa 16 · Otimizar e medir o custo real na RTX](<../../../ROADMAP.md#vel>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 123 de 136.
- **Pré-requisito** — [VEL-02](<VEL-02.md>) integrada e comprovada.
- **Branch** — `perf/vel-03-tune-column-access`.
- **Título do PR** — `perf(vel): tune column access`.
- **Área prevista** — `benches/reference`, `kernels`, `crates/telemetry`.

## História e escopo

Quem usa a máquina para criar mundos precisa de ganho verificável, consumo previsível e margem para continuar usando o computador.

- **Entrada** — Mapas de colunas, distribuição de acesso, extremos e taxas de ocupação.
- **Entrega** — Comparativo entre arranjos físicos com ganho líquido e equivalência lógica.
- **Referências** — [Metas](<../../engineering/gpu-qualification.md#metas-quantitativas>) · [Medições](<../../engineering/gpu-qualification.md#desenho-dos-ensaios>).

## Funcionamento

Separar campos frequentes de histórico frio, alinhar colunas e agrupar eventos por tipo e região de dados sem mudar a prioridade lógica. Medir transações úteis, espaço por entidade, bytes de índice e custo da reorganização. Preservar uma forma canônica independente do layout.

## Testes obrigatórios

1. Comparar layout atual e candidato em população dispersa e vila densa.
2. Compactar após muitas saídas mantendo consultas por ID.
3. Aplicar todos os valores extremos para detectar truncamento em campos estreitos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda organização promovida preserva bits, suporte e histórico e respeita a margem de VRAM.
- [ ] Publicar o confronto de bytes e tempo. Manter a anterior se o ganho local desaparecer ao incluir reorganização ou violar limite global.
- [ ] Os valores mínimo e máximo de cada campo alterado fazem ida e volta sem perda de informação.

## Evidência e retomada

Anexar tabela por coluna e decisão de manter ou rejeitar cada variante. Reverter o layout divergente e repetir a comparação.

**Bloqueio.** Qualquer pendência em `VEL-03` impede [VEL-04](<VEL-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
