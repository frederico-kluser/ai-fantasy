# Verificação das rotinas domésticas da vila

> 2026-12-22 · LAR-06 · [Especificação e lista de decisão](<../engineering/village-routines.md>) ·
> [ADR 0049](<../architecture/adr/0049-village-routines.md>) ·
> [Entrada e reprodução](<../../eval/village/routines/README.md>)

## Desenho

O teste usa os moradores das duas famílias sintéticas de LAR-01, a agenda
de LAR-02 e o livro de LAR-04. Os efeitos são locais e independem de modelo,
rede e relógio. Os intervalos de presença e trânsito são semiabertos.
As duas suítes falharam na importação antes da criação dos módulos.
A revisão acrescentou casos que falharam antes das correções de trânsito,
companhia, liquidação e contrato. A execução final usou `--maxWorkers=1`
no Mac mini e passou em 66 testes de cinco arquivos. Foram 30 de rotinas,
14 de visitas, 12 dos livros, 3 da API pública e 7 da avaliação. O pico
de memória residente do Vitest foi 435 MiB. A menor memória recuperável
observada no Mac nessa execução foi 7.464 MiB. Passaram também a
verificação de tipos do motor e o ESLint dos arquivos alterados.

## Tempo e caixa

Um dia com deslocamento e três escolhas fechou em 86.400 segundos.
A atenção em encontros sobrepõe a estadia. Ela não aumenta o tempo ocupado.

| Origem | Segundos |
| --- | ---: |
| Presença inicial | 21.600 |
| Visita prévia | 1.800 |
| Trânsito | 600 |
| Jornada | 7.200 |
| Refeição | 1.800 |
| Lazer | 3.600 |
| Tempo livre | 49.800 |

A conta da família começou com 20, recebeu 9 da contratante no segundo
36.000 e gastou 3 no segundo 37.800. Terminou com 26. A contraparte passou
de 130 a 124. As duas contas conservaram o total de 150.
Com o salário marcado para 86.400, o saldo no início da refeição continuava
20. O motor recusou um gasto de 23. O teste inicial expôs a liquidação
antecipada da meia-noite e motivou a separação de competência e caixa.
Uma operação já liquidada falhou como `DUPLICATE_OPERATION`. Uma tentativa
de jornada sobreposta gerou `AGENDA_CONFLICT` e permaneceu sem pagamento.

## Liquidação no limite do dia

No ensaio da fronteira temporal de E1, a família gastou o caixa disponível
e manteve uma obrigação aberta de 7. O mesmo turno gerou 9 nos dois casos.
A única diferença no pedido da rotina foi o instante de pagamento.

| Salário | Caixa antes da cobrança em 1.295.999 | Recibo da cobrança | Caixa depois | Pendência |
| --- | ---: | --- | ---: | ---: |
| 1.295.999 | 9 | `APPLIED` | 2 | 0 |
| 1.296.000 | 0 | `REFUSED` | 0 | 9 |

No segundo ramo, a abertura seguinte recebeu 9 uma vez e registrou zero
de remuneração gerada naquele dia. Uma nova tentativa de pagamento deixou
2 e preservou o recibo anterior. Reapresentar a mesma operação devolveu
`DUPLICATE_OPERATION`. Mudar o valor da pendência, reapresentar uma jornada
paga sob outro id ou retirar a estadia de origem resultou em
`INVALID_PENDING`. O teste usa o empréstimo de LAR-04, cujo prazo civil
resolve em 1.296.000. A tentativa de cobrança ocorre um segundo antes
desse prazo. O ensaio verifica a ordem das transferências e a preservação
da recusa. A apuração de mora contratual no primeiro mês cabe a LAR-07.

## Alternativa preterida

Sem fadiga, a jornada marcou 19 e o descanso 5. Com fadiga 12, o descanso
marcou 17 e a hora extra caiu para 7. O diário conservou, junto com a escolha
de descanso de 3.600 segundos, a jornada de 7.200 segundos que renderia 9
unidades. O caixa da pessoa cansada não recebeu esse valor.

O convite sem amigo presente deixou o lazer individual como opção. Uma
atenção já comprometida impediu o novo encontro sem deixar estadia parcial.
A entrada proibida impediu a visita à praça mesmo quando a oferta era
conhecida. A remoção do conhecimento da oferta produziu o mesmo resultado
da ausência dela na solicitação. Duas estadias de lazer adjacentes deram
cobertura contínua ao convite. Dois fatos sobre o mesmo trânsito foram
recusados pela agenda antes de descontar os segundos no demonstrativo.

## Execução reproduzível

O comando `node scripts/eval/village-routines.ts` leu a entrada externa
[day.json](<../../eval/village/routines/day.json>) na fundação original.
Neste exemplo, a despesa de 3 foi de lazer. Os fatos 20 e 23 produziram as
operações 10 e 11 nos segundos 36.000 e 41.400. A jornada tomou 7.200
segundos, o lazer 3.600 e a presença inicial 21.600. Restaram 54.000
segundos livres e saldo 26. O convite 24 foi recusado por
`COMPANION_ABSENT`. O hash do dia foi `fa7b612122956c41`.

### Controle de dois blocos

A enumeração independente encontrou nove planos legais. A chave de sorteio
teve partes baixa 1 e alta 2. O sorteio individual escolheu A com um recibo
uniforme de limite 2. A média exata considera os dois primeiros ocupantes
possíveis.

| Regra ou perturbação | Resultado |
| --- | ---: |
| Maior alívio imediato | 18 |
| Sorteio uniforme | (33 + 18) / 2 = 25,5 |
| Reserva com turno conhecido e espera aceita | 33 |
| Máximo legal | 33 |
| Máximo com bloqueio global defeituoso | 23 |
| Ocultar o turno | 18 |
| Recusar a espera | 18 |
| Elevar a urgência de B | 18 |

No plano de 33, A usou a cama primeiro e trabalhou enquanto B descansava.
Quando 0 deixou a reserva sem uso e pediu renovação com urgência maior,
o titular seguinte foi 1. Apagar a fila entre os blocos devolveu a vaga
a 0 e reproduziu o defeito de renovação.

### Disputas simétricas

Com os pedidos na ordem original e na ordem inversa, a fila produziu 100
concessões, 50 usos de cada pessoa, zero sobreposições, zero concessões
consecutivas ao mesmo titular e um único sorteio. As duas ordens deram
o mesmo hash `4c4ac4173572768f`.

## Limites e reversão

O custo monetário em pontos e a renovação do interesse são parâmetros do
ensaio. A leitura de fome e fadiga vale para o dia. A integração das
necessidades e das interrupções com o inventário fica com VID-02.
O caso não estabelece uma regra geral para uma fila aberta. A reversão
retira a API de rotinas e a avaliação sem alterar o formato anterior das
visitas, das transações ou dos livros.
