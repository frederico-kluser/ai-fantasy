# MER-02

Perfil gpu

A [ficha MER-02](<../../engineering/society-dag.md#mer-02>) foi ensaiada na revisão `7edfc41ec5ba62779eaddc1226aa81424197362c` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_trade.rs>) usa a API pública de [venda, crédito e consumo](<../../engineering/native-trade.md>).

- T1 · Após o trabalho, a oficina tinha uma porção para vender. Os moradores 7 e 8 procuraram comida. O relógio concedeu a compra ao 7 nas duas ordens de apresentação. A tentativa do 8 foi recusada com Denied. O estoque passou de uma porção para zero.
- T2 · Na compra à vista de dez unidades, o comprador passou de 250 para 240 e o caixa de 260 para 270. Na alternativa a crédito de 300, os saldos permaneceram em 250 e 260. Depois do segundo salário de 240, a quitação transferiu 300 do comprador à oficina. A dívida chegou a zero e os saldos ficaram em 190 e 320.
- T3 · Só o consumo retirou 1.200 pontos de fome do titular. Os 1.500 pontos e o resto de 250 sobre 3.600 passaram a 300 com o mesmo resto. O outro morador manteve 1.500 pontos e continuou procurando alimento. O comprador passou a aguardar.

## Evidência física

A sequência de referência em cada largura de bloco contém 36 consultas de uma linha e cinco de duas linhas, seguidas por lotes de 1, 31, 32, 33 e 1.025 linhas. Nas três larguras, foram observados 138 despachos com 3.504 linhas por execução. Os tempos totais incluem o supervisor e a comunicação entre processos.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 7.248.557 | 138 despachos com resposta conferida. |
| Validação de shaders | 7.253.385 | A instrumentação foi confirmada nos 138 despachos. |
| Balanço de objetos | 7.509.763 | 138 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 8.043.142 | Os 138 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.161.792 bytes e a estimativa mínima disponível ficou em 11.242.076.897 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 627 µs e o maior tempo até a autorização final foi de 660.602 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | O perdedor não adquiriu a porção. A revisão desatualizada recebeu Conflict e o pedido sem estoque recebeu Missing. A permutação manteve o mesmo vencedor e cursor de sorteio. |
| A2 | A compra a crédito registrou a parcela em aberto sem transferir dinheiro. O vencimento foi no segundo 21.721 e a quitação no segundo 21.730. O atraso foi de nove segundos. A segunda quitação recebeu Duplicate. |
| A3 | A GPU recusou o consumo por outro morador e o consumo repetido. Em cada execução, 3.504 linhas incluíram 243 recusas. Cada lote de 1.025 manteve 1.007 válidas e 18 recusas nos índices previstos. |

O transporte conferiu a ordem das respostas após separar comandos de bibliotecas distintas. Os testes do host também cobriram a rejeição de respostas inconsistentes. A regressão geral registrou 1.511 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

Os testes iniciais registraram a ausência da regra no catálogo e da API no consumidor. A verificação da ponte exigiu a fonte conferida e uma biblioteca própria para a nova regra. A revisão do IR identificou um bloco terminal de falha.

O consumidor mantém os comprovantes e as contas da sequência correta. As simulações à vista e a crédito partem de cópias da mesma origem. Cada transação atualiza o estado fornecido. A lembrança do acordo e a interpretação de um atraso aguardam a verificação prevista em [FAL-03](<../../engineering/society-dag.md#fal-03>).

## Identidade dos módulos

A biblioteca Metal `trade` carregada no M1 tem SHA-256 `eff6bfcf0cb99fab5b0b69885095accec51b6a6f7f14f595e4f61676ffe8bd21`. Em Linux x86-64, as duas construções frias geraram os mesmos 50 pares de imagens e manifestos. O PTX de `history` mede 1.007.352 bytes e tem SHA-256 `f9565dae9d8cac3788c4f1455bec43be19dd36a7371df93ba19d047d4f86e53e`. A nova operação mudou o esquema compartilhado. O controle inicial detectou a divergência com o registro anterior. A revisão conferiu a ABI, as fontes e os novos artefatos antes de publicar 48 imagens e 50 manifestos.

Para repetir, siga a [receita de módulos](<../../engineering/native-module.md>) e execute `cargo xtask ptx DESTINO` duas vezes em destinos novos. A prova física aqui cobre o M1. A execução em uma placa NVIDIA continua pendente.

## Repetição

O [anexo](<MER-02.txt>) possui SHA-256 `42b4ecc781f6e839e597f929809934ba31a71a73909f8cc39d3a7d040bb26fe3` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para executar o exemplo, seguir os [comandos de compilação e execução](<../../engineering/native-trade.md>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `trade.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
