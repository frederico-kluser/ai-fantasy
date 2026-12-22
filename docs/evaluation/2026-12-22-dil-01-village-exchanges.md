# DIL-01 — O que cada pessoa entendeu antes da narração

Em 22 de dezembro de 2026 a revisão partiu de `da75936`, com LAR-03,
MEN-01 e MEN-02 integradas. O [contrato](<../engineering/village-exchanges.md>)
e o [ADR 0076](<../architecture/adr/0076-village-exchanges.md>) descrevem o
perfil 1. O encontro, o arquivo, a projeção, o livro e o complemento
semântico usam esquemas v1. O [caso sintético](<../../eval/village/exchanges/README.md>)
usa elenco 11 e cena 23. O sorteio `HEAR_FRAGMENT` do personagem local 2
recebe valor 1 ou 0 como controle registrado. Nenhuma inferência,
narração ou decisão humana em tempo de execução entrou no ensaio.

## Privacidade das cópias antigas

A pessoa 0 sussurrou um pedido à pessoa 4 no segundo 86.400. A pessoa 5
estava a duas células de distância. Antes da mudança, os três testes
de regressão falharam. Tanto a projeção do fato quanto a da cópia
podiam levar `AMOUNT`, `COUNT`, `FLAG`, `TERM` e `VALUE` ao leitor
parcial. O campo `TERM` identificava o ato e `AMOUNT` contava os ticks.
A cópia retransmitida também carregava os cinco campos.

| Controle | Campos da evidência interna | Campos autorizados previstos e observados | Hash do arquivo |
| --- | ---: | --- | --- |
| Fragmento ouvido | 5 | `COUNT` e `FLAG` no fato e na notícia | `8b2674f87965a814` |
| Assinatura vista | 5 | Somente `COUNT` no fato e na notícia | `96f104d8c2993d89` |
| Recepção direta | 5 | Os cinco no fato e na notícia | Mesmo arquivo da emissão correspondente |

A correção utiliza a perspectiva no momento da consulta. As cópias
v1 originais continuaram legíveis, com os mesmos hashes após validar
e reabrir o JSON. A retransmissão do fragmento para a pessoa 4 levou
somente `COUNT` e `FLAG`. A própria cópia direta dela permaneceu
com cinco campos. Os 58 testes de arquivo, memória, encontro, fala
e integração do primeiro mês passaram após a correção. Nos testes de
LAR-07, a retratação e a interrupção de 15 segundos conservaram as
condições observadas anteriormente.

## Pedido, alternativas e desembolso

O hash da decisão na abertura foi `52c7c7bf41c63531` e permaneceu igual
depois da conversão. A emissão, a agenda e os sorteios da conversa
continuaram com a revisão de origem. O hash do registro semântico
foi `5cb036c09ea85af9`. Reabrir o complemento e o arquivo, preservando
o restante da mesma decisão validada, produziu `5cb036c09ea85af9`.

| Controle | Previsão | Observação |
| --- | --- | --- |
| Partes do empréstimo | Pedido de 100 da moeda 0 por dez dias | Autor 0 e alvo 4 entenderam os mesmos termos |
| Trocar 100 por 900 | Mesma ficha parcial | O conteúdo mudou para o alvo e ficou nulo para a pessoa 5 |
| Gesto junto do pedido | Testemunha vê a assinatura e ignora o acordo | `signature` verdadeiro, conteúdo e tom nulos tanto em `FRAGMENT` quanto em `SEEN` |
| Leitor 2 ausente | Sem acesso | Ficha nula, igual à leitura feita antes da entrega |
| Omitir outra dívida e associar agenda e hipótese privadas | Ouvintes preservam suas leituras | A troca não alterou as leituras de 4 e 5. Uma revisão de outra pessoa foi recusada |
| Interrupção em 86.407 | Preservar o ato de dez segundos | Um tick concluído, um cancelado, dois segundos de resto. O fato emitido permaneceu igual |
| Oferta de promessa e relato de pagamento | Sentidos distintos sem crédito | `PROMISE` e `REPORT`. O relato não comprovou nem mesmo um lançamento de igual quantia |
| Cobrança 77 após sete segundos de conversa | Silêncio possível sem quitação | `SILENCE` do autor no segundo 86.415, sem divulgar a cobrança. O intervalo coletivo separado só ficou visível após cinco segundos |
| Ordem de empréstimo 22 em 86.420 | Mover 100 da conta 1 à 0 | A conta 1 caiu de 130 para 30 e a conta 0 subiu de 20 para 120. A obrigação 0 vence em 950.400 |

O livro começou com hash `17f2f3e0628940b9` e terminou a conversa com
`17f2f3e0628940b9`. Só depois da ordem de LAR-04 chegou a
`938a3820442a0112`. Alterar um dos campos de identificação,
valor, vencimento, direção das partes ou corte do comprovante
invalidou a prova de desembolso.

## Repetição e custo

Na primeira implementação mínima, falharam 13 de 29 testes de
conversão e API. Com o conversor passaram os 29. O teste do ensaio
também foi escrito antes do programa e falhou pela ausência do módulo.
A rodada ampliada passou em 162 testes com um trabalhador no Mac mini
em 14,91 segundos e pico de 448 MiB.
Após separar as verificações de titularidade, lançamento e termos do
ato e corrigir a montagem dos controles, os mesmos 162 testes passaram
em 16,68 segundos com pico de 504 MiB.

As duas execuções de `node scripts/eval/village-exchanges.ts` depois
da refatoração levaram 1,0 e 1,1 segundo. A média foi de 1,05 segundo
e o p95 pelo posto superior foi de 1,1 segundo. Os picos amostrados
foram de 120 e 124 MiB com Node 24, incluindo a partida do processo.
As saídas foram iguais entre si e à execução anterior à refatoração.
O ensaio encerrou com a comprovação da ordem 22. O primeiro intervalo
divergente permaneceu nulo.

## Limites e reversão

O perfil cobre a conversão de um ato de cada vez. Não estima
naturalidade, veracidade de relatos, frequência de decisões financeiras
ou custo de uma campanha inteira. O coordenador autentica a revisão
que une decisão, complemento e livro. A retomada não reconstrói
por texto termos ausentes de campanhas anteriores. Para reverter
a funcionalidade, conservar a revisão original e isolar a conversão
em um PR de reversão que mantenha a proteção do leitor histórico.
