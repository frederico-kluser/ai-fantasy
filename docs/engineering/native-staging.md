# Encenação externa dos diálogos

## Plano de testes anterior à implementação

1. **T1** · Gravar a proposta tipada de um consumidor falso e repetir o turno sem apresentação, com duas frases parametrizadas e com falha. Conferir o ato seguinte, o acordo imutável, o estado e os bytes da continuação. Editar cópias de apresentação e tentar usá-las no lugar da evidência original.
2. **T2** · Separar destinatário e pessoa mencionada. Recusar trocas de sujeito, destinatário, valor, prazo, fato, revisão, perspectiva, idioma e estilo. Tratar resposta vazia, tardia, desconhecida, excessiva ou com instruções como dados inválidos. Confirmar a frase pronta e a exclusão da resposta rejeitada do conteúdo exibido.
3. **T3** · Isolar apresentador, destinatário, ouvinte direto, fragmento e pessoa ausente. Verificar que o ouvinte só recebe seu canal e tom permitido. Reenviar uma escolha e depois uma contraditória para o mesmo pacote. Cruzar ramos e observadores, conferir o limite de prazo inclusivo e assegurar que o primeiro resultado não é sobrescrito.
4. **Transporte** · Nos codecs offline, recusar troca de envelope, material revelado a uma testemunha, truncamento, campos escondidos, colisão de registros e índices inconsistentes. Conferir a conta das palavras e o limite do registro de apresentação.

## Fronteira com o jogo

O coordenador de confiança atribui ramo e revisão ao fato. Use [Capture::advance](<../../crates/engine/src/staging.rs>) com a fotografia acústica e as vontades na ordem do elenco. Ele executa [um único turno de FUT-10](<native-turns.md>), guarda o registro confirmado e oferece ao coordenador uma referência compartilhada por `turn()`. O chamador pode descartar a captura sem pedir frase alguma. A API não admite a construção de uma captura a partir de uma cópia de apresentação alterada.

O jogo pode registrar um comando de menu como proposta tipada e reapresentar essa mesma proposta ao repetir o turno. No consumidor falso, “pedir fiado” produz uma intenção de solicitar 90 unidades monetárias, com vencimento no segundo 1.200. O comando “pagar agora” está fora desse menu. A aceitação social continua dependendo do outro interlocutor. Autorizar uma transferência requer a operação econômica própria. Uma candidatura de apresentação jamais constitui uma proposta de jogo.

## Quem pode receber o quê

O coordenador escolhe a autorização e informa a versão positiva da perspectiva, o idioma, o estilo e um prazo lógico inclusivo. A autorização pertence ao coordenador e deve ser independente da resposta externa. Não exponha o seletor de papel, a captura, o registro completo ou o cache ao consumidor. A [GPU](<../../kernels/src/society/staging.rs>) projeta um pacote por autorização.

| Perspectiva | Material destacado para o jogo |
| --- | --- |
| Apresentador autorizado | [Speech](<../../crates/engine/src/scene/dialogue.rs>) com autor, máscara, ato, tom, tópico, intensidade, volume e objeto. IDs persistentes do falante, destinatário individual e pessoa mencionada. Em fala comercial, quantidade, principal, vencimento e versão. |
| Destinatário ou outra testemunha direta | Somente `Hearing::Direct` com o fato local, o tick e o tom interpretado. A frase original, as identidades e os valores comerciais ficam ausentes. |
| Fragmento | Somente `Hearing::Fragment` com fato local e tick. O consumidor mostra um murmúrio. |
| Ausência, ouvinte desconhecido ou ação sem voz | Nenhum pacote. |

A fonte de uma testemunha é o campo `hearing` do recibo pessoal da conversa. Mesmo um destinatário que recebeu termos pelo mecanismo de negociação só tem seu canal acústico nesta autorização de encenação. O apresentador usa a fonte original. A GPU escreve campos ausentes em todas as demais colunas. O adaptador compara o quadro inteiro com a fonte correspondente e recusa dados extras, inclusive um único detalhe em um fragmento. Conta, evidência de aceite, lembranças e diagnóstico de decisão ficam fora do protocolo.

## Resposta e frase pronta

O pacote possui uma chave formada por versão do esquema, ramo, revisão, fato mundial, versão da perspectiva, papel, observador, idioma, estilo e prazo. O relógio da apresentação é lógico e independente do tempo da vila. O exemplo solicita entrega até 40 e compara uma resposta em 40 com outra em 41. Ramo, revisão, fato e autorização continuam os da emissão original.

O jogo fornece um catálogo de frases parametrizadas. O adaptador externo pode ecoar a chave e o conteúdo e propor o rótulo ASCII `A` ou `B`. O cenário inclui português brasileiro e inglês, estilo formal e coloquial. Há duas formulações autorizadas por contexto e uma opção pronta. O consumidor recebe o resultado vinculado ao **pacote original**. Só deve expandir o modelo indicado, usando os IDs estáveis para resolver nomes na revisão correspondente e os campos inteiros para quantidades, valores e datas. O consumidor falso demonstra as frases do pedido de crédito. O catálogo completo e a interface gráfica pertencem ao jogo.

A GPU compara todas as colunas do eco. Um rótulo com mais de um byte conserva apenas a classe de comprimento e o primeiro byte no transporte. Até uma cadeia iniciada com `A` seguida de uma instrução é inválida. Não existe campo de prosa livre para recuperar, executar ou exibir. Esse protocolo evita depender de uma inferência semântica sobre prosa externa. Não há chamada de modelo, rede ou relógio de parede.

| Ordem de verificação de uma chave nova | Resultado |
| --- | --- |
| Recepção depois do prazo | `Late` |
| Falha sem retorno | `Missing` |
| Divergência do contexto ou do material | `Crossed` |
| Rótulo vazio ou fora do catálogo | `Empty` ou `Invalid` |
| Canal de testemunha | `Partial` |
| Escolha válida e completa | `Approved` |

As falhas entregam a frase pronta ao apresentador e a representação parcial à testemunha. Uma entrada de testemunha sempre traz `Murmur`, inclusive diante de uma resposta contraditória. A escolha externa fica limitada às frases do apresentador.

## Reenvio e armazenamento

`PresentationLog` mantém na ordem de confirmação até 32 chaves distintas. Ao reenviar a mesma chave e o mesmo material, a GPU devolve a primeira decisão. O recibo marca a reutilização. Uma resposta posterior não pode substituí-la. A mesma chave com material diferente causa conflito. Um novo contexto precisa de sua própria autorização. A GPU recusa uma chave nova quando a página está cheia. Falha de transporte ou de validação do quadro conserva a página anterior.

O coordenador pode exportar periodicamente as tentativas com `take_attempts()` para seu diário de apresentação, sem limpar o cache. Cada tentativa concluída inclui a entrada devolvida e 36 palavras privadas com o eco normalizado, instante de entrega, presença, classe de comprimento (zero, um ou ao menos dois bytes) e primeiro byte. Uma falha sem resposta usa eco vazio. Os reenvios também são registrados. Esses dados podem conter um eco rejeitado de outra perspectiva. Mantenha-os separados da saída destacada para o consumidor e do diário da simulação.

O programa 15 de [HCS1](<../architecture/adr/0100-society-pages.md>) ocupa uma linha por operação.

| Operação | Entrada em palavras de 32 bits | Resposta |
| --- | --- | --- |
| Projeção | 37, incluindo chave de 13, voz de 19 e canal de quatro | Zero ou pacote de 32 |
| Validação e cache | 70 mais 34 por chave já registrada, no máximo 1.158 | Pacote de 32, posição, frase e motivo, total de 35 |

## Conferência

Verifique os codecs com `cargo test --frozen -p hermeneutic-core --lib staging::tests`. O [consumidor falso](<../../crates/engine/examples/check_staging.rs>) e o [plano de chamadas](<../../scripts/metal/plans/staging.py>) usam blocos de 64, 128 e 256. Na revisão limpa, siga o [protocolo supervisionado](<native-metal.md#execução-local>) para executar `bash scripts/metal/qualify.sh staging DIRETORIO_NOVO SHA_BASE` com pasta nova fora da árvore. Use `python3 -B scripts/metal/record.py staging DIRETORIO_NOVO` para conferir os registros do perfil ensaiado.
