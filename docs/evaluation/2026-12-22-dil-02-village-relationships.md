# DIL-02 — Reencontro, reparação e confiança

## Condições do ensaio

Usamos a revisão `01cbc99` com as alterações de DIL-02 em 22 de dezembro
de 2026. Executamos o [roteiro](<../../eval/village/relationships/README.md>)
com Node 24 no Mac mini e um trabalhador. Os perfis, as regras dos encontros,
as versões pessoais, o arquivo, a consciência e o livro estão na versão 1.
As entradas são sintéticas. A [especificação](<../engineering/village-relationships.md>)
fixou os efeitos antes do primeiro ensaio. Os números ilustram o comportamento
da regra. Não estimam frequências ou relações humanas reais.

A casa abriu com as sementes 101 e 202. A reflexão usou 17 e 23.
O encontro 19 usou elenco 11 e cena 23. A chave da escolha do autor
foi 123 e 456, causa 17. O perfil de MEN-05 manteve a convicção 80 e
a ameaça ao dependente 2. O destinatário da promessa é o amigo 4.
O histórico social não consome novo sorteio. O relógio começou no corte
86.399 e terminou com o reencontro em 2.764.800, 31 dias após a notícia.

## Resultados emparelhados

| Controle e intervenção | Esperado antes da execução | Observado |
| --- | --- | --- |
| Retirar a versão 1 apenas para 4 | Manter o dano e a história de 5 | Somente 4 passou à dúvida. A confiança dele permaneceu em 2.500 |
| Informar ou omitir o reencontro com testemunha identificável | Reativar conflito sem nova perda de confiança | A reputação local voltou de 0 a −1.000 com a fonte 2. A confiança continuou em 2.500 |
| Mesmo diário, sem e com recibo local da operação 22 | Gratificar uma só confirmação | A confiança passou de 2.500 a 3.000. A repetição conservou o resultado inteiro |
| Perdoar ou aceitar sem prova | Nenhum bônus automático | Os dois braços ficaram em 2.500. Com perdão e prova chegaram a 3.000 |
| Recusar em 86.420 e reencontrar após 31 dias | Preservar a recusa | Só restou esperar. A abertura explícita do titular devolveu a opção de falar |
| Autorizar o terceiro 0 entre 4 e 5 | Habilitar somente uma resposta ao mediador | O relato sobre 5 habilitou responder a 0 ou esperar. Sem autorização restou esperar |
| Entregar a recusa ao autor dez segundos depois | Adiar apenas o conhecimento do autor | A tentativa 9 ficou pendente em 86.429 e apareceu recusada em 86.430. A projeção de 4 permaneceu idêntica |

A primeira versão aceita reduziu a confiança de 4.000 para 2.500 em
86.400. O observador 5 conheceu a versão e preservou sua confiança inicial.
A retratação posterior preservou o registro do dano inicial.
A possibilidade de esperar sobreviveu em todos os canais. A autorização
conjunta recusou leituras em cortes diferentes e impediu contato no instante
da recusa privada, antes da entrega da resposta ao autor.

## Primeiras diferenças

Os três pares abaixo tiveram hashes iguais no segundo anterior. As colunas
comparam as leituras privadas no primeiro segundo divergente.

| Intervenção | Intervalo inclusivo | Controle | Com entrega |
| --- | --- | --- | --- |
| Retratação | [86.401, 86.401] | `002b775180ce8485` | `946f0f18e0008bbc` |
| Recibo pessoal | [86.450, 86.450] | `d8a3ac4863d87aed` | `95b47768d323d91f` |
| Relato tardio | [2.764.800, 2.764.800] | `00274ce65f1e5b17` | `aa1223d80723ec22` |

O amigo recebeu a promessa de 10 moedas em 86.410 e aceitou em 86.420.
A transferência ocorreu em 86.440. Em ambos os braços o saldo já havia
mudado dez segundos antes da diferença na confiança. O controle sem
recibo manteve a dívida moral aberta. A execução comprovada quitou essa
dívida sem conceder perdão.

### Quando a testemunha já não se lembra

No primeiro ensaio do roteiro, o segundo observador havia percebido a
ocorrência em 86.400, com importância zero. Após 31 dias, repassar a versão
já não transmitiu detalhe suficiente. PSI-02 devolveu `NO_EVIDENCE` e o
conflito continuou inativo. A previsão de reativação falhou nesse braço.

Mantivemos esse resultado e registramos um controle adicional antes da
nova execução. O teste original do motor usava uma percepção recente.
No roteiro seguinte a fonte 2 conheceu a ocorrência em 2.764.799 nos
dois braços principais. Variamos só a entrega ao titular no segundo seguinte.
O relato com origem identificável reabriu o conflito. A ausência do relato
e o relato sem detalhe conservaram a inação. Nenhum limiar de memória ou
de aceitação foi alterado.

### Regressões e reabertura

A primeira implementação neutra falhou nos 11 casos do motor, na exportação
pública e no ensaio. Depois do primeiro verde, três controles adicionais
falharam. Um recibo percebido antes da execução e entregue depois podia
provar a transferência. A última versão persistia mesmo após perda do
detalhe. Uma entrega sem conteúdo acessível revelava a existência da
proposição. A correção passou a conferir a percepção da prova, reavaliar
a memória atual e filtrar a linha do tempo por entregas úteis. A verificação
conjunta de contato também falhou antes da correção. Um último controle
reproduziu uma alegação de aceite com os campos da escolha privada e
assinada pela contraparte. Exigir o registro da autoridade do motor impediu
que esse relato quitasse a compensação.

O ensaio terminou com o último par previsto. A abertura teve assinatura
`ffc6eac73cf271ed`. O resumo final e a reabertura produziram
`2b530eeae2fd91b8`. A reabertura passa os documentos por JSON,
refaz os índices e as emissões e permuta a lista de encontros.
A primeira série de 20 repetições teve média de 39,85 ms e p95 de
48,17 ms. Após a revisão da autoridade das decisões, repetimos a
medida. A média foi de 33,87 ms e o p95 de 43,06 ms, pelo 19.º valor
ordenado. O processo atingiu 200 MiB. Cada repetição após o aquecimento
inclui as duas leituras completas do roteiro. A variação entre as
séries não demonstra ganho de desempenho.

Com um trabalhador, passaram 116 testes em 13 arquivos. A cobertura
focada dos módulos de relacionamento e de alegações do motor foi
de 99,61% das linhas e 85,56% dos ramos. Incluindo o roteiro e as
entradas de relacionamento, foi de 97,11% e 84,56%, respectivamente.

## Como repetir e reverter

Execute `node scripts/eval/village-relationships.ts` a partir da raiz.
O [código do roteiro](<../../scripts/eval/village-relationships.ts>) mede
a repetição. Os [testes](<../../packages/engine/src/village/relationships.test.ts>)
incluem transferência com titular trocado, valor incorreto, prova futura,
duas promessas para a mesma operação e reabertura permutada.

O domínio medido reúne uma dupla principal, uma dupla de mediação e
compensação integral em moeda entre contas individuais. Ele exclui
renegociação, avaliação humana e projeção de desempenho anual.
Em caso de divergência, preservar os documentos, as entradas, a primeira
diferença e o último corte íntegro. Suspender a leitura dirigida e retirar
por PR as novas projeções, exportações e a consulta de datas. DIL-01,
PSI-02, MEN-05 e o livro mantêm seus históricos de origem.
