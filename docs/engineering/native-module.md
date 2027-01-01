# Reproduzir e carregar o módulo Rust

[RIG-06](<../planning/prompts/RIG-06.md>) · [Ferramentas e travas](<native-build.md>) · [Inspeção da placa](<native-device.md>) · [Limites da máquina](<gpu-qualification.md#orçamento-verificável>)

## O que a carga demonstra

O comando `hc-guard load` verifica o pacote, cria um contexto isolado na RTX 4070 Laptop, liga o módulo e confere as duas funções da sonda. O contador esperado é `launches=0`. Esse caminho é um diagnóstico de construção e carga. A [sonda de ABI](<native-abi.md>) mede o contrato dos registros. O [despacho](<native-dispatch.md>) mede a transformação inteira e o ciclo de vida dos recursos.

O fonte mantido é [Rust sem biblioteca padrão](<../../kernels/probe/mod.rs>). O [PTX](<../../kernels/probe/reviewed/hermeneutic_kernels.ptx>) é a saída exata do compilador para a [plataforma NVPTX](https://doc.rust-lang.org/rustc/platform-support/nvptx64-nvidia-cuda.html). A revisão inclui esse arquivo e o [manifesto](<../../kernels/probe/reviewed/manifest.txt>) para que outra máquina possa repetir a comparação offline. Cada família de [operações do motor](<native-rules.md>) tem um par de arquivos equivalente em seu subdiretório. Edições manuais de PTX invalidam a prova.

## Receita

Preparar as [distribuições fixadas](<native-build.md#preparar-as-ferramentas>), inclusive o cache do sysroot e `/usr/bin/sha256sum`. Na raiz de uma árvore limpa, manter uma única carga sob supervisão e espaço suficiente para os diretórios novos. O destino de cada compilação precisa estar ausente.

```bash
set -eu
proof=$(mktemp -d)
cargo xtask graph
cargo xtask ptx "$proof/a"
cargo xtask ptx "$proof/b"
(cd kernels/probe/reviewed && find . -type f -print | LC_ALL=C sort) > "$proof/catalog"
for run in a b; do
  (cd "$proof/$run" && find . -path ./artifacts -prune -o -type f -print | LC_ALL=C sort) > "$proof/$run.list"
  cmp "$proof/catalog" "$proof/$run.list"
done
while IFS= read -r file; do
  cmp "$proof/a/$file" "$proof/b/$file"
  cmp "$proof/a/$file" "kernels/probe/reviewed/$file"
  sha256sum "$proof/a/$file"
done < "$proof/catalog"
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
guard="${CARGO_TARGET_DIR:-target}/release/hc-guard"
"$guard" load "$proof/a"
"$guard" load "$proof/b"
```

Para qualificar a reprodução, repetir `cargo xtask ptx` em duas [raízes limpas](<native-build.md#reprodução-em-duas-raízes-limpas>) de nomes diferentes com caches independentes, sem rede. Disponibilizar `rustup`, o host estável e a nightly no mesmo ambiente de cada compilação. O compilador selecionado para o dispositivo precisa ser o da nightly mesmo com um `rustc` estável anterior no `PATH`. Compilar no CI é independente da etapa física, que requer o [ambiente do driver](<native-device.md#o-que-uma-inspeção-comprova>). Se houver mais de uma placa elegível, usar o [seletor privado](<native-device.md#seleção-local-e-privacidade>) com `load DIR --stdin`.

### Uma construção fria por pacote

`cargo xtask ptx DESTINO` exige um diretório novo. A primeira imagem da execução precisa registrar o compilador de cada uma das quatro unidades. As imagens seguintes compartilham somente `core`, `compiler_builtins` e `hermeneutic_schema` que a própria execução acabou de construir. A verificação envolve o [inventário](<../../xtask/src/ptx/shared.rs>) dos três pares de biblioteca e metadados passados com `--extern`.

- Vincular os seis arquivos ao diretório de artefatos do pacote e registrar seus resumos. A biblioteca `hermeneutic_schema` deve vir do pacote [hermeneutic-device-schema](<../../kernels/schema/Cargo.toml>). Recusar a biblioteca do host mesmo que o nome Rust coincida. Recusar caminhos externos, unidades extras, duplicatas e divergência entre os identificadores da biblioteca e de seus metadados.
- Antes de cada nova imagem, recalcular os resumos. Conferir que o Cargo identificou os mesmos três componentes como já construídos e invocou o compilador fixado exatamente uma vez para uma nova imagem do kernel. Revalidar os argumentos da arquitetura e as bibliotecas efetivamente referenciadas.
- Ao terminar o conjunto, verificar novamente os hashes do compilador, das fontes e os bytes das candidatas. A primeira divergência com a revisão encerra a qualificação com falha. O comando não promove arquivos. Uma nova invocação começa sem as bibliotecas anteriores.
- Para reproduzir uma família isolada, indicar `cargo xtask ptx DESTINO primary` ou substituir `primary` pelo nome do módulo em minúsculas. A construção isolada recompila as quatro unidades. O destino recebe diretamente o PTX e o manifesto. Comparar ambos com o par da construção completa.

O perfil de produção do pacote de kernels fixa `codegen-units = 1`. Em duas raízes independentes, 11 das 49 imagens ainda exibiam sufixos internos distintos do LLVM depois de unificar a origem dos tipos. A configuração controla a geração do código de cada módulo. As grades de execução e a quantidade de threads na GPU permanecem independentes dessa escolha. O verificador inspeciona a opção de cada chamada real de compilação e recusa omissão, duplicação ou valor diferente. A comparação entre raízes usa os bytes originais, inclusive os nomes internos.

### Da fonte ao manifesto

1. O [construtor](<../../xtask/src/ptx/mod.rs>) compara os resumos dos insumos antes e depois da construção. A lista inclui a configuração, a trava, os perfis, as raízes Rust e os arquivos compartilhados. Uma fonte compartilhada ou exclusiva entra no inventário de `INPUTS`, `family_sources` ou na [tabela de dependências diretas](<../../xtask/src/ptx/modules.rs>) lida por `shared_files` e exige renovar a prova das famílias afetadas.
2. Conferir o commit e a versão de `rustc`, o host x86-64 e o LLVM. Usar os executáveis `cargo` e `rustc` desse sysroot, sem wrappers. Registrar os hashes desses dois binários, do ligador de bitcode, de `llc` e do arquivo raiz de `core`. O último é uma identificação adicional, não um inventário completo da distribuição Rust.
3. Recompilar `core` com `-Zbuild-std=core` no alvo `nvptx64-nvidia-cuda`. Usar `--release --frozen --jobs 1 -vv` sem incremental. No [rastro real do compilador](<../../xtask/src/ptx/recipe.rs>), conferir uma invocação por unidade, o caminho do compilador, o alvo, `sm_89`, `+ptx78`, otimização 3, abort em pânico e verificação de overflow. Exigir `cdylib` no kernel. Ausência, duplicidade ou mistura bloqueia o pacote mesmo quando o último argumento produz os bytes esperados.
4. Recusar `.b128` antes de emitir o manifesto. O compilador já gerou esse parâmetro a partir de três inteiros passados juntos mesmo com `+ptx78`. A abertura no driver repete essa proteção antes de criar contexto. O teste impede a regressão conhecida e a validação física continua obrigatória. Enumerar entradas externas únicas, conferir nomes, tamanho e SHA-256. Comparar o manifesto inteiro e cada byte do PTX. A normalização é a identidade. Caminhos, horários e nomes de pessoas ficam fora do manifesto. A distribuição instalada e o checkout revisado são a base de confiança. O SHA não autentica a autoria.
5. Se uma mudança deliberada alterar a referência, a comparação falha. Manter as candidatas em diretórios separados. Conferir diferenças de fonte e de ABI, duas construções frias, os símbolos e os resumos. Só depois de revisar a candidata copiar os dois arquivos gerados para `kernels/probe/reviewed/` na branch da tarefa. Recompilar o host, repetir os controles e anexar o ensaio físico ao PR. Uma divergência externa permanece bloqueada.

## Do pacote ao fechamento

O [leitor](<../../crates/driver/src/device/image/mod.rs>) exige dois arquivos regulares com até 1 MiB de PTX e 16 KiB de manifesto. A abertura em Linux x86-64 impede seguir um link no componente final e esperar indefinidamente um produtor de FIFO. Checar UTF-8, NUL, `.version 7.8`, `.target sm_89`, `.address_size 64`, entradas, manifesto, bytes e SHA-256 antes da seleção. O supervisor calcula o resumo sobre os próprios bytes conferidos. O filho só pode usar a imagem imutável embutida, com um único NUL final. O protocolo transfere o resumo, nunca um caminho local ou ponteiro.

1. Repetir admissão, isolamento e inspeção do driver no próprio filho. Exigir nova amostra do supervisor após o perfil e antes da autorização. O valor `context=none` descreve a inspeção. Usar sempre o menor espaço livre conservador observado, pelo menos 2.576 MiB antes da autorização.
2. A [sessão de carga](<../../crates/driver/src/device/link/mod.rs>) usa o mesmo dispositivo, processo e thread. Desabilitar o cache de compilação CUDA. Ler o espaço livre do contexto antes e depois da carga. Exigir pelo menos 2.064 MiB, que incluem a reserva para a sonda. Acompanhar também a pressão global em paralelo.
3. Confirmar os símbolos distintos `hc_abi_v1` e `hc_dispatch_v1` com versão binária 89. Uma consulta adicional exige o erro 500 para `hc_not_exported`. Manter os três controles em toda carga. Nenhum buffer de domínio é necessário.
4. Invalidar os empréstimos das duas funções, descarregar o módulo, destruir o contexto próprio e conferir inatividade. O [protocolo do filho](<../../crates/driver/src/device/link/wire.rs>) leva a primeira falha, os três resultados de liberação ou os valores positivos comprovados. Resposta truncada, erro na saída, telemetria vencida ou processo órfão bloqueiam o ensaio. `live=0` se refere aos recursos próprios da tentativa. Só publicar sucesso após o encerramento confirmado do filho e do coletor.

## Imagem CUDA para o relógio

O [módulo clock](<../../kernels/src/clock/mod.rs>) conserva a entrada `hc_history_v1`, a geometria e o formato de `Mode::History`. Reutiliza as implementações de `Timeline` e `Counter`. A compilação isolada usa `--no-default-features --features clock`. A construção com todas as funcionalidades mantém a implementação completa.

O [seletor](<../../crates/driver/src/device/probe/command.rs>) exige o tamanho exato do lote e confere a operação e o limite de palavras de cada linha. Um lote formado por `Timeline`, `Counter` ou ambas usa `clock`. O consumidor, o supervisor e o executor refazem a seleção e verificam a identidade da imagem. Uma divergência interrompe a execução. As regras continuam na GPU.

## Imagens CUDA para o mercado

Para [POR-02](<society-dag.md#por-02>), cada lote de história formado por uma única operação da tabela usa uma [imagem especializada](<../../kernels/src/market_history/mod.rs>). O objetivo é reduzir o trabalho de compilação durante o diagnóstico do processo filho. O tamanho do PTX sozinho não demonstra o cumprimento do prazo.

| Operação | Identificador | Imagem | Fonte compartilhada com a imagem completa |
| --- | --- | --- | --- |
| `Geography` | 15 | `geography` | [Mapa e rotas](<../../kernels/src/history/geography.rs>) e [ocupação](<../../kernels/src/history/occupation.rs>) |
| `Resident` | 16 | `resident` | [Estado individual](<../../kernels/src/history/resident.rs>) |
| `Planning` | 17 | `planning` | [Plano](<../../kernels/src/history/planning.rs>) e [caminhada](<../../kernels/src/history/walk.rs>) |
| `Production` | 18 | `production` | [Trabalho e estoque](<../../kernels/src/history/production.rs>) |
| `Encounter` | 19 | `encounter` | [Encontro e escuta](<../../kernels/src/history/encounter.rs>) |
| `Trade` | 24 | `trade` | [Compra, consumo e dívida](<../../kernels/src/history/trade.rs>) |

Ao misturar uma dessas operações com qualquer outra, o lote inteiro segue em `history`, na ordem original. Identificadores desconhecidos e contagens de palavras acima do limite também preservam a imagem geral e a recusa da GPU. O formato continua sendo `Mode::History`, com 1.024 bytes de entrada e 2.048 bytes por linha. Cada imagem exporta `hc_history_v1`. A conferência distingue imagens pelo manifesto e pelo SHA-256, inclusive quando o símbolo coincide.

O [inventário](<../../xtask/src/ptx/mod.rs>) incorpora as seis imagens à construção fria. Para reproduzir apenas a caminhada, use `cargo xtask ptx DESTINO planning`. Compare a saída com o par de arquivos de `planning` da construção completa. Cada imagem mantém a mesma supervisão, os prazos e a exigência de prova física. O [catálogo Metal](<../../kernels/metal/build.py>) tem identidades próprias.

## Inventário de operações inseguras

Usar também o [inventário do seletor e da NVML](<native-device.md#inventário-de-operações-inseguras>). As chamadas novas se concentram no [adaptador de contexto](<../../crates/driver/src/device/bindings/context.rs>). Toda saída é local, inicializada, alinhada e exclusiva. Cada chamada exige sucesso e validação do valor antes do uso.

| Operação | Contrato e teste negativo |
| --- | --- |
| Exportação Rust e pânico | `unsafe(no_mangle)` liga cada símbolo único à ABI `ptx-kernel`. O manipulador de pânico chama `trap` sem acesso a dados nem retorno. Rejeitar nomes duplicados e o alvo do host. |
| [Filas de rotas no dispositivo](<../../kernels/src/space/path.rs>) | O [acesso atômico](<../../kernels/src/device.rs>) aceita somente palavras alinhadas da área de trabalho da própria linha. A frente atual tem leitores e um dono do contador. As inserções nas duas seguintes usam mínimo e incremento atômicos. Todas as lanes alcançam a barreira antes de observar as escritas e antes de reutilizar áreas. Testar colisões, início inacessível, entrada incompleta e limpeza das filas em caso de recusa. |
| [Criação e destruição de contexto](https://docs.nvidia.com/cuda/archive/12.6.3/cuda-driver-api/group__CUDA__CTX.html) | `cuCtxCreate_v2` usa o dispositivo conferido e espera bloqueante. Conservar o contexto corrente na thread até `cuCtxDestroy_v2`. Conferir falha de criação, identificador nulo, destruição e contexto residual. |
| [Memória](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__MEM.html) | `cuMemGetInfo_v2` recebe duas saídas `size_t` independentes. Rejeitar total nulo, livre acima do total ou margem esgotada. |
| [Módulo](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__MODULE.html) | `cuModuleLoadData` só recebe a imagem estática validada. `cuModuleGetFunction` usa nomes C estáticos e funções emprestadas. Chamar `cuModuleUnload` uma vez mesmo quando a busca falha. Preservar o erro de carga, de busca ou de liberação. |
| [Atributo da função](https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__EXEC.html) | `cuFuncGetAttribute` consulta `CU_FUNC_ATTRIBUTE_BINARY_VERSION` em função viva. Uma resposta diferente de 89 invalida toda a tentativa. |

## Controles e recuperação

Ensaiar separadamente um alvo trocado e dois argumentos de CPU na mesma compilação, em cópias isoladas. Conferir o erro em `target-cpu` e a ausência de pacote aprovado. Em cópias privadas dos dois arquivos gerados, remover a entrada e depois trocar o seu nome. Cada `load` deve recusar o campo `Symbol` antes da seleção. Testar alterações independentes em `Architecture`, `Address`, `Version`, `Manifest`, `Digest` e `Content`. Um dispositivo oculto precisa impedir a carga válida. Consultar também os [casos de falha no proprietário](<../../crates/driver/src/device/link/tests/mod.rs>).

Em erro, conservar o diagnóstico, interromper a fila, conferir se os recursos foram liberados e corrigir a origem. Repetir a receita com outro destino e admissão nova. O retorno seguro é a última revisão integrada do pacote e de seu consumidor juntos. A carga não modifica campanha ou estado do mundo.
