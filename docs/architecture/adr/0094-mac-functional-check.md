# ADR 0094 — Conferir os kernels no Mac antes do aceite na RTX

**Aceito em 28/12/2026.** O mantenedor autorizou a janela de até oito fichas proposta no [PR #174](https://github.com/frederico-kluser/ai-fantasy/pull/174), incluindo a adaptação do verificador. [D-48](<../../planning/decisions.md#motor-nativo-em-rust-e-gpu>) altera a ordem de desenvolvimento de D-47. O [ADR 0090](<0090-native-gpu-engine.md>) continua definindo onde o produto executa.

## Contexto

A placa de referência exige Linux. O Mac mini permite conferir o host e executar o PTX revisado em um simulador do driver, isolado da biblioteca distribuída. Exigir uma visita à placa para cada nova ficha interrompe o desenvolvimento mesmo quando o próximo contrato só consome o cálculo já testado, como a reserva de VRM-01 usada pelas arenas em VRM-02.

O [ensaio de 26/12](<../../evaluation/2026-12-26-mac-simulator.md>) encontrou os mesmos resultados nas 48 famílias comparadas. Os controles detectaram 86 de 156 falhas plantadas. O ensaio não mede VRAM física, tempo da placa, compilação pelo driver, supervisão nem todas as corridas de hardware. A retomada de cena que falhou por prazo na RTX continua em investigação.

## Decisão

- Adotar a [qualificação v2](<../../engineering/functional-qualification.md>). Conservar o protocolo anterior e os recibos integrados. Permitir a sequência de desenvolvimento com até oito fichas consecutivas em estado `Conferida`. Um relatório `-sim` registra o PTX, o simulador, os casos funcionais dos três testes, os controles negativos e as obrigações físicas.
- Manter o prefixo de `Concluída` separado e aprovado em ordem. A quitação acrescenta um recibo `-gpu` e preserva a prova de simulação. A nona vaga depende da quitação mais antiga. Uma ficha puramente física só avança na máquina de referência.
- Comparar o simulador com a placa caso a caso. Suspender a sequência e o uso do simulador em divergência até explicar a causa e revalidar. Manter supervisão independente e todos os limites de memória. Exigir os recibos antes de certificar marcos, divulgar desempenho ou distribuir a biblioteca.

## Consequências

Uma sessão física pode cobrir várias fichas já preparadas. Uma falha tardia pode obrigar a rever até oito fichas. A fila única conserva a ordem de dependências e o vínculo de cada revisão com seu PR. A alternativa de aguardar a placa a cada ficha anteciparia a descoberta de falhas físicas, ao custo de mais interrupções. A execução sem GPU continua indisponível no produto. O simulador e o [arnês experimental](<../../evaluation/2026-12-26-mac-simulator.txt>) ficam restritos a testes.

## Alcance da conferência

A [proposta original](https://github.com/frederico-kluser/ai-fantasy/pull/174) identificou 22 fichas com ao menos uma medida física. A tabela separa a parte que exige a RTX das atividades que podem ter teste funcional. A [qualificação v2](<../../engineering/functional-qualification.md#como-avançar>) fixa os casos em que o recibo físico é obrigatório para prosseguir.

| Fichas | Limite do simulador |
| --- | --- |
| VRM-01, VRM-02 e VRM-07 | O conjunto de buffers vivos pode ser conferido. O pico do driver, a ausência de alocações durante o passo e a interrupção supervisionada exigem a placa. |
| DET-05 e GEO-08 | A ordem lógica e os vetores de terreno podem ser repetidos. A carga real continua na qualificação. |
| VDA-04, VDA-06, VDA-08, LOC-08, ESC-08 e BAS-07 | Cenários curtos ajudam a encontrar a primeira diferença. Antes de aumentar a escala é preciso medir a carga na máquina alvo. |
| VEL-01 a VEL-08 e LIB-06 a LIB-08 | Tempos, limites de máquina e ensaios do pacote distribuído dependem do ambiente de referência. |

A [prévia de VRM-01](<../../evaluation/2026-12-28-vrm-01-preview.md>) mostra a diferença entre os bytes vivos que o simulador cobra e as reservas arredondadas usadas no planejamento. Para conferir uma ficha, registrar no próprio prompt as provas já disponíveis e as que ainda faltam. Se um controle com falha plantada passar, explicar o motivo e cobrir a lacuna antes de confiar no resultado.

## Alternativas consideradas

Aguardar a placa para cada mudança reduziria o retrabalho em caso de divergência. Alugar uma GPU permitiria outras execuções, com custo e transferência dos artefatos para fora da máquina local. Traduzir os kernels para Metal introduziria outro compilador e outro modelo de execução. O ensaio local usa o mesmo PTX revisado que a equipe levará à RTX.
