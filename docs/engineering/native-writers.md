# Escritores e limites das colunas HCVM

[VRM-08](<../planning/prompts/VRM-08.md>) · [Sonda de memória](<native-memory.md>) · [Arenas](<native-arenas.md>) · [Segurança de memória](<gpu-qualification.md#segurança-de-memória-em-execução>)

**A qualificação permanece bloqueada.** O [diagnóstico de teste](<../../crates/memory/tests/writers/map.rs>) confere no host um mapa de escritas fornecido pelo ensaio. Os registros são sintéticos. Ainda faltam as observações das escritas reais do dispositivo e os relatórios das quatro ferramentas do Compute Sanitizer.

## Mapa por faixa lógica

O [registro HCVM](<../../crates/schema/src/memory.rs>) contém os endereços de onze colunas. O [plano](<../../crates/memory/src/probe.rs>) agrupa as colunas em reservas. As posições no registro e os índices das reservas são numerações diferentes. Para cada campo, o [cálculo de layout](<../../crates/memory/src/layout.rs>) fornece o deslocamento inicial `s` dentro da reserva e o tipo define a largura `w` em bytes. A linha `i` ocupa o intervalo semiaberto `[s + i × w, s + (i + 1) × w)`. O endereço numérico sozinho não identifica a reserva.

A tabela apresenta a distribuição para **257 linhas**. Cada intervalo é medido a partir da base da reserva indicada. A última coluna registra a operação do [kernel](<../../kernels/memory/mod.rs>) autorizada a escrever na faixa de cada linha.

| Coluna HCVM | Reserva e campo | Bytes por elemento | Intervalo da coluna em bytes | Escritor no dispositivo |
| ---: | --- | ---: | --- | --- |
| — | `root.word` | 4 | [0, 112) | Nenhum. O host prepara 28 palavras. |
| 0 | `published.tag` | 1 | [0, 257) | Nenhum |
| 1 | `published.epoch` | 8 | [264, 2320) | Nenhum |
| 2 | `published.level` | 2 | [2320, 2834) | Nenhum |
| 3 | `next.tag` | 1 | [0, 257) | `Step` |
| 4 | `next.epoch` | 8 | [264, 2320) | `Step` |
| 5 | `next.level` | 2 | [2320, 2834) | `Step` |
| 6 | `queue.tag` | 1 | [0, 257) | `Read` com leitor |
| 7 | `queue.epoch` | 8 | [264, 2320) | `Read` com leitor |
| 8 | `queue.level` | 2 | [2320, 2834) | `Read` com leitor |
| 9 | `index.row` | 4 | [0, 1028) | `Index` |
| 10 | `scratch.mixed` | 8 | [0, 2056) | `Step` |

Nas três reservas com os campos `tag`, `epoch` e `level`, os intervalos [257, 264) e [2834, 2840) ficam fora das colunas. Uma fila sem leitor não tem reserva. As faixas de `root` e `published` são de leitura durante o despacho.

Cada operação exige exatamente uma marca em cada elemento de saída. Não há redução compartilhada em HCVM. Com largura de bloco `B`, bloco `b` e posição local `l`, o dono da linha `i` satisfaz `b × B + l = i`, com `l < B` e `i < linhas`. A marca é `(B << 48) | (b << 16) | l`. O índice de origem lido por `Step` pode ser diferente de `i`. A escrita em `scratch` e nas três colunas de `next` continua pertencendo ao dono de `i`.

## Controles no host

Execute `cargo test --frozen -p hermeneutic-memory --test writers`. Os [testes](<../../crates/memory/tests/writers.rs>) usam a arena e o preço do produto. Cada reserva tem uma identidade própria e uma base numérica de teste que nunca é desreferenciada.

1. Conferir cada deslocamento, largura e permissão. Recusar zero linhas, largura de bloco inválida, fila desativada, acesso parcial, deslocamento desalinhado ou fora da coluna e chave de outra arena. No teto de 16 MiB, conferir o último elemento de `next.epoch` em 190.649 linhas com leitor e 381.300 sem leitor. Em cada caso, recusar uma linha a mais.
2. Preencher o mapa de marcas em ordem inversa para 1, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257 e 258 linhas nas larguras 64, 128 e 256. Decodificar a marca para conferir o destino lógico. Na última linha do bloco parcial de 257, detectar a falta de marca, a repetição, a operação alheia e a posição inativa. Duas threads do host disputam a mesma posição com donos diferentes. A primeira escrita atômica conserva a marca e o diagnóstico retém a colisão até o veredito, independentemente de quem chegou primeiro.
3. Em uma cópia separada de cada coluna, colocar uma sentinela de oito bytes em cada extremidade. Ela identifica HCVM, reserva, campo e lado. Testar cada byte isoladamente, truncar a cópia e trocar duas colunas de mesmo tamanho entre reservas. As sentinelas ficam fora da área útil inclusive quando os campos originais são contíguos. Elas não alteram o formato do dispositivo nem o orçamento da sonda.

## Limites da prova

O detector acusa conflitos que aparecem nas marcas entregues. Duas escritas reais no mesmo endereço podem deixar um único valor final correto. Para descartar esse caso na placa, é preciso capturar as tentativas de escrita global e conferir seus proprietários, as bordas das colunas e as saídas por geometria. Os tempos e a ordem observados nas threads do host não descrevem a execução das threads da GPU.

A prova física requer rodadas separadas de `memcheck` para acessos inválidos e vazamentos, `initcheck` para leituras globais sem inicialização, `racecheck` para conflitos em memória compartilhada e `synccheck` para sincronização inválida. O alcance de `racecheck` deixa a atribuição das escritas globais a cargo do mapa de proprietários. Para cada ferramenta, conservar o controle negativo isolado, a execução íntegra, a versão, o comando, o código de saída e o relatório completo. A ausência de qualquer detector ou de seu controle mantém a ficha bloqueada.
