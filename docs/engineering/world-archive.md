# EXE-01 · Arquivo do mundo com histórico integral

## Plano de testes anterior à implementação

1. **T1** · Formar a mesma vila de 100 moradores de [VIV-01](<native-interrupted-pickup.md>) com a semente 91, dia 15, contrato mantido, porção reservada e paga. Pausar antes da chegada no segundo 1.296.407. Exportar em um fluxo privado único e abrir em outro processo, no mesmo perfil. Verificar os 1.500 registros diários e seus comprovantes, os preços, a agenda, os próximos sorteios e a porção em custódia. Conferir os episódios e a informação particular do destinatário de [VIV-02](<native-biography.md#continuação-privada-de-viv-02>), os comandos e as mensagens da [sessão de UNI-03](<local-session.md>).
2. **T2** · A partir desse corte criar os ramos 3 e 4 sem tocar na origem. Conferir a mesma história, rota, oferta, porta, relógio e saldo. No mesmo segundo devolver pelo jogo a chegada livre em um ramo e a observação de porta fechada no outro. Verificar que somente a segunda resposta exige novo plano. Repetir a resposta sem segunda baixa. Recusar resposta cruzada, revisão errada, identificador incorreto e contradição sem alterar o estado. Exigir que o comprovante de porta fechada autorizado pela GPU pertença à mesma retirada obstruída e ao mesmo instante.
3. **T3** · Comparar byte a byte cada continuação direta e reaberta até o dia 30. Verificar os 3.000 registros, o único pagamento, os eventos de retirada e consumo, a agenda restante, os próximos sorteios e os livros privados. Recusar truncamento, seções trocadas ou faltantes, dados excedentes, chave divergente, arquivo grande demais e revisão de regras incompatível. Após cada recusa a geração íntegra anterior deve continuar utilizável. Em Unix, verificar publicação privada sem substituir geração prévia.

Os testes de host usam registros e quadros congelados. A prova de domínio exige o supervisor Metal e as três larguras do plano de ensaio. A CPU faz transporte, limites, vínculo de identidades e comparação dos registros. A GPU decide os eventos, o acesso, o gasto e as consequências. O perfil segue a [decisão D-62](<../planning/decisions.md#sociedade-viva-para-jogos>).

## Contrato com o jogo

A [API de coordenação](<../../crates/engine/src/world.rs>) reúne uma compra e seus antecedentes em um único mundo. O coordenador confiável fornece a visita confirmada e os dados da mesma execução em `Purchase`. Cabe a ele reservar nomes únicos para os ramos, identificar o perfil e autenticar quem recebe as mensagens. O cliente do jogo recebe a viagem em `pending`, consulta os avisos por `since` e relata o resultado por `answer`. As outras operações e o arquivo ficam no coordenador. Uma reconexão pode retomar pelo cursor do mesmo ramo e ação.

1. `World::start` confere o mercado, as duas contas originais do lote, a reserva, a revisão da oferta, o preço realizado e os dois eventos autorizados da agenda. Abre uma sessão de apresentação delegada em UNI-03. A GPU fecha os segundos até 1.296.407. O segundo 1.296.408 permanece disponível para a resposta física.
2. `fork` conserva a origem e pede à GPU a nova chave da viagem e o corte de cada biografia. O identificador de ramo deve ser crescente na linhagem. A resposta traz a chave emitida completa, com ramo, revisão e identificador da ação. Uma chave de outro ramo ou uma revisão diferente falham antes de qualquer lançamento no livro. A mesma resposta devolve o primeiro aviso.
3. `finish` prepara uma cópia da caminhada e solicita o próximo ato. O censo só recebe os efeitos após todas as confirmações. A porta observada pelo jogo exige um recibo de obstrução no mesmo instante, porção paga, revisão no segundo seguinte e retirada pendente no posterior. O programa `futures` valida a identidade da retirada e a espera. O exemplo preserva a porta inicial e todos os demais dados nos dois ramos, sem inserir um comando de tranca.

| Continuação esperada | Segundo 1.296.408 | Segundo 1.296.409 | Segundo 1.296.410 | Segundo 1.296.411 |
| --- | --- | --- | --- | --- |
| Ramo 3, chegada | Retirada | Consumo | Porção consumida | Porção consumida |
| Ramo 4, porta fechada | Porção em custódia | Novo plano | Retirada | Consumo |

A prova exige um único pagamento de três moedas. Os saldos depois da venda ficam em 2 e 18. Os diários de 30 dias convergem. A história física, a hora de consumo e os próximos sorteios da agenda preservam a diferença entre os caminhos.

## Arquivo privado e restauração

`World::save` produz HCU1 em ordem de bytes little-endian. Em Unix, `publish` prepara um arquivo privado, sincroniza os bytes e publica por vínculo físico com nome novo em diretório confiável. O destino anterior permanece intacto. O coordenador só troca a geração ativa depois do sucesso. A gravação exige espaço para uma nova geração completa.

| Seções em ordem | Conteúdo comparado na reprodução |
| --- | --- |
| 1 a 3 | Censo HCX1 do dia 15, recibos do crédito, trabalho e conversa, autorizações de serviço e viagem, preços HCE1 |
| 4 e 5 | Histórias HCL1 de origem do comprador e do vendedor, comandos de ramo, resposta e encerramento |
| 6 a 8 | Histórias atuais, caminhada HCD1 com mapa e livro inicial, decisão física confirmada com agenda, sorteios, concessões e livro ativo |
| 9 e 10 | Avisos autorizados pela GPU em ordem e estado aberto ou censo completo HCX2 com encerramento físico |

Cada registro traz índice consecutivo e tamanho de 32 bits. O total máximo é de 16 MiB por geração, incluindo controles de integridade. O mercado ocupa até 12 MiB com até 4.096 comprovantes ordenados. Sobram pelo menos 4 MiB para o restante. A lista de 16 comandos reserva os dois últimos para resposta e encerramento. Os mesmos limites valem na entrada e na saída. Alterar a quantidade de consultas ou a largura do bloco deve preservar a representação.

`Archive::read` verifica o enquadramento, o perfil informado, as identidades locais e as seções obrigatórias. Em seguida, reconstrói o censo na GPU. Essa etapa oferece o censo provisório ao coordenador para ele executar novamente a receita aprovada. `Archive::resume` recebe a compra recalculada, refaz os históricos, a sessão e os comandos aceitos, e exige igualdade de todos os bytes. Um erro descarta o candidato. As seções de resultado servem como comprovantes de comparação.

O perfil desta prova é `0x4843553100000001`. O coordenador muda esse identificador ao alterar a receita, os parâmetros ou o formato dos comprovantes. A compilação calcula uma segunda identificação sobre `build.py`, `society_bridge.py`, `history_bridge.py` e `bridge.py` de Metal, incluindo as tabelas de programas, fontes, LLVM e bibliotecas. Só o valor constante participa da verificação local. Uma mudança nesses arquivos pode exigir nova geração, inclusive para um programa alheio ao percurso. As somas FNV detectam danos acidentais e diferenças locais. Autenticidade, confidencialidade e proteção contra substituição maliciosa dependem da camada de armazenamento confiável.

## Alcance e limites

Este primeiro perfil reproduz a visita dirigida do dia 15 de VIV-01. O comprador é 7, o vendedor é 9, a origem é o lugar 3 e o ramo do emprego mantido é 2. O exemplo usa revisão 15.400, ação 15.408, pedido 15.030, pagamento 15.031, retirada 15.040 e objetivo 15.021. O lote tem uma porção. O protocolo de fechamento cobre chegada e porta temporariamente fechada, sem passe de acesso independente. Uma obstrução no caminho pode ficar no registro da sessão. O censo mensal recusa esse desfecho sem uma regra de continuação correspondente.

O pagamento real origina um registro de presença de um segundo, com a referência da operação e da reserva, em cada biografia. O perfil emite dois recibos privados de fidelidade 10.000. O comprador recebe o nome e o valor. O vendedor recebe o nome nesse canal e consulta a própria conta pelo livro. As impressões configuradas valem −1.000 e +1.000 pontos-base. As agendas de anotação param no segundo do pagamento e não movimentam dinheiro. São duas histórias pessoais completas do caso e 100 diários de vida. Este exemplo não acompanha uma biografia individual de cada morador até o dia 30.

A lista privada `Purchase::records` aceita novos comprovantes ordenados depois dos três registros sociais obrigatórios. Um consumidor de VIV-04 deverá produzi-los e reproduzi-los pela própria API de mercado. A negociação autônoma fica fora desta prova. Os perfis internos de VIV-07 e EXE-02 podem reutilizar o [enquadramento](<../../crates/engine/src/world/wire.rs>) e a publicação, com identificação e validação de seções próprias. O jogo continua sem acesso a uma operação de exportação de moradores isolados. A retenção adaptativa pertence a EXE-03.

## Verificação

O teste inicial de porta falhou porque a passagem para o censo admitia somente o relato de chegada. Os testes seguintes detectaram mistura de ramo ou de semente, repetição de autorização, ausência de uma biografia após recomputar a soma e falta de reserva de espaço para o mês. Os testes de transporte verificam também o destino privado ocupado, a recusa atômica de uma submissão inválida e os limites do arquivo.

O [consumidor de ponta a ponta](<../../crates/engine/examples/check_world.rs>) usa `check_world WORKER` sob supervisão. Um processo filho recebe o corte por entrada privada e repete os dois futuros com ordem inversa das linhas do censo. Outro reabre o ramo 4 encerrado e repete a resposta. As comparações usam os bytes integrais em canais privados. O processo principal imprime apenas os resumos fixados no [plano](<../../scripts/metal/plans/world.py>). Os filhos herdam o diagnóstico do supervisor.

O plano exige 497 despachos por largura, incluindo 57 de histórico, 429 de sociedade com uma linha e 11 censos de 100 linhas. São 1.491 despachos e 4.758 linhas por modo nas larguras 64, 128 e 256, em até 450 segundos por modo. A coleta confere a revisão limpa, o consumidor, as fontes do plano, as ferramentas, cada biblioteca e sua entrada. Na revisão técnica limpa no perfil autorizado, usar a fila seriada e os comandos abaixo, com diretório novo fora da árvore.

```bash
bash scripts/metal/qualify.sh world PASTA_EXTERNA_NOVA SHA_BASE
python3 -B scripts/metal/record.py world PASTA_EXTERNA_NOVA
```

O [recibo de EXE-01](<../evaluation/poc/EXE-01.md>) registra as quatro passagens no M1, os dois processos de retomada, os limites do cenário e a correção de cobertura.
