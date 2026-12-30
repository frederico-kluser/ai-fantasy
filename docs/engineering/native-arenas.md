# Arenas de memória do dispositivo

[VRM-02](<../planning/prompts/VRM-02.md>) · [VRM-03](<../planning/prompts/VRM-03.md>) · [Cálculo e admissão](<native-memory.md>) · [Qualificação v2](<functional-qualification.md>)

## Plano de testes anterior à coleta

Usar uma linha da sonda `hc_memory_v1` com blocos de 64, 128 e 256 threads. Reservar uma página de 2 MiB para cada classe, persistente, temporária e de transferência. Comparar as cinco fases com 6 MiB de buffers próprios, sob os [limites da máquina](<gpu-qualification.md#máquina-e-limites-de-memória>). Não mudar o PTX revisado de VRM-01.

1. **T1.** Na página temporária, intercalar 1, 255 e 257 bytes com alinhamentos de 1, 8 e 256. Esperar intervalos semiabertos [0, 1), [8, 263) e [512, 769). Usar marcadores distintos e preservar 0xd3 no alinhamento. O kernel escreve oito bytes em [776, 784). Comparar a página inteira após a execução com o desenho independente, inclusive o valor da coluna intermediária e a revisão produzida.
2. **T2.** Ocupar de 784 até o fim da página e negar mais um byte. A região de trabalho fica retida até o fim do evento. Exigir mapa inalterado na recusa e conservação dos marcadores. Em cada classe a soma de bytes úteis, alinhamento, fragmentação e livres deve ser 2.097.152.
3. **T3.** Depois de criar o índice e aquecer com um passo, repetir 10.000 passos sintéticos. Contar três alocações do driver antes do laço e as mesmas três ao final. Exigir 10.002 lançamentos confirmados, cinco permissões, o mesmo intervalo temporário a cada passo e nenhuma reserva viva na saída.

Nos controles negativos, recusar geometria inválida, margem insuficiente, evento errado, liberação precoce, contagem alterada, byte de alinhamento adulterado e lançamento faltante. Simular falha de reserva e de sincronização. Conferir que apenas bases são liberadas, uma vez por reserva, após drenagem. A falta de prova ou a primeira divergência suspende a fila. A medição do pico real e das alocações físicas permanece para a RTX.

## Mapa da reserva

O [mapa de cada arena](<../../crates/memory/src/arena.rs>) guarda até `N` blocos em ordem de deslocamento. A primeira lacuna compatível recebe a fatia e o espaço que a antecede para alinhamento. Quando a capacidade ou os descritores acabam, o pedido falha antes da mudança. A identidade privada da arena impede devolver a fatia em outra instância. Descartar a fatia sem devolvê-la mantém o espaço ocupado. A devolução transfere a posse ao evento. Só a confirmação do evento e da fila permite chamar `complete` com esse identificador.

A [sonda](<../../crates/driver/src/device/probe/dispatch/memory/arenas.rs>) usa o [plano fixo](<../../crates/memory/src/probe.rs>) e guarda as três páginas até a leitura final. O mapa distingue a lacuna reutilizável no interior da página da área livre no fim.

| Classe e instante | Regiões em bytes | Úteis | Alinhamento | Fragmentação | Livres |
| --- | --- | ---: | ---: | ---: | ---: |
| Transferência | Registro raiz [0, 112) | 112 | 0 | 0 | 2.097.040 |
| Persistente | Publicada [0, 24), candidata [24, 48), índice [48, 52) | 52 | 0 | 0 | 2.097.100 |
| Temporária com evento pendente | T1, oito bytes em [776, 784) e bloco final | 2.096.889 | 263 | 0 | 0 |
| Temporária após conclusão | T1 e bloco final, lacuna [769, 784) | 2.096.881 | 256 | 15 | 0 |

O laço solicita apenas a fatia de oito bytes. Exige que volte à posição 776 antes de reaproveitar o registro de comando. O índice é fixo e cada passo parte da mesma linha publicada. São operações sintéticas sobre a mesma entrada. A conferência inclui a saída final e os eventos dos 10.002 lançamentos. Uma falha aborta o laço. O supervisor conserva o último estado publicado.

## Referências e gerações em VRM-03

A fatia detém a posse do intervalo. Uma [referência](<../../crates/memory/src/arena/access.rs>) identifica a arena, a posição estável, a geração e o comprimento. Copiar a referência mantém a identidade, sem prolongar a reserva. A posição lógica permanece estável mesmo quando a ordenação dos blocos muda. Reduzir permissões só pode remover direitos. Converter uma chave exclusiva de escrita em chave de leitura deixa a referência sem direitos.

O driver vincula a arena a uma única base antes de formar endereços. Acesso novo requer uma posição viva da geração correspondente. O intervalo deve ser não vazio e caber na fatia. A operação tipada verifica também produto, tamanho e alinhamento. O limite da página, os intervalos e as somas de endereços usam aritmética verificada. A camada de aplicação nunca recebe endereços nem referências físicas.

| Ensaio | Entrada e prova de falha | Resultado exigido |
| --- | --- | --- |
| T1 | A ocupa [776, 784) na posição 3. Pedir nova leitura durante a espera. Confirmar o evento e reutilizar os mesmos bytes em B. Tentar escrita, leitura indireta e acesso tipado pela referência antiga. | Recusa durante a espera e após o reúso. Apenas B pode ser resolvida. Conferir a página e as duas bordas. |
| T2 | Solicitar dois bytes a partir de `u64::MAX`, trocar arena, trocar base, remover direitos e tentar restaurá-los com uma conversão. | Recusar antes da construção do endereço, sem tocar no destino. |
| T3 | Iniciar a posição com `u64::MAX - 10_000`. Reutilizá-la dez mil vezes e completar a última transferência. | Registrar a geração máxima e aposentar a posição. A próxima reserva falha por falta de descritores, mesmo com espaço livre. |

A devolução inicia a espera e veda novos acessos. A operação autorizada mantém o intervalo reservado até a conclusão do evento e da fila. Um evento alheio não o libera. A geração avança uma vez por conclusão. No limite, outra posição ainda utilizável pode ocupar o intervalo. Reconstruir a arena cria uma identidade distinta.

No [Metal](<native-metal.md#supervisão>), a prova complementar de T1 a T3 usa a coluna temporária de 257 épocas na posição 4, deslocamento 6.824. A primeira geração é a penúltima de 64 bits. Duas execuções físicas por largura bastam para exercitar a transição. Repetir `target/debug/hc-guard metal` no Mac e exigir três registros com as mesmas gerações e a aposentadoria confirmada. A matriz completa de dez mil ciclos abaixo se refere ao programa de arenas CUDA.

## Fronteira do driver e operações inseguras

O [adaptador](<../../crates/driver/src/device/bindings/context/execution/arenas.rs>) exige bases alinhadas a 256 bytes e confere limites, extensão e alinhamento de cada coluna antes de enviar o registro. Somente as bases entram na tabela de liberação. O endereço passado ao kernel corresponde ao início do registro raiz. A reserva de transferência tem 2 MiB, mas o registro expõe só 112 bytes.

- O preenchimento da página e dos marcadores usa a fila padrão. A cópia inicial tem o tamanho da fatia publicada. A sincronização do contexto precede o primeiro lançamento. Os marcadores de T1 valem 0x11, 0x22 e 0x33. O último bloco usa 0x44.
- Cada passo escreve exclusivamente na candidata e no temporário. A confirmação do evento e da fila antecede o reúso. A cópia de volta lê a candidata e a página temporária inteira para dois destinos exclusivos. Na falha com operação pendente, a [drenagem](<../../crates/driver/src/device/probe/dispatch.rs>) antecede a liberação. Se a drenagem falhar, o contexto é invalidado.
- As leituras seguem o [formato de VRM-01](<native-memory.md#kernel-e-oráculo>). Depois das 13 leituras de 64 bits vêm a candidata de 24 bytes, a página e 24 palavras de 64 bits em ordem little-endian. As primeiras 16 descrevem os quatro mapas na ordem persistente, transferência, temporária pendente e temporária liberada. As seis seguintes registram posição, deslocamento, geração inicial e final, recusas de referências antigas e aposentadoria. As duas últimas contam chamadas a `cuMemAlloc_v2` no adaptador antes e depois do laço. O supervisor confere as 24 palavras e todos os bytes da página. O contador mede as chamadas explícitas do adaptador. A sobrecarga interna do driver exige medição física.

## Reproduzir

No Linux, usar as [ferramentas fixadas](<native-build.md>) e executar em sequência.

```bash
cargo test --frozen -p hermeneutic-memory
cargo test --frozen -p hermeneutic-driver --lib arena
cargo test --frozen -p hermeneutic-driver memory
```

Para a prova funcional, exportar o commit ensaiado para um diretório vazio, aplicar ali a [adaptação exclusiva de teste](<../evaluation/2026-12-30-vrm-02-harness.txt>) com `git apply`, aplicar em seguida os [controles de VRM-03](<../evaluation/2026-12-30-vrm-03-controls.txt>) da mesma forma e compilar `cargo build --frozen -p hermeneutic-driver --bin hc-sim`. Na [instalação isolada](<../evaluation/2026-12-28-vrm-01-preview.md#como-repetir>), montar essa árvore somente para leitura em `/trial`. Manter as variáveis do simulador da receita. Rodar um caso de cada vez.

```bash
set -eu
bin=/trial/target/debug/hc-sim
modules=/trial/kernels/probe/reviewed
for block in 64 128 256; do
  timeout 180 "$bin" arenas "$modules" "$block"
done
```

Executar separadamente o bloco 63 e depois o bloco 64 com `--gap` ou `--counter`, uma alteração por ensaio. Os três comandos devem sair com código 1 e indicar respectivamente `Block`, `Gap(129)` e `Completion`.

Para VRM-03, testar separadamente o bloco 64 com `--left`, `--right`, `--generation` e `--retired`. Os dois primeiros alteram as bordas da posição de trabalho e devem retornar `Gap(903)` e `Gap(912)`. Os dois últimos alteram uma palavra do histórico de gerações e devem retornar `Completion`. Todos devem sair com código 1.

Na RTX, quitar as fichas em ordem a partir de VRM-01. Usar o código original com o supervisor da [receita física](<native-memory.md#reproduzir-na-placa>), os mesmos limites, o monitor independente e um processo por caso.

```bash
set -eu
for block in 64 128 256; do
  "$guard" memory "$proof/a" 1 "$block" --arenas
done
```

Exigir autorizações para transferência, persistente, temporária, índice e passo. Comparar as cinco leituras de ocupação com a previsão e registrar margens, contexto, amostras e tempos. Exigir os dois contadores iguais a três, confirmação, 10.002 lançamentos e zero recursos vivos. Parar na primeira diferença, preservar o rastro e restaurar o adaptador e o módulo da última revisão comprovada antes de repetir a matriz.
