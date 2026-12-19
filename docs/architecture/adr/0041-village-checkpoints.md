# ADR 0041 — Versionar instantâneos e reaplicar o log por páginas

- **Status:** Proposto
- **Data:** 2026-12-19
- **Decisores:** @frederico-kluser
- **Relacionado:** [ADR 0033](<0033-village-and-world.md>),
  [ADR 0034](<0034-village-civil-time-and-identities.md>),
  [ADR 0035](<0035-village-addressed-draws.md>),
  [ADR 0036](<0036-village-schedule.md>),
  [ADR 0037](<0037-village-transactions.md>),
  [ADR 0038](<0038-village-advance.md>),
  [ADR 0039](<0039-village-archive-and-projections.md>), R04, R05,
  [contrato da vila](<../village.md>) §3.1, §3.4, §4, §8 e §11,
  [checkpoints da vila](<../../engineering/village-checkpoints.md>)

## Contexto

TEM-05 fecha um estado completo da vila até um instante: transação com
saldos, reservas, recibos, efeitos e sorteios, agenda lógica com
cancelamentos, contadores com restos e pausa. ARQ-01 fixa fatos, cópias
privadas e projeções versionadas. Nenhum dos dois fornece um ponto de
restauração durável nem um caminho para reaplicar apenas o trecho posterior
de uma campanha longa. R05 observa que salvar só o estado das pessoas perde
agenda, frações de relógio e o próximo sorteio; a retomada precisa de um
manifesto confirmado, de blocos verificáveis e de comparação com a leitura
integral.

A campanha publicada precisa continuar exatamente reproduzível depois de
interrupções, pausas e retomadas. Uma cópia truncada ou uma versão
desconhecida não pode produzir leitura parcial nem consumir o próximo
sorteio. O motor calcula com inteiros, não lê arquivos e não pode depender
do servidor para decidir o que é válido.

## Decisão

1. **Instantâneo versionado e assinado.** `VillageCheckpoint` captura o
   estado fechado achatado em campos explícitos: versão, campanha, relógio,
   transação completa (com reservas, livro de sorteios, recibos e efeitos),
   agenda lógica com cancelamentos, contadores com `level` e `remainder`,
   pausa, posição no log, fronteira do arquivo ARQ-01 e versões do motor e
   dos formatos. `signature` cobre o corpo canônico com etiqueta de domínio.
   `captureVillageCheckpoint` normaliza o estado antes de assinar;
   `checkVillageCheckpoint` valida versões, posição, ordem canônica e
   assinatura. Instantâneo sem agenda, versão ou versões é recusado.
2. **Registro reaplicável.** Cada página (`VillageLogSegment`) contém de 1 a
   64 `VillageLogRecord`: comando `ADVANCE` ou `PAUSE`, decisões da regra por
   entrada consumida, resultado, histórico causal, próximo despertar e hash
   do estado fechado. O registro guarda as entradas que a regra fixou, não a
   prosa nem o objeto da regra. A reprodução reexecuta o mesmo contrato
   público de avanço e consome as decisões na ordem salva.
3. **Página encadeada por digest.** Cada página tem `formatVersion`,
   `sequence`, `first`, `last`, `previous` e `digest`; o primeiro `previous` é
   a raiz de origem `VILLAGE_LOG_ORIGIN`. O digest é o hash canônico do corpo
   com etiqueta de domínio. A inspeção verifica as páginas na ordem do
   manifesto e para na primeira inválida, preservando a última raiz íntegra.
4. **Manifesto confirmado.** `VillageManifest` lista as páginas seladas e as
   referências dos instantâneos de uma campanha, com `root` igual à ponta da
   cadeia e `confirmation` igual à assinatura canônica do corpo. Só um
   manifesto confirmado libera a retomada; `inspectVillageLog` ignora páginas
   fora dele. O manifesto não é reescrito por leitura, inspeção ou retomada.
5. **Retomada só do sufixo.** `restoreVillageCheckpoint` confia no instantâneo
   assinado e nas referências do manifesto, lê apenas as páginas posteriores
   à posição do instantâneo e reexecuta cada registro. Ela compara uso das
   decisões, resultado, histórico causal (causas, efeitos, recibos, sorteios
   e cruzamentos), próximo despertar e hash do estado fechado. A primeira
   divergência devolve `REPLAY_DIVERGENCE` com posição, campo, segmento e
   prefixo íntegro, sem publicar estado parcial. `replayVillageHistory` faz a
   leitura integral de referência a partir do estado inicial.
6. **Próxima escolha preservada.** Como o estado restaurado contém a chave da
   campanha, o livro de sorteios endereçados, a agenda, os contadores com
   restos e a pausa, continuar a campanha depois do alvo produz o mesmo hash e
   o mesmo próximo recibo de sorteio que a leitura integral. A restauração
   não consome sorteio nem altera a agenda.
7. **Política de compatibilidade exata.** O leitor aceita somente o
   `ENGINE_VERSION` corrente e as versões correntes de arquivo, sorteios e
   log; versão desconhecida de instantâneo, página ou manifesto é recusada
   antes do uso, sem leitura permissiva nem migração automática. O codec de
   texto é a serialização canônica do motor e a forma externa é validada por
   esquemas Zod estritos.

## Consequências

### Positivas

- Uma campanha longa tem um ponto de restauração completo, com relógio,
  agenda, cancelamentos, contadores com restos, reservas, sorteios e pausa;
  nenhum desses dados depende de reconstrução por prosa ou apresentação.
- A retomada não relê o prefixo inteiro e a leitura integral continua
  disponível como auditoria; as duas convergem para o mesmo hash e próximo
  sorteio.
- Corrupção, truncamento e versão desconhecida são diagnósticos em valor: a
  primeira página inválida é nomeada, a última raiz íntegra e o manifesto
  confirmado permanecem legíveis, e nenhum estado parcial é promovido.
- O registro por decisões mantém o motor puro e determinístico: não há
  chamada de regra externa, relógio ou modelo na retomada.

### Negativas / custos

- O instantâneo repete o estado fechado e pode ser grande; a frequência das
  fotos, a compressão e os índices ficam para ARQ-03 e VIL-03.
- O log guarda decisões completas por entrada, inclusive vazias, e o histórico
  causal esperado; o custo cresce com o número de instantes e de eventos, não
  apenas com os saldos.
- A assinatura é FNV-1a de 64 bits, o mesmo hash de replay: detecta corrupção
  e divergência, mas não autentica autoria. Uma cópia protegida da raiz é
  necessária para detectar quem pode reescrever o documento inteiro.
- A restauração não verifica o prefixo confiado ao instantâneo; a auditoria
  integral é uma operação separada e mais cara.
- A fronteira do arquivo ARQ-01 é registrada, mas os fatos e as notícias não
  são reaplicados por este log; a gravação e a restauração do arquivo em si
  pertencem a ARQ-03.

### Riscos

- Um chamador pode construir um manifesto com uma versão de motor diferente
  se não respeitar a política; o leitor atual o recusa, mas a origem do
  manifesto confiável precisa ser protegida.
- Sem orçamento de bytes e de operações nesta etapa, uma página grande ou um
  sufixo longo pode exceder limites de transporte; ARQ-03 mede e limita o
  corpo antes da rede.
- O comando externo de agenda e o estado de contatos entre cidades ainda não
  têm forma no log; quando existirem, entram com versão nova e o leitor antigo
  os recusa.

## Alternativas consideradas

- **Salvar só o estado dos moradores e a agenda.** Perderia restos de
  contador, livro de sorteios, efeitos, recibos e a fronteira do arquivo; a
  retomada poderia fechar o mesmo saldo e escolher outro próximo sorteio.
- **Reaplicar o log inteiro em toda retomada.** Dispensaria instantâneos e
  problemas de compatibilidade de foto, mas o custo de abertura cresceria
  com toda a campanha e não haveria o "último instantâneo íntegro" pedido por
  R05.
- **Guardar a regra ou uma referência executável no registro.** Acoplaria o
  arquivo a código mutável e permitiria que uma regra alterada mudasse o
  passado; guardar as decisões tipadas mantém a reprodução exata e o motor
  puro.
- **Usar hash criptográfico e compressão já em ARQ-02.** Aumentaria custo e
  dependências antes de ARQ-03 medir bytes e latência; FNV-1a canônico é
  suficiente para detectar corrupção e a autenticação fica com a cópia
  confiável da raiz.
- **Ler versões antigas de forma permissiva.** Evitaria erros de abertura,
  mas uma versão desconhecida poderia produzir estado silenciosamente
  diferente; a política exata recusa antes de qualquer efeito.

## Critérios de verificação

- `packages/engine/src/village/checkpoint.test.ts` cobre aniversário, dia 15,
  página corrompida, bloco truncado, versão desconhecida, agenda ou versão
  ausente, divergência de hash de estado e ida e volta do codec.
- O exemplo em [eval/village/checkpoints](<../../../eval/village/checkpoints/README.md>)
  é regerado por `node scripts/eval/village-checkpoints.ts --write` e conferido
  pelo teste de `scripts/eval/village-checkpoints.test.ts`.
- `packages/engine/src/index.test.ts` inclui todos os nomes públicos novos.
- `npm run lint`, `npm run typecheck`, os testes do motor, `npm run docs:lint`
  e a cobertura passam sem rede, chave, relógio real ou modelo.
- A especificação em [checkpoints da vila](<../../engineering/village-checkpoints.md>)
  registra decisões locais, limites e a
  [evidência](<../../evaluation/2026-12-19-arq-02-village-checkpoints.md>).

## Referências

- [Contrato da vila](<../village.md>), §3.1, §3.4, §4, §8 e §11.
- [Pesquisa, R04 e R05](<../../studies/AI-Fantasy-Pesquisa.md>) e
  [síntese](<../../planning/research-findings.md>).
- [Avanço da vila](<../../engineering/village-advance.md>),
  [arquivo da vila](<../../engineering/village-archive.md>) e
  [transações da vila](<../../engineering/village-transactions.md>).
- [Testes e cenários](<../../engineering/test-backlog.md>).

## Reversão

Retirar os módulos `checkpoint*.ts`, suas exportações, os testes e o arquivo
de exemplo não altera sessões, presets, calendários, arquivos ARQ-01 ou
campanhas existentes, porque nenhuma gravação durável foi ativada nesta
etapa. Se uma versão posterior já tiver arquivos gravados, a reversão mantém o
leitor da versão e o último instantâneo íntegro, sem migração destrutiva.
