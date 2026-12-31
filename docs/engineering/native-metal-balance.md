# Balanço dos recursos Metal

O [ensaio de VRM-08](<../planning/prompts/VRM-08.md>) observa os recursos do adaptador Metal em uma cópia temporária do executor.

## Plano anterior aos testes

1. Aceitar devoluções por identidade com reutilização de endereços após a última referência. Exigir uma aquisição e uma devolução por referência adicional da fila. Recusar uma referência perdida, identidade trocada, API de liberação incorreta e devolução em dobro.
2. Conferir a pilha de pools na thread do executor. Exigir que cada encoder de computação ou cópia termine antes da submissão do próprio comando. Recusar comando submetido sem conclusão observada. Distinguir comando vazio, comando descartado antes da autorização e conclusão.
3. Conferir as contagens por processo nas larguras 64, 128 e 256. Rejeitar registros ausentes ou alterados, medir a saída antecipada após a segunda reserva e verificar cada interrupção cooperativa. Registrar à parte os recursos ainda vivos antes da contenção pelo supervisor.
4. Em processos novos, alterar somente as observações do laboratório. Exigir a recusa específica de cada controle e um balancete íntegro para a execução correspondente.

## Método

O [coletor](<../../kernels/metal/diagnostics/trace_balance.py>) prepara uma cópia privada com o [adaptador](<../../kernels/metal/diagnostics/balance_bind.py>). O binário continua usando a porta de admissão, as permissões, o monitor, os prazos, a verificação dos dados e as seis bibliotecas Metal originais. A coleta usa uma rodada própria, sem as variáveis opcionais de rastreamento de preço, fila ou publicação. O ensaio de arenas inclui o anel de transferências.

O [registro](<../../kernels/metal/diagnostics/balance_hook.rs>) observa o retorno das chamadas na thread do executor. O [oráculo](<../../kernels/metal/diagnostics/balance_book.rs>) identifica cada objeto pelo endereço enquanto vive. A última devolução apaga essa identidade. Os endereços ficam no processo. O log contém uma linha por executor, com contagens de aquisição e devolução separadas por uma barra.

| Campo | Aquisição | Encerramento exigido |
| --- | --- | --- |
| `pool` | `objc_autoreleasePoolPush` | `objc_autoreleasePoolPop` do último token |
| `device` | `MTLCreateSystemDefaultDevice` | `objc_release` |
| `data` | `dispatch_data_create` | `dispatch_release` |
| `library`, `function`, `pipeline` | Fábricas `new` da biblioteca, função e estado | `objc_release` para cada identidade |
| `queue`, `retain` | Fábrica da fila e cada `objc_retain` da fila persistente | Uma devolução por referência, incluindo a inicial |
| `bytes`, `length` | Fábricas de buffers com cópia e com comprimento | `objc_release` de cada buffer |
| `command` | `objc_retain` do comando | `objc_release` após a conclusão ou descarte antes do envio |
| `compute`, `blit` | Encoder emprestado pelo comando | `endEncoding` para a mesma identidade antes de `commit` |

O campo `submitted` mede as chamadas de `commit`. Só o estado 4 observado pelo executor aumenta `completed`. O comando vazio usado para medir o custo da fila aparece em `empty`. Na interrupção cooperativa o comando já codificado aguarda autorização. A negativa do supervisor permite descartá-lo sem submissão e aumenta `discarded`. Cada coluna de contagens deve coincidir com a matriz prevista para o processo inteiro.

A simulação de congelamento retém a resposta depois de o dispositivo concluir o comando 47. O registro `held=true` exige nesse ponto quatro referências abertas, uma para cada um dos campos `pool`, `device`, `pipeline` e `bytes`. O coletor confere o relatório de pressão do supervisor, que exige o sinal 9 e a observação da saída do filho. Esse encerramento demonstra contenção externa. A devolução voluntária desses quatro recursos permanece sem medição.

## Reprodução no M1

Siga o [perfil físico do Metal](<native-metal.md>) com o dispositivo livre. Use a raiz da revisão conferida. Guarde a saída completa de cada comando.

```bash
export PATH="$(dirname "$(rustup which --toolchain 1.100.1 rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
d=kernels/metal/diagnostics
out=$(mktemp -d)
rustc --edition=2024 -Dwarnings --test "$d/balance_tests.rs" -o "$out/book"
"$out/book"
python3 -B "$d/balance_test.py" -v
python3 -B "$d/trace_balance.py" "$out/balance"
```

O laboratório registra as identidades do executável e das bibliotecas em `identities.txt`, os comandos e os códigos de saída em `status.txt` e a saída integral de cada processo em arquivos `.log`. A compilação ocorre em pasta temporária com uma tarefa de cada vez. A série para no primeiro desvio.

A rodada `history` usa o diagnóstico `metal` completo. Em seguida, cada largura executa 257 linhas com e sem leitor e os 10 mil ciclos de arena após aquecimento. A recusa `partial` ocorre após a aquisição do segundo buffer da sonda com leitor. O detector exige a marca da injeção, as duas devoluções e o erro de alocação, mesmo com a primeira reserva já guardada em outro escopo.

Cada controle negativo altera só uma cópia dos registros de uma execução válida com leitor. Os oito casos omitem uma devolução, repetem uma devolução, trocam uma identidade, invertem a pilha, usam a API de liberação errada ou apagam um encerramento de encoder, uma submissão ou uma conclusão. O coletor exige o erro de verificação no filho e a recusa do supervisor. Um processo íntegro repete a carga ao final.

O balanço cobre a propriedade explícita na fronteira do adaptador. Alocações internas dos frameworks, retenções privadas do driver e o heap Rust têm escopos distintos. Os seletores emprestados de leitura não transferem propriedade. A prova de acessos, sentinelas e escritores dos kernels tem coleta separada.
