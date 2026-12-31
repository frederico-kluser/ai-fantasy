# Publicação de uma revisão por vez

[VRM-05](<../planning/prompts/VRM-05.md>) · [Arenas e leitores](<native-arenas.md>) · [Metal](<native-metal.md>) · [Conferência funcional](<functional-qualification.md>)

## Plano de testes

A [sonda de memória](<../../kernels/memory/mod.rs>) recebe 64 comandos fixos, em ordem, nas larguras 64, 128 e 256. A mesma raiz continua residente durante uma série. Cada comando termina com um evento e uma leitura completa. O [verificador](<../../crates/memory/src/publication.rs>) compara as 64 palavras com um vetor independente antes de autorizar o próximo comando. A primeira diferença interrompe a série.

1. **T1.** Escrever A e consultar a revisão aceita antes de escrever B. Na leitura do evento 36 ainda devem aparecer as duas colunas antigas. Os eventos 7, 11, 15 e 19 recusam coluna ausente, contagem incorreta, índice inválido e dado acima de 65.535. Exigir que nenhuma dessas tentativas altere a raiz ou as colunas compartilhadas.
2. **T2.** Marcar erro de kernel, tentar confirmar sem barreira e injetar falha no instante anterior à troca. Os eventos 24, 28 e 33 devem descartar a candidata inteira. Comparar todos os bytes da página aceita, incluindo os índices. A primeira troca ocorre em 39. Repetir a confirmação em 40 deve falhar.
3. **T3.** Reter dois leitores da revisão 1 e um da revisão 2 até publicar a revisão 3. Comparar as leituras dos três com as respectivas origens. Tentar uma quarta revisão antes e depois de soltar um único leitor de 1. Após a última devolução de 1, admitir a candidata na primeira página. Recusar leitura e escrita atrasadas. Descartar a candidata incompleta e exigir a revisão 3 íntegra.

## Posse e barreiras

A execução tem uma linha lógica e um único escritor. A troca ocorre entre comandos sincronizados. Este ensaio cobre empréstimos sobrepostos entre revisões. A concorrência entre múltiplos escritores durante um lançamento fica fora do ensaio.

```text
evento       raiz       página 0         página 1         página 2
 2           0          r1 + s0,s1       livre            livre
36           0          r1 + s0,s1       r2 privada       livre
39           1          r1 + s0,s1       r2               livre
42           1          r1 + s0,s1       r2 + s2          livre
48           2          r1 + s0,s1       r2 + s2          r3
54           2          r1 + s1          r2 + s2          r3
58           2          reutilizável     r2 + s2          r3
59           2          r4 privada       r2 + s2          r3
64           2          livre            reutilizável     r3
```

O dispositivo seleciona uma página que não seja a raiz e cuja revisão esteja sem empréstimos. A posição e o evento identificam o empréstimo. O evento de abertura identifica a candidata. Uma mensagem atrasada não concede acesso a outra geração. O lançamento de validação confere a máscara das duas colunas, a contagem, os limites, a permutação dos índices e o sinal de erro. O lançamento de confirmação depende da conclusão do anterior, repete as verificações e só então grava o seletor uma vez. As recusas de validação limpam os oito campos privados. Um erro real de transporte, espera ou execução interrompe a sessão.

## Registro residente

O cabeçalho `HCPR` distingue a operação da sonda `HCVM` anterior. Uma página lógica de revisão mede 32 bytes. As três cabem no mesmo registro de 256 bytes. Os intervalos da tabela indicam palavras de 32 bits, em ordem little-endian, com o fim excluído.

| Intervalo | Campos |
| --- | --- |
| [0, 8) | Assinatura, versão 1, operação, uma linha, largura, três argumentos |
| [8, 16) | Resultado, evento, raiz, candidata ou 3, colunas alteradas, validada, falha, evento de abertura |
| [16, 24) | Valores compartilhados 71 e 72, três revisões retidas e três eventos de empréstimo |
| [24, 48) | Três páginas com revisão, contagem, dois A, dois B e dois índices cada |
| [48, 59) | Última página lida, os dois valores compartilhados e o número da página |
| [59, 64) | Cinco sentinelas `0xd3d3d3d3` |

O host grava a entrada inicial uma vez. Entre lançamentos só pode escrever quatro bytes a partir do deslocamento 8 e doze a partir de 20. O [adaptador CUDA](<../../crates/driver/src/device/bindings/context/execution/publication.rs>) verifica a identidade da reserva e os direitos sobre o prefixo antes de formar os endereços. O [plano CUDA](<../../crates/memory/src/probe.rs>) cobra uma página física de 2 MiB, 110.592 bytes próprios de RAM e nenhuma página fixada. A resposta contém o rastro de 104 bytes e 64 registros, total de 16.488 bytes. O [adaptador Metal](<../../crates/driver/src/device/metal/runtime/publication.rs>) mantém um buffer compartilhado e transmite ao pai os 16.384 bytes dos registros. O pai repete a conferência antes de apresentar os resultados.

O resultado zero indica sucesso. Os códigos de 1 a 10 identificam, em ordem, fase indevida, páginas ocupadas, coluna ausente, contagem incorreta, limite de valor, índice inválido, falha sinalizada, ausência de barreira, falha antes da troca e identificação vencida. Os códigos defensivos de 11 a 13 indicam comando inválido, contador esgotado e estado inconsistente. Estão fora das entradas geradas pelo roteiro fechado. Um erro de verificação durante a execução indica o deslocamento na resposta CUDA ou o evento e a palavra no Metal, sem expor os valores recebidos.

## Reproduzir

No Mac com o perfil [Metal](<native-metal.md>), executar `bash kernels/metal/check.sh`. Exigir 64 eventos por largura e as duas trocas 0 → 1 → 2. No Linux repetir os [testes de arenas](<native-arenas.md#reproduzir>) e `cargo test --frozen -p hermeneutic-driver publication`.

Para o ensaio no simulador, usar uma exportação descartável da revisão, aplicar as três adaptações de arenas na ordem documentada e acrescentar a [adaptação da publicação](<../evaluation/2026-12-30-vrm-05-harness.txt>). Extrair também a primeira sonda para repetir as leituras com e sem leitor.

```bash
set -eu
git apply docs/evaluation/2026-12-30-vrm-05-harness.txt
sed -n '5,60s/^+//p' docs/evaluation/2026-12-28-vrm-01-harness.txt > crates/driver/src/bin/hc-first.rs
cargo build --frozen -p hermeneutic-driver --bin hc-sim --bin hc-first --bin hc-publication
```

Executar na [instalação isolada](<../evaluation/2026-12-28-vrm-01-preview.md#como-repetir>), com a árvore montada somente para leitura em `/trial`.

```bash
set -eu
bin=/trial/target/debug
modules=/trial/kernels/probe/reviewed
for block in 64 128 256; do
  timeout 180 "$bin/hc-publication" "$modules" "$block"
  timeout 180 "$bin/hc-first" memory "$modules" 257 "$block"
  timeout 180 "$bin/hc-first" memory "$modules" 257 "$block" --reader
  timeout 180 "$bin/hc-sim" arenas "$modules" "$block"
done
```

Repetir os controles de arenas e testar a geometria 63. No bloco 64, passar `--truncate` ou `--word EVENTO PALAVRA` a `hc-publication`. As recusas devem sair com código 1 e indicar `Block`, `Size` ou `Field` no deslocamento `104 + (EVENTO - 1) * 256 + PALAVRA * 4`. O roteiro usa eventos a partir de um e palavras a partir de zero.

Na RTX, seguir a [receita física](<native-memory.md#reproduzir-na-placa>) sem as adaptações de simulação. Executar `"$guard" memory "$proof/a" 1 "$block" --publication` por largura com supervisão independente. Repetir os controles cumulativos, medir as margens e o pico real, comparar cada evento, confirmar a liberação da página e exigir zero recursos vivos. Preservar o rastro da primeira discrepância e interromper a fila até esclarecer a origem.

## Matriz de quitação de VRM-05 no M1

A [qualificação por plataforma](<multiplatform-qualification.md>) exige medir o custo de cada sessão e separar a interrupção do processo da liberação observada pelo driver. Usar a revisão fixa da ficha e registrar os três grupos abaixo, sempre na ordem de 64, 128 e 256 threads.

- T1 · Conferir a primeira escrita no host. No M1 comparar as leituras 6 e 36 com a raiz publicada e recusar a candidata incompleta, contagem, índice e limite inválidos.
- T2 · Recusar as barreiras inválidas no host. Conferir os descartes 24, 28 e 33, a mudança de raiz em 39 e a recusa de repetição em 40. Preservar todos os bytes das páginas publicadas nas falhas.
- T3 · Manter leitores antigos no host. No M1 verificar a segunda publicação em 48, as três leituras de 50 a 52, as recusas 53 e 55 e o primeiro reúso em 59. Exigir a última revisão íntegra em 64.

Cada teste reúne um caso de host e três execuções físicas verificadas pelo filho e pelo pai. Comparar a série inteira com os vetores da [conferência funcional](<../evaluation/2026-12-30-vrm-05-sim.md>). Repetir os controles cumulativos de VRM-04, as doze recusas adicionais de host e as 22 adulterações e entradas inválidas da publicação. Incluir o controle de fábrica nula na contagem de VRM-04.

### Medições de publicação

Antes de mudar o adaptador, testar a recusa de custo abaixo do tamanho da resposta, de custo acima da reserva, de contagem incorreta e de uso residual após liberação. Preservar o motivo de erro se a execução falhar. No supervisor testar a ausência de registros sem a opção, os extremos das leituras e a ordem dos bytes da sessão completa.

Com `HC_METAL_PUBLICATION_TRACE=1`, medir o contexto, o buffer vivo, a variação do uso do dispositivo antes e após cada confirmação e a liberação ao encerrar a sessão. Cobrar até 16 KiB pelo único buffer de 256 bytes. No supervisor registrar em uma linha por sessão o pico de RSS, a menor margem e o maior intervalo entre amostras. Capturar os bytes das 64 respostas verificadas na ordem em que chegaram. Comparar a sessão completa depois das interrupções com as referências congeladas. Separar os pontos em que o filho foi encerrado pelo pai, sem atribuir a esses casos uma medição de liberação pelo filho.

### Reproduzir a prova no M1

Na [preparação de VRM-04](<native-metal-arenas.md#reproduzir-a-quitação-de-vrm-04>) manter os três ensaios de uma linha e acrescentar a opção de publicação na última chamada. Executar só uma carga de cada vez.

```bash
HC_METAL_PUBLICATION_TRACE=1 HC_METAL_LEASE_TRACE=1 target/release/hc-guard metal
```

`Metal hcpr sample` começa no evento zero, antes do primeiro comando. O executor mede cada passo após a verificação local e antes da confirmação pelo pai. Rejeitar uso observado abaixo da base ou aumento superior à página, contagem diferente de uma reserva e saldo após liberação. O cenário congelado retém uma confirmação já medida no filho. O número de confirmações do pai fica um abaixo do número de comandos enviados.

Para os controles de publicação usar os 16.384 bytes da linha `Metal publication frames` de largura 64. Em uma cópia da revisão testada expor a validação do pedido e o verificador de resposta originais. O caso intacto deve reproduzir os 64 eventos. Recusar a largura 63 e o corte de um byte. Em processos independentes, inverter um único bit nas vinte posições da conferência e exigir o evento e a palavra exatos. Os deslocamentos em Metal começam no primeiro evento. O prefixo de 104 bytes existe apenas no caminho CUDA.
