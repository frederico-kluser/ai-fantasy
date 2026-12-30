# Emissão integral de uma fila

[VRM-06](<../planning/prompts/VRM-06.md>) · [Publicação de revisões](<native-publication.md>) · [Metal](<native-metal.md>) · [Qualificação v2](<functional-qualification.md>)

## Plano de testes

O ensaio separa a contagem dos produtores da escrita da fila. Só uma linha lógica do [kernel de memória](<../../kernels/memory/mod.rs>) escreve no registro. As larguras de 64, 128 e 256 exercitam a mesma sequência. A aplicação não fornece endereços ou dimensões arbitrárias ao dispositivo.

1. **T1.** Quatro produtores pedem 11, 17, 19 e 16, 17 ou 18 itens. Com limite 64, emitir 63 ou 64 e deixar a saída inteira intocada para 65. Exigir a identificação do quarto produtor na recusa. Repetir o mesmo pedido de 65 com capacidade 65.
2. **T2.** Em sessões independentes para 64 itens, recusar a página, o cabeçalho, os prefixos e a saída. Injetar ainda perda do dispositivo após a contagem. Conferir o diagnóstico, a quantidade de lançamentos confirmados e a devolução dos recursos. Após cada recusa recuperável, repetir o lote sem injeção. Uma falha real nunca comprova uma injeção.
3. **T3.** Com a contagem confirmada, apresentar ao adaptador 255 bytes úteis para uma reserva de 256. Impedir a emissão. Repetir sem a redução e exigir os 64 itens. Não provocar pressão real.

## Formato e posse

O registro `HCQ6` tem 128 palavras de 32 bits em ordem little-endian. Os intervalos indicam posições de palavras, com o fim excluído. O host inicializa todas as posições a partir de 12 com `0xd3d3d3d3`. Entre os dois comandos pode mudar exclusivamente a palavra 2, de 1 para 2.

| Posições | Conteúdo | Escritor |
| --- | --- | --- |
| [0, 8) | Assinatura, versão 1, operação, uma linha, largura, capacidade, quatro produtores, zero | Adaptador |
| [8, 12) | Quatro contagens de entrada | Adaptador |
| [12, 16) | Estado, soma exata, primeiro produtor que excedeu a capacidade ou `u32::MAX`, itens emitidos | GPU |
| [24, 28) | Prefixos exclusivos 0, 11, 28 e 47 | GPU na contagem |
| [32, 97) | Até 65 identificadores, cada um com produtor nos 16 bits altos e ordinal a partir de zero nos 16 baixos | GPU na emissão |
| [16, 24), [28, 32), [97, 128) | Sentinelas | Nenhum após a inicialização |

O plano reserva o espaço físico antes da primeira passagem. A [arena](<../../crates/memory/src/capacity.rs>) controla o uso do prefixo de 512 bytes. Os primeiros 96 bytes abrigam os metadados. Os 32 seguintes guardam os prefixos e uma borda. A saída começa no deslocamento 128. A reserva lógica da saída inteira ocorre apenas depois da contagem. Para 63, 64 e 65 itens ela mede 252, 256 e 260 bytes, respectivamente. O restante conserva o marcador inicial.

O dispositivo soma os pedidos com aritmética verificada antes de gravar qualquer prefixo. O estado 1 indica que um produtor excedeu o limite. O estado 0 permite prosseguir com a verificação de disponibilidade. A segunda passagem exige os mesmos prefixos, soma e capacidade, nenhuma emissão anterior e sentinelas intactas. A GPU escreve os itens em ordem de produtor e registra o total emitido por último. O [oráculo](<../../crates/memory/src/capacity.rs>) confere as 128 palavras de cada passagem, inclusive quando a contagem impede a emissão.

## Injeções

Cada linha é uma tentativa separada. A coluna de lançamentos indica comandos completos de GPU antes da parada. Cada repetição usa um novo processo. A tabela refere-se ao lote de 64 itens com limite 64, exceto na linha de excesso. O número da injeção não é um código de erro nativo da placa.

| Injeção | Ponto de parada | Pedido | Disponível no ensaio | Lançamentos |
| ---: | --- | ---: | ---: | ---: |
| 0, excesso | Produtor de índice 3 | 65 itens | 64 itens | 1 |
| 1 | Reserva física | CUDA 2 MiB, Metal 512 bytes | 0 | 0 |
| 2 | Cabeçalho | 96 bytes | 0 | 0 |
| 3 | Prefixos | 32 bytes | 0 | 0 |
| 4 | Saída | 256 bytes | 0 | 1 |
| 5 | Segunda leitura | 256 bytes | 255 bytes | 1 |
| 6 | Perda do dispositivo | Consulta de disponibilidade | Sem leitura | 1 |

A perda da placa é simulada quando a contagem já terminou. O adaptador encerra a sessão sem emissão. A devolução de uma fatia requer conclusão comprovada de todas as operações que podem usá-la. Sem a confirmação, a sessão deve ser invalidada. Uma falha de transporte ou do monitor interrompe a série.

## Reproduzir

No Mac, [preparar o ambiente](<native-metal.md#execução-local>) e executar `bash kernels/metal/check.sh`. Exigir 15 relatórios de capacidade por largura. A autorização de contagem tem identificador 15 e a de emissão, 16. As recusas na página, cabeçalho e prefixos não recebem nenhuma das duas. O pai verifica o tipo de falha, o tamanho exato da resposta e cada passagem concluída. O identificador 6 de operação do processo Metal seleciona o ensaio de capacidade. O segundo campo seleciona um dos dez casos fechados. O lançamento físico sempre usa uma linha.

No Linux executar os testes anteriores de [publicação](<native-publication.md#reproduzir>), `cargo test --frozen -p hermeneutic-memory` e `cargo test --frozen -p hermeneutic-driver capacity`. Exportar a revisão ensaiada para uma pasta descartável, aplicar as adaptações VRM-02 a VRM-05 e montar também o programa de ensaio de capacidade.

```bash
git apply docs/evaluation/2026-12-30-vrm-06-harness.txt
cargo build --frozen -p hermeneutic-driver --bin hc-capacity
```

Na [instalação isolada](<../evaluation/2026-12-28-vrm-01-preview.md#como-repetir>), manter os arquivos somente para leitura, a rede desligada e os controles anteriores ativos. Cada execução verifica o diagnóstico da tentativa solicitada. Um resultado inesperado deve interromper o laço.

```bash
set -eu
cap=/trial/target/debug/hc-capacity
modules=/trial/kernels/probe/reviewed
for block in 64 128 256; do
  for n in 63 64 65; do
    timeout 180 "$cap" "$modules" "$block" "$n" 64 0
  done
  timeout 180 "$cap" "$modules" "$block" 65 65 0
  for fault in 1 2 3 4 5; do
    timeout 180 "$cap" "$modules" "$block" 64 64 "$fault"
    timeout 180 "$cap" "$modules" "$block" 64 64 0
  done
  timeout 180 "$cap" "$modules" "$block" 64 64 6
done
```

Com injeção zero, acrescentar `--truncate` para cortar um byte ou `--word OP PALAVRA` para inverter um bit na passagem 1 ou 2. Exigir código de saída 1 e indicação de tamanho ou do deslocamento `104 + (OP - 1) * 512 + 4 * PALAVRA`. Repetir os controles anteriores de arenas e publicação.

Na RTX, executar a [receita física](<native-memory.md#reproduzir-na-placa>) na ordem de aceite. Usar a revisão sem adaptações e o comando `"$guard" memory "$proof/a" 1 "$block" --capacity "$items" "$limit" "$fault"`. Verificar a rejeição de cada injeção pelo próprio supervisor e a recuperação em nova sessão. Os códigos de diagnóstico de injeção vão de −601 a −606. Conferir os recursos, as margens, os prazos e o encerramento do contexto com os controles cumulativos. Registrar a primeira diferença e parar antes da próxima ficha.
