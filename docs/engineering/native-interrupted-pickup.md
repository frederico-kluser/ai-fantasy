# VIV-01 · Retirada interrompida no dia 15

O [critério de VIV-01](<society-dag.md#viv-01>) parte da [continuação B](<native-futures.md>) de [FUT-16](<../evaluation/poc/FUT-16.md>). A vila tem 100 moradores, semente 91 e oito filas. Ana mantém o emprego. No dia 15 ela reserva uma porção e paga três unidades ao vendedor. A viagem começa no segundo 1.296.400. O ensaio usa as mesmas regras de formação, negociação, compra e caminhada na GPU.

## Plano de testes

1. **T1.** Salvar o censo, os comprovantes privados, os preços e a caminhada antes da chegada. Exigir relógio em 1.296.407 e retirada pendente. Abrir dois filhos da mesma origem paga e trancar a porta do balcão apenas no segundo 1.296.408 do segundo filho. Conferir quando a retirada diverge, em qual conta está o dinheiro, quem detém a porção e como mudam a fome e a ação seguinte em 1.296.409. Manter a origem inalterada.
2. **T2.** Abrir a pausa em outro processo. Revalidar o vínculo entre as seções e a origem na GPU. Conferir a chegada em cada filho, repetir a resposta, tentar uma resposta conflitante e a chave irmã. Exigir recibo único, recusa atômica e um único consumo ou reagendamento. Comparar os arquivos dos dois filhos com a execução direta e entre larguras. Em testes de CPU, conferir o transporte privado, rejeitar seções trocadas, truncadas, excessivas ou com sobra e verificar as chaves das respostas.
3. **T3.** Integrar a pendência e as alterações do livro à evolução diária. Avançar os dois ramos até o dia 30 e comparar a execução direta e a retomada em cada um, inclusive os moradores fora de cena. Identificar persistência ou convergência dos efeitos.

## Protocolo do consumidor

O modo `check_futures WORKER pickup` usa as larguras 64, 128 e 256 em série. `WORKER` é o caminho do supervisor. A chamada habitual de [FUT-16](<native-futures.md>) permanece separada. O novo modo ainda precisa de um plano independente de despachos e medições antes da qualificação física.

O canal privado transporta até 4 MiB. Cada seção começa por um tamanho de 32 bits em ordem little-endian. As quatro primeiras seções são o censo HCX1, a compra anterior, o contrato e os recibos sociais de FUT-16. Seguem os preços HCE1 e a sessão HCD1. A sessão registra a origem paga, o mapa, o relógio e os comandos aceitos até a pausa. O limite vale para este ensaio local. O canal pressupõe dois processos do mesmo coordenador e não fornece autenticação.

O filho recebe a pausa pela entrada padrão, reabre o censo e reconstitui as conversas e a compra na GPU. Ele compara as seções antes de reabrir HCD1 com essa origem. A saída privada contém os dois arquivos da retirada, cada um com o comprimento em bytes antes do conteúdo. Apenas o processo coordenador publica o resumo do ensaio.

### Resultados exigidos na GPU

O ramo 3 recebe a porção e o ramo 4 encontra a porta trancada. As respostas têm a mesma hora de chegada e o mesmo identificador de ação, com uma chave por ramo. A tranca altera a revisão da sessão e mantém a chave de emissão da caminhada. O recibo de pagamento deve permanecer intacto. Ana fica com duas moedas e o vendedor com dezoito, três a mais que no início.

O relógio deve chegar a 1.296.409 com o mesmo próximo sorteio em ambos os ramos. No ramo 3, Ana consome uma porção e reduz a fome em 1.200 pontos, sem alterar o resto. No ramo 4, a porção continua sob custódia, a fome se mantém e o pedido pago conserva uma tentativa pendente.

### Testes locais

O teste `cargo test --frozen -p hermeneutic-core --test interrupted` verifica os limites das seções e a correspondência das respostas sem abrir uma GPU. Na primeira execução, os 12 casos falharam com o transporte ainda por implementar. Após a implementação, os 12 passaram. Três casos adicionais cobrem a fronteira de 4 MiB. A leitura direta de uma mensagem íntegra com um byte a mais revelou uma falha. O leitor agora verifica o tamanho total e o gravador confere a soma das seções e dos cabeçalhos antes de acrescentá-los. Os 15 testes passaram após a correção. Os dados de teste são seções opacas e pedidos de caminhada, sem um simulador local da retirada.

## Limites

O primeiro incremento cobre o ensaio de T1 e T2 até 1.296.409. T3 continua pendente. A nova tentativa para 1.296.410 permanece na reserva do livro. O censo ainda não incorpora esse evento nem os saldos e a fome da retirada nos dias seguintes. A [qualificação por perfil](<multiplatform-qualification.md>) e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>) continuam pendentes. Testes do transporte local não demonstram execução física da história.
