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
