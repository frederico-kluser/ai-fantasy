# COG-03 — Distinguir emoção, estresse, hábito e traço

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 067 de 136.
- **Pré-requisito** — [COG-02](<COG-02.md>) integrada e comprovada.
- **Branch** — `feat/cog-03-evolve-emotions-and-traits`.
- **Título do PR** — `feat(cog): evolve emotions and traits`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Experiências, necessidades, período de exposição e objeto de valor pessoal.
- **Entrega** — Atualizações temporais separadas de emoção, carga, hábito e traço durável.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Integrar reações de curta duração e carga acumulada com tempos e limites separados. Consolidar padrões de convivência e infância somente após exposição suficiente. Associar afeto a pessoas, objetos e princípios. Registrar mudança por causa e restringir sua leitura ao próprio morador.

## Testes obrigatórios

1. Aplicar um susto e observar o fim da reação sem apagar o traço anterior.
2. Expor dois irmãos a histórias diferentes e comparar o apego ao mesmo objeto.
3. Dividir um período de descanso em quatro partes e obter o mesmo resíduo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Um episódio isolado não fixa um padrão que exige repetição. Campos transitórios e persistentes seguem curvas distintas documentadas.
- [ ] Preço público e acesso a um objeto jamais revelam por si o afeto privado.
- [ ] Uma resposta visível pode revelar o gesto, sem expor o valor interno de apego atribuído ao bem.

## Evidência e retomada

Apresentar curvas, exposições e limiares. Em mudança injustificada, localizar a atualização que confundiu reação com aprendizagem.

**Bloqueio.** Qualquer pendência em `COG-03` impede [COG-04](<COG-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
