# Harmonização histórica, máscaras e partições

> **HIS-02 · 2026-12-18.** Define períodos, deflatores, faixas etárias, categorias
> de trabalho, incerteza documental, máscaras de observação e partições para comparar a vila e as
> escalas superiores com registros históricos. Depende do catálogo de
> [fontes históricas](<historical-sources.md>) (HIS-01) e do pré-registro de
> [validação histórica](<historical-validation.md>) (BASE-04). O manifesto executável está em
> [eval/history/harmonization.json](<../../eval/history/harmonization.json>), os conversores em
> [scripts/eval/history-convert.ts](<../../scripts/eval/history-convert.ts>) e a validação das
> partições em [scripts/eval/history-validate.ts](<../../scripts/eval/history-validate.ts>).
> Nenhum dado real de fonte histórica é copiado: só metadados e exemplos sintéticos. As
> conclusões continuam fora das regras ativas até uma proposta separada de calibração.

R04, R09, R10, R11, R12 e R15 remetem ao [estudo da pesquisa](<../studies/AI-Fantasy-Pesquisa.md>).
Tipos de afirmação seguem HIS-01 §1.4: uma linha de máscara é metadado da fonte; uma hipótese
continua em BASE-04; uma ideia de jogo não é implementada aqui; uma escolha do produto pertence
ao ROADMAP. Este documento não mede a vila, não calibra parâmetros, não abre reserva, não altera
regras do motor e não muda o DAG.

## 1. Escopo, autoridade e preservação

### 1.1 O que este documento fixa

1. **Períodos** de cada fonte, com a fronteira e a data de referência que valem para a
   classificação de um fato.
2. **Deflatores e moedas**: quando a conversão é permitida e quando a comparação é recusada.
3. **Faixas etárias** canônicas e a regra de corte por idade na data de referência.
4. **Trabalho informal** e as categorias de trabalho que não se substituem.
5. **Incerteza documental** e os dez tipos de falta de BASE-04 §2.2, com invariantes.
6. **Uma máscara de observação para cada variável** do catálogo HIS-01: universo, idade,
   unidade, exposição, regra de observação, direitos de uso, incerteza, tipos de falta e
   exclusões com alternativa.
7. **Partições** de calibração, validação e reserva por bloco de escala, com reservas lacradas e
   famílias correlacionadas no mesmo conjunto.
8. **Conversores versionados** e seus códigos de recusa, reproduzíveis sem rede, relógio ou IA.

### 1.2 O que não faz e o que preserva

- **Não copia dados**: nenhum microdado pessoal, arquivo bruto, tabela restrita ou registro
  individual entra no repositório. O manifesto tem metadados de fontes e exemplos marcados
  `synthetic: true`.
- **Não altera regras ativas**, prompts de outras tarefas, DAG, formatos de sessão, cenas
  douradas, campanhas publicadas, relatórios da rodada anterior ou a rubrica humana.
- **Não calibra nem valida**: `activeRules` é `false` e `calibration` é `not-run` no manifesto.
  HIS-03, HIS-04 e HIS-05 continuam responsáveis por réplicas, ajuste e reserva; HIS-03 segue
  Aguarda porque também depende de VIL-04.
- **Não transforma referência em parâmetro**: um valor histórico continua sendo evidência a
  avaliar, não regra do motor.
- **Não reabre a reserva**: cada bloco tem a sua própria reserva, e nenhuma é aberta aqui.
- **Não usa narrador**: os conversores são puros; não chamam Decision 2, modelo de texto ou
  qualquer provedor.
- **Preserva a licença de cada fonte**: os rótulos P1 a P7 vêm de HIS-01; a licença MIT do
  repositório não licencia dados de terceiros (HIS-01 §2.2).

### 1.3 Legalidade e consulta

Os termos e versões foram consultados em 2026-12-18 em HIS-01. HIS-02 repete que uma permissão
anotada não é permissão perpétua: os status "a verificar" de Pop-72, IBGE e RAIS, a licença
individual do IPUMS, os dados de entrada da HMD e os dados privados da Seshat continuam com o
uso restrito de HIS-01 §2. Antes de qualquer uso real de um recurso concreto, a licença, a
edição e a tabela precisam ser confirmadas no ponto de uso; enquanto isso, só metadados,
citação e exemplos sintéticos entram no repositório.

## 2. Períodos e fronteiras

Cada fonte mantém a própria fronteira (BASE-04 §2.4); não existe um corte de período único
para todas as séries. O manifesto guarda em `periods` o id, a base, a cobertura, a referência e a
nota de cada período. Um observação só entra se o seu `periodId` estiver na máscara da variável;
fora disso o conversor recusa com `PERIOD_OUTSIDE_MASK`.

| Fonte | Período no manifesto | Base da fronteira | Regra |
| --- | --- | --- | --- |
| S-01 · inventários | `S-01-1800-1880` | janela de inventários | Bloco de eventos de morte e inventário; não é série anual contínua nem população viva. |
| S-02 · Pop-72 | `S-02-1872-08-01` | data do censo | Pessoa e domicílio observados em 1/8/1872; original e corrigido são edições da mesma amostra. |
| S-03 · IPUMS | `S-03-1960` a `S-03-2010` | data do censo | Seis datas censais; sem 2022 no quadro consultado; 1960 exclui 11 estados do Norte. |
| S-04 · HMD | `S-04-SE-1751-2025`, `S-04-CL-1992-2024`, `S-04-cohort-1751-1934` | série anual ou coorte | Suécia e Chile; Brasil ausente; cobertura desigual. |
| S-05 · Registro Civil | `S-05-occurrence-year` | ano civil de ocorrência | Ocorrência e registro são datas distintas; o registro não move o evento de período. |
| S-06 · PNAD Contínua | `S-06-2022-reference-week` | semana de referência | Pessoas de 14+; módulo não anual contínuo. |
| S-07 · RAIS | `S-07-2024` | ano-base | Vínculo formal, não pessoa; 2023 e 2024 sem interseção declarada. |
| S-08 · MPD | `S-08-years-1-2022` | ano civil | País ou região agregada; cobertura desigual; conferir cabeçalho. |
| S-09 · UCDP | `S-09-ACD-1946-2025`, `S-09-other-1989-2025`, `S-09-BRD-1989-2023` | ano civil | Bases com coberturas iniciais diferentes; Brasil anterior a 1946 fora do universo. |
| S-10 · Seshat | `S-10-polaris-2026`, `S-10-equinox-2020` | release e período da polidade | Intervalo por variável no codebook; sem calendário anual homogêneo. |

Regras comuns:

1. **Ocorrência, registro e enumeração são distintas.** Um evento no limite do período é
   classificado pela data de ocorrência; a data de registro não o desloca. O censo classifica a
   pessoa e o domicílio na data de referência.
2. **Ano sem censo é lacuna ou fora do universo**, nunca zero. Pop-72 é uma fotografia de 1872;
   IPUMS tem seis censos. Se houver interpolação em tarefa futura, o valor é `inferred`, com
   método e incerteza declarados, e não comprova mudança.
3. **Não se projeta taxa de uma época em outra.** O modelo de sub-registro de 2015–2024 não é
   transportado para 1872; PNAD 2022 não preenche 1872 nem 1960.
4. **Cruzamento entre fontes usa a interseção temporal e geográfica declarada.** Sem interseção,
   não há comparação. Deslocar dados para alinhar períodos não é harmonização.
5. **Datas de calendário ou era não são convertidas por suposição.** Onde não houver
   equivalência documentada, a célula é fora do universo.
6. **Mudança de limite geográfico** só tem correspondência com tabela documentada; sem ela, a
   série é quebrada ou a célula é fora do universo (HIS-01 §5.2).

## 3. Deflatores e moedas

HIS-01 não catalogou nenhuma série de preços ou deflator. Por isso o array `deflators` do
manifesto está vazio e **nenhum valor nominal vira poder de compra**. O conversor
`money-deflator@1` (`convertMoney`) só aceita uma transformação quando todas as condições
seguem o contrato:

1. mesma moeda (`currency`); moedas diferentes são recusadas com `INCOMPARABLE_CURRENCY`;
2. um deflator documentado com moeda, base de preços de origem, base de preços de destino, fonte,
   versão e fator racional `numerator/denominator`; sem correspondência a recusa é
   `NO_DEFLATOR`;
3. o valor de origem, a moeda e a base antiga ficam em `origin`; o fator e a versão ficam em
   `deflator`; o passo da transformação fica em `transform`.

O exemplo `ex-deflator-1900` do manifesto é **inventado** (`synthetic: true`) e serve apenas
para testar o formato e a aritmética. Não é deflator real e não pode ser citado como história.
Valores nominais de inventários em libras da época, de remuneração da RAIS ou de PIB do MPD não
se comparam entre sociedades como se fossem reais. Sem deflator documentado, o máximo permitido
é usar a unidade nominal da fonte, registrar moeda e preço de referência e comparar quantidades,
horas, bens ou direitos (BASE-04 §2.6).

## 4. Faixas etárias

O manifesto define dezessete faixas canônicas de cinco anos: `0-4`, `5-9`, `10-14`, `15-19`,
`20-24`, `25-29`, `30-34`, `35-39`, `40-44`, `45-49`, `50-54`, `55-59`, `60-64`, `65-69`,
`70-74`, `75-79` e `80+` (aberta). A idade é calculada na data de referência da fonte, não pela
faixa de apresentação. O conversor `age-band@1` (`canonicalAgeBand`) só aceita uma faixa da
fonte que coincida exatamente com uma faixa canônica; uma faixa como 15–24 quebra a série e é
recusada com `AGE_BAND_BREAK`. Não há redistribuição de pessoas entre faixas nem imputação de
uma faixa ausente.

O corte de idade de cada variável (por exemplo, 14 anos ou mais na PNAD) é um campo próprio da
máscara, separado das faixas de tabulação: uma pessoa fora do corte é fora do universo, não uma
faixa vazia. A harmonização entre censos com cortes diferentes exige a interseção declarada ou
quebra a série; comparar taxas de idades diferentes sem padronização é proibido (BASE-04 §2.3 e
§2.4).

## 5. Trabalho informal e categorias de trabalho

O trabalho não se reduz a vínculo formal. O manifesto define em `workCategories` as categorias
abaixo; cada máscara de variável aponta a sua ou fica com `workCategory: null`.

| Categoria | Unidade | Onde está | Regra |
| --- | --- | --- | --- |
| `formal-bond` | vínculo | S-07, WORK-06 | Contar vínculos, nunca pessoas; uma pessoa pode ter vários vínculos. |
| `formal-remuneration` | moeda nominal por vínculo | S-07, WORK-07 | Nominal; sem deflator, não comparar poder de compra. |
| `occupation-declared` | pessoa | S-02 POP-06, S-03 POP-11 | Ocupação declarada; não é hora nem trabalho não pago. |
| `paid-hours` | pessoa ocupada | S-06, WORK-05 | Horas efetivamente trabalhadas na semana de referência. |
| `informal-work` | pessoa | sem variável direta no catálogo | RAIS exclui informal; não inferir informalidade de vínculos formais. |
| `unpaid-domestic` | pessoa de 14+ | S-06, WORK-01 | Afazeres domésticos; separar realização de horas. |
| `unpaid-care` | pessoa de 14+ | S-06, WORK-02 | Cuidado de pessoas; não somar a afazeres sem regra. |
| `own-consumption` | pessoa de 14+ | S-06, WORK-03 | Produção para o próprio consumo; não é ocupação pela pesquisa. |
| `volunteer` | pessoa de 14+ | S-06, WORK-04 | Trabalho voluntário; cobertura por atividade. |

Consequências para a comparação:

1. **Vínculo, pessoa ocupada e hora** são três séries e três denominadores. A RAIS observa
   estoque de vínculos formais; a PNAD e os censos observam pessoas; a PNAD de 2022 observa
   horas. Não se chama uma delas de trabalho total.
2. **Informalidade não sai da RAIS.** Como não há variável direta de trabalho informal no
   catálogo HIS-01, a célula de informal é fora do universo ou inconclusiva; PNAD e censos
   podem conter ocupação e posição no trabalho a confirmar no catálogo de variáveis.
3. **Cuidado, autoconsumo e trabalho doméstico** exigem o módulo específico e o corte 14+; não
   há série de horas para 1872 ou 1960–2010, e horas sem pergunta são estruturalmente ausentes.
4. **Sem choque documentado** não há resposta causal; a PNAD 2022 é corte transversal. A
   diferença 2023–2024 da RAIS não é mudança sem a interseção exigida por BASE-04.
5. **Não somar trabalho pago e não pago** sem declarar a regra e sem denominador comum.

## 6. Incerteza documental e tipos de falta

Cada máscara de variável tem `evidence` igual a `observation` ou `approximation`, além de
`uncertainty` textual e do denominador em `exposure`. Estimativas HMD, índices do MPD,
sub-registro do IBGE e indicadores derivados de inventários entram como `approximation`; uma
contagem registrada pela fonte entra como `observation`. Aproximação não é observação bruta.

Os dez rótulos de BASE-04 §2.2 são os valores de `absence` no manifesto e na saída do conversor:

| Rótulo no código | Significado | Valor numérico |
| --- | --- | --- |
| `observed` | Valor registrado pela fonte. | Número obrigatório. |
| `observed-zero` | Contagem zero com exposição maior que zero. | Número 0; exposição `> 0` obrigatória. |
| `gap` | Nenhum registro para a unidade ou o agregado (lacuna). | Nulo. |
| `under-registration` | O evento existe, mas falta no registro (sub-registro). | Nulo; modelo ou limites por grupo. |
| `structural-absence` | A fonte não pergunta ou a categoria não existe. | Nulo; motivo de exclusão obrigatório. |
| `incompatible-universe` | Grupo, região ou ano não coberto, ou categoria incompatível. | Nulo; motivo de exclusão obrigatório. |
| `inferred` | Interpolação, resíduo ou modelo, com método e incerteza. | Número obrigatório e rótulo. |
| `censored` | O seguimento termina antes do evento. | Nulo; permanece na exposição. |
| `suppressed` | Agregado oculto por confidencialidade. | Nulo; não preencher. |
| `exposure-zero` | Ninguém em risco. | Nulo; exposição igual a zero; indicador inaplicável. |

Invariantes aplicadas pelo validador e pelo conversor:

- **Ausência nunca vira zero.** `gap`, `under-registration`, `structural-absence`,
  `incompatible-universe`, `censored`, `suppressed` e `exposure-zero` carregam valor nulo; uma
  observação `gap` com valor 0 é recusada com `INCONSISTENT_OBSERVATION`. O leitor
  `numericValue` só aceita número de `observed`, `observed-zero` e `inferred`; para os demais
  devolve `ABSENCE_NOT_VALUE`.
- **Zero observado não é lacuna.** Exige exposição maior que zero; sem exposição, o indicador é
  inaplicável (`exposure-zero`), não zero.
- **Exclusão tem motivo recuperável.** `structural-absence` e `incompatible-universe` exigem
  `exclusionReason` na observação; a máscara também guarda `exclusions` com motivo e
  alternativa. Exemplo: pessoas escravizadas arroladas como bens são categoria incompatível e
  ficam fora do patrimônio, relatadas à parte.
- **Tipo de falta recuperável.** `origin.missingType`, `origin.absence`, `mask.missingTypes` e
  o topo da saída preservam o rótulo; o conversor recusa um tipo não admitido pela máscara com
  `ABSENCE_NOT_ALLOWED`.

## 7. Máscara de observação de cada variável

O catálogo HIS-01 tem 43 variáveis (INV-01 a INV-05 e INV-EX1; POP-01 a POP-19; WORK-01 a
WORK-07; ECON-01 e ECON-02; POL-01 a POL-09). O manifesto tem uma `sourceMasks` para cada uma
das dez fontes e uma `variableMasks` para cada uma das 43 variáveis; o validador exige a
cobertura exata. A máscara efetiva de uma variável é a composição de fonte e variável, com estes
campos:

| Campo | Onde vive | O que fixa |
| --- | --- | --- |
| Fonte, versão e escala | `sourceMasks` | S-01 a S-10, versão catalogada, bloco de vila, nação ou planeta. |
| Direito de uso e redistribuição | `sourceMasks` | Rótulos P1 a P7 de HIS-01 e o que pode entrar no repositório. |
| Períodos | `sourceMasks` | Ids de `periods` que a fonte pode observar. |
| Cobertura, universo e regra | `sourceMasks` | Quem entra, geografia, data de referência e regra de observação. |
| Incerteza e tipos de falta | `sourceMasks` | Texto de incerteza e `missingTypes` permitidos. |
| Exclusões | `sourceMasks` e `variableMasks` | Motivo e alternativa de cada uso excluído. |
| Variável, descrição, unidade, exposição | `variableMasks` | O que é contado uma vez e qual é o denominador. |
| Evidência, categoria de trabalho e idade | `variableMasks` | `observation` ou `approximation`, categoria e corte etário. |
| Regra específica | `variableMasks` | Regra adicional da variável, quando existe. |

A tabela seguinte resume, por fonte, o universo e a regra que valem para todas as suas
variáveis; a coluna "máscaras" aponta o que o manifesto fixa por variável. O manifesto é a
fonte normativa dos campos completos.

| Fonte | Universo e regra de observação | Variáveis | Máscaras |
| --- | --- | --- | --- |
| S-01 | Espólios de falecidos inventariados; bens, dívidas e líquido separados; libras da época sem deflator; seleção documental. | INV-01 a INV-05, INV-EX1 | `unit` espólio/derivado/item; `exposure` espólios elegíveis; INV-EX1 excluído do patrimônio. |
| S-02 | Pessoas, fogos e tabelas de 1872; original e corrigido como edições; presentes, ausentes e transitórios em quadros distintos. | POP-01 a POP-07 | Unidade pessoa ou fogo; exposição do próprio quadro; versão original/corrigida explícita. |
| S-03 | Pessoas, domicílios e unidades domésticas nas seis datas censais; pesos onde existem; 1960 sem Norte. | POP-08 a POP-12 | Unidade pessoa/domicílio; exposição amostrada; disponibilidade por rodada a confirmar. |
| S-04 | Pessoas-ano, óbitos e tábuas da HMD; estimativas CC BY 4.0; dados de entrada P6; Brasil ausente. | POP-13 a POP-15 | Exposição pessoa-ano; métodos de tábua; sem nível brasileiro. |
| S-05 | Eventos vitais por ano de ocorrência; registro separado; sub-registro modelado e aproximado. | POP-16 a POP-19 | Unidade evento e denominador populacional; POP-19 é aproximação. |
| S-06 | Pessoas de 14+; semana de referência; realização e horas separadas; proxy é parte da máscara. | WORK-01 a WORK-05 | Unidade pessoa de 14+ ou pessoa ocupada; exposição por realização/horas. |
| S-07 | Vínculos formais, não pessoas; remuneração nominal; sem informal, cuidado ou desocupação. | WORK-06 e WORK-07 | Unidade vínculo; exposição vínculos; sem deflator. |
| S-08 | PIB por habitante e população por país/região agregada; ordem de grandeza. | ECON-01 e ECON-02 | Unidades declaradas; exposição populacional; aproximação. |
| S-09 | Díades-ano, episódios, eventos e mortes relacionadas a batalha; limiar de 25 mortes. | POL-01 a POL-06 | Unidade díade, ator, conflito, episódio ou evento; limiar só na máscara. |
| S-10 | Polidades-período; famílias de variáveis do codebook congelado; ausente não é zero. | POL-07 a POL-09 | Unidade polidade-período; exposição polidades com valor observado; direitos P2 e P7. |

A aplicação (`observation-mask@1`) recusa, com o original preservado, uma observação cuja fonte,
versão, unidade, período ou tipo de falta divirja da máscara. A saída guarda:

- `origin`: fonte, versão, variável, escala, unidade original, nome original e canônico do
  lugar, período, valor, exposição, direitos de uso, motivo de exclusão e marca sintética;
- `mask`: máscara efetiva completa, inclusive regra, universo, idade, incerteza, direitos e
  exclusões;
- `transforms`: passos `region-alias@1` e `observation-mask@1` com a versão do conversor.

## 8. Conversores versionados e reprodução

Os conversores ficam em `scripts/eval/history-convert.ts`; os registros de versão ficam em
`CONVERTER_VERSIONS` (`scripts/eval/history-model.ts`) e no manifesto. São funções puras, sem
rede, relógio, aleatoriedade ou IA. A mesma entrada, com o mesmo manifesto, produz a mesma
saída e o mesmo rastro de transformação.

| Conversor | Versão | Função | Recusas esperadas |
| --- | --- | --- | --- |
| `region-alias` | 1 | `canonicalPlace` | `UNMAPPED_PLACE` para nome sem alias documentado |
| `age-band` | 1 | `canonicalAgeBand` | `AGE_BAND_BREAK` para faixa que não coincide |
| `money-deflator` | 1 | `convertMoney` | `INCOMPARABLE_CURRENCY`, `NO_DEFLATOR`, `INVALID_MONEY` |
| `observation-mask` | 1 | `applyObservationMask` | `INVALID_OBSERVATION`, `INCONSISTENT_OBSERVATION`, `UNKNOWN_VARIABLE`, `UNKNOWN_SOURCE`, `SOURCE_MISMATCH`, `SOURCE_VERSION_MISMATCH`, `UNIT_MISMATCH`, `PERIOD_OUTSIDE_MASK`, `ABSENCE_NOT_ALLOWED` |
| `partition-manifest` | 1 | `validateHarmonizationManifest`, `partitionGroups` | família, amostra, variável ou partição inconsistente; leitura de reserva selada recusada |

O registro de regiões documenta a correspondência antes do uso. O manifesto traz
`Vale do Ribeira` e `Vale do Ribeira paulista` apontando para a mesma região canônica
`vale-do-ribeira`; sem correspondência, o conversor não agrega em silêncio. `exemplo-vila` e o
par `Vila de Exemplo`/`Vila Exemplo` são nomes inventados para os exemplos.

`numericValue` é o único leitor de valor numérico: devolve sucesso somente para `observed`,
`observed-zero` e `inferred` com valor; para os demais tipos de falta devolve
`ABSENCE_NOT_VALUE`. Assim, converter lacuna em zero exige violar uma recusa explícita.

## 9. Partições, blocos e reservas lacradas

### 9.1 Blocos de escala

As escalas não se misturam em uma mesma partição (BASE-04 §2.1; R12). O manifesto tem três
blocos, cada um com as três partições `calibration`, `validation` e `reserve`; a reserva de cada
bloco é própria e está `sealed: true`. Abrir uma reserva exige a tarefa de validação daquela
escala, depois do congelamento; `partitionGroups` recusa a leitura de qualquer reserva selada.

| Bloco | Escopo | Fontes atribuídas | Reserva |
| --- | --- | --- | --- |
| `village` | Vila e município | S-01 | Lacrada, vazia neste catálogo; aguarda comarca independente. |
| `nation` | Nação, incluindo poder e conflitos nacionais | S-02 a S-10 | Lacrada com HMD, MPD, UCDP e Seshat; não se abre para validar a vila. |
| `planet` | Planeta | nenhuma fonte do catálogo HIS-01 | Lacrada; reservada para a tarefa de escala planetária. |

HIS-05 continua obrigada a conservar lacrados os blocos nacionais e planetários quando validar a
vila; a reserva de uma escala não sustenta a promoção de outra.

### 9.2 Grupos e atribuições

Cada grupo é uma família de histórias correlacionadas: mesma fonte/amostra, mesma região
canônica, mesmo período, edições e derivados juntos. O manifesto registra grupos que cobrem
todas as 43 variáveis do catálogo, cada uma em um único grupo. A tabela é a proposta inicial
antes de qualquer ajuste; não é resultado de calibração.

| Grupo | Fontes e variáveis | Bloco e partição | Observação |
| --- | --- | --- | --- |
| `village-inventarios-iguape-xiririca` | S-01; INV-01 a INV-05 e INV-EX1 | vila, calibração | INV-03, INV-04 e INV-05 são derivados do mesmo espólio; Iguape, Xiririca e Vale do Ribeira ficam no mesmo conjunto. |
| `nation-pop72` | S-02; POP-01 a POP-07 | nação, calibração | Edições `original` e `corrigido` da mesma amostra; não podem ser separadas. |
| `nation-pnad-2022` | S-06; WORK-01 a WORK-05 | nação, calibração | Módulo de 2022 inteiro; realização e horas separadas pela máscara. |
| `nation-rais-2024` | S-07; WORK-06 e WORK-07 | nação, calibração | Vínculos formais e remuneração nominal no mesmo conjunto. |
| `nation-ipums-1960-2010` | S-03; POP-08 a POP-12 | nação, validação | Seis rodadas da mesma amostra licenciada; 1960 sem o Norte. |
| `nation-registro-civil` | S-05; POP-16 a POP-19 | nação, validação | Eventos vitais e estimativa de sub-registro derivada no mesmo conjunto. |
| `nation-hmd` | S-04; POP-13 a POP-15 | nação, reserva lacrada | Referência de método estrangeira; sem Brasil. |
| `nation-mpd-2023` | S-08; ECON-01 e ECON-02 | nação, reserva lacrada | Ordem de grandeza agregada; não identifica vila nem distribuição. |
| `nation-ucdp-26-1` | S-09; POL-01 a POL-06 | nação, reserva lacrada | Poder e conflitos nacionais; limiar de 25 mortes não é regra da vila; coerção e escravidão exigem reserva própria. |
| `nation-seshat` | S-10; POL-07 a POL-09 | nação, reserva lacrada | Releases Polaris-2026 e Equinox-2020 no mesmo conjunto; dados privados P7 não entram. |

Invariantes verificadas por `validateHarmonizationManifest`:

1. **Família correlacionada** (`family`) aparece em um único bloco e partição.
2. **Amostra** (`sample`) fica em um único grupo, bloco e partição; edições e derivados da mesma
   amostra não atravessam partições.
3. **Variável** aparece em exatamente um grupo; todas as 43 variáveis e as dez fontes estão
   cobertas; derivados estão no mesmo grupo dos seus objetos.
4. **Fonte de outro bloco** é recusada: uma fonte de vila não entra em grupo nacional, nem uma
   fonte nacional em grupo de vila ou planeta.
5. **Partição reservada** existe em cada bloco e está selada; partições de calibração e
   validação não ficam seladas.
6. **Exemplos** do manifesto precisam ser sintéticos e válidos na aplicação da máscara.
7. **Nenhuma conclusão ativa**: o protocolo exige `activeRules: false` e `calibration:
   "not-run"`.

Um vazamento é sinal de bloqueio (`Sinal de bloqueio — Vazamento entre lotes ou denominador
incompatível`): a retomada refaz as partições antes de treinar, repete o caso afetado e anexa a
evidência. Contaminação de reserva segue BASE-04 §4.4: o bloco afetado vira desenvolvimento e
exige nova amostra independente.

## 10. Exemplos sintéticos e como repetir

O manifesto traz exemplos marcados `synthetic: true`:

- `ex-deflator-1900`: deflator inventado, fator 3/2, só para testar o formato monetário;
- `ex-money-libras`, `ex-money-rais` e `ex-money-sintetico`: valores fictícios em moedas e bases
  distintas, para provar que moedas incomparáveis são recusadas e que uma conversão documentada
  preserva a origem;
- `ex-gap`: lacuna em POP-05 com valor nulo;
- `ex-zero`: zero observado em POP-16 com exposição 1.200 (fictícia);
- `ex-incompatible`: categoria INV-EX1 incompatível, com motivo de exclusão.

Para repetir localmente, sem rede, chave ou relógio:

```bash
npx vitest run scripts/eval/history-harmonization.test.ts
```

Os testes cobrem o manifesto publicado, moedas incomparáveis, deflator documentado, dois nomes
da mesma região, região sem alias, lacuna contra zero, zero forjado em lacuna, leitura numérica
de lacuna, motivo de exclusão, repetição da máscara, faixa etária exata e quebrada, vazamento de
família entre escalas, edição de amostra em outra partição e reserva selada.

## 11. Evidência dos critérios de aceite

| Critério | Evidência |
| --- | --- |
| Cada transformação é reproduzível e conserva a origem | `scripts/eval/history-convert.ts` retorna `origin` e `transform` em região, idade, moeda e máscara; falhas devolvem `original`; o teste "given the same observation when masking it twice" compara as duas saídas; §8 lista versões e recusas. |
| Histórias correlacionadas ficam na mesma partição e a reserva permanece fechada | Grupos `nation-pop72` e `nation-ipums-1960-2010` agrupam edições/rodadas; §9.2 invariantes 1, 2 e 5; `partitionGroups` recusa reserva; teste "given the published manifest when reading a partition" verifica a recusa. |
| Nenhuma família vaza entre partições | `validateHarmonizationManifest` recusa família em mais de uma partição/bloco, amostra em mais de um grupo, variável repetida e fonte de outra escala; testes de vazamento de família entre escalas e de edição Pop-72 em outra partição. |
| Origem, unidade, exposição, direito de uso, tipo de falta e motivo de exclusão são recuperáveis | Saída da máscara (`origin`, `mask`, `transforms`) e manifesto §6/§7; teste de lacuna contra zero confere fonte, versão, unidade, exposição, direitos e `missingType`; teste de categoria incompatível confere `exclusionReason` e `mask.exclusions`. |
| Períodos, deflatores, faixas etárias, trabalho informal e incerteza documental definidos | §2 a §6 e campos `periods`, `deflators`, `ageBands`, `workCategories`, `evidence` e `uncertainty` do manifesto. |
| Máscara de observação para cada variável e tipos de falta diferenciados | §6 e §7; 43 máscaras de variável e dez máscaras de fonte validadas contra `HISTORY_VARIABLES`; tipos de falta com invariantes de valor e exposição. |
| Blocos próprios para vila, poder e conflitos nacionais e planeta | §9.1 e `blocks` do manifesto: três blocos, cada um com reserva selada; o teste do manifesto confere os três `sealed: true`. |
| Derivados e edições da mesma amostra no mesmo conjunto | Grupos `village-inventarios-iguape-xiririca`, `nation-pop72`, `nation-ipums-1960-2010` e `nation-seshat`; invariantes 2 e 3 de §9.2; validador recusa amostra em mais de um grupo. |
| Conclusões fora das regras ativas até proposta separada de calibração | `activeRules: false`, `calibration: "not-run"` no manifesto; §1.2; nenhuma regra, formato de sessão, campanha ou artefato de `eval/` foi alterado. |

## 12. Decisões locais

As ambiguidades foram resolvidas pela opção mais simples que respeita HIS-01, BASE-04 e as
regras do projeto:

1. **Faixas canônicas de cinco anos** até `80+`: qualquer corte diferente quebra a série; não há
   repartição de pessoas nem imputação.
2. **Sem deflator real**: `deflators` vazio; o único deflator é sintético e exemplar.
3. **Moeda incomparável é recusa**, não aproximação; o valor nominal e a origem ficam visíveis.
4. **Alias de região explícito**: `Vale do Ribeira` e `Vale do Ribeira paulista` viram
   `vale-do-ribeira`; nome desconhecido é recusado em vez de agregado.
5. **Partição inicial** dos grupos de fonte: vila fica com S-01 na calibração e sem validação ou
   reserva preenchidas; nação usa S-02, S-06 e S-07 na calibração, S-03 e S-05 na validação e
   S-04, S-08, S-09 e S-10 na reserva lacrada; planeta fica vazio e lacrado. Nenhum resultado
   foi observado; HIS-04 congela o manifesto antes do ajuste e qualquer mudança vira nota
   datada.
6. **Tipos de falta**: `observed-zero` exige exposição maior que zero; `structural-absence` e
   `incompatible-universe` exigem motivo de exclusão; a lista `missingTypes` de cada fonte é
   aplicada pelo conversor.
7. **Direitos e versões**: os status "a verificar" de HIS-01 permanecem; nenhum recurso real foi
   baixado, então nenhuma permissão nova é afirmada.

## 13. Limites, riscos e reversão

- **Metadados, não dados.** O manifesto não contém microdados, tabelas restritas nem agregados
  de fonte real. Os únicos números são sintéticos e servem para testar formato e recusas.
- **Licenças e versões datadas.** Termos de Pop-72, IBGE e RAIS continuam pendentes; versões de
  IPUMS, HMD, UCDP e Seshat ficam a fixar no ponto de uso. Sem confirmação, só ponteiro,
  citação e exemplo sintético.
- **Partição é uma proposta, não um resultado.** A atribuição de grupos por fonte/época não
  consultou a vila nem qualquer resultado. Se um grupo real se revelar insuficiente, a correção
  é uma nova versão do manifesto com nota datada, não uma reescrita silenciosa.
- **Cobertura histórica incompleta.** Vila sem validação/reserva própria, planeta sem fonte
  catalogada e trabalho informal sem variável direta permanecem em aberto e não são
  transformados em zero nem em parecer.
- **Sem conclusão empírica.** Nada aqui sustenta uma hipótese de BASE-04; a calibração e a
  validação pertencem a HIS-04 e HIS-05.
- **Reversão.** Reverter o PR remove os scripts `history-model.ts`, `history-contract.ts`,
  `history-checks.ts`, `history-convert.ts`, `history-validate.ts` e
  `history-harmonization.test.ts`, o manifesto `eval/history/harmonization.json` e os links
  acrescentados em `docs/engineering/historical-harmonization.md`, `eval/history/README.md`,
  `docs/evaluation/2026-12-18-historical-harmonization.md`, `docs/README.md`,
  `docs/planning/build-log.md`, `docs/engineering/test-backlog.md`, ADR 0033 e ROADMAP. Nenhuma
  regra, formato de sessão, campanha, dado real ou artefato de avaliação é restaurado, porque
  nenhum foi alterado.

## 14. Referências

- [Fontes históricas, licenças e lacunas](<historical-sources.md>) (HIS-01, 2026-12-18).
- [Hipóteses históricas e controles de comparação](<historical-validation.md>) (BASE-04,
  2026-12-18).
- [Manifesto executável](<../../eval/history/harmonization.json>) e
  [exemplos sintéticos](<../../eval/history/README.md>).
- [Relatório de validação sintética](<../evaluation/2026-12-18-historical-harmonization.md>).
- [Produto](<../product.md>), [direção da vila](<../planning/village-vision.md>),
  [ADR 0033](<../architecture/adr/0033-village-and-world.md>) e
  [ROADMAP](<../../ROADMAP.md>).
- [Pesquisa incorporada](<../planning/research-findings.md>) e R12 do
  [estudo](<../studies/AI-Fantasy-Pesquisa.md#r12--o-que-a-história-consegue-testar>).
- [Conversores](<../../scripts/eval/history-convert.ts>),
  [modelo](<../../scripts/eval/history-model.ts>),
  [validação](<../../scripts/eval/history-validate.ts>) e
  [testes](<../../scripts/eval/history-harmonization.test.ts>).
