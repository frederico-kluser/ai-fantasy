# COG-02 — Manter memória, rumor, correção e esquecimento

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 066 de 136.
- **Pré-requisito** — [COG-01](<COG-01.md>) integrada e comprovada.
- **Branch** — `feat/cog-02-revise-private-beliefs`.
- **Título do PR** — `feat(cog): revise private beliefs`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Relatos, correções, grau de certeza e vínculos entre fontes.
- **Entrega** — Versões privadas de crenças consultáveis por época e histórico de revisão.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Gravar afirmação, origem, instante de aquisição, certeza, contestação e substituição. Propagar versões somente por canal autorizado. Reconhecer ecos da mesma origem e evitar contá-los como testemunhas independentes. Comprimir lembranças preservando fatos e compromissos duráveis.

## Testes obrigatórios

1. Circular um rumor por três pessoas e devolvê-lo à origem sem reforço indevido.
2. Corrigir um relato no ano 33 e consultar sua versão no ano 32.
3. Ultrapassar o limite de lembranças comuns mantendo dívida e vínculo ativos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda revisão aponta a uma fonte acessível. Correções só afetam escolhas posteriores ao recebimento.
- [ ] A memória respeita o teto e a compressão preserva evidência mínima para explicar efeitos e deveres vigentes.
- [ ] As três retransmissões do mesmo rumor continuam ligadas a uma única fonte de evidência.

## Evidência e retomada

Guardar cadeia de versões antes e depois da compressão. Rever regras de retenção se uma correção passar a valer no passado.

**Bloqueio.** Qualquer pendência em `COG-02` impede [COG-03](<COG-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
