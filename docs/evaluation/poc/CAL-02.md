# CAL-02

Perfil gpu

As três vilas passaram nos critérios de atividade sob escassez. As contas fecharam sem diferença em todos os 90 dias. O custo social foi alto. Em cada vila, 96% dos registros de fim de dia indicaram fome. Só três pessoas receberam salários ou pagamentos por serviços. Dois trabalhadores fizeram os 90 turnos. Uma única pessoa prestou todos os consertos e 20 das 22 entregas foram retrabalhos. Toda a dívida em aberto estava vencida no fechamento.

- T1 · O orçamento de 43.200 moedas cobria metade das 1.440 porções previstas. Com 1.000.000 de moedas a vila de ajuste produziu as 1.440 porções. Os moradores consumiram 1.119 e perderam 421, considerando também as 100 iniciais.
- T2 · A rotina teve 1.090 refeições e a crise teve 1.079. A comparação mensal inclui a troca de semente. No controle com a mesma semente, retirar 40 porções reduziu o consumo do alojamento de 53 para 13 refeições no primeiro dia. Dos 52 moradores, 40 ficaram sem comer, ante zero no controle.
- T3 · A meta de alimentar toda a vila esgotou os dois orçamentos. Mesmo destinando os 4.096 insumos à alimentação, o estoque inicial e a produção só poderiam cobrir 4.196 das 15.000 refeições. O criador recebeu duas recusas e nenhuma vila para essa meta.

## Tentativas e aprovação

O [plano de calibração](<../../engineering/village-calibration.md>) fixou os objetivos e separou as vilas antes da coleta. Cada objetivo recebeu duas propostas com os mesmos recursos materiais e orçamentos de caixa. As previsões contam porções novas. Nos dois casos, a estação informou 180 ciclos teóricos por dia. A configuração permite 48 ciclos contratados por dia. A aula e os serviços podem usar até 31 insumos adicionais no mês.

| Objetivo | Caixa | Limite pela folha | Limite pelos insumos | Decisão |
| --- | ---: | ---: | ---: | --- |
| T1 · Produzir 1.440 porções | 43.200 | 720 | 4.096 | Recusada por falta de salário |
| T1 · Produzir 1.440 porções | 1.000.000 | 16.666 | 4.096 | Admitida para ajuste |
| T3 · Atender 15.000 refeições | 43.200 | 720 | 4.096 | Recusada por falta de material |
| T3 · Atender 15.000 refeições | 1.000.000 | 16.666 | 4.096 | Recusada por falta de material |

A falta de pelo menos 10.804 insumos já basta para explicar a recusa da meta de alimentação plena. As duas validações de atividade mantiveram as condições de trabalho da vila de ajuste. A exigência de fome elevada mede a escassez definida pelo criador.

## Calibração em 30 dias

Cada vila expôs 100 pessoas a 15.000 oportunidades de refeição. A fome conta fechamentos com déficit de pelo menos 1.000 pontos, em 3.000 observações. As três larguras repetiram os mesmos dados.

### Trabalho, comida e compras

| Caso | Semente | Turnos | Trabalhadores | Lares | Salários | Produção | Refeições | Perdas | Com fome | Compras | Compradores | Lares compradores | Recusas por preço |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ajuste | 98631 | 90 | 2 | 2 | 86400 | 1440 | 1119 | 421 | 2880 | 423 | 96 | 23 | 17 |
| Rotina | 98639 | 90 | 2 | 2 | 86400 | 1440 | 1090 | 450 | 2880 | 394 | 96 | 23 | 18 |
| Crise | 98641 | 90 | 2 | 2 | 86400 | 1440 | 1079 | 421 | 2880 | 423 | 96 | 23 | 17 |

### Reparos e relatos

| Caso | Semente | Pedidos | Dias com reparo | Clientes | Lares | Prestadores | Receita | Falhas | Uso até falha (s) | Retrabalhos | Recepções | Escolhas por confiança |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ajuste | 98631 | 29 | 22 | 2 | 2 | 1 | 153 | 20 | 72000 | 20 | 132 | 21 |
| Rotina | 98639 | 29 | 22 | 2 | 2 | 1 | 153 | 20 | 72000 | 20 | 132 | 21 |
| Crise | 98641 | 29 | 22 | 2 | 2 | 1 | 153 | 20 | 72000 | 20 | 132 | 21 |

A procura inclui o dia de ensino. A oficina teve 29 dias para atender. O tempo de uso soma os segundos informados na detecção de cada falha. As recepções contam ouvintes por fato e dia, sem a testemunha.

### Renda e controle da cópia

| Caso | Semente | Pessoas com renda | Maior renda bruta | Fechamentos | Diferença | Dia do desvio | Pagamento | Cópia |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ajuste | 98631 | 3 | 57600 | 30 | 0 | 1 | 1 | 2 |
| Rotina | 98639 | 3 | 57600 | 30 | 0 | 1 | 1 | 2 |
| Crise | 98641 | 3 | 57600 | 30 | 0 | 1 | 1 | 2 |

### Saldos ao fim do mês

| Caso | Semente | Comida | Custódia | Dívida | Direitos | Vencido | Moradores | Oficina | Insumos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Ajuste | 98631 | 0 | 0 | 238 | 238 | 238 | 92439 | 913600 | 2632 |
| Rotina | 98639 | 0 | 0 | 239 | 239 | 239 | 92439 | 913600 | 2632 |
| Crise | 98641 | 0 | 0 | 238 | 238 | 238 | 92439 | 913600 | 2632 |

### Comparação no primeiro dia do lar 25

| Caso | Semente | Moradores | Porções faltantes | Refeições na crise | Refeições no controle | Sem comer na crise | Sem comer no controle | Fome na crise | Fome no controle |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Crise | 98641 | 52 | 40 | 13 | 53 | 40 | 0 | 296400 | 248400 |

A comparação usa a mesma semente. A última tabela soma pontos de fome dos 52 moradores do lar 25 em cada condição.

Após nova admissão, a coleta complementar repetiu os 5.427 despachos da mesma revisão. O supervisor acompanhou essa etapa por 232,597 s em 7.929 amostras e encontrou nível de memória mínimo de 79. A opção `--indicators` acrescentou 270 dias de observação, nove resumos e três comparações com a respectiva rotina no primeiro dia. O SHA-256 do CSV, incluindo três cabeçalhos, é `afeb0fe501a037e8820e37ed9739570a8868a137747a31243cbf59450d15e3f7`. A saída completa tem SHA-256 `3e302677f28c6b4070e826f28424a7ef62a2a5af9c60e2130896fb6f9b82dfec`. O [leitor](<../../../crates/engine/examples/check_calibration/audit.rs>) define a ordem de cada campo.

## Controles e limites

O primeiro teste do contrato de orçamento encontrou a API ausente. O diagnóstico ainda carecia dos dois fechamentos. Dois testes posteriores reproduziram a aceitação de transferências ocultas entre moradores com dinheiro total constante. A conferência individual passou a rejeitar as duas alterações. Em cada mês da prova, a cópia com uma moeda adicional no primeiro pagamento foi identificada pelo dia e pelas partes. A restauração do recibo original eliminou a divergência.

A referência cobre uma vila de ajuste, duas de validação e um dia pareado dentro da validação. O ensaio não mede a frequência desses resultados em outros mapas nem estabelece segurança alimentar. As sementes de instalação e confirmação ficaram de fora. A comparação entre plataformas pertence a POR-02.

## Revisão e verificações

Os 84 testes do coletor e os 25 de integridade da ponte passaram no Linux. A checagem de orçamento incluiu 11 testes unitários e um de contrato. No M1 a admissão passou pelos 55 testes do compilador Metal, pelos 30 da suíte e pelos cinco do plano.

Uma passagem local de cobertura foi interrompida por pressão de memória após os testes do workspace. O diretório temporário foi removido. A CI conferiu 25.932 de 28.734 linhas e 3.028 de 3.908 ramos do motor. Nas linhas novas, foram 593 de 752. No Mac, o ensaio inicial da biblioteca revelou um conflito entre as travas de limpeza. A compilação intermediária usou um diretório externo isolado, com descarte conferido por inventário. A qualificação abaixo parte da revisão técnica limpa.

A revisão sincronizada passou em 2.105 testes Rust no Linux local. O mínimo amostrado foi 11.898 MiB disponíveis. A limpeza retirou 1.680 arquivos com 3.119.284.717 bytes.

A [CI da revisão 54b398af](https://github.com/frederico-kluser/ai-fantasy/actions/runs/53247629272/job/164897282308) passou nas 12 verificações. O Linux aprovou 2.105 testes Rust sem falhas ou casos ignorados. A cobertura do host atingiu 37593/42538 linhas e 4636/6022 ramos.

## Perfil e coleta

A revisão `54b398af7503c94626a9a76ea817976345c7a675`, árvore `bfa54e77f6c0ef1f006db2f537ded2e0ea99f132`, inclui a base `d43736169326a069fa996581b5b2c2e9d92755eb`. O [consumidor](<../../../crates/engine/examples/check_calibration.rs>) seguiu o [plano](<../../../scripts/metal/plans/calibration.py>) no Apple M1 de 16 GiB. O driver faz parte do macOS 27.2 (26B123). A compilação usou Xcode 27.1 (27A9269), Apple metal version 32023.921 (metalfe-32023.921.6), air64-apple-darwin27.2.0, rustc 1.100.1 (20ddd0171 2026-11-25) e cargo 1.100.1 (3acc79c0c 2026-11-05).

A execução ocorreu entre `2027-01-02T04:23:58Z` e `2027-01-02T04:48:29Z` (1471 s). As sete etapas terminaram com código zero. O nível de memória nas admissões variou de 77 a 79 com pressão 1. Cada modo completou 5427 despachos e 5427 linhas nas larguras 64, 128 e 256. A saída coincidiu nos quatro modos.

| Passagem | Tempo total do consumidor em µs |
| --- | ---: |
| Comum | 247700387 |
| Validação de shaders | 313232557 |
| Balanço de recursos | 236335080 |
| Medição das margens | 270644301 |

A tabela separa o tempo do comando do tempo acumulado até a autorização final do supervisor. Os valores são de uma passagem com medição de margens. O percentil 95 usa o posto inteiro superior. A coluna de linhas informa a carga por despacho.

| Operação | Linhas | Largura | Amostras | Comando p50 / p95 / máx. em µs | Supervisor p50 / p95 / máx. em µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sociedade | 1 | 64 | 1231 | 865 / 3371 / 3530 | 29333 / 32275 / 435498 |
| História | 1 | 64 | 578 | 513,0 / 537 / 737 | 28662,0 / 30971 / 36221 |
| Sociedade | 1 | 128 | 1231 | 882 / 3385 / 3573 | 29241 / 32065 / 56117 |
| História | 1 | 128 | 578 | 513,0 / 541 / 670 | 28649,5 / 29484 / 32748 |
| Sociedade | 1 | 256 | 1231 | 988 / 3390 / 3569 | 29368 / 32014 / 36532 |
| História | 1 | 256 | 578 | 514,0 / 552 / 699 | 28675,0 / 29426 / 31573 |

O maior comando durou 3573 µs, com teto de 100.000 µs. O maior intervalo do supervisor foi 435498 µs, abaixo de 10 s. Em bytes, o RSS máximo foi 66699264 com teto de 4 GiB e a memória disponível mínima foi 13131862507 com piso exclusivo de 10 GiB. No dispositivo, o uso máximo foi 393216 com teto de 5 GiB e a menor margem foi 12884508672 com piso de 2 GiB. O maior preço de reserva foi 16384, o maior volume vivo foi 12288 e a variação máxima foi 0. Cada despacho utilizou uma alocação compartilhada, conferida na subida, na conclusão e na leitura. Após a liberação o uso voltou à base.

Os controles cumulativos confirmaram 66 pipelines instrumentados, 192 eventos, 45 filas, 12 sessões de supervisão e os 15 pares de controles íntegros e negativos de VRM-08. Cada largura também cobriu 50 referências, 26 controles de história, duas divergências de ramo e o lote de 1.025 entradas. O coletor conferiu as 38 bibliotecas incorporadas. O resultado vale para os cenários, revisão e perfil medidos.

## Identidades SHA-256

| Item | SHA-256 |
| --- | --- |
| Manifesto | `7732640e8defbf0f4e06a3394e1c7f2880e994067c2c054910839c30b5b70ce2` |
| Supervisor | `1928d71b4c1b41390c715e36643f91c2f55fd70160ae42f2ad43875afab3c1ae` |
| Consumidor | `6f6ce9ce272c022a5cbb1ba2d8bfb500617ad9bf087b73fe6fedff09702f0d56` |
| Saída comum | `4d976973d536b2edcac70ae3a9d33199c285215fc81d2cff777bb850562579bf` |
| Registro bruto conferido | `55f4966d71d52e512a20a60c478d915bdd613bcb1546509e858c7d39b2819905` |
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

Para recuperar a revisão técnica após a integração, execute `git fetch origin refs/pull/263/head` e confira a árvore com `git rev-parse 54b398af7503c94626a9a76ea817976345c7a675^{tree}`. Use essa revisão em uma worktree limpa e descartável. Sob a [supervisão do perfil](<../../engineering/native-metal.md#supervisão>), reserve um destino novo fora da árvore e uma única carga. Execute `bash scripts/metal/qualify.sh calibration "$DESTINO" d43736169326a069fa996581b5b2c2e9d92755eb` e `python3 -B scripts/metal/record.py calibration "$DESTINO"`. Compare as saídas, os controles e os limites. Os tempos e o hash do registro bruto dependem da execução. O [registro compacto](<../../engineering/version-evidence.md>) preserva as medidas e os identificadores da coleta.
