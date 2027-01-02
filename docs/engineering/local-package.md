# EXE-02 · Pacote local da vila

## Plano anterior à distribuição

O pacote abre a vila de [CAL-02](<village-calibration.md>) no Apple M1 de 16 GiB. A instalação contém o mundo inteiro já formado, o servidor de jogo e o executor Metal com as operações de partida. A licença MIT e as instruções acompanham o conjunto. O programa de autoria, a ferramenta de análise e o ambiente de desenvolvimento ficam com o criador. O [ADR 0101](<../architecture/adr/0101-authored-worlds.md>) define a fronteira de distribuição.

Reservar uma vila de 100 moradores na semente 98711, 100 porções iniciais, 4.096 insumos e caixa de 1.000.000. Manter os tempos de viagem, o calendário, as três oportunidades de emprego, 16 ciclos por turno, preços aprendidos, crédito, oficina, desgaste e conversas do ensaio regular. A semente 98713 permanece reservada para [MVP-01](<society-dag.md#mvp-01>). Repetir nas três larguras e nos quatro modos de qualificação. Cada repetição precisa satisfazer todos os critérios.

1. **T1 · Instalação limpa.** Formar a vila uma vez na GPU com a ferramenta interna e conservar a abertura. Executar pelo menos três dias pela API do servidor instalado em pasta privada, sem acesso ao projeto por caminho relativo e sem compilador no caminho de busca. Comparar as decisões, os recibos privados e a continuação com a execução interna da mesma vila. Conferir as posições, a representação e as permissões da [sessão de UNI-03](<local-session.md>). Recusar respostas truncadas, misturadas ou fora do contrato. A instalação precisa encerrar sem deixar outro serviço rodando.
2. **T2 · Resposta física.** Interromper a primeira viagem autorizada a partir da abertura. Só uma reserva nova com preço positivo coberto integralmente pode ser delegada. Conferir que a escolha é feita na GPU. Esperar o retorno do jogo sem avançar o relógio por tempo real. No controle, confirmar a chegada. Na intervenção, bloquear a ida e seguir a cobrança, a custódia e o plano seguinte. Reenviar a mesma resposta e uma resposta contraditória. Exigir um único efeito, proteção contra respostas de outro ramo e diferença contábil zero. Recusar comandos de edição, troca de fórmula, geração, calibração e exportação parcial. Conferir as bibliotecas incorporadas e os pontos de entrada dos executáveis.
3. **T3 · Mudança de instalação.** Usar o formato de [EXE-01](<society-dag.md#exe-01>) para publicar um corte com a resposta ainda em aberto. Encerrar o processo. Transferir o pacote completo e o corte para outro diretório privado no mesmo perfil. Tornar a instalação anterior indisponível. Conferir os arquivos transferidos e iniciar outro processo. Exigir a mesma pendência e o mesmo histórico. Reproduzir a resposta, o reenvio e o futuro do respectivo ramo. Recusar cortes alterados, trocados, incompletos e incompatíveis antes de publicar estado.

A lista de testes inclui o orçamento de formato, as identidades de versão, o caminho sem GPU, os saldos de cada pessoa, as capacidades de cada fase, os limites de mensagens e a recuperação depois de uma recusa. Usar gravações e testes de contrato para o host. Somente o resultado no dispositivo qualifica a partida. Registrar qual foi a primeira viagem elegível. Se não houver tentativa válida ou se o limite de segurança for atingido, a passagem fica sem aceite.

Duas instalações no mesmo computador testam a independência de pastas e processos. A troca de computador, a assinatura comercial, a resistência à adulteração por quem controla o sistema operacional e a migração para outro fabricante de GPU ficam fora da prova.

## O que vai na instalação

O criador usa o [mapa de referência](<../../crates/engine/examples/check_households/map.rs>) e o executor completo para formar o mundo. [`Origin::seal`](<../../crates/engine/src/package.rs>) grava a formação em HCU1 e exige que a leitura reconstrua o mercado original inteiro. A receita fixa identifica o mapa com quatro locais e seis trechos, os calendários, a comida inicial, os preços e as ofertas de emprego. Cada linha inclui conta, casa, local, horário, aptidões, ferramenta e quatro palavras de sorteio do morador. Uma incompatibilidade entre o mundo formado e o perfil impede a emissão.

O [instalador do ensaio](<../../crates/engine/examples/check_package/installation.rs>) leva estes cinco arquivos.

| Arquivo | Função |
| --- | --- |
| `hc-game` | Servidor nativo. Abre os dois arquivos vizinhos por caminho relativo ao próprio executável. Recebe linhas pela entrada padrão e envia respostas pela saída padrão. |
| `hc-guard` | Cópia do executor restrito `hc-play`. Cada processo atende a uma única submissão protegida. |
| `world.hcu` | Formação imutável. Não contém comandos de autoria. |
| `README.md` | [Manual de jogo e transferência](<../../crates/engine/examples/check_package/README.md>). |
| `LICENSE` | Licença MIT do projeto. |

O [executor de partida](<../../crates/driver/src/device/metal/play.rs>) só aceita `--metal-worker`, uma linha de entrada, larguras 64, 128 e 256, programas de calendário e produção no trabalho 4 e dez programas sociais no trabalho 14. A lista inclui agenda, biografia, evocação, sessão, turnos, prática, lares, reparo, boletins e qualidade. A autorização, a validação da resposta e a supervisão de recursos seguem o transporte Metal do projeto. O [controle da distribuição](<../../scripts/metal/delivery.py>) confere os dois executáveis, as bibliotecas incorporadas e as cópias A e B por modo, tamanho e SHA-256.

## Fronteira com o jogo

O terminal ou o cliente local inicia o servidor em uma pasta privada de partida, separada da instalação. O protocolo aceita até 256 bytes ASCII imprimíveis por linha, com LF, um espaço entre campos e números inteiros decimais sem preenchimento. A perspectiva fixa é a de apresentador. `CAPS` informa lugares e operações. `STATUS` consulta o corte. `LOCATE` valida posição e foco separadamente no programa de [UNI-03](<local-session.md>). A câmera não recebe acesso ao caixa individual nem às lembranças. `DAY` avança uma jornada com chegadas normais. `WAIT` abre a janela física do próximo dia. `NEXT` lê as passagens autorizadas e `REPORT` responde à viagem. `SAVE` publica uma cópia e `QUIT` encerra. `ERR` recusa uma entrada. Uma falha de execução ou gravação interrompe o processo.

A [agenda de apresentação](<../../crates/engine/src/game/session/village/agenda.rs>) usa somente os bilhetes novos do mercado. A GPU recebe até 48 propostas, um lugar de apresentação em comum e o preço e a reserva reais de cada bilhete. A prioridade favorece a saída mais cedo para o encontro das 4 h. A agenda usa outra sequência de sorteios e não cobra a viagem. Uma resposta de chegada ou bloqueio precisa coincidir com o ramo, a revisão, a ação e o segundo do encontro. O programa de mercado decide as consequências uma vez. Na ausência de concessão, o dia segue com a rotina normal. Um reenvio idêntico devolve o aviso original mesmo após o fechamento do dia. Uma resposta contraditória é recusada.

## Continuação e privacidade

A [sessão privada](<../../crates/engine/src/package/session.rs>) guarda a formação e os comandos aceitos em ordem, incluindo cada bifurcação. O [registro por operação](<../../crates/engine/src/local/ledger.rs>) inclui as palavras enviadas e as respostas da GPU para todos os programas usados na partida. Captura inclusive a agenda, os próximos sorteios e as reações que ninguém viu. Cada alteração aceita publica `live.hcu` antes de responder. Consultas, recusas e reenvios não acrescentam eventos. O processo mantém uma trava exclusiva na pasta e verifica os bytes da última gravação antes da troca atômica. Uma falha de comunicação após gravar permite reenviar a mesma resposta ao reabrir.

O servidor lê a cópia, confere o perfil e a igualdade com o mundo instalado e repete os comandos na GPU. Só expõe a sessão se o histórico inteiro produzido coincidir byte a byte. Isso custa tempo proporcional ao passado reconstruído. Um corte no meio da viagem mantém a chave e o pedido. `--resume --fork 2` emite uma nova chave no ramo 2. O responsável pela partida deve escolher um número inédito maior que o do pai. Manter o pacote e os cortes completos em armazenamento confiável. A soma de verificação detecta danos acidentais e não autentica o remetente.

O recorte comporta 30 dias, até 256 alterações de sessão, uma única viagem delegável por dia e 16 MiB por corte. O servidor reserva espaço na contagem para os pedidos e respostas físicos dos dias restantes. `SAVE` aceita 100 posições, de 0 a 99, sem substituir uma cópia existente. Esses salvamentos pertencem ao jogador e não entram no descarte de compilações.

## Qualificação do pacote

O [consumidor](<../../crates/engine/examples/check_package.rs>) compara sete execuções em cada largura. A primeira dupla usa a biblioteca interna após a formação. A segunda usa a instalação A. Na terceira dupla a instalação B reabre a pausa transferida de A. A sétima execução retoma em B uma resposta de bloqueio já gravada, antes do reenvio. Cada execução confere três dias e compara o histórico do respectivo caminho. O consumidor aguarda a primeira resposta a `CAPS` antes de ler um corte privado. A criação do processo pode ocorrer muito antes do fim da retomada. Os processos instalados só têm utilitários de sistema no caminho de busca. O pacote fica intacto quando A volta a ficar disponível.

O [plano](<../../scripts/metal/plans/package.py>) exige nove despachos de formação e sete sequências de 74 por largura. São 1.581 despachos em cada modo. A execução comum e a validação de shaders usam os mesmos executáveis. O balanço mede os dois executores com sondas. A passagem de margens também recompila o supervisor do servidor. O executor completo permanece no laboratório para a formação e os controles independentes. A entrega utiliza a compilação comum com o mundo da largura 256 depois de comparar as três instalações de referência.

O [recibo de EXE-02](<../evaluation/poc/EXE-02.md>) identifica os componentes da entrega e os controles dos dois ramos.
