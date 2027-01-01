# Troca de salvamentos no Apple M1

O [coletor de POR-02](<../../scripts/metal/portable.py>) executa o [consumidor Rust](<../../crates/engine/examples/check_portable.rs>) em dois processos por configuração. Um processo gera os salvamentos no M1. O outro lê os dois arquivos recebidos da RTX 4070 Laptop. A prova completa da [ficha](<society-dag.md#por-02>) inclui também a continuação na RTX dos arquivos gerados no M1 e os controles físicos dos dois perfis.

## Preparação e coleta

Na raiz limpa da revisão técnica comum, defina `REV` com os 40 dígitos do commit conferido por canal independente. Use uma pasta privada `INPUT` com os arquivos `cut.hcf` e `walk.hcw` da RTX. Confira a origem e os hashes antes da transferência. Reserve um caminho novo `OUT` fora da árvore e um diretório separado `CARGO_TARGET_DIR` para a compilação local. Prepare as [ferramentas do M1](<native-metal.md#execução-local>). Mantenha uma única carga física por vez, inclusive durante a preparação e entre as duas máquinas.

```bash
set -euo pipefail
umask 077
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RUSTUP_AUTO_INSTALL=0
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
test "$(git rev-parse HEAD)" = "$REV"
test -z "$(git status --porcelain)"
python3 -B scripts/metal/test_portable.py
bash scripts/metal/ready.sh
cargo build --frozen --release -p hermeneutic-core --example check_portable
bash scripts/metal/ready.sh
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
python3 -B -u scripts/metal/portable.py "$REV" "$INPUT" "$OUT"
```

O perfil é o Apple M1 de 16 GiB ligado à alimentação. Antes e depois de cada processo, o coletor registra hora UTC, indicador de memória, pressão, alimentação, mínimo de espaço entre o destino e os temporários e espaço do volume interno, nessa ordem. Cada arquivo de extensão `.log` traz entre as duas amostras o código de saída e o tempo do processo em nanossegundos. Exige pressão normal, indicador de pelo menos 66%, ao menos 11 GiB disponíveis para os registros e temporários e pelo menos 50 GiB livres em `/System/Volumes/Data`.

A [admissão](<../../scripts/metal/margins.py>) exige seis leituras seguidas a partir de 72% ou 41 a partir de 66%, com pressão normal e intervalo de três segundos. A [supervisão por despacho](<native-metal.md#supervisão>) permanece ativa, inclusive os limites de 100 ms por comando e dez segundos por processo filho. Preservar falhas e registros parciais, investigar a primeira divergência e usar destino novo após recuperação e nova admissão.

## Matriz e reabertura

| Pasta | Largura | Verificação |
| --- | --- | --- |
| `plain-64`, `plain-128`, `plain-256` | 64, 128, 256 | Ordem, geometria, saídas e cópias dos registros individuais |
| `instrumented-64` | 64 | Validação ativa para a entrada de história em cada despacho |
| `balance-64` | 64 | Balanço de recursos do [executor diagnóstico](<native-metal-balance.md>) |
| `margins-64` | 64 | Autorizações, picos, margens, tempos e retorno ao consumo de base |

Cada configuração contém `export` e `import`, com os arquivos do consumidor em pastas próprias. A execução comum usa os binários de entrega. Balanço e margens usam cópias temporárias separadas, compiladas uma vez por modo para as duas direções. O coletor confere o manifesto e os hashes das bibliotecas Metal incorporadas. O [plano do mercado](<../evaluation/poc/JOG-03.md>) fornece a ordem de referência.

| Etapa | Exportação | Reabertura |
| --- | ---: | ---: |
| Vila até o dia 15 | 59 | 59 |
| Caminhada pendente | 7 | 22 |
| Confirmação e reenvios | 9 | 9 |
| Vila dos dias 16 a 30 | 39 | 39 |
| Despachos por processo | 114 | 129 |

O [arquivo HCF1](<native-chronicle.md#arquivo-privado-hcf1>) acompanha a vila de 100 pessoas com semente 91. O [arquivo HCW1](<native-walk.md>) acompanha a compradora 7 até a próxima intenção. O consumidor repete a entrega de oito porções em 42 e usa o ramo 2, revisão 15 e ação 32. A caminhada interrompida aos dez segundos termina com a porta bloqueada. O avanço até o dia 30 parte da origem preservada.

Transferir para a RTX somente `plain-64/export/cut.hcf` e `plain-64/export/walk.hcw` como entradas. Conferir os hashes de ambos e comparar, na volta, também os de `month.hcf`, `closed.hcw`, `day15.txt` e `day30.txt`. As transcrições incluem informações privadas da simulação e ficam sob guarda do coordenador.

## Leitura dos resultados

Na revisão técnica disponível localmente, o comando abaixo refaz as comparações sem carregar o driver. Confere os nomes fixados no programa, as somas em `SHA256SUMS` e o conteúdo de `summary.json`. A integridade do conjunto depende de conferir a soma do próprio inventário por um canal independente.

```bash
python3 -B scripts/metal/portable.py --verify "$OUT"
```

- **Escala temporal.** `total15` cobre formação ou reabertura até o dia 15. `total30` soma esse tempo aos dias 16 a 30. A caminhada tem medição separada. Para as margens, o coletor recompõe os mesmos grupos a partir dos registros do supervisor. O pico por amostragem pode deixar de observar variações entre leituras. A memória do M1 é unificada.
- **Consultas.** Em cada horizonte, os mesmos 100 leitores consultam o mercado do dia 15 com consumo rápido e lento. `lookup_ns` mede a leitura de uma cópia já filtrada. `elapsed_ns` inclui a espera solicitada de 1 ms no modo lento. A resolução do relógio no M1 pode produzir 0 ns em consultas curtas. O resumo conserva essas amostras em `zeros`, registra a primeira leitura, a média, p50 e p95 por posto superior e o máximo. O tempo do processo inclui a inicialização e as gravações.
- **Limites.** A coleta mede 15 e 30 dias com população fixa. Os dois períodos compartilham o prefixo. O resultado de consulta vale para dados residentes. Compilar, coletar e reler o conjunto deixa pendentes os [controles cumulativos](<multiplatform-qualification.md#medição-física>) independentes, incluindo os 66 pipelines e os 15 pares de controles do M1, e a conferência das duas direções entre perfis.
