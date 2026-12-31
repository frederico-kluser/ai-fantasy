# NPC-01

Perfil gpu

A [ficha NPC-01](<../../engineering/society-dag.md#npc-01>) foi ensaiada na revisão `bfb93e21875359d75610d4f0fe8576e0a2865d46` com o perfil Metal em Apple M1 de 16 GiB. O [consumidor Rust](<../../../crates/engine/examples/check_resident.rs>) usa a API pública de [estado individual](<../../engineering/native-resident.md>) sobre o relógio de RIT-01.

- T1 · Após um segundo de vigília a fome tinha 250 unidades de resto. Após seis horas os déficits de cansaço, fome, sede e higiene eram 1.800, 1.500, 2.160 e 750. Repetir o corte perto do limite de 32 bits e retomar produziu o mesmo estado do avanço direto.
- T2 · Dez moradores receberam um sinal cada. Depois de sete dias simulados de sono, as dez emoções voltaram às suas bases sem mudar os traços ou apagar as lembranças. A pressão de 3.000 caiu para 1.500 após doze horas de sono e chegou a zero ao fim do ensaio.
- T3 · A pessoa 7 reteve as oito percepções mais recentes e apresentou tensão marcada. A pessoa 8 permaneceu igual ao controle sem recebimento, inclusive na continuação. Trocar a ordem das linhas preservou os resultados. Uma fonte desconhecida permaneceu distinta da fonte com ID zero.

## Evidência física

Em cada largura de 64, 128 e 256 threads, o consumidor avançou o relógio e os moradores com a mesma sequência de entradas. Cada modo incluiu 27 despachos de relógio e 81 de moradores. Os tempos incluem supervisão e transporte.

| Execução | Tempo total em µs | Observação |
| --- | ---: | --- |
| Comum | 4.958.087 | 27 despachos de relógio e 81 de morador com resposta conferida. |
| Validação de shaders | 6.349.924 | A instrumentação foi confirmada nos 108 despachos. |
| Balanço de objetos | 5.159.128 | 108 comandos encerrados e nenhum objeto próprio em aberto. |
| Memória e duração por comando | 5.216.413 | Os 108 despachos devolveram o uso à linha de base. |

O pico de RSS combinado nas autorizações foi de 32.800.768 bytes e a estimativa mínima disponível ficou em 11.585.674.280 bytes. O uso máximo indicado pelo dispositivo atingiu 2.506.752 bytes. A menor margem até o conjunto recomendado foi de 12.882.395.136 bytes. O maior buffer vivo ocupou 2.113.536 bytes, com variação de até 2.113.536 bytes para um teto por carga de 2.113.536 bytes. Cada reserva compartilhada foi contada uma vez. O maior intervalo entre submissão e conclusão foi de 842 µs e o maior tempo até a autorização final foi de 418.840 µs.

## Critérios de aceite

| Critério | Resultado observado |
| --- | --- |
| A1 | O avanço direto e o dividido preservaram os restos das necessidades e a idade das curvas. A pausa não alterou a continuação. |
| A2 | A recuperação mudou as intensidades e preservou traços e bases. Somente a pessoa destinatária mudou de estado diante dos sinais. |
| A3 | Foram conferidas 190.494 palavras em 3.342 respostas íntegras dos lotes mistos. As outras 24 linhas tiveram recusas tipadas, sem valores publicados. |

Os testes de host verificaram a codificação, a leitura dos estados e a rejeição de respostas incompatíveis. A regressão geral registrou 1.416 testes aprovados. A auditoria cumulativa repetiu 66 pipelines instrumentados, 192 eventos, 45 filas e 12 sessões supervisionadas. As sondas de VRM-08 confirmaram os 15 casos íntegros e as 15 recusas intencionais.

## Tentativas e limites

A primeira compilação do consumidor falhou pela falta da API. O ensaio de transporte revelou dois casos adicionais em que uma resposta inválida era aceita. O transporte agora verifica a janela completa das cópias recebidas e o limite de idade de cada emoção. A primeira tradução Metal produziu tabelas endereçáveis para os fatores de recuperação e anotações de faixa incompatíveis com o montador local. A versão revisada usa os mesmos fatores inteiros em registradores e retira somente as anotações identificadas.

Ao incorporar o mapa, o compilador do M1 sinalizou um limite excedido de fluxo de controle na função combinada. A construção agora recusa o diagnóstico mesmo com saída zero. As duas imagens especializadas foram recompiladas e verificadas separadamente. A primeira compilação Linux com fontes em uma pasta interna herdou duas configurações de destino. O verificador de `core` a recusou antes da produção de imagens. A coleta foi transferida para uma área isolada com uma só configuração e os mesmos insumos.

A primeira coleta física, na revisão ef6b39546e1f7a4a238a5a1836aab27168a8e7e8, concluiu os modos comum e instrumentado. O coletor de balanço ainda exigia seis bibliotecas e interrompeu a preparação do supervisor de medição antes de iniciar o terceiro modo. A validação passou a comparar nomes e resumos de todas as bibliotecas fixadas e a exigir uma única cópia de cada imagem no supervisor. Os testes cobriram inventário incompleto, nome repetido, imagem substituída e cópia em dobro. A tentativa ficou no anexo em `initial`. Os quatro modos foram repetidos em uma pasta nova na revisão indicada no início do relatório.

O exercício usa cortes de uma só atividade efetivamente realizada e até oito percepções por vez. A janela de cada pessoa retém as últimas oito. O teste verifica a continuidade do estado privado em memória. A integração com o arquivo da vila, a decisão de objetivos e a geração de atos e escuta têm fichas próprias. As medidas físicas cobrem apenas o M1.

## Identidade dos módulos

O módulo Metal de história carregado no M1 tem SHA-256 `df6ce52b1d05b69799e3fa5ea8e59965914961a035c24164444ee351bd0f4ba1`. A especialização de morador tem SHA-256 `79ab2c1345a227c75358f39534de1d7d16d06cd480880b53362b80d56d00e23e`. As duas compilações frias Linux x86-64 produziram os mesmos 50 pares de imagens e manifestos. A comparação com a referência anterior detectou a mudança de insumos. Conferimos fontes, ABI, símbolos, tamanhos e bytes antes de promover as referências. O PTX de história tem 783.073 bytes e SHA-256 `5c0900220e861dbb9dea97e5ee6dd705a47c0f3120024d1cbcc5012353497018`. O anexo inclui a comparação com a base e os resumos no destino. Para repetir, use a [receita de módulos](<../../engineering/native-module.md>) com dois destinos limpos e aponte a variável `base` de `ptx-review.py` para o diretório de imagens da revisão anterior. As compilações conferem a reprodutibilidade dos artefatos CUDA. A execução física registrada aqui cobre o M1.

## Repetição

O [anexo](<NPC-01.txt>) possui SHA-256 `a0e331c18abe7cce83738ee75a1c5438dedc52c2ed3df310ab9a9ef00057333b` e registra revisão, árvore, ferramentas, manifesto, identidades, saídas e controles. Em uma cópia limpa da revisão ensaiada, preparar o [perfil Metal](<../../engineering/native-metal.md#execução-local>). Para reproduzir o comportamento do morador, seguir os [comandos de compilação e execução](<../../engineering/native-resident.md#reprodução>).

Para repetir a coleta, extraia as seções `ids`, `qualify.sh`, `ready.sh`, `resident.py` e `margins.py` do anexo para uma pasta vazia fora do projeto. Exporte o caminho absoluto dessa pasta em `D` e execute `bash "$D/qualify.sh"`. Os dois coletores conferem a base anotada em `ids`. Depois da integração, use a primeira linha desse arquivo como referência local da base no lugar de `origin/main` nos coletores. Repita `cargo test --workspace --frozen` em separado.
