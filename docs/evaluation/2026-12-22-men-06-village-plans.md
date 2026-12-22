# MEN-06 — Estudar ou aceitar o trabalho agora

## Caso e referência

Execução em 2026-12-22 no Mac mini com Node 24.22.3 sobre a revisão
`1488bec` com as mudanças de MEN-06. O
[contrato](<../engineering/village-plans.md>) e os
[controles](<../../eval/village/plans/README.md>) registram as
hipóteses. O [ensaio](<../../scripts/eval/village-plans.ts>) usa
entradas sintéticas pelos contratos públicos v1, sem IA ou rede.
Com as dependências instaladas, executar na raiz.

```bash
node scripts/eval/village-plans.ts
npx vitest run --project scripts scripts/eval/village-plans.test.ts --maxWorkers=1
npx vitest run --project engine src/village/plans.test.ts src/index.test.ts --maxWorkers=1
```

A moradora 0 tem 20 moedas e uma ferramenta. O prestador tem 130
moedas. A janela vai de 86.400 a 90.000. A abertura de família usa
a chave 101 e 202, a reflexão usa 17 e 23. Inteligência e importância
valem 10.000, perspicácia 8.000, autoconfiança 5.000 e coragem 2.500.
Estresse, pressão, impulsividade e paralisia valem zero. A comparação
usa o valor esperado. O trabalho 10 na meta 2 vale três pontos e a
espera vale zero. A aula 20 da meta 1 custa duas moedas e tem efeito
de −2 pontos. Depois de 120 segundos, a aula habilita a encomenda 30,
de 600 segundos e ganho projetado de dez pontos.

Enquanto o orçamento permite concluir, para cada contagem de testemunhos
favoráveis `n` entre cinco, a referência independente calcula
`(8 × n − 2 × (5 − n)) ÷ 5`. O saldo de sucesso é oito e o de recusa
é −2. Uma oportunidade imaginada não lança receita no livro.

| Favoráveis | 0 | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- | --- |
| Valor da referência | −2 | 0 | 2 | 4 | 6 | 8 |
| Valor observado | −2 | 0 | 2 | 4 | 6 | 8 |
| Ação esperada e observada | 10 | 10 | 10 | 20 | 20 | 20 |

O valor e a escolha coincidiram em seis de seis casos. Com três relatos
favoráveis, a aula vale quatro e supera o trabalho por um ponto.
O diagnóstico mantém a perda quando todas as respostas são adversas.

## Limite e descartes

| Condição com três apoios | Nós | Hipóteses mentais | Ações | Respostas | Descartes | Escolha | Perda |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Completa | 6 de 6 | 0 | 2 | 3 | 0 de 1 | Aula | 0 |
| Última resposta não cabe | 5 de 5 | 0 | 2 | 2 | 1 de 1 | Emprego | 1 |

Cada soma inclui a raiz. O teto geral é de 64 nós. No teste com
uma hipótese adicional sobre a mente do informante, o sexto nó cobre
a hipótese e falta a resposta. O emprego continua disponível. A taxa
de descarte passou de 0% para 100% sobre uma única sequência em cada
corte. O diagnóstico da projeção incompleta tem valor nulo.
O abandono de um plano com reservas é medido separadamente.

## A notícia e a tentativa

Com a condição da oficina restrita a terceiros, os dois mundos
devolveram a mesma decisão `6994fe2107ac1792`, a mesma aceitação
`dce0a7d113136d7c` e o mesmo estado `49b4e908454c8cba` na revisão
de 86.459. Nenhuma divergência privada nesse prefixo.

- Com a entrega, o primeiro desvio ficou em [86.460, 86.460].
  O plano de referência permaneceu ativo. No outro mundo surgiu
  `NEWS` com versão 2, passo 30, causa 13 e raiz 20. As reservas
  foram liberadas antes de pagar. A revisão escolheu a meta 2.
- Sem a entrega, a confirmação e a aula paga coincidiram nos dois
  mundos. O primeiro desvio foi a tentativa em [87.120, 87.120].
  Com acesso aberto a sequência terminou. Na oficina fechada houve
  abandono por `CLOSED`. Ambos pagaram duas moedas. Os dois livros
  fecharam com zero reservas.
- Na variação com recusa do credor, a etapa 30 informou `DENIED`.
  A experiência reteve a causa 13 e as duas moedas pagas. O saldo
  da aprendiz ficou em 18, o do recebedor em 132 e a ferramenta
  ficou livre. A execução posterior da mesma etapa foi recusada.
  O controle de duas metas também recusou reservar a ferramenta
  pela segunda vez.

No [controle de nova aprendizagem](<../../packages/engine/src/village/plans.test.ts>),
a nova ocasião em 87.121 registrou dois exemplares da recusa 120.
O histórico contou uma tentativa direta e nenhum sucesso, com 3.333
pontos-base na estimativa contra 6.000 nos relatos. O emprego venceu.
O último abandono continuou visível ao titular. As propostas explícitas
de MEN-04 nos instantes 86.400 e 87.121 receberam endereços distintos
mesmo mantendo a causa 17.

## Retomada e custo

Na série de três apoios, a aceitação teve `dce0a7d113136d7c` e o
estado após a aula teve `bcc2d853a938c797`. O ensaio atravessou
JSON com o diário e o livro, revalidou os dados, refez os índices
e reconstituiu o compromisso pelos comandos. A encomenda terminou
em `846681c25d839cf5` em ambos os caminhos, sem divergência nos três
cortes. O recibo de controle de TEM-02 teve `d928477dd57867d0`
antes e depois. O ensaio consultou o endereço `DIRECT_CHOICE`
com chave 123 e 456, instante 86.400, entidade 0, causa 17, finalidade
84, posição zero e distribuição uniforme de limite 10.000. A projeção
do motor não solicita sorteios.

Após uma passagem de aquecimento, as dez baterias produziram
`5e34af431fa6c3fd`. O cronômetro externo mediu média de 76,08 ms
e p95 de 88,90 ms pelo posto superior, o décimo entre dez. O processo
na fila de um trabalhador chegou a 192 MiB de memória residente.
O tempo inclui montar os diários, as comparações e a reprodução.
A execução encerrou ao concluir os pares e a décima verificação.
Divergir da referência ou entre repetições interrompe o ensaio.

O microcaso confere uma sequência conhecida com uma condição binária.
Ele não mede a frequência de sucesso numa população, uma reserva de
validação, uma política ótima geral ou o custo de uma vila inteira.
Uma diferença entre a previsão e a tentativa é permitida. Antecipar
a notícia, pagar sem permissão, perder a causa ou reter a reserva
exige interromper a publicação e repetir o primeiro corte afetado.
