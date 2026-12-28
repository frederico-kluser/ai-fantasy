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
