# Memória individual e história da vila (PSI-01)

## Contrato

O [arquivo](<village-archive.md>) conserva as ocorrências, as permissões e as
notícias. Um recibo em `VillageArchive.news` dá origem a um episódio privado.
Ter permissão para ler um campo, figurar na ocorrência ou constar na lista de
participantes não cria uma percepção. Os [encontros](<village-encounters.md>)
já gravam cópias para quem efetivamente participou ou ouviu.

O coordenador do motor constrói `indexVillageEpisodes` com a revisão do arquivo
e os registros individuais feitos no recebimento. A função valida os dados e
devolve um índice derivado. Somente o coordenador chama `read({ observer, at })`
com a identidade autorizada e o instante de decisão. A regra do morador recebe
apenas a projeção pronta. `villageEpisodeAt` resolve um apelido local dentro
dessa projeção. Um valor ausente ou inválido devolve `null`. O arquivo, o índice
e a leitura de auditoria de ARQ-01 ficam fora do estado que a regra consulta.

- O arquivista usa a leitura de ARQ-01 com pelo menos um campo visível
  autorizado para `ARCHIVIST`. O corte usa o instante da ocorrência e a
  visibilidade, inclusive em fatos reconstruídos depois. Vê tipo, instante
  e pares de atributo e valor com sua proveniência. Notícias privadas
  ficam de fora.
- O morador lê seus próprios recibos até o corte, em ordem de recebimento e,
  em caso de empate, de criação. Vê perspectiva, instante de recebimento,
  importância, fidelidade e os detalhes ainda disponíveis. Uma notícia retransmitida
  tem perspectiva `TOLD`. Autor da ocorrência, participantes, raiz, cadeia,
  outras versões, tempos do arquivo e identificação global ficam de fora.
- Os apelidos começam em 1 e são atribuídos após o filtro. Valem só nessa
  projeção. Obrigações conservam o identificador original da ocorrência no
  livro de contas, em `obligation.deadline.id`. A consulta do saldo é independente da lembrança.

## Estado e tempo

O documento de entrada `{ formatVersion: 1, impressions: [...] }` é esparso.
Cada linha contém `news`, `resident`, `importance` em pontos-base e
`reportedBy`, que pode ser nulo. A linha deve corresponder a um recibo único do
morador. A fonte nomeada só pode ser o destinatário da cópia imediatamente
anterior, quando a identificação foi percebida e registrada. Sem linha, a
importância vale zero e a fonte é anônima. Os consumidores não podem alterar
esses dados na consulta. O estado de aceitação começa em `UNASSESSED`.
A [revisão de crenças](<village-claims.md>) de PSI-02 lê os episódios
retidos e devolve a decisão em uma projeção própria.

A precisão inicial segue a [regra das cópias](<../architecture/simulation-model.md>).
Um relato retém 80% da fidelidade da cópia de origem no instante da transmissão.
A percepção original limita o alcance dos relatos seguintes. A cópia direta
admite os campos recebidos, um fragmento admite contagem e indicador, a
observação visual admite só contagem. Os detalhes apresentam atributo e valor,
sem sujeitos nem causas. A versão alegada expõe apenas o número recebido.

A calibração inicial é sintética e segue a hipótese de
[R07](<../planning/research-findings.md>). A tabela registra os limites e a
unidade de cada parâmetro.

| Regra | Parâmetro | Valor |
| --- | --- | --- |
| Meia-vida mínima | Importância zero | 1 dia de 86.400 segundos |
| Meia-vida máxima | `MAX_HALF_LIFE_DAYS` | 3.650 dias a 10.000 pontos de importância |
| Precisão mínima para nomear a fonte | `NAME_THRESHOLD` | 5.000 pontos-base |
| Precisão mínima para manter detalhes | `DETAIL_THRESHOLD` | 3.000 pontos-base |
| Precisão de um relato | `TOLD_FIDELITY` | 8.000 pontos-base sobre a precisão da fonte |

Em segundos inteiros, a meia-vida é
`h = (1 + div(3649 × importância, 10000)) × 86400`. Com o tempo desde o
recibo, a precisão cai para `div(precisão inicial × h, h + tempo)`. O cálculo
sempre parte do recibo. Abaixo de 5000 a fonte perde o nome. Abaixo de 3000
desaparecem a versão e os detalhes. Em zero a projeção omite o episódio.
O índice se reconstrói com a mesma revisão do arquivo e o mesmo documento de
impressões. Uma consulta posterior não apaga nem altera o corte anterior.

No instante em que o morador recebe a notícia,
[PSI-03](<village-emotions.md>) consulta essa projeção para atribuir uma
reação a uma situação ou a um informante reconhecido. A expressão externa
omite a lembrança e a identidade do informante.

## Falhas e limites

A revisão deve passar por `parseVillageArchive`. Uma falha vira
`INVALID_ARCHIVE`, sem divulgar a referência inválida a outro leitor. Impressões
de recebimento inválidas produzem `INVALID_IMPRESSIONS`. Um
pedido com formato inválido, instante negativo ou observador desconhecido
produz `INVALID_READ`. Um leitor válido sem notícia tem uma lista vazia.

O índice é derivado e não muda o formato dos checkpoints. Se houver
impressões adicionais, o coordenador precisa conservar o documento junto
da revisão do arquivo para reproduzi-las. Classificar um relato como aceito,
escolher o ato seguinte e calcular o risco de uma decisão ficam com os
consumidores do estado.

## Lista de testes antes da implementação

1. Guardar 51 recibos de uma pessoa e reabrir, após vinte anos, um episódio
   importante da infância. Comparar a reconstrução com a primeira leitura.
2. Esquecer o valor e depois a existência de um empréstimo sem mudar o arquivo,
   a referência, o direito, a dívida ou o saldo após pagamento parcial.
3. Enfraquecer um relato cuja fonte era conhecida. Confirmar o resumo exato sem
   autor, origem, versão alheia ou acesso por identificador a outra cópia.
4. Conferir que a permissão sem recibo não produz lembrança e que a visão do
   arquivista respeita os cortes e as permissões dos campos.
5. Repassar um fragmento sem ampliar o alcance. Repassar uma impressão fraca
   sem restaurar o detalhe. Verificar que leituras em dois intervalos de doze
   horas e em um de vinte e quatro horas produzem o mesmo resultado.
6. Recusar arquivos adulterados, atribuição de fonte impossível, impressão
   duplicada, versão desconhecida e cortes ou observadores inválidos.

Os cenários adicionais ficam no [backlog de testes](<test-backlog.md>).

## Cenário de integração com LAR-03

Abrir a cena de duas pessoas de LAR-03 às 25.200 s com as sementes de elenco
11 e de cena 23. O morador 0 sussurra ao morador 1. O morador 2 chega seis
segundos depois. Conferir as visões ao fim da fala, após três dias e após
a reabertura do mesmo arquivo. O ouvinte retém detalhes inicialmente e perde
a precisão. O recém-chegado nunca recebe o sussurro. Os hashes das entradas
e da reconstrução devem coincidir.

O [cenário reproduzível](<../../eval/village/episodes/README.md>) fixa os
instantes e o comando de observação. O [relatório de verificação](<../evaluation/2026-12-22-psi-01-village-episodes.md>) compara os resultados.
A [decisão arquitetural](<../architecture/adr/0051-village-private-episodes.md>)
registra os custos da reconstrução e o limite de acesso do decisor.
