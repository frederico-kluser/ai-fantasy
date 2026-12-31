# LIN-01

Perfil gpu

A [ficha LIN-01](<../../engineering/society-dag.md#lin-01>) foi ensaiada na revisão `7b54ca8b4c9d8bd8f60f0cd4cb95fc8c30ede78e` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_journal.rs>) usa a API pública de [diário HCJ1](<../../engineering/native-journal.md>) sobre o relógio de RIT-01.

- T1 · O corte no segundo 15 preservou a viagem ativa, duas decisões de disputa e o cursor além de 32 bits. Outro processo retomou o arquivo de 450 bytes e incluiu o segundo comando. As quatro decisões, os sorteios, a agenda com uma pendência e o próximo bloco coincidiram com o avanço direto ao segundo 22. As três larguras produziram o mesmo arquivo final de 688 bytes, inclusive após a reabertura dos dois comandos.
- T2 · Alterar um bit da prévia Philox produziu Format antes do envio. Com a soma refeita, a resposta da GPU divergiu do recibo e a abertura retornou Mismatch. Uma tentativa de voltar ao segundo 14 produziu Time e preservou a revisão em memória.
- T3 · A saída limitada a 17 bytes em disco devolveu WriteZero, e a colisão com a primeira publicação devolveu AlreadyExists. O nome da revisão anterior reteve os mesmos bytes e permitiu recuperar a pausa em novo processo.

## Evidência física

O processo principal testa uma disputa, uma viagem ativa e um evento futuro. O segundo processo reabre o corte, acrescenta um comando, compara a continuação com o avanço direto da GPU e reabre todas as revisões do segundo arquivo. O tempo total inclui supervisão, disco e espera pelo outro processo.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 1.941.811 | 27 despachos de história com resposta conferida. |
| Validação de shaders | 1.444.053 | A instrumentação foi confirmada nos 27 despachos. |
| Balanço de objetos | 1.786.519 | 27 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 1.995.252 | Os 27 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 21.905.408 bytes e a estimativa mínima disponível ficou em 11.413.875.589 bytes. O uso máximo indicado pelo dispositivo atingiu 393.216 bytes. A menor margem até o conjunto recomendado foi de 12.884.508.672 bytes. O maior buffer vivo ocupou 2.048 bytes, com variação de até 0 bytes para um teto por carga de 16.384 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 739 µs e o maior tempo até a autorização final foi de 422.437 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | O corte foi recuperado em outro processo. O avanço direto e a retomada tiveram decisões, próximos sorteios e pendências iguais. |
| A2 | As cópias adulteradas e o retrocesso foram recusados nas três larguras. A carga com soma divergente não chegou à GPU. |
| A3 | A escrita parcial e a colisão de nomes conservaram o primeiro arquivo. As três larguras reproduziram os mesmos 688 bytes finais. |

No host, 16 testes específicos verificaram o vetor binário, o limite de leitura, o formato, os tamanhos declarados, as contagens, a escrita incompleta, a falha de sincronização do fluxo e a interrupção do estágio antes da publicação. A regressão geral registrou 1.385 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

Os testes iniciais falharam pela ausência do diário, da abertura limitada e do consumidor. A prova física executou a mesma sequência nos quatro modos. As recusas por adulteração e falhas de escrita eram controles previstos.

O formato guarda até 256 comandos por diário e até 16 eventos por agenda, incluindo as pendências. A soma verifica danos de armazenamento e a reexecução verifica a resposta de cada corte. É preciso guardar o caminho da última revisão confirmada em armazenamento privado. Uma substituição por outro diário coerente não é autenticada. O ensaio trata somente do relógio de RIT-01. A [retomada de cenas em DT-05](<../../planning/technical-debt.md>) segue pendente. A comparação entre Metal e CUDA pertence a POR-01.

## Repetição

O [anexo](<LIN-01.txt>) possui SHA-256 `c9f11f99417d8a9ec9509ed73dccf3dc058907af416dca4cada193dc2a6da155` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para reproduzir o comportamento do diário, seguir os [comandos de compilação e execução](<../../engineering/native-journal.md#reprodução>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `journal.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
