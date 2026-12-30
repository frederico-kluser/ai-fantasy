# Construção nativa do Hermeneutic Core

[Contrato](<native-contract.md>) · [RIG-02](<../planning/prompts/RIG-02.md>) · [Decisão de plataforma](<../architecture/adr/0090-native-gpu-engine.md>)

Para macOS com Apple Silicon, siga o [perfil de compilação e execução Metal](<native-metal.md>). Os comandos NVPTX abaixo dizem respeito à plataforma CUDA.

## Plano de testes anterior à construção

1. **T1 · Isolamento.** Em uma pasta limpa, extrair apenas os manifests, travas, perfis e fontes Rust. Remover do ambiente credenciais, caminhos do protótipo, Node, navegador e interpretadores. Permitir os compiladores, o ligador e os componentes previamente instalados. Com a rede de resolução desligada, construir a biblioteca Rust Linux e o arquivo de biblioteca NVPTX em saídas separadas. Exigir a arquitetura declarada 8.9 e a rejeição da compilação do dispositivo para o host. Conferir a integridade de ambas as travas.
2. **T2 · Fronteiras.** Conferir a árvore completa de cada workspace no alvo real e com todas as condições ativadas. Em cópias independentes inserir a ferramenta de teste no motor, o driver nos kernels, uma dependência de desenvolvimento indireta e uma dependência condicional inativa na máquina local. Renovar a trava de cada cópia. Esperar erro identificado mesmo com trava válida. Trocar uma licença e alterar uma versão em cópias distintas. O controle íntegro passa.
3. **T3 · Reprodução.** Repetir T1 em outra raiz, com diretório de saída e cache Cargo independentes. Normalizar apenas o prefixo absoluto das raízes. Comparar byte a byte os dois inventários por alvo, os inventários com todas as condições, as duas travas e as versões de compilador. A distribuição com o código de `core` também precisa ser a mesma.

A regressão de cada fronteira deve ser visível antes de instalar a verificação. A contagem de cobertura exclui o alvo de dispositivo. Nenhum ponto de entrada de simulação, módulo carregado ou comando para o driver faz parte desta prova.

## O que já compila

Para validar a admissão, a leitura de pressão e a parada de um filho ocioso, consulte a [supervisão de carga](<native-supervision.md>). A [inspeção do dispositivo](<native-device.md>) usa o mesmo supervisor para conferir a arquitetura, os limites e a VRAM pelo driver NVIDIA.

O [workspace principal](<../../Cargo.toml>) entrega a biblioteca `hermeneutic-core` para Linux x86-64. Sua primeira consulta, `build_info()`, informa a versão compilada, a interface de driver exigida e a arquitetura 8.9. Funciona mesmo sem placa. A [sonda de carga](<native-module.md>) reproduz uma imagem `cdylib` em PTX e a carrega em contexto próprio. A execução de regras terá outra prova.

O [pacote de dispositivo](<../../kernels/Cargo.toml>) é um workspace independente. O host o exclui da resolução padrão. Ambos compartilham [tipos de largura fixa](<../../crates/schema/src/lib.rs>) sem `std`. O perfil do dispositivo recusa a compilação para a CPU. Falhas de compilação, verificação ou limites de recursos bloqueiam a sequência.

O [manifesto de dispositivo dos tipos](<../../kernels/schema/Cargo.toml>) pertence ao workspace de `kernels` e aponta para a mesma raiz Rust do [pacote do host](<../../crates/schema/Cargo.toml>). Uma dependência por caminho fora do workspace de dispositivo fez o Cargo atribuir identificadores diferentes à biblioteca ao mudar o diretório da compilação. O primeiro módulo de vila diferiu no byte 103 entre duas cópias, mesmo com `-Zroot-dir`. A correção mantém o pacote no workspace e compartilha o arquivo de origem. O inventário deve mostrar a dependência local e o próprio membro. O nome `hermeneutic-device-schema` distingue o pacote do dispositivo do pacote do host inclusive nas mutações de teste que introduzem os dois no mesmo grafo. A biblioteca dos dois se chama `hermeneutic_schema`. O manifesto PTX identifica ambos os manifestos dos tipos e a fonte comum.

Ao mudar a construção, verificar as duas raízes com caminhos distintos, comparar a saída com a referência revisada e repetir a [qualificação de todas as famílias](<native-module.md#uma-construção-fria-por-pacote>). Os testes também deslocam a dependência de volta para fora da raiz do dispositivo e exigem que a auditoria a recuse.

## Preparar as ferramentas

Usar Linux x86-64, Rustup e o ligador de sistema. Os comandos abaixo partem da raiz. Respeitar o [orçamento e a supervisão](<gpu-qualification.md#orçamento-verificável>) e manter um trabalho por vez. O Cargo do projeto limita a construção a um job e configura uma thread para os testes por padrão. Esse limite de paralelismo por si só não monitora a RAM.

| Elemento | Fixação | Função |
| --- | --- | --- |
| [Host](<../../rust-toolchain.toml>) | Rust 1.100.1, Cargo 1.100.1, edição 2024, resolver 3, Clippy e rustfmt | Compilar a biblioteca e executar o verificador. |
| [Dispositivo](<../../kernels/rust-toolchain.toml>) | nightly-2026-12-20, Rust e Cargo 1.103.0-nightly, edição 2024, resolver 3 | Reconstruir `core` no mesmo alvo dos kernels com `rust-src`. |
| LLVM da nightly | `llvm-tools` e `llvm-bitcode-linker`, LLVM 23.1.8 | Instrumentar testes e ligar o módulo da sonda em PTX. |
| [Configuração compartilhada](<../../.cargo/config.toml>) | `nvptx64-nvidia-cuda`, `sm_89` e `+ptx78` | Aplicar a mesma arquitetura e versão de PTX às dependências do dispositivo. |
| [Trava do host](<../../Cargo.lock>) e [trava do dispositivo](<../../kernels/Cargo.lock>) | Formato Cargo 4 e dependências internas exatas | Fixar versões em cada raiz. Os pacotes locais usam a versão inicial do projeto, sem publicação. |

Usar os componentes da [plataforma NVPTX do Rust](https://doc.rust-lang.org/rustc/platform-support/nvptx64-nvidia-cuda.html) e a opção [build-std do Cargo](https://doc.rust-lang.org/cargo/reference/unstable.html#build-std). A primeira preparação pode acessar as distribuições Rust e o registro de pacotes. Guardar o cache de fontes desta preparação separado de credenciais. O ambiente de construção deve estar sem substituições externas de `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS` ou compilador.

```bash
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --no-self-update
rustup toolchain install nightly-2026-12-20 --profile minimal \
  --component rustfmt,clippy,rust-src,llvm-tools,llvm-bitcode-linker --no-self-update
cargo +nightly-2026-12-20 build --locked --release --manifest-path kernels/Cargo.toml \
  --target nvptx64-nvidia-cuda -Zbuild-std=core
```

O alvo usa `core` da mesma nightly. Uma biblioteca pré-compilada para arquitetura diferente compromete o contrato binário. A [receita de RIG-06](<native-module.md#receita>) confere as opções de todas as unidades, os símbolos e os bytes produzidos.

## Construir e verificar sem rede

O modo [frozen do Cargo](https://doc.rust-lang.org/cargo/commands/cargo-build.html#manifest-options) impede atualização da trava e acesso à rede pelo resolvedor. A prova de RIG-02 também usa um espaço de rede separado. Para a biblioteca basta o primeiro comando com o compilador de host instalado. Os demais verificam o workspace e os grafos. Executar em Bash com a raiz como diretório atual.

```bash
set -euo pipefail
cargo build --release --frozen -p hermeneutic-core
cargo fmt --all -- --check
cargo clippy --frozen --workspace --all-targets -- -D warnings
cargo test --frozen --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --frozen --workspace --no-deps
cargo xtask graph
```

Executar o conjunto de dispositivo separadamente. O Rustdoc também precisa das opções de arquitetura para ler os metadados gerados para `core`.

```bash
set -euo pipefail
device=(--manifest-path kernels/Cargo.toml --target nvptx64-nvidia-cuda --release --frozen -Zbuild-std=core)
cargo +nightly-2026-12-20 fmt --manifest-path kernels/Cargo.toml -- --check
cargo +nightly-2026-12-20 build "${device[@]}"
cargo +nightly-2026-12-20 clippy "${device[@]}" -- -D warnings
RUSTDOCFLAGS="-D warnings -Ctarget-cpu=sm_89 -Ctarget-feature=+ptx78" \
  cargo +nightly-2026-12-20 doc "${device[@]}" --no-deps
```

## Inventário e fronteiras

Os inventários revisados do [host](<../../xtask/inventory/host.txt>) e [dispositivo](<../../xtask/inventory/device.txt>) mostram caminhos, arestas, versões, licenças e recursos ativos. `cargo xtask graph` consulta [cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) com todas as funcionalidades, incluindo dependências normais, de desenvolvimento e de construção. Para cada raiz compara a árvore no alvo escolhido e a união de plataformas com `--target all`. O Cargo estável lê os dois manifests para a conferência. A compilação NVPTX usa a nightly fixada. O verificador tira somente o caminho absoluto da raiz, exige a correspondência completa dos inventários e rejeita grafo vazio, resolução incompleta e aviso. Um erro interrompe a saída com alvo e linha divergente quando houver comparação.

| Componente | Versão e licença declarada | Destino e motivo |
| --- | --- | --- |
| `hermeneutic-core` | 0.0.0 · MIT | Biblioteca pública do host. Importa driver e esquema diretamente. |
| `hermeneutic-driver` | 0.0.0 · MIT | Fronteira de driver do host. Importa o esquema e o cálculo de memória e informa requisitos do adaptador. |
| `hermeneutic-memory` | 0.0.0 · MIT | [Custo de um lote](<native-memory.md>) em bytes, por campo e fase. Sem dependências e sem acesso à placa. |
| `hermeneutic-schema` e `hermeneutic-device-schema` | 0.0.0 · MIT | Tipos comuns aos dois alvos. Sem biblioteca padrão ou alocação de heap. |
| `hermeneutic-kernels` | 0.0.0 · MIT | Biblioteca de dispositivo. A única dependência do projeto é o esquema. |
| `xtask` | 0.0.0 · MIT | Ferramenta local autônoma de auditoria, fora do grafo da biblioteca. Importa apenas o cálculo de memória. |
| `std` do host | Distribuição 1.100.1 · avisos da instalação Rust | Biblioteca padrão da plataforma, inclusive processos e arquivos do verificador. |
| `core` de dispositivo | 0.0.0 · MIT OR Apache-2.0 | Tipos e operações fundamentais da nightly fixada. |
| `compiler_builtins` | 0.1.160 · MIT AND Apache-2.0 WITH LLVM-exception AND (MIT OR Apache-2.0) | Suporte do compilador para o alvo. Seu script de construção executa no host. |

Nenhum pacote de registro entra nas travas de produto desta revisão. A preparação do código-fonte de Rust resolve pacotes adicionais do próprio sysroot. Os identificadores, as licenças e a distinção entre resolução e compilação estão no recibo. A [política do Rust](https://rust-lang.org/policies/licenses/) e os arquivos `share/doc/rust/COPYRIGHT-library.html` de cada distribuição identificam os avisos dos componentes. Conservar esses avisos na revisão da distribuição. O projeto não empacota o driver nem redistribui as ferramentas nesta etapa.

Uma alteração de dependências exige rever a origem, o destino, as obrigações de licença, as travas e as duas árvores, incluindo caminhos indiretos. Editar os inventários somente após revisar o impacto e reproduzir as alterações proibidas em cópias temporárias. A verificação não escreve as expectativas nem corrige a árvore que inspeciona.

Os [testes de recibos](<native-evidence.md>) usam arquivos versionados e criam históricos temporários com Git. A API do motor continua independente de Git. O modo de confirmação online é separado dos testes e requer a CLI `gh` autenticada.

## Reprodução em duas raízes limpas

O ensaio abaixo usa Bash, Bubblewrap, GNU tar, jq e ferramentas do sistema Linux da máquina de referência. Os controladores ficam do lado de fora. Dentro de cada ambiente há um compilador por vez, as bibliotecas do sistema, cinco executáveis de ligação e montagem, Git para os repositórios sintéticos dos testes, utilitários de verificação, a cópia de fontes, as referências numéricas, os caches de compilação e diretórios temporários. Nos testes de transporte, um processo de teste usa `sh`, `cat`, `cmp`, `false` e `rm` para conferir a requisição e devolver respostas gravadas. Ele só escreve na própria área de teste. A biblioteca não requer esses utilitários para simular. Os testes de cache do driver usam o diretório privado indicado por `HC_TEST_CACHE_PARENT` no mesmo volume da cópia de fontes. A variável é exclusiva dos testes. Sem ela, os testes usam a pasta do pacote. O isolamento desliga a rede, limpa o ambiente e mantém as fontes somente para leitura. A receita considera o layout local com bibliotecas em `/usr/lib`. Em outra distribuição, rever os caminhos e registrar a diferença.

Executar os dois blocos abaixo na mesma sessão, com o código ensaiado em HEAD. Criar uma área nova e popular a pasta de preparação uma única vez. Não copiar o perfil pessoal do Cargo. Na máquina de referência a preparação precisou dos metadados e fontes do registro consultados por `build-std`. O diretório exibido no início guarda as saídas para auditoria.

```bash
set -euo pipefail
proof=$(mktemp -d)
printf '%s\n' "$proof"
CARGO_HOME="$proof/prepared" CARGO_TARGET_DIR="$proof/warmup" \
  cargo +nightly-2026-12-20 build --locked --release --manifest-path kernels/Cargo.toml \
    --target nvptx64-nvidia-cuda -Zbuild-std=core
stable=1.100.1
nightly=nightly-2026-12-20
cpu=x86_64-unknown-linux-gnu
gpu=nvptx64-nvidia-cuda
tool_dir="$HOME/.rustup/toolchains"
run_in_box() {
  local tool=$1
  shift
  local bin args=() flags='-D warnings' out=host
  for bin in ar as cc gcc ld git sha256sum sh cat cmp false rm;do args+=(--ro-bind "/usr/bin/$bin" "/usr/bin/$bin");done
  if [[ "$tool" == "$nightly" ]];then
    flags+=' -Ctarget-cpu=sm_89 -Ctarget-feature=+ptx78'
    out=device
  fi
  bwrap --die-with-parent --unshare-all --clearenv --proc /proc --dev /dev --tmpfs /tmp \
    --ro-bind /usr/lib /usr/lib --symlink usr/lib /lib --symlink usr/lib /lib64 --symlink lib /usr/lib64 --symlink usr/bin /bin \
    "${args[@]}" --ro-bind "$tool_dir/$tool-$cpu" /opt/rust \
    --ro-bind "$base/source" "/$name" --bind "$base/artifacts" /out \
    --bind "$base/cargo" /cache --bind "$base/home" /home/native \
    --chdir "/$name" --setenv PATH /opt/rust/bin:/usr/bin \
    --setenv HOME /home/native --setenv HC_TEST_CACHE_PARENT /home/native \
    --setenv CARGO_HOME /cache --setenv CARGO_NET_OFFLINE true \
    --setenv CARGO_TARGET_DIR "/out/$out" --setenv RUST_TEST_THREADS 1 --setenv CARGO_INCREMENTAL 0 \
    --setenv RUSTDOCFLAGS "$flags" -- "$@"
}
```

Em cada raiz os caminhos do pacote e do cache são independentes. Conceitos como revisão de compilador e entradas da árvore precisam coincidir. Comparar também o PTX com o [arquivo revisado](<../../kernels/probe/reviewed/hermeneutic_kernels.ptx>).

```bash
for label in a b; do
  name=engine-$label
  base="$proof/$label"
  mkdir -p "$base"/{source,cargo,artifacts}
  mkdir -m 700 "$base/home"
  git archive HEAD .cargo/config.toml Cargo.{toml,lock} rust-toolchain.toml crates kernels xtask eval/native \
    docs/engineering/gpu-qualification.md docs/architecture/adr/0090-native-gpu-engine.md \
    docs/evaluation/2026-12-22-rig-0{1,2}-gpu.{md,txt} |
    tar -xf - -C "$base/source"
  cp -r "$proof/prepared/registry" "$base/cargo/"
  sha256sum "$base/source"/{,kernels/}Cargo.lock > "$base/before"
  run_in_box "$stable" rustc -vV > "$base/versions"
  run_in_box "$stable" cargo -V >> "$base/versions"
  run_in_box "$nightly" rustc -vV >> "$base/versions"
  run_in_box "$nightly" cargo -V >> "$base/versions"
  run_in_box "$stable" cargo build --frozen --release -p hermeneutic-core --message-format=json > "$base/host.jsonl"
  run_in_box "$stable" cargo xtask graph > "$base/graphs"
  run_in_box "$stable" cargo test --workspace --frozen > "$base/host-tests.log"
  args=(--manifest-path kernels/Cargo.toml --target "$gpu" --release --frozen -Zbuild-std=core)
  run_in_box "$nightly" cargo build "${args[@]}" --message-format=json > "$base/device.jsonl"
  run_in_box "$nightly" cargo clippy "${args[@]}" -- -D warnings
  run_in_box "$nightly" cargo doc "${args[@]}" --no-deps
  for unit in host device;do
    jq -r 'select(.reason=="compiler-artifact")|.target.name' "$base/$unit.jsonl" |LC_ALL=C sort > "$base/$unit.packages"
    cat "$base/$unit.packages"
  done
  grep -E 'test result:.* [1-9][0-9]* passed' "$base/host-tests.log"
  sha256sum "$base/graphs"
  sha256sum -c "$base/before"
done
for result in graphs versions host.packages device.packages source/Cargo.lock source/kernels/Cargo.lock \
  "artifacts/device/$gpu/release/hermeneutic_kernels.ptx"; do
  cmp "$proof/a/$result" "$proof/b/$result"
done
cmp "$proof/a/artifacts/device/$gpu/release/hermeneutic_kernels.ptx" \
  "$proof/a/source/kernels/probe/reviewed/hermeneutic_kernels.ptx"
```

Para a prova negativa de alvo, executar `cargo build --manifest-path kernels/Cargo.toml --frozen --target x86_64-unknown-linux-gnu`. Exigir erro de compilação por alvo incorreto, mantendo a trava. As mutações de grafo usam cópias temporárias em [workspaces.rs](<../../xtask/tests/workspaces.rs>) e nunca substituem o grafo de referência.

## Cobertura de host

A [instrumentação do Rust](https://doc.rust-lang.org/rustc/instrument-coverage.html) e a [opção de cobertura de ramos](https://doc.rust-lang.org/unstable-book/compiler-flags/coverage-options.html) usam a nightly e as ferramentas LLVM correspondentes. Rodar em uma sessão separada. Somar as linhas e ramos do código instrumentável, publicar os denominadores e comparar com os [limiares](<gpu-qualification.md#controles-cumulativos>). Manter as partes sem código executável e a medição de dispositivo identificadas à parte. Uma suíte com zero ramos instrumentáveis não recebe uma porcentagem inventada.

```bash
set -euo pipefail
export RUST_TEST_THREADS=1 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
nightly=nightly-2026-12-20
llvm=$(rustc +"$nightly" --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin
out=$(mktemp -d)
printf '%s\n' "$out"
export CARGO_TARGET_DIR="$out/target" LLVM_PROFILE_FILE="$out/native-%p-%m.profraw"
export RUSTFLAGS="-Cinstrument-coverage -Zcoverage-options=branch"
cargo +"$nightly" test --workspace --tests --frozen --message-format=json > "$out/test.log"
jq -Rr 'fromjson? | select(.reason=="compiler-artifact" and .executable!=null) | .executable' "$out/test.log" |sort -u > "$out/targets.txt"
mapfile -t objects < "$out/targets.txt"
test "${#objects[@]}" -gt 0
args=()
for obj in "${objects[@]}"; do args+=(--object "$obj");done
"$llvm"/llvm-profdata merge -sparse "$out"/*.profraw -o "$out/host.profdata"
cov_args=(-instr-profile="$out/host.profdata" "${args[@]}" -ignore-filename-regex='/(tests|target|rustc)/|/.cargo/|/.rustup/')
"$llvm"/llvm-cov report "${cov_args[@]}" | tee "$out/report.txt"
"$llvm"/llvm-cov export "${cov_args[@]}" > "$out/details.json"
"$llvm"/llvm-cov show "${cov_args[@]}" --show-branches=count > "$out/source.txt"
grep -E 'test result.*[1-9][0-9]* passed' "$out/test.log"
```
