# ADR 0045 — Gravar histórias da vila em blocos canônicos recuperáveis

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>),
  [ADR 0041](<0041-village-checkpoints.md>), R05, R16,
  [contrato da vila](<../village.md>) §4.2, §5.5, §6.3, §7.5 e §8,
  [armazenamento da vila](<../../engineering/village-storage.md>)

## Contexto

Uma sessão de conversa já produziu um log integrado de 49,25 MB decimais em 600
passos, acima do limite padrão de 32 MiB por pedido do servidor local. Uma
campanha da vila de 50 anos é maior e não pode ser transmitida nem gravada como
um único corpo. ARQ-01 e ARQ-02 fixaram os documentos canônicos de fatos,
cópias, projeções, instantâneos, páginas e manifesto, mas não gravaram arquivo,
não escolheram blocos, não limitaram o transporte e não definiram o que fazer
quando a resposta de uma publicação se perde.

A publicação precisa continuar atômica: uma queda entre gravar um bloco e
trocar o índice não pode deixar uma revisão parcial visível; dois escritores
sobre a mesma revisão não podem publicar os dois; um ponteiro para bloco ausente
é conflito, não leitura parcial; reenviar a mesma publicação depois de uma
resposta perdida deve devolver o mesmo recibo. Também é preciso separar o
arquivo histórico autoritativo da projeção privada e do cache de apresentação,
que são derivados e podem ser refeitos.

## Decisão

1. **Bloco canônico encadeado.** Um `VillageStorageBlock` guarda versão,
   classe `HISTORY`, campanha, revisão, sequência, digest anterior, payload
   textual canônico opaco e `payloadBytes` verificado. O digest é o hash
   canônico FNV-1a 64 com etiqueta de domínio, cobrindo o corpo sem o próprio
   digest; a origem da cadeia é `VILLAGE_STORAGE_ORIGIN`. `parse*` valida a
   forma estrita e recusa versão, classe, tamanho ou digest incoerentes.
2. **Manifesto imutável por revisão.** `confirmVillageStorageManifest` recebe
   os blocos selados de uma revisão, confere campanha, revisão, sequência,
   `previousRoot` e encadeamento, e produz um manifesto com referências,
   `root` no último bloco e `confirmation` canônica. Cada revisão lista apenas
   os blocos que acrescenta, não recodifica o passado.
3. **Índice atômico.** O índice guarda o ponteiro da última revisão completa,
   os resumos densos das revisões e os recibos. O servidor grava o manifesto
   com escrita atômica e só depois substitui o índice com um `rename` atômico;
   esse rename é o único ponto de publicação. Um leitor vê a revisão anterior
   ou a nova, nunca uma mistura. `checkVillageStorageIndex` confere a cadeia, o
   ponteiro, os resumos e os recibos antes do uso.
4. **Revisão esperada e recibo idempotente.** Publicar exige
   `expectedRevision`. A chave de idempotência é guardada só como digest; o
   corpo é identificado por uma impressão canônica de `expectedRevision` e dos
   digests dos blocos. A mesma chave com o mesmo corpo devolve o recibo já
   autorizado; a mesma chave com outro corpo é `IDEMPOTENCY_CONFLICT`; uma
   revisão atrasada é `REVISION_CONFLICT`; um bloco que falta é
   `BLOCK_MISSING`. Em todos os conflitos o índice anterior permanece.
5. **Compressão e limites no servidor.** O transporte aceita bloco JSON
   canônico ou gzip; o servidor recomprime com gzip determinístico para guardar
   e mede separadamente bytes do pedido, bytes descomprimidos, bytes do payload
   e bytes armazenados. `SESSION_BODY_LIMIT_BYTES` limita o corpo comprimido e o
   bloco descomprimido, e um único envio excessivo recebe 413. Rotas e parser
   ficam no servidor; o motor continua sem I/O, relógio, aleatoriedade ou
   compressão.
6. **Três camadas separadas.** `HISTORY` é autoritativa, durável e a única que
   entra na cadeia de revisões e no ponteiro. `PROJECTION` é derivada e privada
   por observador, corte e permissão; não entra no histórico e não ganha rota
   nesta etapa. `PRESENTATION` é cache descartável, também fora do histórico.
   A tabela `VILLAGE_STORAGE_CLASS_RULES` fixa a diferença e o parser recusa
   qualquer outra classe na cadeia.
7. **Protocolo local pequeno.** As rotas ficam sob `/api/village`, escutam só
   em `127.0.0.1`, usam as filas por arquivo e por campanha e nunca registram
   payload ou chave de idempotência no log. A leitura de uma revisão verifica a
   cadeia de manifestos e todos os blocos até ela; não há leitura permissiva de
   versão desconhecida nem índice parcial.
8. **Recuperação documentada.** O guia em
   [armazenamento da vila](<../../engineering/village-storage.md>) descreve como
   ler o ponteiro, retomar blocos, reenviar a publicação e distinguir os
   conflitos. Manifestos órfãos de uma queda antes do rename do índice não são
   publicados e podem ser refeitos; o índice nunca é editado à mão.

## Consequências

### Positivas

- Uma campanha maior que o limite de um pedido é enviada em blocos, cada um
  dentro da configuração, sem duplicar o que já foi recebido.
- A publicação é uma troca atômica de índice; uma queda antes ou depois deixa a
  revisão anterior legível e o reenvio não publica duas vezes.
- O recibo é recuperável pela mesma chave e corpo; o conflito de chave, de
  revisão e de bloco é um valor estável, não um 500 nem uma leitura parcial.
- A separação entre histórico, projeção privada e apresentação impede que um
  cache ou uma leitura privada alterem a revisão publicada.
- O motor continua puro e testável sem disco; o servidor usa apenas built-ins do
  Node e os padrões existentes de escrita atômica e fila.

### Negativas / custos

- A leitura de uma revisão percorre e verifica todos os manifestos e blocos até
  ela; um índice incremental de leitura ainda não existe.
- Cada bloco é reenviado pelo cliente; o servidor não fatia um documento
  automaticamente nem escolhe o tamanho do bloco.
- A cadeia usa FNV-1a canônico, não assinatura criptográfica; a origem confiável
  da raiz continua sendo uma cópia protegida à parte.
- Gzip é determinístico para os dados sintéticos medidos, mas o tamanho
  comprimido depende do conteúdo e do codec; os números não prometem capacidade
  de uma campanha real.
- Um manifesto órfão pode ficar no disco após uma queda antes do índice; ele é
  ignorado e sobrescrito pela próxima tentativa da mesma revisão.

### Riscos

- Um chamador que grave diretamente o arquivo do índice fora do servidor pode
  publicar uma revisão incompleta; o leitor detecta bloco ausente e corrupção,
  mas não autentica quem escreveu.
- Sem orçamento de tempo e memória por leitura, uma revisão muito grande pode
  custar caro para verificar; VIL-03 deve medir o custo antes de congelar
  limites.
- A chave de idempotência é reduzida a um digest FNV-1a para lookup; colisões
  acidentais são improváveis no uso local, mas não há proteção criptográfica
  contra um adversário que consiga escolher a chave.

## Alternativas consideradas

- **SQLite por campanha.** Traz transação e WAL prontos, mas exige dependência
  estrutural e um adaptador novo; R05 o deixa como opção a comparar, não como
  decisão desta etapa. O índice JSON atômico e os blocos content-addressed
  cobrem o protocolo local sem nova dependência.
- **Um arquivo único por campanha.** Simples, mas não permite enviar ou
  verificar em partes e mantém o problema do corpo acima do limite.
- **Atualizar o índice a cada bloco.** Cada upload moveria o índice; uma queda
  ou um escritor concorrente poderia expor um bloco ainda não publicado. O
  bloco content-addressed fica invisível até a confirmação.
- **Guardar projeção privada e cache no mesmo manifesto.** Misturaria dados
  derivados e descartáveis ao histórico, permitiria que um cache movesse a
  revisão e ampliaria o que precisa ser preservado.
- **Aceitar o gzip do cliente sem recomprimir.** O tamanho armazenado e a
  verificação dependeriam do codec e do cabeçalho do cliente; recomprimir no
  servidor fixa o formato local e permite medir as duas pontas.

## Critérios de verificação

- `packages/engine/src/village/storage.test.ts` cobre bloco, tamanho, versão,
  classe recusada, manifesto encadeado, revisão, recibo, conflito de chave,
  conflito de revisão, bloco ausente e leitura da revisão antiga e da nova.
- `apps/server/src/village-routes.test.ts` cobre upload gzip/JSON, medição,
  duplicata, projeção recusada, limites, corpo único de 32 MiB + 1, publicação,
  recuperação de recibo, dois escritores, bloco ausente, total acima de 32 MiB,
  queda entre bloco e índice, resposta perdida após reinício, leitura antiga e
  nova, bloco apagado, 404, log sem conteúdo privado e separação de campanhas.
- `apps/server/src/village-store.test.ts` cobre o índice ocupado depois de
  escrever o manifesto.
- `scripts/eval/village-storage.test.ts` confere a medição repetida/variável e
  o total acima do limite configurado; `node scripts/eval/village-storage.ts`
  imprime a medição reproduzível.
- O teste do ponto de entrada inclui todos os nomes públicos novos; `npm run
  lint`, `npm run typecheck`, os testes do motor e do servidor, `npm run
  coverage`, `npm run docs:lint` e `npm run governance` passam sem rede, chave,
  relógio real ou modelo.
- A especificação em [armazenamento da vila](<../../engineering/village-storage.md>)
  registra decisões locais, limites e a
  [evidência](<../../evaluation/2026-12-19-arq-03-village-storage.md>).

## Referências

- [Contrato da vila](<../village.md>), §4.2, §5.5, §6.3, §7.5 e §8.
- [Pesquisa, R05 e R16](<../../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese da pesquisa](<../../planning/research-findings.md>).
- [Arquivo da vila](<../../engineering/village-archive.md>),
  [checkpoints da vila](<../../engineering/village-checkpoints.md>) e
  [protocolo de medição](<../../engineering/village-performance.md>).

## Reversão

Retirar os módulos `storage*.ts`, as rotas, o repositório de blocos, o
script de evidência e as exportações de `@ai-fantasy/engine` não altera
sessões, presets, calendários ou campanhas já gravadas em outros formatos. Se
houver arquivos `data/village/campaigns/` gravados por esta versão, a reversão
mantém o leitor da versão e o índice anterior; não há migração destrutiva nem
sobrescrita do histórico. Os arquivos de projeção e apresentação nunca fizeram
parte da cadeia e podem ser descartados.
