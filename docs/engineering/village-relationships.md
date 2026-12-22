# Relações dirigidas ao longo do calendário · DIL-02

## Regra v1

Para cada morador e contraparte, o coordenador reconstrói um histórico privado
até um instante inclusivo. A revisão de versões de [PSI-02](<village-claims.md>)
determina o que o morador acreditou a cada entrega e retirada. Nunca importar
o diagnóstico do arquivista ou as pontuações da contraparte. A primeira aceitação
da versão adversa em cada proposição reduz a confiança do ofendido em 1 500
pontos e abre dívida moral. A reputação local do autor cai 1 000 pontos por
episódio ativo durante 30 dias de 86 400 segundos. A fronteira final é exclusiva.
Uma testemunha identificada distinta com novo apoio suficiente reabre a janela
do conflito. O histórico guarda o dano mesmo após retratação. A confiança
permanece estável sem evidência posterior. Os valores são hipóteses de ensaio,
na escala bipolar do motor.

Uma promessa de reparação só é elegível após dano percebido. É preciso ouvi-la
diretamente como único destinatário em [DIL-01](<village-exchanges.md>) e
confirmar aceite por decisão própria. Recusar fecha o canal. Apenas o destinatário
pode abri-lo ou autorizar um terceiro específico a mediar. Um relato desse terceiro
sobre a contraparte permite considerar resposta ao mediador e esperar.
O perdão é pessoal e independe de aceite, abertura, quitação e confiança.

Uma transferência integral de moeda entre contas individuais, aplicada por LAR-04
após o aceite e confirmada pessoalmente, pode cumprir uma promessa e render
500 pontos uma vez. Uma reparação assim comprovada quita a dívida moral
daquela proposição. O perdão é registrado à parte. Uma nova leitura ou operação
não repete a recompensa. A resposta percebida pelo próprio autor vem da
[consciência de MEN-05](<village-principles.md>). O perfil não cria fatos,
decisões, transferências, sorteios ou falas.

Os [controles emparelhados e a lista de testes](<../../eval/village/relationships/README.md>)
precedem a coleta.

## Contrato de leitura

`villageRelationshipAt(context, request, at)` recebe o corte fechado em segundos.
A versão 1 da solicitação é estrita. O titular `resident` e a contraparte `other`
devem ser diferentes. `since` abre o registro com a confiança inicial `trust`
entre −10.000 e 10.000. Os identificadores são inteiros não negativos.
A configuração do coordenador conserva duas listas.

- `disputes` associa uma proposição pessoal positiva de PSI-02 à versão
  adversa e à pessoa atingida. A associação é uma regra explícita de cenário.
  O observador pode ter opinião sobre a contraparte sem ser o ofendido.
  Apenas este último sofre a perda de confiança e pode perdoar a dívida.
- `promises` associa um número positivo a uma emissão de DIL-01 por
  `meeting` e `archiveFact`. A proposição identifica a reparação.
  Um valor nulo identifica um compromisso independente. Repetir assunto,
  número de promessa ou emissão em duas linhas recusa a configuração inteira.

O contexto reúne o arquivo das decisões locais, o índice de versões, as
emissões gravadas e, quando disponíveis, o livro de LAR-04 e a consciência
de MEN-05. O coordenador entrega objetos produzidos pelas respectivas
operações na mesma revisão. O arquivo é validado na entrada. Nenhum
identificador de fato interno, intenção omitida, diagnóstico ou plano
da contraparte entra no resultado. Um remetente reconhecido aparece como
fonte histórica da versão que o titular recebeu.

O método de coordenação `revisionTimes` do índice de alegações recebe a
mesma consulta de `read`. Lista apenas os instantes das entregas dessa
pessoa e proposição com detalhes acessíveis na chegada e de suas retiradas
vinculadas até o corte. As datas iguais entram juntas. A consulta em cada
data usa a regra de evidência de PSI-02, inclusive memória fraca, ecos e
dúvida. `revisions` guarda as mudanças de versão nas entregas.
`version` expressa o juízo presente, que pode ter perdido o detalhe
mesmo sem nova entrega.

A primeira aceitação adversa registra `hurtAt`. A chegada de fonte nova
identificada para a versão adversa aceita atualiza `flaredAt` e reinicia a
janela de reputação e conflito. Cada fonte conta uma vez por proposição.
Um eco, a retirada de apoio ou a passagem do tempo não retiram de novo
a confiança. Cada alteração de confiança e a soma de reputação respeitam
os limites bipolares.

## Decisões e confirmação privada

O motor consolida cada escolha ou comprovação como fato de tipo
`OBSERVATION` ou `OCCURRENCE` sob a autoridade `ENGINE`. Um relato
feito por outra pessoa não substitui esse registro. O arquivo contém
uma cópia direta, de profundidade zero, para o próprio titular. Os quatro campos são de origem `DIRECT_HISTORY`, visíveis a ele e
com sujeito `RESIDENT` igual a ele. `AMOUNT` identifica a contraparte.
A decisão exige que percepção e recebimento coincidam. Para a prova de
transferência, o recebimento pode chegar depois da percepção. As demais
cópias não alteram as permissões ou a dívida.

| `FLAG` | Escolha ou observação | `TERM` | `VALUE` |
| --- | --- | --- | --- |
| 8020 | Fechar contato | 0 | 0 |
| 8021 | Reabrir contato direto | 0 | 0 |
| 8022 | Autorizar apenas mediação | 0 | Terceiro |
| 8023 | Aceitar promessa percebida | Promessa | 0 |
| 8024 | Recusar promessa percebida | Promessa | 0 |
| 8025 | Perdoar a ofensa | Proposição | 0 |
| 8026 | Receber comprovação da transferência | Promessa | Operação |

No mesmo segundo entram primeiro as revisões, depois a escolha do canal,
as falas e as decisões 8023–8026 nessa ordem. Os desempates usam a chave
do assunto e o valor ou a chave do encontro e da emissão. Uma escolha
contraditória de canal no mesmo corte, respostas incompatíveis para a mesma
proposta ou duas leituras diretas distintas da mesma emissão recusam o
histórico. Repetições idênticas são idempotentes.

A promessa de moeda precisa da interpretação direta de `OFFER` com objeto
`PROMISE` e termo `PAYMENT`. O autor é a contraparte e o titular é o
único alvo. Uma reparação exige dívida aberta naquele instante. O aceite
vem em segundo posterior à fala. A operação `TRANSFER` precisa ocorrer
depois do aceite e até a percepção do recibo. Conferem-se moeda, quantidade
integral e titularidade individual da origem e do destino. Uma conta
doméstica compartilhada não prova quem agiu. A primeira confirmação válida
consome a operação e a oportunidade de reparar. O registro conserva o
instante, o número da operação e a resposta da pessoa. Crédito, parcelas e
renegociação dependem de ECO-06.

## Autorização conjunta e limites

Cada titular começa disposto à conversa direta. `options` mostra a sua
própria disposição e sempre inclui esperar. `canDiscussDirectly(a, b)`
é de uso exclusivo do coordenador. Exige leituras recíprocas no mesmo
instante e autorização direta nos dois lados. Mesmo sem notícia da recusa,
quem tenta falar não pode passar por cima do limite. A operação não concede
presença, atenção, movimento ou turno. As verificações de LAR-03 continuam
obrigatórias. A fala de um mediador precisa ser um `TELL` diretamente
ouvido, destinado só ao titular e sobre a contraparte.

No sentido do autor, `ownRepairs` conserva a ruptura, a tentativa e a
resposta de MEN-05 somente a partir das respectivas entregas privadas.
A resposta que o autor ainda não recebeu continua pendente. A visão do
destinatário independe da consciência alheia. A decisão de perdoar mantém
separadas a dívida, a permissão de contato e a confiança.

O [ADR 0084](<../architecture/adr/0084-village-relationships.md>) registra
a decisão. O [relatório](<../evaluation/2026-12-22-dil-02-village-relationships.md>)
inclui os controles negativos e o custo de reabrir as entradas.
