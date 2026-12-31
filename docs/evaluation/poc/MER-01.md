# MER-01

Perfil gpu

A [ficha MER-01](<../../engineering/society-dag.md#mer-01>) foi ensaiada na revisão `788d0d2359e8d6abde4c3d6a93285369c8474055` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_production.rs>) usa a API pública de [produção por jornada](<../../engineering/native-production.md>).

- T1 · A ocupação inicial deixou cinco porções no posto. A jornada de 120 segundos produziu outras quatro e consumiu 12 insumos. O estoque terminou com nove porções e zero insumos.
- T2 · A oficina transferiu 240 unidades ao trabalhador. O caixa passou de 500 para 260 e o saldo pessoal de 10 para 250. Ao dobrar o tempo por porção, a jornada produziu duas porções pelo mesmo salário. Mais 60 segundos de trabalho transferiram 120 unidades, com saldos finais de 140 e 370.
- T3 · Com 11 insumos, a mesma encomenda exigia 12 e recebeu Missing. O estoque e as duas contas permaneceram disponíveis para uma nova tentativa. A falta de caixa recebeu Funds e o reenvio da revisão antiga recebeu Conflict.

## Evidência física

A sequência de referência em cada largura de bloco contém 18 consultas de uma linha, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 69 despachos com 3.420 linhas por execução. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 4.216.772 | 69 despachos com resposta conferida. |
| Validação de shaders | 3.557.062 | A instrumentação foi confirmada nos 69 despachos. |
| Balanço de objetos | 3.813.160 | 69 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 4.061.291 | Os 69 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 31.866.880 bytes e a estimativa mínima disponível ficou em 11.070.278.205 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 632 µs e o maior tempo até a autorização final foi de 675.745 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | Só uma jornada concedida e já encerrada produziu e remunerou. A GPU recusou o corte antecipado, a sobreposição com um turno anterior, a troca de trabalhador, a disputa perdida e a fração de um ciclo. |
| A2 | As contas somaram 510 unidades antes e depois de cada pagamento. O encerramento no segundo 4.294.967.356 preservou o ID máximo de evento. A revisão máxima impediu novo incremento. |
| A3 | Por modo, a GPU processou 3.420 linhas, com 183 recusas. Cada lote de 1.025 preservou 1.012 respostas válidas e 13 recusas nos índices previstos. |

O transporte conferiu a ordem das respostas após separar comandos de bibliotecas distintas. Os testes do host também cobriram a rejeição de respostas inconsistentes. A regressão geral registrou 1.473 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

O teste inicial registrou a ausência dos contratos de produção. Os testes da ponte exigiram uma biblioteca especializada com a fonte conferida. A revisão do IR identificou um bloco terminal de falha.

Cada linha resolve uma oficina, um trabalhador e um intervalo completo. Dois controles de regressão detectaram que uma viagem ou uma jornada de outro local podia ser encaminhada como trabalho. A API agora rejeita a fase ou o recurso incompatível antes de montar o pedido. A aplicação associa a concessão do relógio ao posto correto e usa as contas devolvidas na jornada seguinte. A evolução da mesma conta exige uma sequência de operações. Duas cópias independentes do estado inicial representam duas simulações. Venda, dívida e consumo são avaliados em MER-02.

Na primeira coleta, revisão `29fe794af827921fc8b94d46c38bab8a084d8e1b`, a série comum completou os 69 despachos e reproduziu a previsão. A série com validação de shaders parou com `Dispatch` no primeiro avanço do relógio, após uma ocupação bem-sucedida. A captura inicial não mediu a causa dessa interrupção.

O preparo isolado do diagnóstico aguardou a recuperação da memória antes de iniciar as cargas. Duas coletas instrumentadas com as mesmas bibliotecas Metal concluíram 24 comandos no dispositivo. Ambas registraram 23 autorizações finais. Na segunda, a amostra da etapa 5 da primeira ocupação na largura 128 mediu 65%. A leitura retornou `Pressure`, a transmissão encerrou o canal e o filho recebeu EOF enquanto aguardava permissão. A antiga implementação entregou `Dispatch` ao processo pai. O anexo conserva os dois rastros. A queda de margem está comprovada nessa segunda coleta de diagnóstico.

Um teste de regressão reproduziu a perda de `Pressure`. O supervisor passou a conservar a recusa de memória quando o filho encerra com `Dispatch`. A correção mantém os limites e a exigência de resposta completa. Nenhum comando interrompido foi repetido automaticamente. A tabela registra uma nova coleta integral após a correção.

Na primeira coleta da revisão corrigida, o modo comum completou novamente a sequência prevista. A série instrumentada confirmou 46 comandos até a largura 128. Na abertura da largura 256, o filho informou perda de despacho e a API retornou `Transport(Worker)`. Essa mensagem do filho não discrimina o motivo da interrupção no processo pai. O anexo guarda as duas séries. A nova janela de coleta buscou um ponto percentual adicional de margem antes de iniciar o ensaio, mantendo o supervisor original em todas as etapas.

## Identidade dos módulos

A biblioteca Metal `production` carregada no M1 tem SHA-256 `d7812e70c62fe083d6f248615a196f1e88e2146e2ec6bc69ea14233b18013141`. Em Linux x86-64, as duas construções frias geraram os mesmos 50 pares de imagens e manifestos. O PTX de `history` mede 885.721 bytes e tem SHA-256 `e842698926a10ef2f8b42b5b1ed4aaa322a0cf8752e03bf899214f5dc09014d3`. A nova operação mudou o esquema compartilhado. O controle inicial detectou a divergência com o registro anterior. A revisão conferiu a ABI, as fontes e os novos artefatos antes de publicar 48 imagens e 50 manifestos.

Para repetir, siga a [receita de módulos](<../../engineering/native-module.md>) e execute `cargo xtask ptx DESTINO` duas vezes em destinos novos. A prova física aqui cobre o M1. A execução em uma placa NVIDIA continua pendente.

## Repetição

O [anexo](<MER-01.txt>) possui SHA-256 `0c275d9e6300db7cd3cf957b118615784160fb12a74a1318dd3e664fe5caec2b` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para executar o exemplo, seguir os [comandos de compilação e execução](<../../engineering/native-production.md>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `production.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
