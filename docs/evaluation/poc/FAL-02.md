# FAL-02

Perfil gpu

A [ficha FAL-02](<../../engineering/society-dag.md#fal-02>) foi ensaiada na revisão `98974471b8a655ba0145e5d6acfeb9353d727341` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_encounter.rs>) usa a API pública de [turnos de fala e escuta individual](<../../engineering/native-encounter.md>).

- T1 · A resolução 4.294.967.362 deu a palavra ao morador 17 mesmo com as propostas permutadas. Ele pediu ajuda ao morador zero em tom acolhedor e em voz baixa. No empate de uma pergunta pública, o morador zero ganhou a palavra.
- T2 · Três ouvintes receberam cópias pessoais. A pessoa tranquila ouviu o tom acolhedor. A pessoa com medo e a que desconfiava do autor perceberam agressividade. O morador 7 só captou um fragmento. O distante e o ausente não ouviram o pedido.
- T3 · A interrupção 73 devolveu os sete participantes à rotina e não gerou fala nem lembranças. Sem resolução de fala, o encontro ficou em silêncio.

## Evidência física

A sequência de referência em cada largura de bloco contém 34 consultas de uma linha, duas de sete linhas e uma de nove linhas, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 126 despachos com 3.537 linhas por execução. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 7.379.501 | 126 despachos com resposta conferida. |
| Validação de shaders | 6.273.984 | A instrumentação foi confirmada nos 126 despachos. |
| Balanço de objetos | 6.954.155 | 126 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 7.408.489 | Os 126 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.768.000 bytes e a estimativa mínima disponível ficou em 11.070.278.205 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 734 µs e o maior tempo até a autorização final foi de 604.559 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | A prioridade do turno, a fome e o desempate estável decidem a disputa. A reprodução com a ordem permutada conservou a autoria e o alvo, inclusive o ID zero. |
| A2 | A percepção pessoal excluiu conteúdo de fragmentos e ausências. Dois controles com o mesmo ator e segundo, mas origens pessoais diferentes, foram recusados antes do envio. |
| A3 | Por execução, a GPU processou 3.537 linhas com 159 recusas. O exemplo conferiu o limite de oito participantes e 16 resoluções, a interrupção sem fala e a devolução das intenções anteriores. |

O transporte conferiu a ordem das respostas após separar comandos de bibliotecas distintas. Os testes do host também cobriram a rejeição de respostas inconsistentes. A regressão geral registrou 1.498 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

O teste inicial registrou a falta da API. A revisão dos dados pessoais encontrou uma combinação possível de morador e plano de ramos diferentes com o mesmo ID e instante. Os testes falharam antes de vincular a decisão ao retrato completo que a originou. A representação de depuração do plano omite esse retrato.

O encontro resolve um turno. A aplicação fornece o elenco, as posições e as fases do relógio. O registro completo é privado. As testemunhas recebem apenas a própria percepção. Nenhuma geração de texto participa da decisão.

Na primeira coleta a execução comum produziu a saída prevista para os 126 despachos. Com validação de shaders, 43 comandos receberam confirmação antes de o processo filho informar `Dispatch` na atualização dos moradores da largura 128. A API entregou `Transport(Worker)`. A captura não identifica o motivo no supervisor. A mesma mensagem também pode acompanhar uma queda da margem de memória, como observado no [diagnóstico de MER-01](<MER-01.md>).

A coleta de diagnóstico em uma cópia isolada conferiu as mesmas bibliotecas incorporadas e registrou os estados de conclusão e as autorizações finais. Os 126 comandos instrumentados concluíram no estado 4 e receberam a autorização final, com saída igual à original. O anexo conserva a interrupção e o diagnóstico. A tabela corresponde a uma nova coleta completa nos binários originais, com a mesma revisão e sem os registros adicionais do diagnóstico.

## Identidade dos módulos

A biblioteca Metal `encounter` carregada no M1 tem SHA-256 `b95ad60c675a855b5765b1327778627cd9419d5f5c5c3d529a6a002aebd5c024`. Em Linux x86-64, as duas construções frias geraram os mesmos 50 pares de imagens e manifestos. O PTX de `history` mede 971.308 bytes e tem SHA-256 `bf346fe8fe7b9af046f25ee7e28e3304f8341eb029e876f780c99feca050424e`. A nova operação mudou o esquema compartilhado. O controle inicial detectou a divergência com o registro anterior. A revisão conferiu a ABI, as fontes e os novos artefatos antes de publicar 48 imagens e 50 manifestos.

Para repetir, siga a [receita de módulos](<../../engineering/native-module.md>) e execute `cargo xtask ptx DESTINO` duas vezes em destinos novos. A prova física aqui cobre o M1. A execução em uma placa NVIDIA continua pendente.

## Repetição

O [anexo](<FAL-02.txt>) possui SHA-256 `ffae34b51e23441b171eb258c46383ec4c8f08a4a6c797ae11fd99dc40353aae` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para executar o exemplo, seguir os [comandos de compilação e execução](<../../engineering/native-encounter.md>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `encounter.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
