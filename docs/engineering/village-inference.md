# Hipóteses privadas sobre outras pessoas (MEN-01)

## Lista de testes antes da implementação

1. Comparar dois mundos em que a pessoa 1 conta à pessoa 2 um segredo
   diferente. Até a primeira pista para 0, a inferência de 0 precisa
   coincidir em todos os campos, inclusive com profundidade máxima e
   diante de um diagnóstico técnico diferente.
2. Um relato de 1 contraria uma versão mais forte recebida de 2.
   Separar a suspeita de blefe de uma leitura literal. Manter idêntica
   a leitura quando o diagnóstico oculto muda de mentira para erro.
   Um relato sem informante reconhecido não autoriza atribuir uma mente.
3. Alterar um eixo por vez. A perspicácia muda a leitura de contradição,
   a inteligência limita a profundidade, a autoconfiança muda somente
   a certeza declarada. A confiança nos outros vem da formação privada
   de PSI-04 e não dá acesso a exemplos ocultos.
4. Estimar o que o relator imagina sobre o ouvinte ou sobre a origem que
   citou. Não permitir outro vínculo sem pista. Duas pessoas que mentem
   e desconfiam uma da outra encerram a volta à mesma hipótese em dúvida.
5. Disputar o orçamento entre atribuir uma crença, imaginar uma pergunta
   com duas respostas e esperar. Cobrar cada nó antes da expansão. Na
   falta de saldo ou em ciclo, descartar a alternativa incompleta e
   conservar as frequências observadas. Conferir o limite de 64 nós.
6. Validar documento, intervalos, identidade, corte e questão. Rejeitar
   consulta de diagnóstico ou plano alheio. Ler somente o índice de
   alegações do observador e preservar arquivo, histórico e sorteios.
7. Inverter pedidos independentes, reabrir o diário e repetir os casos.
   Conferir custos, primeiro instante de divergência, API pública e
   ausência de mudança por acréscimo de dados ocultos.
8. Preservar duas fontes reconhecidas citadas pelo mesmo informante.
   A pista mais forte não pode apagar a mais fraca nem emprestar sua
   certeza. Se as versões conflitarem, conservar a ambiguidade. Confirmar
   o prefixo da consulta com o arquivo completo, já incluindo a notícia
   futura. Conferir também as duas suspeitas antes do retorno em ciclo.
9. Comparar 16 e 17 blocos de relatos percebidos. A dúvida por excesso
   de fontes de PSI-02 impede atribuições sem escolher um subconjunto.
   Repetir uma trilha cíclica até gastar exatamente o orçamento de 64.

## Escopo do perfil

A função `inferVillageBeliefs` usa a formação do observador em
[PSI-04](<village-traits.md>) e apenas a leitura que lhe cabe em
[PSI-02](<village-claims.md>). O coordenador fornece as duas revisões
válidas no corte da consulta. A pessoa pode acreditar em um relato errado
e suspeitar de uma pessoa sincera. A suspeita não constitui prova de
engano. Nenhuma leitura modifica crenças, agenda, arquivo, laços ou sorteios.
A regra e os limites deste perfil são hipóteses locais do
[ADR 0066](<../architecture/adr/0066-village-inference.md>).

## Uma decisão e suas pistas

A chamada `inferVillageBeliefs({ formation, claims }, request)` recebe
a formação calculada pelo motor para o residente e o corte indicados.
De `claims` usa somente `read({ resident, proposition, at })`. A função faz
essa leitura uma vez, mesmo com várias alternativas. O diagnóstico técnico
da alegação, a intenção, a raiz real da notícia, os perfis de terceiros e
qualquer plano real ficam fora do cálculo.

O pedido v1 traz `formatVersion`, `resident`, `at`, `proposition`,
`perceptiveness`, `intelligence`, `selfConfidence`, `limit` e `requests`.
O instante é um segundo não negativo e a proposição é um inteiro positivo.
As três capacidades variam de 0 a 10.000. Cada pedido tem um `id` inteiro
não negativo e único na decisão. Os pedidos seguem a ordem crescente de
`id`. Assim, inverter as linhas de entrada preserva a prioridade. Os
caminhos `path` de uma a três pessoas começam por outra pessoa.

| Pedido | Hipótese examinada |
| --- | --- |
| `ATTRIBUTE` | O que a pessoa indicada pode acreditar sobre a questão, com aninhamento conforme o caminho. |
| `ASK` | Como o relator poderia reagir a uma pergunta. O caminho informa a hipótese necessária. O relator poderia repetir sua versão ou deixar de responder. |
| `WAIT` | Esperar, mantendo a observação inicial. Este pedido não tem caminho. |

A leitura de nível zero fica em `observed`, com a versão aceita ou nula,
a razão de PSI-02 e o número de apoios retidos por versão. A frequência
conta blocos percebidos, depois da revisão de ecos e retratações. Não
estima a chance de a versão ser verdadeira. A ordem das versões é numérica.

No nível um, o relator precisa aparecer como `reportedBy` em um relato
retido. Uma origem não identificada, sem relator reconhecido, preserva
a observação e impede a atribuição. A identificação do relator não dá
acesso à testemunha real. Declarações incompatíveis do mesmo relator
resultam em dúvida. Um relato pode valer como pista do que o relator crê
(`STATED`) ou deixar a crença dele em aberto (`POSSIBLE_BLUFF`).

No nível dois, o caminho `[1, 0]` de quem observa como pessoa 0 pergunta o
que 1 imagina que 0 acreditará (`EXPECTED_LISTENER`). O caminho `[1, 2]`
pergunta o que 1 atribui a 2 (`CITED_SOURCE`). Neste último caso é preciso
reter a citação de 2 na mesma versão. Duas fontes citadas sobre a mesma
versão conservam pesos próprios. O perfil não cria uma terceira ligação
a partir de uma única entrega. A tentativa pode revelar um ciclo ou a
ausência de pista. Um novo pedido começa com trilha vazia.

## Parâmetros e incerteza

| Eixo privado | Regra sintética |
| --- | --- |
| Inteligência | A profundidade é o quociente inteiro por 2.500, limitado a três. O nível zero só permite a observação. |
| Perspicácia | Uma versão contradita por outra aceita pode suscitar suspeita a partir de 6.000 pontos, descontado um quarto da confiança efetiva nos outros. O desconto usa o traço bipolar de PSI-04. |
| Autoconfiança | O fator de certeza é 5.000 mais a metade inteira de `selfConfidence`. Só afeta `confidence`. |
| Pista | A certeza inicial usa o apoio mais forte daquele relator multiplicado pelo fator em pontos-base. Na leitura da fonte, usa o apoio da própria citação. |
| Hipótese aninhada | Aplica 7.500 pontos-base à certeza da pista relevante. Toda divisão trunca em direção a zero. |

`queries` preserva a chave e o tipo de cada pedido, a razão de término,
o custo próprio, a marca `uncertain`, as hipóteses e as respostas imaginadas.
Uma suspeita ainda pode completar a leitura. Nesse caso a versão atribuída
ao relator é nula e há incerteza, ainda que a versão que ele declarou seja
conhecida. Uma leitura literal pode estar errada. O indicador de certeza
não mede a taxa de acerto. Uma leitura incompleta também indica incerteza
e retorna sem hipóteses nem respostas, com a observação inicial disponível.

## Limites, recusas e recomposição

O orçamento e a quantidade de pedidos variam entre 1 e 64, seguindo o
ensaio de [R08](<../studies/AI-Fantasy-Pesquisa.md#r08--até-onde-planejar-e-como-uma-técnica-se-espalha>).
A raiz ocupa um nó. Cada passo mental custa um nó, mesmo em ciclo ou
sem pista. Imaginar uma ação custa um nó antes de explorar suas condições.
Cada resposta custa outro nó antes de ser criada. Com uma pergunta de
nível um e orçamento de quatro nós, cabem a raiz, a ação, a consulta
mental e a primeira resposta. A segunda não cabe. O descarte dessa
alternativa apaga também a primeira resposta e mantém o gasto.

- `COMPLETE` indica uma leitura concluída.
- `DEPTH` corta a próxima consulta antes de gastar o nó.
- `BUDGET` impede expansão sem saldo.
- `CYCLE` interrompe a repetição da mesma pessoa na trilha, sempre
  sobre a mesma proposição e o mesmo instante.
- `NO_CUE` indica que falta a pista para o vínculo.
- `AMBIGUOUS` indica versões diferentes atribuíveis ao mesmo relator.

O diagnóstico `cost` contém limite, gasto, saldo e contagens de consultas
mentais, ações, respostas e pedidos descartados. O gasto total é um mais
a soma dos três tipos de expansão. Os descartes contam motivos de término
e não geram crédito. A leitura de PSI-02 tem custo próprio. Depois dela o
perfil ordena até 64 pedidos e examina até os 16 blocos de PSI-02 por
consulta ao relator, com no máximo três pessoas na trilha. Os limites
não dependem do relógio da máquina.

Um pedido inválido retorna `INVALID_INFERENCE`. O desacordo entre o
morador, a questão ou o corte das leituras resulta em `INVALID_VIEW`.
Reabra arquivo, impressões, alegações e formação da mesma revisão e
reaplique o documento. As projeções não persistem. O cálculo de utilidade,
a escolha real do ato e o planejamento de vários passos ficam para os
consumidores. Consulte o [caso](<../../eval/village/inference/README.md>)
e a [medição](<../evaluation/2026-12-22-men-01-village-inference.md>).
