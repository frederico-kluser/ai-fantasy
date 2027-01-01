# Turnos com vontades independentes

## Plano anterior à implementação de FUT-10

1. **T1** · Ana pergunta a Maria se viu João. Conferir as posições locais, os IDs persistentes, o segundo mundial, o autor, o destinatário e a pessoa mencionada. Comparar a prioridade de duas propostas e a projeção de um ouvinte desconfiado. Usar uma reação própria confirmada na GPU e recusar a de outro morador.
2. **T2** · Manter a proposta de crédito e mudar só a distância de João. Conferir a escuta direta, o fragmento conhecido de FUT-03 e a ausência. Restringir os termos à pessoa autorizada. Impedir resposta a uma proposta que ela não escutou ou escolheu ignorar. Permitir iniciativa posterior de quem presenciou o encontro.
3. **T3** · Interromper entre pedido e resposta. Salvar o turno pendente, reabrir e comparar os atos, termos, recibos e agenda com a continuação direta. Exercitar contraproposta, aceite apenas social, recusa, esclarecimento, silêncio e saída. Verificar a volta à rotina e a imutabilidade do arquivo de origem.
4. **Limites** · Recusar excesso de elenco, referência inválida, prazo vencido, tempo fora da faixa, falha acústica e arquivo adulterado. Nos testes offline, rejeitar quadros cruzados e qualquer detalhe em fragmento ou ausência.

## Um passo da conversa

O coordenador abre uma [Conversation](<../../crates/engine/src/turns.rs>) por ramo e cena. A versão 1 associa uma a oito posições locais aos IDs permanentes do elenco. O ID mundial do turno usa a cena nos 32 bits altos e o fato local nos 32 baixos. O coordenador reserva um identificador de cena inédito no ramo, mantém a chave acústica e o mapeamento junto à revisão. O ID zero é válido. O valor `u32::MAX` indica ausência nas referências locais, pessoais e de catálogo.

O [programa 10 de HCS1](<../../kernels/src/society/turns.rs>) calcula o segundo mundial como origem mais tick vezes passo. O passo vai de um a 3.600 segundos. A multiplicação e a soma usam 64 bits, com recusa se o resultado não couber em 32. A aplicação submete uma vontade por posição no instante agendado. Cada uma traz sua intenção, interlocutor, assunto, volume, urgência, disposição de escutar, recursos e sinais privados acessíveis. Esses sinais são entradas de cenário. A origem de cada lembrança e a direção da confiança são responsabilidade do coordenador. Uma [reação](<native-appraisal.md>) fornecida precisa corresponder à pessoa e ao segundo.

1. A GPU disputa um turno de cada vez. Para pedir crédito é preciso propor uma quantidade e um valor positivos e um prazo futuro. Uma pergunta pessoal ou um pedido ocupa a única vaga de resposta se o destinatário ouvir diretamente e quiser escutar. Uma nova conversa que exigiria outra vaga aguarda. Uma intervenção no grupo pode interromper sem apagar a resposta pendente.
2. Se houver voz, a GPU calcula a [audição](<native-listeners.md>) do elenco e das testemunhas com o índice local. O autor não é ouvinte. O sorteio de um fragmento mantém os endereços de FUT-03 e o recibo técnico. Silêncio, saída e um passo sem vencedor dispensam a projeção acústica.
3. A GPU repete a mesma disputa sem sorteio, interpreta os canais confirmados e agenda o passo seguinte. O adaptador compara a decisão inteira com o primeiro resultado, valida as referências e os campos de cada recibo e só então substitui a continuação. Qualquer recusa conserva a raiz anterior.

## Política experimental da versão 1

A intensidade é a prioridade da vontade vencedora, em pontos-base. Uma resposta pendente recebe prioridade mínima 5.000. O desempate favorece o menor ID permanente. A decisão registra em privado quem ganhou, quem perdeu a disputa, quem não concorreu e quem ficou impedido por uma pendência ou saída. O ocupante da vaga de resposta pondera a proposta recebida antes de iniciar outra, podendo se calar ou sair. Uma espera sem iniciativa não exige fala.

O peso de hostilidade da reação muda o tom para agressivo a partir de 500 e para caloroso até −500. Nos demais casos o tom é neutro. Um participante com confiança dirigida até −3.000 ouve agressividade em uma fala direta. Essas faixas e as regras da tabela são hipóteses determinísticas do cenário.

| Primeira condição satisfeita na resposta | Ato |
| --- | --- |
| Desejo de sair ou custo social 10.000 | Saída |
| Desejo de silêncio, custo de pelo menos 9.000 ou indisposição de escutar | Silêncio |
| Pergunta sobre pessoa | Pedido de esclarecimento |
| Prazo alcançado, recursos zerados ou disposição até −3.000 | Recusa |
| Disposição negativa | Pedido de esclarecimento |
| Limite pessoal abaixo do principal | Contraproposta com o limite pessoal e a próxima versão |
| Demais casos de crédito | Aceite |

A disposição soma confiança dirigida e lembrança acessível e subtrai obrigações e custo social em acumulador assinado de 64 bits. Confiança e lembrança vão de −10.000 a 10.000, obrigação e custo de zero a 10.000. O limite de recursos e o preço usam unidades monetárias inteiras. A proposta inicial recebe versão 1. Cada contraproposta conserva credor, devedor, conta, bem, quantidade e prazo de pagamento.

Um turno com termos ocupa dois ticks. Os demais ocupam um. O fato local avança uma unidade por turno. O proprietário consulta `next_second()` para a próxima reserva da agenda e `resumed(id)` para os participantes livres. O par com resposta pendente continua reservado. Uma saída libera o compromisso da dupla e impede a pessoa de voltar à mesma cena. Uma interrupção pode adiar uma resposta até depois do prazo. O avanço global do relógio e as mudanças de lugar pertencem aos respectivos módulos.

## Divulgação e persistência

O coordenador guarda o registro completo, os diagnósticos e os recibos técnicos. Um apresentador autorizado pode receber a [fala original](<../../crates/engine/src/scene/dialogue.rs>). Em uma perspectiva individual, use só `witness(id)`. Escuta direta identifica autor, ato, tom interpretado e eventual pessoa mencionada. Os termos são exclusivos do destinatário direto. Um fragmento traz somente o tick e o fato local. A ausência não revela campos. O elenco pode ter outra iniciativa no próximo passo, independentemente de haver recebido uma proposta. Testemunhas externas precisam de uma nova cena em que façam parte do elenco para iniciar uma fala.

A escuta do aceite pelo outro titular confirma o acordo social. O coordenador entrega a FUT-11 o comprovante imutável de `TurnRecord::agreement()`. Ele vincula o fato do pedido original, o fato da versão proposta, o fato do aceite, o segundo da confirmação e os termos aceitos. Alterar uma cópia dos dados de apresentação deixa o comprovante intacto. A GPU valida o sentido de cada versão, alternando credor e devedor a cada contraproposta. O adaptador recusa uma continuação que troque a origem na contraproposta ou mantenha a versão anterior pendente após o aceite. Uma recusa é um fato social. Entrega, autorização da conta, estoque, direitos financeiros, obrigações e pagamentos dependem da validação econômica separada de FUT-11. A fala jamais movimenta os saldos.

O arquivo privado HCT1 usa a assinatura ASCII de quatro bytes, o estado em palavras `u32` little-endian e a [soma de verificação de 64 bits](<native-journal.md>). O estado contém versão, cena, origem, passo, próximo tick e fato, duas palavras da chave, tamanho do elenco, máscara de saídas, participantes e fato da pendência, assunto, oito campos dos termos, fato de origem do pedido e a tabela de IDs. Restaurar exige nova validação na GPU. A soma detecta corrupção acidental. O arquivo requer armazenamento de confiança e vínculo ao ramo e à revisão. O diário do mundo conserva fatos anteriores, instantâneos de presença e entradas privadas para reexecução. HCT1 basta para continuar com as mesmas entradas futuras.

| Página | Máximo em palavras |
| --- | --- |
| Estado com oito participantes | 31 |
| Disputa com oito vontades de 20 palavras | 192 |
| Confirmação com 100 canais | 393 |
| Decisão, estado, três campos de controle e 100 recibos de 14 palavras | 1.460 |

Cada despacho ocupa uma linha de [HCS1](<../architecture/adr/0100-society-pages.md>) com limite de 1.517 palavras por sentido. A foto acústica segue os limites de FUT-03 e pagina até 16 testemunhas externas de cada vez.

## Reprodução

Os codecs podem ser verificados com `cargo test --frozen -p hermeneutic-core --lib turns::tests`. O [exemplo físico](<../../crates/engine/examples/check_turns.rs>) e o [plano de chamadas](<../../scripts/metal/plans/turns.py>) cobrem as larguras 64, 128 e 256. Em revisão limpa, seguindo o [protocolo local](<native-metal.md#execução-local>), use `bash scripts/metal/qualify.sh turns DIRETORIO_NOVO SHA_BASE` com pasta nova fora da árvore e confira os anexos com `python3 -B scripts/metal/record.py turns DIRETORIO_NOVO`. As provas físicas são seriadas e valem para o perfil ensaiado.
