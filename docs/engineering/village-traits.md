# Formação de traços durante a convivência

A PSI-04 reconstitui as tendências de uma pessoa e os traços que
persistiram depois da infância. O perfil 1 usa as sensibilidades de
[VID-04](<village-family.md>), a idade civil de [VID-01](<village-life-stages.md>),
as cópias privadas de [PSI-01](<village-episodes.md>) e a leitura emocional
de [PSI-03](<village-emotions.md>). A hipótese da vila adapta o
[modelo de personalidade](<../architecture/simulation-model.md#13-personalidade-que-muda>)
e os [sinais dos atos](<../architecture/dialogue-acts.md#10-sinais-de-traço-personalidade>).
O formato das conversas permanece inalterado.

## Lista de testes antes da implementação

1. Comparar uma experiência isolada com repetições em dois dias. Conferir
   o instante de fechamento, os exemplos usados, o limite de 500 pontos
   e a persistência depois dos 18 anos. Um intervalo longo sem exemplos
   deixa a tendência em zero.
2. Nenhuma mudança fixa após uma concentração de atos em um único dia ou
   em segundos em torno da meia-noite. Interromper a contagem quando a
   tendência recuar, trocar de sentido ou o sinal contrariar o padrão.
3. Separar irmãos com os mesmos genitores. Conservar a variação de cada
   pessoa e comparar a mesma criança com e sem ensino. Repetir o mesmo
   ambiente para duas crianças e conferir trajetórias distintas.
4. Trocar de cuidador. Apenas a pessoa reconhecida e ativa no instante da
   lição recebe peso adicional. Observar um modelo e praticar um hábito
   por canais distintos. A filiação por si só mantém as curvas em zero.
5. Recusar versão ou sinal inválido, data indisponível, pessoa alheia,
   horário fora da janela, ensino sem fonte reconhecível, canal indevido,
   repetição de um recibo ou de uma prática já contada.
6. Comparar o lote invertido com o ordenado e reconstituir um corte a
   partir de dados serializados. A leitura com PSI-03 mantém o choque
   emocional separado do traço. Recusar a mistura de pessoas ou de cortes.
7. Na revisão, conferir o exercício qualificado de número 29 e o de
   número 30 no cenário de ensino. Verificar a idade e a taxa de uma
   lição do mesmo cuidador antes e no aniversário de 18 anos.

## Projeção privada e registro de experiências

`formVillageTraits({ life, family, episodes }, document)` recebe a revisão de
vida e a família fechadas no mesmo instante. A abertura valida a coorte,
os vínculos, as variações e seus recibos com `parseVillageFamily`.
`episodes` é o índice autorizado pelo coordenador. O documento v1 tem
`formatVersion`, `resident` e `experiences`. Cada experiência traz `at`,
`alias`, `channel`, `trait` e `signal`. O sinal é uma classificação do motor
ou do cenário, de −10.000, −5.000, 5.000 ou 10.000 pontos, em um dos dez
eixos existentes. A entrada não permite atribuir um valor final ao traço.

O coordenador entrega o diário até o corte. O motor ordena as experiências
por instante e apelido, lê somente a cópia do morador naquele instante e
exige detalhe visível, importância positiva e recebimento nesse segundo.
Neste cenário, o único campo `COUNT` da cópia informa o número positivo do
exercício, único no diário da pessoa. Repetir uma notícia do mesmo exercício
não cria nova prática. Essa numeração local não fornece o id do arquivo.

| Canal | Evidência exigida | Sensibilidade |
| --- | --- | --- |
| `LESSON` | Ensino recebido por relato com informante reconhecido | Novidade |
| `MODEL` | Conduta observada por visão | Novidade |
| `HABIT` | Prática direta do próprio morador | Ritmo |
| `EXPERIENCE` | Experiência direta | Novidade |

## Calibração sintética e janela de formação

Todos os traços começam neutros. A predisposição modula apenas a taxa de
aproximação ao sinal. A taxa começa em 1.000 e soma a diferença entre a
sensibilidade e 5.000 dividida por dez. Uma lição de cuidador ativo antes
dos 18 anos soma 250. A partir dos 18 anos divide-se a taxa por dois.
O motor pondera a taxa pela importância e pela fidelidade na entrega, em
pontos-base, com truncamento inteiro. A faixa de sensibilidade vem dos
dois eixos de VID-04. Os ajustes por idade, cuidado e canal são hipóteses
do ensaio para medir respostas diferentes ao mesmo estímulo. Não estimam
efeitos clínicos, educacionais ou hereditários.

A cada experiência, a tendência percorre essa fração da distância até o
sinal. O traço efetivo soma 30% da tendência ao valor persistente e respeita
o limite de ±10.000. Só práticas na direção da tendência e com taxa positiva
contam. Abaixo de 6.000 em módulo, na inversão ou diante do sinal oposto,
a janela recomeça. O dia civil da vila substitui a fatia da conversa.
No fechamento do dia, 30 registros qualificados em pelo menos dois dias,
com 86.400 segundos ou mais entre o primeiro e o último, movem o traço
500 pontos nessa direção. A contagem recomeça após a mudança. A exigência
de tempo decorrido impede que um único encontro atravesse a meia-noite e
produza um traço em segundos.

Depois do fechamento, a tendência perde 10% do módulo por dia, no mínimo
um ponto até zerar. O mínimo elimina o resíduo de truncamento. A recuperação
não simula dias posteriores ao retorno a zero. As escolhas de limiar,
contagem, passo e peso seguem a seção 13 do modelo. Os testes mantêm a
conversa e o calendário da vila em operações separadas.

A consulta `readVillageDisposition(formation, emotions)` combina projeções
válidas do mesmo morador e instante. A pressão e as emoções passageiras
permanecem separadas dos valores efetivos. Nenhuma dessas leituras concede
a terceiros acesso ao diário, decide ações ou antecipa resultados.

## Recusas e reabertura

O documento de entrada é estrito. Uma versão, campo ou valor inválido
produz `INVALID_FORMATION`. Uma família inconsistente ou de outra revisão
produz `INVALID_CONTEXT`. A pessoa precisa existir e ter nascimento exato
ou imputado, sob pena de `UNKNOWN_RESIDENT` ou `UNVERIFIED_AGE`.
A falta da evidência privada, um canal incompatível ou uma experiência
fora do período resulta em `INVALID_EXPERIENCE`. Um exercício repetido
resulta em `DUPLICATE_EXERCISE`. Uma leitura emocional de outra pessoa ou
instante produz `INVALID_DISPOSITION`. Uma recusa preserva os dados de
entrada e não divulga o trecho inválido de outra pessoa.

Para continuar depois de uma interrupção, preserve a vida, a família,
o arquivo, as impressões e o documento de experiências da mesma revisão.
Valide os documentos e reconstrua o índice e a formação naquele corte
antes de anexar novas entradas. O valor calculado do traço é uma projeção.
Um valor externo de traço fixo não substitui o diário.

Cada eixo de `tracks` expõe o valor persistente (`fixed`), a tendência
(`tendency`), o valor efetivo (`effective`), as amostras em ordem
(`samples`), a janela pendente (`pending`) e os passos realizados
(`changes`). Os índices inclusivos `first` e `last` de uma janela começam
em zero e referem-se às amostras daquele eixo. Cada amostra identifica
o exercício, o corte e o apelido, a idade, o canal, o sinal, a fonte
reconhecida, a condição de cuidado, o peso aplicado e a tendência obtida.

O custo de ordenação cresce com o número de experiências. A consulta das
memórias de PSI-01 pode reler as cópias anteriores em cada corte. O pior
caso cresce quadraticamente no tamanho de um diário em que toda cópia
vira exercício. O histórico detalhado exige espaço linear. Consulte a
[decisão](<../architecture/adr/0059-village-traits.md>), o
[cenário](<../../eval/village/traits/README.md>) e a
[medição](<../evaluation/2026-12-22-psi-04-village-traits.md>).
