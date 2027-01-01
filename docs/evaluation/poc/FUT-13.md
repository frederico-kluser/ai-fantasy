# FUT-13

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_delegation.rs>) executou a [ficha FUT-13](<../../engineering/society-dag.md#fut-13>) na revisão `a67e8d7d3b644f5e113f323b0a9d422f86ba6833`, sobre a base `6a9e42059eb2883bc34406034ca201d99b0b14e2`. A árvore ensaiada foi `d0369b32125545268432f31fd2dab02c1867d044`.

O [controle físico](<../../engineering/native-delegation.md>) usa o programa 13 de HCS1, com a rota da geografia e os programas 1, 6, 7 e 8 para agenda, avaliação, objetivo e custódia. A prova parte de duas reservas, uma paga, com uma caminhada de oito segundos do lugar 3 ao lugar 1.

- T1 · A observação preservou o controle automático. O primeiro vencimento fechou em 112. Com avanço direto, a chegada em 119 deixou o cursor em 12, os caixas em 3 e 12 e a fome em 8.000 pontos mais 17 frações. Só o consumo em 120 reduziu a fome para 6.800 com o mesmo resto. A segunda tentativa de consumo falhou.
- T2 · A pausa pelo ator 5 fechou em 115. A fronteira em 119 deixou o segundo da chegada aberto. Reabrir conservou a pendência e a revisão inicial. Duas entregas do mesmo bloqueio produziram um recibo, uma espera e um único reagendamento em 120. A compra continuou paga e a porção em custódia. A mensagem conflitante falhou. A repetição após reabrir a continuação encerrada devolveu o mesmo recibo.
- T3 · A chave do ramo 5, revisão 80 e ação 400 originou no ramo 8 a chave de revisão 81 para a mesma ação. Os envios cruzados e a revisão incorreta falharam. A porta trancada pelo vendedor bloqueou a retirada no filho. O original recebeu a porção.
- Tempo e acesso · O passe valeu até 123. A resposta em 130 encontrou o passe vencido, a outra reserva liberada em 121 e o compromisso de 124 resolvido. O cursor chegou a 13. A disputa válida favoreceu o concorrente prioritário. Uma tentativa já impedida deixou a vez livre para outro comprador. Falharam o passe alheio, a operação repetida, o retorno antecipado, a mudança do passado e as propostas inválidas de restrição.

## Limites do controle físico

Cada sessão admite uma caminhada paga, uma restrição de acesso e um passo posterior. Os segundos cabem em 32 bits. O livro e a fila de abertura admitem até 62 registros cada. O diário HCD1 aceita 64 comandos e depende de uma origem autêntica e das mesmas regras para reprodução na GPU. O coordenador identifica os atores, protege o histórico privado e conserva os ramos separadamente. O programa 13 admite até 695 palavras de entrada e 48 de resposta.

## Prova física

O Apple M1 de 16 GiB executou 504 despachos e 504 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 63 | 63 | 1 | 2.048 |
| `hc_society_v1` | 441 | 441 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 19.121.196 | Saída de referência |
| Instrumentado | 22.962.302 | Validação de shaders ativa a cada despacho |
| Balanço | 18.487.959 | Nenhum objeto próprio pendente |
| Medição | 18.429.265 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.708.224 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.647.258.583 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 713 µs e a última autorização chegou em até 412.999 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 361.006 | 503 | 3.404 | 3.806 |
| Contexto e pipeline, de 1 a 2 | 50.109 | 503 | 20.881 | 23.130 |
| Preparo do buffer e codificação, de 2 a 3 | 457 | 503 | 293 | 322 |
| Submissão até conclusão | 713 | 503 | 519 | 676 |
| Retorno de HCS1, de 96 a 5 | 79 | 440 | 41 | 50 |
| Envio até a autorização 5 | 412.999 | 503 | 25.541 | 27.880 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 26 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-13.txt>) tem SHA-256 `86fcb729aba70226740c00ce66f1f356576425407ce78109e123d47e7e688c0f`. A saída de referência tem SHA-256 `ee04b34b4cea850b47eb54ffba18ab7c1a049f9c35d4deb067c99b0421e3b673`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/delegation.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh delegation "$destino" 6a9e42059eb2883bc34406034ca201d99b0b14e2
python3 -B scripts/metal/record.py delegation "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
