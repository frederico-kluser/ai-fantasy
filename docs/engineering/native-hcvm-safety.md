# Acessos e guardas da sonda HCVM no Apple M1

[VRM-08](<../planning/prompts/VRM-08.md>) · [Mapa de escritores](<native-writers.md>) · [Perfil físico](<native-metal-memory.md>)

## Plano antes da coleta

1. T1 verifica guardas físicas de oito bytes em ambas as extremidades de cada coluna viva e a restauração exata da imagem lógica, inclusive as lacunas. Conferir os tetos por fase com e sem leitor para 1, 31, 32, 33, 257 e o máximo admissível. Recusar zero e máximo mais um antes do executor.
2. T2 exige em toda linha o dono físico e todas as leituras e escritas da operação. Induzir isoladamente leitura fora da coluna, leitura antes da inicialização, dono estrangeiro, escrita repetida e adulteração de cada lado de uma coluna. Somente a última linha ativa do grupo parcial deve apresentar o diagnóstico previsto.
3. T3 repete a matriz em larguras 64, 128 e 256. Comparar com o oráculo de conteúdo da biblioteca. Recusar relatório incompleto, sequência errada, sinal de outro controle, excesso de custo, falha de supervisão ou código de saída inesperado.

## Como reproduzir

Use o [ambiente do M1](<native-metal.md>) e uma janela exclusiva. Os dois primeiros testes rodam no host. O coletor final usa a GPU e exige uma pasta de saída nova.

```bash
export PATH="$(dirname "$(rustup which --toolchain 1.100.1 rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
d=kernels/metal/diagnostics
out=$(mktemp -d)
rustc --edition=2024 -Dwarnings --test "$d/hcvm_oracle_test.rs" -o "$out/oracle"
"$out/oracle"
python3 -B "$d/hcvm_test.py" -v
python3 -B "$d/trace_bounds.py" "$out/bounds"
```

O [coletor](<../../kernels/metal/diagnostics/trace_bounds.py>) guarda as identidades em `identities.txt`, os argumentos e códigos em `status.txt` e cada saída em `hcvm-linhas-largura-leitor-falha.log`. Antes da compilação e de cada caso, exige pressão normal e pelo menos 66% no indicador de memória disponível. Durante a carga, continuam valendo as verificações de RAM, dispositivo e tempo do supervisor. Um erro interrompe a sequência. Preserve a pasta da tentativa.

A [preparação](<../../kernels/metal/diagnostics/hcvm_build.py>) ocorre em árvore temporária exclusiva, aceita somente as operações 8 e 9 no executor e verifica as identidades da fonte, do LLVM e da biblioteca presente no binário. A compilação normal continua usando os manifestos originais. Execute separadamente os [controles de grupo e os registros detalhados](<../../kernels/metal/diagnostics/README.md>).

## Distribuição física

A admissão usa o plano original de 16 MiB. Os pedidos de zero, 381.301 linhas sem leitor e 190.650 com leitor devem falhar antes de criar o executor. O maior caso admitido de cada modo é uma linha menor que o primeiro excesso.

O [adaptador](<../../kernels/metal/diagnostics/hcvm_adapter.rs.in>) calcula o custo adicional antes da primeira reserva. Em cada fase, a soma dos tamanhos físicos arredondados a 16 KiB por buffer precisa caber no preço agregado original. A conferência calcula também o custo alocado e a variação observada no Metal e exige retorno à base. O campo `reserved` representa o teto por buffer nessa cópia. O campo `price` mantém o teto da fase no plano comum de grão de 2 MiB.

| Reserva | Layout na cópia de teste |
| --- | --- |
| Raiz | Guarda de 8 bytes, 112 bytes imutáveis da HCVM, guarda de 8 bytes, seletor de 4 bytes, uma marca de 4 bytes por linha, fecho de 8 bytes. |
| Publicada, candidata e fila opcional | Os três campos começam 8, 24 e 40 bytes depois dos deslocamentos nativos. Cada campo recebe duas guardas de oito bytes. O alinhamento original segue a guarda da direita. |
| Índice e temporário | Guarda de oito bytes em cada lado da coluna. |

O [oráculo](<../../kernels/metal/diagnostics/hcvm_bounds.rs>) verifica em cada despacho todos os pares vivos, inclusive das reservas somente de leitura. Cada guarda identifica a reserva, o campo e o lado. O codificador confere o cabeçalho com as bases dos buffers físicos disjuntos. O executor restaura uma imagem lógica de cada vez para comparar todos os dados e lacunas com as referências do produto. Essa cópia temporária adicional de host ocupa até 4 MiB e entra na supervisão de RSS. O campo `host_price` continua descrevendo o plano original.

## Acessos e controles

A [instrumentação](<../../kernels/metal/diagnostics/hcvm_lane.rs.in>) acompanha as chamadas de leitura e escrita de colunas indiretas. Cada linha usa os 19 bits altos da marca para identificar a posição física derivada do grupo, largura e posição local. O maior índice admitido cabe em 19 bits. Os nove bits baixos identificam os acessos distintos. Os quatro restantes registram as violações. Cada thread ativa escreve somente a própria marca, inclusive ao tentar alterar outra linha.

| Operação | Leituras por linha | Escritas por linha | Máscara exigida |
| --- | --- | --- | --- |
| Index | Nenhuma | Índice | 1 |
| Step | Índice, três campos da publicada, temporário | Temporário e três campos da candidata | 511 |
| Read | Três campos da publicada | Três campos da fila | 63 |

A subida inicializa a publicada antes do primeiro comando. O executor só autoriza o passo após verificar a permutação inteira. No passo, a leitura do temporário exige a marca da escrita prévia do mesmo dono. A comparação usa a referência por linha do motor. O único campo lógico que incorpora a geometria é `next.epoch`. O oráculo aplica o proprietário da largura correspondente ao mesmo valor misturado. As contagens excluem leituras de cabeçalho, as próprias marcas e as injeções recusadas.

As injeções ocorrem na linha 256 de 257, no último comando sem leitor. Cada uma exige todas as marcas válidas e exatamente o desvio previsto. A resposta negativa precisa completar a liberação, obter a autorização final e devolver `Verification` no executor e `Dispatch` no supervisor com código 1.

| Seletor | Tentativa | Desvio obrigatório |
| ---: | --- | --- |
| 1 | Ler a linha 257 da coluna temporária | Bit 512 |
| 2 | Ler o temporário antes de escrevê-lo | Bit 1.024 |
| 3 | Gravar a linha zero a partir da linha 256 | Bit 2.048 |
| 4 | Repetir a mesma escrita válida | Bit 4.096 |
| 5 | Alterar um byte interno à guarda esquerda | Último byte da guarda esquerda do temporário zerado |
| 6 | Alterar um byte interno à guarda direita | Primeiro byte da guarda direita do temporário zerado |

Os quatro primeiros casos interceptam tentativas antes da desreferência indevida. Os dois últimos acessam bytes reservados da própria alocação. O teste cobre inicialização lógica mesmo quando o armazenamento físico já recebeu o preenchimento de segurança. A prova se limita a HCVM. A auditoria de HCPR, HCQ6, recursos próprios e sincronização exige as coletas complementares de VRM-08.
