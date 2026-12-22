# ECO-06 — Crédito, quitação e mora em duas famílias

## Perfil e reprodução

Em 2026-12-22, executamos o [plano anterior à medição](<../engineering/village-credit.md>)
sobre `1488becabea703ff0974692a17fab78958a32897` com as mudanças
de ECO-06. O [roteiro](<../../eval/village/economy/credit.md>) inclui os
testes e o comando `node scripts/eval/village-credit.ts`. A entrada
sintética usa a versão 1 de abertura, livro, ato de DIL-01, arquivo de
notícias, painel de risco e contrato. O [ADR 0082](<../architecture/adr/0082-village-credit.md>)
registra a regra de imputação bilateral.

A cena usa elenco 11 e cena 23 com percepção de fragmento pela terceira
pessoa conforme o controle de DIL-01. O encontro 19 reúne 0, 4 e 5.
A oferta tem fato 0, autora 0 e destinatária direta 4. A formação de
MEN-04 usa chave 101 e 202, a reflexão usa 17 e 23. A tarefa 20 da
credora, no segundo 86.400, registra expectativa 2, perda 4 e
penalidade zero. O ensaio consulta essa avaliação pessoal sem sortear
uma ação. Os valores da tarefa são uma hipótese local para comparar
políticas. O crédito não consome sorteios adicionais.

## Fechamento do exemplo de R10

O instante inicial do livro é zero. A primeira família tem 100 de
moeda e a segunda 20, além de 10 bens. O prazo final da promessa é o
segundo 950.400. Os dois aceites ocorrem em 86.401 e 86.402. O
desembolso é a operação 3, entre as contas 0 e 1, com o recurso 0,
a obrigação 0 e a reserva 0 de duas unidades do recurso 1.

| Segundo e ato | Esperado no nominal | Direito e dívida observados | Caixas observados, credora e devedora |
| --- | ---: | ---: | ---: |
| 86.402, dois aceites | 0 | 0 | 100 e 20 |
| 86.403, desembolso | 30 | 30 | 70 e 50 |
| 86.404, encargo | 33 | 33 | 70 e 50 |
| 86.405, pagamento de 13 | 20 | 20 | 83 e 37 |
| 518.401, cobrança vencida | 20 | 20 | 83 e 37 |
| 518.402, recuperação estimada em 8 | 20 | 20 | 83 e 37 |
| 518.403 a 518.405, proposta e aceites | 20 | 20 | 83 e 37 |
| 518.406, perdão bilateral de 5 | 15 | 15 | 83 e 37 |

O diário compara ambos os lados antes e depois de cada ação. A moeda
total foi 120 em todos os passos. Depois do pagamento, o patrimônio
financeiro dessas duas posições foi 103 e 17. Reabrir o orçamento
da família devedora devolveu caixa inicial e final de 37, principal
amortizado de 10, encargos pagos de 3 e consumo zero.

### Alternativa de prorrogação

Uma execução independente trocou o perdão por prorrogação. A primeira
prestação iniciou com 20 na revisão 1, passou a 23 na revisão 2 e
a 10 na revisão 3. No segundo 518.401 o registro de atraso guardou
a revisão 3, o vencimento 518.400 e o saldo 10. A revisão 4 levou
apenas esse direito a 1.209.600 e preservou a reserva. A prestação 2
manteve o saldo 10 e o vencimento 950.400 na revisão 1. O estado
passou de `OVERDUE` a `OPEN`, com a mesma obrigação e direito total 20.

Pagar 10 em cada vencimento vigente levou a `SETTLED`, caixas 103 e
17, direito e dívida zero, garantia liberada e um único atraso
histórico. O controle de antecipação também encerrou o contrato,
com caixas 100 e 20, sem mora e sem lançamento de encargo posterior.
Duas tentativas distintas de pagar os últimos 13 de uma prestação
resultaram em uma aplicação e uma recusa. Reenviar a mesma operação
não gerou outro movimento.

## Perspectiva e decisão de oferta

Sem outra dívida, o esperado e o observado foram iguais nas dez
variantes. O crédito solicitado foi 30. O episódio 42 só aparece
na leitura de 0 se a notícia chegou a ela antes ou no instante
86.400. O limite variável parte de 32 e desconta a exposição à perda
de 4 na tarefa.

| Política ou notícia | Esperado | Observado | A oferta cabe |
| --- | ---: | ---: | --- |
| Caixa livre | 100 | 100 | Sim |
| Limite fixo 29 | 29 | 29 | Não |
| Variável sem notícia | 28 | 28 | Não |
| Pagamento observado por 0 em 86.399 | 33 | 33 | Sim |
| Atraso observado por 0 em 86.399 | 23 | 23 | Não |
| Perda da credora observada por 0 em 86.399 | 23 | 23 | Não |
| Perda da devedora observada por 0 em 86.399 | 25 | 25 | Não |
| Rumor de quitação recebido por 0 em 86.399 | 30 | 30 | Sim |
| Perda da devedora conhecida apenas por 4 em 86.399 | 28 | 28 | Não |
| Perda da devedora recebida por 0 em 86.401 | 28 | 28 | Não |

O teste de rumor conservou 30 de dívida após o desembolso. Uma cópia
de fala com o código de pagamento recebeu apenas o peso de relato.
Substituir o caixa privado de 20 por 1.000 conservou a cotação inteira.
Com um empréstimo anterior de 30, o teto fixo de 59 deixou 29 livres
na relação e barrou o novo desembolso. O teto de 60 permitiu a nova
obrigação 1 sem alterar a 0.

## Verificações e custo

A primeira execução encontrou o módulo ausente. Nove testes passaram
depois da implementação. O controle da API detectou a diferença de
três exportações. Os testes adicionais expuseram a aceitação de linha
adulterada, a assinatura reaproveitada sobre saldo trocado, a
classificação de fala como quitação observada, as ordens avulsas
sobre um contrato protegido, o encargo tratado como principal e a
estimativa mantida depois da quitação. A reabertura sem marca do
contrato também falhou no teste antes de vincular os termos ao recibo
do empréstimo. Repetimos os controles após as correções.

Passaram 124 testes em oito arquivos. Os 17 casos de crédito e do
ensaio cobriram 447 de 463 linhas e 367 de 464 ramos nos módulos
novos, respectivamente 96,54% e 79,09%. Ao incluir os arquivos
alterados de orçamento e livro e os demais testes focados, obtivemos
851 de 904 linhas e 752 de 960 ramos, respectivamente 94,13% e 78,33%.
A cobertura é local ao recorte. ESLint sem avisos, Prettier, tipos do
motor e tipos estritos do ensaio passaram.

```bash
npx vitest run --coverage '--coverage.include=packages/engine/src/village/{credit*,ledger-check-receipts,ledger-check-records,ledger-orders,ledger-schema,ledger-types,budget-income,budget-schema}.ts' '--coverage.include=scripts/eval/village-credit*.ts' packages/engine/src/village/{credit,ledger,exchanges,budget,risk,market}.test.ts scripts/eval/village-credit.test.ts packages/engine/src/index.test.ts --maxWorkers=1
```

Usamos Node 24 no Mac mini, em fila com um trabalhador. O relógio
externo mede uma série de quatro variantes e sua reprodução, incluindo
as dez cotações, reaberturas e verificações. Cada processo aqueceu uma
vez e mediu vinte repetições. O p95 é o 19º tempo em ordem crescente.

| Processo | Média | p95 | Pico RSS | Mínimo recuperável |
| --- | ---: | ---: | ---: | ---: |
| Primeiro | 25,682 ms | 32,759 ms | 228 MiB | 6.594 MiB |
| Segundo | 24,661 ms | 33,905 ms | 205 MiB | 6.689 MiB |

Os dois processos produziram o mesmo objeto de controle inteiro. O
contexto inicial teve hash `be03be2ce753cd96` e permaneceu intacto.
Os quatro resultados juntos tiveram hash `d33571b0d8979b42` em ordem
direta e após inversão e reabertura por JSON. O programa encerrou ao
completar as vinte repetições de cada processo. Nenhuma divergência
apareceu entre a abertura e o último fechamento em 1.209.600. São
custos de uma negociação pequena com quatro desfechos controlados.
Não houve inferência, acesso a dados reais ou medição da vila inteira.

### Identificação da coleta

| Entrada ou executor | SHA-256 |
| --- | --- |
| `eval/village/economy/credit.json` | `3d9f39f6718338390589527707edde2ffd757bb5be7f73ae3e8265ce58ef9d07` |
| `scripts/eval/village-credit-cases.ts` | `d8dccaf4e5ee2e86009bbdc9d6245e68b06ad3b36c553188ae4e3eb74c644001` |
| `scripts/eval/village-credit.ts` | `4b8617507b374e558e38f3800fc0281c61dca758d32d2e4bbab3e1a96ae5531e` |
| Fila local `mac-run` | `33edcd1f5800b4eaf518db70aa2c1306ef2532debb2c0e0cfe137d6ab87fd7d0` |
| Monitor local `guarded.py` | `a88207a8c9092df244553c09e0f4dda921c3b259e1f050aa224b6a0125355f60` |

## Verificação adicional ao reabrir o contrato

Sobre a revisão `f51b375`, abri o contrato com encargo de três moedas,
paguei oito na primeira prestação e duas na segunda. Alterei apenas um
campo de cada vez, mantendo os recibos originais. Para cada campo do
contrato `credit`, do empréstimo, do encargo e dos pagamentos, suprimi a
chave em uma cópia. Para cada inteiro também somei um em outra cópia e
subtraí um nos casos positivos. Reabri o livro íntegro como controle.

Das 169 alterações, 165 foram recusadas inicialmente. As quatro restantes
mudaram a posição `line` de zero para um sem alterar os saldos. O teste de
regressão confirmou que o pagamento com uma segunda posição inexistente
passava pelo leitor. Todos os produtores do livro v1 registram somente
a posição zero para operações com movimento. A abertura usa posição nula.

Com a conferência da posição, o leitor recusou as 169 alterações e
preservou o livro original. Os 78 testes de crédito, livro, orçamento,
ano de referência, ensaio e recuperação passaram no Mac mini.
O controle avalia erros isolados na entrada. A autorização dos prazos
e a história completa ainda exigem o diário original.

## Tempo da mutação

O [job de 21c8f84](https://github.com/frederico-kluser/ai-fantasy/actions/runs/51037470396/job/157577321910)
chegou ao limite de 45 minutos com 2.561 de 2.618 mutantes processados em
15 arquivos. O Stryker identificou 386 mutantes estáticos e informou zero
expirações individuais na última medição. O cancelamento impediu o relatório
final e o agregador recusou a revisão.

O limite do job de PR passou a 90 minutos. A conferência de configuração
comparou o documento YAML antes e depois, incluindo os passos, permissões,
dependências e versões fixadas. Só o limite de duração mudou. A medição
depende do executor e dos testes que atingem os arquivos modificados.
