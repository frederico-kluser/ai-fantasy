# POR-02 · Piloto da vila na RTX 4070 Laptop

**Sem aceite de portabilidade.** A geração direta terminou nas três larguras. A tentativa de retomada local parou por atraso. Não houve troca física de arquivos com o M1. A revisão de planejamento `271cd13a394d0cf4a2c881431b1dc614ed865dbb` coloca a troca entre plataformas após MVP-01.

## Revisão e cenário

- Commit `d7221e3c81459bf37d3f7205330be92690887a04` · árvore `7c328f41822d1bf58ca9b8a83a4d550affc22f65`.
- Linux 7.2.2-1-cachyos x86_64 · RTX 4070 Laptop · driver 610.57.04 · API CUDA 13.3 · Rust 1.100.1.
- Semente 91, 100 moradores, calendário fixo e uma caminhada separada. Cada execução completa incluiu 114 despachos e 400 consultas ao episódio do dia 15. Houve uma passagem por largura.
- Os 57 pares de PTX e manifesto coincidiram nas duas compilações independentes e com os arquivos revisados. A [receita](<../../engineering/native-portable-cuda.md>) identifica as ferramentas e a ordem dos testes.

## Medições completas

O tempo da vila até 30 dias inclui os primeiros 15. O tempo do processo inclui também a caminhada, os leitores e a gravação. O pico de VRAM é a cobrança observada pelo supervisor.

| Largura | Dia 15 (s) | Dia 30 (s) | Processo (s) | Maior lançamento (µs) | Pico RSS (bytes) | Pico VRAM (bytes) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 38,165 | 63,091 | 73,682 | 1.272 | 376270848 | 941293568 |
| 128 | 37,220 | 61,343 | 71,239 | 2.307 | 271626240 | 940638208 |
| 256 | 37,869 | 62,976 | 73,211 | 1.575 | 208146432 | 888209408 |

Latência p95 em nanossegundos de 100 consultas por grupo, com a informação residente. O leitor lento espera 1 ms após a consulta. O tempo de espera fica fora desta tabela. Dois moradores têm acesso ao episódio e 98 recebem ausência.

| Largura | Dia 15 imediato | Dia 15 lento | Dia 30 imediato | Dia 30 lento |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 12 | 591 | 13 | 578 |
| 128 | 12 | 504 | 12 | 242 |
| 256 | 18 | 338 | 19 | 309 |

Os seis arquivos coincidiram byte a byte com a reprodução das respostas gravadas em JOG-03. O SHA-256 identifica cada conteúdo sem distribuir os salvamentos.

| Arquivo | Bytes | SHA-256 |
| --- | ---: | --- |
| `cut.hcf` | 5197 | `d39f81b9ee23b7c0a1fc58359ac543163a97cc196f706219187cb0fde8da8aa7` |
| `walk.hcw` | 11378 | `80153cddd432017e33e82f7cb58508a08c2ee566ae453f7a5862002618a4fb5a` |
| `month.hcf` | 7347 | `5dfee12e81e82abd041188b1ee0062c61cebba152da5d8bd367d922e14041f20` |
| `closed.hcw` | 11847 | `29bbb2fe9db1f8783a5c90c83ea9c8265b561e1718a2883dabde331437506f86` |
| `day15.txt` | 1690863 | `effda6acc2862cc952bdf8f03171db86976b0a6a7012d307717a42d65aac9487` |
| `day30.txt` | 3383715 | `8fc2d5b80f3e846db198d0f6f7284540cc70efccebf510e8d581faa46e84a9fe` |

## Interrupções e próximos testes

Na revisão anterior `72f8ebfb3d88d7010b0b70bdc8ae31cc08374121`, uma geração com largura 128 levou 70,159 s, com máximo de 1.029 µs por lançamento. O CI detectou a importação duplicada de um módulo de teste. A segunda coleta acima usa a correção e passou no CI.

Na revisão corrigida, uma tentativa de importar arquivos produzidos a partir da gravação, em largura 128, completou 89 dos 129 despachos. O supervisor informou `Late` no teste de conflito da caminhada. O consumidor terminou com código 101 após 59,907 s. A limpeza de caches estava ativa no mesmo computador. A coincidência não identifica a causa. Na próxima série, isolar ensaio e manutenção de disco. Manter o teto de 100 ms por lançamento, a supervisão e as margens de memória.

A execução física no Mac aguardou a reserva de 50 GiB no volume interno. Permanecem pendentes as duas transferências com o pacote integrado, as três larguras nas retomadas, os controles negativos e as séries instrumentadas. O arquivo local de registros técnicos compactados tem 167.940 bytes e SHA-256 `66317bf9458e83b53e0352873af90afb02499f860c6c370598a74c8b05155507`.
