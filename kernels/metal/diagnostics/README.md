# Controles de memória e sincronização no M1

Estes arquivos pertencem exclusivamente ao laboratório de [VRM-08](<../../../docs/planning/prompts/VRM-08.md>). A coleta usa uma cópia temporária do supervisor e do executor. A compilação normal do produto não importa os controles.

## Plano antes da execução

- Exercitar 257 linhas para incluir um grupo final com uma única linha ativa em blocos de 64, 128 e 256. Conferir todos os registros, as duas bordas, a confirmação do dispositivo, a instrumentação do pipeline e a saída do processo.
- Testar separadamente limites de coluna, estado de inicialização, concorrência no grupo, participação em barreira e disputa de propriedade global. Executar primeiro o caso íntegro e depois a cópia com uma tentativa inválida. A função de teste registra a violação antes que o acesso ilegal ocorra. Em todas as variantes as barreiras físicas têm participação uniforme.
- Exigir zero no caso íntegro e recusa do supervisor com o bit previsto na linha 256, a única ativa do último grupo no negativo. O coletor precisa rejeitar códigos genéricos, negação sem o detector esperado, outra geometria, log duplicado ou incompleto e saída inesperada.

## Plano de rastreamento HCVM

Em uma segunda cópia isolada, observar todas as chamadas de escrita de cada linha de `Index`, `Step` e `Read`. Guardar a contagem de tentativas, largura, endereço e dono apenas na memória do executor. Publicar somente totais e resultados da verificação. Conferir cada operação antes de reutilizar o registro. Rejeitar posição omitida, escrita em coluna indevida, duplicação e regiões sobrepostas. Introduzir duas escritas consecutivas iguais no índice negativo para confirmar que a contagem detecta uma duplicação que o valor final ocultaria.

Recusar um sinal na linha zero em vez da última. Exigir a contagem de duas tentativas nas 257 linhas do índice, com todos os outros campos intactos. Exigir a autorização final do supervisor antes da saída intencional da cópia negativa. Rejeitar recusa genérica, contagem parcial ou endereço adulterado.

Cobrir 1, 31, 32, 33 e 257 linhas com leitor nas três geometrias. Testar também a ausência da fila com 257 linhas. Manter separado o preço da instrumentação. A prova de consumo da biblioteca distribuída permanece a da versão íntegra.

## Execução no Apple M1

Executar com o Rustup e a versão do Xcode do [perfil físico](<../../../docs/engineering/native-metal.md>). Cada coletor cria uma pasta nova, preserva as saídas por processo e interrompe a sequência no primeiro erro inesperado. Os binários de laboratório ficam em pastas temporárias independentes. As ferramentas são locais e os casos dispensam rede.

```bash
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
out=$(mktemp -d)
d=kernels/metal/diagnostics
rustc --edition=2024 -Dwarnings --test "$d/host.rs" -o "$out/oracles"
"$out/oracles"
python3 -B "$d/test_collect.py"
python3 -B "$d/test_trace.py"
python3 -B "$d/collect.py" "$out/pairs"
python3 -B "$d/trace_hcvm.py" "$out/stores"
bash kernels/metal/validate.sh "$out/comparison"
```

O código Metal de teste em [checks.metal](<checks.metal>) declara os cinco pares de tentativas. O primeiro usa a fronteira lógica antes de acessar uma linha. O segundo usa uma marca de inicialização ao lado de uma palavra fisicamente preenchida. O terceiro conta tentativas atômicas concorrentes para uma posição compartilhada. O quarto confere o conjunto de participantes de uma barreira lógica. O quinto registra a disputa de duas threads no dispositivo por um mesmo destino. Os casos ímpares produzem os sinais 1, 2, 4, 8 e 16. O supervisor recusa a carga após conferir todas as palavras. O compilador do produto permanece separado desse laboratório.

O [rastreador de escritas](<trace_hcvm.py>) compila cópias do código Rust de memória com instrumentação na função que grava uma coluna. A identidade de cada variante fica congelada no roteiro. A ponte converte o ponteiro de destino para um inteiro só no ensaio, para o [oráculo](<stores.rs>) verificar o intervalo. Nenhum endereço sai do executor. O registro de 67.848 bytes fica depois do cabeçalho de 112 bytes. Cada thread ativa tem onze posições privativas de 24 bytes. Uma segunda gravação no mesmo campo marca a posição como duplicada. A leitura ocorre após a confirmação do Metal. O oráculo exige contagem unitária nas saídas, intervalos disjuntos, larguras e donos exatos e sentinelas intactas em todas as posições sem escrita.

Os diagnósticos próprios cobrem as tentativas descritas e as escritas de HCVM observadas. A confirmação de `shaderValidation` demonstra a instrumentação do pipeline. Um sinal do diagnóstico próprio não constitui um alerta nativo do driver. A atribuição de todas as escritas de outros protocolos e o balanço completo de recursos do processo continuam sujeitos a verificação separada.

## Cobertura complementar de VRM-08

Executar uma coleta por vez em diretórios novos. Cada procedimento descreve suas cópias temporárias, validações e limitações.

- [Colunas HCVM](<../../../docs/engineering/native-hcvm-safety.md>) inclui tamanhos de fronteira, leituras e propriedade das saídas.
- [Quadros HCPR e HCQ6](<../../../docs/engineering/native-frame-safety.md>) confere a ordem de acesso de cada comando, as filas e as guardas.
- [Recursos Metal](<../../../docs/engineering/native-metal-balance.md>) confere as identidades e a ordem de entrega e devolução.
- [Processos e transferências](<../../../docs/engineering/native-host-safety.md>) verifica o heap Rust, descritores, filhos e leituras sob compactação.
