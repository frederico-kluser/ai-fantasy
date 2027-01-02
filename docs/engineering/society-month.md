# MVP-01 · Um mês na vila entregue

## Regra de decisão antes da coleta

A confirmação usa uma vila, um pacote do [servidor local](<local-package.md>) e a semente 98713 reservada desde [CAL-02](<village-calibration.md>). A amostra é de uma vila, sem substituição. A versão do código, a árvore, a base e os programas incorporados ficam vinculados ao recibo técnico. Repetir a instalação e a verificação nas larguras 64, 128 e 256 do M1 mede repetibilidade. Uma tentativa interrompida só pode ser retomada sob nova admissão. Registrar cada caso, inclusive ausência de demanda, de ouvinte ou de viagem. Não ajustar parâmetros ou trocar a semente depois de observar a vila.

O cenário de referência usa 25 lares, 100 pessoas, três pontos residenciais e a oficina no local 42. São 100 porções iniciais, 4.096 insumos, 75 ferramentas e 1.000.000 de moedas na oficina, com a jornada e as regras comerciais de CAL-02. O jogo não escolhe comprador, vendedor, cliente, contratado, dia ou preço da prestação. As posições da câmera afetam apenas a representação. A partida dura 2.592.000 segundos simulados, com os mesmos sistemas ativos dentro e fora da área representada. O orçamento cobre uma única confirmação, com os controles descritos abaixo. O aceite exige T1, T2 e T3 na mesma vila.

### T1 · Autonomia e balanços

Abrir a vila pelo servidor instalado e avançar 30 dias sem abastecimento externo. Conferir os 30 balanços e a cadeia de custódia de cada pessoa. Exigir zero diferença entre estoque inicial, produção, perdas, consumo, pagamentos e saldos finais em suas respectivas unidades. As dívidas e os direitos devem coincidir. Contar ofertas, razões de recusa, acordos, pagamentos, ferramentas gastas, entregas de serviço, produção, renda, compras e refeições. Aplicar à rotina os limites mensais de [CAL-02](<village-calibration.md#condições-fixas-e-tolerâncias>). Exigir em dias diferentes serviços pagos por clientes de lares diferentes. Conferir uma nova necessidade, decisão e tentativa depois da primeira entrega.

### T2 · Efeito da notícia

Usar a primeira entrega da oficina com testemunha e oportunidade pública de transmissão. O orçamento de observação cobre a primeira abertura após a aula e o dia seguinte. Exigir uma entrega no segundo dia e uma escolha afetada no terceiro, sem fornecer dias, atores ou ações ao motor. Na ausência de um desses fatos, registrar a falha e não procurar outra janela. No diagnóstico, conservar o momento anterior à fala. Abrir uma cópia com a mesma entrega, mesmas decisões, saldos e avaliações, suprimindo somente a primeira oportunidade de transmitir o relato. O consumidor comum não tem permissão para editar esse corte. Exigir um ouvinte com acesso verificado e outro morador sem a informação. Localizar a primeira diferença e vincular a lembrança do ouvinte à fonte. Conferir a avaliação seguinte, a decisão efetivamente tomada e a alternativa paga sem o relato. Uma transferência direta de memória, fonte concorrente, ausência de transmissão ou escolha igual nas duas execuções impede o aceite.

### T3 · Foco, bloqueio e retomada

Repetir o mês mudando a representação, sem forçar compras ou trocar a perspectiva. Comparar com a vila de T1, incluindo os dias fora de cena. Seguir a convenção de [VIV-01](<../evaluation/poc/VIV-01.md>) e salvar o corte com 15 dias completos, no segundo 1.296.000. Solicitar uma pausa na primeira jornada seguinte e salvar separadamente a viagem em aberto. O dia da viagem é o intervalo que começa nesse corte. Se essa jornada não abrir uma reserva delegável, registrar a ausência e encerrar sem aceite. Criar dois ramos da mesma pendência. A resposta de controle confirma a chegada. Na intervenção, o jogo informa que a passagem foi bloqueada. Exigir cobrança única, custódia, mudança posterior de plano e registro da primeira diferença. Conferir a consulta repetida, a rejeição de uma resposta contraditória e o isolamento dos ramos. A comparação com T1 separa mensagens de interface dos efeitos econômicos e sociais.

Reabrir cada ramo em novo processo, com a pendência íntegra. Repetir o resultado físico e o reenvio. Levar os dois ramos e seus respectivos controles diretos até o dia 30. Para cada par exigir os mesmos fatos ordenados, recibos privados, estoque, saldos, necessidades e restos, oportunidades de conversa, estado da agenda, cursores e próximos sorteios. Conferir a origem de cada corte. A identidade do ramo acompanha as mensagens dirigidas ao jogo. Não exigir que dois ramos com respostas diferentes terminem no mesmo estado.

## Um consumidor, duas passagens por modo

Separar a coleta em dois planos para respeitar o limite de 450 segundos por execução do consumidor. Cada plano utiliza a mesma revisão em uma instalação nova. A formação utiliza as ferramentas do criador. Depois da formação, as verificações da simulação utilizam exclusivamente o executor da partida. Admitir uma carga de cada vez, sem reduzir as verificações. A coleta exige os dois planos completos nos modos comum, validação de shaders, balanço de recursos e margens. Uma execução isolada não aprova a vila.

1. **Autonomia.** Acompanhar o mês pelo coordenador de diagnóstico e comparar byte a byte com o servidor avançando sem observação. Para T2, conservar o estado da primeira entrega antes da conversa, comparar as duas condições de fala a partir dele e examinar a primeira escolha do dia seguinte. Repetir pelo servidor com trocas de foco nos fechamentos 5, 10, 15 e 20. No fechamento 15, guardar a partida antes e depois de pedir a pausa. Confirmar a chegada normal. Comparar todas as entradas e saídas da simulação, verificando separadamente as consultas de apresentação e a seleção da viagem.
2. **Continuação.** Reconstruir o corte com as mesmas mudanças de foco. Clonar a sessão na pausa e avançar os dois futuros diretos. Reabrir as pendências em processos independentes e comparar os arquivos completos de cada futuro com os controles. Para ligar os planos, conferir a revisão, os cinco arquivos de distribuição, os cortes no dia 15 e o histórico final do ramo de chegada por tamanho e SHA-256. Divergência em qualquer desses pontos impede a aprovação.

## Medição e limites

Os controles dirigidos de [JOG-03](<../evaluation/poc/JOG-03.md>) e [FUT-16](<../evaluation/poc/FUT-16.md>) cobrem a ida ao mercado e a abertura de dois futuros. Conferir as invariantes correspondentes do pacote em cada uma das três larguras. Registrar contagens, latências de primeiro uso, p50 e p95 das consultas, pausas, retomadas e respostas físicas. Relatar crescimento da história, tempo por mês, volume de eventos e pressão de memória. Separar a medição comum dos modos de validação de shaders, balanço e margens. Preservar os limites de segurança e descartar compilações e rastros brutos após conferir o recibo compacto.

A experiência verifica a possibilidade de observar os três efeitos no mesmo perfil. Não estima frequência em outras populações, qualidade de vida dos moradores, compatibilidade com outra GPU nem tempo aceitável para uma aplicação específica.

## Verificações antes da execução

- Conferir nos arquivos HCU1 a identidade da formação e a ordem dos pedidos e respostas. Recusar contagens excessivas, operações incompletas, linhas de outro mundo e inconsistências na identificação dos ramos.
- A comparação de foco deve detectar até uma única palavra alterada em um recibo, inclusive fora da área ativa. Confirmar em separado os avisos e a seleção da viagem. Distinguir as duas famílias de operações da GPU mesmo quando os números internos coincidem.
- Recusar um relato sem fonte, com acesso indevido ou que não mude a escolha. Conferir a distribuição dos pagamentos, o retrabalho e as necessidades sem atendimento.
- Conferir que a consulta de uma viagem e o reenvio da resposta preservam o arquivo. Rejeitar uma resposta do outro futuro. Exigir a mesma viagem nas duas cópias antes da resposta.
- Conferir o número de despachos por modo, a correspondência das duas instalações e a identidade dos cortes comuns aos dois planos. Impedir que uma amostra de tempo altere o estado comparado.

## Como conferir

O [consumidor](<../../crates/engine/examples/check_society.rs>) forma a vila, cria duas instalações e usa o executor restrito da instalação A para o controle privado. Os processos do servidor funcionam em pastas próprias. Um jogo que apenas lê o terminal não recebe acesso aos salvamentos. O coordenador de confiança usa a [leitura privada](<../../crates/engine/src/package/inspection.rs>) para conferir o histórico. Essa leitura decodifica os registros. A retomada continua exigindo a reexecução integral na GPU.

Na [primeira passagem](<../../scripts/metal/plans/autonomy.py>), cada largura usa nove despachos para a formação, 582 para o mês do coordenador, 41 para o controle da conversa, 582 para o servidor na instalação A e 591 para a visita na instalação B. A autorização inicial e o fechamento final usam dois dos 582 despachos. Os demais 580 levam as decisões da vila. A [comparação](<../../crates/engine/examples/check_society/focus.rs>) confere cada um desses 580 pares de entradas e saídas na ordem de emissão. Exige também que os registros de sessão e de apresentação apareçam somente nas posições previstas. Em 15 dias completos, a câmera já passou pelo local 1, saiu de cena e entrou na oficina. O jogador permanece em 0. Depois de 20 dias completos a câmera sai de cena novamente.

Na [segunda passagem](<../../scripts/metal/plans/continuation.py>), os nove despachos da formação precedem 312 até a pausa. Os dois futuros diretos consomem 279 despachos cada depois da pausa. Os processos de jogo usam 591 despachos cada para reabrir e continuar. O primeiro recebe a pendência do controle. O segundo recebe uma cópia com a chave reemitida para o ramo 2. Consultar um aviso, reenviar uma resposta e rejeitar a resposta do outro ramo não podem criar registros novos. Conferir o relógio do trabalho e os sorteios seguintes sem misturar o relógio da aula com o das contratações.

O coordenador cronometra a abertura até a primeira resposta de `CAPS`. Para a retomada, mede separadamente a cópia local de `save.hcu` e o tempo do novo processo até essa mesma resposta. A partida já está gravada quando o processo confirma uma mudança. A duração do mês autônomo começa no envio do primeiro `DAY` e termina na resposta do trigésimo. Os tempos incluem transporte entre processos, espera pela GPU e publicação local quando aplicável. Há no máximo um comando em trânsito. Não há fila de jogadores. A duração de um comando Metal isolado vem da medição de margens.

Para repetir, usar duas pastas novas fora do projeto, em áreas de compilação separadas e de acesso privado. Seguir o [procedimento de qualificação](<native-metal.md#supervisão>) com os planos `autonomy` e `continuation`, nessa ordem. Conservar os registros das duas passagens até a conferência na revisão técnica.

```sh
python3 -B scripts/metal/compare_month.py "$AUTONOMY" "$CONTINUATION"
```

O [verificador](<../../scripts/metal/compare_month.py>) exige os selos dos dois planos, as medições de cada modo e a identidade dos arquivos compartilhados. O [registro entre versões](<version-evidence.md>) conserva números, revisão, falhas, limites e identificadores. As cópias de teste ficam separadas dos salvamentos do usuário.

O [relatório de confirmação](<../evaluation/poc/MVP-01.md>) traz as duas passagens, os resultados por critério e os limites observados.
