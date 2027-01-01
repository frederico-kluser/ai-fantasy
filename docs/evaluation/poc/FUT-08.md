# FUT-08

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_pickup.rs>) executou a [ficha FUT-08](<../../engineering/society-dag.md#fut-08>) na revisão `21de8fb98113ff9be90ecb07ae9cc145e154b98f`, sobre a base `cc9099aea028ff6cbdd313a16efbcb79c95fdeef`. A árvore ensaiada foi `d21e39cc0e83e0ab6a705960858fd6d76ed26b1c`.

O [livro de compra e retirada](<../../engineering/native-pickup.md>) usa o programa 8 de HCS1. O consumidor obtém três permissões de serviço na GPU com o mapa local, a avaliação privada, o planejamento e a agenda. Cada compra acompanha uma porção da mesma oferta de versão 3, ao preço de duas moedas.

- T1 · Entre os titulares 7 e 8, o 7 obteve o último pão mesmo com a ordem de entrada invertida. Os caixas continuaram em cinco, quatro e dez. Com duas porções e saldo de duas moedas, só uma reserva do mesmo titular obteve o bloqueio. Pagar no segundo 120 consumiu as duas moedas. No outro ramo o segundo 121 liberou o bloqueio e a unidade.
- T2 · Pagar no segundo 111 deixou três moedas com o comprador e doze com o vendedor. Fechar a porta no segundo 112 preservou a unidade em custódia. Reabrir o diário antes ou depois do bloqueio permitiu continuar sem novo débito. Depois de uma nova tentativa, a concessão antiga perdeu a validade. A retirada ocorreu uma vez no segundo 116. Só o consumo reduziu a fome de 8.000 para 6.800 pontos, com resto 17.
- T3 · Entre cancelamento autorizado e retirada simultânea, o menor ID elegível venceu. O estorno restaurou cinco e dez moedas e uma unidade livre. A retirada preservou três e doze moedas e uma unidade no inventário. Sem autorização o estorno perdeu a disputa. Com o caixa do vendedor vazio a GPU manteve o direito em custódia até ser possível devolver o preço.
- Crédito e limites · A retirada a crédito no segundo 112 deixou um principal de duas moedas. A quitação no segundo 300 baixou a dívida uma vez. O consumidor verificou também preço zero, revisão e titular incorretos, repetição de operação e permissão, corte fechado, diário danificado, limite de 64 operações e transbordamento do caixa do vendedor.

## Limites da compra

Um livro contém de duas a dezesseis contas e uma oferta de versão fixa com retirada local. O diário guarda até 64 operações, em segundos de 32 bits, com reexecução integral na GPU. A integração mantém a autoridade de um único livro por conta. O fiado segue a quitação integral da PoC. A transferência futura do crédito precisa conferir a entrega na GPU receptora e retirar a via de quitação anterior.

## Investigação da validação instrumentada

A primeira revisão `3c59d56d25d232e5db718d8fa0bc797c0f31cb95` completou 189 despachos no modo comum. Na validação instrumentada o Metal registrou uma parada no 17º despacho, com largura 64, ao receber o lote de duas reservas. O supervisor recusou o resultado. Uma sonda no mesmo trabalhador reproduziu a parada com apenas a primeira reserva do comprador 7. Para uma operação fora do corte, ambos os modos devolveram a recusa de tempo. Uma referência a conta ausente provocou falha de verificação no modo instrumentado. Os registros `first`, `edge` e `paths` preservam os diagnósticos.

A revisão seguinte reserva toda a saída antes de aplicar operações. A GPU calcula a posição de cada uma a partir da entrada imutável e consulta as contas nessa mesma entrada. A mudança mantém as verificações de acesso e acrescenta dois testes por largura ao consumidor regular, uma reserva isolada e uma conta ausente. A causa interna da divergência entre os modos permanece indeterminada.

Na revisão `1de861790f6d432227e3e4b75ebe5035194b6cf9`, os 195 despachos comuns passaram e a validação instrumentada parou na reserva isolada, novamente no despacho 17. A revisão seguinte valida cada referência indireta e devolve recusas tipadas para leituras, gravações e operações aritméticas inválidas, antes de usar a página.

## Prova física

O Apple M1 de 16 GiB executou 195 despachos e 195 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_history_v1` | 9 | 9 | 1 | 2.048 |
| `hc_society_v1` | 186 | 186 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 8.218.879 | Saída de referência |
| Instrumentado | 9.056.098 | Validação de shaders ativa a cada despacho |
| Balanço | 7.719.866 | Nenhum objeto próprio pendente |
| Medição | 7.179.631 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.396.928 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.647.258.583 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 3.838 µs e a última autorização chegou em até 430.513 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 368.087 | 194 | 3.392,5 | 3.796 |
| Contexto e pipeline, de 1 a 2 | 60.397 | 194 | 20.765,5 | 23.126 |
| Preparo do buffer e codificação, de 2 a 3 | 572 | 194 | 290 | 307 |
| Submissão até conclusão | 747 | 194 | 529,5 | 689 |
| Retorno de HCS1, de 96 a 5 | 94 | 185 | 39 | 46 |
| Envio até a autorização 5 | 430.513 | 194 | 25.401 | 27.807 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 21 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-08.txt>) tem SHA-256 `9702a0e9fb1ade00bca4b5885d4bcba2e99fd87155435fd4827d1b37c10331c5`. A saída de referência tem SHA-256 `85cde78e93433122441e532788a5925acffe62022e93eaf907d34c920866e959`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/pickup.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh pickup "$destino" cc9099aea028ff6cbdd313a16efbcb79c95fdeef
python3 -B scripts/metal/record.py pickup "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
