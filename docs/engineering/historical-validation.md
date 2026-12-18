# Hipóteses históricas e controles de comparação

> **BASE-04 · 2026-12-18.** Pré-registro das hipóteses e dos controles para comparar a vila com
> registros humanos. O contrato observável está em [contrato da vila](<../architecture/village.md>);
> a referência reproduzível, em [linha de base da vila](<village-baseline.md>); a avaliação do
> produto, em [avaliação](<evaluation.md>). Este documento não mede a vila, não calibra parâmetros
> nem altera regras: fixa unidades, janelas, denominadores, referências simples, comparações fora
> do ajuste, explicações rivais e critérios de inconclusão. A rubrica humana permanece pendente.

R04, R09, R10, R12 e R15 remetem às seções do [estudo da pesquisa](<../studies/AI-Fantasy-Pesquisa.md>).
As fontes citadas como candidatas vêm de R12; versão, licença, uso permitido e lacunas estão no
catálogo de [fontes históricas](<historical-sources.md>) (HIS-01, 2026-12-18). Nenhuma delas é
dada como disponível por estar citada aqui.

## 1. Escopo, autoridade e preservação

### 1.1 O que este documento fixa

O documento fixa, **antes de qualquer resultado da vila ser observado**:

1. **Hipóteses** sobre trabalho, riqueza, moradia, população e tecnologia, com o padrão que a
   simulação e os registros deveriam exibir.
2. **População exposta, janela, unidade, denominador e regra de observação** de cada padrão.
3. **Referência simples e comparação fora do ajuste** de cada hipótese: o que se espera sem o
   mecanismo e onde a previsão será confrontada depois do congelamento.
4. **Pelo menos duas explicações compatíveis** com cada padrão e a medida que as separa.
5. **Ausências, lacunas, vieses, períodos, preços e choques**: como cada um entra ou não entra
   na observação.
6. **Critérios de inconclusão** e os desfechos que enfraquecem cada hipótese.

O pré-registro vale para o que **poderá ser medido** quando a vila e os registros históricos
estiverem disponíveis. Não antecipa resultados, não inventa faixas e não converte a futura
comparação em parâmetro.

### 1.2 O que não faz e o que preserva

- **Não implementa** regras, formatos, máscaras, scripts ou interfaces. A coleta e a harmonização
  das fontes pertencem a HIS-01 e HIS-02; as réplicas, a HIS-03; o ajuste, a HIS-04; a reserva, a
  HIS-05. O ensaio de vilas gêmeas pertence a VIL-06.
- **Não decide** licença, versão, redistribuição nem acesso a dados: isso pertence a HIS-01, que
  cataloga cada fonte e registra o uso permitido. Nenhum microdado pessoal é copiado aqui.
- **Não altera** as regras D-09 a D-21 da modalidade de conversa, os formatos versionados, os
  artefatos de `eval/` (cenas, ouro, coortes), os relatórios de 17/12/2026 nem a rubrica humana.
- **Mantém as conclusões fora das regras ativas** até uma proposta separada de calibração (PES-01
  e R12); nenhum número deste documento vira parâmetro.
- **Não usa narrador** na comparação: a leitura por observador e o relato ficam fora do estado e
  da análise; a comparação histórica trabalha com fatos, agenda, sorteios e recibos, sem
  Decision 2 nem modelo de texto (R15; village §6).
- **Preserva as campanhas publicadas** e a fronteira entre conversa e vila descrita em
  [village.md](<../architecture/village.md>); nenhuma campanha é migrada ou reinterpretada.
- **Delimita a mudança** ao contrato observável e aos controles da referência; o simulador que já
  existe e os artefatos da rodada anterior ficam intactos.

### 1.3 Relação com as tarefas

- **HIS-01** ficou disponível com BASE-04 e catalogou séries demográficas, econômicas, políticas e
  de tempo de trabalho em [fontes históricas](<historical-sources.md>) (2026-12-18), com versões,
  licenças, unidades, denominações, lacunas e populações omitidas.
- **HIS-02, HIS-03, HIS-04 e HIS-05** seguem na cadeia de dependências. Este documento não
  harmoniza dados, não constrói réplicas, não calibra e não abre reserva.
- **VIL-06** continua dependendo também de VIL-05; o desenho de E2 e a comparação de vilas gêmeas
  não são executados aqui.
- **HIS-05** fará a comparação fora do ajuste; **HIS-04** fixará pesos e diferenças substantivas
  antes da reserva, conforme R12. BASE-04 fixa a regra para não escolhê-los depois de ver a
  reserva.

### 1.4 Vocabulário operacional

| Termo | Significado neste documento |
| --- | --- |
| **Padrão** | O que a hipótese afirma sobre a distribuição ou a relação observada. |
| **População exposta** | Quem pode gerar cada estatística, no universo da fonte, com a exclusão declarada. |
| **Unidade** | O que é contado uma vez: pessoa, pessoa-ano, domicílio, espólio, vínculo, par de fundações, lote ou transação. |
| **Janela** | O período, com a fronteira da fonte, em que unidade e denominador valem; não é data de calendário idêntica entre vila e história. |
| **Regra de observação** | A máscara que transforma eventos completos da simulação no que a fonte histórica poderia registrar. |
| **Referência simples** | Previsão mínima sem o mecanismo em teste: taxa constante, ausência da técnica, população fechada, líquido igual ao bruto, posição persistente ou identidade de balanço. |
| **Fora do ajuste** | Bloco de reserva ou contraste independente não usado para escolher parâmetros, hipóteses, pesos ou versões; só é aberto uma vez, depois do congelamento. |
| **Reserva** | A parte dos dados históricos e das fundações que não foi vista no ajuste nem na validação. |

## 2. Regras comuns de observação

### 2.1 Separação de dados e unidades independentes

Cada confronto usa três objetos distintos, que nunca se substituem:

| Objeto | O que contém | Quem pode usá-lo | Proibido |
| --- | --- | --- | --- |
| **História direta** | Estado, eventos, sorteios e recibos completos de um ramo simulado. | Motor, inspetor e execução de HIS/VIL. | Tratá-la como registro histórico ou como reserva. |
| **Observação mascarada** | A projeção do ramo pelos filtros da fonte: quem entra, quando é observado, o que a fonte pergunta. | HIS-02 a HIS-05 e VIL-06. | Escolher parâmetro ou relato a partir de campo que a máscara esconde. |
| **Registro histórico** | A série documental, com versão, unidade, cobertura e licença, já harmônica. | HIS-01, HIS-02 e a reserva de HIS-05. | Misturar sociedades, escalas, anos ou derivados da mesma amostra em partições diferentes. |

A simulação projetada e a série histórica só são comparáveis na mesma unidade, janela e máscara.
Reproduzir no arquivo da simulação o processo de observação da fonte é parte do controle
(R12; [comparações com a Terra](<../planning/research-findings.md#comparações-com-a-terra>)):
uma série de empregos formais conta vínculos, uma amostra domiciliar conta lares e um inventário
exclui quem não deixou bens.

**Partições.** O ajuste, a validação e a reserva são separados por **história inteira**, incluindo
descendentes e ramificações, por **fundação** ou por **bloco independente de choques**. Não são
unidades independentes: linhas do arquivo, anos da mesma fundação, moradores da mesma vila,
sementes da mesma realização, derivados e edições da mesma amostra, ou resultados do mesmo
choque em séries diferentes. Regiões e tempos distintos formam blocos distintos; famílias de
histórias correlacionadas ficam no mesmo bloco; a reserva de escala superior fica lacrada até sua
própria validação (HIS-02 e R12). Histórias reconstruídas formam amostra de avaliação de
reconstrução, fora do treino e da validação direta.

**Escala.** Uma série nacional agregada não identifica um mecanismo de vila nem uma motivação
privada (R12). Fontes nacionais, como Maddison ou a comparação estrangeira de HMD, servem para
ordem de grandeza, cálculo e plausibilidade; os blocos de vila, nação e planeta permanecem
separados e não se misturam em uma mesma partição (HIS-02). Comparar um padrão de vila com uma
série nacional exige declarar o nível e não transfere o nível histórico para a vila.

**Perda e registros.** Para a estatística $k$ do bloco $b$, a previsão $\hat m_{bk}$ (média das
realizações diretas depois da máscara) é confrontada com a faixa documental $[l_{bk}, u_{bk}]$.
A perda adotada é a de R12, sem mudar a fórmula:

$$
L(\theta)=\sum_{b,k} w_{bk}\left(\frac{\max(l_{bk}-\hat m_{bk},\,0,\,\hat m_{bk}-u_{bk})}{d_{bk}}\right)^2 .
$$

$w_{bk}\ge0$, com soma 1, e $d_{bk}>0$ são fixados antes do ajuste (HIS-04) e não mudam depois de
ver a reserva. A mesma convenção de perda vale para todos os perfis; células sem cobertura saem
com registro explícito, não com perda zero. A perda não soma renda, mortalidade, cuidado e
coerção em um único placar que absolva um deles: cada parcela e cada grupo são publicados
separadamente. Dois mecanismos com perda zero podem ser incompatíveis; a conclusão é de
compatibilidade, não de identificação do mecanismo. Se a referência simples já tem perda zero,
ela é mantida (D-43).

| Confronto | Dados | Uso | Não é |
| --- | --- | --- | --- |
| **Ajuste** | Bloco de calibração e sementes do ajuste. | Fixar parâmetros, pesos e diferenças substantivas. | Conclusão confirmatória. |
| **Validação** | Bloco separado, ainda fora da reserva. | Escolher entre candidatos e revelar quase-ótimos. | Reserva reaberta para nova escolha. |
| **Fora do ajuste** | Reserva selada ou contraste independente pré-registrado. | Confirmar ou enfraquecer a previsão uma única vez. | Fonte para ajustar o perfil ou relaxar máscara. |
| **Contraste discriminante** | Pares de mundos que variam só o mecanismo em teste. | Separar explicações compatíveis. | Validação histórica por si só. |
| **A/A** | Mesmas entradas, regras e sementes repetidas. | Verificar determinismo e ausência de divergência. | Efeito de intervenção. |

### 2.2 Máscara documental e tipos de ausência

A **máscara documental** declara, para cada estatística: universo, corte de idade, data de
referência, unidade de coleta, pergunta, categorias, cobertura geográfica, regra de agregação,
critério de inclusão ou seleção, motivo de omissão e vínculo de versões. Ela é aplicada à
história direta antes de qualquer comparação. Uma variável que a fonte não pergunta não é
estimada por outra: a célula é **estruturalmente ausente** ou **fora do universo**.

| Rótulo | Quando se aplica | Uso na comparação |
| --- | --- | --- |
| **Observado** | Valor registrado, inclusive zero quando há exposição. | Entra como está. |
| **Zero observado** | Contagem zero com exposição maior que zero. | Entra como zero; não se confunde com ausência. |
| **Ausente ou lacuna** | Nenhum registro para a unidade ou o agregado. | Não entra como zero; exige limites ou declaração. |
| **Inferido** | Cobertura, resíduo, interpolação ou modelo. | Recebe rótulo e incerteza; não é observação bruta. |
| **Sub-registro** | O evento existe, mas falta no registro. | Modelo de cobertura ou limites por grupo. |
| **Censurado** | O seguimento termina antes do evento. | Método de duração; permanece na exposição. |
| **Estruturalmente ausente** | A fonte não pergunta, ou a categoria não existe. | Fora do universo; não é zero nem lacuna. |
| **Fora do universo** | Grupo, região ou ano não coberto. | Sem comparação; registrar exclusão e alternativa. |
| **Suprimido** | Agregado oculto por confidencialidade. | Desconhecido com limites; não preencher. |
| **Exposição zero** | Ninguém em risco. | Indicador inaplicável, não zero. |

O caso de Beheim et al. e Whitehouse et al. (R12) mostra a consequência: converter códigos
ausentes em zero levou a uma retratação. Por isso **ausência nunca vira zero**, e uma série
publicada sob mais de uma codificação é confrontada com todas as codificações, sem escolher a
que fecha a explicação.

### 2.3 Unidade, denominador e referência simples

Sem indicação contrária na hipótese, uma taxa é o numerador dividido pela exposição; somam-se
numeradores e exposições antes de dividir, nunca se faz média de razões. A comparação entre
populações de composição diferente padroniza por idade e sexo, ou compara dentro de cada grupo.
Categorias com exposição zero são inaplicáveis; categorias com ausência são lacuna.

A **referência simples** é fixada com a hipótese, no mesmo bloco e com a mesma máscara, e não é
reestimada depois de ver a reserva. Ela é uma previsão sem o mecanismo em teste: taxa constante
por idade e sexo, ausência do braço de oferta, população fechada, líquido igual ao bruto,
titular igual a usuário, posição persistente entre gerações ou identidade de balanço. Se a
referência simples já tem perda zero, não há evidência de ganho para um mecanismo mais complexo
(D-43 e R12).

### 2.4 Períodos com fronteiras distintas

Cada fonte tem sua própria fronteira temporal. Não existe um corte único de período para todas as
séries; alinhar datas por conveniência introduz erro antes do ajuste (R12). A ordem dos eventos
da vila é a das fases e ondas do contrato (village §3.4; R04); a janela histórica classifica o
fato pela data de ocorrência sem reordenar o que o motor já fechou.

| Fronteira | Exemplo documentado em R12 | Regra |
| --- | --- | --- |
| **Data do censo** | Censo de 1872 (Pop-72); amostras de 1960–2010 (IPUMS); datas de referência de cada rodada. | A pessoa e o domicílio são observados na data de referência; não se atribui ao censo um evento ocorrido antes ou depois dela. |
| **Ano civil de ocorrência** | HMD com Suécia desde 1751 e Chile desde 1992; Registro Civil/IBGE com modelo de sub-registro desde 2015. | Conta-se pela data de ocorrência; a data de registro é campo distinto. A cobertura varia por ano, região e idade. |
| **Janela de inventários** | Inventários de Iguape e Xiririca de 1800–1880. | Bloco de eventos de morte e inventário, não série anual contínua; seleção e moeda da época. |
| **Regime e oferta técnica** | E2/VIL-06: oferta no ano 10 simulado, janela primária 11–15, acompanhamento de 50 anos. | É o tempo da campanha na modalidade vila, não uma data histórica; a comparação usa estágio e janela, não o mesmo calendário (HIS-05). |
| **Choque** | Pré e pós definidos pela ocorrência do choque em HIS-01/HIS-03. | A exposição é declarada por série e por unidade; ver §2.7. |

Quando duas fontes têm fronteiras diferentes, o cruzamento usa a **interseção temporal e
geográfica declarada**, a padronização por idade e a sensibilidade a deslocamentos de fronteira.
Sem interseção, não há comparação. Não se desloca dado para alinhar períodos, e um **ano sem
censo** é lacuna, não zero: interpolação, se usada, é inferida, com método e incerteza
declarados. Um evento no limite do período é classificado pela data de ocorrência e a regra fica
registrada em HIS-02; a data de registro não o move.

Mudança de calendário ou de era usa o calendário civil da campanha e o da fonte, sem remapear
fatos já registrados (village §3.4) nem converter anos históricos por suposição. A tabela de
equivalência e sua vigência ficam em HIS-02; onde não houver equivalência documentada, a célula é
fora do universo. A idade é calculada na data de referência, não pela faixa de apresentação; um
corte etário diferente entre fontes quebra a série e é harmonizado antes da comparação.

### 2.5 Lacunas, vieses e limites de identificação

As lacunas e os vieses abaixo recebem tratamento explícito em cada hipótese e em HIS-02:

- **Cobertura:** ano sem censo, região omitida ou limite geográfico alterado, série restrita ou
  sub-representada. Tratamento: marcar a cobertura, restringir a comparação ao universo comum,
  usar limites quando o denominador faltar e registrar a alternativa. O limite geográfico só é
  harmonizado com tabela de correspondência documentada; agregar unidades remotas em silêncio não
  é harmonização.
- **Seleção:** inventários que só incluem falecidos com bens, amostras que excluem moradores
  temporários, pessoas sem terra ou sem título, mulheres ausentes da titularidade. Tratamento:
  aplicar a mesma regra de inclusão à simulação antes de comparar; publicar o universo; estimar
  limites para os excluídos; não concluir sobre a população inteira a partir de uma amostra
  selecionada. O IPUMS, por exemplo, exclui 11 unidades na amostra de 1960 (R12); a exclusão é
  registrada, não preenchida.
- **Medida:** renda bruta contra líquida, vínculo contra pessoa, horas contra ocupação declarada,
  idade acumulada em heaping, cuidado combinado com afazeres domésticos, patrimônio com dívida
  omitida. Tratamento: separar as definições, usar a unidade da fonte e declarar a conversão; não
  substituir horas por ocupação, nem líquido por bruto. Inventários históricos que registraram
  pessoas escravizadas como propriedade têm a categoria incompatível: pessoas não são ativos, a
  categoria é excluída do patrimônio e reportada à parte (R12).
- **Classificação:** categorias de ocupação, parentesco, tenência ou arranjo que mudam entre
  rodadas e países. Tratamento: harmonizar só com tabela documentada; sem tabela, quebrar a série;
  não presumir que o mesmo rótulo significa a mesma coisa.
- **Registro:** data de registro diferente da data de ocorrência, sub-registro, mortes fora do
  domicílio, emigração não observada, devedores que não declaram dívida. Tratamento: modelo de
  cobertura, limites por grupo, separação entre ocorrência e registro; nunca converter ausência
  em zero.
- **Identificação parcial:** quando a falta é seletiva, começar por limites. R12 dá o exemplo de
  100 lares, 60 observados e 18 endividados entre eles: no total, a fração fica entre 18% e 58%
  se os 40 ausentes forem todos solventes ou todos devedores. Sem denominador, o intervalo é
  revisto antes de qualquer conclusão.
- **Motivação privada:** uma única série agregada não identifica motivo, intenção ou percepção
  individual (R12). Uma hipótese que exija motivo privado não é testada por uma série agregada; o
  máximo que se diz é que o padrão agregado é compatível com o mecanismo. No simulador, motivo e
  conhecimento se observam na perspectiva autorizada (village §5 e §6), não no total.
- **Censura e atrito:** quem morre, sai ou chega depois do corte continua no denominador da oferta
  quando a análise é por oferta; quem é censurado antes do evento permanece exposto até o corte.
  Tratar a saída como resultado é viés; não removê-la do denominador é obrigatório.
- **Ausência de evidência:** falta de cobertura, de fonte ou de exposição não é prova de
  inexistência do efeito (§4). Um resultado negativo só é conclusão quando a cobertura e a
  potência o sustentam.

### 2.6 Sociedade sem registro de preços

**Preço é observável da fonte, não requisito do motor.** Uma sociedade sem registro de preços não
é uma sociedade com preço zero, e uma sociedade sem preços não deixa de ter trabalho, patrimônio,
moradia, população ou técnica.

1. **Não imputar preço nem deflator.** Não se converte pagamento em espécie em moeda, não se usa o
   preço de outra sociedade e não se cria índice de preços para preencher a lacuna. Quando uma
   série monetária é usada, HIS-02 registra moeda, preço de referência, deflator e versão.
2. **Usar o observável que existe.** Trabalho se mede por horas, vínculos, ocupação ou dias;
   riqueza, por bens, estoques, direitos, dívidas e patrimônio bruto/líquido; moradia, por
   tenência, coabitação, tamanho, crowding e direitos; tecnologia, por oferta, adoção, produção por
   hora, horas de trabalho e lazer. Preço, renda monetária e aluguel imputado só entram onde a
   fonte os registra.
3. **Sem troca, não há preço realizado.** Quando nenhuma troca se fecha, o preço observado é
   ausente, não zero (R10). A ausência de transação é resultado econômico, não valor zero.
4. **Preço é fora do universo naquela célula.** Uma hipótese que dependa de preço — por exemplo,
   o repasse do ganho por preços em H-T2 — declara o canal de preço não testável naquela
   sociedade; não o trata como refutado nem como sustentado por outro observável.
5. **Comparação só na célula com preço.** Se uma fonte tem preços para um período ou lugar e não
   para outro, cada célula fica no seu próprio universo; não se completa a célula vazia com a
   série vizinha.
6. **Moeda e poder de compra.** Séries monetárias são confrontadas em sua unidade, com o deflator
   e o preço de referência da fonte; valores nominais não se comparam entre sociedades como se
   fossem reais. Sem deflator documentado, a série monetária não vira poder de compra.

### 2.7 Choque observado só em uma série

Um choque (pragas, guerras, quebras de safra, mudanças legais, eventos climáticos) pode aparecer
em uma série e não em outra, seja porque não atingiu a outra, seja porque a outra não o registra.
O tratamento distingue exposição zero de exposição desconhecida.

1. **Registrar o choque onde ele é observado:** data de ocorrência, unidade afetada, intensidade e
   fonte. Nas demais séries, a exposição é **não observada**, não zero.
2. **Usar a série que observa o choque** para os desfechos que ela mede: janela pré/pós fixada
   antes de ver o desfecho, primeira divergência registrada e grupo não afetado quando existir.
   A série que não registra o choque não serve de controle para um desfecho que ela não mede.
3. **Não somar séries como se fossem evidência independente.** Se duas séries observam o mesmo
   choque, ele é um único bloco; várias medidas do mesmo choque não multiplicam o número de
   casos independentes (R09 e R12).
4. **Não calibrar em uma série com o choque observado em outra.** O choque não vira parâmetro de
   outra série nem preenche desfecho não observado. Se a hipótese exige desfecho só medido na
   série sem registro do choque, o resultado é parcial ou inconclusivo (§4).
5. **No simulador, o choque entra pela mesma chave causal nos mundos pareados** e todas as
   consequências são registradas; a projeção histórica continua mostrando só a série que a fonte
   mostraria. Simulação não preenche o desfecho histórico não observado.
6. **Um choque observado em uma só série não refuta nem confirma hipóteses sobre as demais
   séries.** Pode sustentar apenas a parte observada; o restante fica expressamente em aberto.

### 2.8 Procedência, fontes e licenças

HIS-01 conferiu versão, licença, direito de redistribuição e termos de uso de cada fonte no
catálogo de [fontes históricas](<historical-sources.md>) (2026-12-18); o uso concreto continua
dependendo da confirmação registrada lá e, quando pendente, só exemplos sintéticos. As fontes
candidatas abaixo são pistas de R12, não permissões:

- **Maddison Project Database 2023** (renda agregada; ordem de grandeza; não determina
  concentração, tecnologia ou jornada de vila).
- **Human Mortality Database** (Suécia desde 1751; Chile desde 1992; Brasil ausente; referência de
  cálculo, não de nível).
- **IPUMS International**, amostras brasileiras de 1960–2010 (uso acadêmico, licença individual,
  sem redistribuição nem uso comercial ordinário; excluir do repositório e de treino sem
  autorização).
- **Pop-72** (censo de 1872; 1.440 paróquias em 21 províncias; comparar quadros originais e
  corrigidos; não inferir trajetórias de uma fotografia).
- **IBGE**, Registro Civil com modelo de sub-registro desde 2015 e PNAD Contínua 2022 (outras
  formas de trabalho, 14+).
- **MTE, RAIS 2024** (estoque de vínculos formais e remuneração; uma pessoa pode ter vários
  vínculos).
- **Seshat** e outras bases de instituições: termos reabertos antes do uso; códigos ausentes não
  viram zero.
- **Acervos regionais** (inventários, registros paroquiais, séries locais) catalogados em
  [fontes históricas](<historical-sources.md>); nenhum microdado pessoal entra no repositório.

Licença de documentação não concede direito a dados. Fonte que saiu do ar ou cuja revisão se move
— como a LifeSim, indisponível em 2026-12-18, e as revisões móveis de código aberto apontadas na
[revisão independente](<../planning/research-audit-2026-12-18.md>) — é registrada com a data e a
lacuna, não tratada como versão estável. Publicação de resultado histórico deve respeitar
termos de uso, anonimização e citação; nenhum dado pessoal ou segredo entra em relatório.

## 3. Matriz de hipóteses

A matriz tem dez hipóteses, duas por domínio. A tabela-resumo seguinte contém população exposta,
janela, unidade/denominador, regra de observação, referência simples e fora do ajuste; as fichas
§3.1 a §3.10 completam cada linha com explicações compatíveis, medidas que as separam, lacunas e
desfechos que enfraquecem.

| ID | Domínio | Padrão | População exposta | Janela | Unidade e denominador | Regra de observação | Referência simples | Fora do ajuste |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **H-W1** | Trabalho | Vínculo formal, pessoa ocupada e horas não medem o mesmo trabalho. | Pessoas na idade de trabalho da fonte. | 1872, 1960–2010, 2022, 2024; interseção declarada. | Vínculo, pessoa, hora; pessoas expostas e ocupadas. | Vínculos, pessoas e horas separados pela máscara. | Taxa constante por idade/sexo; um vínculo = uma pessoa. | Região/ano reservado; ramo independente com a mesma máscara. |
| **H-W2** | Trabalho | Trabalho pago e não pago se deslocam por idade, sexo, posição e dependentes. | Pessoas no domicílio, por idade, sexo e relação com a chefia. | 2022; 1960–2010; 1872; janela de choque documentado. | Pessoa e domicílio; horas, cuidadores/elegíveis, carga. | Cuidado, autoconsumo e trabalho doméstico separados pela máscara. | Alocação fixa por idade/sexo; sem substituto. | Região/ano e janela de choque reservados; fundações independentes. |
| **H-A1** | Riqueza | Dívida e patrimônio bruto/líquido mudam ordenação e desigualdade. | Espólios inventariados, domicílios e pessoas adultas. | 1800–1880; 1872; 1960–2010. | Espólio, domicílio, pessoa; espólios elegíveis, ativos e passivos. | Bruto, passivo e líquido separados; seleção replicada. | Líquido = bruto; posição persistente. | Outra comarca/período reservado; seleção replicada no simulador. |
| **H-A2** | Riqueza | O mesmo patrimônio gera renda, risco e sucessão distintos conforme os direitos. | Titulares, possuidores, usuários, herdeiros, credores e devedores. | 1800–1880; 1872; 1960–2010; ensaio E2. | Bem ou direito, par herdeiro-doador, pessoa; bens/pares com direito. | Título, posse, uso, garantia e obrigação separados; sem inferir contrato. | Titular = usuário = proprietário único; sem garantias. | Região/período reservados; pares com mesma riqueza e direitos diferentes. |
| **H-H1** | Moradia | Posse, uso e tenência seguem ciclo de vida, renda, crédito e parentesco. | Domicílios e moradores residentes; idosos, viúvos, inquilinos, cedidos. | 1872; 1960–2010; inventários 1800–1880. | Domicílio, pessoa, transição de tenência/chefia; domicílios por categoria. | Definição de domicílio, chefe e tenência da fonte; sem aluguel imputado. | Tenência constante por idade/sexo; casa própria = uso. | Rodada censal/região reservada; fundações/seeds independentes. |
| **H-H2** | Moradia | Domicílios se formam e se partem com eventos vitais e condições econômicas. | Pessoas e domicílios; coortes, viúvos, filhos, migrantes. | 1872; 1960–2010; janelas de eventos vitais. | Domicílio, pessoa; tamanho, arranjo, transições. | Censo na data; evento vital na ocorrência; sem painel não há trajetória. | Tamanho e composição constantes por idade. | Censo/região reservados; só onde há painel ou dois censos. |
| **H-P1** | População | Crescimento é saldo de nascimentos, óbitos e fluxos; taxas variam por idade e cobertura. | Residentes por idade/sexo; nascidos vivos; óbitos. | HMD 1751+/1992+; 1872; 1960–2010; registro desde 2015. | Pessoa-ano, nascido vivo, óbito; eventos/exposição. | Ocorrência e registro separados; sub-registro e censo distintos. | População fechada, taxas constantes por idade/sexo. | Região/era reservada; HMD estrangeiro só como cálculo. |
| **H-P2** | População | Migração é seletiva; R inclui trânsito, presença não; resíduo não é fluxo puro. | Residentes por idade/sexo/família; presentes e em trânsito. | 1872; 1960–2010; intervalos entre censos. | Pessoa, residência, evento; pessoa-ano, migrantes/estoque. | Naturalidade e residência anterior; trânsito explícito na máscara. | População fechada; taxa constante por idade/sexo. | Região/período reservados; par com o mesmo choque e rede diferente. |
| **H-T1** | Tecnologia | Oferta não determina adoção nem efeito; o teste primário é por oferta. | Lares com e sem oferta; adotantes e não adotantes; trabalhadores. | Ensaio: ano 10, 11–15, até 50; histórico só se HIS-01 tiver fonte. | Par de fundações, lar, lote, hora; lares elegíveis, horas. | Oferta, acesso, adoção e uso separados; máscara da fonte. | Braço sem oferta (A/A) e continuação pré-oferta. | Pares/fundações reservados; E2/VIL-06; bloco histórico se existir. |
| **H-T2** | Tecnologia | Difusão e ganho se distribuem conforme ativos, direitos e mercado. | Lares/pessoas por grupo; inclui não adotantes e quem sai. | Ensaio: 10–15 e até 50; histórico só se HIS-01 tiver fonte. | Lar/grupo, renda, patrimônio; lares por grupo, renda total. | Renda, patrimônio bruto/líquido e adoção separados; sem preço, sem canal. | Braço sem oferta; distribuição inicial persistente. | Pares reservados; regimes privado/comum em fundações independentes. |

### 3.1 H-W1 · Trabalho total e vínculo formal

**Padrão.** Os registros de vínculo formal, de pessoas ocupadas e de horas medem conjuntos
diferentes de trabalho. A diferença é material quando trabalho informal, cuidado e autoconsumo
são grandes; ela pode variar por período e grupo, e um aumento de vínculos formais pode ocorrer
sem aumento equivalente do trabalho total.

| Campo | Definição |
| --- | --- |
| **População exposta** | Pessoas na idade de trabalho da fonte (14 anos ou mais na PNAD; corte declarado por censo ou fonte), ocupadas ou não, incluindo informais, não remuneradas e cuidadores. Corte etário e universo explícitos; pessoas fora do corte e visitantes não residentes ficam fora. Em trânsito entram no saldo residencial quando a fonte os contar, e a máscara registra a diferença. |
| **Janela** | Células de fonte e ano: censo de 1872, amostras de 1960–2010 (IPUMS), PNAD Contínua 2022 e RAIS 2024, como pistas de R12. Cada célula tem a fronteira da fonte; comparações entre vínculo e pessoa só em ano/região com sobreposição; sem sobreposição, não se interpola nem se chama de mudança (§2.4). |
| **Unidade e denominador** | Unidade: vínculo (RAIS), pessoa ocupada (censo/PNAD), hora semanal (PNAD). Denominador: pessoas expostas no corte da fonte, em pessoa-ano ou no ano censal; horas por pessoa exposta e por pessoa ocupada em separado; vínculos por pessoa e pessoas por vínculo em separado. Exposição zero ou ausente: inaplicável. |
| **Regra de observação** | Aplicar a máscara da fonte no instante e na unidade em que ela observa: RAIS conta vínculos formais do ano; PNAD observa o domicílio na semana de referência; censo observa ocupação na data de referência. A simulação projeta trabalho formal, informal, cuidado, autoconsumo e desocupação em códigos tipados e só depois agrega pela régua da fonte. Categoria ausente (horas em censo sem pergunta) é fora do universo; ausência de declaração é lacuna, não zero. |
| **Referência simples** | Controle constante: taxa de participação por idade e sexo, sem tendência; e a identidade simples "um vínculo = uma pessoa ocupada, sem trabalho não remunerado". Não se reestima depois de ver a reserva. |
| **Fora do ajuste** | Bloco de região/ano reservado em HIS-02 e aberto uma vez em HIS-05, não usado para escolher parâmetros, pesos ou versões. No simulador, o mesmo ramo é lido com a máscara da reserva e com a máscara-controle; a leitura não altera estado, agenda, sorteios nem hash. A conclusão confirmatória é a da reserva; o ajuste não a reabre. |
| **Lacunas e viés** | RAIS conta vínculos, inclusive múltiplos por pessoa, e exclui informal; PNAD depende de declaração e inclui cuidado/autoconsumo em módulo próprio; censos antigos têm categorias de ocupação e cortes etários incompatíveis. Tratamento: manter três séries e três denominadores; publicar a diferença; usar limites parciais quando só há vínculos; registrar "fora do universo" para horas sem pergunta; não usar a diferença 2022–2024 como mudança sem interseção; informais, cuidadores e não cobertos aparecem como exclusão declarada, não como zero. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Especialização e mercado** | A expansão de trocas e a divisão do trabalho deslocam pessoas para vínculos formais e reduzem autoconsumo; a diferença cresce com o mercado. | Dentro da mesma fonte e grupo, comparar participação, horas e vínculos; se o trabalho total fica constante enquanto o vínculo cresce, a diferença é de classificação/cobertura; se o trabalho total também cresce com a oferta de mercado, há especialização. |
| **E2 · Unidade e cobertura** | A diferença é artefato de contar vínculos em vez de pessoas, de cortar idade ou de subdeclarar informal e cuidado. | Recalcular todas as séries com a mesma unidade (pessoas) e o mesmo corte etário no mesmo ano/região; se a diferença encolhe ou some, é métrica; se persiste, não é. |
| **E3 · Composição** | A diferença cresce porque mudou a composição de idade, sexo ou setor, não a relação entre vínculo e trabalho. | Padronizar por idade, sexo e setor; se a diferença padronizada permanece, não é composição. |

**Desfechos que enfraquecem.** Enfraquece se, no mesmo ano, região e unidade, vínculos e pessoas
ocupadas coincidirem (diferença dentro da tolerância) e o trabalho não remunerado não alterar a
medida; se a diferença sumir ao padronizar corte etário, setor ou denominador; se o módulo de
cuidado e autoconsumo não tiver parcela material; ou se o aumento de vínculos corresponder
exatamente ao aumento de horas e trabalho total em todas as células. Falta de dados em uma célula
é inconclusão (§4), não enfraquecimento.

### 3.2 H-W2 · Repartição de trabalho pago e não pago

**Padrão.** Trabalho pago, cuidado, autoconsumo e trabalho doméstico se deslocam entre as pessoas
do domicílio conforme idade, sexo, posição no domicílio, presença de dependentes e acesso a renda
e serviços. Um choque de renda ou de oferta de trabalho muda primeiro a alocação de cuidado e
autoconsumo dos grupos com menos poder de barganha; a redução do trabalho não pago exige
substituto (renda, serviço, tecnologia) ou queda da demanda (dependência, natalidade).

| Campo | Definição |
| --- | --- |
| **População exposta** | Pessoas no domicílio, por idade, sexo e relação com a chefia; inclui crianças, idosos e cuidadores no corte de cada fonte; domicílios com e sem dependentes; pessoas em idade ativa. Visitantes fora; em trânsito conforme a fonte. |
| **Janela** | PNAD Contínua 2022 (outras formas de trabalho, 14+), censos de 1960–2010 (IPUMS) e 1872 para ocupação e arranjo. Resposta a choque só em janela pré/pós de um choque documentado por HIS-01; sem choque documentado, a hipótese fica restrita à comparação transversal por dependentes e renda, sem afirmar resposta causal. |
| **Unidade e denominador** | Pessoa e domicílio; horas semanais por pessoa e por domicílio; participação de cuidadores = cuidadores / pessoas elegíveis; carga de cuidado = horas de cuidado / horas totais de trabalho; razão de horas entre grupos; pessoa-ano quando houver painel. Separar trabalho doméstico para o próprio domicílio, cuidado a terceiros, autoconsumo e trabalho pago; não somar horas sem declarar a regra. |
| **Regra de observação** | Classificar atividades no ramo simulado e aplicar a máscara: PNAD pergunta afazeres e cuidado em módulo próprio; censo observa ocupação principal e posição no domicílio; inventário observa pessoas e bens do domicílio, não horas. A referência temporal é a da fonte (semana de referência no PNAD; data censal no censo). Sem pergunta de horas, "horas" é fora do universo; proxy de um respondente pelo domicílio é parte da máscara, não do estado. |
| **Referência simples** | Alocação fixa por idade e sexo, sem resposta a renda, dependentes ou choque, e domicílio sem substituto (serviço, renda ou tecnologia); alternativa de persistência das taxas marginais do grupo no período de ajuste. |
| **Fora do ajuste** | Região/ano reservados e, havendo choque, janela pré/pós em unidade não usada no ajuste; fundações independentes com sementes congeladas. O contraste pareado no simulador (mesmo choque, com e sem substituto) é pré-registrado e não escolhe parâmetro. |
| **Lacunas e viés** | Pesquisas de tempo captam atividade declarada e frequentemente um respondente por domicílio; cuidado e afazeres são subdeclarados quando combinados; renda é medida no domicílio; pobres, informais e pessoas que moram sós podem faltar; horas podem não existir. Tratamento: separar autorresposta de proxy; reportar ausência de horas como fora do universo; usar participação por pessoa e dias como medidas parciais; replicar a regra de respondente único na máscara; não tratar "zero declarado" como ausência de cuidado quando a pergunta não oferece essa categoria; usar limites quando só houver renda domiciliar. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Especialização e renda** | Renda e serviços de mercado substituem trabalho doméstico; quando o custo de oportunidade do tempo sobe, o cuidado cai. | Variação por acesso a renda/serviços e custo de oportunidade; o efeito deve acompanhar a oferta de substituto e atingir os grupos com acesso; no simulador, variar apenas o substituto. |
| **E2 · Barganha e normas** | O cuidado recai sobre quem tem menos poder (mulheres, jovens, idosos, sem título), mesmo com renda e serviço equivalentes. | Distribuição de horas entre membros com o mesmo acesso e renda; padrão por sexo, idade e parentesco; mudança após eventos que alteram barganha (viuvez, migração de um trabalhador, direito de propriedade); comparar alocação intradomiciliar. |
| **E3 · Demanda e demografia** | Número e idade dos dependentes, fecundidade e estrutura etária explicam o total e a mudança, sem mudar quem cuida. | Controlar número e idade dos dependentes; comparar domicílios com e sem dependente da mesma composição; decompor o total em número de dependentes × horas por dependente × quem cuida. |

**Desfechos que enfraquecem.** Enfraquece se, controlando dependentes e serviços, as horas não
mudarem com renda ou choque; se grupos com a mesma posição e acesso tiverem a mesma alocação; se
a diferença entre domicílios com e sem dependente for nula; se o efeito do choque for igual em
domicílios com e sem substituto; ou se a diferença declarada for explicada apenas por proxy ou
definição. Sem pergunta de horas ou sem choque documentado, a parte correspondente é
inconclusiva (§4).

### 3.3 H-A1 · Patrimônio bruto, líquido e dívida

**Padrão.** Riqueza bruta e líquida são fenômenos distintos. Dívidas alteram a ordenação e a
desigualdade, e uma parcela material da população pode ter patrimônio líquido negativo; omitir
devedores ou dívidas deixa a distribuição incompleta. A posição deve ser observada em bruto e
líquido, com massa negativa e dívida visíveis.

| Campo | Definição |
| --- | --- |
| **População exposta** | Espólios de falecidos inventariados, com ou sem bens; domicílios e pessoas adultas nos censos; inclui devedores e insolventes. Pessoas escravizadas são pessoas e nunca itens de riqueza; quando a fonte as registrar como propriedade, a categoria é incompatível, é excluída do ativo e reportada à parte (§2.5). |
| **Janela** | Inventários de Iguape e Xiririca de 1800–1880 (R12); censo de 1872 (Pop-72); amostras de 1960–2010 (IPUMS). Cada bloco com fronteira e seleção próprias; inventário não é censo e não se combinam como o mesmo universo. |
| **Unidade e denominador** | Unidade: espólio/indivíduo inventariado, domicílio, pessoa adulta no censo. Denominador: espólios elegíveis segundo a regra de inclusão da fonte, domicílios observados; quantis, Gini e fração negativa sobre a mesma população; dívida = passivo/ativo bruto; massa negativa = espólios com líquido < 0 / espólios elegíveis; mobilidade = pares pai-filho com informação / pares elegíveis. |
| **Regra de observação** | Máscara: inventário registra bens, dívidas, herdeiros e relação com o falecido; censo registra posse e arranjo, não dívidas; RAIS não mede riqueza. A simulação projeta o espólio na morte, aplica a mesma regra de seleção/inclusão da fonte e calcula bruto, passivo e líquido separados. Inventário que registrou pessoas como propriedade: excluir esse ativo e comparar à parte. Patrimônio não declarado não é zero. |
| **Referência simples** | Para dívida: líquido = bruto (dívida zero) e distribuição constante; para mobilidade: posição dos filhos igual à dos pais (persistência total). A referência usa a mesma regra de seleção de espólios. |
| **Fora do ajuste** | Bloco reservado de outra comarca/período, não usado no ajuste; no simulador, fundações e sementes independentes com a mesma seleção de espólio e a mesma máscara. A conclusão compara bruto, líquido, fração negativa e transição de posição na reserva. |
| **Lacunas e viés** | Inventários são seletivos (falecidos com bens, testadores, proprietários, homens) e podem omitir dívidas; bens e dívidas têm moeda e preços da época; pessoas escravizadas registradas como bens distorcem o patrimônio; censos não têm dívida. Tratamento: limites de identificação parcial para dívida faltante (R12: de 100 lares, 60 observados e 18 endividados entre eles, o total fica entre 18% e 58% se os 40 ausentes forem todos solventes ou todos devedores); nunca imputar dívida zero; incluir devedores e patrimônio negativo na distribuição, sem excluir para caber no Gini; publicar bruto e líquido; declarar moeda, preço de referência e deflator; replicar a inclusão no simulador; se a seleção explicar o resultado, reportar separadamente. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Dívida e crédito reais** | Endividamento e acesso ao crédito mudam a posição relativa e produzem patrimônio líquido negativo; o deslocamento é consequência do mundo. | Fonte com dívida completa; comparar fração negativa e mudança de posição entre fontes e períodos; dentro do mesmo caso, casar dívida com ativo; no simulador, variar apenas o acesso ao crédito. |
| **E2 · Medição e seleção** | A dívida não registrada, a seleção de inventários ricos, a valorização dos bens ou a contagem de pessoas como propriedade explicam o deslocamento. | Limites parciais para dívida ausente; replicar a seleção da fonte na simulação; comparar inventário com censo/universo e analisar sensibilidade à valorização; se a posição bruta e líquida coincidir sob cobertura completa, é medição. |
| **E3 · Transmissão e partilha** | Herança, dote e regras de partilha concentram riqueza e mantêm posição entre gerações; a dívida aparece na sucessão. | Comparar pares pai-filho com e sem herança, irmãos com heranças distintas e regimes sucessórios diferentes; decompor a persistência por ativo; H-A2 aprofunda o mecanismo. |

**Desfechos que enfraquecem.** Enfraquece se, com dívida completa e sem seleção, a ordenação bruta
e a líquida coincidirem (mudança dentro da tolerância), a fração negativa for desprezível e a
desigualdade não mudar; se a persistência não aparecer após contabilizar ativos, herança e
partilha; ou se o resultado decorrer de ativos humanos tratados como propriedade (célula fora do
universo). Se a dívida não tiver cobertura e os limites incluírem zero, a conclusão é
inconclusiva, não enfraquecida.

### 3.4 H-A2 · Direitos sobre o patrimônio e transmissão

**Padrão.** O mesmo patrimônio bruto produz resultados diferentes conforme os direitos:
propriedade, posse, uso, garantia e obrigações. A transmissão de bens (terra, casa, moinho)
preserva posição entre gerações; direitos de uso podem render renda sem titularidade; garantias e
dívidas transferem risco sem transferir o ativo.

| Campo | Definição |
| --- | --- |
| **População exposta** | Titulares, possuidores, usuários, herdeiros, credores e devedores; pessoas e domicílios ligados a um bem; no simulador, todas as pessoas com direito ativo ou pretendido. Quem não tem direito declarado fica fora apenas se a fonte o excluir, e a exclusão é registrada. |
| **Janela** | Mesmos blocos de H-A1 (inventários de 1800–1880; censo de 1872; IPUMS 1960–2010); contratos, escrituras e testamentos só após HIS-01; no simulador, anos 10–15 e até 50 do ensaio E2/VIL-06. |
| **Unidade e denominador** | Bem ou direito (título, custódia, uso, garantia, obrigação), par herdeiro/doador, pessoa ligada ao bem. Denominador: bens com direito declarado; pares com transmissão observável; pessoas com renda ou uso do bem; cessões e ônus registrados. Se só houver título, o direito é não observado. |
| **Regra de observação** | A fonte raramente separa propriedade, posse e uso; inventário mostra bens, dívidas, partes e testamento; censo mostra posse ou propriedade de terra/casa e ocupação. Aplicar a máscara sem inferir contrato que não existe: "proprietário" não é sinônimo de "usuário" nem de "possuidor". No simulador, projetar a ficha de direitos (titular, custódia, ocupação, uso com prazo, garantia, obrigação) e derivar a leitura da fonte; legenda ou relato não cria direito. |
| **Referência simples** | Titular = único proprietário = usuário, sem garantias, cláusulas ou dívida; transmissão igual entre filhos e posição constante entre gerações. Riqueza bruta sozinha é a referência para o efeito dos direitos. |
| **Fora do ajuste** | Região/período reservados; no simulador, pares de fundações com a mesma riqueza inicial e regimes de direitos diferentes, sementes e choques congelados; regimes privado e comum de E2 como contraste pré-registrado. |
| **Lacunas e viés** | Inventários e censos registram posse ou título de forma incompleta; direitos costumeiros e comunais podem não ser reconhecidos como "propriedade"; contratos e cláusulas raramente sobrevivem; a lei varia por período e região; títulos nominais podem esconder o controle efetivo. Tratamento: só comparar onde a fonte distingue; "direito não observado" não vira ausência de direito nem titularidade; arranjos comunitários são categorias explícitas; não usar o nome do regime para inferir direitos; sem registro de direitos, a hipótese é inconclusiva; no simulador, a mesma riqueza com direitos diferentes separa o efeito dos direitos do valor do ativo (teste "mesma riqueza com propriedade diferente", HIS-03). |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Direitos e instituições** | Quem decide, usa, herda e pode contestar determina renda, risco e persistência; regras sucessórias e de uso explicam o resultado. | Variação apenas de direitos com riqueza fixa no simulador; comparação histórica de posse, uso e contrato; renda e controle observados separados do título; mudança de regra no tempo. |
| **E2 · Mercado e valor do ativo** | O que importa é o valor do ativo e o poder de mercado; uso e cláusulas são irrelevantes ou precificados, e quem tem o ativo mais valioso recebe a renda. | Manter valor total constante e variar direitos; comparar título e renda; se a renda seguir só o valor ou o título e o uso não tiver efeito, mercado; se o uso render renda independente do título, direitos. |
| **E3 · Habilidade, rede e herança cultural** | A persistência vem de habilidade, redes e conhecimento, que acompanham quem herda ou recebe o direito; o título é um marcador. | Comparar irmãos/herdeiros com e sem herança, famílias com mesma habilidade e rede, adoção fora da família, controle por ocupação e escolaridade; se a persistência sumir, não é direito. |

**Desfechos que enfraquecem.** Enfraquece se arranjos com o mesmo ativo e direitos diferentes
derem a mesma renda, decisão e persistência; se a fonte não distinguir direitos; se a persistência
sumir ao controlar habilidade e rede; se a propriedade comum e a privada tiverem o mesmo efeito;
ou se a diferença for só valorização do ativo. Sem registro de direitos, a conclusão é
inconclusiva (§4), não enfraquecida.

### 3.5 H-H1 · Moradia: posse, uso e tenência

**Padrão.** A condição de moradia (casa própria, cedida, alugada, outras formas) e a posse legal
podem divergir do uso efetivo. A tenência e a coabitação variam com o ciclo de vida, renda,
crédito e parentesco, e reagem a choques de renda, viuvez e herança. Em sociedade sem registro de
preços, a comparação usa tenência, coabitação, tamanho, qualidade e direitos, não aluguel
imputado.

| Campo | Definição |
| --- | --- |
| **População exposta** | Domicílios e moradores residentes, chefes e não chefes; inclui idosos, viúvos, inquilinos, cedidos, proprietários e quem mudou de condição; visitantes fora; em trânsito conforme a fonte; inclui domicílios chefiados por mulheres e por pessoas sem título. |
| **Janela** | Censo de 1872 e amostras de 1960–2010 (IPUMS); inventários de 1800–1880 para transmissão; janelas de choque documentadas. Sem painel de domicílios, o teste é transversal por idade, estado civil e renda em cada data; transições individuais entre censos não são observáveis e ficam fora do universo. |
| **Unidade e denominador** | Domicílio (unidade de observação), pessoa no domicílio e transição de tenência/chefia entre censos observados; denominador: domicílios por categoria de idade, estado civil, posição e renda; pessoas adultas para chefia; pessoas por cômodo se a fonte tiver; proporção de proprietários = domicílios proprietários / domicílios observados; "sem informação" em separado. |
| **Regra de observação** | Usar a definição de domicílio, chefe, relação e tenência da fonte; não juntar "cedido" com "alugado"; não imputar aluguel onde não há preço nem usar aluguel de outra sociedade; projetar o estado simulado na data do censo (domicílios agregados), não em eventos entre censos; registrar a data de referência e a mudança de definição entre rodadas. |
| **Referência simples** | Participação de tenência constante por idade, sexo e estado civil (sem ciclo de vida e sem choque); "casa própria = uso" (sem cessão ou aluguel); persistência das proporções do primeiro censo do bloco. |
| **Fora do ajuste** | Rodada censal/região reservada; no simulador, fundações e sementes independentes e leitura agregada na data do censo, sem alterar estado; havendo choque, par reservado pré/pós. |
| **Lacunas e viés** | Censos não trazem dívida, preço de aluguel ou qualidade de forma homogênea; "cedido" mistura parentesco e uso gratuito; chefia pode ser sub-registrada; domicílios podem ser subcontados; definições mudam; uma única fotografia não revela trajetória (Pop-72, R12). Tratamento: harmonizar categorias por HIS-02; marcar "sem registro de preço" (nada de aluguel imputado); não excluir subfamílias; reportar limite de definição; transição individual só com painel ou coorte identificável, senão declarar inconclusivo; pessoas sem título e sem renda são reportadas como grupo sub-representado. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Ciclo de vida, renda e crédito** | A tenência segue idade, poupança, renda e acesso a crédito; choques reduzem a capacidade de manter ou obter moradia; a casa própria é ativo de ciclo de vida. | Perfil de tenência por idade e estado civil; comparação no mesmo grupo etário com renda/crédito diferente; transições em torno de aposentadoria e casamento; simular apenas renda ou crédito. |
| **E2 · Parentesco, herança e costume** | Coabitação e cessão respondem a viuvez, morte, casamento dos filhos, obrigação de cuidar e transmissão da casa, mesmo sem mudança de renda. | Disponibilidade de parentes e momento do evento; domicílios com e sem parente elegível, na mesma idade e renda; casa recebida por herança; regimes sucessórios distintos; simular apenas regra de parentesco ou herança. |
| **E3 · Definição e cobertura do censo** | Mudança de definição de domicílio, chefe ou categoria de tenência, e subenumeração, produzem o padrão. | Harmonizar definições e comparar dentro da mesma rodada/região; usar fonte independente; se o padrão persistir com definição constante, não é medida; se só aparecer entre rodadas com definição diferente, é artefato. |

**Desfechos que enfraquecem.** Enfraquece se não houver gradiente de idade ou tenência; se o
choque não mudar tenência no mesmo grupo; se renda e crédito não separarem domicílios do mesmo
estágio; se a coabitação não responder a viuvez ou parente; se tudo for explicado por mudança de
definição; ou se a queda de posse decorrer só de aluguel não observado. Ausência de preço deixa a
parte de aluguel não testável, não refutada.

### 3.6 H-H2 · Composição e coabitação do domicílio

**Padrão.** O domicílio não é um recipiente fixo: forma-se e decompõe-se com casamento,
nascimento, saída de filhos, viuvez e morte. A coabitação aumenta com dependentes e quando faltam
renda, moradia ou serviços; a composição muda crowding e bem-estar mesmo sem preços observados.

| Campo | Definição |
| --- | --- |
| **População exposta** | Pessoas e domicílios; coortes por idade; pessoas que saem, entram, viúvos, filhos e migrantes; domicílios com filhos ou idosos; visitantes fora; em trânsito conforme a fonte. |
| **Janela** | Censo de 1872 e rodadas de 1960–2010 (IPUMS); janelas de eventos vitais (nascimento, casamento, morte) quando HIS-01/02 trouxerem ocorrência datada. Sem painel ou dois censos comparáveis com definição constante, a transição individual é fora do universo. |
| **Unidade e denominador** | Domicílio (tamanho, tipo de arranjo, relação com o chefe) e pessoa; transição de arranjo entre censos; denominador domicílios/pessoas em cada estado e pessoa-ano; taxa de saída de filhos por domicílio-ano se houver painel; razão de dependência; "sem informação" em separado. |
| **Regra de observação** | Censo observa o domicílio na data de enumeração; registro vital observa o evento na data de ocorrência — fronteiras distintas (§2.4). Aplicar a máscara: não ligar pessoas entre censos sem identificador; não inferir trajetória de uma fotografia (R12); projetar o simulador na data do censo; registrar se a fonte distingue residente de presente; evento vital ausente é lacuna, não zero. |
| **Referência simples** | Tamanho e composição constantes por idade; ninguém sai, entra ou morre; domicílios estáveis e independentes da renda e do parentesco. |
| **Fora do ajuste** | Censo/região reservados; fundações e sementes independentes; testar somente onde há painel ou duas observações comparáveis; sem isso, a hipótese continua sem teste histórico. |
| **Lacunas e viés** | Censos são fotografias; subcontagem de domicílios e mudança de definição; eventos vitais têm sub-registro e datas distintas; ligação de domicílios entre censos não é confiável sem identificador; pessoas que morrem ou saem podem desaparecer. Tratamento: não imputar transição; usar coortes sintéticas e mudanças líquidas como diagnóstico, não como trajetória; limites para sub-registro; reportar desaparecimento; usar painel só quando existir; coabitação de visitantes fora de R conforme village §7.3. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Demografia** | Casamento, natalidade, mortalidade e idade mudam tamanho e composição; a coabitação segue dependentes. | Decompor por idade, fecundidade, nupcialidade e mortalidade; comparar coortes; simular apenas taxas demográficas; controlar idade e estado civil. |
| **E2 · Economia e moradia** | Renda, acesso a moradia, crédito e serviços determinam se filhos ficam ou saem e se parentes coabitam; o choque aumenta a coabitação. | Comparar domicílios com a mesma estrutura demográfica e acesso diferente; momento do choque; simular apenas renda, moradia ou serviço; medir crowding e consumo. |
| **E3 · Costume e instituições** | Herança, dote, obrigação de cuidado e regra de residência pós-casamento definem quem vive com quem. | Comparar regiões ou regimes com a mesma demografia e renda e costumes diferentes; regra de sucessão; quem recebe a casa; simular apenas a regra. |

**Desfechos que enfraquecem.** Enfraquece se a composição não variar com eventos demográficos; se
não variar com renda, moradia ou serviço; se regimes de herança e costume não alterarem a
coabitação; ou se as diferenças forem apenas de definição censal. Sem transição observável, a
conclusão é inconclusiva, não enfraquecida.

### 3.7 H-P1 · Mortalidade, natalidade e balanço

**Padrão.** A população cresce pelo saldo entre nascimentos, óbitos, entradas e saídas, não pela
diferença entre dois censos. Mortalidade e natalidade variam por idade, sexo e condição; ganhos de
sobrevivência são maiores na infância e mudam a estrutura etária; um aparente declínio pode
refletir melhora de cobertura do registro, não mudança real. A identidade de balanço é
necessária, mas não prova a história (R09).

| Campo | Definição |
| --- | --- |
| **População exposta** | População residente por idade e sexo (presentes + em trânsito, village §7.3), nascidos vivos, óbitos e mulheres em idade reprodutiva; inclui toda a população coberta, não só chefes; visitantes fora; migrantes como fluxo explícito ou resíduo declarado. |
| **Janela** | HMD: Suécia desde 1751 e Chile desde 1992; Brasil: censo de 1872, amostras de 1960–2010 e Registro Civil/IBGE com modelo de sub-registro desde 2015 (R12). Janelas por fonte e por idade; "ano sem censo" é lacuna com método declarado; não projetar taxas de 2015–2024 para 1872. |
| **Unidade e denominador** | Pessoa-ano de exposição; nascido vivo; óbito; residente no período. Taxa de mortalidade = óbitos / pessoa-ano; mortalidade infantil = óbitos de menores de 1 ano / nascidos vivos; fecundidade por mulheres em idade reprodutiva; crescimento = B − D + I − O; denominadores por idade/sexo; exposição zero ou ausente: inaplicável. |
| **Regra de observação** | Máscara: registro civil observa o evento na ocorrência e o registra em data distinta; censo observa presença na data de enumeração; HMD observa exposição e óbitos; modelo IBGE corrige sub-registro. A simulação gera eventos, aplica a cobertura/sub-registro da fonte, conta por ano civil e idade na data de referência; não comparar data de registro com data de ocorrência; não imputar zero a evento ausente; se só há censo, observar as contagens na data e não eventos anuais. |
| **Referência simples** | População fechada com taxas constantes por idade e sexo (sem tendência, sem migração e sem sub-registro), crescimento natural = B − D; alternativa de persistência: taxas do início do bloco. A referência não usa a série futura. |
| **Fora do ajuste** | Região/era reservada, não usada no ajuste; HMD estrangeiro serve para testar cálculo (tábua, exposição), não para transferir nível ao Brasil (R12); no simulador, fundações e sementes independentes; HIS-05 compara sem exigir datas idênticas, mas com unidade, idade e sexo harmonizados e fronteiras declaradas. |
| **Lacunas e viés** | Sub-registro (maior em zonas rurais, pobres e partos tardios), subenumeração censal, migração como resíduo, idade acumulada, alteração de limites geográficos, eventos de menores abaixo do corte, mortes de pessoas fora do domicílio. Tratamento: aplicar modelo de sub-registro quando existir (IBGE desde 2015) e, sem ele, limites de cobertura por grupo; separar erro de registro de migração real; comparar fontes independentes; não converter ausência em zero; declarar idade, sexo e cobertura; usar HMD como referência de método, não como nível. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Regime demográfico real** | Queda de mortalidade (sobretudo infantil) e de fecundidade, mudança de idade/sexo e crescimento natural explicam o saldo. | Taxas específicas por idade e sexo em registro completo e censo; mortalidade infantil; fecundidade; estrutura etária; se as taxas mudam após corrigir a cobertura, é real; comparar com a reserva. |
| **E2 · Cobertura, enumeração e fronteira** | Melhora de cobertura do registro ou censo, mudança de limite geográfico ou crescimento aparente produzem o padrão sem mudança real. | Modelar sub-registro e cobertura; usar o balanço demográfico com fontes independentes; comparar antes e depois da correção; se o ganho sumir ou inverter, é cobertura; marcar mudança de fronteira. |
| **E3 · Migração e composição** | Entrada/saída de jovens e mudança de composição alteram taxas brutas sem alterar taxas específicas. | Padronizar por idade e sexo; comparar taxas específicas; separar fluxo migratório do resíduo; usar naturalidade e residência anterior quando disponível. |

**Desfechos que enfraquecem.** Enfraquece se as taxas específicas por idade e sexo forem
constantes; se os ganhos de sobrevivência sumirem após corrigir a cobertura; se o crescimento for
explicado por migração ou fronteira; ou se a natalidade não responder à transição. Se idade ou
sexo faltarem, a célula é inconclusiva antes de enfraquecer. Um único censo sem denominador de
exposição não testa a hipótese.

### 3.8 H-P2 · Migração, residência e trânsito

**Padrão.** A migração é seletiva por idade, sexo, estado civil e situação familiar; entradas e
saídas mudam a composição mesmo quando o saldo é pequeno. A residência (R) inclui quem está em
trânsito, mas a presença observada não; o saldo entre censos é um resíduo que mistura migração,
sub-registro e fronteira, não um fluxo puro.

| Campo | Definição |
| --- | --- |
| **População exposta** | Residentes por idade, sexo, estado civil e posição no domicílio; naturais de outra localidade; pessoas em trânsito (R) e presentes (P); visitantes fora de R. No simulador, todos os residentes; no histórico, pessoas com informação de naturalidade ou residência anterior quando a fonte tiver. |
| **Janela** | Censo de 1872 e amostras de 1960–2010 (IPUMS) com naturalidade e, quando houver, residência anterior; intervalo entre censos, não um ano; eventos de trânsito no ensaio simulado. Sem pergunta de residência, fluxo é fora do universo. |
| **Unidade e denominador** | Pessoa, residência e evento de migração; denominador pessoa-ano de risco e população residente no intervalo; estoque de migrantes = nascidos fora / residentes; taxa líquida = (N_fim − N_início − B + D) / pessoa-ano; imigração e emigração só com registro próprio; "sem informação" separado; o resíduo tem intervalo, não ponto. |
| **Regra de observação** | Máscara: censo pergunta naturalidade e residência em data anterior; é estoque ou lembrança, não registro contínuo; distância e data variam entre rodadas; a simulação projeta essas perguntas na data do censo; se a fonte conta presentes, a máscara aplica presença e não R; fronteiras do ano do censo podem não coincidir com as atuais; não remapear pessoas entre fronteiras sem regra declarada. |
| **Referência simples** | População fechada (sem migração) com taxas vitais observadas; ou taxa constante de migração por idade/sexo e estoque constante de migrantes (sem seletividade). |
| **Fora do ajuste** | Região/período reservados; no simulador, pares com os mesmos choques e redes diferentes; testar só onde há pergunta de naturalidade ou residência anterior; se só há estoque vitalício, reportar estoque, não fluxo. |
| **Lacunas e viés** | Migração obtida como resíduo inclui erro de censo e registro; emigração é pior medida que imigração; temporários e sazonais não aparecem; quem sai e morre deixa de ser observado; fronteiras mudam; sub-registro de nascimentos e óbitos é lido como migração. Tratamento: reportar o resíduo com intervalo, não como fluxo; separar imigração e emigração onde houver fonte; usar naturalidade e residência anterior para estoque e seletividade; marcar fronteira e não comparar unidades remapeadas; no simulador, aplicar a mesma pergunta censal e registrar que trânsito real pode ser invisível; manter R = presentes + trânsito na contabilidade do contrato (village §7.3), mesmo que a fonte não o observe. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Oportunidade econômica** | Trabalho, renda, terra e mercado atraem ou expulsam; a seletividade é por idade e sexo. | Oportunidades no destino antes e depois; idade e sexo; variação espacial; simular apenas mudança de renda, trabalho ou acesso; comparar fluxo com indicadores econômicos. |
| **E2 · Família, casamento e redes** | União, herança, parentesco e redes de conhecidos movem pessoas mesmo sem retorno econômico imediato. | Estado civil, parentes na origem e no destino, movimento após casamento, proximidade de rede, mesma oportunidade com rede diferente; simular apenas família ou rede. |
| **E3 · Medição e fronteira** | Mudança de divisão territorial ou cobertura censal cria migrantes aparentes; o saldo residual não é migração. | Harmonizar fronteiras; comparar com registro independente; checar definições censais; se o fluxo desaparecer após harmonização, é artefato. |

**Desfechos que enfraquecem.** Enfraquece se não houver seletividade por idade ou família; se a
migração líquida for nula; se tudo for explicado por fronteira ou erro de registro; ou se a
hipótese depender de trânsito temporário que a fonte não observa (conclusão parcial, não
confirmação). Sem pergunta de fluxo, é inconclusão (§4).

### 3.9 H-T1 · Disponibilidade, adoção e efeito

**Padrão.** Disponibilizar uma técnica não produz adoção nem ganho por si. A adoção depende de
acesso, capacidade, direitos, expectativa de retorno e custos; o efeito na produção por hora e no
tempo (lazer, cuidado, jornada) pode ser nulo ou heterogêneo. Medir só adotantes superestima o
efeito; o teste primário é por oferta.

| Campo | Definição |
| --- | --- |
| **População exposta** | Lares e moradores com oferta e sem oferta (controle), no regime de direitos do par; adotantes e não adotantes; proprietários e trabalhadores; lares trabalhadores nos anos 11–15 (E2) e todos os moradores, inclusive quem sai e entra, para distribuição. Inclui quem não adota. |
| **Janela** | Simulação: oferta no ano 10; janela primária 11–15; acompanhamento até o ano 50; prefixo comum até a oferta e A/A antes dela. Histórico: R12 não cataloga série de adoção tecnológica; HIS-01 deve inventariar oferta, adoção, uso e produção; sem fonte, a hipótese fica restrita ao ensaio VIL-06 e não à validação histórica. |
| **Unidade e denominador** | Par de fundações como unidade independente do efeito causal; fundações e sementes da mesma fundação não são unidades adicionais; no histórico, unidade adotante, pessoa, lote ou hora; denominador: fundações no braço, lares elegíveis com oferta, lotes, horas; adoção = unidades que adotam / unidades com oferta; ITT por oferta e subgrupo de adotantes separados. |
| **Regra de observação** | A fonte histórica distingue, quando muito, primeira disponibilidade, primeira adoção e uso registrado; se só há adoção, a oferta não é observável. A simulação registra oferta (A2), acesso, decisão, adoção e uso; a máscara lê somente o que a fonte registra. No ensaio, a única variação entre braços é a oferta; choques externos são pareados; registrar a primeira divergência; adoção é escolha posterior. |
| **Referência simples** | Braço sem oferta com o mesmo prefixo e os mesmos choques (A/A e E2/VIL-06); para histórico, continuação das quantidades e horas pré-oferta (sem tendência). A função de produção simples é insumo por hora constante antes da oferta; sem oferta documentada, não há referência causal e a hipótese histórica é inconclusiva. |
| **Fora do ajuste** | Pares de fundações não usados no ajuste do piloto, com sementes e choques congelados; a decisão de efeito é tomada na reserva (HIS-05) e no relatório VIL-06; no histórico, bloco/região fora do ajuste. A unidade independente é o par de fundações, não o ano nem a linha do arquivo. |
| **Lacunas e viés** | Oferta raramente observada em fontes históricas; adoção autosselecionada; quem sai ou morre não aparece no painel; técnicas não adotadas não deixam registro; produtividade e preço podem confundir qualidade de insumo; direitos e custos ausentes. Tratamento: primário por oferta apenas quando documentado; sem oferta, reportar adoção descritiva, não causal; incluir não adotantes e quem sai no braço de oferta; igualar tempo de exposição; não usar adotantes contra não adotantes como efeito causal; no simulador, medir acesso → adoção → uso; sem preço, usar quantidade por hora e horas; marcar cobertura ausente como lacuna. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Poupança de trabalho** | A técnica reduz horas por lote e libera tempo; a oferta pode aumentar lazer, cuidado ou outra jornada. | Par com direitos fixos; produção por hora e por lote, horas pagas, lazer e cuidado; o efeito aparece primeiro na produção dos adotantes e depois no tempo; A/A e controle sem oferta. |
| **E2 · Apropriação e governança** | O ganho vai para quem possui o ativo (moinho); salários, preços e direitos definem a partilha, e trabalhadores podem perder renda. | Interação privado × comum (E2); quem controla o ativo, recebe renda e decide; salários, margens, preços e patrimônio; variação só de direitos. |
| **E3 · Seleção e adoção** | Adotantes têm mais ativos, habilidade ou redes; a diferença entre adotantes e não adotantes existe sem a técnica. | ITT por oferta inclui não adotantes; características pré-oferta; ordem de adoção; comparar elegíveis sob a mesma oferta; no simulador, ofertar a pares comparáveis antes do resultado. |
| **E4 · Medição de produção e preço** | Mudança de qualidade de insumo, de medida ou de preço imita produtividade. | Mesmo insumo e qualidade; quantidade física; checar o controle; preço não muda antes da adoção; separar quantidade de preço; sem registro de preço, esse canal é fora do universo. |

**Desfechos que enfraquecem.** Enfraquece se, na oferta, todos os lares adotarem imediatamente e
o efeito for idêntico (a oferta determinaria tudo); se produção por hora e horas não mudarem; se a
diferença entre adotantes e não adotantes desaparecer sob a mesma oferta; se não houver relação
entre direitos e partilha; ou se o controle A/A divergir ou os choques não forem pareados (essa é
comparação inválida, não confirmação). Sem adoção, o efeito de uso não é testado; o efeito da
oferta pode ser nulo, o que não enfraquece a hipótese de que adoção é escolha. Falta de oferta
documentada no histórico é inconclusão (§4).

### 3.10 H-T2 · Difusão e distribuição do ganho

**Padrão.** A difusão de uma técnica e a distribuição do ganho são desiguais conforme acesso,
ativos, habilidade, redes e direitos. A técnica pode concentrar renda e patrimônio se quem adota
já detém mais ativos, ou reduzir a concentração se o acesso for amplo e as regras repartirem o
ganho; o efeito médio não determina a distribuição.

| Campo | Definição |
| --- | --- |
| **População exposta** | Lares e pessoas por grupo de ativos, escolaridade, ocupação, sexo, idade e posição no domicílio; adotantes e não adotantes; todos os lares, inclusive quem perde renda e quem sai ou morre no seguimento; no histórico, unidades com adoção e renda/patrimônio observados; se só houver agregado, a inferência fica no agregado, sem indivíduo. |
| **Janela** | Simulação: oferta no ano 10, janela 11–15, acompanhamento até o ano 50; E2/VIL-06. Histórico: depende de HIS-01; R12 não cataloga série tecnológica; sem fonte, apenas o ensaio. |
| **Unidade e denominador** | Lar, pessoa ou grupo; renda e patrimônio bruto/líquido; adoção e hora; denominador lares por grupo, pessoa-ano, renda total; taxa de adoção por grupo; parcela do ganho total e do topo; Gini/quantis com negativos incluídos; renda média/mediana por grupo; "sem renda" separado; grupo sem cobertura reportado. |
| **Regra de observação** | Máscara: renda e riqueza observadas por domicílio/pessoa; adoção declarada ou registrada; não observa informal, autoconsumo ou dívida se a fonte não pergunta; a projeção usa as mesmas categorias. E2 mede a interação privado × comum; não se selecionam adotantes como grupo causal; observar todos os grupos, inclusive quem sai; preço observado só se a fonte o tiver (sem preço, canal de preço fora do universo). |
| **Referência simples** | Braço sem oferta e distribuição inicial persistente; adoção uniforme e ganho proporcional ao ativo como referência simples; "efeito médio igual para todos os grupos" como nulo de distribuição. |
| **Fora do ajuste** | Pares de fundações, região ou era reservados; sementes congeladas; VIL-06 em fundações independentes; no histórico, bloco/região fora do ajuste. Decisão pré-registrada: efeito nulo ou inconclusivo é publicável (E2), sem selecionar o melhor caso. |
| **Lacunas e viés** | Renda e riqueza subestimam informal e autoconsumo; dados de topo e riqueza podem faltar; adotantes são autosselecionados; saída e mortalidade são seletivas; preços podem faltar; a oferta pode não ser observada. Tratamento: medir horas, consumo, patrimônio bruto e líquido em separado; incluir quem sai (análise por oferta); reportar grupo sem cobertura como lacuna; não converter ausência de renda em zero; sem preço, usar quantidades, horas e direitos; declarar a parte superior e a censura; separar renda de consumo. |

**Explicações compatíveis e o que as separa.**

| Explicação | Como explica o padrão | Medida que a separa das outras |
| --- | --- | --- |
| **E1 · Complementaridade com ativos e habilidade** | Quem tem mais terra, capital ou habilidade adota e captura o ganho; a desigualdade sobe. | Distribuição pré-oferta de ativos e habilidade; adoção por grupo; efeito por quantil; mesma habilidade com e sem ativo; no ensaio, ofertar a pares com a mesma distribuição inicial. |
| **E2 · Direitos e instituições distributivas** | Direitos de propriedade, salário, tributo e controle do ativo definem quem recebe; a mesma tecnologia pode concentrar ou repartir. | Interação privado × comum (E2); quem controla e recebe o moinho, salários e tributos; variação só de direitos; se a distribuição seguir o regime, são instituições. |
| **E3 · Mercado e preços** | Competição, demanda e barganha determinam o repasse do ganho; demanda inelástica retém no dono; sem preço, o canal não é testável. | Preços e quantidades onde houver; margens; quem negocia; sem preço, usar quantidades, horas, consumo e direitos; se o ganho só se explicar por preço não observado, a hipótese fica parcial e inconclusiva. |

**Desfechos que enfraquecem.** Enfraquece se o ganho se distribuir igualmente entre todos os
grupos com acesso, sem relação com ativos, direitos ou adoção; se a adoção for universal e
imediata e a distribuição não mudar; se a concentração subir ou cair de forma indiferente aos
direitos; se os grupos piores não forem afetados; ou se as diferenças forem só de medição. Sem
preço ou sem dados de grupo, o canal correspondente é inconclusivo, não refutado.

## 4. Critérios de inconclusão

### 4.1 Estados de resultado

Cada célula $k$ do bloco $b$ recebe um estado; o conjunto de células primárias, definido antes da
reserva em HIS-04, dá o estado da hipótese. Células secundárias são publicadas separadamente e
não mudam o estado primário.

| Estado | Condição | Ação permitida |
| --- | --- | --- |
| **Sustentado no padrão** | Na comparação fora do ajuste, a previsão fica dentro da faixa em todas as células primárias (ou a perda fica abaixo da tolerância pré-fixada) e não pior que a referência simples. | Relatar o padrão como compatível com a história; não escolher mecanismo entre rivais. |
| **Sustentado em parte** | Algumas células ou grupos sustentam e outros não, com cobertura válida. | Publicar por grupo; não generalizar; manter o restante como inconclusivo. |
| **Enfraquecido ou refutado** | Células primárias fora da faixa por mais que a diferença substantiva, com cobertura e potência suficientes, e a referência simples não explicando melhor. | Registrar resultado negativo válido; não promover parâmetro; manter a hipótese refutada naquele domínio. |
| **Inconclusivo** | Cobertura, potência, identificação, reserva ou separação de mecanismos não bastam (§4.2). | Registrar o motivo; não tratar ausência como zero nem como refutação; manter pendente. |
| **Inválido** | Máscara relaxada para um mecanismo, denominador incompatível, partição vazada ou reserva contaminada (§4.4). | Descartar a comparação afetada; refazer em amostra independente; registrar a violação. |
| **Fora do universo ou não aplicável** | A fonte não pergunta a variável, o grupo não existe, a exposição é zero ou a sociedade não tem o observável (por exemplo, preço). | Excluir a célula com motivo e alternativa; não contar a favor nem contra. |

Um resultado negativo é conclusão legítima (R12). Uma hipótese sustentada no padrão continua sem
identificar o mecanismo: se duas explicações compatíveis produzem a mesma previsão, a conclusão é
"mecanismo indeterminado", não "mecanismo validado".

### 4.2 Regras que produzem inconclusão

| Condição | Efeito no resultado |
| --- | --- |
| Sem fonte, variável, ano, região ou categoria; fonte sem licença de uso. | Fora do universo ou inconclusivo; nunca zero e nunca refutação. |
| Exposição zero. | Inaplicável; não é taxa zero. |
| Lacuna sem limites, sub-registro sem modelo e cobertura insuficiente. | Inconclusivo na célula; não preencher com zero nem com média de outra célula. |
| Os limites de identificação parcial ou a faixa histórica contêm as previsões de dois rivais. | Mecanismo inconclusivo; o padrão pode ser compatível, mas nenhum rival é escolhido. |
| Intervalo de sementes, erro amostral histórico ou incerteza de parâmetros faz a faixa cruzar a previsão relevante. | Inconclusivo; relatar o intervalo e a diferença detectável. |
| Amostra abaixo da potência pré-registrada; poucos blocos independentes; poucas fundações; o efeito substantivo é menor que o detectável. | Inconclusivo; não afirmar ausência de efeito. Não há contagem universal de sementes (R12): a potência é fixada no piloto e no desenho. |
| Fronteiras de período ou região sem interseção harmonizada; "ano sem censo" sem método declarado. | Fora do universo ou inconclusivo; não comparar por interpolação silenciosa. |
| Choque observado em uma só série para desfechos que só a outra mede. | Parcial e inconclusivo para os demais desfechos; não zero (§2.7). |
| Mecanismo só vence quando a máscara é relaxada para ele, ou o denominador é incompatível, ou a partição vazou. | Comparação inválida; descartar e repetir em amostra independente. |
| Reserva usada no ajuste, na seleção ou em nova promoção depois do ajuste. | Resultado confirmatório inválido (§4.4); novo bloco independente. |
| Duas séries ou dois indicadores do mesmo mundo usados como se fossem unidades independentes. | O número efetivo de casos não aumenta; reportar a dependência. |
| Efeito favorável em renda com efeito desfavorável ou desconhecido em mortalidade, cuidado ou coerção, sem ponderação pré-registrada. | Publicar cada desfecho separadamente; não emitir um placar único; manter o conjunto inconclusivo. |
| Reconstruções tratadas como validação direta ou reserva. | Amostra de reconstrução separada; não conta como validação histórica direta. |
| Limite de operação ou orçamento esgotado antes de avaliar a reserva. | Inconclusivo; preservar a revisão anterior; não declarar impossibilidade. |
| Referência simples com perda menor ou igual à do candidato. | Não há evidência de ganho do mecanismo; manter a referência simples (D-43). |

Não se misturam erro amostral histórico, omissão documental, variação entre sementes e incerteza
de parâmetros em uma única barra de erro (R12). Se um deles domina, ele é relatado à parte; se a
origem do afastamento não pode ser separada, o resultado é inconclusivo.

### 4.3 O que enfraquece e o que não enfraquece

**Enfraquece** somente um resultado empírico válido, com cobertura e potência declaradas, que
contraria o padrão na célula primária ou na medida que separa o mecanismo: os desfechos que
enfraquecem cada hipótese estão nas fichas §3.1 a §3.10. **Não enfraquecem** uma hipótese: fonte indisponível, variável não
perguntada, exposição zero, intervalo largo, reserva fechada, potência insuficiente, ausência de
preço, choque não observado em uma série, ano sem censo nem falta de licença. Esses casos
produzem resultado **fora do universo** ou **inconclusivo**, conforme §4.2.

Um mecanismo pode ser enfraquecido sem que o padrão seja: se o padrão aparece em duas explicações
compatíveis, nenhuma é confirmada, e o relatório registra as duas e a medida que as separaria.
Um padrão pode ser enfraquecido sem que o mecanismo seja: sem cobertura para o mecanismo, a
hipótese sobre ele fica aberta. As duas camadas — compatibilidade do padrão e identificação do
mecanismo — são declaradas separadamente.

### 4.4 Contaminação da reserva, bloqueio e retomada

- **Sinal de bloqueio — resultados reservados já vistos na calibração.** Se um valor, um bloco ou
  uma estatística da reserva foi consultado durante o ajuste, a seleção ou a validação, a reserva
  deixa de ser confirmatória.
- **Retomada — isolar outra amostra e declarar a contaminação.** Registrar data, responsável,
  valor ou bloco visto, canal e o que mudou na decisão; marcar o bloco como contaminado e usá-lo
  só como desenvolvimento; isolar bloco independente (outra região, outro tempo, outra era ou
  outra fonte não derivada da mesma amostra) e repetir o caso afetado; anexar a evidência ao
  relatório, sem microdados pessoais. Se o novo bloco não existir, a hipótese fica sem confirmação
  até nova fonte.

A contaminação atinge a célula, a hipótese e as partições que compartilham a mesma amostra,
edição, derivado ou família de histórias. Reestabelecer a separação pode exigir refazer
partições em HIS-02; até isso, nenhum resultado daquele bloco é confirmatório. O pré-registro não
é reescrito para esconder a contaminação: uma mudança posterior de hipótese, peso, diferença,
máscara ou versão ganha nota datada, motivo e registro de contaminação, e a versão anterior
permanece no histórico. Resultados já publicados continuam válidos como desenvolvimento; não
viram confirmação.

Este documento não consultou nenhum resultado reservado, nenhuma calibração foi executada e a
vila ainda não existe. O sinal de bloqueio fica registrado para quando HIS-04 e HIS-05 o
enfrentarem. Se outra condição de bloqueio de HIS-01 (sem base para redistribuir ou interpretar
uma série) ou de HIS-02 (vazamento entre lotes) ocorrer, a fonte ou a partição afetada é retirada,
a lacuna é registrada e a hipótese correspondente permanece inconclusiva.

## 5. Casos da lista de testes

Os três casos são de revisão documental. As regras que os resolvem estão nas seções indicadas; a
implementação das máscaras e dos dados pertence às tarefas que construírem cada regra.

| Caso | Seção que resolve | Como fica |
| --- | --- | --- |
| **Sociedade sem registro de preços** | §2.6; H-W1, H-W2, H-A1, H-A2, H-H1, H-T1 e H-T2 (campos de preço e renda). | Preço é fora do universo quando não observado; não se imputa preço, deflator ou aluguel; a comparação usa horas, quantidades, bens, direitos, tenência, coabitação, horas e produção. Sem troca, preço realizado é ausente, não zero (R10). |
| **Períodos com fronteiras distintas** | §2.4; janelas de H-W1, H-P1, H-H1 e H-P2; HIS-05 (comparação sem exigir datas idênticas). | Cada fonte tem sua fronteira; a comparação usa interseção e harmonização declaradas; ocorrência não se confunde com registro; sem interseção, não há comparação; ano sem censo é lacuna, não zero. |
| **Choque observado só em uma série** | §2.7; H-W2, H-P1 e H-T1; §4.2. | A série que observa o choque permite comparação pré/pós; nas demais, a exposição é não observada, não zero; o choque é um bloco único; o restante fica parcial e inconclusivo, nunca refutado por ausência. |

### 5.1 Sociedade sem registro de preços

Uma sociedade sem moeda ou sem séries de preço não perde a possibilidade de comparação: perde
apenas as células que exigem preço. Aplica-se §2.6 e as fichas indicadas. Em trabalho, H-W1 mede
vínculos, pessoas e horas; H-W2 mede alocação de horas e cuidado. Em riqueza, H-A1 mede bens,
dívidas e patrimônio bruto/líquido; H-A2 mede direitos, uso e transmissão. Em moradia, H-H1 mede
tenência, coabitação, tamanho e crowding, sem aluguel imputado; H-H2 mede novos arranjos e
transições. Em tecnologia, H-T1 mede oferta, adoção e produção por hora; H-T2 mede quem recebe o
ganho por renda, consumo, horas e patrimônio, não por preço.

Se uma hipótese depende do repasse por preço, a célula de preço é marcada como não aplicável e o
canal é declarado não testável naquela sociedade; ela não é refutada, não é confirmada e não é
preenchida com preço de outra sociedade ou de outro período. Se existir fonte com preço para
outra célula, ela é testada ali, com moeda, preço de referência e deflator registrados. A
ausência de preço não é uma lacuna a corrigir com zero: é uma característica da fonte, registrada
como fora do universo.

### 5.2 Períodos com fronteiras distintas

Os exemplos de R12 não compartilham a mesma fronteira: o censo de 1872 é uma data de referência,
o Registro Civil observa ocorrência anual, os inventários de 1800–1880 são uma janela de
seleção, a HMD cobre Suécia desde 1751 e Chile desde 1992, e as amostras do IPUMS cobrem
1960–2010 em datas censais. O caso é resolvido por §2.4 e pelas janelas das fichas: cada
observação pertence ao período da fonte; o cruzamento entre fontes usa a interseção temporal e
geográfica declarada, a padronização de idade e a sensibilidade ao deslocamento das fronteiras;
sem interseção, não se compara. Ocorrência, registro e enumeração são datas diferentes e não se
substituem; uma pessoa ou um evento no limite do período é classificado pela data de ocorrência,
segundo regra registrada em HIS-02. Um ano sem censo é lacuna; se HIS-02 interpolar, o valor é
inferido, com método e incerteza. Na comparação com a vila, o ano 10 do ensaio E2 é tempo de
campanha e não uma data histórica; HIS-05 compara sem exigir datas idênticas, mas exige unidade,
idade, sexo e janela harmonizados e fronteiras declaradas. A comparação entre espaços ou regimes
com fronteiras diferentes não se faz por alinhamento forçado nem por soma de séries.

### 5.3 Choque observado só em uma série

O caso é resolvido por §2.7 e §4.2. O choque é registrado na série que o observa, com data,
unidade e intensidade. Na outra série, a exposição é **não observada**, não zero. A comparação
pré/pós usa apenas a série que mede o desfecho e o choque; a série sem registro não serve de
controle para um desfecho que não mede. O mesmo choque visto em duas séries é um único bloco, e
as duas medidas não são duas evidências independentes. O choque não calibra parâmetro de outra
série e não preenche desfecho não observado. A conclusão sobre o desfecho observado pode ser
parcial; a conclusão sobre o desfecho só medido na outra série é **inconclusivo** ou **fora do
universo**, nunca zero nem refutação. Simulações pareadas medem todas as consequências, mas a
projeção histórica continua mostrando só o que a fonte mostraria; o resultado da simulação não
substitui o desfecho histórico não observado.

## 6. Evidência dos critérios, limites e reversão

### 6.1 Evidência dos critérios de aceite

| Critério ou exigência | Onde está |
| --- | --- |
| Cada hipótese tem unidade, janela, referência simples e comparação fora do ajuste. | §3, matriz de visão geral (colunas de unidade/denominador, janela, referência simples e fora do ajuste); §3.1 a §3.10, campos com esses nomes; §2.1 e §2.3 definem a regra comum. |
| Lacunas e vieses dos registros recebem tratamento explícito. | §2.2 (tipos de ausência), §2.5 (lacunas, vieses e identificação parcial), §2.6 (preços), §2.7 (choques), §2.4 (fronteiras); campo "Lacunas e viés" em cada ficha; §4.2 e §4.3. |
| Pelo menos duas explicações compatíveis e a medida que as separa em cada padrão. | Tabelas "Explicações compatíveis e o que as separa" em §3.1 a §3.10, com duas a quatro explicações por hipótese. |
| Critérios de inconclusão. | §4.1 (estados), §4.2 (regras que produzem inconclusão), §4.3 (enfraquecimento contra inconclusão), §4.4 (reserva e bloqueio). |
| Lista de testes revisada com a seção que resolve cada caso. | §5, tabela e §§5.1 a 5.3. |
| Escopo das campanhas publicadas preservado; rubrica humana pendente. | §1.2, §6.2; nenhuma alteração em regras, campanhas, `eval/` ou avaliação humana. |
| Pré-registro antes de resultado e bloqueio por reserva vista. | §1.1, §2.1, §4.4; nenhum resultado da vila foi consultado. |

### 6.2 Limites e riscos

- **Ainda não há medição.** A vila não está implementada; este documento não mede 50 anos, não
  tem resultado da comparação histórica e não demonstra que qualquer hipótese se sustenta. A
  validade de 50 anos e o custo da reconstrução continuam em aberto.
- **Fontes são candidatas, não disponíveis.** Versão, licença, cobertura e termos de cada fonte
  estão em [fontes históricas](<historical-sources.md>) (HIS-01, 2026-12-18); a revisão
  independente mostrou uma fonte indisponível (LifeSim) e revisões móveis de código aberto. Sem
  fonte, a hipótese fica fora do universo ou inconclusiva.
- **A comparação mede plausibilidade, não prova a regra** (village §10, escolha 07). Um padrão
  compatível com o registro não identifica o mecanismo nem valida uma regra do motor; uma
  hipótese refutada não autoriza mudar parâmetro sem proposta separada.
- **Explicações rivais podem permanecer indistinguíveis.** Duas ou mais explicações compatíveis
  podem produzir a mesma previsão; nesse caso o relatório mantém as duas e não escolhe a mais
  atraente.
- **Séries agregadas não identificam motivações privadas.** Renda nacional, mortalidade
  nacional e censos não dizem por que uma pessoa agiu; isso pertence à perspectiva do simulador
  (village §5 e §6), não a uma estatística agregada.
- **Renda não absolve os outros desfechos.** Um acerto de renda não valida mortalidade, cuidado,
  coerção ou guerra; a reserva de uma vila não valida conflitos nacionais ou escravidão, que têm
  tarefas e reservas próprias (R12; escolha 07).
- **A rubrica humana continua pendente.** Nenhuma hipótese histórica substitui a avaliação
  humana de naturalidade nem as evidências de 17/12/2026; os limites da referência de conversa
  continuam os de [village-baseline](<village-baseline.md>).
- **O desenho pode faltar cobertura.** Se uma hipótese não tiver fonte, variável, categoria de
  idade, preço, choque ou painel, ela permanece em aberto. Isso não é prova de impossibilidade.
- **Custo e potência não são fixados aqui.** Os valores de $w$, $d$, sementes, número de
  fundações e potência serão congelados em HIS-04 antes da reserva; sem isso, o resultado não é
  confirmatório.

### 6.3 Reversão

Reverter o PR remove `docs/engineering/historical-validation.md` e os links acrescentados nos
documentos e no ROADMAP; restaura o estado anterior sem regras, dados, arquivos de `eval/` ou
campanhas migradas. Nenhuma campanha publicada, formato de sessão ou evidência de 17/12 é tocado.
Se uma hipótese ou fonte se mostrar inadequada depois, a correção é uma nota datada que a
remove ou a restrita, com motivo e registro de contaminação, não uma reescrita silenciosa. Se a
reserva for contaminada, descarta-se o bloco afetado e isola-se outra amostra (§4.4); se não
houver outra, a hipótese fica sem confirmação e as regras ativas permanecem as mesmas.

## 7. Referências

- [Produto](<../product.md>) e [direção da vila](<../product.md#9-direção-de-produto-para-a-vila>).
- [Contrato observável da vila](<../architecture/village.md>) (BASE-01), em especial §§4, 5, 7, 8
  e 10; [ADR 0033](<../architecture/adr/0033-village-and-world.md>).
- [Linha de base reproduzível da vila](<village-baseline.md>) e [avaliação](<evaluation.md>).
- [Pesquisa incorporada](<../planning/research-findings.md>), [revisão independente](<../planning/research-audit-2026-12-18.md>)
  e [caderno da vila](<../planning/village-vision.md>).
- Estudo: [R04](<../studies/AI-Fantasy-Pesquisa.md#r04--como-avançar-o-tempo-e-resolver-disputas>),
  [R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>),
  [R10](<../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>),
  [R12](<../studies/AI-Fantasy-Pesquisa.md#r12--o-que-a-história-consegue-testar>) e
  [R15](<../studies/AI-Fantasy-Pesquisa.md#r15--o-que-cada-narrador-pode-saber>).
- [Decisões](<../planning/decisions.md>) D-36 a D-43, [ROADMAP](<../../ROADMAP.md>) (E2, contrato
  de execução e DAG) e [PES-01](<../planning/prompts/PES-01.md>).
- Tarefas seguintes: [HIS-01](<../planning/prompts/HIS-01.md>), [HIS-02](<../planning/prompts/HIS-02.md>),
  [HIS-03](<../planning/prompts/HIS-03.md>), [HIS-04](<../planning/prompts/HIS-04.md>),
  [HIS-05](<../planning/prompts/HIS-05.md>) e [VIL-06](<../planning/prompts/VIL-06.md>).
