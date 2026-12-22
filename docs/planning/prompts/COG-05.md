# COG-05 — Planejar e refletir com conhecimento incompleto

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 069 de 136.
- **Pré-requisito** — [COG-04](<COG-04.md>) integrada e comprovada.
- **Branch** — `feat/cog-05-plan-with-limited-beliefs`.
- **Título do PR** — `feat(cog): plan with limited beliefs`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Conhecimento privado, ações aprendidas, intenção e orçamento de raciocínio.
- **Entrega** — Plano revisável com passos, hipóteses, custos e motivo de reavaliação.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Criar planos a partir de ações aprendidas, hipóteses e recursos conhecidos pelo ator. Limitar profundidade, passos de busca e reflexão sobre intenções alheias. Agendar reconsiderações de preocupações persistentes com custo de tempo. Usar domínio aleatório isolado para contrafactuais.

## Testes obrigatórios

1. Imaginar a venda de uma casa e preservar a titularidade real.
2. Invalidar uma etapa depois de uma notícia e replanejar só após a informação chegar.
3. Esgotar o limite de busca em um ciclo de dependências e registrar espera ou abandono.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhum futuro imaginado altera saldos reais, agenda pública ou sorteios de ação. Reflexão efetiva consome o tempo declarado.
- [ ] O plano nunca usa pensamento alheio não comunicado e todo esgotamento termina com diagnóstico.
- [ ] A venda imaginada mantém titularidade, disponibilidade e compromisso de venda no estado efetivo anterior.

## Evidência e retomada

Publicar árvore limitada e diferença entre imaginação e execução. Remover qualquer atalho que consulte o estado global fora da perspectiva.

**Bloqueio.** Qualquer pendência em `COG-05` impede [COG-06](<COG-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
