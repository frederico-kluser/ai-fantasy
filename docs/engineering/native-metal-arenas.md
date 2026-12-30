# Arenas de memória compartilhada no Apple M1

[VRM-02](<../planning/prompts/VRM-02.md>) · [Mapa e valores esperados](<native-arenas.md>) · [Perfil](<multiplatform-qualification.md>)

## Plano antes da medição

1. Na sonda de uma linha, comparar os intervalos, o índice, a revisão publicada, a candidata e cada byte de alinhamento das três páginas de 2 MiB. O desenho independente de VRM-02 precisa detectar uma alteração no byte 17 da página temporária e na palavra de contagem.
2. Manter a última fatia ocupada e exigir a recusa de um byte adicional sem alteração do mapa. Verificar uma fatia em espera e sua geração anterior a cada reutilização. Conferir as quatro parcelas da ocupação, os dois mapas temporários e os deslocamentos contra a conferência funcional. Recusar uma reserva fora do preço mesmo com os outros contadores normais.
3. Em blocos de 64, 128 e 256, medir cinco fases e confirmar um índice, um aquecimento e dez mil passos, um de cada vez. Acompanhar as chamadas de reserva de dados no adaptador, o tamanho das páginas e as leituras do dispositivo durante o laço. Rejeitar subida de preço, falha de autorização, comando faltante, liberação incompleta ou contador adulterado. Cada comando precisa da confirmação da GPU e da licença do processo supervisor.

A prova mede chamadas de criação de buffers pelo adaptador, como o contador de páginas do caminho CUDA. O contexto, a fila e o pipeline têm custo separado. O Metal usa objetos transitórios para codificar comandos. O sensor de bytes do dispositivo não conta operações internas do driver. A qualificação de transferências com empréstimos tem prova própria em VRM-04.

## Verificação de integração

Em 30/12/2026 a revisão `05ed514` passou nas três larguras no M1. Os [registros dos três processos](<../evaluation/2026-12-30-metal-arenas.txt>) mostram cinco fases com 6.291.456 bytes de páginas em cada uma. O indicador do Metal passou de 393.216 para 6.684.672 bytes e retornou a 393.216 após a liberação. O contador de chamadas para criar buffers foi três antes e depois de cada sequência de 10.000 passos. Cada processo completou 10.002 comandos contando o índice e o aquecimento.

Para repetir no [perfil M1](<native-metal.md#execução-local>), usar a versão fixada do Rustup e executar os comandos em sequência, interrompendo ao primeiro erro.

```bash
set -e
export PATH="$(dirname "$(rustup which rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
cargo build --frozen -p hermeneutic-driver --bin hc-guard --release
for largura in 64 128 256
do
  target/release/hc-guard metal-arenas "$largura"
done
```

O [supervisor](<../../crates/driver/src/device/metal/supervisor/arenas.rs>) resume as 10.000 autorizações de avanço pela maior leitura de RSS e a menor estimativa de memória disponível. O [executor](<../../crates/driver/src/device/metal/runtime/arenas.rs>) coleta 20.009 amostras por série, duas por lançamento e cinco nas fronteiras de fase. Ele verifica sentinelas, endereços, mapa de ocupação e valores finais. A leitura de pico cobre esses instantes. A camada de comandos pode usar recursos transitórios entre duas leituras.

A verificação de integração preserva o estado de [VRM-02](<../planning/prompts/VRM-02.md>). O aceite formal ainda requer a matriz de controles negativos, o confronto com a conferência, os controles cumulativos e o recibo da revisão ensaiada.
