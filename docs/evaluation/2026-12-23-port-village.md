# Piloto anual em TypeScript e Rust com GPU

Em 23/12/2026, na máquina de referência, o ganho de vazão apareceu ao juntar vilas independentes. O piloto em Rust ainda demora mais para atender uma vila isolada, mesmo quando a GPU trabalha por poucos milissegundos. O aplicativo web, a rede e a geração de texto ficaram fora das duas medições.

Esta é uma avaliação da [conversão](<../engineering/native-migration.md>) posterior a RIG-08. As amostras servem para diagnosticar o piloto. Elas não qualificam VEL, nem dão uma estimativa confiável do percentil 95 de um mundo em operação.

## Tempo observado

Cada linha usa a mesma lista de [receitas](<../../eval/native/village.txt>) para os dois motores. O relógio começa com o processo cliente já aberto. A primeira chamada nativa inicia o cache de compilação vazio, com a imagem verificada. As outras cinco chamadas do mesmo cliente compartilham o cache privado. Cada chamada cria um novo processo supervisionado e um novo contexto. A coluna GPU soma os intervalos de lançamento de cada rodada e informa a mediana das cinco repetições. O fator é a razão entre as duas medianas externas.

| Carga | Primeira TS | Primeira Rust | Mediana TS | Mediana Rust | GPU | Fator TS / Rust |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Uma vila de 300 pessoas em crise | 354,4 ms | 1.092,3 ms | 248,3 ms | 521,3 ms | 2,83 ms | 0,48× |
| Quatro vilas de 300 pessoas | 830,8 ms | 1.127,3 ms | 560,4 ms | 511,4 ms | 3,04 ms | 1,10× |
| Dezesseis vilas de 100 a 300 pessoas | 1.970,5 ms | 1.144,4 ms | 1.659,4 ms | 535,3 ms | 3,11 ms | 3,10× |
| 64 vilas em quatro repetições das 16 receitas | 6.367,6 ms | 1.081,5 ms | 5.354,4 ms | 570,4 ms | 3,17 ms | 9,39× |
| Uma vila com arquivos e continuação | 1.208,1 ms | 3.184,2 ms | 1.008,1 ms | 2.467,5 ms | 8,75 ms | 0,41× |

As [60 medições](<2026-12-23-port-village.csv>) usam microssegundos para a chamada e nanossegundos para a GPU. A rodada 0 aparece separada nas colunas de primeira execução. O processo TypeScript também permanece aberto nas repetições da mesma série. A diferença pequena em quatro vilas merece novas séries intercaladas antes de orientar uma escolha. As cargas foram executadas em sequência, no mesmo equipamento de uso diário, sem fixar frequências ou temperatura. Dividir o tempo do lote pelo número de vilas mede custo amortizado. Para uma vila com resposta imediata, o tempo relevante é o da primeira linha.

## Memória e disco

| Carga | Pico RSS TypeScript | Pico RSS Rust com supervisor | Dados do lote na placa |
| --- | ---: | ---: | ---: |
| Uma vila | 177,5 MiB | 188,7 MiB | 256 KiB |
| Quatro vilas | 188,0 MiB | 188,5 MiB | 1 MiB |
| Dezesseis vilas | 260,9 MiB | 188,5 MiB | 4 MiB |
| 64 vilas | 593,7 MiB | 188,2 MiB | 16 MiB |
| Uma vila com arquivos e continuação | 354,4 MiB | 187,7 MiB | Até 512 KiB por chamada |

A coluna `series_rss_peak_kib` do CSV contém o mesmo máximo nas seis linhas de cada série. Um observador externo somou páginas residentes de `/proc/<pid>/statm` do cliente e seus descendentes, incluindo os trabalhadores e leitores, com uma pausa de 14 ms entre coletas. A amostragem pode contar bibliotecas compartilhadas mais de uma vez e perder picos breves. O controlador de memória e o supervisor aplicaram seus limites de forma independente dessa coleta.

Nas séries Rust, o menor valor amostrado de VRAM livre foi 7.494,1 MiB. A maior redução desde a primeira leitura de cada grupo foi 137,9 MiB. A VRAM livre é global e varia também com o uso de outros aplicativos. O contexto, os módulos e os temporários do driver têm custos além dos dados de entrada e saída. O motor continua usando RAM para o cliente, os arquivos, as cópias e o controle. No ensaio de uma vila sem disco o RSS aumentou cerca de 11 MiB. Em 64 vilas o pico caiu cerca de 406 MiB.

## O que os dois motores calcularam

Para uma vila, usamos a última receita, com 300 fundadores, perfil de crise e semente `[773300, 7703]`. Nos dois lados houve 112.362 operações e o próximo sorteio foi 124. Os lotes usam a lista em ordem inversa, voltando ao fim quando necessário. Os quatro primeiros perfis são crise, feira, rotina e baixa atividade. Os ensaios de computação abrangem fundação, 365 dias e diário em memória. O cliente Rust lê os resultados após o término da chamada. A [projeção comum](<../../crates/engine/examples/support/projection.rs>) foi conferida para cada posição fora do tempo de execução. Ela cobre os campos descritos no [procedimento de reprodução](<../engineering/native-migration.md#reprodução-em-hardware>).

O teste com disco salva o dia 181 e o 365 e faz duas leituras de cada um. Ao reproduzir os 184 dias finais a partir do primeiro corte, ambos os motores exigem acordo com o fim original. Há diferenças internas importantes.

- A referência [TypeScript](<../../scripts/eval/pilot-year.ts>) calcula os selos do início e dos dois cortes e o marcador do diário. O [armazenamento](<../../scripts/eval/pilot-storage.ts>) usa índices e compressão, lê os dados com dois processos Node e checa os estados. Foram gravados 136.145 bytes, com 151.552 bytes físicos.
- A [biblioteca Rust](<../../crates/engine/src/village/archive.rs>) publica dois arquivos HCV1 de tamanho fixo, incluindo estado privado e diário. Usa sincronização de dados e diretório. Cada par de leituras reconstitui os dois estados na placa e confere os bytes. O ciclo tem cinco chamadas supervisionadas, com duas para gerar e avançar, duas para as leituras e uma para continuar. Foram gravados 524.032 bytes, com 524.288 bytes em blocos.
- Os formatos de arquivo têm semântica de recuperação e custos próprios. Essas medições permitem comparar o tempo até o resultado e o consumo observado. Não permitem atribuir à GPU toda a diferença entre os dois programas. Na série Rust, a mediana só da publicação foi 11,3 ms. Reabrir e verificar os dois pares de arquivos levou 962,7 ms na mediana.

## Repetir a medição

Usamos Linux x86-64, Intel Core i9-14900HX, NVIDIA GeForce RTX 4070 Laptop, driver 610.57.04, Node 24.23.0 e a [cadeia Rust fixada](<../engineering/native-build.md>). Executar uma carga por vez com o [supervisor e os limites de memória](<../engineering/gpu-qualification.md#orçamento-verificável>). Os processos de teste externos também precisam de supervisão. Na coleta, o controlador externo recusou pressão excessiva e interromperia o próprio grupo com 12 GiB disponíveis ou menos.

Compile os exemplos conforme o [guia do piloto](<../engineering/native-migration.md#usar-a-biblioteca-e-o-observador-local>). O [verificador](<../../crates/engine/examples/check_pilot.rs>) recebe a opção `1`, `4`, `16`, `64` ou `full`. Escolha uma por série, em uma pasta nova no volume monitorado.

```bash
pilot_dir=$(mktemp -d ./.hc-pilot-XXXXXXXX)
"$bin/examples/check_pilot" "$bin/hc-guard" "$modules" "$pilot_dir" 16
```

A chamada `full` conserva os arquivos de seis rodadas em subpastas privadas. Os tempos de verificação contra a tabela de referência e os comparadores externos ficam fora de `call_us`. As conferências necessárias para aceitar uma resposta ou reabrir uma revisão fazem parte da chamada.

Para repetir a referência histórica, use a árvore `8dbe8f5` e as sementes da tabela da conversão. Importe as funções do [motor original](<../../packages/engine/src/index.ts>). Para cada posição, chame `generateVillagePopulation(populationPreset(population, key))` e `createVillageYear(world, { formatVersion: 1, density })`. A partir de `initial`, execute `calendar`, `perceive`, `decide`, `settle` e `remember` em ordem durante 365 dias. Guarde todos os registros até o final da rodada, chame `seal` e confira o hash com a sétima coluna da tabela. Para o fluxo com disco, execute `advancePilot(cell, false)`, `measurePilotStorage(sample.frames, directory)` e `replayPilot(sample, restored)`. Meça com relógio monotônico seis vezes por série. Mantenha a ordem das entradas e use um processo novo por série. Na coleta, o Node recebeu `--max-old-space-size=420` nas cargas menores e `--max-old-space-size=824` na série de 64 vilas.

## Decisão de desempenho

Para criar vários mundos independentes, agrupe receitas dentro do limite da placa e meça a vazão do conjunto. Para avançar uma vila em foco, evite reabrir o mesmo arquivo a cada consulta. As visões são imutáveis e o chamador pode conservar um resultado confirmado. Parte da latência vem de medições de memória, do carregamento de código e da confirmação de liberação. O próximo experimento útil é avaliar a reutilização de um contexto por um período limitado, com falha de transporte e cancelamento injetados. Precisa demonstrar que a melhora de latência preserva a liberação da placa, o isolamento entre usuários e o mesmo diário.
