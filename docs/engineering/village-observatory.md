# OBSERV-01 — Vila no navegador

A aba Vila em `#/village` é independente do playground e da cena de conversa.
O [ADR 0073](<../architecture/adr/0073-village-observatory.md>) fixa a revisão visível.
A [fundação](<village-population.md>) e a [persistência](<village-storage.md>) usam o
servidor local e dispensam uma chave de inferência.

## Lista anterior aos testes

1. Criar sem chave. Verificar população, semente, composição manual e data na abertura.
   Recusar população, capacidade, data inexistente, data passada ou fora do horizonte.
2. Manter a revisão anterior enquanto a escrita de uma data está pendente. Pausar o avanço
   durante um lote e interromper antes do próximo. Separar a pausa da atualização visual.
3. Cancelar um avanço, recuperar pela última revisão confirmada e concluir o mesmo alvo.
   Rejeitar resposta de outra revisão, versão incompatível, bloco incoerente e concorrência.
4. Recuperar o ponto confirmado após perder a resposta de publicação. Reabrir com a cena ativa
   e preservar o hash da conversa. Uma consulta da vila deve conservar o hash e a agenda.
5. Navegar e operar pelo teclado nos temas claro e escuro em tamanho estreito e amplo.
   Conferir mensagens de estado, nomes acessíveis, tempo real da revisão e foco.
6. Medir a apresentação no navegador sobre uma revisão fechada e registrar no
   [relatório](<../evaluation/2026-12-22-observ-01-village-observatory.md>).
7. Na revisão de usabilidade, confirmar foco no calendário ao abrir uma campanha
   em tela estreita. Ao atingir o alvo, sugerir a primeira data do próximo ano,
   conservando a data alcançada no histórico. Manter o foco durante os lotes.
   Na revisão final de 50 anos, retirar a instrução de informar uma data posterior
   junto com o campo de destino e manter a identificação do fim do calendário.
8. Rejeitar uma resposta do worker cuja data escrita exceda o instante confirmado.
   Recusar também a reabertura quando ainda existir o último bloco, mas faltar um
   manifesto na cadeia de revisões do servidor.
9. Conferir que o início, o corte de até 90 dias e o destino dependem do pedido em
   curso. Uma resposta que salta o limite, troca o destino ou reinicia o percurso
   durante a retomada deve deixar a revisão anterior intacta.

## Uso

Abra a quinta aba, **Vila**. Preencha **Moradores** de 100 a 300 e **Semente** de
0 a 4294967295. Os campos usam números inteiros. Em **Configurar moradias e famílias**,
selecione um ou dois pais por menor e a capacidade de cada casa. O quadro de composição
é uma prévia. **Criar vila** publica a primeira revisão. Anote o código da campanha,
independente da semente. **Trocar vila** leva ao formulário de abertura.

O calendário começa em 01/01/0001. Informe um destino posterior, no formato dia/mês/ano,
até 01/01/0051. Fevereiro tem 28 dias em todos os anos desse perfil. **Avançar**
inicia um percurso até o destino. O progresso mede dias confirmados desde o início
do percurso sobre os dias pedidos. A revisão e a última data confirmada ficam visíveis
enquanto o próximo lote é calculado ou conferido. Ao abrir uma vila, o foco vai para
o calendário. Tab seleciona a data de destino. Ao concluir o avanço, o campo sugere o
primeiro dia do ano seguinte, se ainda houver tempo disponível.

- **Pausar avanço** encerra o percurso no próximo corte íntegro. **Retomar avanço**
  mantém o alvo e o denominador salvos.
- **Cancelar avanço** encerra a ordem depois da publicação em curso. A revisão já gravada
  permanece no arquivo. É possível escolher outro destino ou retomar o anterior.
- **Pausar painel** congela as contagens, os identificadores e a data da consulta.
  O relógio confirmado continua visível. **Atualizar painel** lê a revisão mais recente
  já entregue ao navegador. Nenhuma das duas ações envia comando ao motor.
- **Reabrir última vila** usa o código da última campanha confirmada neste navegador.
  **Abrir por código** funciona mesmo com armazenamento do navegador bloqueado. A
  reabertura deixa o avanço pendente em pausa até receber uma ordem explícita.

O Tab percorre links, tema, entradas, configurações de família e botões. Enter ativa os
botões. O contorno de foco e o texto das mensagens acompanham a escolha de tema.
A troca de revisão conserva a posição de leitura. O estado do avanço é comunicado por
texto e pela barra de progresso. As barras de idade acompanham uma tabela com a
quantidade legível de cada grupo.

## Limites do calendário

Cada campanha v1 usa `populationPreset` com a palavra alta da chave igual a 70 e a palavra
baixa igual à semente preenchida. O operador pode alterar dois parâmetros do perfil.
A data civil vem de TEM-01. O executor `FOUNDING_LIFE` usa `advanceLife` de VID-01
para reavaliar as posições funcionais, e `measureVillagePopulation` de VIL-01 para
medir os pessoa-dias do grupo fixo. Um lote cobre até 90 dias inteiros ou o intervalo
menor até o destino. O passo não usa o relógio da máquina.

O painel mostra o envelhecimento efetivo do grupo inicial. Os dados de lares, vagas,
oficinas e trabalhadores descrevem a fundação. A amostra não introduz nascimentos,
mortes, deslocamentos, trabalho efetivo ou pagamentos. A execução integrada de VIL-04
terá perfil e reprodução próprios. A aba atual só abre o ramo original local.
As histórias individuais, as projeções de personagem e as estatísticas econômicas
completas ficam para os consumidores seguintes.

## Protocolo e recuperação

Um worker dedicado inicia sob demanda. O envelope `{v: 1, id, command}` e as respostas
passam por esquemas estritos. Um ID crescente associa a resposta ao pedido pendente.
Uma resposta antiga não substitui uma data posterior. O cliente tem no máximo uma
escrita em andamento e solicita a continuação somente após receber o corte anterior.
Para cada ordem de avanço ou retomada, o cliente usa TEM-01 e o calendário da revisão
anterior para conferir início, corte e destino. Também valida os rótulos de data com
os segundos correspondentes. A barra conta dias do percurso inteiro, inclusive depois
de uma retomada.

| Comando | Entrada | Confirmação |
| --- | --- | --- |
| `CREATE` | Código técnico e composição | Abertura em zero, revisão 1 |
| `OPEN` | Código de campanha | Última revisão íntegra do arquivo |
| `ADVANCE` | Código, revisão esperada e data civil | Até 90 dias, limitado pelo alvo |
| `RESUME` | Código e revisão esperada | Próximo trecho do percurso anterior |

Cada revisão contém um bloco canônico de classe `HISTORY`. Nele ficam o formato 1,
o perfil, os parâmetros, o bloco de origem, os segundos de início, posição e alvo
e o hash da vida com relógio e origem. O hash de origem inclui as versões de VIL-01.
As cores, a pausa da tela e as datas formatadas ficam fora do arquivo. Não há
transmissão para um modelo.

O servidor recebe o bloco e confirma a publicação por `POST`, revisão esperada e
chave idempotente derivada do digest. O worker confere campanha, revisão, raiz,
assinatura do manifesto e tamanhos do recibo. Um erro mantém o último corte na tela.
Na reabertura, o worker valida o índice público e a referência do bloco, recalcula a
confirmação e solicita a cadeia ao servidor. A leitura da revisão verifica os blocos
e os manifestos anteriores no servidor. O worker confere a confirmação de cada
manifesto contra o índice, regenera a população e o estado de vida e compara a
reprodução canônica.
O hash detecta divergência acidental. O arquivo local pressupõe o servidor da campanha
sob controle do usuário.

A rota usa o [ramo original](<village-branches.md>) da campanha em
`/api/village/campaigns/<código>`. O atalho `ai-fantasy.village.last` guarda apenas
código, data e revisão vistos no navegador. A indicação da última confirmação local
fica separada da data verificada pelo servidor. Se a publicação perder a resposta,
use **Verificar arquivo**. Em conflito, reabra a campanha antes de emitir outro avanço.
Após uma falha no executor, recarregue e reabra a campanha por código. A saída da aba
encerra o worker, sem fechar a cena de conversa. Uma escrita já entregue ao servidor
pode ter terminado. A leitura do arquivo resolve essa situação.
