# API-07 — Demonstrar que observar não altera a história

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 055 de 136.
- **Pré-requisito** — [API-06](<API-06.md>) integrada e comprovada.
- **Branch** — `test/api-07-prove-observer-isolation`.
- **Título do PR** — `test(api): prove observer isolation`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Trajetória fixa, quatro padrões de consulta e consumidores com velocidades distintas.
- **Entrega** — Relatório de igualdade lógica, pressão nos leitores e custo adicional de observação.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Executar a mesma vila sem cliente, com consultas contínuas, com dois leitores defasados e com cancelamentos. Usar os mesmos pedidos de avanço e comparar todas as confirmações sem contar os dados de telemetria. Medir contenção e filas em separado.

## Testes obrigatórios

1. Acompanhar diariamente uma pessoa e comparar com a execução silenciosa.
2. Descartar um leitor com cópia em voo e reabrir no cursor salvo.
3. Ler uma versão antiga enquanto outro cliente pausa e confirmar a versão de cada resposta.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os quatro modos coincidem por revisão em agenda, fatos, saldos e sorteios seguintes.
- [ ] Nenhum leitor induz bloqueio indefinido, crescimento de memória ou perda não sinalizada de cursor.
- [ ] A revisão entregue ao leitor antigo permanece identificável depois de uma pausa iniciada por outro cliente.

## Evidência e retomada

Publicar tabela de igualdade e custo de observação. Se influenciar a trajetória, remover a dependência entre fila pública e domínio.

**Bloqueio.** Qualquer pendência em `API-07` impede [API-08](<API-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
