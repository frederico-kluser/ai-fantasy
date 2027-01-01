# POR-01 · Comparação do relógio e interrupções na RTX

**Resultado parcial de 01/01/2027.** A execução normal na RTX produziu os mesmos 21.973 bytes das quatro execuções no M1. O supervisor interrompeu as séries de diagnóstico em CUDA. O [aceite físico](<../../engineering/multiplatform-qualification.md#medição-física>) continua bloqueado. A comparação abrange o relógio de [RIT-01](<RIT-01.md>) na revisão ensaiada. A troca de salvamentos de JOG-03 e as extensões FUT exigem provas próprias.

## O que foi verificado

- T1 · O [comparador](<../../../scripts/clock_profiles.py>) conferiu os originais das duas máquinas, inclusive os 48 registros de referência e os sete cortes por largura, com 64, 128 e 256 threads. Ordem, concessões, eventos pendentes, pausa, retomada, cursor e sorteios coincidiram. O vetor tem SHA-256 `e841491d15062c0173a2e4e4f7693486b4f6e8cc160f245a9de18c62ed410dbc`.
- T2 · Cada plataforma recusou o perfil da outra com saída 1, diagnóstico de incompatibilidade e zero bytes de resposta. O exemplo no Linux usou explicitamente `cuda-rtx-4070-laptop`. Os três testes do consumidor, quatro testes de seleção do driver e 38 testes do comparador passaram. Sem a coleta CUDA, a comparação falhou por falta de `ids`.
- T3 · A série normal confirmou 63 despachos de relógio e seis de contador, todos com autorização, conclusão e `live=0`. A medição do M1 consta no [registro Metal](<POR-01-metal.txt>). As cinco sondas isoladas da RTX distinguiram o caso íntegro da falha induzida. Faltou completar os quatro diagnósticos no processo filho do produto.

## Identidade e medições

Os dois perfis usaram a revisão `60c41ebc4778b1a9b51863ed851a955631f13d24`, árvore `f37fe8e055aa5be1989f0884599e284d71514ff0`. A [receita de coleta](<../../engineering/native-clock-profiles.md>) fixa a comparação. O [anexo CUDA](<POR-01-cuda.txt>) conserva os arquivos da execução normal, incluindo o inventário e as somas dos executáveis. Os anexos usam finais de linha LF.

Na RTX 4070 Laptop, Linux x86-64, driver 610.57.04, Rust 1.100.1 e nightly de 20/12/2026, o primeiro preparo offline parou pela ausência de `rustc-literal-escaper`. Após preparar as fontes fixadas com a [receita nativa](<../../engineering/native-build.md#preparar-as-ferramentas>), duas construções em destinos novos reproduziram os 50 módulos PTX e 50 manifestos da revisão. O módulo `history` teve SHA-256 `b77045547297303e5262656300ce8d9c6b56c560e0935f22c3bc5b5e9d9949fd`. A coleta normal, com alimentação externa e sem cache JIT compartilhado, ocorreu entre 15:33:49 e 15:35:57 UTC, incluindo a construção.

| Medida | Apple M1 | RTX 4070 Laptop |
| --- | --- | --- |
| Tempo do consumidor normal | 3.895.813 µs | 117.215.604 µs |
| Maior intervalo do comando medido | 750 µs | 3.877 µs |
| Pico de RSS observado | 32.260.096 B | 652.869.632 B |
| Mínimo de memória disponível | 11.242.076.897 B | 18.623.598.592 B |
| Pico de dispositivo no M1 ou cobrança global na RTX | 2.506.752 B | 1.086.652.416 B |
| Menor margem recomendada no M1 ou VRAM livre na RTX | 12.882.395.136 B | 7.499.087.872 B |

No M1 os sensores de memória e intervalo vêm da passagem instrumentada para margens. A RTX acumulou 115.102.791 µs até o encerramento dos processos supervisionados. O maior intervalo de GPU foi 3.539.969 ns. O amostrador registrou zero bytes fixados e mínimo de 87.143.038.976 B livres em disco. A cobrança de VRAM inclui terceiros. Uma passagem por perfil, com caminhos distintos de preparação e transporte, não mede o ganho de uma arquitetura sobre a outra.

## Diagnósticos e interrupções

Os [registros de diagnóstico](<POR-01-diagnostics.txt>) separam tentativas, saídas parciais, erros e supervisão. O anexo remove caminhos privados, nome da máquina e identificadores locais de processos. Consulte as [fontes dos ensaios](<POR-01-diagnostic-sources.txt>) como registro de revisão. As sondas são programas externos e não fazem parte da biblioteca. `CHECKOUT`, `PROOF`, `CONTROL` e `MONITOR` substituem diretórios locais. A compilação de controle usou a opção explícita `+ptx78` também para o acessor de memória compartilhada. Os hashes de origem nos registros se referem aos arquivos locais antes da substituição de caminhos.

O Compute Sanitizer 2026.2.0.0 acompanhou os descendentes com `--target-processes all`. A captura identificou `hc-guard --idle-child`. Em CUDA cada despacho confirmado registrou entrada `hc_history_v1`, hash do módulo, largura, número de linhas e tempo. O supervisor permaneceu ativo. Os controles isolados executaram um bloco cada, sob monitor separado e contexto privado.

| Controle | Caso íntegro | Negativo observado |
| --- | --- | --- |
| memcheck, acesso | 0 erros | Leitura de quatro bytes desalinhada dentro da própria reserva de oito bytes |
| memcheck, vazamento | 0 bytes | Quatro bytes retidos até a destruição do contexto privado |
| initcheck | 0 erros | Leitura global de quatro bytes sem inicialização |
| racecheck | 0 riscos | Conflito de escrita entre as threads 0 e 32 na mesma posição compartilhada |
| synccheck | 0 erros | Máscara de sincronização inválida em uma warp de 32 threads |

O primeiro negativo de sincronização detectou o erro, mas levou 236.675 µs e houve falha de limpeza com código 719. A sonda seguinte usou relatório de dispositivo e término do kernel inválido, manteve o monitor, confirmou a limpeza do contexto e sinalizou os argumentos inválidos em 11.209 µs. O controle de corrida usa um acessor de endereço de oito bytes compilado com Clang. Os kernels de diagnóstico são Rust. Cada negativo aceito gerou o diagnóstico específico e código 77. O acesso desalinhado não exercita uma leitura além da alocação.

Na carga real de `memcheck`, o controle de símbolo ausente pede `hc_not_exported` em cada contexto. O [driver](<../../../crates/driver/src/device/link/mod.rs>) exige que `cuModuleGetFunction` devolva 500. O primeiro relatório identifica a chamada em `Link::absent`. O código 500 esperado foi preservado nos relatórios. Uma resposta inesperada, outro erro ou vazamento também impede a qualificação.

| Tentativa no produto | Despachos confirmados de 69 | Primeiro impedimento |
| --- | --- | --- |
| mem-1 | 1 | Instrumentação do consumidor com código de saída 87 para erro de API. O supervisor indicou `Late` no segundo despacho. |
| mem-2 | 1 | Relatório por consumidor sem substituir o código de saída. Atraso no segundo despacho. |
| mem-3 | 12 | Um relatório por processo supervisionado. O 13º lançamento registrou 141.435 µs de parede e 141.088.761 ns de GPU. O limite de 100 ms interrompeu o lote. |
| mem-4 | 60 | Carregamento antecipado e relatório de dispositivo. A interrupção no 61º devolveu erro de transporte onde o caso esperava recusa de tempo. |
| mem-5 | 10 | Seleção de processos `hc-guard` e afinidade de CPU de 0 a 15. O 11º despacho expirou. |
| mem-6 | 8 | Admissão externa adicional por disponibilidade de recursos. O 9º despacho expirou. |
| initcheck-1 | 0 | O primeiro processo instrumentado excedeu o prazo. |
| racecheck-1 | 0 | O primeiro processo instrumentado excedeu o prazo. |
| synccheck-1 | 7 | A autorização do 8º despacho consta na supervisão. Faltou a conclusão no prazo. |

Cada interrupção encerrou a tentativa. As linhas de tentativas diferentes não formam uma execução única. `Late` por si só não identifica a causa no dispositivo. Uma ferramenta que terminou sem apontar erros antes de receber o trabalho não certifica o kernel.

## Limite de escrita e retomada

Em `hc_history_v1`, cada thread ativa recebe uma linha de 2.048 bytes pelo índice global. A marca de dono combina o índice e a largura. O [verificador de lote](<../../../crates/driver/src/device/probe/batch.rs>) confere as guardas, a entrada, a conclusão e essa marca. O contador Metal usa um quadro próprio em `hc_draws_v1`. A conferência final de dono por linha não conta todas as escritas intermediárias.

Para retomar, medir no processo supervisionado os intervalos de preparação do módulo, autorização, execução e retorno individualmente. O [monitor](<../../../crates/driver/src/bin/hc-guard/inspection.rs>) também limita a espera antes da conclusão. Preservar os prazos, o controle de símbolo ausente, a entrada do perfil de referência e a supervisão. Repetir as quatro ferramentas com o mesmo vetor em uma máquina sem cargas concorrentes. Rever cada relatório e a primeira diferença. Qualquer mudança da revisão técnica exige nova coleta no M1 e na RTX.

## Repetir a comparação normal sem GPU

Na árvore que contém os anexos, defina `SRC` como o caminho absoluto de `docs/evaluation/poc` e `OUT` como um diretório novo fora das árvores Git. Na árvore limpa da revisão técnica, execute o trecho abaixo com essas variáveis. O extrator usa apenas os nomes listados. A coleta original do M1 confirmou zero bytes em `incompatible.out`. O empacotamento Metal conservou uma quebra de linha no lugar da saída vazia e abreviou os caminhos locais de compilação em `clock.log`.

```bash
set -eu
python3 -IB - "$SRC" "$OUT" <<'PY'
from hashlib import sha256
from pathlib import Path
from sys import argv

src, dst = map(Path, argv[1:])
m1 = (src / "POR-01-metal.txt").read_bytes()
rtx = (src / "POR-01-cuda.txt").read_bytes()
if sha256(m1).hexdigest() != "5d8d71f817cc67f28267e1ce43ef6cc9e50104d1ee4c45e1f8d2bc00e289adf8":
    raise ValueError("anexo Metal")
if sha256(rtx).hexdigest() != "c7c1e590be027478fb6bd7f18c68c6f155bf9294054002b0138e99734162c9c9":
    raise ValueError("anexo CUDA")
dst.mkdir(mode=0o700)
names = ("ids incompatible.out incompatible.err incompatible.status clock.log "
         "clock/plain.out clock/plain.err clock/instrumented.out clock/instrumented.err "
         "clock/balance.out clock/balance.err clock/manifest.json margins-2/margins.identities "
         "margins-2/margins.log margins-2/margins.out margins-2/margins.err")
for name in names.split():
    data = m1.split(f"----- {name} -----\n".encode())[1].split(b"\n----- ")[0]
    if name == "incompatible.out" and data == b"\n":
        data = b""
    file = dst / "m1" / name
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_bytes(data)
(dst / "rtx").mkdir()
names = ("ids tools elapsed inspect.out inspect.err plain.out plain.err plain.status "
         "incompatible.out incompatible.err incompatible.status SHA256SUMS")
for name in names.split():
    header, _, rest = rtx.partition(b"\n")
    size = int(header.split()[2].lstrip(b"("))
    if header != f"----- {name} ({size} bytes) -----".encode():
        raise ValueError(name)
    (dst / "rtx" / name).write_bytes(rest[:size])
    rtx = rest[size+1:]
PY
python3 -B scripts/clock_profiles.py 60c41ebc4778b1a9b51863ed851a955631f13d24 "$OUT/m1" "$OUT/rtx"
```

A comparação dos originais e a releitura dos dois anexos produziram as três mesmas linhas do início do registro de diagnóstico. O resumo do anexo CUDA é `c7c1e590be027478fb6bd7f18c68c6f155bf9294054002b0138e99734162c9c9`. O resumo do anexo de diagnósticos é `4bc9283af1ac0bb0be6262680813af50c6b63ef28cc099d377e4afda6a81b68d`. As fontes de diagnóstico têm resumo `10478d7552f0baa911c5a256d23e8b17cb8dfacc530d9a85122767fe7a8a40cd`. Os três resumos usam SHA-256.
