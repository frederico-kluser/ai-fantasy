# Comparação do legado com entradas novas

Em 27/12/2026 apareceu a **primeira divergência** entre o protótipo TypeScript e o motor da GPU. Ela está no domínio aceito por `Gpu::villages`. Uma vila com pouca moeda, válida no protótipo, era recusada pela GPU. A causa está no empréstimo de abertura. Quando os dois motores aceitam a receita, todos os valores comparados coincidem. A [correção](<#correção>) está na `main` e ainda não rodou na RTX.

A comparação rodou em um Mac mini com o [PantheonSim 0.2.3](https://github.com/pantheongpu/pantheonsim), que executa em CPU os mesmos módulos PTX revisados. O [PR #174](https://github.com/frederico-kluser/ai-fantasy/pull/174) descreve o ensaio desse simulador. O resultado serve de diagnóstico. Nada nesta página vale como medição ou aceite na RTX.

No mesmo dia apareceram outras quatro divergências. No módulo que avança o relógio da vila, um evento já processado não podia ser remarcado e um contador cheio acordava antes da hora. No módulo de arquivo, repetir uma publicação confirmada exigia reapresentar os blocos. No de crédito, um empréstimo podia ser desembolsado depois do dia combinado. As seções [agenda e contadores](<#agenda-e-contadores>), [diário e publicações](<#diário-e-publicações>) e [crédito](<#crédito>) descrevem os casos e as correções, que também não rodaram na RTX.

## Por que a diferença passou despercebida

As [referências de vila](<../../eval/native/village.txt>) usavam só os 16 perfis padrão, em que cada lar nasce com 70 a 90 moedas. `Plan::with` aceita cotas próprias, inclusive de caixa, e nenhuma referência passava por ele.

## A primeira divergência

O piloto abre uma dívida de quatro moedas, ou cinco dívidas na crise. O lar `i` recebe do lar `i + 5` e paga no dia de índice 120.

| Situação | Protótipo | GPU, módulo `bc8c0cee` |
| --- | --- | --- |
| O credor nasce com menos de quatro moedas. | A ordem é recusada e a dívida não existe. O ano segue. | A vila inteira é recusada, com qualquer número de dias. |
| O devedor chega ao vencimento com menos de quatro moedas. | O pagamento é recusado. A dívida continua aberta e conta como vencida em cada dia seguinte. | A vila é recusada a partir de 121 dias. |

No protótipo, a regra está em [year-books.ts](<../../packages/engine/src/village/year-books.ts>). Na GPU, [ledger.rs](<../../kernels/src/village/ledger.rs>) tratava qualquer transferência sem saldo como livro inválido.

A recusa atinge também as vilas vizinhas. `Gpu::villages` descarta o lote quando uma linha falha e devolve `Error::Worker`, sem dizer qual receita causou o erro. A documentação da biblioteca não mencionava o mínimo de quatro moedas.

O segundo caso só foi encontrado em feiras. Um lar com uma moeda recebe quatro, gasta duas numa refeição e chega ao vencimento com três.

## Referência nova

O arquivo [village-quotas.txt](<../../eval/native/village-quotas.txt>) guarda 76 receitas com o resultado do protótipo. São 64 aceitas e 12 recusadas. As aceitas combinam os quatro perfis com credores sem saldo, com saldo parcial e com saldo completo, antes, durante e depois do vencimento. Vão de 100 a 300 moradores e de 6 a 300 lares.

Cada linha traz as 24 palavras de `Plan`. Depois vêm dois resumos SHA-256. O primeiro usa a projeção histórica. O segundo cobre os campos públicos que ela deixa de fora, como ocupação do lar, dívida, dono, caixa inicial, pais e contagem de empréstimos. Uma receita recusada guarda o código do protótipo.

| Receitas aceitas pelo protótipo | Quantidade | GPU simulada, módulo `bc8c0cee` |
| --- | ---: | --- |
| Credor sem saldo na abertura | 36 | 36 recusadas |
| Dívida vencida em aberto | 6 | 6 recusadas |
| Sem nenhuma das duas situações | 22 | 22 iguais, inclusive depois de um corte e da continuação |

As 12 receitas recusadas pelo protótipo também são recusadas pela GPU.

## O que mais foi comparado

Antes desse arquivo, 1.200 receitas sorteadas por uma versão preliminar do gerador mostraram o mesmo quadro. O protótipo recusou 299 delas, e a GPU também. Das 901 aceitas, 865 coincidiram em todos os valores e 36 foram recusadas pela GPU porque algum credor nasceu sem as quatro moedas.

Outras composições passaram pelo mesmo método, com entradas sorteadas e resposta calculada pelo protótipo. Nenhuma das composições da tabela mostrou diferença, nem nos valores nem nas recusas. Os programas que geram essas entradas ainda não estão no repositório, por isso os números abaixo orientam a busca e não substituem uma referência versionada.

| Composição | No simulador | Na CPU |
| --- | ---: | ---: |
| Cenas novas, do elenco ao último comando | 120 | — |
| Campanhas, do encerramento à cena seguinte | 60 | — |
| Encontros no relógio da vila | 240 | — |
| Mês de dois lares, com outros valores de aluguel, salário e semente | 64 | — |
| Orçamento do lar, da previsão ao pagamento | 300 | 4.500 |
| Plano, da escolha à execução, com e sem técnicas aprendidas | 460 | 9.000 |
| Promessas, quebras e reputação | 160 | 4.500 |

A coluna da CPU usa as mesmas funções do kernel compiladas para o processador do Mac, sem PTX e sem simulador. Esse executor reproduz as referências das trinta famílias de regra única e as diferenças que o simulador mostrou em contadores e publicações. Ele responde em segundos e permite sortear muito mais. Também serve só de diagnóstico.

## Agenda e contadores

O avanço da vila encadeia três operações, `Advance`, `Agenda` e `Settle`. Sorteamos eventos, regras, contadores e transações, avançamos o protótipo de despertar em despertar e comparamos cada passo. Duas regras do módulo `history` diferiam.

| Situação | Protótipo | GPU, módulo `d43e6b94` |
| --- | --- | --- |
| Um evento já processado é remarcado, por ele mesmo ou por outra causa. | A revisão seguinte entra na onda seguinte ou no segundo pedido. Passar do limite de ondas é um erro explícito. | A agenda inteira é recusada com o motivo 9, ciclo. |
| Um contador no nível máximo ainda tem resto e desce até um limiar. | O resto entra na conta da hora do limiar. | O avanço para antes da hora, sem nenhum cruzamento. A consulta pausada informa a mesma hora errada. |

O primeiro caso é a forma de repetir um alarme e está no [contrato da agenda](<../engineering/village-schedule.md#4-cascatas-ondas-e-limites>). A tabela nativa identificava a causa só pelo fato e não distinguia duas revisões do mesmo evento. O segundo caso surge quando uma regra fixa o nível no teto e conserva o resto.

A tabela de `Agenda` ganhou uma coluna com a revisão da causa, e a revisão processada passou a conservar o próprio lugar. `Advance` agora só satura o nível depois de mover o relógio. As [regras nativas](<../engineering/native-rules.md#agenda>) descrevem o formato. O módulo passou de `d43e6b94` para `7b5e5a88`. No PTX, fora a numeração das chamadas, só diferem `agenda::Queue::run`, `advance::upcoming` e `history::apply`, que inclui as duas operações.

| Conferência no simulador | Módulo `d43e6b94` | Módulo `7b5e5a88` |
| --- | --- | --- |
| [Referências do módulo](<../../eval/native/history.txt>), com 48 linhas novas | Não lê o formato novo | 240 linhas em blocos de 64, 128 e 256, 4.096 pares com campos alterados e 13 com campos ausentes |
| 1.200 agendas sorteadas, 665 com evento remarcado depois de processado | Não lê o formato novo | 1.200 iguais |
| 2.000 conjuntos de contadores sorteados | 75 diferentes | 2.000 iguais |
| Avanço encadeado de 240 cenários, sem remarcar eventos processados | 1.444 operações iguais | Coberto pela linha seguinte |
| Avanço encadeado de 240 cenários com alarmes que se renovam | Recusa a renovação | 2.083 operações iguais |

## Diário e publicações

O arquivo da vila encadeia três operações. `Record` confere o diário de comandos até um corte, `Publish` confere as revisões de uma campanha e `Digest` calcula o resumo dos bytes. Sorteamos vilas, avanços e pausas, fechamos páginas e cortes no protótipo e restauramos cada fronteira, desde o início e a partir de cada corte. Também entraram diários sem um comando, com comandos fora de ordem, com resumo alterado e com uma página perdida. Nas publicações entraram pedidos novos, repetidos, atrasados, adiantados, de outra campanha e com blocos trocados.

`Record` e `Digest` não mostraram diferença. `Publish` tinha duas.

| Situação | Protótipo | GPU, módulo `f93454e1` |
| --- | --- | --- |
| Um pedido já confirmado volta sem os blocos ou com outro manifesto. | A chave, a revisão esperada e a lista de blocos bastam, e o recibo guardado volta. | O pedido é recusado com o motivo 3 ou 4. |
| Um pedido atrasado também tem um bloco ausente. | O conflito de revisão vem primeiro. | O motivo é 3, bloco ausente. |

O primeiro caso está no [contrato de armazenamento](<../engineering/village-storage.md#6-revisão-esperada-idempotência-e-conflitos>). Quem perde a resposta depois da troca do índice repete a mesma chave e o mesmo corpo. No segundo caso, o cliente enviaria de novo blocos que não resolvem o conflito.

O módulo `archive` passou de `f93454e1` para `646268c6`. No PTX, fora a numeração das chamadas, só muda a entrada `hc_archive_v1`, que inclui `revisions::publish`.

| Conferência no simulador | Módulo `f93454e1` | Módulo `646268c6` |
| --- | --- | --- |
| [Referências do módulo](<../../eval/native/archive.txt>), com seis linhas novas | Quatro das seis linhas novas diferem | 31 linhas em blocos de 64, 128 e 256, 4.096 pares com campos alterados e 4 com campos ausentes |
| 300 diários sorteados, com 1.830 linhas de `Record` e 1.102 de `Digest` | Todas iguais | Todas iguais |
| 3.838 linhas de `Publish` dos mesmos cenários | 224 recusadas, todas repetições de um pedido confirmado | Todas iguais, inclusive o motivo de cada recusa |

O registro nativo guarda também o estado anterior a cada comando. Por isso ele percebe a retirada de um comando sem efeito nos eventos, que o protótipo aceita.

## Crédito

`Credit` leva uma oferta da cotação à quitação em uma só operação. Sorteamos livros com dívidas e reservas anteriores, titulares, garantias, parcelas e notícias. Depois acrescentamos um ato por vez, inclusive os que o protótipo recusa. Um caso diferia.

| Situação | Protótipo | GPU, módulo `78b8623d` |
| --- | --- | --- |
| As duas partes assinam e o credor desembolsa em outro dia. | O livro recusa. A prova conta o prazo a partir do dia do desembolso, e ele deixa de coincidir com o combinado. | O empréstimo abre com o vencimento original. |

A regra está no [contrato de crédito](<../engineering/village-credit.md#diário-direitos-e-prazos>). A GPU conferia só se o desembolso vinha antes do vencimento. O módulo passou de `78b8623d` para `e1afec9c`. No PTX, fora a numeração das chamadas, só muda a entrada `hc_credit_v1`.

| Conferência | Módulo `78b8623d` | Módulo `e1afec9c` |
| --- | --- | --- |
| [Referências do módulo](<../../eval/native/credit.txt>) no simulador, com cinco linhas novas | Quatro das cinco linhas novas diferem | 64 linhas em blocos de 64, 128 e 256, 4.096 pares com campos alterados e 1 com campos ausentes |
| 9.000 ofertas sorteadas com seis sementes, 51.403 linhas | 2.074 desembolsos aceitos fora do dia | Todas iguais, 33.608 delas recusadas pelos dois |

As 51.403 linhas rodaram na CPU. Duas mil delas passaram também pelo simulador com o módulo novo, sem diferença.

**Falta a execução na RTX 4070 Laptop.** Os módulos novos entraram na `main` antes dessa prova, por decisão do mantenedor em 27/12/2026. Eles ainda precisam repetir na placa as regras das três famílias e o [teste histórico](<../../crates/engine/examples/check_history.rs>).

## Limites conhecidos

- A GPU exige ao menos seis lares, ou dez na crise. O protótipo aceita menos. Nessas vilas o credor do empréstimo seria uma oficina ou não existiria. Ampliar o domínio exige decidir essa regra antes.
- Faltam entradas novas para folha de pagamento, produção, mortalidade, economia por período e agenda de afirmações. O [índice por função](<../engineering/native-exports.csv>) aponta os vetores que já existem.
- Uma linha de `Publish` comporta 31 pedidos e parte sempre da revisão zero. Uma linha de `Record` comporta 49 registros. O protótipo não tem esses tetos.
- Pela leitura do código, `Reunion` limita uma campanha a 4.094 palavras. O protótipo não tem esse teto. A maior campanha comparada ocupou 2.744 palavras.

## Reproduzir

O protótipo recalcula o arquivo inteiro e aponta qualquer linha alterada. O segundo comando sorteia receitas novas a partir de uma semente. Os dois últimos recalculam as linhas de agenda, de contadores e de publicações.

```bash
node scripts/eval/village-quotas.ts verify eval/native/village-quotas.txt
node scripts/eval/village-quotas.ts draw 1 1200 > novas.txt
node scripts/eval/native-rules.ts verify eval/native/history.txt
node scripts/eval/native-rules.ts verify eval/native/archive.txt
```

## Correção

O kernel agora segue o protótipo. A vila conta os empréstimos concedidos, cobra cada devedor uma vez no vencimento e mantém aberta a dívida que ele não consegue pagar. A continuação de um corte aceita os dois desfechos.

O módulo revisado passou de `bc8c0cee` para `f26989fe`. No PTX, só `village::run` e `ledger::close` mudaram. As entradas de contrato, despacho e continuação têm as mesmas instruções de antes.

| Conferência no simulador, módulo `f26989fe` | Resultado |
| --- | --- |
| [Referência nova](<../../crates/engine/examples/check_quotas.rs>) | 64 vilas e 46 continuações iguais ao protótipo, 12 recusas mantidas |
| [Referência histórica](<../../crates/engine/examples/check_village.rs>) | 16 fundações nos dias 181 e 365, 64 cortes reabertos e 32 continuações sem diferença |
| 1.200 receitas da versão preliminar do gerador | 901 iguais e 299 recusadas nos dois motores |
| 1.200 receitas de `draw 1 1200` | 1.200 iguais ao protótipo |

**Falta a execução na RTX 4070 Laptop.** O módulo novo entrou na `main` antes dessa prova, por decisão do mantenedor em 27/12/2026. Ele ainda precisa repetir na placa o contrato, o despacho e as duas referências de vila.
