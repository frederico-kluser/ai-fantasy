# MEN-01 — O que o observador pôde inferir

O ensaio de 22 de dezembro de 2026 partiu de `f217a1c`, com PSI-02 e
PSI-04 integradas. O [documento de entrada](<../../eval/village/inference/beliefs.json>),
o [contrato](<../engineering/village-inference.md>) e o
[ADR 0066](<../architecture/adr/0066-village-inference.md>) usam o perfil 1.
Vida, família, arquivo, impressões, alegações e formação usam a versão 1.
A abertura da família usa a chave 101 e 202. Na formação neutra não há
experiências adicionais. A inferência não consome sorteios reais e não
usa modelo, rede ou relógio externo.

A questão 7 é sintética. O perfil usa perspicácia e inteligência de 8.000,
autoconfiança de 5.000 e limite de 64 nós por decisão. No segundo 100, a
pessoa 1 transmite a 2 a versão 1 ou a versão 2. No segundo 101, a pessoa
2 transmite o relato a 0, com citação da pessoa 1. A ocorrência original
é idêntica. O conteúdo recebido em privado por 2 é a única intervenção
entre os arquivos até o segundo 100.

## Critérios e resultados observados

| Entrada | Esperado | Observado |
| --- | --- | --- |
| Conteúdos distintos recebidos só por 2 | Mesma inferência de 0 até a primeira pista | Os arquivos diferiram nas notícias. As saídas privadas de 0 coincidiram no segundo 100, inclusive quando o arquivo já continha a pista futura. |
| Relato a 0 no segundo 101 | Primeira diferença na entrega | Uma contribuição para a versão 1 em um ramo e uma para a 2 no outro. O intervalo da primeira divergência foi (100, 101]. |
| Reabrir os dois prefixos, anexar a entrega e inverter os pedidos | Reproduzir os mesmos resultados | O arquivo final e as duas leituras coincidiram em cada ramo. Primeira divergência de reprodução `null`. |
| Duas pessoas relatam a versão 1 apesar de terem recebido a versão 2 | Suspeita possível pelos relatos concorrentes | O apoio de 7.200 pontos à versão 2 superou os 5.200 da versão 1. Ambas suspeitaram de blefe. Alterar o diagnóstico técnico de mentira para engano manteve a mesma leitura. |
| Trilhas 1 → 0 → 1 e 0 → 1 → 0 | Devolver dúvida ao repetir a hipótese | Cada trilha terminou por `CYCLE` com quatro nós, incluindo a raiz. Nenhuma crença parcial foi aproveitada. |
| Pergunta com limite de quatro nós | Faltar a segunda resposta | Raiz, plano, uma consulta mental e uma resposta usaram os quatro nós. O descarte deixou zero saldo e nenhuma resposta. |
| 64 pedidos simples e limite de 64 nós | Encerrar a última consulta por falta de saldo | A raiz e 63 consultas usaram os 64 nós. Um pedido foi descartado. |

Na prova do blefe, o diagnóstico técnico não é evidência para o observador.
O controle de engano conservou a suspeita e expôs a possibilidade de falso
alarme. O ensaio mede o comportamento do perfil e não estima a precisão
de detecção de mentira.

| Marco | Versão 1 | Versão 2 |
| --- | --- | --- |
| Prefixo do arquivo e anotações | `069383441ab16145` | `3209de975439454c` |
| Leitura privada inicial de 0 | `fbad3e43c1b88320` | `fbad3e43c1b88320` |
| Leitura privada final de 0 | `27be5c63b64ec313` | `3a8d061e46289650` |

## Testes e revisão

O primeiro vermelho acusou 35 falhas pela falta da função de inferência e
das exportações. O ensaio também encontrou seu módulo ausente. Os primeiros
37 testes do motor e da API passaram. O conjunto com as dependências chegou
a 80 testes. A revisão seguinte reproduziu a perda de uma citação mais fraca
do mesmo relator. O código selecionava a declaração pelo maior peso e
descartava a outra origem. A revisão preserva as duas pistas da versão
e cada uma conserva seu próprio peso.

O teste com duas citações encontrou certezas de 3.240 e 2.340. As duas
versões conflitantes do mesmo informante resultaram em `AMBIGUOUS`.
Dezesseis origens reconhecidas geraram 16 contribuições. A décima sétima
levou PSI-02 a `TOO_MANY_SOURCES`, sem atribuição indevida. Ao repetir a
trilha cíclica, 21 tentativas consumiram 63 consultas além da raiz.
A tentativa seguinte recebeu `BUDGET` sem gerar nó.

Os testes isolados variaram um eixo por vez. A redução da perspicácia para
5.000 levou à leitura literal. A inteligência em 0, 2.500 e 5.000
interrompeu a consulta seguinte aos níveis zero, um e dois. A mudança
da autoconfiança de 0 para 10.000 elevou a certeza declarada de 2.600
para 5.200, com o mesmo custo e os mesmos apoios. Uma prática de
desconfiança registrada em PSI-04 alterou o limiar de interpretação.

## Reprodução e custo observado

A [reprodução](<../../eval/village/inference/README.md>) usa Node 24.22.3
e as dependências do lockfile. O Mac mini executou os 84 testes em sete
arquivos, com um processo de teste por vez. Foram 38 testes de inferência,
19 de alegações, 18 de formação, três da API e seis dos ensaios.
O monitor da fila registrou 9,8 segundos de execução, pico de 470 MiB
e pelo menos 6.680 MiB recuperáveis.

Em um processo separado, uma chamada de `observeVillageInference()`
aqueceu o ensaio. O relógio externo `process.hrtime.bigint()` mediu
as 20 repetições seguintes. Cada observação completa foi comparada com
a de aquecimento fora do intervalo medido. Todas coincidiram.
A média observada foi **41,79 ms** e o p95, no décimo nono tempo em
ordem crescente, **54,01 ms**. O pico de memória foi 206 MiB, com
pelo menos 6.671 MiB recuperáveis.

| Artefato | SHA-256 |
| --- | --- |
| Executor da fila | `33edcd1f5800b4eaf518db70aa2c1306ef2532debb2c0e0cfe137d6ab87fd7d0` |
| [Ensaio](<../../scripts/eval/village-inference.ts>) | `e0b191a1561afc76eeba48333bcb35ef1ac1d15faa8bb8c0f8f56924a9a0c8db` |
| [Recibos](<../../scripts/eval/village-inference-records.ts>) | `abba48de66c1c1bc930fcc4b8ea666c3add476c62584c975a79f6f531e73420b` |
| Configuração | `3b25a225cdcb4e516bf68838a041b0bb42421ff455ec6db97a598f62121f68d8` |

## Limites e reversão

O ensaio trata uma proposição por decisão e explora espera e pergunta.
Um único relato sustenta até dois níveis. A terceira consulta permite
identificar o ciclo ou a ausência de outra pista. A avaliação de planos
de vários passos e sua realização ficam com as próximas tarefas.
Se surgir divergência antes da primeira pista ou expansão sem saldo,
suspender a projeção e preservar o perfil, o arquivo e as entradas de
formação. Comparar o primeiro corte divergente, reconstruir a última
leitura autorizada e repetir o controle. Se necessário, reverter o PR.
