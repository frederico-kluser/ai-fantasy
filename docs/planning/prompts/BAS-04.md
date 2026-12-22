# BAS-04 — Indexar datas, habitantes e acontecimentos da base

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 116 de 136.
- **Pré-requisito** — [BAS-03](<BAS-03.md>) integrada e comprovada.
- **Branch** — `feat/bas-04-index-base-time-cuts`.
- **Título do PR** — `feat(bas): index base time cuts`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Diário publicado, checkpoints, datas, localizações e permissões de consulta.
- **Entrega** — Índice temporal que encontra o corte pedido sem carregar todo o histórico.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Construir na GPU índices ordenados por data, local, pessoa, bem e causa. Associar cada intervalo a um checkpoint anterior e segmentos suficientes para recompor o corte. Distinguir instante exato de fotografia mais próxima. Restringir respostas à perspectiva solicitada.

## Testes obrigatórios

1. Consultar o dia anterior e posterior à transferência de um moinho.
2. Procurar uma pessoa ainda não nascida sem expor seus fatos futuros.
3. Comparar página indexada com leitura completa autorizada de um intervalo de controle.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todas as consultas-teste retornam os mesmos registros ordenados que a leitura de referência, sem antecipar eventos.
- [ ] A primeira consulta de um corte carrega só o índice e as páginas ou deltas necessários, dentro do limite declarado.
- [ ] Os dois lados da venda expõem o titular vigente em cada instante e preservam a cláusula de uso independente.

## Evidência e retomada

Publicar plano de acesso e bytes lidos por consulta. Reconstruir índices inválidos sem reescrever o passado.

**Bloqueio.** Qualquer pendência em `BAS-04` impede [BAS-05](<BAS-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
