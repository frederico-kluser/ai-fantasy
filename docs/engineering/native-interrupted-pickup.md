# VIV-01 · Retirada interrompida no dia 15

O [critério de VIV-01](<society-dag.md#viv-01>) parte da [continuação B](<native-futures.md>) de [FUT-16](<../evaluation/poc/FUT-16.md>). A vila tem 100 moradores, semente 91 e oito filas. Ana mantém o emprego. No dia 15 ela reserva uma porção e paga três unidades ao vendedor. A viagem começa no segundo 1.296.400. O ensaio usa as mesmas regras de formação, negociação, compra e caminhada na GPU.

## Plano de testes

1. **T1.** Salvar o censo, os comprovantes privados, os preços e a caminhada antes da chegada. Exigir relógio em 1.296.407 e retirada pendente. Abrir dois filhos da mesma origem paga e trancar a porta do balcão apenas no segundo 1.296.408 do segundo filho. Conferir quando a retirada diverge, em qual conta está o dinheiro, quem detém a porção e como mudam a fome e a ação seguinte em 1.296.409. Manter a origem inalterada.
2. **T2.** Abrir a pausa em outro processo. Revalidar o vínculo entre as seções e a origem na GPU. Conferir a chegada em cada filho, repetir a resposta, tentar uma resposta conflitante e a chave irmã. Exigir recibo único, recusa atômica e um único consumo ou reagendamento. Comparar os arquivos dos dois filhos com a execução direta e entre larguras. Em testes de CPU, conferir o transporte privado, rejeitar seções trocadas, truncadas, excessivas ou com sobra e verificar as chaves das respostas.
3. **T3.** Integrar a pendência e as alterações do livro à evolução diária. Avançar os dois ramos até o dia 30 e comparar a execução direta e a retomada em cada um, inclusive os moradores fora de cena. Identificar persistência ou convergência dos efeitos. Na admissão, rejeitar sessões com passe de acesso independente, inclusive o que termina na chegada. Na confirmação de uma autorização única, rejeitar um sorteio divergente da prévia do relógio. Em ambas as recusas preservar o corte anterior.

## Protocolo do consumidor

O modo `check_futures WORKER pickup` usa as larguras 64, 128 e 256 em série. `WORKER` é o caminho do supervisor. A chamada habitual de [FUT-16](<native-futures.md>) permanece separada. O [plano de VIV-01](<../../scripts/metal/plans/interrupted.py>) fixa os despachos e o resumo público do novo modo.

O canal privado transporta até 4 MiB. Cada seção começa por um tamanho de 32 bits em ordem little-endian. As quatro primeiras seções são o censo HCX1, a compra anterior, o contrato e os recibos sociais de FUT-16. Seguem os preços HCE1 e a sessão HCD1. A sessão registra a origem paga, o mapa, o relógio e os comandos aceitos até a pausa. O limite vale para este ensaio local. O canal pressupõe dois processos do mesmo coordenador e não fornece autenticação.

O filho recebe a pausa pela entrada padrão, reabre o censo e reconstitui as conversas e a compra na GPU. Ele compara as seções antes de reabrir HCD1 com essa origem. A saída privada contém dois ramos com seus tamanhos em bytes. Cada ramo reúne o arquivo da primeira resposta e o histórico HCX2 do mês, ambos com tamanho antes do conteúdo. Apenas o processo coordenador publica o resumo do ensaio.

### Resultados exigidos na GPU

O ramo 3 recebe a porção e o ramo 4 encontra a porta trancada. As respostas têm a mesma hora de chegada e o mesmo identificador de ação, com uma chave por ramo. A tranca altera a revisão da sessão e mantém a chave de emissão da caminhada. O recibo de pagamento deve permanecer intacto. Ana fica com duas moedas e o vendedor com dezoito, três a mais que no início.

O relógio deve chegar a 1.296.409 com o mesmo próximo sorteio em ambos os ramos. No ramo 3, Ana consome uma porção e reduz a fome em 1.200 pontos, sem alterar o resto. No ramo 4, a porção continua sob custódia, a fome se mantém e o pedido pago conserva uma tentativa pendente.

### Do segundo 1.296.409 ao dia 30

O [programa 16](<../../kernels/src/society/futures.rs>) recebe a retirada confirmada, o instante de revisão, o estado da reserva e seu próximo prazo. A entrada 3 recusa uma combinação incompatível. A chegada ocorreu no balcão. Se o vendedor trancou a porta, a revisão no segundo 1.296.409 já ocorre depois de vencida a restrição. O programa autoriza a retomada nessa situação e emite os identificadores das duas operações. O caminho que já consumiu a porção recebe uma resposta vazia de autorizações.

No ramo 4, o [coordenador](<../../crates/engine/src/futures/settlement.rs>) submete ao relógio da sessão o evento pendente na reserva. A autorização do segundo 1.296.410 permite retirar a mesma porção, sem novo pagamento. Outra autorização em 1.296.411 permite consumi-la. O livro fica encerrado no segundo do consumo. O relógio físico avança até 2.592.322 e deve conservar o próximo sorteio se a agenda estiver vazia. Os cursores físicos esperados são 5 e 7.

A chamada `Census::after_pickup` preserva o censo de entrada. A entrada 2 do programa 16 confere a venda contra os saldos do mercado, o consumo de uma porção, a redução de fome e o resto anterior. Os dias 16 a 30 passam a usar o caixa liquidado e a fome após a refeição. A porção paga pertence ao lote do vendedor. O estoque doméstico segue a contabilidade própria. O censo continua a registrar o próximo compromisso diário de cada pessoa.

O [consumidor](<../../crates/engine/examples/check_futures/door/month.rs>) exige os 3.000 registros diários de cada ramo em ordem canônica. A execução direta submete as pessoas em ordem crescente, a retomada em ordem inversa. As decisões, os saldos e os próximos sorteios diários dos 100 moradores devem coincidir, inclusive para os 98 ausentes da retirada. Para o dia 16, o teste exige que Ana espere e conserve a quantidade de refeições domésticas acumulada até o dia 15. As decisões diárias devem convergir e o histórico da porta, das autorizações e dos recibos deve permanecer distinto.

HCX2 é uma transcrição privada para comparação. Contém o cabeçalho e os registros diários do censo, o tamanho de 64 bits e os bytes do livro encerrado, o relógio, os quatro valores do próximo sorteio, as autorizações adicionais com seus sorteios e uma soma de verificação. A retomada parte da pausa HCX1 e HCD1 com os comprovantes originais. Confundir HCX2 com um censo HCX1 deve falhar.

### Testes locais

O teste `cargo test --frozen -p hermeneutic-core --test interrupted` verifica os limites das seções e a correspondência das respostas sem abrir uma GPU. Na primeira execução, os 12 casos falharam com o transporte ainda por implementar. Após a implementação, os 12 passaram. Três casos adicionais cobrem a fronteira de 4 MiB. A leitura direta de uma mensagem íntegra com um byte a mais revelou uma falha. O leitor agora verifica o tamanho total e o gravador confere a soma das seções e dos cabeçalhos antes de acrescentá-los. Os 15 testes passaram após a correção. Os dados de teste são seções opacas e pedidos de caminhada, sem um simulador local da retirada.

O comando `cargo test --frozen -p hermeneutic-core --lib futures::` cobre o transporte do censo. Antes da implementação de T3, os nove casos novos falharam e os seis anteriores passaram. Os quinze passaram na primeira revisão com a continuação. Os testes adicionais exercitam a correspondência entre o relógio, as autorizações e os próximos sorteios. A [agenda](<../../kernels/src/society/agenda.rs>) prevê o bloco de quatro valores no próximo cursor. Ao confirmar um único evento, `Month::accept` exige que o sorteio recebido seja o primeiro valor dessa prévia. A CPU compara recibos sem calcular o sorteio.

Na revisão da admissão, os 19 testes existentes passaram e as duas regressões falharam. Uma sessão com passe até a primeira chegada passava pela verificação inicial. Uma autorização com sorteio 70 era aceita após a prévia de 7. Após a correção, os 21 testes passaram. O caso com passe usa um recibo gravado e um livro de outra ordem para distinguir a rejeição imediata da recusa posterior do livro. O teste não executa a tentativa física.

## Qualificação Metal

A revisão do programa 16 usa a mesma interface HCS1. Duas compilações independentes no M1 produziram os mesmos bytes. O tradutor continua a exigir cinco blocos de falha. As identidades revisadas constam no [registro de fontes](<../../kernels/metal/society_bridge.py>) e no [construtor Metal](<../../kernels/metal/build.py>).

O plano prevê 300 submissões por largura, com 30 linhas únicas de History, 262 linhas únicas de Society e oito lotes de 100 linhas de Society. Cada passagem totaliza 900 despachos e 3.276 linhas. O prazo de cada modo é de 450 segundos. A conferência vincula o plano herdado de FUT-16, o plano de VIV-01, a fonte da regra, os compiladores, o alvo, as bibliotecas e as entradas. O registro confere novamente essas identidades, os tempos e as saídas.

Em revisão técnica limpa e no [ambiente Metal](<native-metal.md#execução-local>), usar o procedimento abaixo. A pasta de prova precisa ser nova, privada e externa à árvore. Preservar todas as tentativas em caso de interrupção.

```bash
python3 -B scripts/metal/test_suite.py
python3 -B scripts/metal/test_future_costs.py
bash scripts/metal/qualify.sh interrupted PASTA_EXTERNA_NOVA SHA_BASE
python3 -B scripts/metal/record.py interrupted PASTA_EXTERNA_NOVA
```

## Limites

O perfil fixa o emprego, a compra, os participantes e uma única tranca temporária. A [origem do ensaio](<../../crates/engine/examples/check_futures/door.rs>) usa `pass: None`. A sessão genérica pode ter um passe de acesso independente. Nesse caso, a tranca da primeira chegada pode ocultar o vencimento do passe antes da segunda tentativa. Como a instrução de retomada deste perfil cobre apenas a tranca, `Census::after_pickup` recusa qualquer sessão com passe antes da primeira submissão. A retomada com passe precisa de nova verificação de acesso na GPU.

O desfecho esperado depende da disponibilidade do mesmo balcão após a revisão, sem concorrente nem nova restrição. O teste não mede a frequência de bloqueios em outras vilas. O livro registra a fome no momento do consumo e o censo passa a ser a fonte da evolução diária. O perfil termina no dia 30.

A [prova da retirada](<../evaluation/poc/VIV-01.md>) registra a tentativa interrompida, a nova admissão no Apple M1 e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>). A retomada reproduziu os dois históricos. O bloqueio adiou a refeição em dois segundos e preservou o pagamento. Os registros diários convergiram até o dia 30. O resultado vale para o [perfil medido](<multiplatform-qualification.md>).
