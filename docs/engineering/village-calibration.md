# CAL-02 · Calibração de uma vila com escassez

## Plano anterior ao ensaio

A pergunta deste ensaio é se uma [vila configurada](<village-parameters.md>) consegue manter trabalho, negociações e consertos durante um mês de escassez, conciliando a história de cada dia. O criador autoriza variar apenas o caixa inicial da oficina. A simulação usa a mesma revisão das regras nos três casos e não recebe ajuda durante o mês. A configuração congela após o ajuste. Uma alteração posterior exige nova revisão do plano e novas reservas de validação e confirmação.

1. **T1 · Ajuste.** Consultar a previsão da GPU antes de formar a vila. Testar dois valores de caixa, 43.200 e 1.000.000 de moedas, nessa ordem. Exigir recursos para 1.440 porções produzidas, dois exercícios e até 29 serviços, sem depender de quem aceita as vagas. Recusar o primeiro valor se a folha não cobrir a produção. Na primeira configuração admitida, avançar o mês de ajuste e aplicar todos os critérios da tabela. Se o orçamento acabar sem sucesso, encerrar sem mundo aprovado.
2. **T2 · Validação.** Manter as condições comerciais, a capacidade, os salários e o mapa nas duas sementes inéditas. A crise solicitada muda o estoque inicial de comida e a declaração correspondente no mapa. Repetir o primeiro dia da vila em crise alterando apenas essa condição. Conferir as 40 alocações que faltaram, os titulares, a comida e a exposição do alojamento. Medir o emprego e as refeições efetivamente realizados. Usar a [investigação de VIV-07](<village-diagnosis.md>) para identificar o primeiro desvio numa cópia adulterada. Conservar o original.
3. **T3 · Objetivos incompatíveis.** Em uma lista independente com o mesmo orçamento de dois valores, exigir comida para 15.000 refeições no mês, usando só o estoque inicial e a estação. Recusar as duas tentativas antes de criar a vila se os recursos físicos já forem insuficientes. Guardar a restrição encontrada, o caixa, o estoque e a capacidade da previsão. Nenhuma recusa pode ampliar as faixas ou publicar uma configuração parcial.

### Separação dos casos

| Uso | Semente | Dias | Porções iniciais | O que entra na decisão |
| --- | ---: | ---: | ---: | --- |
| Ajuste | 98631 | 30 | 100 | Aceitar ou recusar o candidato |
| Validação de rotina | 98639 | 30 | 100 | Aceite independente |
| Validação de crise | 98641 | 30 | 60 | Aceite independente e déficit obrigatório de 40 |
| Controle inicial da crise | 98641 | 1 | 100 | Somente a comparação pareada dentro da validação |
| Instalação de EXE-02 | 98711 | — | 100 | Reservada, fora deste ensaio |
| Confirmação de MVP-01 | 98713 | — | 100 | Reservada, fora deste ensaio |

Há uma vila por semente. As duas versões da mesma formação na comparação da crise não contam como duas amostras. As larguras 64, 128 e 256 e os quatro modos de execução do M1 são repetições técnicas. O plano inclui todos os casos e recusas. O [aceite do MVP](<society-dag.md#mvp-01>) continua separado.

### Condições fixas e tolerâncias

Usar o [mapa de VIV-04](<household-market.md>) com 25 lares, 100 moradores, 75 ferramentas e uma oficina. Preservar saldos dos fundadores, durações e sentidos das vias, atribuição de vagas pela GPU e disponibilidade das pessoas. A oficina recebe 4.096 insumos. A receita continua em um insumo e 60 segundos por porção, com uma moeda por segundo de trabalho. São três períodos consecutivos por dia, chamadas em 200, 60 e 60 segundos, exigência mínima de habilidade zero e 16 ciclos por contratação. Preço aprendido e crédito continuam ativos. O [perfil de OFC-03](<local-quality.md>) admite um reparo por dia após a aula. Usar as condições padrão e as três oportunidades de conversa mesmo sem público ou serviço. Confirmar as viagens livres sem indicar quem deve comprar, vender ou trabalhar.

A aprovação exige que **cada uma das três vilas de 30 dias** obedeça a todos os limites. O teste não usa médias para compensar falhas entre cenários.

| Medida | Denominador de cada vila | Condição de aceite |
| --- | --- | --- |
| Produção e folha | 90 oportunidades de turno | 90 turnos, 1.440 porções e 86.400 moedas de salário |
| Refeições realizadas | 15.000 oportunidades individuais | 950 a 1.540 na rotina, 900 a 1.500 na crise |
| Fome ao fechar | 3.000 observações de morador e dia | 2.500 a 3.000 com pelo menos 1.000 pontos |
| Compras entregues | 30 dias de mercado | Pelo menos 250 entregas |
| Serviço pago | 29 aberturas após a aula | Pelo menos dez dias com entrega, clientes de pelo menos dois lares e um retrabalho pago ligado à falha anterior |
| Informação | Todos os encontros | Pelo menos um relato recebido com origem conferida. Nenhuma evidência sem acesso |
| Contabilidade | 30 fechamentos de 100 pessoas e da estação | Diferença zero no caixa, folha, alimentos, insumos, reservas, custódia, créditos e dívidas |

As metas de atividade ficam abaixo dos resultados observados no [mercado sem oficina de consertos](<../evaluation/poc/VIV-07.md>). As faixas de refeições permitem perdas de lotes e procura insuficiente. A exigência de fome mede a persistência da escassez solicitada. Uma alta taxa de fome seria uma falha se a pergunta fosse alimentar toda a vila. Mesmo com insumos usados apenas para comida, 100 porções iniciais e 4.096 insumos são insuficientes para o objetivo de 15.000. As horas autorizadas e os ciclos diminuem ainda mais o total que a oficina pode oferecer.

Registrar por dia a renda, a atividade e o acesso ao serviço, os saldos da produção, da alimentação e do mercado, a informação e o primeiro desvio. Uma conta incompatível, perda de histórico, variação entre repetições idênticas ou interrupção de segurança impede o aceite da passagem. A identidade completa dos arquivos pertence ao recibo de qualificação. Preservar os números, a revisão, as falhas e o procedimento em Markdown após a conferência.

## Do orçamento ao primeiro emprego

O criador usa a [API de calibração](<../../crates/engine/src/parameters/calibration.rs>) em uma vila regular. O perfil admite exatamente dois valores de caixa e mantém a oficina 80. O [adaptador do ensaio](<../../crates/engine/examples/check_calibration/map.rs>) reaproveita o [mapa e os calendários dos lares](<../../crates/engine/examples/check_households/map.rs>). Não há escolha de compradores, trabalhadores, datas de negócio ou valores de uma transação.

1. `Screening::run` solicita dois recibos independentes de `Design::assess` para a meta escolhida. A GPU devolve os limites de tempo, insumos e folha de cada proposta. A estimativa não contrata trabalhadores. A conferência de recursos compara os limites financeiros e físicos com a necessidade do mês. O potencial de 180 ciclos por dia considera apenas o tempo teórico das três vagas. A jornada permite 16 ciclos por vaga, totalizando no máximo 48 por dia.
2. `Screening::attempts` contém os dois recibos na ordem autorizada, incluindo o motivo de cada recusa. A verificação confronta os campos fixos com o perfil e confere o intervalo do custo que o caixa pode pagar. Avalia primeiro o material para 1.440 porções, duas práticas e até 29 consertos. Depois avalia o caixa para as 1.440 porções. A meta de 15.000 refeições exigiria pelo menos 14.900 porções novas na vila regular. A falta de material já impede as duas propostas da lista independente.
3. `Screening::approved` devolve o primeiro contrato com recursos suficientes, ou nenhum ao esgotar a lista. É uma autorização para ensaiar. O aceite da calibração exige ainda verificar todos os meses. `Approved::values` entrega uma cópia das condições regulares. `Approved::form` recebe a semente e o mapa do caso. Só a crise explícita no mapa reduz a reserva inicial para 60 porções. O programa de formação confirma a ocupação, o déficit e a emissão de ferramentas antes de qualquer avanço.
4. Uma falha de comunicação com a GPU ou um recibo inconsistente interrompe o procedimento. A falta justificada de recursos permanece consultável na lista de tentativas. A CPU verifica formatos, orçamento e resultados dos ensaios. Geração, trabalho, aplicação de necessidades, trocas e avaliações sociais continuam nos programas de GPU.

## Um dia e dois fechamentos

[`Month::open`](<../../crates/engine/src/repair/month.rs>) recebe o mercado na formação e os termos do ensaio. A abertura exige o cadastro completo e os termos fixos. Cada chamada bem-sucedida de `advance` devolve uma nova meia-noite. São permitidos até 30 dias. Para conservar um corte anterior a uma decisão externa, o consumidor pode usar as três etapas abaixo.

1. `reserve` executa os turnos e abre as reservas. `Travel::pending` identifica o que aguarda uma resposta física. No ensaio de calibração todas as chegadas são confirmadas.
2. `settle` resolve as viagens, guarda o mercado, executa a aula ou a oportunidade de conserto e confere os saldos. Na falta de serviço, consulta a disponibilidade dos dois candidatos à mesma vaga. `Gathering::circuit` preserva as fontes e o acesso antes da primeira fala.
3. `finish` abre a primeira oportunidade de conversa nas condições recebidas e mantém as duas seguintes. O ensaio usa as três janelas regulares. A competência, o desgaste, os relatos e a confiança avançam junto com o próximo dia.

`days` preserva os recibos de alimentação. Para o índice zero, por exemplo, `food(0)` mostra o primeiro fechamento do mercado e `closed(0)` mostra a meia-noite que abre o segundo dia. Entre os dois podem mudar os saldos de cliente e prestador ou os insumos da estação. Os [balanços](<../../crates/engine/src/repair/month/accounts.rs>) discriminam essas transferências. `guild` preserva a sequência de aulas, serviços, avaliações e conversas. Esses registros são privados.

O diagnóstico `first` procura a primeira divergência em uma cópia dos dias. `witness` produz um índice HCU1 que `confirm` confronta com o histórico completo. Ao fim de um mês, são 61 cortes, incluindo a formação e os dois fechamentos diários. Esse índice serve para conferência. A continuação de uma partida exige também os dados originais e as pendências.

## Reprodução e escopo

O [consumidor de referência](<../../crates/engine/examples/check_calibration.rs>) aplica o [plano Metal](<../../scripts/metal/plans/calibration.py>) nas larguras 64, 128 e 256. Em cada largura são quatro previsões, três meses de 589 despachos cada e 38 despachos de formação e primeiro dia do controle. A comparação exige igualdade integral entre as repetições. A opção `--indicators` acrescenta as medições diárias, os totais e o controle pareado à saída de uma passagem separada. A qualificação segue os [limites do perfil](<multiplatform-qualification.md>) inclusive nessa coleta.

O [recibo de CAL-02](<../evaluation/poc/CAL-02.md>) registra as tentativas, os limites e os resultados no M1.
