# BAS-02 — Gerar múltiplas sementes com isolamento de campanhas

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 114 de 136.
- **Pré-requisito** — [BAS-01](<BAS-01.md>) integrada e comprovada.
- **Branch** — `feat/bas-02-batch-world-generation`.
- **Título do PR** — `feat(bas): batch world generation`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Pedidos de formação independentes com orçamento controlado e sementes próprias.
- **Entrega** — Fila em lote com andamento, isolamento e cancelamento por mundo.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Agrupar na GPU trabalho de fundações independentes por fase e capacidade. Endereçar buffers, sorteios e eventos pelo mundo correto. Respeitar uma única fila supervisionada na máquina. Limitar concorrência por orçamento real e expor o progresso separado de cada pedido.

## Testes obrigatórios

1. Gerar quatro sementes individualmente e em lote nos dois sentidos de entrada.
2. Cancelar a segunda durante o povoamento e conferir as outras três.
3. Exceder o orçamento simultâneo e dividir a fila sem descartar receitas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada mundo válido tem o mesmo estado quando gerado sozinho e em qualquer ordem de lote.
- [ ] O cancelamento só libera os recursos do pedido correto e nenhum buffer influencia outra campanha.
- [ ] Cancelar a segunda receita não muda os selos nem o progresso lógico final das outras três campanhas.

## Evidência e retomada

Publicar ocupação por campanha e selos comparados. Em contaminação, rever o espaço de endereços e os identificadores de fila.

**Bloqueio.** Qualquer pendência em `BAS-02` impede [BAS-03](<BAS-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
