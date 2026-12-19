# Pontos de restauração e replay incremental da vila

> **ARQ-02 · 2026-12-19.** Fixa o instantâneo versionado, o log por páginas
> com assinatura canônica, o manifesto confirmado e a retomada que reaplica só
> o trecho posterior. O contrato observável está em
> [contrato da vila](<../architecture/village.md>) §3.1, §3.4, §4 e §8; a
> decisão estrutural está no
> [ADR 0041](<../architecture/adr/0041-village-checkpoints.md>). O módulo fica
> em `packages/engine/src/village/checkpoint*.ts` e é exportado por
> `@ai-fantasy/engine`; o arquivo de exemplo está em
> [eval/village/checkpoints](<../../eval/village/checkpoints/README.md>) e a
> evidência em
> [verificação dos checkpoints](<../evaluation/2026-12-19-arq-02-village-checkpoints.md>).

## 1. Escopo e autoridade

Um ponto de restauração captura um estado fechado da vila no fim de uma
página do log. O log guarda comandos reaplicáveis e a evidência causal que
eles produziram; o manifesto confirma as páginas e os instantâneos de uma
campanha; a retomada verifica o manifesto e o instantâneo, lê somente as
páginas posteriores e compara decisões, resultado, causas, efeitos, próximo
despertar e hash canônico. A leitura integral, do estado inicial até o alvo,
serve de referência para essa comparação.

O núcleo só calcula com inteiros, nomes fechados e valores validados; não lê
arquivo, relógio, rede ou modelo. O servidor, as rotas, a gravação durável em
blocos e a compressão pertencem a ARQ-03. A apresentação do navegador e as
mecânicas econômicas que consomem os contratos ficam fora desta etapa.

**Sinal de bloqueio.** Um instantâneo omite a agenda ou a versão. **Retomada.**
Desabilitar a publicação do instantâneo incompleto, reconstruir pela trilha
verificada e repetir o caso afetado com a evidência anexada.

## 2. Instantâneo

`VillageCheckpoint` é o documento capturado por `captureVillageCheckpoint` a
partir de um `VillageAdvanceState` fechado:

| Campo | Conteúdo |
| --- | --- |
| `formatVersion` | `CHECKPOINT_FORMAT_VERSION` (1). |
| `campaign` | Identidade estável da campanha, inteiro seguro ≥ 0. |
| `clock` | Instante fechado do relógio, igual a `transaction.instant`. |
| `transaction` | Saldos, recursos, reservas, próximo id de reserva, livro de sorteios, recibos, efeitos causais e próximo id de efeito. |
| `agenda` | Entradas lógicas pendentes e marcadores de cancelamento, em ordem canônica. |
| `counters` | Contadores passivos com `level` e `remainder`, taxa, escala, limites e limiares, ordenados por id. |
| `paused` | Pausa do operador entre instantes fechados. |
| `position` | Posição no log (`records`) e raiz da cadeia naquele ponto (`root`). |
| `archive` | Fronteira densa do arquivo ARQ-01 (`nextFact`, `nextNews`, `diagnostics`). |
| `versions` | Versões exatas do motor (`engine`) e dos formatos `archive`, `draws` e `log`. |
| `signature` | Assinatura canônica do corpo sem este campo. |

`position.records` é o número de registros do log aplicados antes do
instantâneo; `position.root` é o digest da última página que termina nessa
posição, ou a raiz de origem `VILLAGE_LOG_ORIGIN` quando `records` é zero. Um
instantâneo só é aceito no fim de uma página. `archive` registra apenas a
fronteira do arquivo ARQ-01: o conteúdo dos fatos e das notícias continua no
documento de ARQ-01 e sua gravação pertence a ARQ-03. O estado fechado ainda
não tem contatos entre cidades; quando uma tarefa definir esse estado, ele
entra com campo e versão novos, e um leitor antigo o recusa pela versão.

`checkVillageCheckpoint` confere a versão, a campanha, as versões dos
componentes, a posição, a fronteira do arquivo, a ordem canônica da agenda,
dos contadores e das coleções da transação, a coerência do estado fechado e a
assinatura. A captura normaliza o estado antes de assinar; um documento
externo passa antes pelo esquema estrito `parseVillageCheckpoint`.

`villageCheckpointSignature` calcula o hash FNV-1a de 64 bits do texto
canônico do corpo com a etiqueta de domínio
`village-checkpoint`. A assinatura detecta alteração acidental ou não
autorizada do documento; ela não é autenticação criptográfica e não substitui
uma raiz confiável guardada à parte.

## 3. Registro, páginas e manifesto

Cada `VillageLogRecord` guarda um comando `ADVANCE` (alvo) ou `PAUSE` (booleano),
as decisões que a regra deu para cada entrada consumida, o resultado fechado,
o histórico causal produzido, o próximo despertar e o hash canônico do estado
fechado. As decisões são as entradas fixadas pela regra — ações de agenda,
choques, contratos, intenções e substituições de contador — e incluem as
decisões vazias de uma regra que não alterou nada. O registro de uma pausa tem
histórico e decisões vazios e `outcome: null`.

`recordVillageAdvance` executa a regra pelo contrato de TEM-05, retoma cada
despertar de limiar e captura todas as decisões e o histórico concatenado. O
registro guarda o hash do estado final; uma falha da regra ou da transação
devolve `RECORDING_FAILED` e nenhum registro.

Uma página (`VillageLogSegment`) tem `formatVersion`, `sequence` a partir de
zero, `first` e `last` (posições densas a partir de um), `previous` (digest da
página anterior ou `VILLAGE_LOG_ORIGIN`), de 1 a
`VILLAGE_SEGMENT_MAX_RECORDS` (64) registros e `digest`. O digest é o hash
canônico do corpo com etiqueta de domínio `village-log-segment`.

O `VillageManifest` confirmado por `confirmVillageManifest` guarda campanha,
versões, uma referência por instantâneo (`position` e `signature`), uma
referência por página (`sequence`, `first`, `last`, `previous`, `digest`),
`root` (a ponta da cadeia) e `confirmation`, a assinatura canônica do corpo
com etiqueta `village-manifest`. A confirmação exige páginas seladas em ordem
densa e contínua, referências de instantâneo em fronteiras de página e raiz
igual à última página. `parseVillageManifest` recusa versão desconhecida com
`UNSUPPORTED_MANIFEST_VERSION`, manifesto sem confirmação com
`MANIFEST_UNCONFIRMED` e cadeia ou assinatura incoerente com
`INVALID_MANIFEST`.

`inspectVillageLog` percorre as páginas na ordem do manifesto confirmado.
Qualquer página fora do manifesto é ignorada. A primeira página inválida é
nomeada em `failure`, com o menor diagnóstico de versão, cabeçalho, tamanho
ou digest; `intact` preserva a última raiz íntegra antes dela. O manifesto
confirmado continua legível.

## 4. Retomada, leitura integral e divergência

`restoreVillageCheckpoint` exige um manifesto confirmado e um instantâneo
assinado que conste das referências do manifesto, com a mesma campanha, as
mesmas versões e uma posição de fronteira. A partir daí lê somente as páginas
com `last` posterior à posição do instantâneo até o alvo (o fim do manifesto
por omissão), em ordem de página. Para cada registro, o `PAUSE` reaplica a
pausa e o `ADVANCE` reexecuta o motor com uma regra que consome as decisões
gravadas na ordem salva. São comparados, na ordem:

1. o uso das decisões gravadas — uma entrada não prevista ou uma decisão não
   consumida é divergência;
2. o resultado fechado;
3. o histórico causal, campo a campo (instante, entradas consumidas, recibos
   emitidos e reapresentados, efeitos, sorteios e cruzamentos);
4. o próximo despertar;
5. o hash canônico do estado fechado.

Na primeira diferença, a retomada para naquele registro e devolve
`REPLAY_DIVERGENCE` com a posição, o campo, o segmento e o prefixo íntegro
anterior; nenhum estado parcial é publicado. Uma falha do motor durante a
reaplicação é a divergência daquele registro, com o diagnóstico do avanço
anexado. A restauração nunca lê nem verifica as páginas anteriores ao
instantâneo: o prefixo é confiado ao instantâneo assinado, e a auditoria
integral posterior é `replayVillageHistory`.

`replayVillageHistory` parte do estado fechado inicial até o alvo e verifica
todas as páginas; é a leitura integral. A retomada de um instantâneo e a
leitura integral até o mesmo alvo convergem para o mesmo estado, hash,
agenda, restos de contador, reservas, livro de sorteios e próximo despertar.
Como o livro de sorteios e a chave da campanha fazem parte do estado, a
próxima escolha endereçada também é preservada: continuar depois do alvo
produz o mesmo próximo recibo de sorteio.

## 5. Compatibilidade e codec

A política é exata: o motor e cada formato precisam ser os suportados por este
leitor. `versions.engine` deve ser o `ENGINE_VERSION` corrente;
`versions.archive`, `versions.draws` e `versions.log` devem ser as versões
correntes de ARQ-01, TEM-02 e do log. Divergência devolve `VERSION_MISMATCH`
com o campo, o esperado e o observado. `formatVersion` de instantâneo, página
ou manifesto desconhecido devolve `UNSUPPORTED_CHECKPOINT_VERSION`,
`UNSUPPORTED_LOG_VERSION` ou `UNSUPPORTED_MANIFEST_VERSION`. Não há leitura
permissiva, migração automática nem reinterpretação de versão antiga: quem
precisar de uma versão antiga mantém o leitor daquela versão.

O codec de texto é `encodeVillageCheckpoint`/`decodeVillageCheckpoint`, com
as mesmas funções para página e manifesto. O texto canônico é a serialização
canônica do motor: chaves em ordem de código, inteiros em decimal, sem
espaços; a formatação do arquivo não altera a assinatura. `parse*` valida a
forma com esquemas Zod estritos antes da checagem semântica. Um instantâneo
sem `formatVersion`, `agenda` ou `versions` é `INCOMPLETE_CHECKPOINT` com o
campo ausente; a versão é recusada antes de qualquer uso.

## 6. Decisões locais, limites e reversão

- **Decisões locais.** O instantâneo achata os campos do estado fechado para
  que a presença da agenda, do relógio e das versões seja visível no
  documento. O log tem dois comandos, `ADVANCE` e `PAUSE`; alterações diretas
  de agenda produzidas por regra já entram nas decisões, e um comando externo
  de agenda pode ser acrescentado numa versão seguinte. As páginas têm até 64
  registros; o tamanho da página é do gravador. A assinatura usa FNV-1a de 64
  bits, o mesmo hash canônico de replay, e não é criptográfica. O manifesto
  confirma páginas e instantâneos, mas a origem confiável da raiz continua
  sendo uma cópia protegida fora do documento, como R05 registra.
- **Limites.** O instantâneo guarda a fronteira do arquivo ARQ-01, não os fatos
  e as notícias; a restauração do arquivo é da persistência de ARQ-03. O log
  não grava comandos externos de agenda, projeções de leitura, apresentação,
  mecânicas econômicas ou contatos entre cidades. Não há gravação, rota,
  compressão, limite de bytes de transporte nem orçamento de operações; isso
  pertence a ARQ-03 e a VIL-03. O exemplo é sintético e não mede tempo de
  parede, memória ou campanhas reais.
- **Reversão.** Retirar os módulos `checkpoint*.ts`, suas exportações e os
  testes não altera sessões, presets, calendários, arquivos ARQ-01 ou
  campanhas existentes, porque nenhuma gravação nova foi ativada nesta etapa.
  Se uma versão futura já tiver arquivos gravados, a reversão mantém o leitor
  da versão e o último instantâneo íntegro; não há migração destrutiva.

## 7. Casos de referência, testes e reprodução

`packages/engine/src/village/checkpoint.test.ts` cobre:

- retomar antes de um aniversário e reaplicar o sufixo até o mesmo estado da
  leitura integral, com o evento do aniversário fechado no instante civil;
- abrir um instantâneo do dia 15 com relógio, agenda, cancelamento, contadores
  com `remainder`, reserva, sorteio, posição, arquivo e versões;
- continuar depois da retomada até a próxima escolha e obter o mesmo hash e o
  mesmo próximo recibo de sorteio;
- retomar de um instantâneo pausado e reaplicar pausa e retomada;
- corromper uma página: a inspeção nomeia a primeira página inválida e
  preserva a última raiz íntegra; o manifesto confirmado segue legível;
- salvar no dia 15, truncar o último bloco numa cópia e alterar a versão em
  outra: a cópia truncada identifica a página e preserva a raiz íntegra; a
  versão desconhecida é recusada;
- abrir instantâneo, página e manifesto com versão desconhecida;
- recusar instantâneo sem agenda ou sem versões como `INCOMPLETE_CHECKPOINT`;
- reabrir um log selado de novo com hash de estado errado e apontar o primeiro
  registro divergente com o prefixo íntegro;
- fazer ida e volta do texto canônico e conferir a assinatura.

Cenários extras estão na seção ARQ-02 do
[backlog de testes](<test-backlog.md#arq-02--criar-pontos-de-restauração-e-replay-incremental>).
Comandos usados:

```text
npx vitest run --project engine src/village/checkpoint.test.ts
npx vitest run --project engine src/village src/index.test.ts
npx vitest run --project scripts scripts/eval/village-checkpoints.test.ts
node scripts/eval/village-checkpoints.ts
npm run coverage
npm run lint
npm run typecheck
npm run docs:lint
```

## 8. Referências

- [Contrato da vila](<../architecture/village.md>), §3.1, §3.4, §4.2, §8.2 e §12.
- [ADR 0041](<../architecture/adr/0041-village-checkpoints.md>),
  [ADR 0039](<../architecture/adr/0039-village-archive-and-projections.md>),
  [ADR 0038](<../architecture/adr/0038-village-advance.md>) e
  [ADR 0033](<../architecture/adr/0033-village-and-world.md>).
- [Avanço da vila](<village-advance.md>), [arquivo da vila](<village-archive.md>),
  [sorteios endereçados](<village-draws.md>) e
  [agenda lógica](<village-schedule.md>).
- [Pesquisa, R04 e R05](<../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../planning/research-findings.md>).
- [Arquivo de exemplo](<../../eval/village/checkpoints/README.md>),
  [testes e cenários](<test-backlog.md>) e
  [verificação dos checkpoints](<../evaluation/2026-12-19-arq-02-village-checkpoints.md>).
