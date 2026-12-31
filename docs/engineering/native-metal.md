# Usar a GPU local no Apple M1

[Decisão de plataforma](<../architecture/adr/0095-local-gpu.md>) · [Compilador e ABI](<../../kernels/metal/README.md>) · [Código do exemplo](<../../crates/engine/examples/check_local.rs>)

## Execução local

O perfil ensaiado usa macOS 27.2, Apple M1 com 16 GiB de memória unificada, Rust 1.100.1 via Rustup, Python 3 e o compilador Metal 32023.921 do Xcode. No macOS, o Cargo compila e verifica as bibliotecas listadas no manifesto ao construir o driver. A execução usa os bytes incorporados ao binário local. Use um supervisor da mesma revisão, em diretório de confiança.

Na raiz do repositório, `bash kernels/metal/check.sh` seleciona o compilador fixado no projeto, compila o supervisor e executa os diagnósticos no Mac. A seleção vale só durante o comando. Para incluir a prova de reprodutibilidade da compilação, execute a sequência completa abaixo.

```bash
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
python3 -B kernels/metal/test_build.py
cargo build --frozen -p hermeneutic-driver --bin hc-guard
target/debug/hc-guard metal
cargo run --frozen --example check_local -- target/debug/hc-guard
cargo run --frozen --example check_rules -- --local-history target/debug/hc-guard
```

A segunda variável permite que o Rustup localize a biblioteca LLVM durante a remoção dos símbolos de depuração em builds de distribuição. O diagnóstico identifica a GPU em cada operação. O exemplo exercita a [biblioteca](<../../crates/engine/src/local.rs>) com chaves distintas. A entrada de cada linha contém duas palavras de chave, baixa primeiro, seguidas por quatro palavras de contador. O resultado traz quatro palavras por linha. Todas são `u32`. A sessão inteira falha se um marcador de conclusão faltar, se a geometria divergir ou se uma palavra de entrada ou borda mudar.

```rust
use hermeneutic_core::{Error, LocalGpu};

fn exemplo() -> Result<(), Error> {
    let gpu = LocalGpu::open("target/debug/hc-guard", "kernels/probe/reviewed")?;
    let rows = gpu.counters(&[[0; 6]], 64)?;
    assert_eq!(rows[0], [1713891541, 3781805453, 3159862348, 2600524760]);
    Ok(())
}
```

No macOS, `LocalGpu::open` seleciona Metal e dispensa o diretório PTX. No Linux, o mesmo exemplo usa `Rule::Counter` pelo caminho CUDA, com a seleção de uma [placa local compatível](<native-device.md#simulação-na-placa-local>). O cliente abre sem criar contexto. A admissão da placa ocorre na chamada. O [dispositivo padrão do Metal](https://developer.apple.com/documentation/metal/mtldevice) é consultado no processo de execução.

## Avaliar regras históricas

A chamada `LocalGpu::evaluate` recebe de 1 a 1.025 comandos. Use blocos de 64, 128 ou 256 threads. Cada resposta contém a regra, uma recusa opcional e as palavras de resultado. A biblioteca mantém a ordem das entradas. Uma chamada incompleta pode receber uma recusa da GPU e deixar as demais linhas válidas. Se o lote contiver uma regra fora do conjunto comum, a biblioteca recusa o lote inteiro antes de abrir o dispositivo.

O exemplo usa a [cadeia de titularidade](<native-rules.md>) de três intervalos contíguos. O valor 1 confirma a ligação e os dois seguintes identificam as pontas. No segundo pedido, o elo central foi interrompido.

```rust
use hermeneutic_core::{Call, Error, LocalGpu, Rule};

fn encadear() -> Result<(), Error> {
    let gpu = LocalGpu::open("target/debug/hc-guard", "kernels/probe/reviewed")?;
    let pedidos = [
        Call::new(Rule::Join, &[4, 1, 1, 3, 3, 2])?,
        Call::new(Rule::Join, &[4, 1, 3, 3, 3, 2])?,
    ];
    let resultados = gpu.evaluate(&pedidos, 128)?;
    assert_eq!(resultados[0].values, [1, 4, 2]);
    assert_eq!(resultados[1].values, [0]);
    Ok(())
}
```

O lote usa o [formato da família de história](<../../kernels/metal/README.md#ligação-com-as-fontes-rust>) em ambos os caminhos. O comando `check_rules --local-history` compara as operações locais com o [mesmo corpus](<../../eval/native/history.txt>) e confere a ausência de saída nas recusas. Consulte os registros das [cinco regras iniciais](<../evaluation/2026-12-30-metal-history.md>) e da [comparação de ramificações](<../evaluation/2026-12-30-metal-index.md>).

A regra `Branch` compara duas sequências de pares, identifica o prefixo comum e conserva os dados do corte solicitado. A primeira linha de [ARQ-04](<../../eval/native/history.txt>) tem um par comum e diverge no segundo. Para repetir essa consulta pelo mesmo cliente, use o identificador de regra tipado e o conteúdo da linha sem o código numérico da operação.

```rust
use hermeneutic_core::{Call, Error, LocalGpu, Rule};

fn comparar(gpu: &LocalGpu) -> Result<(), Error> {
    let dados = [1, 1, 1, 0, 10, 11, 1, 12, 13, 2, 1, 2, 3, 4, 2, 1, 2, 5, 6];
    let resposta = gpu.evaluate(&[Call::new(Rule::Branch, &dados)?], 64)?;
    assert_eq!(resposta[0].values, [1, 2, 1, 2, 12, 13]);
    Ok(())
}
```

## Cobertura

| Operação | Prova no M1 | Limite |
| --- | --- | --- |
| Despacho | 1.025 linhas, transformações, índices de grupos e bordas conferidos por `Vector`. | Diagnóstico de geometria. |
| Memória | [Sonda de cinco fases](<native-metal-memory.md>) com e sem leitor. No diagnóstico de 257 linhas, índices invertidos na GPU, revisão anterior, candidata, temporários e bordas conferidos por `Probe`. | Dois passos em uma reserva contígua com troca de geração na mesma posição. A medição de arenas por dez mil ciclos segue pendente no M1. |
| Sorteio Philox | Vetor histórico da operação 3 e lotes reordenados de 1.025 linhas. | Bloco completo via `counters` ou `evaluate`. |
| Transferências | Sete cópias de 16 bytes entre buffers compartilhados, leitores ativos, confirmação e cancelamento. | A medição de RAM fixada em CUDA exige o respectivo perfil. |
| [Publicação](<native-publication.md>) | 64 comandos, dois avanços de revisão e três leitores retidos. | Uma linha com três páginas lógicas no mesmo buffer. |
| História | `Draw`, `Counter`, `Reconstruct`, `Join`, `Reflection`, `Branch`, [`Timeline`](<native-timeline.md>), [`Geography`](<native-geography.md>) com [ocupação](<native-occupation.md>), [`Resident`](<native-resident.md>), [`Planning`](<native-planning.md>) com [pausa e confirmação da caminhada](<native-walk.md>), [`Production`](<native-production.md>), [`Encounter`](<native-encounter.md>) e [`Trade`](<native-trade.md>). | Operações listadas, com até 1.025 linhas por lote. |
| [Capacidade](<native-capacity.md>) | Filas de 63, 64 e 65 itens, seis falhas injetadas e repetição após recusa recuperável. | Uma linha de quatro produtores com 64 ou 65 posições. |
| [Interrupção](<native-pressure.md>) | Queda de margem, retenção de uma confirmação e oscilação de RAM. | O adaptador retém a mensagem após concluir a operação no dispositivo. |
| [Vila](<native-metal-village.md>) | Fundação, calendário, trabalho, encontros e contas, reabertura e continuação dos arquivos HCV1. | Um ano com 100 a 300 fundadores. |
| Cena e mês | Os dois programas completos continuam em CUDA. | Portar cada família de kernels e comparar todo o corpus antes de habilitá-la. |

Os oito primeiros casos usam larguras de 64, 128 e 256. Consulte a [execução física](<../evaluation/2026-12-30-metal.md>). O registro identifica a placa e as entradas verificadas. A [conferência no simulador](<functional-qualification.md>) e o [aceite físico v3](<multiplatform-qualification.md>) têm registros próprios.

## Supervisão

Em [VRM-03](<native-arenas.md#referências-e-gerações-em-vrm-03>), o adaptador reserva cinco posições no mesmo buffer. O primeiro comando, `Index`, produz as 257 posições da permutação no próprio dispositivo. A verificação de todas as posições, da revisão publicada e das sentinelas antecede a preparação de `Step`. Na quinta posição da reserva, o primeiro passo libera o temporário ao terminar. Antes de enviar o segundo passo, o adaptador confirma que a nova geração ocupa o mesmo intervalo e que a anterior perdeu seus direitos. O cabeçalho dos dois passos e o índice gerado ficam intactos. O adaptador rearma os marcadores para que uma segunda execução omitida seja detectada. Após a última confirmação, verifica a aposentadoria e registra posição, deslocamento e gerações, sem expor endereços.

Em [VRM-04](<native-arenas.md>), o ensaio de memória separa duas amostras após o segundo passo. Cada uma contém oito marcas e a primeira época da respectiva revisão. O mesmo [anel](<../../crates/memory/src/ring.rs>) usado pelo driver CUDA coordena dois pares de buffers de dados e um de controle. Antes das cópias, o supervisor libera a reserva dos seis buffers de 4.096 bytes. A pré-verificação considera uma página de 16 KiB por buffer. Essa margem de admissão é própria do ensaio no M1.

Cada [cópia Metal](https://developer.apple.com/documentation/metal/mtlblitcommandencoder/copy%28from%3Asourceoffset%3Ato%3Adestinationoffset%3Asize%3A%29?language=objc) exige autorização própria. O destino recebe um marcador antes da leitura. O processo acompanha o estado de cada comando até a conclusão antes de devolver a posição. A ordem 42, 41 é a ordem de observação escolhida pelo teste. Três empréstimos mantêm ambas as posições ocupadas durante a confirmação. Uma cópia cancelada só devolve a posição após o comando terminar. A confirmação antiga precisa falhar com a posição já reutilizada.

Em [VRM-05](<native-publication.md>), o supervisor concede uma autorização para cada um dos 64 eventos. O filho aguarda a confirmação da GPU e transmite cada registro de 256 bytes ao supervisor. Este compara as 64 palavras com o roteiro antes de autorizar o próximo comando.

Em [VRM-07](<native-pressure.md>), o pai conserva o último par de raiz e revisão confirmado. Uma recusa antes do envio fecha aquela tentativa. O controle íntegro seguinte exige nova admissão. A supervisão de HCPR usa um canal local com esperas de 5 ms e acompanhamento do filho mesmo durante o silêncio do adaptador.

O processo cliente detém uma trava local e acompanha um único filho. A autorização é renovada antes de abrir o dispositivo, reservar o buffer e enviar o comando. Cada troca identifica a fase e o processo. O pai exige a confirmação final e o comprimento exato da resposta. A janela total do processo é de dez segundos. O comando enviado tem limite de 100 ms. Uma falha interrompe a operação e exige uma nova chamada explícita.

Amostras a cada 20 ms com validade de 250 ms acompanham a pressão do sistema e o RSS combinado. A pressão deve continuar normal. O orçamento de RAM exige estimativa conservadora superior a 10 GiB livres após descontar um ponto percentual por arredondamento e reservar mais 256 MiB e RSS de até 4 GiB. O indicador percentual de macOS e o `MemAvailable` do Linux medem grandezas distintas. O ensaio registra qual deles usa.

A memória compartilhada entra uma vez na conta da reserva. O tamanho do buffer precisa caber no limite do dispositivo e em 16 MiB. As alocações do Metal devem caber em 5 GiB e deixar 2 GiB de margem dentro do conjunto de trabalho recomendado pelo dispositivo. Esse limite não mede VRAM dedicada. A perda de um sensor ou prazo descarta a resposta. O piloto reabre apenas revisões HCV1 completas e verificadas.

A [verificação das arenas](<native-metal-arenas.md>) mede três páginas fixas durante dez mil passos supervisionados por largura de bloco.

## Conferir a instrumentação da GPU

A verificação no Apple M1 compara uma execução comum com outra instrumentada pela [validação de shaders da Apple](https://developer.apple.com/documentation/xcode/validating-your-apps-metal-shader-usage). Use um destino novo. A pasta guarda as três saídas, os códigos dos processos, a identificação do binário e a comparação. O script recusa um destino ocupado.

```bash
bash kernels/metal/validate.sh "$(mktemp -d)/audit"
```

O [script](<../../kernels/metal/validate.sh>) pede uma nova admissão para cada comando. No primeiro controle, mantém `HC_METAL_REQUIRE_VALIDATION` presente e desliga `MTL_SHADER_VALIDATION`. O processo precisa acusar ausência de instrumentação antes do primeiro despacho. A segunda execução usa a configuração comum. A terceira pede ao Metal para instrumentar os shaders e relatar falhas no erro padrão.

A variável local exige a confirmação de cada pipeline. No [adaptador Objective-C](<../../crates/driver/src/device/metal/runtime/ffi.rs>), o seletor fixo `respondsToSelector:` verifica se o objeto aceita `shaderValidation`. A consulta de leitura usa o mesmo objeto retido durante a criação. O resultado `NSInteger` é lido como `isize`. Só o valor 1, habilitado no SDK deste perfil, permite prosseguir. A ausência da propriedade e o estado padrão são recusados. O caminho normal dispensa a consulta adicional.

Para reexaminar os registros, use `cargo xtask memory --metal-audit PASTA/plain.log PASTA/instrumented.log` na raiz. O [comparador](<../../xtask/src/memory/metal.rs>) exige os 66 marcadores em ordem, compara as duas séries com o [registro anterior](<../evaluation/2026-12-30-vrm-07-sim.txt>) e verifica cada prazo antes de desconsiderar diferenças no relógio. Uma linha adicional de diagnóstico invalida a comparação. O ensaio cobre as entradas de despacho, memória e sorteio de `hc-guard metal`. Os exemplos da família de história continuam no comando `check.sh`.

Para repetir os cinco diagnósticos e conferir a propriedade das escritas de HCVM, use as [sondas isoladas](<../../kernels/metal/diagnostics/README.md>). Os [resultados locais e os controles que faltam](<../evaluation/2026-12-30-vrm-08-status.md>) identificam o alcance da medição no M1.
