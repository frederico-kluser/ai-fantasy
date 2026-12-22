# Emoções e estresse entre atividades na vila

PSI-03 usa o calendário de [VID-02](<village-needs.md>) e as percepções
privadas de [PSI-01](<village-episodes.md>). O perfil sintético 1 segue o
controle de [R07](<../studies/AI-Fantasy-Pesquisa.md>). As regras antigas
da conversa mantêm o passo de cinco segundos e o protocolo das gravações.

## Entradas, projeções e autoria

`createVillageEmotions(needs, opening)` abre a continuação de um morador
no instante de vida de VID-02. O documento v1 tem `formatVersion` e
`baselines`, com até dez bases de 0 a 3.000 pontos do catálogo da
[conversa](<../architecture/simulation-model.md#52-emoções>). Bases
omitidas valem zero. A pressão inicia em zero.

`advanceVillageEmotions(state, needs, batch?)` consome o intervalo
efetivamente percorrido por esse corpo, incluindo o trecho já cumprido de
uma atividade em curso. O módulo lê a história e o relógio. Ao trocar de
cena, o coordenador conserva o mesmo estado de VID-02, seus déficits e
restos, e a continuação emocional. Uma pausa ou leitura não altera a origem
de uma curva. Um recuo do relógio ou uma lacuna no intervalo impede a
publicação do estado.

Uma causa nova exige um lote no instante de recebimento. O lote traz
`episodes`, o índice de PSI-01 do coordenador, e `document`, que contém
`formatVersion: 1`, `resident`, `at` e `appraisals`. Cada item usa o
`alias` daquela leitura, um `signal` fechado e um `baselineShift` opcional
entre −3.000 e 3.000 para a mesma emoção. Os sinais são avaliações
tipadas do motor sobre percepções existentes. O coordenador consulta apenas
as cópias detalhadas recebidas por essa pessoa nesse instante. O informante
é a pessoa da causa se a cópia permite reconhecê-lo. Caso contrário o
vínculo é apenas com a situação. O apelido só vale no corte da percepção.

`readVillageEmotions(state)` devolve o estado privado para os consumidores.
O coordenador libera `observeVillageTension(state)` apenas após comprovar
oportunidade de observação. A pista tem apenas o campo `tension`. O vínculo
com a pessoa, o recibo, o instante da causa, o nome e a intensidade da
emoção ficam privados. As regras de escolha e previsão cabem aos consumidores.

## Acúmulo e recuperação

A força de um sinal é o produto da importância pela fidelidade do
episódio, truncado em pontos-base. Uma linha contribui uma vez. As mudanças
de nível e de base de cada emoção são somadas antes de limitar o resultado.
Os sinais do mesmo instante entram em um único lote, ordenado por apelido.
Saturar a escala não desloca a origem se o nível e a base permanecerem
iguais. Uma alteração de base preserva o nível atual e muda o destino
da recuperação. Cada origem registra instante, nível, base, idade efetiva
e causas privadas da última mudança.

| Sinal | Efeito imediato | Efeito na pressão |
| --- | --- | --- |
| `THREAT`, `OFFENSE`, `LOSS` | Aumentam medo, raiva ou tristeza | Metade da força |
| `REVULSION`, `EXPOSURE`, `REMORSE`, `EXCLUSION` | Aumentam nojo, vergonha, culpa ou ciúme | Metade da força |
| `SAFETY`, `REPAIR` | Reduzem medo ou raiva | Reduzem metade da força |
| `GAIN` | Aumenta alegria | Reduz metade da força |
| `SURPRISE`, `IDLE` | Aumentam surpresa ou tédio | Zero |

Os níveis ficam entre 0 e 10.000. A pressão acumula metade de cada força
com truncamento em direção a zero e tem meia-vida de 24 horas. A partir de
7.500 há sobrecarga, com pista `MARKED`. Abaixo disso, pressão a partir de
3.000 ou emoção negativa a partir de 5.000 produz `TENSE`. Nos demais casos
a pista é `NONE`. Alegria, surpresa e tédio não contam como tensão.

A velocidade da recuperação usa unidades inteiras de meio segundo efetivo.
Cada segundo real contribui 1 em trabalho, 2 em espera, alimentação, água
ou higiene, 3 em lazer e 4 em sono. O valor planejado do sono interrompido
nunca entra na conta. A surpresa tem meia-vida de 15 minutos, o tédio de
2 horas e as demais emoções de 6 horas efetivas. A escala segue o exemplo de
R07, com hipóteses de teste para atividade e pressão. São parâmetros
sintéticos para medir persistência e recuperação.

Cada meia-vida é dividida em oito segmentos iguais. Os fatores congelados
nas nove fronteiras são 10.000, 9.170, 8.409, 7.711, 7.071, 6.484, 5.946,
5.453 e 5.000. Interpolamos entre duas fronteiras vizinhas e dividimos por
dois a cada meia-vida completa. A única truncagem do desvio ocorre ao ler
ou aplicar um novo lote causal. Após 14 meias-vidas, até o desvio máximo
fica abaixo de um ponto. A idade acumulada satura no limite da curva.

## Controle diário separado

`advanceVillageJusticeControl(control, seconds)` usa um documento v1
com `deficit` e `remainderSeconds`. Cada dia inteiro reduz o déficit em
10% com truncamento da redução. A fração diária passa à próxima janela.
Para reproduzir as gravações legadas, o ensaio usa `endSlice` e `createSlice`
reais. O legado conta os dias inteiros de cada intervalo separadamente.

## Lista de testes anterior à implementação

1. Com base 1.000 e medo 9.000 antes de dormir, chegar a 5.000 após três
   horas de sono ou seis de espera, e a 3.000 após doze de espera.
2. Comparar o salto completo a cortes irregulares, restauração por JSON,
   pausa e troca de atividade. Conferir o mesmo corpo e os mesmos restos.
3. Em um conflito entre três pessoas, vincular a raiva apenas à fonte
   reconhecida. A pista de tensão omite a lembrança, a identidade e o nível.
4. Receber uma segunda ofensa durante a recuperação, reancorar somente as
   curvas afetadas, atingir sobrecarga e voltar abaixo do limiar. Um sinal
   sem mudança efetiva preserva a origem.
5. Conferir um lote simultâneo em ordem inversa, a saturação, a recuperação
   abaixo da base e a mudança de base. Recusar a duplicação de um recibo.
6. Recusar o uso de uma percepção alheia ou de outro corte, formatos
   desconhecidos, datas retroativas e estados adulterados.
7. Separar o controle de justiça. De 1.000, obter 900 em 24 horas tanto
   no avanço completo como em duas etapas de 12. Repetir no legado e
   conservar 900 e 1.000 respectivamente.
8. Rejeitar uma idade efetiva inferior ao mínimo possível para o tempo
   decorrido. Conferir o limite das curvas após 14 dias e verificar o
   prefixo ao reconstituir o corpo pelas entradas antes de retomar o sono.
9. Reabrir uma ameaça com o mesmo recibo no medo e na pressão. Recusar
   a troca do sinal ou da pessoa em apenas uma curva e o uso do mesmo
   recibo para explicar simultaneamente medo e raiva.

## Falhas e limites

Uma abertura ou continuação inválida devolve `INVALID_EMOTION_STATE`.
O verificador confere os intervalos de idade compatíveis com as velocidades
do perfil, as referências ordenadas e a coerência entre o sinal e a curva.
Na restauração, cada par `(changedAt, alias)` identifica um recibo do
morador naquele corte. Sempre que o par aparecer em mais de uma
curva, incluindo a pressão, o sinal e a identidade do informante devem
coincidir, inclusive quando a fonte é desconhecida (`person: null`).
O corpo deve vir da revisão correspondente de VID-02. O motor devolve
`INVALID_CALENDAR` diante de troca de morador, tempo retroativo ou lacuna.
O formato, a posse da percepção, o detalhe disponível, o instante e a
unicidade do lote são condições de entrada. A recusa devolve
`INVALID_APPRAISAL`. O controle diário reserva `INVALID_JUSTICE_CONTROL`
para o formato incorreto, resto fora de um dia ou duração inválida.

Uma causa arquivada explica a mudança original. Para usar essa lembrança
em outro instante, o consumidor precisa verificar o que permanece acessível
na projeção de PSI-01. A leitura de tensão não concede acesso ao histórico.
O avanço percorre o histórico de trás para frente, somente entre o instante
do corpo e o último corte emocional. O custo da integração é proporcional
à quantidade de atividades nesse intervalo, sem copiar a agenda antiga.
O estado emocional guarda um conjunto fixo de curvas e as causas do último
lote efetivo de cada uma. A avaliação de um lote lê as entradas da pessoa
no corte, ordena os sinais e atualiza as dez emoções e a pressão. Não
simula os passos de cinco segundos de uma campanha inteira.

A [reflexão privada](<village-reflections.md>) amostra a pressão do
próprio morador para agendar lembranças. Recuperação e expressão
permanecem sob responsabilidade de PSI-03.

A restauração verifica a estrutura e a faixa dos estados. Cabe ao
coordenador confrontar os hashes da revisão e reconstruir o corpo com as
entradas de VID-02. O perfil atual não constitui um manifesto de campanha.
Consulte a [decisão](<../architecture/adr/0057-village-emotions.md>), o
[cenário](<../../eval/village/emotions/README.md>) e o
[relatório](<../evaluation/2026-12-22-psi-03-village-emotions.md>).
