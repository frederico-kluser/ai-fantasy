# LIN-02

Perfil gpu

O [consumidor de histórico](<../../../crates/engine/examples/check_chronicle.rs>) executou a [ficha LIN-02](<../../engineering/society-dag.md#lin-02>) na revisão `ea8e60ba88138293dd0e7c24b39b323d3ca355fc` sobre `7f009760d6dea19d1555d4a6fac0649592068450`. A [receita HCF1](<../../engineering/native-chronicle.md>) fixa os encontros e o turno de trabalho de uma vila em crise.

- T1 · A vila de 100 pessoas chegou ao dia 30. Outro processo reabriu o dia 15 e avançou até o dia 30. Os moradores, as contas, as vendas, as conversas de cada dia e os bytes foram iguais. O caixa ficou em 13.700, a compradora em 86.310, a dívida em zero, o cursor em 7 e o evento 31 pendente.
- T2 · No dia 15, a consulta a 77 recuperou a cópia de 18, que ouvira 17 no dia 5. Trocar o local ou o leitor devolveu ausência. No mercado, a dívida de 100 continuava aberta e a testemunha 8 recusou novo crédito com confiança −3.000.
- T3 · No ramo do dia 15, o cursor era 5 e a agenda conservava 20, 23 e 31. O encontro de 23 permanecia inacessível. A consulta preservou os bytes. A continuação do ramo em memória igualou a origem no mês inteiro sem alterar os registros originais.

## Tentativas e alcance

Os primeiros testes falharam pela ausência da API, do prefixo do diário e da camada de gravação. O teste de uma data alterada com selo recalculado alcançou o executor indisponível. A correção antecipa a validação do calendário inteiro. Danos simples recebem `Format`. Os 306 testes da biblioteca passaram, inclusive a reprodução integral dos 98 lotes gravados do mês. A execução física incluiu por largura 98 lotes diretos, 39 da continuação em memória e 98 da reabertura e continuação em outro processo.

A comparação entre processos usa um canal privado. HCF1 contém o diário, a identificação da receita e o dia. A prova compara separadamente o estado reconstruído e os bytes. A consulta depende da autorização do leitor pelo coordenador. O cenário comprova continuidade para o calendário ensaiado e mantém o dia 31 como pendência.

## Prova física

O Apple M1 de 16 GiB executou 705 despachos de história por modo, com 25.653 linhas nas larguras 64, 128 e 256. A ordem de cada lote, o dispositivo, a largura e a saída coincidiram com o plano. Os tempos incluem a supervisão e o transporte.

| Modo | Total em µs | Verificação |
| --- | --- | --- |
| Comum | 35.487.678 | Saída de referência |
| Instrumentado | 35.349.839 | Validação de shaders ativa a cada despacho |
| Balanço | 35.393.068 | Nenhum objeto próprio pendente |
| Medição | 35.663.118 | Uso do dispositivo retorna à base |

Nas autorizações, o RSS combinado chegou a 34.603.008 bytes. A menor estimativa de memória disponível foi 12.960.063.815 bytes. O pico indicado pelo dispositivo foi de 606.208 bytes, com margem mínima de 12.884.295.680 bytes. O maior buffer vivo ocupou 212.992 bytes e a variação chegou a 212.992 bytes para uma reserva máxima de 212.992 bytes. O intervalo máximo de submissão até conclusão foi de 22.260 µs e a autorização final levou até 410.861 µs.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e 15 pares de testes íntegros e negativos de VRM-08. As bibliotecas de dispositivo permaneceram inalteradas. As medições valem para o perfil Metal ensaiado. A prova física do perfil CUDA está pendente.

## Reprodução

O [anexo](<LIN-02.txt>) tem SHA-256 `c8a327e7b829b085409645831fb30556e4b017115362a7a9b00e9b71ea46d37e` e inclui as identidades de módulos, os controles e os registros por despacho. Prepare o [perfil Metal](<../../engineering/native-metal.md#execução-local>) em uma cópia limpa da revisão ensaiada. Extraia as seções `ids`, `ready.sh`, `qualify.sh`, `plan.py`, `probe.py` e `margins.py` para uma pasta vazia fora do projeto. Exporte o caminho absoluto em `D` e execute `bash "$D/qualify.sh"`. Para repetir após a integração, use a base da primeira linha de `ids` onde os coletores consultam `origin/main`. Execute também `cargo test --workspace --frozen`.
