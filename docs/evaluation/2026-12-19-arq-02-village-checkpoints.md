# Verificação dos pontos de restauração e do replay incremental

**2026-12-19 · ARQ-02.** Relatório do codec de instantâneos, do log por
páginas, do manifesto confirmado, da política de compatibilidade e da
retomada que reaplica só o sufixo. A especificação é
[checkpoints da vila](<../engineering/village-checkpoints.md>); o ADR,
[0041](<../architecture/adr/0041-village-checkpoints.md>). Nenhum caso depende
de rede, chave, relógio real ou modelo.

## Resultado

O [PR #106](<https://github.com/frederico-kluser/ai-fantasy/pull/106>) entrega
`captureVillageCheckpoint`, `checkVillageCheckpoint`, `sealVillageLogSegment`,
`checkVillageLogSegment`, `confirmVillageManifest`,
`checkVillageManifest`, `recordVillageAdvance`, `recordVillagePause`,
`inspectVillageLog`, `restoreVillageCheckpoint` e `replayVillageHistory`,
além de `parse*`, `encode*` e `decode*` para instantâneo, página e manifesto,
`currentVillageFormatVersions` e as assinaturas canônicas
`villageCheckpointSignature`, `villageSegmentDigest` e
`villageManifestSignature`, com os tipos, constantes e códigos de erro
exportados por `@ai-fantasy/engine`. O teste do ponto de entrada confere a
lista completa da API pública.

Os testes de `packages/engine/src/village/checkpoint.test.ts` passam (10
testes), assim como os 3 testes de
`scripts/eval/village-checkpoints.test.ts`. O `npm run coverage` passou com
4.058 testes em 229 arquivos, 90,31% de linhas e 78,47% de ramos no
repositório, com os limiares do motor aprovados; o `npm run coverage:diff`
mediu 84,38% das linhas novas (600 de 711; mínimo 60%). `npm run lint`,
`npm run typecheck`, `npm run docs:lint` passaram, e a branch foi sincronizada
com a `main` por merge, preservando as mudanças de LAR-01.

## Casos pedidos

| Caso pedido | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Reabrir no aniversário | Campanha salva no dia 15, aniversário no instante civil 1.641.600 e leitura até o dia 25 | A retomada e a leitura integral fecham o aniversário no mesmo instante, com o mesmo estado, hash, livro de sorteios e `nextWake`; continuar até o dia 30 gera o mesmo próximo recibo. |
| Corromper um segmento | Segundo registro do segmento 1 alterado (`stateHash` diferente), sem refazer o digest | `inspectVillageLog` devolve `SEGMENT_MISMATCH` no segmento 1 e `lastIntact` com 1 registro e a raiz do segmento 0; o manifesto confirmado continua válido e legível; a retomada recusa com o mesmo prefixo íntegro. |
| Abrir com versão desconhecida | `formatVersion` 99 em instantâneo, página e manifesto | `parseVillageCheckpoint`, `parseVillageLogSegment` e `parseVillageManifest` devolvem `UNSUPPORTED_CHECKPOINT_VERSION`, `UNSUPPORTED_LOG_VERSION` e `UNSUPPORTED_MANIFEST_VERSION` antes de qualquer uso. |
| Salvar no dia 15, truncar o último bloco e alterar a versão | Último registro do segmento 2 removido numa cópia; `formatVersion` 2 no instantâneo de outra | A cópia truncada devolve `SEGMENT_TRUNCATED` no segmento 2 com a raiz íntegra do segmento 1 (posição 3); a cópia versionada é recusada com `UNSUPPORTED_CHECKPOINT_VERSION`; a retomada da cópia truncada também falha sem publicar estado. |

## Critérios de aceite

- **Reprodução integral e retomada convergem ao mesmo hash e próximo
  sorteio.** `restoreVillageCheckpoint` e `replayVillageHistory` comparam
  estado, `position`, hash e `nextWake` no teste de aniversário; os estados
  retomados do dia 15 e do instantâneo pausado continuam até o dia 30 e
  produzem o mesmo hash e o mesmo próximo recibo de sorteio
  (`TIE_BREAK:1:8:2591999:0`). O exemplo publicado mostra as três leituras
  com o hash `ecb2a3008b050805`.
- **Corrupção identifica o primeiro segmento inválido e preserva o último
  íntegro.** A inspeção para no primeiro segmento inválido e devolve
  `intact`/`lastIntact` com o prefixo verificado; o manifesto confirmado
  continua legível pelo parser. O truncamento nomeia o segmento 2 e preserva
  a raiz do segmento 1.
- **A última raiz íntegra permanece legível. A restauração válida preserva a
  próxima escolha e aponta a primeira divergência em caso de corrupção.** O
  instantâneo do dia 15 e o pausado restauram agenda, cancelamento, contadores
  com `remainder`, reserva, sorteios e pausa sem consumir sorteio; continuar
  preserva o próximo recibo. Um log selado de novo com `stateHash` errado
  passa pela inspeção de páginas e falha na retomada com
  `REPLAY_DIVERGENCE`, `position: 2`, `field: "stateHash"`, segmento 1 e
  prefixo íntegro do segmento 0.
- **Instantâneo sem agenda ou sem versão é bloqueado.** O parser devolve
  `INCOMPLETE_CHECKPOINT` com campo `agenda` ou `versions`; a checagem
  semântica recusa documento externo incoerente antes de qualquer efeito.

## Invariantes verificadas

- **Captura completa.** O instantâneo do dia 15 contém relógio, agenda lógica
  com eventos pendentes, marcador de cancelamento do evento 4, contadores com
  `level` e `remainder`, reserva ativa, livro de sorteios, fronteira do
  arquivo, posição no log e versões do motor e dos formatos.
- **Assinatura canônica e página.** As assinaturas usam o hash canônico com
  etiqueta de domínio; o digest da página cobre versão, sequência, intervalo,
  página anterior e registros; a confirmação cobre o corpo do manifesto.
- **Manifesto confirmado e sufixo.** Só um manifesto confirmado libera a
  retomada; a posição precisa ser fim de página e constar das referências de
  instantâneo; a retomada não lê nem depende das páginas anteriores.
- **Comparação de causas, efeitos e hash.** A reaplicação compara uso das
  decisões, resultado, histórico causal (entradas processadas, recibos,
  efeitos, sorteios e cruzamentos), próximo despertar e hash do estado
  fechado; a primeira diferença é devolvida com o prefixo íntegro.
- **Política de compatibilidade.** Versão desconhecida de instantâneo, página,
  manifesto ou componente é recusada; não há leitura permissiva nem migração
  automática. A ida e volta do texto canônico preserva a assinatura.
- **Validação externa e pureza.** Todo documento externo passa por esquema Zod
  estrito antes da checagem semântica; o motor continua sem I/O, relógio,
  aleatoriedade fora do livro endereçado ou modelo.

## Limites

O instantâneo guarda a fronteira do arquivo ARQ-01, não os fatos e as notícias;
a gravação durável, a compressão, as rotas, o limite de bytes e a idempotência
de publicação pertencem a ARQ-03. O log não grava comandos externos de agenda
nem contatos entre cidades, que ainda não têm estado no contrato. A assinatura
FNV-1a de 64 bits detecta corrupção e divergência, mas não autentica autoria;
a raiz confiável precisa de uma cópia protegida. O exemplo é sintético e não
mede tempo de parede, memória ou campanhas reais; o hash é o de replay, não
criptográfico.

## Reprodução

```bash
npx vitest run --project engine src/village/checkpoint.test.ts src/index.test.ts
npx vitest run --project scripts scripts/eval/village-checkpoints.test.ts
node scripts/eval/village-checkpoints.ts
node scripts/eval/village-checkpoints.ts --write
npm run coverage
npm run coverage:diff
npm run lint
npm run typecheck
npm run docs:lint
```
