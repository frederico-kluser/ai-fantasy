# Dívidas técnicas do motor nativo

[Voltar ao roadmap](<../../ROADMAP.md>) · [Qualificação v2](<../engineering/functional-qualification.md>) · [Casos extras de teste](<../engineering/test-backlog.md>)

**Retomada de 28/12/2026.** A [fila nativa](<../../ROADMAP.md#estado-do-desenvolvimento>) informa o estado atual de cada entrega. Priorizar as medições de VRM-01 na sessão física. Reusar o cenário anual padrão para mostrar a biblioteca e manter as cotas customizadas fora da demonstração até verificar o crédito.

A coluna de estado do [índice](<../../ROADMAP.md#dag>) controla as oito vagas. Esta lista guarda o que precisa voltar ao trabalho, quem consome o resultado e como fechar cada item. Um bug reproduzido bloqueia a operação afetada. Se invalidar uma prova da fila, [declarar a regressão](<../engineering/native-evidence.md#ci-e-regressões>) e parar a sequência. Nunca adiar pressão de memória, falha funcional de uma ficha, corrupção, vazamento de informação ou divergência de replay no caminho em uso.

## Destino dos trabalhos

| Trabalho | Já feito | O que falta |
| --- | --- | --- |
| [#173](https://github.com/frederico-kluser/ai-fantasy/pull/173) · VRM-01 | Cálculo, sonda e [prévia de integração](<../evaluation/2026-12-28-vrm-01-preview.md>) com 42 combinações e quatro recusas. | Seguir o [prompt de retomada](<prompts/VRM-01.md#o-que-falta>) e quitar DT-01. |
| [#174](https://github.com/frederico-kluser/ai-fantasy/pull/174) e [#182](https://github.com/frederico-kluser/ai-fantasy/pull/182) · qualificação | [Decisão aceita](<../architecture/adr/0094-mac-functional-check.md>), ensaio preservado e verificador v2. | Comparar a execução simulada com a execução física em cada ficha. |
| [#176](https://github.com/frederico-kluser/ai-fantasy/pull/176) · vila | Correção de crédito integrada em `8bc0ca5`. O módulo passou de `bc8c0cee` para `f26989fe`. | Medir na RTX para quitar DT-03. |
| [#178](https://github.com/frederico-kluser/ai-fantasy/pull/178) · regras | Quatro regressões corrigidas em `d8bf502`. | Repetir os ensaios físicos da DT-04. |
| [#179](https://github.com/frederico-kluser/ai-fantasy/pull/179) · triagem | Inventário de 27/12 atualizado, com o destino das mudanças e [cinco cópias recuperadas](<legacy/README.md>). | Ampliar vetores e conferir equivalência nas DT-06 e DT-07. O [#158](https://github.com/frederico-kluser/ai-fantasy/pull/158) permanece um registro histórico de CUL-01. |
| [#180](https://github.com/frederico-kluser/ai-fantasy/pull/180) e [#181](https://github.com/frederico-kluser/ai-fantasy/pull/181) · manutenção | Atualizações dos pacotes npm do protótipo e da ação de release. | Nenhum pré-requisito de qualificação nativa. |

## Quando pagar cada dívida

| ID | Primeiro uso que exige a prova | Condição de encerramento |
| --- | --- | --- |
| DT-01 · Medir VRM-01 | Aceite de VRM-01, necessário para avançar depois de oito conferências | Na [matriz do PR #173](https://github.com/frederico-kluser/ai-fantasy/blob/a417760d4460f0b1f6a3f2140df078296af0b3cd/docs/engineering/native-memory.md#reproduzir-na-placa), executar 7 tamanhos × 3 blocos × 2 modos de leitor, mais 4 recusas. Conferir pico por fase, margens, liberações e rejeição antes de reservar. Anexar o [recibo da plataforma](<../engineering/multiplatform-qualification.md#recibo-físico>) para a revisão ensaiada. No Apple M1, usar a [sonda com Metal](<../engineering/native-metal-memory.md>). |
| DT-02 · Atualizar a sessão Linux | Antes da próxima coleta | Reconstruir a partir das revisões escolhidas, incluindo executáveis, PTX, manifestos e vetores. O pacote local de 27/12 usava a revisão de #173. Os três módulos de #178 e o da vila de #176 mudaram. Conferir identidades antes de executar, manter uma carga supervisionada por vez e guardar as saídas por revisão. |
| DT-03 · Crédito de abertura | Vila com cotas próprias e livros de POP-04 | Revalidar carga, contrato, despacho, `check_village` e `check_quotas` da revisão integrada de #176. Exigir 64 receitas aceitas, 12 recusas e 46 continuações iguais ao protótipo na [referência de cotas](<../../eval/native/village-quotas.txt>). Verificar o lote misto, o credor sem fundos e o devedor em atraso. |
| DT-04 · Módulos corrigidos em #178 | Agenda em DET-05, publicação em SAV-02 e crédito em TRC-05 | Na RTX, repetir carga, `check_history` e `check_rules` para `history`, `archive` e `credit` com referências, `boundaries` e `missing`. Conferir os [quatro casos de regressão](<../evaluation/2026-12-27-legacy-comparison.md>) e os consumidores do formato novo da agenda. |
| DT-05 · Cena a frio | Prometer retomada de cena ou usar esse percurso na integração | Reproduzir o [prazo esgotado em resume](<../evaluation/2026-12-23-port-verification.md#falha-em-aberto-na-retomada-da-cena>) com o rastreio do [#172](https://github.com/frederico-kluser/ai-fantasy/pull/172). Localizar módulo e causa. Passar `write → read → resume → fork → observe → campaign → reunion` em processos distintos, mês salvo e cache privado. Comparar os bytes com execução direta e preservar a origem do ramo. |
| DT-06 · Ampliar vetores | Antes de promover cada regra afetada | Reduzir os casos da triagem abaixo, confirmar o oráculo, registrar a regressão e comparar novamente no PTX revisado e na placa. Versionar amostras de orçamento, planos, promessas e técnicas. |
| DT-07 · Equivalência e custo | Antes de substituir referências, retirar o protótipo em LIB-06 ou divulgar ganho | Revisar o [índice de 447 funções](<../engineering/native-exports.csv>) por composição e repetir os lotes equivalentes com tempo de parede e de GPU, RAM, VRAM e I/O separados. Conservar a [medição anterior](<../evaluation/2026-12-23-port-village.md>) como histórica. |

Os blocos DT-01, DT-03, DT-04 e DT-05 podem compartilhar a mesma visita à máquina. Cada um exige o próprio artefato e resultado. O pacote em disco tinha `history` em `d43e6b94`, `archive` em `f93454e1` e `credit` em `78b8623d`. A base passou a `7b5e5a88`, `646268c6` e `e1afec9c`, respectivamente. Os prefixos identificam a diferença. Conferir os resumos completos antes da coleta.

## Triagem do legado

A [anotação de 27/12](https://github.com/frederico-kluser/ai-fantasy/blob/943c6d5bf34632b4e02aff34fa9f12298f73e772/ROADMAP.md#parada-em-27122026) descreve diagnósticos de funções compiladas para CPU. Os totais abaixo contam diferenças observadas pelo gerador, ainda sem classificação entre erro de entrada, limite do contrato e defeito do kernel. Revisar primeiro os casos que já têm rascunho em folha, lazer e óbitos, respeitando o primeiro consumidor de cada regra.

| Consumidor sugerido | Regras | Diferenças / linhas | Caso a isolar |
| --- | --- | ---: | --- |
| POP-03 | Foundation, Housing e Visits | 112 / 31.270 | Título, despejo e autorização de mudança em Housing. |
| POP-04 | Ledger | 35 / 4.097 | Vencimentos com dia ou mês zero. |
| POP-07 | Activity | 57 / 7.121 | Em 54 linhas o valor muda. Localizar o primeiro campo. |
| BIO-01 | Calendar, Registry, Lifespan e Census | 22 / 37.914 | Eventos de vida inválidos em Lifespan. |
| BIO-06 | Mortality | 21 / 16.492 | Número de fato livre abaixo do contador. |
| COG-04 | Leisure | 5 / 2.146 | Lugar cheio, reunião repetida e convite oculto. |
| COG-05 | Reflect | 54 / 8.002 | Motivo da recusa. |
| COG-06 | Exchange e Interpret | 57 / 579 | Nove atentos e atos recusados. Conferir domínio. |
| TRC-02 | Produce | 98 / 13.088 | Retomadas inválidas. |
| TRC-03 | Service, Payroll e Contracted | 811 / 22.464 | Conta de outro lar, cuidado e saúde. O rascunho ainda divergia em 34 casos na terceira semente. |
| ORG-05 | Project e Episodes | 90 / 13.896 | Notícia com uma palavra alterada. |
| ORG-06 | Skills | 5 / 173.744 | Apelido reutilizado. |

Na mesma busca, nenhuma diferença apareceu nas amostras de Inventory (183.324 linhas), Claims e Evidence (35.923), Relationship (31.465), Settle (20.662), Threshold e Thresholds (2.880), cenas (1.500) e campanhas (1.841). Continuam sem entradas novas naquela rodada Draw, Counter, LedgerOfDraws, Branch, Contacts, Routine, Queue, Kinship, Births, Emotions, Justice, Formation, Values, Benefits, Material, Auction, Quote, Disburse, Consent, Streams, Clock, Text, Interpolation e Gather.

Ao encerrar um item, vincule a revisão, o teste, o resultado e o PR. Se uma hipótese cair, registre a evidência que a descartou. As conferências e as conclusões continuam sendo contadas apenas pelo verificador.
