# ADR 0061 — Encerrar a exposição e conservar as obrigações de quem morre

- **Status** Proposto
- **Data** 2026-12-22
- **Relacionado** VID-06, [direção da vila](<0033-village-and-world.md>),
  [família](<0050-village-family.md>), [capacidade e cuidado](<0056-village-health.md>),
  [R09](<../../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>)

## Contexto

Um corte de consulta durante uma doença pode mudar a trajetória se cada
consulta fizer outro sorteio. Uma baixa administrativa pode simultaneamente
esconder uma dívida e revelar uma morte a uma pessoa distante. A passagem
do tempo, o encerramento da agenda e a notícia têm efeitos distintos.

## Decisão

1. Sortear um limiar por pessoa e abertura. Descontar a exposição inteira
   em cada trecho com taxa estável até a primeira passagem. A prioridade
   de choques explícitos e os endereços dos desempates estão no
   [perfil v1](<../../engineering/village-mortality.md>).
2. Publicar um único óbito. Cortar a atividade em curso e retirar ofertas
   futuras. Anexar ao espólio os direitos, os saldos, as obrigações,
   os créditos integrais vencidos e as pessoas que dependiam de cuidado.
   O histórico de filiação continua disponível depois dessa transição.
3. Acrescentar ao vocabulário do arquivo o campo `DEATH_NOTICE`, legível
   em fatos pelo arquivista. Para moradores, o acesso passa pelo recibo
   de notícia. Manter os outros campos e a leitura de documentos antigos.
   Um leitor anterior que desconhece o atributo recusará o novo documento.
4. Validar a composição antes de publicar qualquer saída. O coordenador
   mantém a abertura, o plano e o fato da campanha, junto com o arquivo
   que recebe sua própria sequência de identificadores.

## Consequências e reversão

A janela individual pode ser consultada de novo sem modificar o passado.
O replay tem custo proporcional aos livros verificados e aos cortes de risco.
O perfil sintético tem resolução finita. A sucessão e a realocação de cuidado
recebem pendências explícitas. A operação não transfere propriedade sozinha.

Para reverter, guardar o diário e os recibos com o leitor compatível e
reabrir a última versão anterior ao primeiro óbito desse perfil. Não retirar
o atributo de uma ocorrência gravada. O [caso dirigido](<../../../eval/village/mortality/README.md>)
e o [relatório](<../../evaluation/2026-12-22-vid-06-village-mortality.md>)
registram o procedimento de verificação.
