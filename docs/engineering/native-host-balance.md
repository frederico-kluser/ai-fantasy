# Balanço de recursos no host das sondas CUDA

[VRM-08](<../planning/prompts/VRM-08.md>) · [Segurança de memória](<gpu-qualification.md#segurança-de-memória-em-execução>)

## Plano de testes

1. Detectar uma reserva mantida além do corte e um bloco excedente mesmo quando os bytes fecham. Devolver todas as reservas dos controles no fim do teste.
2. Conferir o saldo após descartar a resposta de HCVM com e sem leitor, dos 64 comandos HCPR e dos quatro pedidos HCQ6 em blocos de 64, 128 e 256.
3. Interromper aquisições parciais, cancelar entre comandos e falhar na sincronização. Conferir as liberações após drenagem.
4. Recusar a quitação de um recurso cuja liberação falhou ou cuja operação ainda pode estar em voo.

## Reprodução sem placa

```bash
cargo test --frozen -p hermeneutic-driver --lib given_host_balance_when
```

O [contador de teste](<../../crates/driver/src/device/probe/tests/heap.rs>) soma blocos e bytes alocados e liberados pelo alocador global Rust na mesma thread. O [ensaio](<../../crates/driver/src/device/tests/slots/balance.rs>) prepara as respostas e reserva espaço para o registro de chamadas antes da medição. No sucesso, resta exatamente o bloco da resposta validada. Após descartá-la e encerrar o adaptador, os dois saldos devem zerar. Os controles retêm 257 bytes e trocam uma reserva de 32 por duas de 16. O segundo detecta o bloco excedente pelo número de liberações.

O substituto das chamadas CUDA registra cada endereço reservado, cada pedido de liberação e os identificadores dos dois eventos e da fila. A conferência compara esses registros com o resultado da liberação e com os recursos ainda abertos em `Progress`.

| Sonda | Casos íntegros nas três larguras | Interrupções em bloco de 128 |
| --- | --- | --- |
| HCVM | 1, 31, 32 e 33 linhas, com e sem leitor. Para zero, teto e teto mais um, verifica apenas admissão e preço. | Falha na terceira alocação após obter dois buffers. |
| HCPR | 64 comandos sobre uma única página. | Cancelamento antes do evento 47. Falha ao esperar um evento, com e sem drenagem confirmada. |
| HCQ6 | 63/64, 64/64, 65/64 e 65/65 itens por limite. | As seis falhas de reserva, pressão e perda simulada. Recusa na liberação da página. |

Sem confirmação de drenagem, os quatro recursos ficam pendentes. Se o adaptador recusar a liberação da página, um recurso fica pendente. Ambos os casos devem devolver erro, mesmo com saldo zero no heap.

## Limites

Os testes de [memória fixada](<../../crates/driver/src/device/bindings/context/execution/pinned/tests.rs>) e de [módulo e contexto](<../../crates/driver/src/device/link/tests/mod.rs>) cobrem seus próprios adaptadores. A medição local exclui outras threads, processos interrompidos à força e alocações internas de bibliotecas e do driver. Falta observar a liberação real na placa e obter os quatro laudos do Compute Sanitizer com controles negativos e cargas íntegras.
