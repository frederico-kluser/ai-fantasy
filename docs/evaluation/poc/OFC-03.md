# OFC-03

Perfil gpu

O [protocolo de qualidade](<../../engineering/local-quality.md>) usa a mesma vila de 100 pessoas da [fila de OFC-02](<OFC-02.md>). O [consumidor](<../../../crates/engine/examples/check_quality.rs>) compara quatro dias a partir de uma formação comum. A aula ocorre no primeiro dia. A primeira entrega ocorre no segundo. No terceiro, outra pessoa precisa de um conserto. No quarto, o primeiro cliente volta à oficina.

- T1 · Com a notícia corrigida, o comprador preferiu o prestador com experiência comercial por sete moedas. Com limite de seis moedas, escolheu o iniciante. A espera adicional de 600 segundos também inverteu a escolha. Com limite zero, não houve atendimento, transferência, baixa de material ou notícia de serviço. Os três turnos de fala registraram ausência de fato.
- T2 · Os três históricos conservaram o cliente, o prestador, o horário, a expectativa e a cobrança da primeira entrega. Reduzir a qualidade do insumo conservou a precisão. Reduzir o retorno da aula conservou o material e diminuiu a precisão. Cada controle reduziu o resultado observado e a vida útil em relação à referência. As três falhas levaram a novo trabalho de 300 segundos, com outra cobrança ligada ao comprovante anterior.
- T3 · A entrega original e a presença no pátio coincidiram até a oportunidade de falar. A primeira versão chegou a um trabalhador de outro lar sem a expectativa do cliente. A correção substituiu essa lembrança e conservou a testemunha. Fechar somente a primeira oportunidade interrompeu também a retransmissão e a correção por falta de fonte. Nesse ramo, apenas quem recebeu o serviço o conhecia. O comprador do terceiro dia escolheu o iniciante por seis moedas. Quem ficou fora do alcance não recebeu a avaliação. Na conversa seguinte, o segundo cliente transmitiu a experiência dele ao primeiro.

## Qualidade e retrabalho

As larguras 64, 128 e 256 repetiram os mesmos nove registros. Cada decisão compara dois prestadores. As notas de qualidade usam pontos, os tempos usam segundos e os preços usam moedas.

| Cenário | Treino | Material | Precisão | Esperado | Produzido | Percebido | Duração útil | Uso na detecção | Dia | Preço | Retrabalho | Tempo do retrabalho |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Referência | 8000 | 5000 | 4311 | 4800 | 7155 | 7155 | 2385 | 3840 | 4 | 6 | 7 | 300 |
| Material reduzido | 8000 | 2000 | 4311 | 4800 | 4155 | 4155 | 1385 | 1920 | 3 | 6 | 7 | 300 |
| Treino reduzido | 2000 | 5000 | 3861 | 4800 | 6930 | 6930 | 2310 | 3840 | 4 | 6 | 7 | 300 |

### Escolha do prestador

A menor pontuação entre as ofertas disponíveis e acessíveis vence. A espera entra em segundos.

| Cenário | Teto | Prestador | Preço | Espera | Confiança | Expectativa | Pontuação | Escolhido |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Com informação | 2894 | Veterano | 7 | 0 | 1507 | 6307 | -807 | Veterano |
| Com informação | 2894 | Iniciante | 6 | 0 | 0 | 4800 | 600 | Veterano |
| Orçamento limitado | 6 | Veterano | 7 | 0 | 1507 | 6307 | -807 | Iniciante |
| Orçamento limitado | 6 | Iniciante | 6 | 0 | 0 | 4800 | 600 | Iniciante |
| Fila longa | 2894 | Veterano | 7 | 600 | 1507 | 6307 | 1593 | Iniciante |
| Fila longa | 2894 | Iniciante | 6 | 0 | 0 | 4800 | 600 | Iniciante |
| Sem verba | 0 | Veterano | 7 | 0 | 1507 | 6307 | -807 | Recusa |
| Sem verba | 0 | Iniciante | 6 | 0 | 0 | 4800 | 600 | Recusa |
| Sem relato | 2894 | Veterano | 7 | 0 | 0 | 4800 | 700 | Iniciante |
| Sem relato | 2894 | Iniciante | 6 | 0 | 0 | 4800 | 600 | Iniciante |

### Origem e circulação da confiança

| Testemunha | Antes | Relato | Correção | Sem oportunidade | Sem acesso | Peso do relato | Peso da correção | Retorno ao cliente |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2355 | 0 | 1379 | 1507 | 0 | 0 | 6400 | 6400 | 667 |

A coleta complementar usou a mesma revisão e as mesmas 654 chamadas, com uma nova admissão. O consumidor levou 30,801 segundos. O mínimo em 1.043 amostras foi 81, com pressão 1. O argumento `--indicators` acrescentou 27 linhas após o resumo padrão. O SHA-256 do trecho CSV é `2a5c0f1152707e9b74f3de9da7206dbc28a102525e5ad507ad376492a9bc3f7f`. A saída completa tem SHA-256 `df11b2416a9c74d876890c73bb2d70adad18220033afa496164fe128771af61e`. A [ordem dos campos](<../../engineering/local-quality.md#como-ler-os-indicadores>) permite conferir os dados sem guardar as compilações.

## Controles e limites

O teste registra a falha no primeiro exame após ultrapassar a vida útil. Reduzir o material de 5.000 para 2.000 pontos diminuiu a vida útil em 1.000 segundos e antecipou a detecção em um dia. Em cada histórico, o retrabalho custou sete moedas e 300 segundos. Um excesso sobre a vida útil mede a demora da detecção até o fim das jornadas. O teste acompanha o pagamento seguinte e não antecipa um ressarcimento. A prestação anterior permite anunciar um preço maior, mas o conhecimento de cada morador continua ligado ao que viu ou ouviu. A reação demonstrada é possível nesta vila e neste perfil. A calibração e a confirmação do mês exigem outras sementes.

Cada largura encerrou com quatro recusas do dispositivo, por formato, conflito, faixa e tempo. Na verificação de host, sete testes de regressão detectaram uma perda de pedido pendente, uma necessidade sem antecedente, omissão de falha, causa errada de recusa, limite insuficiente de custo percebido e duas tarifas incompatíveis com a experiência. O leitor passou a recusar as adulterações e a aceitar o extremo válido de 13.100 pontos. A conferência da origem e do horário impede a publicação de uma opinião correspondente a outro serviço.

## Tentativas e revisão

Antes da implementação, os testes acusaram a ausência da API pública, do programa, da ponte e do plano. A primeira revisão de dispositivo produziu uma segunda definição LLVM. A revisão seguinte removeu a função auxiliar gerada e expôs a incompatibilidade de duas dicas de faixa com o montador. O ajuste da ponte na revisão `400b3080ecff94663f4fcdc076ccfdda6fc9deec` manteve a segunda fonte e o mesmo LLVM. As duas construções finais produziram os mesmos bytes de LLVM, AIR e biblioteca. A inspeção contou 59 interrupções terminais, 128 leituras e 74 escritas voláteis.

Os 79 testes da coleta e os 25 controles de integridade da ponte passaram. O Clippy indicou duas divisões de fatias com tamanho constante nos testes de recibos. A revisão final usa grupos tipados de 15 palavras. A formatação, o Clippy com avisos como erros e a conferência do grafo passaram.

A revisão sincronizada passou em 2.067 testes Rust no Linux local. O mínimo amostrado foi 17.095 MiB disponíveis. A limpeza retirou 1.622 arquivos com 3.067.887.938 bytes.

A [CI da revisão 4b431fcb](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53243109104/job/164882756621) passou nas 12 verificações. O Linux aprovou 2.067 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 36981/41782 linhas e 4576/5900 ramos.

## Perfil e coleta

A revisão `4b431fcb994336cb42b6d3c60297f46522d1bc16`, árvore `d2416c29c6839b109ec6b0480221ea0701f9207f`, inclui a base `8a3b9fb3823b5276cb1b2415e91e0447c22ddb28`. O [consumidor](<../../../crates/engine/examples/check_quality.rs>) seguiu o [plano](<../../../scripts/metal/plans/quality.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T03:39:04Z` e `2027-01-02T03:48:03Z` (539 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 81 a 81 com pressão 1. Cada modo completou 654 despachos e 663 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 32599282 |
| Validação de shaders | 38739625 |
| Balanço de recursos | 31876838 |
| Medição das margens | 37593497 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 147 | 889 / 3386 / 3490 | 41138 / 58709 / 389309 |
| História | 1 | 64 | 70 | 556,0 / 1025 / 1530 | 40902,0 / 62932 / 74574 |
| Sociedade | 4 | 64 | 1 | 528 / 528 / 528 | 36369 / 36369 / 36369 |
| Sociedade | 1 | 128 | 147 | 993 / 3453 / 3774 | 39476 / 49775 / 87080 |
| História | 1 | 128 | 70 | 551,5 / 662 / 1072 | 37952,5 / 53442 / 97240 |
| Sociedade | 4 | 128 | 1 | 597 / 597 / 597 | 35869 / 35869 / 35869 |
| Sociedade | 1 | 256 | 147 | 895 / 3409 / 3787 | 39262 / 51189 / 62714 |
| História | 1 | 256 | 70 | 561,0 / 866 / 1134 | 37536,5 / 46028 / 53283 |
| Sociedade | 4 | 256 | 1 | 552 / 552 / 552 | 26826 / 26826 / 26826 |

O maior comando durou 3787 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 389309 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 25329664 com teto de 4 GiB e a memória disponível mínima foi 13303661199 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 442368 com teto de 5 GiB e a menor margem foi 12884459520 com piso de 2 GiB. O maior preço de reserva foi 49152, o maior volume vivo foi 49152 e a variação máxima foi 49152. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 38 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `7732640e8defbf0f4e06a3394e1c7f2880e994067c2c054910839c30b5b70ce2` |
| Supervisor | `1928d71b4c1b41390c715e36643f91c2f55fd70160ae42f2ad43875afab3c1ae` |
| Consumidor | `baeceac5892c8c0a3f541b2ce1370f332b47863701a81cebdc41b44d0b379fad` |
| Saída comum | `c76b9b9f741bf6bc7bb0bb0de3dd96ffb259a62d07a85ae986632aaaaf793617` |
| Registro bruto conferido | `36d59c741e44df3a02b4c3a52ca6c5ee4a4ae97dff172789ab331b5592bc05a0` |
| quality.rs | `eb9e0e7b881861b31ff798f77514a7dafa90c6340ee2c286a6b7ed75c30f358d` |
| quality.metallib | `6820a3c94c9c87773bc893867f24bc3fd3a8eec8d80ffeb16a271a92df8ee0b7` |
| bulletins.rs | `5ad885b515669028994fccbfa370a4f157f64d2d34f729b9d8a07724333c8471` |
| bulletins.metallib | `0cacbcbad6dcf18c8b894a8a16efcf402922a2673e5d324360ba9a92e0fcae64` |
| repair.rs | `65710363b0ac56dbe887b3bed92316ea18b9a227f8404bc8bb9d65b7a98efe1e` |
| repair.metallib | `e9681996e6928c59a520a47e9b41bd5dbfe43166402a0e7c3521757c0b7c8c7a` |
| practice.rs | `4b75c8495954faa3af5742303450c4067ca6e2c66f85d788b943d922270247b1` |
| practice.metallib | `96330f766253e1ce87ccd2f04869e314ce8697aa94059ddee70d59a641a448d7` |
| biography.rs | `0588d108df9d71bae8af6b015c7a6b2ea36ecfd27e21b131fb97e55dedc2b195` |
| biography.metallib | `1cc8cde53e92b32ac0876de1ecbf0a4083256724d7cde69edec079f035c05e39` |
| recall.rs | `5d6d3bcd6c289cc3107741c33d69375e7e302b479c651be4d3f93c6a4dba6d07` |
| recall.metallib | `54e51ac89ca025eeb4ac71182883310c2d2e9a7dc82e821daa2a7f398bafb40b` |
| households.rs | `01a0c64ec1dcb59c66318d4f43da88033f4af400b0aa21a623322a59c1e0e6dc` |
| households.metallib | `04873fbaa23814effc4b1c6c7833e03646cfb73ee0c76be36404a3526c032532` |
| shifts.rs | `597af4f554e360f4ceeda63d1998af430d7a211998cd50958ac439863aef8d7f` |
| shifts.metallib | `a6670d699e0e79a5c9d282d706f49b04a6bf834e7738c0d9c669ff37d613d8cb` |
| parameters.rs | `eb80e98bb6dd1b03399f0d05d4b38b6bb9dbe54423e736293a0ee5fc30ff4fd5` |
| parameters.metallib | `3c028bb57f02ebaa726603d60ff1b33fa0a9c0c29ab0f605940e0db490bb70da` |
| authored.rs | `2ff66cdcccf5562a216e5b5aa998a4d53a769f815cd95962560ac0b3b53e2116` |
| authored.metallib | `8e295dca962eb802e5578abf4a2f029ef80eba0c7edf20c75df9cf12d2294f38` |
| history.rs.in | `1f0e057d5c12d7b2cc2923b109bc31e754a1e9c5c4b240b0dd1394267ba000f1` |
| timeline.rs | `3e76a5c8544356185e3e2883082873ae4cf6cb883393005050ad7a98e7cc9513` |
| history.metallib | `c8eff8b7c117b595b8e84b1744eda29bad2c564291a18c7e075d03d7265b09c9` |
| geography.rs | `4bfe4234754752e182cfda68a5c34cb684c74699f24d5546a5d8761028412f27` |
| geography.metallib | `2e4f429412b8ca8deabe09cde27f46e966fb5f314c7319b6856bb6c2b0ebbd8e` |
| production.rs | `7a0c907724185f9694404e8cadce834afcc1e921cf091030e096ae948b8a83b2` |
| production.metallib | `d7812e70c62fe083d6f248615a196f1e88e2146e2ec6bc69ea14233b18013141` |

## Reprodução

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/262/head` e confira a árvore com `git rev-parse 4b431fcb994336cb42b6d3c60297f46522d1bc16^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh quality "$DESTINO" 8a3b9fb3823b5276cb1b2415e91e0447c22ddb28` e `python3 -B scripts/metal/record.py quality "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
