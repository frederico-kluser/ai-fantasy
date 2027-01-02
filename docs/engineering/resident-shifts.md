# VIV-03 · Trabalho na vila

## Plano de testes

A [ficha de VIV-03](<society-dag.md#viv-03>) combina a [vila parametrizada](<village-parameters.md>), os trajetos de ida e volta da [vila importada](<local-services.md>) e a [rotina de trabalho](<../evaluation/poc/FUT-04.md>). Os três controles usam a mesma vila de 100 moradores. As decisões cabem à GPU.

1. **T1** · Abrir um posto de produção em horários declarados. Conferir aptidão, fome, candidatos, presença, encontro, intervalo pago, consumo de insumos e transferência de salário. Bloquear o acesso após a candidatura. Verificar que a viagem permanece registrada, sem produção ou remuneração. Recusar entradas duplicadas, horários impossíveis e dados truncados.
2. **T2** · Encerrar o vínculo entre jornadas, conservar os direitos adquiridos e tentar nova contratação. Alterar apenas a disponibilidade da vaga. Comparar a recontratação com a busca frustrada e exigir a mesma dívida anterior nas duas continuações. Verificar que uma oferta sem material ou caixa não origina pagamento.
3. **T3** · Permutar locais, rotas, tabelas de disponibilidade, moradores, vagas e aptidões sem romper identidades. Conferir decisões, encontros, trajetos, relógio e saldos. Deslocar a chamada dentro do terceiro turno e relacionar a primeira mudança de cada jornada ao horário alterado, preservando o prefixo.

Conferir uma retomada a partir de outro domínio da mesma linha do tempo. Verificar relógio, identidade da oficina, saldos, fome, horário e estoque recebidos. Recusar troca de titular, de local, de semente, de moradia e volta no tempo.

Testar os leitores de recibos com titular, horário, viagem e encontro trocados. Vincular o plano Metal às entradas de mapa, relógio, produção, parâmetros, ocupação e jornadas. Conferir três larguras e os recibos de coleta. A [prova física](<../evaluation/poc/VIV-03.md>) inclui a revisão dos artefatos e a execução supervisionada.

## Da fundação ao primeiro emprego

O coordenador guarda a [vila do criador](<authored-village.md>) e a fundação confirmada por [CAL-01](<village-parameters.md>). A [agenda privada](<../../crates/engine/src/shifts.rs>) recebe uma tabela de disponibilidade, fome e dívida anterior por morador. Os IDs vinculam os saldos, a aptidão para produzir alimentos e os lares. Um lote e uma casa podem ter o mesmo número. A posição na lista de entrada nunca serve de identidade. Quem já ocupa um posto do criador fica fora da disputa.

O coordenador solicita ao [mapa na GPU](<../../crates/engine/src/world_map/travel.rs>) uma ida e uma volta para cada local residencial distinto. Conserva os IDs de cada percurso dirigido e seu custo estático. Um trajeto vazio cabe apenas a quem já mora no local de trabalho. Uma ida ou volta impossível interrompe a abertura da agenda. A consulta aceita até 16 locais e 32 rotas. O mapa permanece fixo durante a vida da agenda.

O [programa de jornadas](<../../kernels/src/society/shifts.rs>) processa uma oficina, uma vaga horária e 100 pessoas por chamada. A mesma oficina pode oferecer até oito períodos sucessivos de CAL-01 por dia. A ficha de cada candidato vem de seu cadastro e do fechamento anterior. Não há um campo para indicar quem deve ganhar. O coordenador pode variar o horário de chamada, a aptidão mínima, a abertura da vaga, o fim do vínculo anterior e o acesso efetivamente encontrado na porta.

1. No começo do período, a GPU verifica a oferta e a fome anterior à saída. Seguem a reserva por vínculo vigente, a aptidão, um eventual posto fixo, os insumos, o caixa e a disponibilidade para trabalhar e retornar. O recibo registra o primeiro impedimento de cada pessoa. Fechar a oferta impede a viagem.
2. Uma pessoa elegível sai de casa quando o período começa ou quando fica livre, o que ocorrer depois. Deve chegar até a chamada. Todos os candidatos passam juntos por um segundo de entrevista no pátio, fora da oficina de uma só vaga. A maior aptidão vence. O menor ID resolve empates. A ordem dos dados não decide. A GPU organiza o censo por ID.
3. Cada candidato encontra a pessoa selecionada. Ela encontra a primeira outra pessoa presente em ordem de ID. Fica registrado um encontro por participante quando há companhia. Não se presume conversa, aquisição de informação ou divulgação de qualquer registro privado.
4. Os demais voltam logo após a entrevista. Uma entrada recusada mantém o registro do deslocamento sem criar contrato ou pagamento. A pessoa admitida permanece pelo tempo de um ciclo e volta à sua residência pela rota de retorno. Apenas a admissão leva um evento ao [relógio](<../../crates/engine/src/clock.rs>), com fase de trabalho e recurso exclusivo do local. O identificador do evento nesta agenda é o segundo de fechamento do período.
5. A [liquidação de produção](<../../crates/engine/src/production.rs>) exige a concessão do relógio para o mesmo ator e intervalo. A GPU debita os insumos e o caixa, acrescenta uma porção e credita o salário. A publicação só ocorre após todas as confirmações. O encerramento de um vínculo conserva salários recebidos, dívidas anteriores, propriedades e outros postos. Sem encerramento explícito, um contrato continua reservado inclusive quando não há trabalho pago.

### Limites de tempo e de continuidade

Este perfil oferece **um ciclo por vaga**. O teto de produção contínua estimado por CAL-01 pode ser maior. O segundo de entrevista e os dois trajetos também devem caber na disponibilidade. A chamada ocorre dentro de uma hora de 3.600 segundos. O início do trabalho é o segundo seguinte e o fim precisa caber nessa hora. Por isso, um ciclo de 3.600 segundos aceito pelo catálogo de CAL-01 é inviável nesta agenda, mesmo para quem mora no local. Essa tentativa recebe `Refusal::Time`. Um morador que não consiga voltar dentro da janela recebe um impedimento individual.

A fome sobe 250 pontos por hora decorrida, com resto em unidades de 1/3.600 de ponto e teto em 10.000. Quando chegam a 1.000 pontos antes da saída, os moradores priorizam sua necessidade e deixam de se candidatar. Quem começa em zero chega ao limiar no fechamento da quarta hora. Um salário ou uma porção atribuída ao lar não prova que alguém comeu. O teste sem alimentação conserva os 100 impedimentos por fome na primeira vaga do dia seguinte.

O campo `Offer.day` é a origem absoluta do dia, em múltiplos de 86.400 segundos. Os horários usam segundos inteiros de 32 bits e cada passo avança no máximo um dia. Não se aceita uma vaga sobreposta ao corte anterior. O resultado conserva a agenda completa, inclusive as ausências. Cada novo corte mantém sua própria cópia em memória. Não há persistência automática deste histórico.

Para intercalar consumo, reparos ou mercado, o coordenador usa `Schedule::resume` com um corte confirmado, sem eventos pendentes, a oficina atual e as 100 contas e disponibilidades atualizadas. O leitor confere semente, tempo, cursor, revisão, recurso, identidade e local de moradia. O vínculo e o histórico permanecem. O coordenador deve conservar os comprovantes das outras operações e usar a mesma linha do tempo. Uma semente sozinha não autentica um ramo. A interface não resolve compras, reparos ou acordos de crédito. A dívida informada representa o saldo anterior de cada pessoa com a oficina, sem cobrança pela folha. O registro detalhado dos direitos e a reconciliação de mercado pertencem à etapa VIV-04.

## Cenários reproduzíveis

O [consumidor](<../../crates/engine/examples/check_shifts.rs>) usa uma [vila importada](<../../crates/engine/examples/check_shifts/map.rs>) com 46 vagas na casa 7, oito na casa 8 e 46 no lote 7. As casas ficam a 40 segundos da oficina na ida e 51 na volta. O lote fica a 180 e 177 segundos, respectivamente. As horas livres variam por endereço. Os oito moradores da casa 8 começam com fome. A oficina abre quatro vagas, com seis unidades de insumos, custo de duas por porção, 600 segundos por ciclo e salário de uma unidade monetária por segundo. Cada pessoa já deve três unidades à oficina.

| Controle | Primeira diferença | Efeitos que a prova exige |
| --- | --- | --- |
| Entrada permitida ou recusada | A porta depois da primeira entrevista | Os mesmos 46 candidatos comparecem. Apenas a admissão gera uma porção e paga 600. |
| Vaga mantida ou suprimida | Disponibilidade após encerrar o contrato no segundo período | Nova competição entre 46 moradores na mesma oficina e recontratação da pessoa mais apta. O saldo salarial passa de 600 a 1.200. Na outra continuação permanece em 600, sem vínculo. A dívida permanece em três. |
| Reserva mantida | O vínculo anterior continua | Uma candidatura em vez de nova concorrência. |
| Chamada cedo ou tarde | Na terceira hora, a chamada passa de 7.290 para 7.800 | Os moradores da casa 7 precisam voltar até 8.000. Os do lote só ficam livres em 7.420. Os grupos se alternam. Mudam o contratado, os 92 trajetos e os 92 encontros correspondentes. As oito ausências por fome permanecem iguais. |
| Mesmos dados em outra ordem | Nenhuma entrada de domínio muda | Coincidem o histórico completo, os titulares, os caminhos, as presenças, a remuneração, o relógio e os saldos. |

## Conferência técnica

O formato HCS1 usa o programa 21, com 1.220 palavras na entrada e 1.415 na resposta válida. Nenhum dos dois ultrapassa as 1.517 palavras reservadas. O [plano Metal](<../../scripts/metal/plans/shifts.py>) separa cada formação, rota, chamada, avanço do relógio e pagamento. Para cada largura de 64, 128 e 256 threads, há 35 chamadas de histórico, 26 chamadas individuais de sociedade e um lote de quatro recusas. Cada modo prevê 186 despachos e 195 linhas. O [leitor de coleta](<../../scripts/metal/record.py>) confere as entradas de geografia, histórico, produção, ocupação, parâmetros e jornadas, além das identidades do manifesto.

Antes da implementação, os testes detectaram a ausência da API e do programa, do plano de coleta e da fronteira de retomada. Cinco trocas de programa chegavam à leitura dos dados de medição antes de a conferência de dependências ser adicionada. O [leitor de recibos](<../../crates/engine/src/shifts/receipt.rs>) rejeita um titular trocado, uma viagem inconsistente, um encontro com alguém ausente e uma alteração indevida de salário ou dívida. A revisão também reproduziu quatro candidaturas forjadas. O leitor passou a conferir a vaga aberta, a aptidão mínima e a ausência de conflito com o vínculo reservado ou um posto fixo, sem refazer a seleção.

Duas compilações independentes no M1 produziram os mesmos bytes de LLVM, AIR e biblioteca Metal. Foram verificadas as 63 entradas e 39 armadilhas terminais. A [ponte](<../../kernels/metal/society_bridge.py>) e o [inventário](<../../kernels/metal/build.py>) fixam os identificadores aceitos. Esse resultado é a inspeção de construção. A [prova no M1](<../evaluation/poc/VIV-03.md>) confirmou os três cenários em quatro passagens. O ensaio registrou 186 despachos por passagem e o comando mais demorado no perfil de margens levou 3.532 µs.
