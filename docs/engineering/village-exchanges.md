# DIL-01 — Entender uma conversa antes das palavras

## Lista de testes anterior à implementação

1. Reproduzir o vazamento do índice do ato e do número de ticks na
   projeção do arquivo de LAR-03. Com sussurro real, a pessoa que
   recebe `FRAGMENT` só pode ver contagem e sinal de fala. A que
   recebe `SEEN` só pode ver contagem. Testar os campos do fato, a
   cópia privada e a retransmissão da cópia após reabertura. O hash do
   arquivo persiste. A pessoa com recepção direta conserva os detalhes.
2. Sem texto, converter um pedido de 100 unidades da moeda 0 por dez
   dias. A pessoa que pede e o alvo direto entendem o mesmo objeto,
   quantidade, prazo e destinatário. Apenas quem ouve diretamente
   recebe os termos. A ação não movimenta o livro.
3. Manter seis registros ligados por identificadores diferentes para
   intenção, conteúdo, omissão, emissão, recepção e interpretação.
   Omitir uma segunda dívida. Variar só a quantidade omitida e o
   motivo privado sem alterar as leituras dos demais. Uma consulta
   sobre terceiro ou um projeto de outra pessoa não autoriza divulgar
   dados pessoais ou pontuações.
4. Observar a assinatura sem conhecer o acordo. Inverter a ordem
   das cópias lidas ou trocar a quantia privada de 100 para 900.
   A leitura parcial permanece idêntica. Uma pessoa ausente e uma
   leitura anterior à emissão não recebem nada. Conferir o tom lido
   pelo ouvinte contra o evento real do motor.
5. Distinguir uma proposta de promessa de um relato de pagamento.
   Acordo proposto, mero relato e pedido têm efeitos financeiros nulos.
   Comprovar o desembolso por lançamento de empréstimo já aplicado
   em LAR-04 e recusar operação, prazo, causa ou contrapartes diferentes.
6. Diante de uma cobrança entregue, registrar a escolha de ficar
   calado. A cobrança continua privada. Distinguir o silêncio de um
   morador do intervalo coletivo de cinco segundos sem ato. Nenhum
   deles implica aceite ou quitação.
7. Recusar versão desconhecida, chaves extras, quantia ou prazo
   inválidos, termos em ato incompatível, intenção ligada ao morador
   errado e tentativa de promover um fragmento a leitura direta.
   Recusar a espera por entrada e a decisão de outro fato.
8. Reabrir o documento v1 sobre a mesma revisão de encontro. Conferir
   os resultados integrais e os identificadores. A conversão não
   avança o relógio, o arquivo ou os sorteios, inclusive quando o
   encontro sofre interrupção posterior.

## Hipóteses do perfil 1

O motor de conversa permanece responsável pela emissão, pelo elenco,
pela percepção e pelo tom interpretado. O coordenador fornece os termos
estruturados que faltam no rótulo do ato e preserva a decisão confirmada.
Um motivo privado inclui a alternativa considerada quando foi registrado.
A omissão guarda o dado deliberadamente retido. Ambos ficam na revisão
interna. Os consumidores recebem só a leitura do próprio destinatário.

O empréstimo usa recurso, quantidade em unidades inteiras e dias civis
positivos. O vencimento de um desembolso confirmado começa à meia-noite
do dia correspondente, pela convenção de LAR-04. A declaração de que
um pagamento ocorreu continua sendo um relato até a prova financeira.
O gesto de assinar exige um ato compatível e linha de visão no instante
de emissão. Uma assinatura sozinha não concede crédito nem comprova
que as partes chegaram a um acordo.

## Operações e fronteiras

O [ADR 0076](<../architecture/adr/0076-village-exchanges.md>) introduz
três consultas públicas em [`@ai-fantasy/engine`](<../../packages/engine/src/village/exchanges.ts>).
Todas retornam `Result`. O arquivo e o rótulo da conversa mantêm o
formato anterior. Os pedidos de fora passam pelos
[esquemas estritos](<../../packages/engine/src/village/exchange-schema.ts>).

| Operação | Entrada do coordenador | Resultado |
| --- | --- | --- |
| `recordVillageExchange(context, request)` | Decisão de [LAR-03](<village-encounters.md>) e complemento semântico | Registro interno do ato, com os vínculos e as leituras |
| `readVillageExchange(exchange, { resident, at })` | Registro confirmado e leitor autorizado na revisão | Ficha da recepção ou `null` quando ausente ou posterior ao corte |
| `proveVillageLoan(context, { operationId, at })` | Registro, fundação e livro da mesma revisão | Prova do desembolso existente até o instante indicado |

O coordenador escolhe o morador e o instante a partir dos direitos de
leitura da campanha. Um personagem não escolhe uma identidade para
inspecionar outro. O contexto é interno, com saídas verificadas pelos
módulos de origem. O pedido não inclui pontuações, planos terceiros,
ouvintes escolhidos pelo usuário, texto, diagnóstico de mentira ou
resultado de sorteio. Nenhuma destas operações resolve um segundo ato.

## Complemento v1

O pedido exige `formatVersion` igual a 1, `meeting` e `archiveFact`.
Os dois identificadores precisam corresponder à decisão recém-emitida.
Os instantes são segundos inteiros do calendário. A conversão acontece
antes do primeiro tick e a ficha pode ser consultada depois da conclusão
ou interrupção da atividade. Uma espera por entrada não é uma emissão.

| Campo opcional | Condições | Destino |
| --- | --- | --- |
| `intention` | Motivo fechado e outro ato em `alternative` | Revisão privada do autor |
| `intention.project` | Projeto ativo ou adiado da [agenda de MEN-02](<village-goals.md>) no instante da emissão | Só o vínculo com o projeto |
| `intention.query` | Identificador de uma consulta de [MEN-01](<village-inference.md>) do mesmo autor e instante | Só a referência à consulta, inclusive se inconclusiva |
| `intention.charge` | Cobrança externa registrada até o corte para o autor que escolheu `STAY_SILENT` | Causa privada do silêncio |
| `omission` | Com intenção explícita, categoria `OTHER_DEBT`, `RESERVE` ou `PURPOSE` e valor ou identificador inteiro | Dado retido, invisível para ouvintes |
| `terms` | Tipo, recurso e quantidade positiva, mais dias positivos para empréstimo | Apenas a interpretação completa |
| `signed` | Gesto junto de pedido, oferta, promessa proposta ou aceite | Marca `true` só para quem viu o gesto, `null` nos outros casos |

O motivo é um de `BORROW`, `LEND`, `COLLECT`, `INFORM`, `HELP`,
`PROTECT`, `DEFER`, `REPAIR` ou `OTHER`. Um motivo sem alternativa
explícita é recusado. O coordenador garante que ela foi considerada.
A inferência e a agenda precisam corresponder ao morador que agiu,
mesmo se a hipótese dele estiver errada. Suas pontuações e respostas
imaginadas não entram no complemento. A referência ao projeto não o
conclui e a referência a uma cobrança não quita a dívida.

## Conversão e interpretação

O [conversor](<../../packages/engine/src/village/exchange-content.ts>)
retém o ato, a categoria do tópico, o objeto e os alvos. Personagens
locais viram moradores pela projeção congelada de LAR-03. Quando o
tópico é uma pessoa do elenco, a ficha traz também seu identificador
na vila. Uma pessoa fora da projeção fica sem correspondência.
Referências globais de fatos legados permanecem na revisão interna.

| Ato de origem | Sentido observado | Termos compatíveis |
| --- | --- | --- |
| `REQUEST` | Pedido | `MONEY` exige `LOAN` ou `PAYMENT`. `ITEM` exige `ITEM`. Um pedido de `PROMISE` pode ter termos. |
| `OFFER` | Oferta ou proposta de promessa, quando o objeto é `PROMISE` | Mesmas condições de recurso do pedido |
| `TELL` | Relato | Pode alegar empréstimo, pagamento ou item. A quantia declarada não comprova nem refuta o movimento. |
| `ACCEPT`, `REFUSE` | Aceite ou recusa do motor de conversa | Sem nova quantia. O vínculo e as consequências sociais permanecem no legado. |
| `STAY_SILENT` | Silêncio escolhido por um autor | Sem termos e sem resposta financeira |
| `Silence` | Intervalo sem autor | A atenção do encontro recebe o silêncio no fechamento dos cinco segundos |
| Outros atos | Ato com o rótulo original | Sem termos financeiros |

A escala v1 admite quantidades e prazos de 1 a 4.294.967.295 e
identificadores inteiros seguros não negativos. Os limites de
contratação e de calendário continuam sendo verificados por LAR-04.
O intérprete confere comando, rótulo, instante, personagens, tipos de
escuta e cópias diretas do arquivo. Recebe o tom que o motor calculou
para cada ouvinte. Uma mudança do tom lido não reescreve os termos.
O autor guarda a própria emissão. A apresentação não precisa ler a
fila de eventos de renderização para obter o significado.

### Identificadores

A chave comum é a campanha, ramo e revisão do coordenador com o par
`meeting` e `archiveFact`. Dentro desse espaço, os números 1, 2, 3 e 4
identificam intenção, conteúdo, omissão e emissão, inclusive quando
algum dado privado não existe. A emissão referencia os três primeiros
e conserva o fato legado. Em ordem crescente de morador, cada recepção
recebe o próximo número ímpar a partir de 5 e cada interpretação o
número seguinte. A recepção aponta para a emissão e o recibo original
de [ARQ-01](<village-archive.md>). O silêncio coletivo usa o próprio
fato de observação e fica sem recibo de fala. A interpretação aponta
para a recepção e para o conteúdo só quando autorizado.

### Leitura parcial

Quem ouviu diretamente recebe o conteúdo e o tom interpretado.
`FRAGMENT` e `SEEN` recebem o instante, o autor, os destinatários
do ato, a perspectiva e, quando presenciada, a assinatura. Tanto
`content` quanto `tone` ficam nulos. O gesto depende da linha de
visão e do alcance no tick da emissão. Um presente sem atenção,
quem entrou depois e quem não recebeu o ato ficam sem ficha.
O leitor não vê o identificador global da emissão, os outros
destinatários das cópias, os motivos privados ou o que foi omitido.

O perfil reutiliza a política de [PSI-01](<village-episodes.md>)
também nas projeções de `SPEECH` do arquivo. É possível consultar
um arquivo v1 antigo sem mudar sua assinatura. Como a projeção é
derivada, uma cópia em cache anterior à correção deve ser refeita
pelo leitor atualizado. A projeção do fato usa a observação própria
mais informativa até o corte. Cada cópia usa sua percepção original,
inclusive ao ser retransmitida. Uma recepção direta separada jamais
enriquece uma cópia parcial. Os termos financeiros não estão nos cinco
campos originais de LAR-03. Em particular, `AMOUNT` ali conta ticks.

## Prova financeira

O [verificador](<../../packages/engine/src/village/exchange-loan.ts>)
exige uma ordem `LOAN` aplicada no [livro](<village-ledgers.md>).
O pedido de empréstimo indica autor devedor e alvo credor. A oferta
inverte os papéis. Deve haver um único alvo com recepção direta.
A conta de cada parte pode pertencer a ela ou ao lar confirmado pela
fundação da contratação. A prova coteja o lançamento, a obrigação,
as contas, o recurso, o principal, a data, o prazo e a referência
`deadline.id` à emissão em `archiveFact`. Um pedido sem lançamento
retorna `UNPROVEN_LOAN`. Um lançamento com outro motivo, direção,
prazo ou quantia também falha.

A prova é interna ao coordenador. Ele fixa o mesmo espaço de fatos
para o livro e o arquivo e conserva a revisão na qual foi confirmado
o contrato. A vinculação do débito não demonstra autorização jurídica,
conhecimento por quem estava ausente ou pagamento posterior. A função
não cria aceite, não concede crédito e não substitui a análise financeira
de ECO-06. A interpretação de relato, inclusive com quantia correta,
permanece uma alegação.

## Retomada e erros

Guarde o complemento v1 e a decisão no mesmo corte confirmado. Na
reabertura valide os dados de origem, aplique o complemento novamente
e compare o resultado à referência mantida pelo coordenador. Uma
alteração de quantidade ainda compatível com o ato exige a comparação
externa com essa revisão. O esquema isolado não atesta autenticidade.
Uma campanha sem complemento não ganha uma quantia presumida.

Um documento incompatível recebe `INVALID_EXCHANGE`. Inconsistência
do comando, evento ou cópia dá `INVALID_EMISSION`. Um vínculo privado
sem origem adequada dá `INVALID_INTENT`. Uma consulta inválida recebe
`INVALID_VIEW`. Falha de comprovação financeira dá `UNPROVEN_LOAN`.
A abertura fica intacta em todos os casos. Repita o
[ensaio](<../../eval/village/exchanges/README.md>) e compare a
[medição](<../evaluation/2026-12-22-dil-01-village-exchanges.md>).
