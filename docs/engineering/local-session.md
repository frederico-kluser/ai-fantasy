# UNI-03 · Sessão local de jogo

## Plano antes da implementação

1. **T1** · Abrir uma caminhada paga com o livro, a agenda e a retirada de [FUT-13](<native-delegation.md>). Consultar capacidades e locais, indicar posição e área ativa independentes, pausar no primeiro vencimento e chegar ao destino no segundo 119. Conferir em ordem a partida em 111, a rota 3, o destino 1, a duração de oito segundos e a chegada autorizada. Mudar apenas o foco e comparar livro, fila, resoluções e sorteio com o avanço sem câmera. Recusar local inválido sem publicar mudança.
2. **T2** · Delegar a etapa física, desconectar o consumidor após receber a partida e reconectar à mesma sessão pelo cursor. Esperar o resultado na fronteira de 119. Reenviar o bloqueio, tentar uma chegada contraditória e trocar respostas e cursores entre o ramo 5 e o 8. Exigir um aviso de bloqueio, um único lançamento, uma revisão de plano e custódia preservada. O outro ramo precisa chegar normalmente.
3. **T3** · Executar a [visita de UNI-02](<local-services.md>) ao mercado com e sem representação. Exigir saída e retorno na casa 3 nos segundos 10 e 34, confirmação da compra e entrega privada idêntica. Recusar um serviço desconhecido antes de iniciar. Uma testemunha no local pode observar uma passagem, mas trocar o foco não concede itinerário, causa privada, lembrança ou autoridade física. Conferir também a ausência de observação longe do local e a imutabilidade das mensagens após mudança de foco.

Em host, usar quadros gravados, sem reproduzir decisões. Conferir formas, identidades, mensagens truncadas, conteúdo vedado, cursor estranho, operação repetida e admissão do programa 20. Testar os vínculos do manifesto e a geometria do plano. No dispositivo, comparar as três larguras em execução comum, instrumentada, de balanço e de margens. Isolar linhas válidas e recusadas no mesmo lote.

## Contrato com o jogo

O coordenador prepara uma tentativa por sessão. Entrega ao jogo somente uma conexão emprestada, com perspectiva fixa. A sessão continua viva ao soltar a conexão. A posição do jogador indica presença física. A área ativa informa a representação. Nenhuma dessas escolhas concede o papel de apresentador, o controle de uma caminhada ou acesso ao livro de uma pessoa.

A caminhada recebe a autoridade de FUT-13 na abertura. A visita inicia por pedido e fecha a viagem completa de UNI-02. A interface oferece apenas consultas e ações da tentativa em curso. Fórmulas, configurações, criação de ramos e dados internos continuam com o coordenador. A retomada aqui cobre a desconexão do jogo no mesmo processo. A persistência do mundo completo segue em [EXE-01](<society-dag.md#exe-01>).

## Fronteira de autorização

O [programa 20 de HCS1](<../../kernels/src/society/session.rs>) tem três operações. A primeira valida a posição e o foco no mapa e publica as operações disponíveis. A segunda autoriza o código de serviço e informa se o balcão deve aparecer. A terceira recebe um fato já confirmado e publica a observação permitida. A [leitura dos quadros](<../../crates/engine/src/game/session/wire.rs>) exige forma, IDs, duração, prazo, arestas, permissões e horários vinculados à tentativa. A conta, a fila, a memória, os planos de revisão e o primeiro sorteio seguinte ficam privados.

O coordenador fixa o papel de [FUT-15](<society-dag.md#fut-15>) na abertura. O apresentador dispõe das ações aprovadas para aquela tentativa. Uma testemunha tem somente observações locais de uma caminhada controlada pelo motor. Estar presente no ponto da passagem permite ver a pessoa naquele instante. A câmera sozinha não comprova presença. O jogo informa a posição por ID do mapa. Esta versão não rastreia o deslocamento do próprio jogador entre dois informes.

Uma passagem sem percepção não gera endereço no fluxo. A testemunha não recebe motivos nem a rota. O apresentador distingue retirada, obstáculo, porta, indisponibilidade e entrega em casa. Um passe vencido e uma disputa perdida produzem a mesma indicação de indisponibilidade. A consulta não contém o concorrente, a validade de um passe ou a revisão do objetivo. O programa de sessão só usa o papel da apresentação. As conversas e a avaliação de quem ouviu uma fala permanecem com os programas próprios de FUT-15.

## Partida, confirmação e retomada

A interface de [sessão](<../../crates/engine/src/game/session.rs>) opera sobre os resultados da [coordenação da viagem](<../../crates/engine/src/game/session/execute.rs>). O jogo usa a conexão devolvida por `Session::connect`.

| Operação | Compromisso |
| --- | --- |
| `capabilities`, `focus` e `locate` | Informar os IDs do mapa público e as operações aceitas, consultar posição e foco ou propor novos locais. Uma recusa conserva os valores anteriores. A oferta de uma operação não garante acesso físico nem saldo. |
| `since(None)` e `since(Some(cursor))` | Ler a primeira observação ou a seguinte. Cada cursor opaco identifica a chave de emissão, o observador e a posição no fluxo autorizado. Uma nova consulta pelo mesmo cursor entrega a mesma mensagem. |
| `now`, `pending`, `advance` e `report` | Consultar a fronteira do tempo simulado, ler a pendência delegada, avançar a caminhada até o limite ou a condição do próprio morador e confirmar a resposta física. A condição não aceita o ID de um terceiro. Na espera por uma resposta, o segundo da chegada continua aberto e o tempo real não avança o mundo. |
| `request(MEAL)` | Iniciar uma compra no posto atribuído. A viagem completa é atômica. A confirmação informa o retorno e o consumidor lê as passagens desde seu último cursor. A nova tentativa de compra no mesmo corte é recusada. |

A área ativa representa até um local por vez. A câmera pode acompanhar a casa e ocultar o mercado. Nesse caso a saída e o retorno ficam registrados na casa, sem mostrar o destino em nenhum aviso da viagem. A representação do mercado depende também da permissão de exibição da visita. A posição e a área podem mudar durante uma caminhada delegada. O conteúdo entregue antes da troca continua o mesmo.

O coordenador fornece uma chave inédita por tentativa e ramo. A API de jogo não atribui chaves nem escolhe o observador. Um ramo da caminhada pendente herda os fatos anteriores e recebe novos cursores e uma chave ligada ao pai. O jogo lê a partida no filho desde o início. O recibo físico conserva a revisão de emissão mesmo após outras pausas. A repetição exata é revalidada em FUT-13 e retorna a mensagem original sem inserir outra no fluxo.

## Alcance da prova

A sessão cobre uma tentativa de cada vez, com até dois avisos por caminhada ou três por compra. O mapa admite até 16 locais e até 15 arestas por direção. Valem os limites originais de tempo em segundos de 32 bits, leitura das rotas, agenda e custódia de UNI-02 e FUT-13. O programa usa Metal e exige um dispositivo compatível. A ausência de suporte a HCS1 é erro explícito.

A prova dirigida usa o [consumidor de teste](<../../crates/engine/examples/check_session.rs>), a [retirada paga](<../../crates/engine/examples/check_delegation/input.rs>) e o [mercado de UNI-02](<../../crates/engine/examples/check_session/market.rs>). São dois cortes de partida independentes. A prova não estabelece uma economia autônoma nem persistência após encerrar o servidor. O projeto de hospedagem está em [EXE-02](<society-dag.md#exe-02>).

O [plano de coleta](<../../scripts/metal/plans/session.py>) exige, por largura, 13 despachos de geografia, 118 despachos unitários de sociedade e um lote de cinco linhas. São 396 despachos e 408 linhas por modo. As larguras são 64, 128 e 256. Cada modo cobre as três larguras e tem prazo de 450 segundos. O coletor exige `hc_history_v1` em geografia e `hc_society_v1` em sessão, serviços, delegação, agenda, avaliação, objetivos e retirada. O lote isola local ausente, autoridade negada e tempo inválido entre uma passagem visível e outra sem testemunho.

Para os [testes da sessão](<../../crates/engine/src/game/session/tests.rs>), use um [alvo descartável](<version-evidence.md#descarte-automático>) com `cargo test --frozen -p hermeneutic-core --lib game::session`. A coleta física exige uma revisão técnica limpa, o [perfil Metal](<native-metal.md#execução-local>), pasta externa inédita e supervisão.

```bash
(cd scripts/metal && python3 -B -m unittest test_session test_services test_suite)
bash scripts/metal/qualify.sh session PASTA_EXTERNA_NOVA SHA_BASE
python3 -B scripts/metal/record.py session PASTA_EXTERNA_NOVA
```

## Verificações antes da coleta

A primeira rodada encontrou o programa 20 ausente no driver, a API incompleta e a fonte fora do registro de bibliotecas. Após a implementação, os quatro primeiros testes de sessão passaram. Quatro controles adicionais mostraram que o leitor aceitava uma posição e uma área fora do mapa, uma chegada antecipada e um bloqueio anterior à partida. Os 20 testes passaram com a validação reforçada. Os controles de falha de transporte começaram pela falta da consulta de tempo na conexão.

O plano estava ausente na primeira execução do coletor. Com o plano presente e o coletor anterior, 14 alterações indevidas nas dependências passaram e o campo ausente da sessão gerou um erro de chave. A verificação das oito funções de entrada recusou as 16 alterações e aceitou o manifesto em ordem inversa. As três baterias do coletor passaram em 24 testes. O driver aceitou o programa correto e recusou uma linha de outro programa no mesmo lote.

Duas compilações independentes do programa 20 no M1 produziram bytes idênticos e 23 saídas terminais de falha. Os 15 testes de integridade passaram com os identificadores registrados. A compilação independente confirma o artefato. A [prova física da sessão](<../evaluation/poc/UNI-03.md>) confirmou a reconexão, a separação entre posição e foco, a compra fora de cena e os [controles cumulativos](<gpu-qualification.md#controles-cumulativos>).

No Linux, a primeira execução do workspace passou pela formatação e pelo Clippy. O supervisor interrompeu a rodada por pressão de memória durante os testes do inventário PTX em `xtask`. A limpeza automática preservou o alvo interrompido por divergência no inventário. Após a conferência de propriedade, foram removidos apenas os 1.294 arquivos gerados naquele alvo, com 4.422.604.801 bytes.

Uma nova admissão com os mesmos limites permitiu concluir a verificação no Linux. Passaram a formatação, o Clippy com avisos tratados como erros, os 1.732 testes do workspace e o grafo de dependências. Não houve falhas nem testes ignorados. O total inclui 22 testes da sessão, com a consulta da fronteira e a preservação do estado sem dispositivo disponível. A memória disponível mínima amostrada foi 18.330 MiB. A limpeza automática retirou 1.297 arquivos gerados, com 4.433.382.407 bytes. A verificação de host inclui a compilação do consumidor. A prova física continua separada.
