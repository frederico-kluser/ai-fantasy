# LAR-07 · Um segundo e duas histórias de pagamento

Em 22 de dezembro de 2026, o [ensaio E1](<../engineering/village-first-month.md>)
fechou 30 dias com dois lares e oito moradores sem operador, narrador ou
inferência. Todos os 96 casos terminaram no segundo 2.592.000. A fila e a
grade produziram histórias iguais para as mesmas entradas. A chegada do
salário um segundo mais tarde produziu mora, mesmo com o mesmo saldo final.

## Entrada e controle

A revisão de partida foi `e5c7e47`, com as regras do motor de LAR-03 a
LAR-06 e ARQ-03/04. O [caso de referência](<../../eval/village/first-month/README.md>)
fixa o perfil e o formato 1, a fundação sintética dos encontros, o relógio
civil de 86.400 segundos e o esquema do cenário. A chave de escolhas é
(11, 23) e a do choque compartilhado é (11, 2). A chave (7, 96) ordenou
os casos por sorteio, começando pelos índices 66, 12, 29 e 15. A hipótese
rival era que a ordem de inserção ou uma retomada explicaria o atraso.

O estado inicial deu `a2394f4f4694239e`. Os ramos partilham a primeira
revisão, raiz `95485cb60833fdad`. No par causal muda apenas o segundo do
recebimento. A primeira diferença de arquivo ocorre na revisão 2, no
fechamento do dia 15. Dentro de cada grupo, a primeira divergência esperada
era nenhuma. Não houve diferença nem no texto canônico do corte, nem nos
valores completos da continuação, incluindo o próximo sorteio.

| Salário | Correção | Casos | Caixa no corte | Dívida no corte | Moras ao fim | Hash final |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| Pontual | Ausente | 24 | 2 | 0 | 0 | `6f9f68ce3e36a391` |
| Pontual | Entregue | 24 | 2 | 0 | 0 | `a23aa7cb649f531a` |
| Atrasado | Ausente | 24 | 0 | 7 | 1 | `1c9d03a99bd327d7` |
| Atrasado | Entregue | 24 | 0 | 7 | 1 | `ebebcb5af8284472` |

## De onde vêm os resultados

1. A operação 1000 empresta 7 ao lar 0 no segundo zero. A operação 1001
   devolve 7 como aluguel no segundo 1. Os saldos passam a 0 e 16. A venda
   900 deu o título da casa à pessoa 4. A concessão 901 dá o uso à pessoa 0
   de 1 até 2.592.001. As ocupações de 0, 1, 2 e 3 continuaram. O tempo sem
   moradia de 0 foi zero. O atraso financeiro não tem poder de despejo.
2. O turno 4281 rende 9 por 14.400 segundos de trabalho de 0. A pessoa 5
   tenta entrar na oficina pelo evento 4296 e recebe `ENTRY_DENIED`. A
   dívida vence no dia 15. O último segundo admitido é 1.295.999.
3. Na data pontual, a liquidação 1002 chega antes da cobrança 1003. No
   outro ramo a cobrança falha por falta de caixa, preservando a obrigação,
   o salário pendente e a mora de 7. A liquidação chega em 1.296.000 e a
   cobrança 1004 quita a dívida. Há um único pagamento aplicado em cada
   ramo. Os saldos livres finais são 2 e 14, sem reservas. Os hashes dos
   recibos são `d8c5f45f639ef28a` e `f06f73d9ba485ffb`, respectivamente.
4. A rotina de 0 inclui 3.600 segundos de lazer consentido. Às 10h30 do
   dia 16, na praça 4, a reunião 2025 permite que 0 negue uma briga a 1.
   A briga sintética supera o limiar de lembrança do perfil. O prefixo
   `a7145927721f5bf2` precede a intervenção de informação. Com a correção
   em 1.333.815 a testemunha 1 identifica 0 e 2. Sem entrega ela não
   atribui autoria. Só 0 e 1 recebem notícias. A pessoa 2 e os quatro
   moradores do outro lar não recebem esse relato. A cena completa fica
   visível apenas em 1.333.830. A agenda termina com `5cd46f4aed5cf0c7`.
5. No controle de interrupção a urgência 2026 encerra uma fala prevista
   para 15 segundos no sétimo. Conserva um intervalo de cinco segundos e
   mais dois segundos de corpo. A falha de liquidação injetada antes da
   apuração preserva o objeto e o hash anteriores. Das 96 execuções, 48
   reabriram o arquivo, 32 leram a cada lote e 32 simularam falha a cada
   leitura. Os 32 casos restantes dispensaram o leitor.

## Autonomia e tentativas

A série adicional usa a mesma fundação com salário tardio, retomada e
escolhas (1, 23) até (16, 23). No início do dia 15 o pedido requer sorteio
abaixo de 60 em 100. Só depois de um pedido a outra parte pode concordar,
abaixo de 50 em 100. Só se transfere a falta de caixa antes da cobrança.
A resposta ao convite ocorre na virada do dia seguinte, abaixo de 75 em 100.

Houve 13 pedidos, cinco recusas a pedidos, oito transferências de 7 e 11
encontros consentidos. Nas oito ajudas, os saldos finais foram 9 e 7, sem
mora. Nos oito outros casos foram 2 e 14, com mora. Os 16 casos conservaram
16 unidades. A [referência](<../../eval/village/first-month/reference.json>)
mantém também as ausências. A série descreve oportunidades de uma fundação.
Não há amostras independentes para estimar naturalidade ou prevalência.

A primeira coleta de ajuste teve 10 pedidos, seis ajudas e 11 encontros.
A revisão detectou quatro aceites registrados sem pedido, escolhas antecipadas,
publicação antecipada da cena, agenda reconstituída fora do arquivo e duas
variáveis alteradas no par causal. Os testes expuseram esses caminhos antes
da correção. As duas coletas seguintes repetiram as sementes nos blocos
originais, primeiro com as correções e depois com os extratos financeiros
e de moradia. Nas duas houve 13 pedidos, oito ajudas e 11 encontros.
A execução sorteada e a releitura da referência reproduziram esses dados.
As repetições são verificações de desenvolvimento da mesma história.

Para ligar as duas leituras da retratação, o ensaio também recuperou o
arquivo de fala da reunião. Os recibos 0 e 1 permaneceram idênticos em ambos
os ramos. A correção acrescentou apenas os recibos 2 e 3 para 0 e 1 no
segundo 1.333.815. Esta verificação passou após a atualização do lockfile
de `3b38f5d`. Os 33 testes focados e uma nova execução sorteada repetiram
a referência, com média de 55,85 ms e p95 de 99,67 ms por caso.

## Custo e limites

No Mac mini com Node 24, um processo por vez, a coleta em ordem sorteada
durou 6,9 s incluindo carga, controles, série extra e escrita. O grupo atingiu
207 MiB e restaram ao menos 7.237 MiB recuperáveis. O tempo abaixo cobre a
simulação e a serialização de cada caso. O p95 usa o posto superior.

| Modo | Casos | Média em ms | p95 em ms |
| --- | ---: | ---: | ---: |
| Todos | 96 | 56,12 | 95,11 |
| Grade por segundo | 48 | 83,63 | 101,48 |
| Fila | 48 | 28,60 | 48,16 |
| Sem parada | 48 | 54,25 | 99,10 |
| Restauração e conferência | 48 | 57,99 | 92,24 |

A prova exercita um mês, duas rotinas principais diárias e a oportunidade
de encontro. Mercado amplo, renegociação e sucessão dependem de ECO. A
crença deste ensaio usa a percepção disponível em LAR-03. PSI-02 repete o
controle com o modelo ampliado. A [decisão 0055](<../architecture/adr/0055-village-first-month.md>)
registra limites e reversão. Para repetir, rode o comando do caso com o
lockfile da revisão. Uma diferença encerra a execução antes da publicação.
