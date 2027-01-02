# Qualidade e reputação dos reparos · OFC-03

## Plano anterior à implementação

Repetir a [formação do mercado](<household-market.md>) e a [aula de reparo](<local-repair.md>) com a mesma semente, os mesmos trajetos e os mesmos turnos de produção. Abrir uma vaga de reparo por dia. A pessoa que usa a ferramenta por mais tempo tem prioridade. O comprador recebe as ofertas disponíveis e escolhe na GPU. O jogo não identifica o vencedor nem a testemunha.

1. **T1 · Escolha.** Na segunda abertura comercial, comparar a oferta mais barata do iniciante e a do prestador com uma entrega. Variar separadamente o limite de gasto, a espera anunciada e a informação disponível ao cliente. Registrar preço, tempo, evidência conhecida, expectativa anterior ao trabalho, decisão ou motivo da recusa. Conferir que um serviço recusado não movimenta dinheiro, material ou competência.
2. **T2 · Resultado.** Partir da mesma vila e isolar a precisão obtida na prática e a qualidade do insumo, uma alteração por controle. Fixar a cotação e a informação anterior. Conferir a qualidade efetiva, a avaliação do cliente, o tempo gasto e a baixa de material, acompanhando o uso produtivo até a falha e a cobrança do novo trabalho. Conservar a referência ao primeiro conserto mesmo quando a falha ocorre dias depois.
3. **T3 · Origem.** Partir da primeira entrega, comparar testemunha, ouvinte e morador sem acesso. Repetir fechando apenas a oportunidade de falar. Exigir a mesma entrega e a mesma informação até a primeira diferença. Conferir a versão inicial, a correção e o vínculo com a origem. No próximo atendimento, comparar a escolha de quem ouviu a notícia com a decisão da mesma pessoa que não a recebeu. Excluir uma segunda fonte para o mesmo fato.

Testar primeiro a ausência da API, do programa HCS1 e da identificação do consumidor na prova. Usar quadros gravados para recusar referências ou valores adulterados. Conferir que o perfil anterior de duas vagas continua disponível. Repetir o ensaio supervisionado no M1 nas larguras 64, 128 e 256, em execução comum, validação de shaders, balanço de recursos e medição de margens.

## Um horário de serviço

A [coordenação da qualidade](<../../crates/engine/src/repair/quality.rs>) conserva a formação, o mercado dos lares, a seleção dos dois aprendizes e os livros de [prática](<repair-practice.md>). O coordenador confiável escolhe o perfil no primeiro dia. Não pode trocar de perfil com a fila em andamento.

- `Guild::reserve` abre o mercado de alimento do dia, com os mesmos bilhetes e a mesma possibilidade de impedimento físico de [VIV-04](<household-market.md>).
- `Counter::close_quality` confirma a resposta à viagem, registra o trabalho e o uso de ferramentas e resolve uma vaga de serviço. No primeiro dia a oficina ensina os dois moradores. Nos demais, a GPU faz a inspeção após os turnos de alimento e considera até duas propostas para um posto de trabalho. O fechamento anterior permanece intacto em caso de erro.
- `Guild::inspections` guarda a série das condições, da escolha, do serviço e das falhas por dia, inclusive dias sem atendimento. `Guild::history` conserva também as necessidades, os pagamentos e os comprovantes de prática. A próxima abertura usa o mercado já atualizado da mesma `Guild`. O diário de alimento mostra a situação antes da oficina.
- `Guild::opinion` é uma consulta do coordenador à última avaliação conhecida por um único morador sobre um prestador. O cliente do jogo não recebe a lista de posições na fila, o caixa de terceiros, as opiniões privadas ou os dados de precisão do profissional.

As [regras de qualidade na GPU](<../../kernels/src/society/quality.rs>) recebem quatro condições comuns aos participantes. Os controles do ensaio permitem variar uma condição mantendo as outras constantes.

| Condição | Unidade e faixa | Referência | Quando afeta a partida |
| --- | --- | ---: | --- |
| `training` | 0 a 10.000 pontos | 8.000 | Retorno dos dois exercícios da aula |
| `material` | 0 a 10.000 pontos | 5.000 | Qualidade de uma unidade de insumo usada no trabalho |
| `budget` | 0 a 100.000 moedas | 100.000 | Teto individual, sempre limitado pelo saldo real |
| `wait` | 0 a 600 segundos | 0 | Atraso adicional para quem já concluiu algum serviço pago |

## O que o cliente sabe antes de pagar

O primeiro pedido nasce do desgaste e do uso de [OFC-02](<local-repair.md>). Após o conserto, vale a vida útil da última entrega. A prioridade entre os presentes é o maior tempo de uso acumulado desde a emissão da ferramenta ou o último conserto. Em empate, vale o menor identificador do censo. Os dois prestadores não concorrem por essa vaga como clientes. A janela vai de 6h a 6h45. O trajeto pode tomar até 900 segundos por trecho. O trabalho começa às 6h15 mais a espera anunciada, dura 300 segundos e termina a tempo da volta. O limite de caixa ou a falta de material pode deixar o pedido sem atendimento.

Um prestador sem entregas comerciais pede seis moedas. Quem já entregou pelo menos uma pede sete. A contagem de serviços anteriores pertence ao registro de auditoria. O cliente dispõe do preço e da espera anunciados e da confiança que adquiriu. Começa com expectativa de 4.800 pontos, soma o efeito da informação local e limita o resultado ao intervalo de 0 a 10.000. Entre as propostas acessíveis e pagáveis, vence o menor custo percebido, calculado como `100 × preço + 4 × espera em segundos − confiança`. Em empate, prevalece a ordem dos prestadores. O preço só muda de mãos após a confirmação da entrega.

## Da entrega à falha

A precisão vem do recibo de execução do aprendiz. O treinamento inicial e a prática posterior alteram sua destreza. O material só entra na avaliação do resultado. O programa soma a qualidade do insumo e a metade inteira da precisão, com teto de 10.000 pontos. O cliente observa integralmente esse valor. A vida útil em segundos produtivos é a parte inteira da qualidade dividida por três, com mínimo de um segundo. Uma demora em casa não consome essa vida útil.

O primeiro exame após atingir o limite registra a falha. A exposição medida pode ultrapassar o limite porque a inspeção ocorre após os turnos, sem interromper um lote de comida. A origem traz o dia, o número da entrega, o titular da ferramenta e o prestador anterior. Se a pessoa precisar aguardar outro dia, o diário mantém a primeira detecção. O novo serviço debita o novo preço e outra unidade de insumo, mesmo se mudar o prestador. A simulação ainda admite produção manual e não estima perda de produtividade durante a falha.

## Leitura dos registros

O cálculo de OFC-02 fornece o ensino, as viagens elegíveis e o uso. Seus dois postos comerciais ficam fechados neste perfil. `Round::policy` e `Round::offers` descrevem esses postos. Para observar as propostas da vaga única de OFC-03, ler `Inspection::choice` e os seus dois `Bid`. O livro da jornada conserva `Round::usage`, `Round::demand` e `Round::deliveries` com a inspeção e a entrega deste perfil.

## Como o relato influencia a nova contratação

A [integração com o pátio](<../../crates/engine/src/repair/quality/conversation.rs>) lê `Work` e a entrega correspondente. O coordenador chama `Guild::conversation` após o fechamento. Usa `Assessment::step` nas três oportunidades de fala e aplica `Guild::with_assessment` no mesmo corte. Um calendário com notícias precisa executar esse ciclo inclusive se a primeira oportunidade estiver fechada. A aula e uma vaga sem atendimento não geram um fato comercial. A API permite examinar separadamente o desgaste sem iniciar as conversas.

O [circuito de VIV-05](<local-bulletins.md>) escolhe a testemunha e conserva a ligação do relato com a entrega. Quem ouviu apenas a primeira versão compara a qualidade com a referência de 5.000 pontos. A testemunha e quem recebeu a correção conhecem a expectativa original. A confiança usa a diferença ponderada pela força da evidência recebida, com truncamento em direção a zero. Cada morador guarda a última avaliação conhecida daquele prestador. Repetir a mesma fala não cria outra fonte. Quem não recebeu informação sobre o fato conserva a opinião que já tinha.

O coordenador registra os três turnos, inclusive o silêncio, em `Guild::conversations`. Associa cada atualização ao titular, ao prestador, ao dia e ao número do serviço, ao observador original, ao tipo de versão, ao comprovante local e ao momento. Uma conversa incompleta, repetida ou incompatível com o estado anterior é recusada. A próxima comparação da oficina usa o efeito pessoal de confiança. O limite de uma proposta indicativa no pátio e o preço efetivamente transferido são dados distintos.

## Verificação e limites

O programa 26 de HCS1 usa 1.512 palavras de entrada e 427 de saída na escolha. A avaliação de uma entrega consome dez palavras e devolve treze. Os controles de transporte exigem os mesmos titulares, instantes, insumos e transferências. O [plano Metal](<../../scripts/metal/plans/quality.py>) e o [consumidor](<../../crates/engine/examples/check_quality.rs>) comparam três histórias de uso e repetem a decisão com orçamento, espera ou comunicação alterados. A opção `--indicators` acrescenta as medidas numéricas em execução separada sob a mesma supervisão.

A primeira revisão offline gerou uma função LLVM extra na comparação das propostas. A segunda conservou apenas a entrada autorizada. O montador de AIR recusou duas anotações de faixa sobre o mínimo de inteiros sem sinal. A [ponte Metal](<../../kernels/metal/bridge.py>) elimina apenas a dica de resultado de 0 a 10.000 da operação `llvm.umin.i32` deste programa. O cálculo e os dois operandos permanecem. Os testes cobrem a dica em outro programa, argumentos e faixas diferentes. Duas compilações independentes no M1 produziram os mesmos bytes após essa correção. A revisão de 59 interrupções terminais precedeu a fixação das identidades.

O cenário limita a reputação à última evidência conhecida por par de morador e prestador. Um pagamento anterior basta para mudar o preço anunciado. A prova mede a decisão sob essas regras e não estima a frequência de boas recomendações em outras populações. O [recibo de OFC-03](<../evaluation/poc/OFC-03.md>) reúne as quatro passagens do M1 e os controles de preço, uso, retrabalho e confiança.

### Como ler os indicadores

O consumidor acrescenta nove linhas CSV por largura com os campos iniciais `indicator`, largura, grupo e controle. Os campos seguintes são inteiros, sem identificadores pessoais.

| Grupo | Controles | Campos na ordem da emissão |
| --- | --- | --- |
| `service` | `material`, `training`, `reference` | Retorno da aula, insumo, precisão, expectativa, qualidade, observação, limite de uso, uso na detecção, dia da detecção, preço original, preço do retrabalho e duração |
| `choice` | `informed`, `capped`, `delayed`, `empty`, `silent` | Teto efetivo, preço, espera, confiança, expectativa e custo percebido de quem já prestou o serviço, os mesmos cinco valores do iniciante e escolha final |
| `trust` | `hearing` | Efeito na testemunha, no ouvinte antes e depois do relato, após a correção e no silêncio, em quem ficou fora de alcance, os dois pesos e o efeito na primeira testemunha ao receber uma nova notícia |

Na escolha final, zero representa a ausência de contratação, um identifica o prestador com uma entrega anterior e dois identifica o iniciante. Os tempos de uso e de espera são medidos em segundos e os preços em moedas inteiras. As três larguras repetem os mesmos controles.
