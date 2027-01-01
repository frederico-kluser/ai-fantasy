# Controle físico de uma retirada paga

## Plano de testes anterior à implementação

1. **T1** · Gerar permissões reais de FUT-07, reservar duas porções e pagar uma em FUT-08. Comparar avanço autônomo com o observado, com filtro e sem filtro. Verificar posição, agenda, recibos, sorteios, custódia e alimento. Só consumir em ação posterior à chegada.
2. **T2** · Delegar a caminhada, interromper no primeiro vencimento elegível e depois na fronteira física. Salvar, reabrir e apresentar o mesmo bloqueio duas vezes. Verificar uma única revisão do objetivo e um único reagendamento de retirada. Manter fome, saldo, reserva e mercadoria. Recusar o conteúdo conflitante.
3. **T3** · Bifurcar durante a caminhada e trocar as respostas entre os ramos. Validar as recusas, a origem e a revisão de emissão das chaves. Testar uma porta trancada por comando autorizado e a chegada livre na outra continuação.
4. **Tempo e acesso** · Recusar mandatário, sítio e período inválidos. Verificar limite inclusivo da porta e do passe, expiração de uma segunda reserva e compromissos intermediários em uma resposta tardia. Exercitar disputa por acesso e retorno no passado confirmado.
5. **Persistência e transporte** · Reabrir com as mesmas pendências e com a tentativa encerrada. Recusar adulteração, origem divergente, prazo inválido, mudança de identidade e registros truncados. Conferir limites de página e de histórico.
6. **Disputa após impedimento** · Recusar que uma tentativa já impedida ocupe a vez de outra pessoa. A chegada continua sendo um fato da agenda. Conferir a autorização da concorrente de menor prioridade.
7. **Espaço de continuação** · Reservar espaço no diário de comandos para a resolução e o passo posterior. Rejeitar uma transição com revisão ou fase incoerente, mesmo se a referência for a da compra válida.

## Quem executa a caminhada

Na [API Rust](<../../crates/engine/src/delegation.rs>), `Session::open` recebe de um coordenador de confiança um corte do [livro de retirada](<native-pickup.md>) e do relógio no instante do pagamento ou da nova tentativa. A compra precisa ter um evento local pendente. A agenda contém os demais eventos do ramo, todos com vencimento futuro. A sessão insere o evento local uma única vez e pede à GPU a rota dirigida da posição confirmada até o balcão.

O comando inicial escolhe o executor. Em `Control::Engine`, avançar até a chegada permite ao motor concluir a caminhada. Em `Control::Delegated`, o jogo recebe um [PendingWalk](<../../crates/engine/src/game.rs>) contendo a chave de emissão, o comprador, o destino, a partida e a duração estimada. A consulta `observe` só projeta presença em um lugar do mapa. A pessoa aparece na origem no segundo da partida e no local confirmado após a decisão. A projeção em trânsito fica vazia. Observar outra região, repetir a consulta ou fechar a interface preserva o executor, o cursor e a pendência.

O coordenador reserva uma chave inédita, dois IDs de operação consecutivos e um objetivo exclusivo de revisão. O ID da ação identifica a chegada na agenda. O ID do objetivo ocupa a metade alta da chave do passo seguinte, com revisão 1 na metade baixa. A nova tentativa de retirada segue a numeração de FUT-08. O [programa 13](<../../kernels/src/society/delegation.rs>) verifica colisões com os eventos em aberto. A unicidade perante o passado fechado, a identidade dos atores e a origem de eventuais passes de acesso ficam sob custódia do coordenador.

## Como a pausa funciona

`Session::advance` recebe um horizonte e um filtro. A GPU procura o primeiro vencimento da agenda que satisfaz `First`, `Actor` ou `Event`, mesmo em uma fila permutada. `None` desativa a parada por vencimento. Se a chegada estimada coincidir com o limite ou vier antes, a chegada prevalece. A [agenda](<native-agenda.md>) fecha as decisões até o corte, cada uma com seu bloco de sorteio. O livro libera reservas vencidas no mesmo intervalo.

| Motivo | Estado publicado |
| --- | --- |
| `Horizon` | O relógio chegou ao limite pedido. |
| `Condition` | O primeiro instante elegível fechou, incluindo os seus concorrentes. |
| `Awaiting` | A fronteira física chegou ao segundo previsto. O relógio fechou até o segundo anterior, pois o resultado ainda pode disputar a chegada. |
| `Resolved` | O motor concluiu a tentativa e publicou um recibo de retirada. |

`Pause` inclui o instante, a revisão atual, a chave pendente dentro do pedido, o cursor e a quantidade de eventos restantes. `clock` expõe a fila e o último segundo fechado. Uma pausa repetida na fronteira física mantém a revisão. Ao aceitar uma resposta tardia, a GPU resolve as decisões intermediárias e os vencimentos até o instante informado. Nenhum passo depende do tempo real.

## Acesso e publicação

O [envio transacional](<../../crates/engine/src/delegation/execute.rs>) trabalha sobre uma cópia privada. Só a entrega completa de todos os programas publica o sucessor. Uma falha de forma, capacidade, identidade, transporte ou aritmética conserva a raiz anterior.

1. A GPU confere ramo, revisão de emissão, ID e tempo do `WalkReply`. Um obstáculo pode surgir em trânsito. A chegada e a constatação de porta fechada exigem pelo menos a duração da rota. A resposta deve respeitar a fronteira publicada e ser posterior ao último segundo fechado.
2. A proposta `lock` exige o vendedor do lote e o lugar do balcão. O intervalo fechado começa na fronteira atual ou depois e deixa espaço para o primeiro segundo de reabertura. A restrição temporária fica sobre o mapa imutável. Um passe opcional pertence ao titular e à oferta, com prazo inclusivo.
3. Uma chegada elegível concorre na fase 5 pelo recurso da oferta. Uma tentativa com impedimento conhecido ocupa seu próprio vencimento com recurso zero. Assim a pessoa perde a retirada sem tirar a vez de outra. O programa 13 recebe as resoluções da chegada e do evento local. A GPU distingue coleta, obstáculo, porta fechada, passe vencido e disputa perdida.
4. O programa 8 aplica `Collect`. Uma retirada bem-sucedida põe a porção no inventário. `follow` só executa `Eat` após a decisão independente do segundo seguinte. Uma obstrução preserva o bem em custódia, o pagamento e a fome. O recibo particular informa o impedimento e o último lugar conhecido.
5. Na obstrução, os programas 6 e 7 avaliam a retirada já paga como única alternativa conhecida, indisponível naquele corte. O ensaio usa perfil neutro, benefício de 1.200 pontos e custo adicional zero. O [planejador](<native-goals.md>) agenda a revisão no próximo segundo ou após o fim de um bloqueio conhecido. O evento calculado deve coincidir com o do recibo. `follow` confirma a espera e pede `Retry` ao livro. `resumed` conserva o objetivo com a espera registrada. A nova concessão local continua em `Claim::pending` para a próxima tentativa.

O coordenador conserva o recibo físico e as avaliações privadas para o titular. Se ele já estiver na porta, a nova tentativa local segue FUT-08. Se precisar caminhar, usa uma nova sessão. O coordenador da integração transmite apenas os fatos autorizados e trata a passagem do tempo corporal separadamente dos efeitos de alimentação.

## Persistência, bifurcação e limites

O primeiro resultado aceito fica associado à chave de emissão e ao conteúdo exato. Repeti-lo devolve o recibo original mesmo após `follow`. A mensagem divergente é recusada. A revisão do mundo pode avançar sem renovar a revisão de emissão. `fork` mantém intacto o pai e, no filho, usa a nova revisão para emitir a tentativa com vínculo à chave anterior. O coordenador atribui um ramo novo e protege o livro de cada continuação.

O [arquivo privado HCD1](<../../crates/engine/src/delegation/storage.rs>) guarda a extensão da origem em 64 bits, os dados de emissão, a geografia, a fila original com chave e cursor, o livro HCP1 e os comandos aceitos. Cada comando usa dez palavras de 32 bits. Os inteiros usam o byte menos significativo primeiro. A soma de verificação nativa de 64 bits detecta danos acidentais. O coordenador responde por autenticidade, gravação durável, versão das regras e origem íntegra. `reopen` exige a mesma origem e reproduz os comandos na GPU, inclusive as bifurcações. Somente a execução completa e com a mesma sequência aceita produz uma sessão.

Cada sessão cobre uma caminhada, uma possível restrição de porta e um passo posterior. Há até 62 entradas iniciais na agenda e 62 operações prévias no livro, reservando duas vagas em cada um. A fila admite os eventos sem cotação da agenda. O ensaio usa segundos de 32 bits, até 16 lugares, 32 rotas e 65.535 edifícios no arquivo. Um diário admite 64 comandos, reservando as duas últimas posições para a conclusão e o passo posterior. Cada pedido HCS1 do programa 13 usa 36 palavras de estado, dez de comando e nove de relógio, mais dez por evento. Com 64 eventos o limite de protocolo é 695 palavras. A maior resposta ocupa 48.

## Verificação

Os [testes de protocolo](<../../crates/engine/src/delegation/tests.rs>) usam vetores fixos e geometria inválida para verificar a recusa antes do transporte. Rode `cargo test --frozen -p hermeneutic-core --lib delegation::`. O [consumidor físico](<../../crates/engine/examples/check_delegation.rs>) cria [permissões e o lote](<../../crates/engine/examples/check_delegation/input.rs>) na GPU. O [plano](<../../scripts/metal/plans/delegation.py>) prevê 168 despachos por largura, 21 de geografia e 147 de sociedade, com uma linha por despacho. São 504 nas larguras 64, 128 e 256 em cada modo de coleta. A execução supervisionada segue o [protocolo Metal](<native-metal.md#execução-local>) em revisão limpa.
