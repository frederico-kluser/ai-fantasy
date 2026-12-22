# VIL-03 — Gravação e retomada do piloto anual

O [protocolo de desempenho](<village-performance.md>) separa as escritas da campanha,
as leituras de uma revisão fechada e a apresentação. O piloto usa os tipos e as
verificações de [ARQ-03](<village-storage.md>) em um diretório temporário privado.
O método segue as [premissas de R05](<../studies/AI-Fantasy-Pesquisa.md#r05--arquivo-causal-retomada-e-décadas-de-dados>).

## Lista anterior aos testes

1. Salvar dois cortes sintéticos nos dias 181 e 365. Conferir o estado, a agenda, o hash
   e os registros incrementais recuperados sem alterar as entradas. Cada filho começa
   sem ler a campanha e repete a mesma abertura no mesmo processo. Testar tamanhos,
   ordem, vínculos de manifesto e as quatro leituras sem afirmar durações.
2. Fazer um registro com UTF-8 atravessar o limite de 512 KiB de um bloco. Conferir
   os bytes brutos, os do documento, a compressão, a regravação do índice, a alocação
   final e o pico durante a troca. A abertura do sexto mês conserva apenas seu prefixo.
3. Recusar outro par de dias, estado divergente, segmento adulterado e consumo acima
   do teto de 256 MiB. Demonstrar o limite com contadores sintéticos, sem alocar o teto.
   Um dano no segundo marco deve preservar a leitura do primeiro.
4. Na revisão da contabilidade de CPU, exigir o campo de CPU dos dois leitores
   e os dados de cada leitura em ordem fria e quente. Conferir presença e formato
   sem impor duração.

A medição usa o relógio monotônico externo ao motor. As leituras começam antes de
abrir o índice. O arquivo do servidor do usuário fica fora do ensaio, que roda sem
chave, apresentação ou modelo.

## Cortes e publicação

`measurePilotStorage(frames)` recebe os cortes dos dias 181 e 365 nessa ordem.
O contrato `PilotFrame` contém `day`, `state` e `journal`. O estado traz o necessário
para prosseguir o ramo, inclusive agenda e sorteio. O diário de cada corte é apenas
o incremento desde o anterior. O consumidor confronta os dois valores em `restored`
com as entradas e com o replay do ramo. Falha de integridade encerra a tentativa.

O perfil 1 mede o codec local, sem transporte HTTP. O identificador técnico da
campanha é 1 dentro de uma pasta isolada criada sob `tmpdir()`. A fila do ensaio
define essa pasta no volume externo. O processo grava uma foto canônica que inclui
o dia, o estado, `hashState(state)` e a versão. Uma quebra de linha separa a foto
do vetor canônico de registros. Não há quebra de linha literal dentro dessas duas
serializações JSON. A concatenação ocupa no máximo 32 MiB UTF-8 por revisão.

O escritor reparte o texto em trechos UTF-8 de até 512 KiB, sem cortar um ponto de
código. Cada trecho entra em um bloco `HISTORY` de ARQ-03. Cada documento selado
é comprimido isoladamente em gzip nível 3. Um manifesto por revisão confere os
vínculos e recebe a confirmação canônica. O índice de ARQ-03 registra a publicação
idempotente e o ponteiro. O escritor sincroniza os arquivos, preserva os segmentos
imutáveis, troca o índice por renomeação na mesma pasta e sincroniza o diretório.
A soma das gravações e o pico dos arquivos, incluindo o índice temporário durante a
troca, têm limites de 256 MiB por campanha. O chamador recebe erro explícito ao
exceder o teto, alterar um compromisso ou fornecer marcos incompatíveis.

## Leituras e conferência

Cada marco abre em processo Node novo, um depois do outro. A linha de comando leva
apenas o caminho e os compromissos esperados. A leitura fria começa imediatamente
antes de abrir o índice. A mesma leitura é repetida no filho já aquecido. O sistema
operacional mantém o cache de páginas. Os tempos medem processo frio e processo
quente, sem atribuir ao disco uma condição térmica ou de cache desconhecida.

Em cada abertura, o leitor confere o índice contra o hash externo, a confirmação,
a revisão, a raiz do manifesto e os blocos desse marco. A saída descomprimida é
limitada por bloco antes da leitura do conteúdo. A foto e o diário são recuperados
na ordem do manifesto. O leitor confere a versão, o dia, o hash do estado e o
compromisso esperado pelo pai. O primeiro marco usa apenas os seus blocos. O
segundo usa a foto final e o diário incremental, ancorado na raiz anterior. As
duas leituras juntas cobrem o prefixo completo. A comparação com a evolução desde a
fundação é uma operação independente do [piloto](<village-pilot.md>).

A confirmação por hash detecta divergência acidental dentro do perfil local.
O ensaio pressupõe que os compromissos de referência estejam sob controle do
executor. Não simula queda de energia, disputa de escritores ou autenticação.

## Unidades de `metrics`

Os tempos são milissegundos de relógio monotônico. Os campos de publicação são
cobrados uma vez por etapa e por marco. A soma dos dois valores de `totalMs` é o
custo de persistência do ano, separado dos quatro tempos de retomada.

| Campo | Operação medida |
| --- | --- |
| `encodeMs` | Codificação do diário, divisão e codificação dos documentos selados |
| `snapshotMs` | Codificação da foto do estado com o dia e o compromisso |
| `digestMs` | Hash do estado e selagem dos blocos com conferência interna do codec |
| `compressMs` | Gzip dos documentos selados |
| `verifyMs` | Conferência dos blocos e confirmação do manifesto de publicação |
| `indexMs` | Publicação no índice, compromisso do índice e codificação dos metadados |
| `commitMs` | Abertura, escrita, fechamento e troca dos arquivos |
| `fsyncMs` | Sincronização dos arquivos e diretório |
| `overheadMs` | Resíduo de `totalMs` após descontar as oito etapas |
| `coldOldMs`, `warmOldMs` | Dia 181, em processo novo e após a primeira leitura |
| `coldLatestMs`, `warmLatestMs` | Dia 365 nas mesmas condições |
| `wallMs` | Janela completa, incluindo criação dos processos, transporte e checagens adicionais |

`frames` contém os dois incrementos, a revisão, o dia, os registros, os identificadores
e os tamanhos acumulados. `reads` contém as quatro leituras, com dia, modo,
`elapsedMs`, `readBytes`, `peakMiB` e `stateHash`. Os bytes lidos são os comprimentos dos
arquivos consumidos pelo processo. A fila externa acompanha a árvore de processos.

## Contagem de espaço e memória

| Campo | Contagem em bytes |
| --- | --- |
| `journalBytes`, `snapshotBytes` | Vetor de registros e foto canônicos em UTF-8 antes do envelope |
| `blockBytes` | Documentos de blocos completos com digest e escapes JSON |
| `manifestBytes`, `indexBytes` | Manifestos e índice materializados no arquivo após o corte |
| `canonicalBytes` | Blocos canônicos, manifestos e índice vigente |
| `compressedBytes` | Apenas os arquivos gzip dos blocos |
| `writtenBytes` | Tudo que foi escrito nos arquivos, incluindo o índice substituído |
| `physicalBytes` | Soma dos blocos alocados aos arquivos que permanecem no fim do corte |
| `peakDiskBytes` | Máximo alocado, incluindo a presença simultânea dos dois índices |

Cada incremento de `indexBytes` desconta o índice anterior. `writtenBytes` o conserva
na soma de gravações. A foto e o diário entram no corpo de cada bloco. Somá-los
novamente aos documentos inteiros duplicaria conteúdo. Para confrontar R05, dividir
`journalBytes` pela contagem de registros da mesma camada e manter os custos
de foto, compressão e metadados separados. A ocupação física usa `stat.blocks × 512`
após a sincronização. Exclui metadados internos do volume e reservas do sistema de
arquivos que o processo não consegue atribuir à campanha.

`peakMiB` registra o maior pico RSS individual desde a criação do pai ou de um leitor,
via `process.resourceUsage().maxRSS` em KiB dividido por 1.024. Os picos individuais
podem ocorrer em instantes diferentes. A observação do grupo para a regra de recuo
pertence ao supervisor. O processo não força GC durante a amostra. A coleta remove
apenas sua própria pasta temporária ao terminar. O executor do plano preserva os
resultados brutos e o motivo de eventuais falhas em outra área.

## CPU dos leitores

O processo pai mede a própria CPU sem incorporar o uso dos filhos. O campo
`readerCpuMs` soma o tempo de usuário e sistema dos dois filhos desde sua inicialização
até terem as duas leituras confirmadas, com `process.cpuUsage()` em microssegundos
divididos por mil. Inclui a carga de módulos em cada processo. A geração da mensagem de
retorno e a saída do processo ficam fora dessa leitura. Em `reads`, `cpuMs` registra
somente a diferença de CPU entre a abertura e o fim da verificação de cada leitura.
Essas parcelas já entram em `readerCpuMs`. Somá-las uma segunda vez duplicaria custo.

## Reprodução dos controles

Na raiz do projeto com Node 24, a [suíte sintética](<../../scripts/eval/pilot-storage.test.ts>)
exercita o mesmo [coletor](<../../scripts/eval/pilot-storage.ts>) sem executar o piloto anual.

```bash
npx vitest run --project scripts scripts/eval/pilot-storage.test.ts --maxWorkers=1
```

## Interrupção após um corte publicado

A revisão de falhas posterior à captura encontrou duas limitações da
instrumentação em `5639048`. O coletor podia registrar uma cota como falha
de contrato e removia a pasta mesmo com índice publicado antes da falha.
Nenhum dos 60 pares foi interrompido. A versão corrigida conserva o
diretório temporário com índice quando uma extensão ou leitura falha.
A mensagem identifica a pasta pelo nome relativo. Conferir os hashes
desde o último índice íntegro antes de inspecionar a cópia.

Falta de espaço, cota e tamanho de trecho contam como censura por disco.
A perda do processo leitor ou do navegador conta como falha do ambiente.
Um digest inválido continua falha de contrato. O executável da captura
e a versão de tratamento de falhas são distinguíveis pelo histórico.
Nenhum dado da medição original foi refeito.
