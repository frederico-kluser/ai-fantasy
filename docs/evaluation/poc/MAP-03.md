# MAP-03

Perfil gpu

A [ficha MAP-03](<../../engineering/society-dag.md#map-03>) foi ensaiada na revisão `91553816c8fe69ee904d4cb49882523acdb806ad` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_occupation.rs>) usa a API pública de [ocupação](<../../engineering/native-occupation.md>) em mapas importados e gerados.

- T1 · A ocupação de 100 pessoas atribuiu 40, 30 e 30 moradores às casas elegíveis e conservou 20 porções na fonte. As entradas permaneceram intactas e a permutação das tabelas conservou as faixas. Um mapa de 16 locais gerado com a semente zero também recebeu 100 moradores.
- T2 · Com 60 porções e crise pedida, as três casas receberam 40, 20 e zero. Faltaram 40 porções. O pedido regular com a mesma oferta devolveu Food, e o pedido de crise com 100 porções devolveu NoCrisis, ambos com estoque intacto e nenhuma alocação publicada.
- T3 · A falta de 98 vagas físicas produziu Housing. Ao retirar o acesso em qualquer um dos sentidos, 60 pessoas ficaram sem vaga acessível e a resposta foi Access. Todos os diagnósticos preservaram o pedido de 100 pessoas sem confirmar uma vila menor.

## Evidência física

A sequência de referência em cada largura de bloco contém 13 consultas de uma linha, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 54 despachos de geografia com três gerações de mapa e 3.402 pedidos de ocupação. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 3.347.229 | 54 despachos de geografia com resposta conferida. |
| Validação de shaders | 3.010.492 | A instrumentação foi confirmada nos 54 despachos. |
| Balanço de objetos | 3.052.688 | 54 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 3.234.370 | Os 54 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.145.408 bytes e a estimativa mínima disponível ficou em 11.413.875.589 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 985 µs e o maior tempo até a autorização final foi de 378.660 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | Cada faixa começa no fim da anterior. Nenhuma ocupação excedeu o limite de sua casa. Os casos com 16 locais, 16 casas, 32 rotas e o limite de população em 32 bits foram conferidos. |
| A2 | A quantidade distribuída somada à sobra coincidiu com a oferta. Os moradores sem porção foram mantidos no cenário de crise. |
| A3 | Por modo, a GPU devolveu 75 recusas de formato ou intervalo e 3.330 respostas com dados, incluindo 15 diagnósticos de incompatibilidade. As três larguras preservaram os resultados das linhas vizinhas em lotes de até 1.025. |

Os testes do mapa no host verificaram a leitura dos diagnósticos, o vínculo com o pedido, a conservação do estoque e a rejeição de respostas truncadas ou contraditórias. O transporte manteve os índices físicos separados da ordem das decisões retornadas ao consumidor. A regressão geral registrou 1.435 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

A API e o consumidor falharam antes da implementação. A primeira compilação da leitura de resposta identificou um padrão de intervalo aberto incompatível com o compilador. Foi corrigido com um intervalo fechado. Uma compilação de teste compartilhou o diretório de artefatos com a cópia da base e reutilizou metadados antigos. A compilação da árvore atual e a verificação do consumidor passaram em seguida.

O compilador do M1 sinalizou limite de fluxo de controle excedido ao reunir ocupação e todas as regras históricas. A tentativa de mudar apenas a otimização não resolveu o problema. A versão ensaiada usa uma biblioteca separada para geografia, conserva as verificações de estouro e mantém a mesma entrada física. As três bibliotecas foram conferidas em duas construções independentes. O ensaio de transporte verificou também um lote misto de história, geografia e moradores.

A revisão do transporte identificou uma resposta adulterada que conservava os totais, mas atribuía uma pessoa à primeira casa de cinco vagas e cinco à seguinte. O teste falhou antes da correção. Agora apenas a última casa informada pode ter vagas livres. O segundo caso de regressão confirma que cinco pessoas na primeira e uma na última é válido.

A prova cobre uma fonte de alimento, até 16 locais, 16 casas e 32 rotas dirigidas. Acesso é uma verificação de conectividade nos dois sentidos. A duração de uma viagem é consultada na partida. O teste no limite de 32 bits usa faixas compactas de IDs para conferir aritmética de lotação. Ele não executa essa quantidade de pessoas. Trabalho, escolha de refeições e pagamento têm suas próprias fichas.

## Identidade dos módulos

A biblioteca Metal de geografia carregada no M1 tem SHA-256 `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e`. As duas construções frias de `history` em Linux x86-64 reproduziram os mesmos 817.992 bytes de PTX e o mesmo manifesto. O SHA-256 do PTX é `b77045547297303e5262656300ce8d9c6b56c560e0935f22c3bc5b5e9d9949fd`. A comparação inicial com a referência anterior detectou a alteração em `geography.rs`. Foram conferidos a ABI, os símbolos, as fontes e a correspondência byte a byte antes de atualizar os dois arquivos da família. A revisão isolada foi feita sobre as fontes de NPC-01 com as três alterações da família de história. A conferência após o merge verificou os mesmos 438 arquivos de entrada antes da promoção.

Para repetir, siga a [receita de módulos](<../../engineering/native-module.md>) e execute `cargo xtask ptx DESTINO history` duas vezes em destinos novos. Compare com a imagem e o manifesto de `history` da construção completa. A prova física aqui cobre o M1.

## Repetição

O [anexo](<MAP-03.txt>) possui SHA-256 `b98a434ca1a6290d9168766123af685dfbd3969f9e2ab75bd5e8bed9478b47ac` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para reproduzir o preparo da vila, seguir os [comandos de compilação e execução](<../../engineering/native-occupation.md#reprodução>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `occupation.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
