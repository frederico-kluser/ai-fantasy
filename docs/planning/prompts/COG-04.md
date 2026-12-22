# COG-04 — Priorizar necessidades, lazer e princípios

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 068 de 136.
- **Pré-requisito** — [COG-03](<COG-03.md>) integrada e comprovada.
- **Branch** — `feat/cog-04-rank-personal-motives`.
- **Título do PR** — `feat(cog): rank personal motives`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Alternativas conhecidas, recursos próprios, urgência, risco e princípios.
- **Entrega** — Lista elegível com valores inteiros, sorteio localizado e explicação da escolha ou espera.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Transformar necessidades e experiências acessíveis em desejos com prazo, importância, custo e condições. Classificar opções elegíveis incluindo espera, coragem, estresse e risco percebido. Tratar uma exceção moral como escolha custosa com registro de responsabilidade e efeito futuro.

## Testes obrigatórios

1. Confrontar compra de alimento, economia para casa e lazer sob a mesma renda.
2. Elevar a urgência até mudar a escolha segundo a tabela congelada.
3. Forçar ruptura excepcional de um princípio e exigir custo e possibilidade de reparação.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A soma dos pesos elegíveis e a faixa sorteada reproduzem cada escolha. Uma alternativa impossível tem massa zero.
- [ ] Toda exceção moral deixa causa e consequência identificáveis, e a espera permanece válida quando apropriada.
- [ ] A alteração da urgência muda a decisão no limite previsto, sem alterar a elegibilidade material das opções.

## Evidência e retomada

Anexar tabela de motivos e pares de controle. Corrigir a elegibilidade antes de ajustar pesos.

**Bloqueio.** Qualquer pendência em `COG-04` impede [COG-05](<COG-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
