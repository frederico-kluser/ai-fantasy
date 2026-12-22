# Reflexão privada e ruminação na vila

PSI-08 usa apenas o voto privado de [PSI-02](<village-claims.md>), a
pressão de [PSI-03](<village-emotions.md>) e os intervalos de atividade de
[VID-02](<village-needs.md>). A lembrança de uma declaração fica separada
do recebimento de nova evidência. Nenhuma operação emite fala, cria
testemunha ou executa planejamento.

## Perfil sintético definido antes da medição

A referência é a proposta de
[R07](<../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>).
O contexto de [R06](<../studies/AI-Fantasy-Pesquisa.md#r06--quando-uma-necessidade-deve-ceder-a-outra>)
motiva registrar o custo de oportunidade por pessoa, causa e intervalo.

| Parâmetro | Regra | Hipótese e limite |
| --- | --- | --- |
| Oportunidade | Um limiar por episódio, em pontos-base vezes segundos | TEM-02, domínio `PRIVATE_SEARCH`, propósito 80, pessoa, início do episódio, proposição e posição zero. A chave é fixa e o recibo permanece no estado. |
| Limiar | Multiplicar 3.600 pela soma de 1.000 com um inteiro uniforme entre 0 e 8.999 | Controle sintético limitado. Um tema saliente pode vencer dentro de um turno de uma hora. |
| Taxa | Saliência de 0 a 10.000, mais 2.500 para pendência aberta, mais metade da pressão | Hipótese de contraste. Divisão inteira em direção a zero. Sem pressão, saliência ou pendência, a taxa é zero. |
| Retorno | Em `DAMPED`, dividir a taxa por um mais o número de retornos sem novidade. Em `RUMINATIVE`, manter o peso da pendência até descanso ou resolução | Proposta de R07. A pressão do corpo continua sob PSI-03. Um novo indício próprio pode reiniciar o contador. |
| Tempo | Cada reflexão usa 60 segundos exclusivos. Depois do fim exigir 600 segundos até o próximo início e limitar a duas reflexões por dia civil e por pessoa | Piloto de R07. O teto diário limita a contagem observada. |
| Janela | Usar apenas uma espera livre, fora de reunião, estadia agendada, trânsito e sono | O impulso durante trabalho fica pendente até haver um minuto disponível. Conservar a remuneração do trabalho já realizado. |

O relógio desconta a taxa vezes os segundos de exposição do saldo. O próximo
instante usa divisão inteira para cima. Uma leitura intermediária não
consome sorteio. Durante sono ou reflexão não há exposição adicional.
Amostramos pressão na abertura, em horas cheias e nas mudanças causais
do corpo. Estas hipóteses servem à simulação de personagens.

## Lista de testes anterior à implementação

1. Com uma pendência de arrependimento, vencer durante o trabalho. Adiar
   o uso de tempo até uma espera livre. Conferir o salário, a autoria
   privada e o custo de exatamente um minuto.
2. Comparar reflexão escolhida no instante inicial com lembrança
   espontânea da mesma hipótese. Uma consulta sem novidade pode encerrar
   sem mudança de interpretação.
3. Em cinco dias completos do calendário, ruminar dez vezes o mesmo boato
   com importância alta. Manter uma origem e o mesmo voto, sem alteração
   do arquivo, fala ou criação de relato. Conferir os intervalos, o limite
   diário e 600 segundos gastos.
4. Inverter a ordem de duas questões e repetir as escolhas no mesmo dia.
   Respeitar uma única cota por pessoa, não gastar o mesmo minuto duas
   vezes e reagendar a pendência restante.
5. Comparar salto com dois cortes de doze horas, restauração em JSON
   com saldo pendente e restauração no meio do minuto. Conferir eventos,
   recibos, próxima oportunidade, custos e hashes.
6. Recusar episódio de outra pessoa, documento malformado, troca de corpo,
   relógio retroativo e limiar adulterado. A ausência de testemunha da
   reflexão não altera o acesso de outros moradores.
7. Distinguir retorno da mesma fonte, correção privada real e perda de
   acesso à lembrança. Somente PSI-02 pode fornecer a nova versão.
8. Verificar o freio de repetição comum, o efeito da pressão e o fim do
   perfil de ruminação após sono ou resolução. Impedir agendamento em
   trânsito, durante compromisso ou em intervalo curto demais.
9. Comparar o custo e o primeiro corte divergente no cenário executável,
   separando tempo adiado de tempo efetivamente ocupado.
10. Verificar a reabertura com uma assinatura de comparação recalculada
    sobre recibos inválidos, intervalo adulterado ou uso de tempo
    incompatível com os eventos. Confrontar também o corpo em curso.
11. Atualizar a origem de uma alegação no meio de um minuto reservado.
    A primeira conclusão deve conservar a hipótese disponível no início.
    Uma nova evidência ainda sem reflexão deve começar sem repetições.
12. Rever uma fonte após retratação, conferir o intervalo mínimo através
    da meia-noite e conservar o próximo corte ao coincidir escolha e impulso.
13. Reler a mesma fonte durante uma lembrança espontânea já iniciada.
    Conservar o próximo limiar sem copiar o impulso anterior para a fila.
14. Reabrir um minuto já concluído com uma revisão que entregou o boato
    a outra pessoa e com uma correção posterior da mesma fonte. Recusar
    a primeira combinação e preservar a leitura histórica na segunda.

## Contrato de execução da versão 1

`createVillageReflections(context, raw)` recebe um plano estrito. A chave
`key` tem os inteiros `low` e `high`. O campo `style` escolhe o freio
da tabela. Cada linha de `topics` traz uma proposição de 1 a 16.777.215,
o motivo `RUMOR`, `CONCERN` ou `REGRET`, a saliência e a indicação
booleana de pendência. A abertura exige uma ou mais proposições distintas
e uma revisão com algum apoio privado em cada uma. O campo `formatVersion`
vale 1.

A lista `changes` guarda entradas pessoais datadas a partir da abertura.
O motor ordena por instante, operação e proposição. O coordenador só
fornece entradas autorizadas para a pessoa. Um pedido futuro fica na fila
até o instante correspondente. Essa fila é privada e o consumidor de uma
decisão corrente deve receber apenas as conclusões já gravadas.

| Operação | Efeito no instante indicado |
| --- | --- |
| `REFRESH` | Consultar novamente a proposição em PSI-02. Uma nova versão ou composição de origens percebidas reinicia o contador. Um eco da mesma cadeia preserva o freio. |
| `RESOLVE` | Fechar a pendência e encerrar a sustentação do perfil ruminativo. A saliência remanescente ainda permite um retorno espontâneo. |
| `CHOOSE` | Solicitar a reflexão agora. Uma escolha e um impulso simultâneos da mesma proposição geram um pedido escolhido. A cota e o intervalo mínimo continuam valendo. |

`advanceVillageReflections(saved, context, target)` recebe a continuação,
o mesmo morador no mesmo instante e o limite temporal. O contexto traz
`body` de VID-02, `emotions` de PSI-03 e somente a operação `read` de
`claims`. As duas operações públicas retornam um resultado tipado. Estado
inválido, desencontro de calendário, falta de evidência na abertura ou
erro no sorteio impedem a publicação de um passo parcial.

O avanço retorna `state`, `body` e `emotions` alinhados no instante
realmente atingido. O motor para se o corpo precisar de uma decisão.
O coordenador pode então iniciar outra atividade de VID-02 naquele mesmo
instante e reapresentar o trio para avançar. A entrada de uma avaliação
externa de PSI-03 também exige um corte nesse instante. Em horas cheias,
na entrada de uma atividade e no recebimento de avaliações, o relógio lê
a pressão pessoal. Cortes arbitrários preservam a taxa vigente.

### Ordem de um corte

1. Cobrar a exposição ou a parcela usada do minuto ativo até o corte
   real. O sono interrompe a sustentação da ruminação. Nenhum tema
   acumula exposição durante um minuto reservado.
2. Concluir o minuto que acaba neste instante. O recibo anterior acompanha
   o evento e o novo sorteio abre o episódio seguinte. A hipótese é a
   consultada no início. Uma correção durante o minuto deixa o contador
   da nova versão em zero.
3. Aplicar as entradas do instante na ordem da tabela. Quando houver
   uma janela livre, priorizar a escolha deliberada, o pedido mais antigo,
   a maior saliência e enfim o menor número de proposição. Consultar de
   novo a evidência pessoal no início da janela. Uma retratação total
   suspende o tema até nova avaliação ou escolha.
4. Publicar `nextAt` como próximo instante de verificação do relógio
   privado, sempre futuro ou nulo. Essa marca inclui pedidos, exposição,
   reavaliação da pressão, fim de reserva e liberação de cota. O limite
   efetivo de avanço também considera o término da atividade e os
   despertares do corpo.

O minuto usa o intervalo semiaberto `[from, until)` em uma espera.
Uma estadia, um trânsito, um despertar do corpo ou o fim do dia dentro
do intervalo adiam o início. Reuniões já exigem uma estadia por pessoa.
O coordenador reserva `active` até `until` ao admitir outra ação. Se
entrar em conflito antes da retomada, a continuação é recusada.

### Perspectiva, integridade e limites

Cada tema guarda a hipótese anterior, uma marca das versões e origens
percebidas, o saldo, o recibo e o pedido pendente. O número de fontes é o
número de contribuições conservadas pelo voto de PSI-02. A marca ignora
o instante da entrega e a perda gradual de força. O evento distingue
`UNCHANGED` de `RECONSIDERED` pela hipótese aceita. Apenas o arquivo
pode fornecer outra evidência. O consumidor não pode converter o evento
em novo relato, expressão pública ou intenção de falar.

O estado registra o total de segundos gastos, os eventos concluídos e
o minuto em curso. A reabertura confere esquema, hash canônico, agenda,
tempo usado, cota compartilhada, ordem e sorteios. O recibo de cada tema
usa o instante da abertura ou do último término próprio. Para cada minuto
iniciado, inclusive os já concluídos, a revisão precisa preservar a hipótese,
as fontes e o número de contribuições no início do minuto. Uma correção
posterior não reescreve esse passado. A comparação
local detecta divergências. A origem do documento e a coerência entre
arquivo, corpo, emoções e decisões exigem a revisão do coordenador.

O piloto mantém os registros em memória e percorre os temas a cada
corte e os eventos na retomada. A escala de décadas e os efeitos sobre
planos de vida ficam no [backlog](<test-backlog.md>). Consulte o
[ADR 0064](<../architecture/adr/0064-village-reflections.md>), o
[ensaio reproduzível](<../../eval/village/reflections/README.md>) e o
[relatório](<../evaluation/2026-12-22-psi-08-village-reflections.md>).
