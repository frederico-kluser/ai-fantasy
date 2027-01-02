# UNI-02 · Serviços locais dentro e fora de cena

O [critério de UNI-02](<society-dag.md#uni-02>) usa uma vila [definida pelo criador](<authored-village.md>). Um morador vai ao mercado ou à oficina de preparo, compra uma porção no balcão do prestador e volta com ela. A compra usa a [autorização do plano](<society-dag.md#fut-07>) e o [livro da retirada](<native-pickup.md>). A representação do prédio só afeta a informação entregue ao jogo.

## Plano de testes anterior à implementação

1. **T1** · Importar casa, cruzamento, mercado e oficina, escala de 100 cm e cinco ligações dirigidas. Sair da casa 3 no segundo 10, passar pelo local 4 em 14, chegar ao mercado 11 em 20 ou à oficina 12 em 22. Conferir as rotas distintas de volta, a distância nas duas direções, o horário e o posto do vendedor. Recusar o caminho sem volta e a porta inacessível sem publicar conta nem agenda parcial.
2. **T2** · Interditar o segundo trecho até o segundo 19, depois da partida. Exigir espera de seis segundos no cruzamento e chegada em 26. Comparar com a viagem livre, incluindo a espera até a abertura em 22. Conferir o compromisso de atendimento, o débito único de duas moedas, o período em custódia, a retirada única e a volta com uma porção. Rejeitar repetição da operação. Preservar o livro de origem em todas as tentativas. Repetir com a rua de volta fechada depois do pagamento. Exigir espera no local de retirada, inventário intacto e uma única cobrança.
3. **T3** · Repetir o serviço com o prédio representado e fora de cena, com e sem interdição. Exigir os mesmos horários de saída e volta em pontos importados, ausência, espera, despesa, encontro, decisões, sorteios e livro final. Ocultar o balcão na projeção fora de cena. Isolar no lote da GPU uma linha malformada, acesso negado e estouro entre linhas válidas. Repetir nas larguras 64, 128 e 256.

Na CPU, usar respostas gravadas. Verificar o programa 19 e a identidade da fonte, a geometria do ensaio, os vínculos com mapa, posto e compra, as bordas das janelas, a projeção e a rejeição de recibos inconsistentes. A prova do comportamento depende do ensaio supervisionado no dispositivo.

No [coletor do recibo](<../../scripts/metal/record.py>), conferir a função de entrada de cada biblioteca usada pela viagem. Exigir `hc_history_v1` em `geography` e `hc_society_v1` em `services`, `agenda`, `appraisal`, `goals` e `pickup`. Testar a ausência e a troca de cada campo `entry` com as identidades das bibliotecas intactas. Aceitar o manifesto com as chaves em outra ordem.

## O que o coordenador entrega ao motor

A API [`AuthoredVillage::visit`](<../../crates/engine/src/world_map/authored/services.rs>) recebe uma `Visit` com o morador e o posto fixados pelo criador, a duração do atendimento, a permissão de acesso, uma interdição opcional e a escolha de mostrar o balcão. O coordenador garante a procedência do relógio e do livro de um único ramo. A hora de partida precisa coincidir nos dois. Esta operação isolada exige agenda vazia e livro sem reserva a pagar ou retirada agendada. Uma retirada já paga pertence à sua tentativa de [FUT-13](<native-delegation.md>). A sessão de viagem preserva essa origem e recusa abrir uma venda nova enquanto houver retirada agendada.

`order` identifica o objetivo e a reserva. O coordenador deixa os dois números seguintes disponíveis para pagamento e retirada. Na agenda, os 32 bits altos de uma viagem usam o ID do objetivo e os baixos distinguem atendimento (1), ida (2) e volta (3). A retirada usa o ID do pagamento e a convenção de FUT-08. Após a volta, continue com `delivery.agenda[3].clock` e `delivery.ledger`. Não combine cópias dos saldos.

A [ligação com a vila](<../../crates/engine/src/world_map/authored/services/wire.rs>) preserva os IDs da casa, do prestador e do local da oferta. As duas direções são consultadas separadamente em [MAP-02](<../../crates/engine/src/world_map/travel.rs>). Os tempos positivos das estradas determinam o caminho. A cotação de volta parte do segundo zero para obter sua duração. O horário efetivo começa no segundo da retirada e inclui qualquer espera na volta. A distância em centímetros soma, por trecho, os deslocamentos absolutos em X e Y multiplicados pela escala do mapa. A distância é uma medida do itinerário escolhido. O custo de cada estrada em segundos continua sendo o cadastrado pelo autor.

## Cálculo e confirmação

O [programa 19 de HCS1](<../../kernels/src/society/services.rs>) verifica a titularidade do posto, o mercado ou oficina, a lotação mínima de duas pessoas, o acesso e o local do livro. Uma rua fechada é descoberta ao entrar no trecho. Se a entrada ocorre dentro da janela inclusiva de interdição, o morador permanece naquele ponto até o primeiro segundo livre. A política desta versão é esperar. Uma interdição iniciada após entrar no trecho não interrompe a travessia em curso.

O [coordenador da compra](<../../crates/engine/src/world_map/authored/services/purchase.rs>) reúne quatro decisões da agenda. Na chegada, o objetivo de alimentação considera a oportunidade local, a fome e o saldo do livro. Usa a avaliação inicial neutra, o método conhecido de comprar e o benefício de uma porção de 1.200 pontos. O programa de objetivos decide se aceita o serviço e revalida a oferta e os meios no fim do atendimento. O prestador e o comprador têm um encontro no balcão durante esse intervalo.

FUT-08 reserva uma porção, congela o preço, paga no segundo seguinte e agenda a retirada um segundo depois. [`Offer::closes`](<../../crates/engine/src/pickup.rs>) é o último segundo para uma reserva ainda não paga. O pagamento nesse instante é válido e a retirada pode ocorrer depois. A permissão informada cobre todo o atendimento até a retirada. No controle, pagamento em 30 e retirada em 31 devem funcionar. O deslocamento adicional de um segundo que exigiria pagar em 31 deve falhar. O livro é fechado de novo na volta. A porção fica no inventário e a fome permanece intacta até um consumo explícito.

Os horários a seguir são as expectativas do [ensaio físico](<../../crates/engine/examples/check_services.rs>), em segundos desde o início do cenário.

| Percurso | Chegada | Encontro | Pagamento | Retirada | Volta | Ausência | Distância de ida e volta |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Mercado | 20 | 22 a 25 | 26 | 27 | 34 | 24 | 500 e 500 cm |
| Mercado com espera na rua | 26 | 26 a 29 | 30 | 31 | 38 | 28 | 500 e 500 cm |
| Mercado com espera na volta | 20 | 22 a 25 | 26 | 27 | 38 | 28 | 500 e 500 cm |
| Oficina | 22 | 22 a 25 | 26 | 27 | 36 | 26 | 600 e 600 cm |

A espera de seis segundos na rua substitui os dois segundos que a pessoa livre passaria diante do balcão fechado. A volta do mercado muda em quatro segundos. Na interdição da volta, o pagamento já ocorreu em 26. A pessoa retira a porção em 27 e espera com ela no local 11 até poder entrar na rua em 31. Os três primeiros cortes e os recibos da compra permanecem iguais aos da viagem livre. Nos quatro casos, os caixas devem passar de cinco e dez moedas para três e doze. Uma porção fica em custódia após o pagamento e depois passa ao inventário exatamente uma vez.

## Observação e limites

O coordenador mantém a entrega e a agenda privadas. Um jogo autorizado a mostrar esse morador recebe `Passage`, com a pessoa, a saída e o retorno no local da casa. Só a versão com balcão visível inclui o local do atendimento. O programa consulta a visibilidade depois de resolver a viagem. O teste compara a entrega completa nas duas representações, inclusive horários, encontros, autorizações, sorteios, custódia e livro. A escolha de foco não transfere ao jogo a decisão sobre o deslocamento.

O serviço é uma compra dirigida de uma porção pronta por dinheiro, inclusive quando o ponto de retirada é uma oficina. Ficam fora deste recorte a produção, a escolha entre lojas, as conversas e os encontros fortuitos na rua. O encontro cobre o prestador no posto. O acesso informado pelo coordenador se mantém estável e há uma única interdição conhecida na entrada da operação. A prova usa moradores e postos fixos, uma agenda sem concorrentes e relógio em segundos de 32 bits. O mapa admite até 16 locais e 32 estradas, com até 15 trechos por direção. A distância de cada percurso precisa caber em 32 bits. Um erro recusa a operação inteira e preserva a origem. A operação não oferece uma pausa intermediária ao consumidor. A integração com a área ativa e a retomada por cursor pertencem a [UNI-03](<society-dag.md#uni-03>).

## Verificação

A primeira rodada encontrou o programa 19 ausente no driver, a API ausente no motor e a falta da fonte e do plano no catálogo Metal. Após a implementação em Rust, os 23 testes de vila e viagem passaram. Em outra rodada, 26 passaram e três falharam. O leitor aceitava uma volta para endereço incompatível e tentava indexar um quadro vazio. A admissão também permitia sair enquanto o livro exigia outra retirada. Após as correções, os 29 passaram. A rodada dirigida final incluiu a rede sem interdição, as arestas adulteradas e uma largura inválida. Os 17 testes específicos de serviço no motor e o teste de admissão no driver passaram. A amostra de transporte contém ainda um bloqueio só na volta e a conferência do primeiro valor do sorteio previsto.

A primeira verificação conjunta do workspace foi interrompida pelo supervisor por pressão de memória. Após nova admissão com os mesmos limites, a formatação, o Clippy com avisos tratados como erros, 1.709 testes do workspace e a verificação do grafo passaram no Linux. O alvo dessa rodada foi descartado. Esses números se referem à árvore local com o novo tipo de programa no driver, antes do registro das identidades Metal.

Na ampliação do teste de interdição na volta, o plano anterior previa 91 despachos em cada largura e falhou diante dos 121 exigidos. O plano ampliado passou com as duas representações da viagem de volta.

No teste do recibo, o coletor anterior aceitava as dez alterações de entrada nas cinco dependências de `services`. A ausência do campo no próprio `services` gerava um erro de chave. Após a correção, os 20 testes de `test_services` e `test_suite` passaram. Os doze casos de entrada ausente ou trocada são recusados. O manifesto em ordem inversa continua válido.

Para conferir os [testes do leitor](<../../crates/engine/src/world_map/authored/services/tests.rs>), use um [alvo descartável](<version-evidence.md#descarte-automático>) com `cargo test --frozen -p hermeneutic-core --lib world_map::authored`. A seleção `cargo test --frozen -p hermeneutic-driver -p hermeneutic-core --lib services` inclui também o driver. A bateria de transporte não executa a simulação. O [plano de coleta](<../../scripts/metal/plans/services.py>) prevê 29 despachos de geografia, 91 despachos unitários de sociedade e um lote de cinco linhas por largura. São 363 despachos e 375 linhas em cada modo. O ensaio `services` registra `total_us` separadamente para a execução comum, a instrumentada, a de balanço e a de margens. Cada tempo cobre as três larguras no mesmo modo, com prazo de 450 segundos. O registro é anexado a `UNI-02.txt` após as verificações. No [ambiente Metal](<native-metal.md#execução-local>), a coleta exige revisão técnica limpa, diretório novo externo à árvore e supervisão.

```bash
(cd scripts/metal && python3 -B -m unittest test_services)
bash scripts/metal/qualify.sh services PASTA_EXTERNA_NOVA SHA_BASE
python3 -B scripts/metal/record.py services PASTA_EXTERNA_NOVA
```

A [prova no Apple M1](<../evaluation/poc/UNI-02.md>) confirmou a mesma saída em quatro modos e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>). O maior comando durou 5.709 µs. Ocultar o balcão preservou os horários, os saldos e a entrega.
