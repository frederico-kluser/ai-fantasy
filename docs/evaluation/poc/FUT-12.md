# FUT-12

Perfil gpu

O [consumidor local](<../../../crates/engine/examples/check_rumors.rs>) executou a [ficha FUT-12](<../../engineering/society-dag.md#fut-12>) na revisão `0fad55f6bcf29b024d3a404f3549fc8af108810f`, sobre a base `e40e2ef100523d65bcf8004250edf45ae59424a6`. A árvore ensaiada foi `b3c7935c97954cf5b91c8b74913f5c14fdba1e94`.

O [diário de relatos e correções](<../../engineering/native-rumors.md>) usa o programa 12 de HCS1, turnos, ouvintes e a avaliação privada do crédito. A semente 11 fixa as oportunidades de fala. O saldo pertence ao livro de compra.

- T1 · A relatou a B, B a C e C a A. A fidelidade de 8.000 e a confiança de 6.000 deram 6.400 no primeiro repasse. O segundo pesou 5.120. Na volta, a raiz era o fato 50 de A e o recibo anterior era o primeiro de C. A conservou o único voto direto de 10.000, inclusive no controle em que ouviu uma versão contrária.
- T2 · B ouviu A e D, duas testemunhas diretas da mesma ocorrência. Retirar a contribuição de A levou o apoio de 12.800 a 6.400, preservou D e manteve a avaliação. Citar o recibo de D em nome de A falhou. A entrega duplicada preservou os bytes. Versões opostas de 6.400 mantiveram dúvida. Dois ecos anônimos compatíveis e depois uma origem nomeada mantiveram apenas um voto.
- T3 · B e C ouviram a versão incompleta no segundo 110. Antes da correção, no segundo 199, B recusava crédito com −3.200. No segundo 200 B ouviu a explicação e passou a aceitar com −2.300, diferença de +900 aplicada uma vez. C já estava fora do alcance e conservou a recusa. A cópia reaberta produziu o mesmo resultado e os mesmos bytes. O caixa permaneceu em dez. Omissão, erro e mentira produziram a mesma cópia privada.

## Limites da avaliação

Cada diário tem um observador, uma pessoa avaliada, uma proposição e até 16 recepções em segundos distintos. O coordenador autentica o ramo e os episódios de observação direta. O perfil limita a recuperação a sete dias por repasse e exige um novo turno para transmitir. A próxima oferta é a disposição pessoal avaliada em FUT-11. A efetivação de um novo crédito exige outro contrato.

## Prova física

O Apple M1 de 16 GiB executou 711 despachos e 711 linhas em cada modo. O coletor conferiu a ordem dos lotes, as larguras 64, 128 e 256, a identificação do dispositivo e a saída integral do consumidor.

| Entrada | Despachos | Linhas | Maior lote | Maior quadro em bytes |
| --- | --- | --- | --- | --- |
| `hc_society_v1` | 711 | 711 | 1 | 12.288 |

Os tempos totais incluem a abertura do consumidor, a supervisão e o transporte. Cada modo teve uma execução completa.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 26.361.961 | Saída de referência |
| Instrumentado | 31.367.177 | Validação de shaders ativa a cada despacho |
| Balanço | 27.019.956 | Nenhum objeto próprio pendente |
| Medição | 26.328.619 | Uso do dispositivo de volta à base |

O RSS combinado chegou a 22.429.696 bytes nas autorizações. A menor estimativa de memória disponível foi de 13.819.057.274 bytes. O dispositivo indicou um pico de 393.216 bytes e margem mínima de 12.884.508.672 bytes. O maior buffer vivo ocupou 12.288 bytes. A variação máxima foi de 0 bytes para uma reserva de até 16.384 bytes.

## Tempos por despacho

A primeira observação de cada intervalo aparece separada das seguintes. A mediana e o percentil 95 usam as demais amostras do modo de medição, com o percentil na posição 0,95 × N arredondada para cima. O comando mais longo levou 824 µs e a última autorização chegou em até 427.724 µs.

| Intervalo | Primeiro em µs | N restante | Mediana em µs | p95 em µs |
| --- | --- | --- | --- | --- |
| Envio até a autorização 1 | 367.505 | 710 | 3.405 | 3.808 |
| Contexto e pipeline, de 1 a 2 | 58.419 | 710 | 20.942,5 | 23.362 |
| Preparo do buffer e codificação, de 2 a 3 | 538 | 710 | 295 | 317 |
| Submissão até conclusão | 543 | 710 | 517 | 679 |
| Retorno de HCS1, de 96 a 5 | 107 | 710 | 40 | 50 |
| Envio até a autorização 5 | 427.724 | 710 | 25.594 | 28.082 |

Os intervalos incluem o custo da instrumentação e podem se sobrepor. O tempo entre as autorizações inclui o protocolo do supervisor. A medição não isola a fila e a cópia nem estima a latência de uma interação completa do jogo.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. O coletor conferiu os hashes das 25 bibliotecas Metal incorporadas. Os resultados se limitam ao M1. A comparação com CUDA continua pendente.

## Reprodução

O [anexo](<FUT-12.txt>) tem SHA-256 `7cd78ab0fcd8d645a9487868ce841e06596555183759f5930e6de6c311e5156f`. A saída de referência tem SHA-256 `99baf8b367b5198e9bcf9324b7a8d4fb39b910a06a886637c58bb28f7309b2ba`. O anexo reúne a identificação do ambiente, os hashes dos coletores e dos módulos, as saídas por despacho e os controles. Os caminhos privados foram substituídos após o cálculo dos hashes dos arquivos originais.

Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada, inclusive em HEAD destacado. Use os [coletores](<../../../scripts/metal/qualify.sh>) e o [plano](<../../../scripts/metal/plans/rumors.py>) daquela revisão. Na raiz, execute uma carga por vez. A base explícita permite repetir a prova após a integração.

```bash
cargo test --workspace --frozen
python3 -B scripts/metal/test_suite.py
destino="$(mktemp -d)/prova"
bash scripts/metal/qualify.sh rumors "$destino" e40e2ef100523d65bcf8004250edf45ae59424a6
python3 -B scripts/metal/record.py rumors "$destino"
```

Compare a saída e as verificações com os registros do anexo. Os tempos, identificadores de processos e amostras de memória variam entre execuções. Os arquivos de tentativas anteriores são registros históricos.
