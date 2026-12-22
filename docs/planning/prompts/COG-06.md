# COG-06 — Simular encontros e conversas por atos estruturados

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 070 de 136.
- **Pré-requisito** — [COG-05](<COG-05.md>) integrada e comprovada.
- **Branch** — `feat/cog-06-resolve-symbolic-encounters`.
- **Título do PR** — `feat(cog): resolve symbolic encounters`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Encontro com participantes, intenção, conteúdo e meios de comunicação.
- **Entrega** — Sequência de atos simbólicos com turnos, destinatários e interpretação individual.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Representar proposta, intenção, assunto, gesto, omissão, volume e alvo por códigos. Resolver turnos, recusa, interrupção, silêncio e saída no calendário. Projetar leituras diferentes para participantes e ouvintes. Produzir fatos estruturados sem geração de texto ou chamada de modelo.

## Testes obrigatórios

1. Combinar dois falantes concorrentes e manter uma ordem justificável.
2. Omitir uma cláusula de venda diante de terceiros e limitar o que cada um aprende.
3. Encerrar encontro por saída e confirmar o retorno à agenda maior.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada ato ocupa tempo e identifica emissor, destinatários e conteúdo que atravessou cada canal.
- [ ] A mesma sequência dispensa rede e modelo de linguagem, conserva leituras distintas e não bloqueia o calendário externo.
- [ ] Encerrar o encontro libera os participantes para a primeira obrigação posterior, sem consumir tempo em turnos inexistentes.

## Evidência e retomada

Entregar transcrição simbólica com instantes e projeções. Em vazamento, isolar o campo exposto antes de atualizar a memória.

**Bloqueio.** Qualquer pendência em `COG-06` impede [COG-07](<COG-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
