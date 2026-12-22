# API-04 — Acompanhar fatos confirmados por cursor

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 052 de 136.
- **Pré-requisito** — [API-03](<API-03.md>) integrada e comprovada.
- **Branch** — `feat/api-04-stream-confirmed-changes`.
- **Título do PR** — `feat(api): stream confirmed changes`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Assinatura, cursor confirmado, filtros e limite de retenção do leitor.
- **Entrega** — Sequência incremental de efeitos com lacunas explícitas e procedimento de recuperação.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Oferecer assinatura local de intervalos publicados, com limite de itens e bytes. Entregar ID, revisão, instante, classe e causa visível. Um leitor confirma o cursor independentemente dos demais. Quando ficar para trás, devolver o primeiro intervalo faltante e permitir reconstruir a consulta pelo arquivo.

## Testes obrigatórios

1. Desconectar após o item 17 e retomar exatamente pelo 18.
2. Saturar a fila de um leitor e manter um segundo leitor atual.
3. Abortar uma revisão candidata e comprovar ausência de avisos sobre seus efeitos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Até o limite contratado, o fluxo reconstituído coincide com o diário autorizado e possui ordem total.
- [ ] Toda lacuna é explícita e recuperável por consulta. O ritmo de leitura não decide o instante ou a sequência dos efeitos do motor.
- [ ] A sequência retomada após o item 17 começa no 18 e não repete o último fato já confirmado.

## Evidência e retomada

Apresentar cursores, itens e limites do ensaio. Corrigir a retenção se um intervalo aceito não puder ser solicitado novamente.

**Bloqueio.** Qualquer pendência em `API-04` impede [API-05](<API-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
