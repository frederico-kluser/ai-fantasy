# DET-02 — Separar identidade de posição física

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 018 de 136.
- **Pré-requisito** — [DET-01](<DET-01.md>) integrada e comprovada.
- **Branch** — `feat/det-02-allocate-stable-identities`.
- **Título do PR** — `feat(det): allocate stable identities`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Pedidos de criação com época, classe, entidade de origem e ordem dentro da causa.
- **Entrega** — Mapa estável de identidade lógica para posição atual e histórico de posições desocupadas.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Numerar criações por época, classe, causa e ordem canônica dentro da causa. A GPU calcula contagens e prefixos por bloco antes de atribuir faixas. Reordenar colunas ou remover entidades deixa intactas as referências históricas. Reservar espaço para esgotamento detectável.

## Testes obrigatórios

1. Criar gêmeos da mesma causa e obter duas identidades estáveis.
2. Compactar um bloco removendo a primeira pessoa e resolver a última pelo mesmo ID.
3. Forçar o último identificador válido e rejeitar a emissão seguinte antes de publicar.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero colisões e zero reuso de identidade após remoção ou compactação.
- [ ] Permutar blocos e ordem de entrada produz o mesmo mapa lógico e as mesmas causas.
- [ ] O identificador de uma pessoa removida continua apontando para seu histórico mesmo após ocupar a posição com outra pessoa.

## Evidência e retomada

Anexar tabela causa, ID e posição antes e depois. Em divergência, procurar dependência do índice de thread ou da ordem de chegada.

**Bloqueio.** Qualquer pendência em `DET-02` impede [DET-03](<DET-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
