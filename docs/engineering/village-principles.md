# Convicção, ruptura e arrependimento

MEN-05 usa a [comparação privada do risco](<village-risk.md>) e a
[ficha de R07](<../studies/AI-Fantasy-Pesquisa.md#ficha-de-decisão-sob-risco-e-ruptura-de-princípio>).
O perfil 1 mantém o princípio como custo em pontos. A culpa só pode
surgir quando a pessoa tem notícia do que fez.

## Âncoras registradas antes da execução

| Parâmetro | Hipótese sintética |
| --- | --- |
| Oportunidades | As mesmas duas tarefas conhecidas, de 120 segundos e três unidades monetárias cada, e a opção de esperar. Manter a palavra vale 100 e trair o amigo vale 125 antes do custo moral. Esperar vale zero no controle. |
| Convicção | Subtrair a resistência do valor de violar depois de calcular o risco. Comparar 0, 25, 80 e 130 pontos. Variar a recompensa adicional entre 1 e 25. Preservar as recusas físicas. |
| Ameaça | A pessoa 0 recebe uma ameaça ao dependente 2, com variação de −360 pontos. O apego privado de 2.500 em PSI-05 implica uma perda de 90 ao cumprir ou esperar. Violar a palavra evitaria essa perda. |
| Diferença antes do sorteio | Com a recompensa adicional de 25 e resistência 80, −55 no controle e +35 com ameaça. Com resistência 130 sob a mesma ameaça, −15. |
| Seleção | Usar a mesma tabela inteira e o mesmo endereço de MEN-04. Comparar a massa por ato com temperatura um. A convicção é finita. Nem o incentivo nem a ameaça garantem a ruptura. |
| Culpa | A reação à ruptura percebida pelo autor usa o sinal de remorso de PSI-03. Conferir força 8.000 para uma percepção direta com essa importância. Com importância zero, nenhuma culpa. |
| Efeito duradouro | Somar à convicção um ponto por mil de culpa inicial, até o teto de 10.000. Cada causa contribui uma vez. Uma resposta à reparação não apaga o histórico. |
| Reparação | Uma iniciativa por ocorrência. Exigir iniciativa antes de resposta. Distinguir recusa, aceite, perdão, confiança e quitação. |

## Lista de testes antes da implementação

1. Variar apenas a recompensa, a convicção ou a ameaça percebida.
   Conferir as três diferenças e a curva. Verificar o ganho em cada
   alternativa antes do sorteio e as recusas sob urgência física.
2. Ocultar ou atrasar a ameaça. Exigir o mesmo painel até o recibo.
   Repetir a oferta em um segundo identificador sem dar outra chance
   à violação nem contornar a resistência.
3. Comparar, sortear e interromper antes da execução. Preservar o
   mundo e a consciência. Somente o ato escolhido e percebido pelo
   titular pode produzir remorso. Medir a culpa em PSI-03.
4. Reabrir o histórico e repetir o recibo. Impedir segunda culpa e
   segunda mudança de convicção. Verificar outra decisão após a
   ruptura e a persistência depois de perder detalhes da lembrança.
5. Oferecer reparação, ocultar a resposta e depois revelar a recusa.
   Repetir com aceite. Conservar o fato original e a mudança duradoura.
   Recusar resposta órfã, contraditória ou de outra tentativa.
6. Recusar dados incompatíveis de pessoa, instante, tarefa ou causa.
   Repetir em JSON com a mesma chave e comparar entradas, painéis,
   sorteio, reações e primeiro corte diferente.

## Revisão da primeira amostra

A primeira amostra conservava a proposta original em um arquivo que
podia omitir o aviso da ameaça. Ampliar a lista antes de repetir.
Misturar o recibo de execução de uma revisão sem o aviso com uma
proposta tomada sob ameaça deve falhar. Exigir também que um segundo
pedido não transforme uma causa já usada em outra tarefa. Inverter a
ordem física de duas notícias e conferir o identificador da lembrança
no instante da culpa.

Na revisão com duas ocasiões, verificar que uma cópia idêntica da
proposta original não bloqueia a reabertura. Uma segunda proposta
que já incorpora a convicção reforçada exige o histórico anterior no
mesmo corte. Retirar a primeira ruptura deve invalidar a segunda.

## Contrato da decisão

`assessVillagePrinciple(context, request)` compara alternativas sem
sortear. O pedido v1 inclui `principle`, o pedido `risk` de MEN-04
e os números `keep` e `violate` de duas tarefas distintas de MEN-02.
O princípio v1 identifica `resident`, `friend`, `since`, `id` e a
convicção inicial `conviction` em pontos de 0 a 10.000. Titular e
amigo são pessoas distintas. O número do princípio é positivo e
estável no histórico da pessoa. O cenário declara qual consequência
viola a palavra. O motor nunca deduz esse vínculo de texto livre.

O contexto contém as projeções de MEN-03 e de PSI-05 do mesmo corte,
o arquivo ARQ-01, as impressões de PSI-01 e, quando houver, propostas
anteriores do coordenador. As projeções e propostas são resultados
tipados do motor. Ao atravessar disco ou rede, o coordenador deve
reabri-las a partir dos pedidos, recibos e chaves registrados.
Somente o motor recebe o painel. Ele não expõe informação à outra
pessoa nem supõe conhecer a opinião dela.

O aviso pessoal representa a hipótese de perder pontos para um
dependente se o titular cumprir ou esperar. Aplicar a variação aos
ramos dessas duas alternativas e às cópias equivalentes do ato de
cumprir. Usar o peso privado do alvo e a consolidação de parcelas
de MEN-04. O aviso serve à ocasião do recebimento. Uma ameaça que
persista até outra decisão precisa de confirmação naquele corte.
O controle conserva todas as demais condições das ofertas.

A vantagem é a utilidade de violar menos a de cumprir, já incluídos
os riscos percebidos e o efeito do aviso. A diferença final é a
vantagem menos a convicção atual. Subtrair a convicção uma vez de
todo o grupo que violaria o compromisso. Não mudar as probabilidades
percebidas dos ramos. Uma tarefa ausente invalida a associação.
Alternativas indistinguíveis no mesmo grupo não podem representar
lados opostos do princípio. Uma tarefa bloqueada continua com peso
zero e o contraste se torna indisponível.

| Veredito no painel | Condição |
| --- | --- |
| `BLOCKED` | Falta acesso a pelo menos um lado da comparação. |
| `RESIST` | A diferença depois da resistência é negativa. |
| `TIED` | Os dois atos têm o mesmo valor depois da resistência. |
| `PREFER_VIOLATION` | A diferença depois da resistência é positiva. |

O veredito só compara o par. Todas as alternativas elegíveis continuam
na [seleção de MEN-04](<village-risk.md#peso-e-proposta>), inclusive
a espera. O diagnóstico conserva média, exposição, penalidade por
risco e pressão. A utilidade final e os pesos já incluem a resistência.
`proposeVillageConduct(context, request, draw)` faz o único sorteio
da ocasião no endereço de MEN-04. O campo `violates` descreve a proposta.
Uma recusa posterior do mundo continua possível.

O coordenador usa uma causa de 24 bits distinta por ocasião do mesmo
princípio. Reapresentar a mesma proposta e causa preserva o resultado.
Reusar o endereço ou alterar retrospectivamente o sentido da causa
é inválido. Nenhuma proposta de um corte posterior participa da
leitura atual.

## Recibos pessoais e histórico

`villageConscienceAt(context, principle, at)` reconstrói a visão
do autor. O contexto mínimo reúne arquivo, impressões e propostas.
O coordenador registra os acontecimentos efetivos em ARQ-01.
O perfil exige cópia direta recebida pelo próprio titular, sem
retransmissão. Os cinco campos são de histórico direto e têm como
sujeito `RESIDENT` o autor da decisão. `TERM` contém o número do
princípio. Os demais campos seguem a tabela.

| `FLAG` | Ocorrência percebida pelo titular | `COUNT` | `VALUE` | `AMOUNT` |
| --- | --- | --- | --- | --- |
| 7050 | Ameaça | Amigo | Dependente | Módulo da perda antes de ponderar, de 1 a 10.000 |
| 7051 | Violação executada | Causa da decisão | Tarefa | Amigo |
| 7052 | Reparação iniciada | Causa da decisão | Tentativa positiva | Amigo |
| 7053 | Resposta negativa recebida | Causa da decisão | Tentativa | Amigo |
| 7054 | Resposta positiva recebida | Causa da decisão | Tentativa | Amigo |

Os registros estão em ordem de recebimento, percepção, sinal, causa
e apelido local. Dois avisos conflitantes no mesmo segundo invalidam
a leitura. Uma violação exige uma proposta compatível com o titular,
o princípio, a convicção inicial, o aviso e os antecedentes de culpa.
A tarefa precisa ter sido selecionada no grupo da violação. O instante
da execução percebida precisa cair no horizonte da proposta, com
início incluído e fim excluído. Propostas idênticas repetidas contam
uma vez. Uma segunda versão incompatível invalida a reconstrução.

A marca 7051 registra que o titular percebeu responsabilidade pelo
ato. A intensidade da culpa inicial multiplica a importância pela
fidelidade daquela cópia em PSI-01, dividida por 10.000 com truncamento
em direção a zero. O apelido ARQ-01 segue a ordem de inserção. Para
enviar o sinal a PSI-03, resolver o apelido da memória na ordem de
recebimento e com a retenção que valia naquele instante. A [memória
episódica](<village-episodes.md>) pode depois perder seus detalhes.

`appraisal` contém apenas os sinais `REMORSE` positivos recebidos
no corte atual. Integrar esses sinais no lote único do segundo em
[PSI-03](<village-emotions.md>), usando o mesmo índice de episódios.
Sem sinal novo o campo é nulo. O histórico preserva a culpa inicial
e a resistência antes e depois da ruptura. PSI-03 conserva a intensidade
emocional corrente e sua recuperação. A mudança da convicção usa
a divisão inteira da culpa inicial por mil, até o teto de 10.000.

Uma tentativa exige culpa positiva por uma violação já percebida.
Só uma resposta à mesma tentativa pode encerrá-la. Repetir o mesmo
recibo não gera novo efeito. A recusa e o aceite continuam associados
à ocorrência original. A ausência de resposta permanece visível como
pendência. A pessoa ofendida conserva a decisão sobre contato, perdão
e confiança. DIL-02 tratará das consequências entre as pessoas.

O custo de reabrir cresce com o arquivo e as propostas preservadas.
O perfil reconstitui cada apelido de culpa sobre o histórico pessoal.
Esse custo ainda precisa de medição em uma campanha longa.

Consulte o [ADR 0080](<../architecture/adr/0080-village-principles.md>),
o [roteiro](<../../eval/village/principles/README.md>) e o
[relatório](<../evaluation/2026-12-22-men-05-village-principles.md>).
