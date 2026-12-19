# Armazenamento local em blocos da vila

> **ARQ-03 · 2026-12-19.** Fixa a gravação local das histórias da vila em
> blocos canônicos, o índice atômico, a revisão esperada, o recibo idempotente e
> o guia de recuperação. O contrato observável está em
> [contrato da vila](<../architecture/village.md>) §4.2, §5.5, §6.3, §7.5 e §8;
> a decisão estrutural está no
> [ADR 0045](<../architecture/adr/0045-village-chunked-storage.md>). O código do
> motor fica em `packages/engine/src/village/storage*.ts`, o servidor em
> `apps/server/src/village-*.ts` e a evidência em
> [verificação do armazenamento](<../evaluation/2026-12-19-arq-03-village-storage.md>).

## 1. Escopo e autoridade

O arquivo histórico da vila é autoritativo e imutável por revisão. Ele é
publicado por blocos canônicos encadeados por digest, com um manifesto por
revisão e um índice atômico que guarda o ponteiro da última revisão completa, os
resumos das revisões e os recibos de publicação. O cliente envia os blocos em
pedidos separados, cada um dentro de `SESSION_BODY_LIMIT_BYTES`; o servidor
verifica o digest, o tamanho descomprimido e o tamanho armazenado, e só publica
depois de confirmar o manifesto.

O núcleo só calcula com inteiros e valores validados; ele não lê arquivo,
relógio, rede, compressor ou modelo. A leitura, a compressão, as filas e as
rotas pertencem ao servidor. A apresentação do navegador e as mecânicas
econômicas que consomem esses contratos ficam fora desta etapa.

**Sinal de bloqueio.** Um ponteiro aponta para bloco ausente ou uma gravação
tenta publicar sobre uma revisão que já avançou. **Retomada.** Manter o índice
anterior, identificar o conflito tipado, reenviar os blocos que faltam ou repetir
a publicação com a revisão esperada correta e anexar a evidência do caso.

## 2. Arquivo histórico, projeção privada e cache de apresentação

| Camada | Papel | Autoridade | Persistência | Entra na revisão? |
| --- | --- | --- | --- | --- |
| `HISTORY` | Fatos, cópias, instantâneos, log e metadados canônicos da campanha | Autoritativa | Durável | Sim |
| `PROJECTION` | Leitura derivada e privada de um observador, corte e permissão | Derivada | Fora da cadeia; pode ser refeita | Não |
| `PRESENTATION` | Texto ou cache de apresentação, inclusive saída de modelo | Derivada e descartável | Não | Não |

A tabela executável é `VILLAGE_STORAGE_CLASS_RULES`: somente `HISTORY` é
`authoritative` e `inHistory`; `PROJECTION` é persistível, mas derivada e fora do
histórico; `PRESENTATION` é descartável. O bloco e o manifesto declaram a classe
`HISTORY` e `parseVillageStorageBlock`/`parseVillageStorageManifest` recusam
`PROJECTION` ou `PRESENTATION` com `STORAGE_CLASS_REFUSED` antes de gravar. O
servidor grava blocos, manifestos e índice apenas sob
`data/village/campaigns/<campaignId>/`; nenhuma rota desta etapa grava projeção
ou cache.

A projeção privada continua sendo a leitura filtrada de ARQ-01 (`projectVillageArchive`)
e um relato ou cache de apresentação continua fora do histórico. O cache de
apresentação tem autorização própria e não pode reutilizar uma entrada quando
mudar campanha, ramo, corte, intervalo, revisão, hash, perspectiva, modo de
leitura, permissão, papel, idioma, rubrica, pergunta, instrução, versão do codec
ou modelo; essa política permanece no contrato §6.3. Nenhuma dessas camadas move
o ponteiro nem entra no recibo de publicação.

## 3. Bloco canônico

`VillageStorageBlock` tem os campos abaixo. O digest cobre o corpo sem o campo
`digest`, com a etiqueta de domínio `village-storage-block`; objetos com a mesma
informação em outra ordem de chaves dão o mesmo digest.

| Campo | Regra |
| --- | --- |
| `formatVersion` | `VILLAGE_STORAGE_FORMAT_VERSION` (1). Versão desconhecida é recusada. |
| `storageClass` | `HISTORY`. Outra classe é recusada antes do uso. |
| `campaign` | Inteiro seguro ≥ 0; identifica a campanha. |
| `revision` | Inteiro seguro ≥ 1; é a revisão que o bloco compõe. |
| `sequence` | Inteiro seguro ≥ 0; posição do bloco dentro da revisão. |
| `previous` | Digest anterior ou `VILLAGE_STORAGE_ORIGIN` no primeiro bloco da campanha. |
| `payload` | Texto canônico opaco do conteúdo histórico; não é prosa de apresentação. |
| `payloadBytes` | Bytes UTF-8 de `payload`, conferidos pelo codec. |
| `digest` | Hash canônico FNV-1a 64 com a etiqueta de domínio; 16 hexadecimais. |

Um bloco vazio não é aceito (`INVALID_STORAGE_BLOCK`). O tamanho do documento
canônico selado é derivado como `blockBytes` no manifesto; ele inclui o próprio
envelope e o digest, e é diferente de `payloadBytes` e do tamanho comprimido.

O payload é opaco nesta camada: quem o consome valida o documento interno com o
contrato de ARQ-01 ou ARQ-02 antes de usá-lo. O bloco não cria fatos, não altera
o estado da vila e não chama modelo.

## 4. Manifesto, revisão e índice

`confirmVillageStorageManifest` recebe os blocos selados de uma revisão,
verifica a campanha, a revisão (`previousRevision + 1`), a sequência, o
`previousRoot` e o encadeamento de cada bloco, e devolve:

- `storageClass: HISTORY`, `campaign`, `revision`, `previousRevision` e
  `previousRoot`;
- `blocks`: referências com `sequence`, `previous`, `digest`, `payloadBytes` e
  `blockBytes`;
- `root`: o digest do último bloco;
- `confirmation`: hash canônico do corpo com a etiqueta
  `village-storage-manifest`.

O manifesto lista apenas os blocos que a revisão acrescenta. Uma revisão antiga
continua legível pelos seus próprios manifestos; o primeiro bloco de cada revisão
aponta para o `root` da revisão anterior. `parseVillageStorageManifest` valida a
forma estrita e `checkVillageStorageManifest` confere versão, classe, revisão,
cadeia, raiz e confirmação. Bloco ausente é `BLOCK_MISSING`; bloco alterado ou
referência incoerente é `INVALID_STORAGE_MANIFEST`/`INVALID_STORAGE_BLOCK`.

O índice atômico tem:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion`, `campaign` | Versão e campanha do índice. |
| `pointer` | `{ revision, root, manifest }` da última revisão completa, ou `null` antes da primeira publicação. |
| `revisions` | Resumos densos 1..N com revisão anterior, raiz, manifesto, contagem de blocos, `payloadBytes` e `blockBytes`. |
| `receipts` | Recibos ordenados pelo digest da chave, cada um com impressão do corpo e recibo autorizado. |

`emptyVillageStorageIndex` cria o índice vazio. `checkVillageStorageIndex` e
`parseVillageStorageIndex` conferem a cadeia densa, o ponteiro igual ao último
resumo, os recibos coerentes e a ausência de versão desconhecida. O índice é o
único ponto de publicação: o manifesto é gravado antes e o `rename` atômico do
`index.json` publica revisão, recibo e ponteiro juntos.

## 5. Rotas locais

O servidor usa o mesmo app Fastify em `127.0.0.1`, a proteção de Host/Origin e
o limite de sessão `SESSION_BODY_LIMIT_BYTES` (padrão 33.554.432 bytes). O limite
vale para o corpo comprimido do pedido e para o bloco descomprimido; um ou outro
acima do teto recebe 413 `BODY_TOO_LARGE`. O parser aceita `application/gzip` ou
`application/json` canônico no upload de bloco; JSON de outra rota é o JSON normal
do servidor.

| Pedido | Corpo | Resposta |
| --- | --- | --- |
| `PUT /api/village/campaigns/:campaignId/blocks/:digest` | Bloco canônico em `application/json` ou `application/gzip` | `200 { digest, revision, sequence, previous, duplicate, requestBytes, uncompressedBytes, payloadBytes, storedBytes }` |
| `POST /api/village/campaigns/:campaignId/revisions` | `application/json` `{ expectedRevision, blocks: [digests] }` e cabeçalho `Idempotency-Key` | `200` com o recibo `{ formatVersion, storageClass, campaign, revision, expectedRevision, root, manifest, blockCount, payloadBytes, blockBytes }` |
| `GET /api/village/campaigns/:campaignId` | — | `200 { campaign, pointer, revisions }`; `404` antes da primeira publicação |
| `GET /api/village/campaigns/:campaignId/revisions/:revision` | — | `200 { campaign, revision, root, manifests }` com todos os manifestos 1..revision verificados e seus blocos presentes |
| `GET /api/village/campaigns/:campaignId/blocks/:digest` | — | `200` com o bloco canônico; `404` se o arquivo não existe |

Ids de campanha são inteiros seguros não negativos, revisões são inteiras
positivas e digests são 16 hexadecimais minúsculos; fora do padrão é 400
`INVALID_ID`. O upload grava `blocks/<digest>.json.gz`, sempre recomprimido pelo
servidor. O mesmo bloco reenviado devolve `duplicate: true` sem criar outro
arquivo. A confirmação usa a fila por campanha: uma segunda publicação na mesma
revisão esperada perde com `REVISION_CONFLICT` e o índice vencedor permanece.

Mensagens de erro são valores estáveis, nunca payload: `INVALID_STORAGE_BLOCK`,
`INVALID_STORAGE_MANIFEST`, `INVALID_STORAGE_REQUEST`,
`UNSUPPORTED_STORAGE_VERSION`, `STORAGE_BLOCK_UNCONFIRMED`,
`STORAGE_MANIFEST_UNCONFIRMED` e `STORAGE_CLASS_REFUSED` são 400;
`BLOCK_MISSING`, `REVISION_CONFLICT`, `IDEMPOTENCY_CONFLICT`, `STORAGE_BUSY` e
`STORAGE_CORRUPT` são 409. O log de pedidos não registra corpo nem o cabeçalho
`Idempotency-Key`, que também está na lista de redação do pino. O servidor não
grava chave do OpenRouter, payload privado ou o valor da chave de idempotência.

## 6. Revisão esperada, idempotência e conflitos

A chave de idempotência é convertida em digest por
`villageStorageRequestKeyDigest` e nunca é guardada nem registrada em texto. O
corpo é resumido por `villageStoragePublicationFingerprint` sobre
`expectedRevision` e a lista ordenada de digests. `lookupVillageStoragePublication`
devolve um dos estados:

- **FOUND** — a mesma chave com o mesmo corpo; o recibo autorizado é devolvido e
  o índice não muda;
- **CONFLICT** — a mesma chave com outro corpo; `IDEMPOTENCY_CONFLICT`;
- **STALE** — a revisão esperada está atrás do ponteiro atual;
  `REVISION_CONFLICT`;
- **NONE** — pode publicar, se os blocos existirem e o manifesto conferir;
- **INVALID** — índice ou pedido inválido; nada é gravado.

`publishVillageStorageRevision` é a transição pura: verifica índice, manifesto,
revisão esperada, `previousRoot`, correspondência com os digests pedidos e
recibo existente; devolve um índice novo com ponteiro, revisão e recibo. O
servidor só persiste o manifesto e depois o índice quando a transição devolve um
índice novo; em conflito, nenhum dos dois é alterado. A mesma chave e o mesmo
corpo reenviados depois de reiniciar o servidor encontram o recibo no índice e
devolvem a mesma resposta.

## 7. Recuperação

1. **Ler o ponteiro.** `GET /api/village/campaigns/:campaignId` devolve o
   ponteiro da última revisão completa e os resumos. Depois de responder, o
   cliente pede `GET .../revisions/:revision`; o servidor verifica todos os
   manifestos e blocos até a revisão e devolve `409 BLOCK_MISSING` ou
   `409 STORAGE_CORRUPT` se algum faltar, sem entregar manifesto incompleto.
2. **Retomar blocos.** Se um pedido de bloco falhou ou foi interrompido, reenvie
   o mesmo bloco com `PUT .../blocks/:digest`. O arquivo é content-addressed pelo
   digest; o mesmo conteúdo devolve `duplicate: true` e não duplica espaço nem
   altera a revisão.
3. **Queda entre bloco e índice.** Um bloco gravado sem confirmação não aparece
   em `GET /campaigns/:id`: o ponteiro continua na revisão anterior. Depois do
   reinício, reenvie os blocos que faltam (ou repita o upload, que é duplicado) e
   publique com a revisão esperada correta.
4. **Queda depois de trocar o índice e antes da resposta.** O índice já contém o
   recibo. Repita `POST .../revisions` com a mesma chave e o mesmo corpo; o
   servidor devolve o mesmo recibo e não publica outra vez. Não use uma chave
   nova para repetir a mesma publicação.
5. **Ponteiro para bloco ausente ou revisão nova.** O conflito é um valor:
   `BLOCK_MISSING` se o arquivo referenciado não existe, `REVISION_CONFLICT` se
   outro escritor já publicou, `IDEMPOTENCY_CONFLICT` se a chave já tem outro
   corpo. O índice anterior fica como estava; não edite `index.json` à mão.
6. **Manifesto órfão.** Se o processo caiu depois de gravar o manifesto e antes
   do `rename` do índice, o manifesto não é referenciado pelo índice e não é
   publicado. A próxima tentativa da mesma revisão o sobrescreve; uma revisão
   nunca é considerada publicada apenas porque o arquivo de manifesto existe.
7. **Corrupção.** Bloco, manifesto ou índice que não passe no esquema, na
   confirmação ou no digest devolve `STORAGE_CORRUPT`/erro tipado. Preserve os
   arquivos, compare com uma cópia de segurança e repita em cópia; não há leitura
   permissiva nem migração automática.

## 8. Medição de tamanhos

O servidor mede o corpo recebido (`requestBytes`), o documento canônico
descomprimido (`uncompressedBytes`), os bytes do payload (`payloadBytes`) e o
gzip efetivamente armazenado (`storedBytes`). O script
`scripts/eval/village-storage.ts` executa um servidor local em memória com pasta
temporária e imprime os cenários; o teste
`scripts/eval/village-storage.test.ts` usa tamanhos reduzidos. Com o limite
padrão de 32 MiB:

| Cenário | Blocos | Payload descomprimido | Pedido (gzip) | Armazenado |
| --- | ---: | ---: | ---: | ---: |
| repetido (4 × 512 KiB) | 4 | 2.097.152 | 2.800 | 2.800 |
| variável (4 × 512 KiB) | 4 | 2.097.152 | 1.580.360 | 1.580.360 |
| repetido grande (3 × 11 MiB) | 3 | 34.603.008 | 34.229 | 34.229 |

Os dados são sintéticos e determinísticos: o repetido usa o mesmo caractere e o
variável usa uma sequência LCG sobre 64 símbolos. O cenário grande tem três
blocos, cada um abaixo do limite, e total de payload acima de 32 MiB; um único
corpo de 33.554.433 bytes recebe 413 `BODY_TOO_LARGE`. Os números medem bytes e
compressão em memória, não tempo de parede, disco, recuperação de energia ou uma
campanha real de 50 anos.

## 9. Decisões locais, limites e reversão

- **Decisões locais.** O payload do bloco é texto canônico opaco; o bloco não
  conhece a semântica de fatos, páginas ou instantâneos. O servidor aceita JSON
  canônico ou gzip e recomprime sempre com gzip determinístico; o tamanho do
  bloco é escolhido pelo cliente. A chave de idempotência é guardada só como
  digest; o recibo e o ponteiro são publicados pelo mesmo `rename` do índice. O
  campo `storedBytes` mede o gzip do servidor, não o corpo comprimido do cliente.
  A revisão 1 é a primeira publicação de uma campanha; não existe revisão 0
  publicada. O índice mantém todas as revisões e recibos; não há expurgo nesta
  etapa.
- **Limites.** Não há rota de projeção privada, cache de apresentação,
  ramificação ou remoção de campanha; ARQ-04 e as tarefas de apresentação
  continuam responsáveis por esses contratos. A leitura de revisão verifica a
  cadeia inteira até ela e pode crescer com o número de blocos. A cadeia usa
  FNV-1a canônico, sem autenticação criptográfica; uma raiz confiável continua
  externa. O armazenamento local não é criptografado. Não há compromisso de
  tempo de retomada, memória ou capacidade de 50 anos; VIL-03 deve medir esses
  custos antes de congelar limites.
- **Reversão.** Retirar os módulos `storage*.ts`, as rotas, o repositório, o
  script e as exportações não altera sessões, presets, calendários ou campanhas
  de outros formatos. Se houver `data/village/campaigns/` gravado, a reversão
  mantém o leitor da versão e o último índice íntegro; não há migração destrutiva.
  Projeções e caches não fizeram parte da cadeia e podem ser descartados.

## 10. Casos de referência, testes e reprodução

`packages/engine/src/village/storage.test.ts` cobre:

- selar bloco, tamanho do payload, digest e ida e volta canônica;
- recusar payload alterado, versão desconhecida e classe de projeção ou
  apresentação;
- confirmar manifesto com `previousRoot` e `root` da cadeia;
- recusar `previous` alterado e bloco ausente;
- publicar revisão, ponteiro, resumo e recibo juntos;
- repetir a mesma chave e corpo sem publicar de novo e recusar a mesma chave com
  outro corpo;
- recusar revisão atrasada, manter o índice anterior e recusar bloco ausente no
  manifesto;
- ler a revisão antiga e a nova completas e recusar índice com versão ou
  ponteiro incoerente;
- conferir a API pública completa.

`apps/server/src/village-routes.test.ts` cobre os casos pedidos:

- queda entre bloco e índice: o bloco é gravado sem confirmação, o servidor
  reinicia, a revisão antiga permanece e o reenvio é duplicado;
- dois escritores na mesma revisão: um publica e o outro recebe
  `REVISION_CONFLICT`;
- carga que supera 32 MiB no total: três blocos de 11 MiB publicam, cada um
  abaixo do limite;
- interrupção entre o envio dos dados e a troca do manifesto: o ponteiro fica na
  revisão anterior;
- interrupção depois da troca e antes da resposta: o reenvio da mesma chave e
  corpo após reinício devolve o mesmo recibo e uma única revisão;
- tentativa de transmitir a campanha como um único corpo excessivo: 413;
- ponteiro para bloco ausente e gravação sobre revisão nova: conflitos tipados e
  índice anterior mantido;
- leitura integral da revisão antiga e da nova, inclusive depois de apagar um
  bloco da revisão nova;
- limites comprimido/descomprimido, log sem conteúdo privado e chave, e separação
  de campanhas.

`apps/server/src/village-store.test.ts` cobre o índice ocupado depois de o
manifesto ter sido escrito. Cenários extras estão na seção ARQ-03 do
[backlog de testes](<test-backlog.md#arq-03--persistir-campanhas-longas-sem-um-único-envio-gigante>).

Comandos usados:

```text
npx vitest run --project engine src/village/storage.test.ts src/index.test.ts
npx vitest run --project server src/village-routes.test.ts src/village-store.test.ts
npx vitest run --project scripts scripts/eval/village-storage.test.ts
node scripts/eval/village-storage.ts
npm run lint
npm run typecheck
npm run docs:lint
```

## 11. Referências

- [Contrato da vila](<../architecture/village.md>), §4.2, §5.5, §6.3, §7.5 e §8.
- [ADR 0045](<../architecture/adr/0045-village-chunked-storage.md>),
  [ADR 0041](<../architecture/adr/0041-village-checkpoints.md>),
  [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>) e
  [ADR 0033](<../architecture/adr/0033-village-and-world.md>).
- [Arquivo da vila](<village-archive.md>), [checkpoints da vila](<village-checkpoints.md>),
  [protocolo de medição](<village-performance.md>), R05 e R16 da
  [pesquisa](<../studies/AI-Fantasy-Pesquisa.md>) e a
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Verificação do armazenamento](<../evaluation/2026-12-19-arq-03-village-storage.md>),
  [testes e cenários](<test-backlog.md>) e [R05/R16](<../studies/AI-Fantasy-Pesquisa.md>).
