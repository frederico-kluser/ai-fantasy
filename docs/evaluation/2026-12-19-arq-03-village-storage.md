# Verificação do armazenamento em blocos da vila

**2026-12-19 · ARQ-03.** Relatório da gravação local em blocos canônicos, do
índice atômico, da revisão esperada, dos recibos idempotentes, da recuperação e
da medição de bytes. A especificação é
[armazenamento da vila](<../engineering/village-storage.md>); o ADR,
[0045](<../architecture/adr/0045-village-chunked-storage.md>). Nenhum caso
depende de rede, chave, relógio real ou modelo.

## Resultado

O [PR #110](<https://github.com/frederico-kluser/ai-fantasy/pull/110>) entrega o
contrato puro de blocos, manifestos, índice, recibos e publicação em
`packages/engine/src/village/storage*.ts`, exportado por `@ai-fantasy/engine`: os
tipos e constantes `VILLAGE_STORAGE_*`, as funções de selagem, digest,
confirmação, verificação, parse, lookup e publicação e os três esquemas de
documento. O servidor entrega as rotas `/api/village`, o repositório de blocos,
o índice atômico, o parser de parâmetros e os erros estáveis. O teste do ponto
de entrada confere a lista completa da API pública, incluindo os nomes de LAR-02.

Os testes novos passam: `packages/engine/src/village/storage.test.ts` tem 14
testes; `apps/server/src/village-routes.test.ts` tem 21;
`apps/server/src/village-store.test.ts` tem 1; e
`scripts/eval/village-storage.test.ts` tem 2. O `npm run coverage` passou com
**4.114 testes em 235 arquivos**, **90,62% de linhas** e **78,42% de ramos** no
repositório, com os limiares do motor aprovados. O `npm run coverage:diff` mediu
**88,19% das linhas novas** (508 de 576; mínimo 60%). `npm run lint`,
`npm run typecheck`, `npm run docs:lint` e `npm run governance` passaram na
mesma árvore, e a branch foi sincronizada com a `main` por merge, preservando
LAR-02 e o restante do histórico.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Queda entre bloco e índice | Bloco da revisão 2 enviado e aceito sem confirmação; servidor reiniciado no mesmo `DATA_DIR` | A revisão 1 continua no ponteiro; o reenvio do mesmo bloco devolve `duplicate: true`; a publicação seguinte da revisão 2 é aceita. |
| Dois escritores na mesma revisão | Dois candidatos diferentes para a revisão 2, ambos com `expectedRevision: 1`, publicados em paralelo | `Promise.all` devolve um `200` e um `409 REVISION_CONFLICT`; o índice tem uma única revisão 2, com a raiz do vencedor. |
| Carga que supera 32 MiB no total | Três blocos de 11 MiB de payload repetido, cada um abaixo do limite padrão | Cada pedido é aceito e a revisão publica com `payloadBytes` 34.603.008; um corpo único de 32 MiB + 1 recebe 413 `BODY_TOO_LARGE`. |
| Interrupção entre o envio dos dados e a troca do manifesto | Blocos da revisão seguinte enviados sem `POST .../revisions` | O ponteiro permanece na revisão anterior; depois do reinício, o bloco reenviado é duplicado e a publicação só ocorre na confirmação. |
| Interrupção depois da troca e antes da resposta | Publicação da revisão 2 concluída, resposta descartada e servidor reiniciado | O reenvio com a mesma chave e o mesmo corpo devolve o mesmo recibo; há exatamente duas revisões, não três. |
| Campanha como único corpo excessivo | `PUT` de 33.554.433 bytes em `application/json` | 413 `BODY_TOO_LARGE` antes de a rota tocar no disco; nenhum arquivo é criado. |
| Ponteiro para bloco ausente | Publicação pedindo um digest que nunca foi enviado, e depois um bloco apagado de uma revisão já publicada | 409 `BLOCK_MISSING` nas duas situações; o índice anterior e a revisão 1 continuam legíveis. |
| Gravação sobre revisão nova | Escritor com `expectedRevision: 0` depois de a revisão 1 já estar publicada | 409 `REVISION_CONFLICT`; o ponteiro, o manifesto e o recibo da revisão 1 ficam iguais. |
| Repetir a chave e o corpo; mesma chave com outro corpo | Mesmo `Idempotency-Key` e mesmo corpo, e depois mesma chave com outros digests | O mesmo recibo e uma única revisão no primeiro caso; 409 `IDEMPOTENCY_CONFLICT` e índice inalterado no segundo. |
| Leitura da versão antiga e da nova | Revisão 1 e revisão 2 publicadas, com o bloco da revisão 2 apagado numa cópia | A revisão 1 continua completa; a revisão 2 devolve 409 `BLOCK_MISSING` em vez de um manifesto parcial. |

## Critérios de aceite

- **Leitor sempre encontra a última revisão completa.** O índice só muda no
  `rename` atômico depois de o manifesto ser gravado; os testes de dois
  escritores, queda entre bloco e índice e bloco ausente mostram o ponteiro na
  última revisão completa. `GET .../revisions/:revision` verifica todos os
  manifestos e blocos antes de responder.
- **Retomar envio evita duplicatas e respeita o limite por requisição sem
  registrar conteúdo sensível.** Bloco repetido devolve `duplicate: true`; o
  total de três blocos passa de 32 MiB sem nenhum pedido acima do limite; o log
  em `LOG_LEVEL=trace` não contém o payload privado, o valor da chave de
  idempotência nem a chave do OpenRouter. O limite vale para o corpo comprimido e
  para o bloco descomprimido.
- **Todos os pedidos respeitam a configuração; só há leitura integral da versão
  antiga ou da nova; reenviar após resposta perdida publica uma vez.** Limites
  menores de `SESSION_BODY_LIMIT_BYTES` produzem 413 no corpo comprimido e no
  bloco descomprimido; as revisões 1 e 2 permanecem completas e separadas; o
  reenvio da chave e do corpo após reinício devolve o mesmo recibo e não cria
  revisão extra.
- **Ponteiro para bloco ausente ou gravação sobre revisão nova é conflito
  tipado; o índice anterior é mantido.** `BLOCK_MISSING`,
  `REVISION_CONFLICT` e `IDEMPOTENCY_CONFLICT` são 409 estáveis; o índice lido
  depois de cada conflito continua na revisão anterior.

## Invariantes verificadas

- **Bloco e tamanho.** O bloco declara `payloadBytes` igual ao UTF-8 do payload;
  `blockBytes` é derivado do documento canônico selado; o digest cobre o corpo
  com etiqueta de domínio e não muda com a ordem das chaves. Payload alterado,
  `payloadBytes` incoerente e versão desconhecida são recusados.
- **Classe de armazenamento.** Só `HISTORY` é autoritativa e entra na cadeia;
  `PROJECTION` e `PRESENTATION` são derivadas e o parser as recusa com
  `STORAGE_CLASS_REFUSED`. O servidor não tem rota de projeção nem de cache nesta
  etapa.
- **Cadeia e manifesto.** O primeiro bloco parte de `VILLAGE_STORAGE_ORIGIN`; o
  `previous` de cada bloco seguinte é o digest anterior; o `root` do manifesto é
  o último digest; a confirmação cobre corpo, blocos e `previousRoot`. Manifesto
  com `previous` alterado ou bloco faltante é recusado.
- **Índice atômico e recibos.** O índice valida revisões densas, ponteiro igual ao
  último resumo e recibos coerentes. A transição de publicação verifica índice,
  manifesto, revisão esperada, `previousRoot` e correspondência dos digests antes
  de devolver o índice novo. O teste de armazenamento com o `rename` do índice
  ocupado confirma que o manifesto pode ficar órfão sem publicar a revisão.
- **Revisão esperada e idempotência.** A mesma chave e o mesmo corpo reutilizam o
  recibo; a mesma chave com outro corpo é conflito; revisão atrasada é conflito;
  o índice anterior não é alterado. A chave é guardada só como digest e o
  cabeçalho está na redação do log.
- **Limites e privacidade.** O upload aceita JSON canônico ou gzip, o servidor
  recomprime para armazenar e mede `requestBytes`, `uncompressedBytes`,
  `payloadBytes` e `storedBytes`. O limite de sessão vale nas duas pontas da
  compressão. O log de pedidos não recebe payload nem `Idempotency-Key`.
- **Leitura completa.** A revisão 1 e a revisão 2 têm manifestos e blocos
  próprios; apagar um bloco da revisão 2 produz conflito tipado sem afetar a
  revisão 1. Um único corpo acima do limite é 413 antes de criar arquivo.

## Medição de tamanhos

`node scripts/eval/village-storage.ts`, com o limite de sessão padrão de
33.554.432 bytes, mediu:

| Cenário | Blocos | Payload | Pedido (gzip) | Armazenado |
| --- | ---: | ---: | ---: | ---: |
| repetido (4 × 512 KiB) | 4 | 2.097.152 | 2.800 | 2.800 |
| variável (4 × 512 KiB) | 4 | 2.097.152 | 1.580.360 | 1.580.360 |
| repetido grande (3 × 11 MiB) | 3 | 34.603.008 | 34.229 | 34.229 |
| corpo único excessivo | 1 | — | 33.554.433 | 0 (413) |

O payload variável tem o mesmo tamanho descomprimido do repetido e comprimiu
para cerca de 75% do original, enquanto o repetido caiu para cerca de 0,1%.
Os bytes do pedido e os bytes armazenados coincidem porque o servidor recomprime
com o mesmo codec determinístico. Os dados são sintéticos; os números medem
transporte e compressão, não tempo de parede, disco ou capacidade de uma
campanha de 50 anos.

## Limites

Não há apresentação do navegador, economia, ramos/forks (ARQ-04), remoção de
campanha ou índice incremental de leitura. A leitura de uma revisão percorre e
verifica todos os manifestos e blocos até ela; o custo de campanhas reais e o
tempo de retomada pertencem a VIL-03. O digest da cadeia é FNV-1a canônico, sem
autenticação criptográfica; a origem confiável da raiz continua externa, como
R05 registra. Os arquivos locais não são criptografados. Projeção privada e cache
de apresentação são camadas de contrato fora da cadeia, não uma autorização de
acesso à máquina.

## Reprodução

```bash
npx vitest run --project engine src/village/storage.test.ts src/index.test.ts
npx vitest run --project server src/village-routes.test.ts src/village-store.test.ts
npx vitest run --project scripts scripts/eval/village-storage.test.ts
node scripts/eval/village-storage.ts
npm run coverage
npm run coverage:diff
npm run lint
npm run typecheck
npm run docs:lint
npm run governance
```
