# Comparar o relógio em Metal e CUDA

[POR-01](<society-dag.md#por-01>) compara o relógio em dois perfis físicos na mesma revisão. A [primeira coleta](<../evaluation/poc/POR-01-rtx.md>) confirmou a trajetória e revelou atrasos com a instrumentação CUDA.

Na revisão `0548e06b`, a [nova coleta na RTX](<../evaluation/poc/POR-01-clock-cuda.txt>) reproduziu o vetor em cinco execuções completas. O lançamento mais demorado levou 39.291 µs em `memcheck`. As [tentativas anteriores à confirmação](<../evaluation/poc/POR-01-ensaios.txt>) incluem o recuo sob pressão no quinto processo de `initcheck`. Os quatro modos Metal na mesma revisão produziram os mesmos 21.973 bytes. Veja os [tempos, margens e controles](<../evaluation/poc/POR-01.md>) dos dois perfis.

## Primeira coleta de referência

### Coleta do M1

Na revisão `60c41ebc4778b1a9b51863ed851a955631f13d24` o exemplo executou 69 despachos em cada um dos quatro modos. Os 48 registros de [RIT-01](<../evaluation/poc/RIT-01.md>) foram conservados e os 21 cortes adicionais coincidiram entre os modos. O SHA-256 da saída é `e841491d15062c0173a2e4e4f7693486b4f6e8cc160f245a9de18c62ed410dbc`. O pedido explícito do perfil CUDA no Mac saiu com código 1 sem publicar dados.

A medição registrou pico de RSS de 32260096 bytes, pico no dispositivo de 2506752 bytes e intervalo máximo de 750 µs entre submissão e conclusão. As 66 verificações instrumentadas e os 15 pares de controles de segurança passaram. O [registro local](<../evaluation/poc/POR-01-metal.txt>) inclui as identidades, a supervisão e a execução preliminar na revisão `c2eb28b2a82b4910460cd4e907207f99289a0ae2` com o mesmo vetor. O SHA-256 do registro é `5d8d71f817cc67f28267e1ce43ef6cc9e50104d1ee4c45e1f8d2bc00e289adf8`.

### Coleta da RTX

Na mesma revisão, os 69 despachos da passagem normal terminaram em 117.215.604 µs. O maior lançamento levou 3.877 µs de parede. O [anexo CUDA](<../evaluation/poc/POR-01-cuda.txt>) conserva a saída e a telemetria. O [relatório](<../evaluation/poc/POR-01-rtx.md>) mostra como reler os dois anexos sem executar a simulação.

Os [diagnósticos](<../evaluation/poc/POR-01-diagnostics.txt>) registram os controles isolados e as interrupções no produto. Na passagem instrumentada mais longa, o supervisor confirmou 60 dos 69 despachos antes de interromper. Em outra passagem, o 13º lançamento excedeu 100 ms. O diagnóstico de cada ferramenta ficou incompleto naquela revisão. Alterar a revisão técnica exige repetir a coleta do M1 e da RTX.

### Como localizar os atrasos

Para rever a coleta inicial, separar no último despacho de cada tentativa a admissão, a solicitação de memória (`request_us`), a autorização (`grant_us`) e a resposta (`reply_us`). Sete interrupções ficaram sem registro de autorização. Em `synccheck-1` houve autorização e faltou resposta. Em `mem-3` houve resposta e o lançamento levou 141.435 µs. O intervalo até a solicitação inclui o preparo do filho e a carga do módulo. Um campo ausente fica sem medida.

Na retomada, manter o preparo a frio, o supervisor, as margens, o orçamento de observações e o teto de 100 ms por lançamento. Cada uma das quatro ferramentas precisa terminar sua própria série de 69 despachos com o vetor completo. Conservar as interrupções anteriores.

## Plano

1. **T1 · Mesma trajetória.** Executar [check_clock](<../../crates/engine/examples/check_clock.rs>) uma vez por perfil nas larguras 64, 128 e 256. Conferir os 48 registros de RIT-01, os lotes mistos e os sete cortes completos por largura. Comparar ordem, concessões, agenda, atividades, cursor e sorteios, inclusive após a pausa e a passagem de 32 bits. Uma divergência ou um corte ausente bloqueia a prova.
2. **T2 · Sem fallback.** Pedir o perfil do outro sistema. Exigir código 1, mensagem de perfil incompatível e nenhuma resposta. Conferir os testes de modelo incorreto, integrada sem candidata e arquitetura incompatível. No Linux, somente a abertura de referência por `Gpu::open` seleciona `simulate`. A escolha padrão de `LocalGpu::open` continua local e produz `acceptance=false` mesmo na RTX. No Mac, conferir o modelo de cada despacho. A seleção do transporte sozinha não prova a placa.
3. **T3 · Recursos por perfil.** Confirmar 63 chamadas de relógio e seis de contador por execução, módulos revisados, 69 conclusões e liberação, margens, recusas e tempos. No M1 o contador usa `draws`. Na RTX os dois usam a imagem CUDA `clock` com a entrada `hc_history_v1`. Os recibos anteriores da imagem completa `history` devem ser relidos com o comparador da respectiva revisão. Tratar memória unificada, RSS, RAM fixada e VRAM conforme os respectivos sensores. Preservar os brutos e todo aborto.

## Preparação comum

Trabalhar na raiz de uma cópia Git limpa da mesma revisão técnica completa nos dois computadores. Conferir o SHA esperado por canal independente antes de executar. Transferir os objetos e as referências Git necessários offline, sem configuração remota, credenciais, diretórios de usuário ou binários de outra plataforma. Preparar antes as [ferramentas e fontes fixadas](<native-build.md#preparar-as-ferramentas>). Definir `REV` com o SHA de 40 dígitos, `D` como caminho absoluto **ainda inexistente** fora da árvore e `CARGO_TARGET_DIR` como área nova local, fora de `D`. Uma placa e uma carga supervisionada por vez. Aplicar o [orçamento](<gpu-qualification.md#orçamento-verificável>) antes de compilar e durante o ensaio. Parar na primeira falha ou pressão crítica e guardar a pasta. Cada nova tentativa usa outro destino.

```bash
set -euo pipefail
umask 077
export CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0 CARGO_BUILD_JOBS=1
export GIT_TERMINAL_PROMPT=0 GIT_NO_LAZY_FETCH=1
test "$(git rev-parse HEAD)" = "$REV"
changes=$(git status --porcelain)
test -z "$changes"
test ! -e "$D"
test ! -e "${CARGO_TARGET_DIR:?}"
python3 -B scripts/clock_profiles_test.py
cargo test --frozen -p hermeneutic-core --example check_clock
cargo test --frozen -p hermeneutic-driver --lib -- given_a_wrong_model given_an_integrated_card_alone given_an_incompatible_architecture
```

## RTX 4070 Laptop em Linux x86-64

Antes da coleta, conferir os [requisitos do supervisor](<native-supervision.md>) e a [identificação da placa](<native-device.md>). Guardar a reprodução dos módulos conforme a [receita PTX](<native-module.md>). O CI compara todas as famílias. A seleção de referência espera uma única RTX elegível com capacidade 8.9. O [coletor](<../../scripts/collect_clock_cuda.sh>) compila na máquina, testa a recusa do outro perfil, executa `inspect` e passa o nome explícito ao consumidor. O supervisor repete a admissão por lote. Nenhum UUID entra no inventário exportado. A verificação com `sha256sum -c` abaixo vale apenas para a pasta recém-criada nesta máquina. Ao receber os resultados, usar o comparador offline com a lista fixa de nomes.

```bash
bash scripts/collect_clock_cuda.sh "$REV" "$D"
(cd "$D" && sha256sum -c SHA256SUMS)
```

Conferir `tools`, `inspect.out`, `inspect.err`, `elapsed`, `ids`, os códigos de saída, os registros do supervisor em `plain.err` e as decisões em `plain.out`. O grupo de cada despacho deve passar por Idle, Admit, Monitor e Retreat(Requested), com autorização antes da reserva, confirmação, liberação e `live=0`. O limite do lançamento é 100 ms. O total do consumidor inclui transporte, inspeções, carga e encerramento. A VRAM cobrada é a leitura conservadora global do amostrador. Não atribuir toda a variação ao kernel.

### Cobertura do supervisor

O consumidor chama o supervisor. A [política de referência](<../../crates/driver/src/bin/hc-guard/policy.rs>) identifica o processo filho e o [lançador Linux](<../../crates/driver/src/bin/hc-guard/linux.rs>) usa `systemd-run --user --scope` para abrir outra instância de `hc-guard`. O filho executa a operação de GPU, comunica por canais binários e tem a saída de erro descartada pelo supervisor. O arquivo `plain.err` registra a supervisão.

Para comprovar cobertura, acompanhar os processos descendentes desde o consumidor e guardar relatórios independentes. Em cada relatório identificar a entrada real, o lançamento e o módulo. Não iniciar o filho isoladamente nem substituir o supervisor. Se a instrumentação não alcançar o lançamento, se o protocolo falhar ou se o orçamento for ultrapassado, preservar a tentativa e manter a qualificação pendente.

O coletor normal não injeta erros. Para o aceite ainda são necessários os [controles de execução](<gpu-qualification.md#segurança-de-memória-em-execução>) de acesso, inicialização, concorrência e sincronização e a comprovação da propriedade das escritas. Cada detector precisa demonstrar que reconhece sua falha isolada. O retorno bem-sucedido do exemplo íntegro é insuficiente para estabelecer essa cobertura.

### Como repetir as quatro séries na RTX

Na mesma revisão limpa, preserve `CARGO_TARGET_DIR` e a pasta `D` da coleta comum. Use um caminho absoluto em `COMPUTE_SANITIZER` para o executável verificado do Compute Sanitizer. Reserve outra pasta nova em `SERIES`. O [coletor](<../../scripts/diagnose_clock_cuda.py>) é o intermediário entre o exemplo e o supervisor. Ele confere os executáveis, espaça as chamadas antes de abrir o supervisor, mantém os canais da aplicação e exige um relatório de `hc-guard --idle-child` para cada chamada. A inicialização usa `CUDA_MODULE_LOADING=EAGER`, `CUDA_MODULE_DATA_LOADING=EAGER` e duas threads de carga do driver. Nenhuma dessas opções altera os limites do supervisor.

```bash
set -euo pipefail
export COMPUTE_SANITIZER CARGO_TARGET_DIR
mkdir -m 700 "$SERIES"
for tool in racecheck memcheck synccheck initcheck; do
    scripts/diagnose_clock_cuda.py "$tool" "$D" "$SERIES/$tool"
done
```

No arquivo `admission`, cada linha traz a posição, o `request_us` anterior, a espera extra em µs, a RAM disponível em MiB, a variação da pressão integral em µs, o uso da GPU em porcentagem e a memória de vídeo ocupada em MiB. O limite de espera é de 180 segundos antes do processo. Essa espera entra no tempo total do consumidor. Após uma interrupção, preserve tudo e investigue a causa. Uma coleta independente após a recuperação começa pelo primeiro despacho em outro destino.

Em `memcheck`, confira a única consulta intencional de símbolo ausente por contexto em [Link::absent](<../../crates/driver/src/device/link/mod.rs>). O driver exige o código 500 do CUDA. O [verificador](<../../scripts/clock_sanitizer.py>) recusa qualquer outro diagnóstico, inclusive vazamento, processo incorreto, tempo nulo ou série incompleta. Os resumos limpos de inicialização e sincronização têm o mesmo texto. Preserve também o comando de coleta, a ferramenta registrada e os controles negativos isolados.

Depois de verificar a [comparação offline](#comparação-offline) com o M1, execute na revisão técnica limpa com `RTX` apontando para a pasta da coleta comum.

```bash
for tool in racecheck memcheck synccheck initcheck; do
    python3 -B scripts/clock_sanitizer.py "$tool" "$SERIES/$tool" "$M1" "$RTX"
done
```

## M1 em macOS

Usar o [ambiente Metal](<native-metal.md#execução-local>) inclusive o PATH e a biblioteca LLVM antes dos testes comuns. Reaproveitar os coletores revisados do [anexo de RIT-01](<../evaluation/poc/RIT-01.txt>). A referência local `origin/main` deve identificar a base da coleta. Preservar a primeira linha de `ids` com essa base. Conferir a identidade do anexo antes de extrair os quatro programas locais. Nunca executar código recebido junto com resultados.

```bash
export D S="$D"
test "$(sysctl -n machdep.cpu.brand_string)" = 'Apple M1'
mkdir "$D"
git rev-parse origin/main HEAD 'HEAD^{tree}' > "$D/ids"
python3 -B - "$D" <<'PY'
import hashlib, sys
from pathlib import Path
raw = Path("docs/evaluation/poc/RIT-01.txt").read_bytes()
if hashlib.sha256(raw).hexdigest() != "72982c6e61514fc1ffe4558e0ba96f2d6f72b734ad38590a552455d952c0ad4a":
    raise SystemExit("Erro: anexo divergente — Solução: confira a árvore de RIT-01")
for name in ("ready.sh", "qualify-clock.sh", "clock.py", "margins.py"):
    data = raw.split(f"----- {name} -----\n".encode())[1].split(b"\n----- ")[0]
    (Path(sys.argv[1])/name).write_bytes(data)
PY
bash "$D/qualify-clock.sh" > "$D/trial.log" 2>&1
python3 -B -u "$D/margins.py" "$D/clock" --output "$D/margins-2"
release="$CARGO_TARGET_DIR/release"
status=0
"$release/examples/check_clock" "$release/hc-guard" cuda-rtx-4070-laptop \
    > "$D/incompatible.out" 2> "$D/incompatible.err" || status=$?
echo "$status" > "$D/incompatible.status"
test "$status" = 1
test ! -s "$D/incompatible.out"
printf '%s\n' 'Erro: perfil incompatível — Solução: confira o sistema e a placa do ensaio' \
    | cmp - "$D/incompatible.err"
```

Revisar os diagnósticos em `trial.log`, a incorporação de todas as bibliotecas fixadas na revisão, os modos comum, validação e balanço em `clock` e a quarta passagem em `margins-2`. Conferir leituras antes e depois da reserva, retorno à base e margem do conjunto recomendado. O [protocolo físico](<multiplatform-qualification.md#medição-física>) exige ainda controles independentes de limites, inicialização, concorrência, sincronização e propriedade das escritas nos dois perfis. Repetir no M1 os controles instrumentados aplicáveis de [VRM-08](<native-hcvm-safety.md>). Na RTX executar os casos íntegros e os negativos isolados com as [quatro ferramentas do Compute Sanitizer](<gpu-qualification.md#segurança-de-memória-em-execução>), incluindo o processo filho que de fato carrega o módulo. Registrar versões e abrangência. Se faltar cobertura, manter o aceite pendente.

## Comparação offline

Revisar e conservar os originais. Transferir os resultados sem código executável, chaves ou identificadores privados. Preservar os nomes e os bytes dos registros, inclusive as quebras de linha e o `SHA256SUMS` da RTX. Usar arquivos regulares de até 4 MiB cada. O comparador lê onze nomes fixos da RTX e confere as somas sem abrir caminhos fornecidos no inventário. Em uma cópia Git limpa da revisão ensaiada, apontar `M1` e `RTX` para as coletas verificadas.

```bash
python3 -B scripts/clock_profiles.py "$REV" "$M1" "$RTX"
```

O [comparador](<../../scripts/clock_profiles.py>) confere revisão, árvore, recusa do perfil incompatível e igualdade das saídas. A primeira linha divergente identifica onde iniciar a revisão.

- **Relógio.** Os 48 registros de RIT-01 fixam o vetor anterior. Os sete cortes por largura usam o diagnóstico Rust de `check_clock` da mesma revisão. Conferir os eventos completos, decisões, agenda, IDs ativos, cursor, prévias conhecidas e coincidência dos sorteios repetidos em vários cortes. Os testes offline usam valores sintéticos para palavras ainda sem registro físico.
- **Metal.** O comparador lê a tabela completa de `LIBRARIES` em [build.py](<../../kernels/metal/build.py>) na revisão ensaiada. O manifesto, `clock.log` e `margins.identities` devem conter exatamente os mesmos nomes e hashes. A identificação é por biblioteca. Duas bibliotecas que exportam `hc_history_v1`, como `history` e `resident`, exigem registros separados quando ambas constam na tabela. O teste do anexo de RIT-01 usa apenas as identidades originais daquela revisão. Conferir os três modos do ensaio e, na quarta execução, validar as autorizações, o preço de cada lote, o uso e a margem em cada fase, a liberação até a base e os picos recalculados das 69 chamadas.
- **CUDA.** Cruzar o inventário e o resultado de `inspect` com cada despacho. Conferir as promessas de memória e disco, a janela de pressão de 250 ms, a amostra nova antes da autorização e o encerramento. O campo `supervised_us` soma os tempos até recolher cada processo. O total do consumidor deve cobrir essa soma.

As somas detectam alterações após a coleta. A autenticação da origem, a revisão dos brutos e os controles negativos continuam necessários. Repetir ao ampliar a cobertura. Só registrar conclusão após revisar as duas provas físicas, as tentativas e as limitações.
