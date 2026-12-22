# Produção física da vila (ECO-02)

## Lista de testes anterior à implementação

1. Colher com rendimento ruim, perder a diferença e respeitar fonte finita e estação.
2. Fechar a cadeia grão, moagem e alimento por quilo, com perdas e raízes rastreáveis.
3. Interromper após 30 dos 60 minutos. Liberar a reserva e terminar um lote com
   mais 30 minutos, sem reutilizar a etapa nem fabricar trabalho.
4. Perder parte do lote na parada, devolver o restante e rejeitar perda impossível.
5. Disputar os últimos 10 kg entre dois turnos aceitos, inverter a entrada
   e obter os mesmos recibos e o mesmo estoque, com um vencedor.
6. Respeitar o menor limite entre estoque livre, capacidade por desgaste e tempo.
   Proteger reservas anteriores e o direito de uso da máquina.
7. Recusar horas sem turno aceito, repetição do turno, recurso errado,
   estação fechada e origem ausente. Conferir a API pública.
8. Reproduzir o caso em disco e controlar a conservação contra uma saída indevida.

## Contrato de execução

A entrada de `runVillageProduction` descreve um dia civil com o inventário de ECO-01
na abertura, oportunidades de trabalho de LAR-06 e pedidos de transformação. O contexto
traz fundação, moradia e livro de abertura validados. O turno escolhido identifica
a operação, o trabalhador, o lugar e a conta contratante. O perfil só recebe ofertas
de trabalho com transferência prevista para a meia-noite seguinte. Ele conserva
as decisões e esses compromissos para ECO-03. A produção não movimenta moeda.

| Receita | Insumo por lote | Minutos por lote | Destino por lote |
| --- | --- | --- | --- |
| HARVEST | 10 kg de potencial no local | 30 | 0 a 10 kg de grão na estação e diferença perdida |
| MILL | 10 kg de grão | 60 | 8 kg de farinha, 1 kg de farelo e 1 kg de perda |
| BAKE | 8 kg de farinha | 30 | 7 kg de alimento e 1 kg de perda |

Os parâmetros são sintéticos. A fonte natural tem conta, local, saldo finito,
rendimento inteiro e janela de colheita. Cada máquina perde mil pontos de condição
por lote completo. A capacidade mecânica é a condição dividida por mil, truncada.
A capacidade da colheita é o potencial livre em lotes. Em cada fechamento conta
o mínimo entre lotes cobertos pelo insumo reservado, pelo trabalho efetivo em
minutos inteiros e pela capacidade. A interrupção delimita o intervalo efetivo.

A ordem dos fatos é temporal. Liberações precedem inícios no mesmo segundo.
A disputa simultânea usa sorteio endereçado de TEM-02 e registra o recibo.
A jornada de cada pessoa passa pela agenda comum da vila. A reserva do insumo
físico respeita o saldo livre do livro e a quantidade livre naquele lote.
Ao encerrar, a baixa do livro retira apenas o insumo transformado e o descarte
declarado. Os créditos registram os produtos. O diário distingue o insumo
transformado da perda física da receita e do descarte na parada.

Um saldo de trabalho incompleto acompanha a combinação de trabalhador,
receita, material e ferramenta. Reabrir exige apontar a etapa anterior,
dispor de novo turno, capacidade e reservar o mesmo insumo novamente.
Uma etapa só cede o saldo uma vez. Se o insumo em elaboração se perde na parada,
o diário registra a perda declarada e a inutilização do tempo incompleto.
O resultado é uma projeção reproduzível a partir da abertura e das oportunidades.

## Controles adicionais da revisão

1. Tentar utilizar como turno o fato 7 da criação de um residente.
   A identidade do trabalho deve ficar livre de colisões com a fundação,
   a moradia e o inventário.
2. Fazer vencer o grão no instante da baixa. Assim como no reparo de ECO-01,
   exigir validade no fechamento para que a farinha nasça aproveitável.
3. Tentar moer durante uma hora com apenas nove quilos livres.
   O insumo reservado por outro processo permanece indisponível.

## Dados externos e ordem da execução

`PRODUCTION_FORMAT_VERSION = 1` identifica o documento e a tabela de receitas.
A entrada estrita aceita o catálogo e o inventário de ECO-01 em `inventory`,
quatro recursos distintos em quilogramas em `resources`, a fonte em `source`,
a chave de TEM-02 em `drawKey`, jornadas em `routines` e os pedidos em
`orders`. O [caso de oficina](<../../eval/village/economy/production.json>)
mostra todos os campos obrigatórios. Os identificadores e quantidades usam
o perfil de inteiros sem sinal de 32 bits. Os fatos do inventário precisam
ser efetivos até a abertura do dia. A projeção não intercala alterações
patrimoniais externas durante a produção.

Cada residente comparece uma vez. A ordem canônica por residente serve para
montar a agenda compartilhada. LAR-06 escolhe apenas os turnos conhecidos
que respeitam local, horário e capacidade. A chave `work` corresponde a
um desses turnos, o ID de saída `output` precisa ser inédito e a moagem
também reserva o ID seguinte para o farelo. `requested` é o pedido em kg.
A colheita usa a fonte comum. As outras receitas indicam `lot` e `tool`.
O trabalhador precisa ter custódia ou cessão de uso da máquina durante
todo o intervalo. O lote pertence ao contratante e precisa estar conservado e válido
naquele local no fechamento. Uma raiz nova herda a conservação, a qualidade
e a validade do material transformado. O grão colhido entra com conservação
e qualidade plenas e sem vencimento neste perfil.

Fatos do mesmo início, conta e receita formam um grupo. A ordem inicial
por fato alimenta uma permutação Fisher–Yates com endereços `TIE_BREAK`,
propósito 58, entidade da conta, segundo inicial e causa 1, 2 ou 3 para
colher, moer ou preparar alimento. Cada passo ocupa uma posição distinta.
A competição por lugar já aconteceu na agenda. A reserva pede no máximo
o estoque livre e precisa cobrir ao menos um lote. Quem obtém material
mantém a quantidade reservada até o fim efetivo de seu pedido. Mesmo
que o tempo cubra menos lotes, a sobra só retorna ao encerrar o uso.

A conta usa operações crescentes após os IDs da abertura e das propostas
de pagamento. Para um lote físico, a aquisição exige `RESERVE`. Na saída,
`RELEASE` encerra a reserva inteira. A baixa `LOSS` retira consumo e descarte
no mesmo segundo. `PRODUCTION` registra cada produto positivo. O rascunho
precisa conciliar todos os saldos físicos antes de qualquer outro início.
A fonte natural usa uma reserva física própria e entra no livro quando há
grão colhido. A quantidade disponível em `sourceRemaining` conserva a
sobra da estação.

## Verificação do diário e retomada

O campo opcional `stop` contém o segundo de parada `at` e o descarte
físico `loss`. Ao retomar, `resume` referencia o fato da etapa interrompida.
Uma recusa de recurso deixa a etapa aberta. O aceite seguinte consome
o crédito de minutos. A conta de cada registro é

```text
reserved = released + consumed + discarded
consumed = soma(outputs.amount) + waste
minutos para os lotes = minutes + carried
```

O tempo que excede os limites de estoque ou capacidade não se transfere à próxima
operação. Os segundos incompletos ficam visíveis no intervalo e são
truncados por etapa no cálculo dos minutos. Se faltar um lote livre ou capacidade,
a etapa permanece sem produto. O diário mantém as origens das
baixas físicas, IDs de operações e os créditos por recurso.
Um erro estrutural rejeita o pedido do dia inteiro. Uma recusa local consta
em `refused` e permite prosseguir com os outros pedidos. `schedules` e
`pending` descrevem a agenda do dia, inclusive quando apenas uma parte das
atividades foi encaminhada à transformação.

Para reproduzir uma interrupção, conserve a abertura, a chave, as ofertas e
o prefixo de pedidos. Acrescente o novo pedido com `resume` na mesma agenda
e compare o diário anterior. A saída não aceita progresso injetado pelo
chamador. A folha, a acumulação de vários dias e a renovação da safra
permanecem fora do alcance desta consulta.

Consulte o [resultado observado](<../evaluation/2026-12-22-eco-02-village-production.md>)
e a [decisão de produção](<../architecture/adr/0058-village-production.md>).

## Leitura da jornada por ECO-03

A chave do vínculo é `work` no diário, `chosen.eventId` na decisão pessoal
de `schedules` e `eventId` na promessa de `pending`. Em um turno de 3.600
segundos interrompido após 1.800, a agenda continua a mostrar a hora
prevista. A promessa conserva a contraparte, a conta de destino, o recurso,
a quantia e o vencimento originais. A recusa por insumo também mantém a
oferta escolhida e a promessa, com o motivo registrado em `refused`.

Só `journal` atesta a execução produtiva. Use `worker`, `account`, `place`,
`from`, `until` e `minutes` para apurar o serviço do turno. Na interrupção
houve 30 minutos. Na recusa houve zero. O campo `carried` pertence à etapa
anterior e entra uma só vez na moagem, fora das horas novas. ECO-03 deve
apurar a obrigação pelo contrato e serviço antes de qualquer pagamento.
Enviar as promessas diretamente à liquidação confundiria trabalho previsto
com serviço prestado. A produção não calcula o salário devido nem lança
recebimentos, faltas ou dívidas.

## Controles do consumidor de folha e do ensaio

- Conferir agenda de uma hora, serviço de meia hora, promessa do turno,
  saldos monetários intactos e recusa sem minutos de serviço.
- Comparar na retomada os registros e recibos da parte interrompida.
- Adicionar um quilo tanto ao livro quanto ao lote e exigir que o balanço
  independente contra a fonte ainda detecte a diferença.

Este recorte usa a checagem prévia de pagamentos de LAR-06 em cada agenda.
Essa verificação individual não garante que a oficina honrará todas as
promessas de pessoas diferentes. Uma oficina insolvente desde a abertura
e trabalho familiar sem salário exigem regras próprias em ECO-03.
