# Troca de salvamentos na RTX 4070 Laptop

[POR-02](<society-dag.md#por-02>) compara o mesmo consumidor Rust nos dois perfis. Teste a árvore limpa da revisão técnica, com os PTX e os manifestos [reconstruídos](<native-module.md>). Execute uma única carga física supervisionada por vez. Guarde cada tentativa em pasta nova e privada, fora do Git. Sob pressão, pare a sequência e investigue a causa antes de iniciar outra coleta. Os [limites](<gpu-qualification.md>) valem também para instrumentação.

## Plano de testes

1. Testar a seleção de cada família, o retorno ao módulo geral e a recusa de arquivos adulterados. Verificar a ordem de 114 despachos na geração e 129 na retomada, os tempos e as reservas.
2. Transferir o corte da vila e uma caminhada pendente em ambos os sentidos. Conferir os seis resultados com a gravação de JOG-03. Verificar eventos, extratos, intenção seguinte, resposta repetida e conflito.
3. Medir o dia 15 e o dia 30 com 100 pessoas. Em cada corte, consultar o episódio do dia 15 como cada um dos 100 moradores, primeiro com leitura imediata e depois com atraso no consumidor. Separar as latências da consulta em memória e do consumidor. Conferir os picos por fase e os diagnósticos em ambos os sentidos.

## Sequência

Use Rust 1.100.1, Git e Python 3.11 ou superior. Defina `REV` com o commit técnico completo, `CARGO_TARGET_DIR` com a pasta externa de compilação, `COMPUTE_SANITIZER` com o executável conferido e `RTX` com uma pasta nova. O [coletor CUDA](<../../scripts/portable_cuda.py>) pede a inspeção ao supervisor de referência antes de cada série. Cada despacho tem autorização própria. A instrumentação adiciona uma espera entre processos para verificar a pressão e preserva o prazo de cada lançamento.

```bash
set -euo pipefail
umask 077
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RUSTUP_AUTO_INSTALL=0
python3 -B scripts/portable_cuda_test.py
python3 -B scripts/portable_results_test.py
cargo test --frozen -p hermeneutic-core --lib recorded_portable
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo build --frozen --release -p hermeneutic-core --example check_portable
mkdir "$RTX"
for width in 128 64 256; do
    mkdir "$RTX/plain-$width"
    scripts/portable_cuda.py "$REV" "$RTX/plain-$width/export" "$width" plain
done
```

Envie somente `cut.hcf` e `walk.hcw` de `$RTX/plain-128/export/data` ao [M1](<native-portable-metal.md>). Receba os dois arquivos da geração independente em `plain-64/export` no diretório `$RTX/m1`. Confira tamanhos e SHA-256 antes e depois de cada transferência. Os dois arquivos viajam como dados. Compile os executáveis localmente. Os registros privados de comparação ficam separados dos arquivos do jogo.

```bash
for width in 128 64 256; do
    scripts/portable_cuda.py "$REV" "$RTX/plain-$width/import" "$width" plain "$RTX/m1"
done
for tool in racecheck memcheck synccheck initcheck; do
    mkdir "$RTX/$tool-128"
    scripts/portable_cuda.py "$REV" "$RTX/$tool-128/export" 128 "$tool"
    scripts/portable_cuda.py "$REV" "$RTX/$tool-128/import" 128 "$tool" "$RTX/m1"
done
python3 -B scripts/portable_results.py "$REV" "$METAL" "$RTX"
```

Os diagnósticos podem preceder a transferência quando usados apenas na geração. A verificação final requer uma cópia privada das duas coletas completas e a revisão técnica disponível no Git. Ela confere os registros do M1, a telemetria e os PTX da RTX, os dois pares transferidos, as saídas em bytes e os hashes congelados. Confira separadamente os controles negativos e a propriedade das escritas. O verificador usa o mesmo contrato de [relatórios do relógio](<../../scripts/clock_sanitizer.py>), incluindo a sondagem deliberada de um símbolo ausente em cada contexto do memcheck.

O processo inclui a abertura do cliente e a escrita dos arquivos. O tempo da vila soma a geração ou reconstrução do corte e, para o dia 30, a continuação. A caminhada tem diário próprio. As consultas acontecem em memória e incluem respostas ausentes. Os percentis usam o posto superior. O histórico muda de extensão com população, cenário e calendário fixos. Declare essas condições ao publicar as medidas.
