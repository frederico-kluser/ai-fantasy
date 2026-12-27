# Comparação do legado com entradas novas

Em 27/12/2026 apareceu a **primeira divergência** entre o protótipo TypeScript e o motor da GPU. Ela está no domínio aceito por `Gpu::villages`. Uma vila com pouca moeda, válida no protótipo, era recusada pela GPU. A causa está no empréstimo de abertura. Quando os dois motores aceitam a receita, todos os valores comparados coincidem. A [correção](<#correção>) está pronta e espera a execução na RTX.

A comparação rodou em um Mac mini com o [PantheonSim 0.2.3](https://github.com/pantheongpu/pantheonsim), que executa em CPU os mesmos módulos PTX revisados. O [PR #174](https://github.com/frederico-kluser/ai-fantasy/pull/174) descreve o ensaio desse simulador. O resultado serve de diagnóstico. Nada nesta página vale como medição ou aceite na RTX.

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

Outras composições passaram pelo mesmo método, com entradas sorteadas e resposta calculada pelo protótipo. Nenhuma mostrou diferença, nem nos valores nem nas recusas. Os programas que geram essas entradas ainda não estão no repositório, por isso os números abaixo orientam a busca e não substituem uma referência versionada.

| Composição | Entradas comparadas |
| --- | ---: |
| Cenas novas, do elenco ao último comando | 120 |
| Campanhas, do encerramento à cena seguinte | 60 |
| Encontros no relógio da vila | 240 |
| Mês de dois lares, com outros valores de aluguel, salário e semente | 64 |

## Limites conhecidos

- A GPU exige ao menos seis lares, ou dez na crise. O protótipo aceita menos. Nessas vilas o credor do empréstimo seria uma oficina ou não existiria. Ampliar o domínio exige decidir essa regra antes.
- Faltam entradas novas para `advanceVillage`, arquivos e cortes, folha de pagamento, produção, plano, risco, mortalidade, economia por período e agenda de afirmações. O [índice por função](<../engineering/native-exports.csv>) aponta os vetores que já existem.
- Pela leitura do código, `Reunion` limita uma campanha a 4.094 palavras. O protótipo não tem esse teto. A maior campanha comparada ocupou 2.744 palavras.

## Reproduzir

O protótipo recalcula o arquivo inteiro e aponta qualquer linha alterada. O segundo comando sorteia receitas novas a partir de uma semente.

```bash
node scripts/eval/village-quotas.ts verify eval/native/village-quotas.txt
node scripts/eval/village-quotas.ts draw 1 1200 > novas.txt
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

**Falta a execução na RTX 4070 Laptop.** O módulo novo repete na placa o contrato, o despacho e as duas referências de vila antes de entrar na `main`.
