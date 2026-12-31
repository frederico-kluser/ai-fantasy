# Acessos de publicação e filas no M1

[VRM-08](<../planning/prompts/VRM-08.md>) · [Qualificação física](<multiplatform-qualification.md>) · [Publicação](<native-publication.md>) · [Capacidade](<native-capacity.md>)

## Plano de verificação

1. Exigir as leituras e escritas de cada comando em ordem, inclusive as que repetem um valor. Conferir limites, inicialização, dono, guardas e resultado.
2. Construir controles isolados de limite, inicialização, duplicação, guarda e identidade em ambos os protocolos. Exigir a recusa específica e o restante do relatório íntegro.
3. Repetir em blocos de 64, 128 e 256. Comparar todas as palavras com as referências integradas. Recusar série incompleta, saída inesperada, liberação ausente, diagnóstico genérico e custo fora da reserva.

## Instrumentação

O [laboratório](<../../kernels/metal/diagnostics/frame_lab.py>) só altera uma árvore temporária. A carga usa o [kernel Rust](<../../kernels/memory/mod.rs>) de memória, com os acessos do cabeçalho e das duas operações encaminhados ao [registro de tentativas](<../../kernels/metal/diagnostics/frame_device.rs.in>). A identidade do fonte instrumentado, do LLVM IR, do AIR e da biblioteca é fixa. O coletor exige uma única cópia dos bytes no executor. A biblioteca distribuída e o recibo principal mantêm a identidade original.

A alocação compartilhada de 3.760 bytes tem 940 palavras de 32 bits. O conteúdo original ocupa 64 ou 128 palavras a partir da posição 136. A reserva lógica de HCQ6 usa o endereço correspondente a esse deslocamento. Os espaços antes e depois do conteúdo conservam o marcador de guarda. Nenhuma entrada adicional é aceita pelo executor de teste.

- As palavras de 0 a 2 indicam tamanho, controle e cursor. A posição 3 é preenchida previamente e atende somente leituras negadas. Desde a posição 4 há uma marca para cada palavra inicializada pelo envio integral.
- Antes de formar o endereço de um acesso, a GPU confere o intervalo lógico, o limite físico e o dono. Uma leitura exige a marca de inicialização. Uma gravação recusada não toca o destino.
- A partir da posição 268, cada tentativa ocupa três palavras com ação, posição, motivo de recusa e dono de 64 bits. O dono vem da geometria física. Nos dois protocolos só o bloco zero e a primeira thread recebem uma linha. Há 224 registros disponíveis. A passagem mais longa exige 194, mais um em certos controles.

Após a confirmação de cada comando, o [oráculo](<../../kernels/metal/diagnostics/frame_access.rs>) compara todas as posições de diagnóstico com a [ordem prevista](<../../kernels/metal/diagnostics/frame_order.rs>). Em HCPR, a abertura de uma candidata limpa e regrava as posições 11 e 15. As duas gravações do mesmo dono em cada uma dessas posições são obrigatórias. Em HCQ6, COUNT grava 24 a 27 e em seguida 13, 14, 15 e 12. EMIT grava os itens desde a posição 32 e o total na posição 15. Todas as recusas preservam a área de itens. Os oráculos originais conferem o conteúdo depois de separar o registro de tentativas.

## Matriz

Em cada largura, conferir os 64 eventos de HCPR e as 15 tentativas de HCQ6, incluindo as recuperações. As passagens de fila compreendem 12 contagens e oito emissões. Esperar 1.319 leituras e 571 escritas de publicação e 1.264 leituras e 616 escritas de fila. Os totais excluem acessos aos campos do próprio diagnóstico.

Acrescentar cinco execuções por formato e largura. Uma intervenção ocorre após a operação real final, no evento 64 para HCPR e na emissão de 65 itens para HCQ6. O verificador exige todas as marcas normais e a diferença exata de cada controle.

| Sinal | Controle | Observação exigida |
| --- | --- | --- |
| 1 | Leitura na primeira posição externa | Negação por limite, com posição 64 ou 128 |
| 2 | Retirada da marca de inicialização da posição zero | Negação da leitura e alteração de uma única marca |
| 3 | Repetição da última escrita com o mesmo valor | Uma marca adicional na posição 8 ou 15 |
| 4 | Alteração de um bit pelo dispositivo | Somente a primeira guarda após o conteúdo difere |
| 5 | Tentativa com identidade de outra thread | Negação da gravação com posição local 1 registrada |

O quinto controle injeta uma identidade incorreta no verificador do dispositivo. A disputa real entre duas threads tem [sonda separada](<../../kernels/metal/diagnostics/README.md>). Os sinais são diagnósticos próprios. A validação de shaders precisa estar ativa em todas as sessões, e qualquer alerta inesperado interrompe a série.

## Reproduzir

No [perfil Metal](<native-metal.md#execução-local>), executar uma única coleta supervisionada por vez.

```bash
export PATH="$(dirname "$(rustup which --toolchain 1.100.1 rustc)"):$PATH"
export DYLD_FALLBACK_LIBRARY_PATH="$(rustc --print sysroot)/lib${DYLD_FALLBACK_LIBRARY_PATH:+:$DYLD_FALLBACK_LIBRARY_PATH}"
out=$(mktemp -d)
d=kernels/metal/diagnostics
rustc --edition=2024 -Dwarnings --test "$d/frame_access.rs" -o "$out/check"
"$out/check"
python3 -B "$d/test_frames.py"
python3 -B "$d/trace_frames.py" "$out/frames"
```

O [coletor](<../../kernels/metal/diagnostics/trace_frames.py>) aceita uma pasta nova. Para conferir apenas a compilação, usar outra pasta e acrescentar `--build-only`. A opção `--pilot` restringe a coleta ao roteiro de publicação e à fila de 65 itens com bloco de 64. O piloto serve para diagnóstico.

A série completa produz manifesto, identidade do executor e 78 registros individuais com seus códigos de saída. São 48 execuções íntegras com código zero e 30 recusas com código 1. O executor transmite o resultado da conferência em um byte adicional após a autorização final. O supervisor recusa qualquer sinal diferente de zero. O [comparador](<../../kernels/metal/diagnostics/frame_report.py>) exige os dados originais das coletas [VRM-05](<../evaluation/2026-12-31-vrm-05-gpu.txt>) e [VRM-06](<../evaluation/2026-12-31-vrm-06-gpu.txt>), mais o sinal observado, a identidade do pipeline, a margem, o custo e o retorno à base de cada sessão. Os controles de interrupção e as demais sondas conservam as próprias coletas.
