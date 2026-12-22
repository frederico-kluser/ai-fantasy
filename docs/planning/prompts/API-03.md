# API-03 — Consultar uma revisão imutável

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 051 de 136.
- **Pré-requisito** — [API-02](<API-02.md>) integrada e comprovada.
- **Branch** — `feat/api-03-query-consistent-snapshots`.
- **Título do PR** — `feat(api): query consistent snapshots`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Revisão, instante, perspectiva, campos autorizados, tamanho de página e cursor.
- **Entrega** — Visão consistente com marca de revisão e continuação limitada, sem ponteiros externos.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Criar uma sessão de leitura fixada em versão, ramo, instante e permissões. Pedir páginas de dados por seleção explícita de campos. O dispositivo filtra e projeta. O host entrega cópias imutáveis com cursor vinculado à consulta. Distinguir ausente, desconhecido e valor zero.

## Testes obrigatórios

1. Ler três páginas enquanto o mundo avança e comparar com a leitura integral do corte.
2. Reutilizar cursor em outro ramo ou filtro e receber erro.
3. Consultar conta zerada, objeto inexistente e informação privada e distinguir os resultados permitidos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Uma paginação completa não perde nem duplica registros e preserva a mesma revisão em todas as páginas.
- [ ] O cliente nunca obtém coluna não solicitada ou memória reutilizada. O tamanho da resposta obedece ao limite.
- [ ] Um cursor de outra revisão falha antes de devolver a primeira linha do filtro incorreto.

## Evidência e retomada

Anexar respostas paginadas e custo em bytes. Em mistura de revisões, renovar o identificador da sessão e invalidar o cursor.

**Bloqueio.** Qualquer pendência em `API-03` impede [API-04](<API-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
