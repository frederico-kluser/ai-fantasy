# Protocolo de medição e orçamento da vila

> **BASE-03 · 2026-12-18.** Fixa como medir a modalidade `vila` antes de otimizar. O
> [contrato observável](<../architecture/village.md>), a
> [linha de base reproduzível](<village-baseline.md>), o
> [ADR 0033](<../architecture/adr/0033-village-and-world.md>) e os
> [protocolos de decisão](<../../ROADMAP.md#protocolos-de-decisão>) são a referência. Este
> documento não mede a vila, não implementa regras e não substitui a
> [ficha de orçamento](<../../eval/village/performance/budget-sheet.json>), que o mantém em
> forma legível por máquina. Os números de R16 e R05 são hipóteses de dimensionamento, não
> resultados.
>
> **VIL-03 · 2026-12-22.** O [piloto de um ano](<../evaluation/2026-12-22-vil-03-village-pilot.md>)
> mediu o perfil M1 USB e congelou as metas da ficha. O [registro de VIL-05](#17-registro-de-vil-05)
> usa UTC com precisão de milissegundos. A versão 1 continua comparando datas civis.

## 1. Escopo e referência

O protocolo governa a medição de campanhas da modalidade `vila`: tempo do motor, diagnóstico,
persistência, apresentação, limites por campanha, registro de E1 a E4 e proteção das amostras.
A referência de comparação é a linha de base de [village-baseline](<village-baseline.md>):
motor `0.12.0`, presets `0.1.0`, cenas douradas, coortes de 17/12 e a rubrica humana pendente.
O simulador de conversa e seus artefatos não são redefinidos nem medidos por este protocolo.

**Preservado.** Campanhas publicadas, `eval/golden`, `eval/social`, os relatórios de 17/12, a
linha de base e a rubrica humana continuam como estão. Nenhuma medição deste protocolo reescreve
uma campanha, um formato ou uma evidência anterior. Uma campanha publicada não é migrada nem
recalculada para caber em um orçamento novo.

**Fora do escopo.** Implementar a vila, escolher algoritmo, calibrar parâmetros, definir formatos
definitivos, chamar modelo, contratar inferência ou aprovar o retorno de cinquenta anos. O
[ADR 0033](<../architecture/adr/0033-village-and-world.md>) continua proposto; o parecer de
viabilidade continua aberto.

**Sinal de bloqueio.** Um orçamento derivado de uma única cena, de um único mês ocioso ou de uma
extrapolação sem piloto representativo não vale. **Retomada.** Exigir piloto representativo,
descrever a incerteza, repetir o caso afetado e anexar a evidência do novo piloto.

## 2. Unidades, tentativas e agregados

Uma **tentativa** (ou **volta**) é uma execução identificada de um item planejado, do início em
uma revisão fechada até um alvo declarado — um horizonte, uma retomada, uma consulta ou uma busca.
Toda tentativa tem identidade, unidade, semente, versões, perfil, limite aplicável, estado final e
causa de término. Uma tentativa iniciada nunca desaparece do relatório.

**Unidade independente.** Para inferência, a unidade é a fundação ou o bloco independente de
choques. Uma campanha, seus descendentes e seus ramos contam como uma história; repetições
técnicas, sementes da mesma fundação e janelas do mesmo ramo não aumentam o número efetivo de
unidades independentes. O piloto, o ajuste e a reserva são partições distintas (R12, R16).

| Grandeza | Unidade | Definição e denominador |
| --- | --- | --- |
| Tempo do motor — média | s por ano simulado (e ms por operação) | Soma do tempo puro das regras, fases, decisões, memória, fatos, direitos, saldos, recibos e hash lógico, dividida pelos anos simulados. Exclui diagnóstico, persistência e apresentação. Reportar separadamente a média das repetições e a média por tentativa; a média condicional aos concluídos é rotulada. |
| Tempo do motor — p95 | s por ano simulado (mesma unidade do tempo) | Percentil 95 pela posição `⌈0,95 × n⌉` da amostra ordenada, na mesma unidade e no mesmo conjunto pré-registrado. O denominador, `n`, censura e falhas acompanham o número. O p95 calculado só entre sucessos é condicional e nunca prova um limite (ver §9.3). |
| Pico de memória | MiB | Maior valor amostrado do processo no perfil, somando heap, buffers externos e páginas compartilhadas uma única vez; inclui workers e caches persistentes. É o máximo observado, não a média; registrar a amostragem e se a coleta foi forçada. |
| Bytes por ano | bytes por ano simulado (e GB decimais no texto) | Bytes lógicos canônicos e bytes físicos no disco por ano simulado: conteúdo, índices, instantâneos, diário, compressão e metadados. O conteúdo bruto e o comprimido são colunas separadas. É distinto do espaço acumulado de uma campanha de 50 anos. |
| Tempo de retomada | s | Intervalo da abertura de uma revisão fechada até o estado verificado e a agenda disponíveis, com p50 e p95 e separação entre frio e quente. O tempo de abrir o último ponto e o de abrir um ano antigo são linhas distintas. Exclui a apresentação e o relato. |
| Operações | operações por instante e por lote | Contagem determinística de operações do motor: entradas processadas, ondas, fases, crianças por ação e registros do lote. É a unidade do limite técnico declarado antes da execução. |
| Taxa de conclusão | % de tentativas, com numerador e denominador explícitos | Concluídas divididas por iniciadas, e concluídas divididas por planejadas. Censuradas e falhas permanecem no denominador. A cobertura de E3/E4 usa a mesma regra e também divide pelos casos planejados. |
| Custo de busca | operações, tentativas, ms e MiB de pico por história | Custo de cada tentativa de reconstrução, predição ou retomada, somado ao do orçamento da campanha. Tentativas fracassadas, esgotadas e repetidas entram no custo e na cobertura (R14, R16). |

A exposição do denominador é a pessoa-dia ou pessoa-ano efetivamente simulada; registrar
residentes, presentes, em trânsito e visitantes separadamente, como manda o contrato. Normalizar
o custo por pessoa-dia e por evento é obrigatório quando populações de 100, 200 e 300 são
comparadas. Números decimais de tempo não substituem a contagem de operações nem a ordem de
grandeza.

Para afirmar um p95 de retomada abaixo de um teto com 95% de confiança, são necessárias 59
tentativas independentes sem ultrapassagem: o limite superior unilateral é
`1 − 0,05^(1/59) < 5%`. Com ultrapassagens, usar intervalo binomial exato e declarar o resultado
inconclusivo até resolver a incerteza. Reabrir o mesmo arquivo em cache não fornece 59 cenários
independentes (R16).

## 3. Máquina de referência e ambiente

O protocolo usa dois perfis de ensaio, ambos com SSD local e o Node 24 fixado em `.node-version`.
O perfil de referência é o de desenvolvimento; o portátil é o mínimo publicado. Um resultado só
pode ser apresentado como orçamento publicado quando atende aos dois perfis. Não se misturam
medições de perfis diferentes na mesma linha.

| Id | Papel | Piso de hardware | Observação |
| --- | --- | --- | --- |
| `dev-8c-16g` | referência para congelar limites | 8 núcleos lógicos, 16 GiB de RAM, SSD local | É a máquina de referência do protocolo. Valores congelados aqui são a referência primária. |
| `portable-4c-8g` | mínimo publicado | 4 núcleos lógicos, 8 GiB de RAM, SSD local | Toda promessa de experiência ao usuário deve caber também neste perfil. |

Cada relatório registra o inventário factual do perfil: modelo e número de núcleos lógicos, RAM,
modelo e interface do disco, sistema de arquivos, sistema operacional e kernel, versão exata do
Node, número de workers, opções de GC, plano de energia, estado térmico, carga de fundo, espaço
livre e data. O perfil `dev-8c-16g` não é sinônimo de qualquer runner de CI: o CI é gate de
correção, não máquina de desempenho. Um computador diferente, um limite de energia ou uma opção
de runtime diferente cria outro id de perfil e uma linha nova na ficha; o anterior é preservado.

As medições de 17/12 rodaram em Ubuntu com Node 24.24.0 e só demonstram o comportamento daquela
rodada. A máquina de referência deste protocolo precisa ser publicada com o inventário completo
antes de congelar um limite. O passo de 16 ms com oito presentes continua sendo um alvo da cena
de conversa, não um orçamento da vila.

## 4. Perfis de densidade e horizontes

### 4.1 Perfis de densidade

A densidade de uma vila não se resume ao número inicial de moradores. O piloto mede o piso ocioso
e os picos de atividade no mesmo perfil de máquina e nos mesmos tamanhos iniciais. O perfil
`ociosa` sozinho nunca fixa um orçamento, porque esconde o custo de encontros, filas e transações.

| Id | Receita | O que exercita |
| --- | --- | --- |
| `ociosa` | Sem feira, encontros coletivos programados ou choques externos; só calendário, obrigações e rotina individual. | Piso de custo fixo, coleta de lixo, fila de agenda e manutenção de direitos. É obrigatório como um dos extremos, nunca como única fonte. |
| `rotina` | Um ano comum do cenário do piloto, com trabalho, obrigações, encontros e compras em frequência ordinária; o cenário é fixado e versionado. | Média de vida cotidiana; é a base para média e p95 anuais. |
| `feira` | Dia de feira com até 60 presentes — `60 × 59 / 2 = 1.770` pares possíveis (R04) — e as compras, ofertas e atenções que a regra permitir. | Pico de sociabilidade, atenção e transações simultâneas; pico de fila e de eventos por instante. O relatório registra presentes e pares realmente resolvidos, não só os possíveis. |
| `crise` | Choques concentrados, obrigações vencidas, mortes, ordens de despejo, decisões e coortes de pico no mesmo período. | Pico de trabalho por evento e de memória; é o dia de crise de VIL-03. |
| `cancelamentos` | Rotina ou feira com cancelamentos e reagendamentos que deixam entradas obsoletas na agenda. | Custo de obsoletos, reconstrução de fila e poda determinística; complementa o perfil de densidade, não substitui `ociosa` nem `feira`. |

O piloto de VIL-03 registra os valores observados de presentes (`k`), pares possíveis e
resolvidos, eventos por pessoa-dia, registros por pessoa-dia (`r`), participações em encontros
(`g`), bytes médios (`b`) e fração de choques. Esses valores substituem os parâmetros nominais
de R05 no relatório. A distribuição de densidades de 100, 200 e 300 iniciais inclui baixa e alta
atividade; a feira e a crise precisam aparecer em pelo menos um tamanho e no perfil de referência.

### 4.2 Horizontes e marcos

O calendário usa dias civis versionados e segundos inteiros. Os horizontes abaixo são medidas
de uma campanha fechada em uma revisão; o ano de 365 dias é a hipótese de contagem de R05/R16 e
o calendário real do cenário define os dias efetivos.

| Id | Duração simulada | Uso | Observação |
| --- | --- | --- | --- |
| `H-mês` | Um mês civil | E1; contrato do primeiro mês | O horário do dia 15 e o segundo seguinte são resolvidos pelo calendário; registrar os dias efetivos do mês. |
| `H-ano` | 365 dias · 31.536.000 s | Piloto de VIL-03 com 100, 200 e 300 iniciais | Medir `ociosa`, `rotina`, `feira` e `crise`, retomada fria e quente e diagnóstico ligado/desligado. |
| `H-década` | 3.650 dias · 315.360.000 s | Reabertura após dez anos; E3 cego e VIL-04/VIL-05 | Abrir uma revisão fechada de dez anos atrás; separar custo de restauração do custo de reconstrução de intervalo oculto. |
| `H-50` | 18.250 dias · 1.576.800.000 s | Meta de produto; VIL-05 e VIL-07 | Medir a primeira e a última década e o total da campanha; não extrapolar o último ano para o total. |

Os marcos de medição são a metade do primeiro ano (ramo restaurado no sexto mês em VIL-03), os
anos 1, 10 e 50 e, quando houver reconstrução, o início e o fim da janela. Em cada marco registrar
tempo e bytes acumulados e o incremento do intervalo. A primeira e a última década são
comparadas explicitamente em VIL-05; um crescimento de custo por ano é um resultado que se
reporta e se congela, não se esconde em uma média de cinquenta anos.

## 5. Custos separados: motor, diagnóstico, persistência e apresentação

Cada operação é atribuída a uma única camada. O tempo de uma campanha não é um único número:
motor, diagnóstico, persistência e apresentação têm unidades, donos e limites próprios. O
orçamento de campanha combina motor, diagnóstico (quando ligado) e persistência; a apresentação
é medida e reportada separadamente.

| Camada | Inclui | Exclui | Como medir |
| --- | --- | --- | --- |
| Motor | Calendário, fases, decisões, memória, fatos, direitos, saldos, agenda, fila, sorteios, hash lógico e recibos. | Codificação para disco, compressão, índice, fsync, rastro de diagnóstico, renderização, leitura e qualquer modelo. | Arnês externo ao motor, sem persistência e sem diagnóstico; contar operações; verificar hash, agenda e próximo sorteio. |
| Diagnóstico | Rastro de decisão, inspectores, rótulos por operação, coleta de candidatos e motivos. | Qualquer mudança de comportamento; ele é passivo. | Rodar os mesmos insumos, sementes e versões com e sem o rastro; confrontar hashes e cobrar a diferença. |
| Persistência | Codificação canônica, digest, compressão, blocos, índices, diário, commit, fsync, instantâneos, cópia e restauração. | Renderização, prosa, modelo e criação de fatos. | Arquivo real em SSD local; medir cada etapa, bytes escritos e lidos, latência fria e quente e retomada com verificação de hash. |
| Apresentação | Renderização no navegador, abertura de tela, projeção do observador, leitura e narração sob demanda. | Avanço da vila, agenda, direitos e sorteios. | Navegador e revisão fechada; medir p50/p95 de abertura e renderização; conferir que o estado não mudou. |
| Arnês | Chamadas de cronômetro, amostragem de memória, GC forçada quando declarada, coleta de contadores e gravação do artefato. | O trabalho útil das camadas. | Reportar o resíduo entre a soma das camadas e o tempo total observado. Custo não explicado é achado, não omissão. |

### 5.1 Procedimento de separação

1. Fixar cenário, fundação, versões, sementes e horizonte. Executar o replay de referência e
   registrar o hash de cada marco antes de qualquer medição.
2. Medir o **motor** em um processo sem arquivo de campanha, sem diagnóstico e sem apresentação.
   Usar um cronômetro monotônico externo; o motor continua sem ler relógio nem decidir por tempo
   de parede. Registrar operações, hash, agenda e próximo sorteio.
3. Ligar o **diagnóstico** com os mesmos insumos e sementes. Exigir igualdade de estado, hash,
   agenda e próximo sorteio. A diferença de tempo e de memória é o custo do diagnóstico; se a
   trajetória mudar, a variante é bloqueada, não promovida.
4. Medir a **persistência** em um diretório real no SSD, com o perfil registrado. Separar
   codificação, compressão, digest, commit, fsync, índice e instantâneo. Comparar o estado e o
   hash com a execução sem disco. Medir a **retomada** em processo novo e em processo quente,
   conferindo o estado restaurado e o próximo sorteio.
5. Medir a **apresentação** no navegador sobre a mesma revisão fechada, sem avançar a agenda.
   A leitura pode ser regerada e a prosa pode variar; os fatos, a agenda e os hashes não podem
   mudar. Narração e chamadas de modelo, quando houver autorização própria, têm custo, tempo e
   recibo separados e nunca entram no avanço da vila (D-37, ADR 0033).
6. Fechar a conta: `tempo total observado = motor + diagnóstico + persistência + apresentação +
   arnês`. Apresentar o resíduo. Percentis de camadas diferentes não são somados como se
   formassem uma garantia única (R05).
7. Guardar os artefatos brutos com hash e permitir repetir a mesma medição. Testes do protocolo
   usam dados sintéticos ou gravações; não dependem de rede, chave nem modelo real.

Ligar ou desligar diagnóstico, persistência ou apresentação não pode mudar a trajetória. A
demonstração de que a narração não altera o mundo pertence a NAR-07; aqui se exige apenas que a
sua medição fique fora das camadas do motor e não contamine o orçamento da campanha.

## 6. Limites por campanha, sem extrapolar a cena

O alvo de 16 ms a oito presentes mede um passo de conversa. A vila tem outro relógio, outro
estado e outros eventos: obrigações, colheitas, mortes, feiras, filas e transações ocorrem sem
jogador. Um passo de conversa não mede o custo de uma rotina de vida, e um ano simulado não se
deduz de um mês ocioso. O contrato de execução do ROADMAP já determina que a média e o p95 da
conversa não imponham um orçamento à vila.

O dimensionamento inicial de registros segue R05. Para `H = Σ N_d` habitantes-dia, `r` registros
por habitante-dia, `g` participações em encontros binários por habitante-dia, `m` registros por
encontro, `b` bytes por registro e `E_c` fatos coletivos adicionais:

```text
E = H(r + g m / 2) + E_c
B_bruto = E b
B_total ≈ c E b + I + ⌈E / K⌉ S + W + C
```

`c` é a razão comprimido/bruto, `I` os índices, `S` o instantâneo médio, `K` o intervalo entre
instantâneos, `W` o pico de arquivos de trabalho e `C` caches e diagnóstico. Os valores de R05 são
cenários de engenharia sem calibração, úteis para dimensionar o piloto, não para fixar um teto.
O ensaio de capacidade começa com 16 GB para 100 iniciais e 48 GB para 300, além de cópia e
migração. O espaço de uma campanha é medido, não deduzido da conta.

As hipóteses de R16 são o envelope inicial. Elas incluem decisões e persistência amortizada:
para 300 iniciais e 24 registros por pessoa-dia, 180 s por ano correspondem a cerca de 68,5 µs
por registro. A ficha separa, depois do piloto, a parcela do motor, do diagnóstico, da
persistência e do armazenamento.

| Perfil | 100 iniciais: ano / 50 anos | 300 iniciais: ano / 50 anos | Pico total | Retomar último / abrir ano antigo |
| --- | --- | --- | --- | --- |
| Portátil, 4 núcleos, 8 GiB | 120 s / 100 min | 360 s / 300 min | 1,5 GiB | p95 5 s / 30 s |
| Desenvolvimento, 8 núcleos, 16 GiB | 60 s / 50 min | 180 s / 150 min | 3 GiB | p95 2 s / 15 s |

**Limite declarado antes da execução.** Cada operação de cada campanha registra antes de começar:
perfil, horizonte, densidade, operações máximas por instante e por lote — ondas, fases, filhos por
ação, entradas processadas —, teto de tempo de parede e CPU, pico de memória, espaço em disco,
limite de retomada, política de falha e regra de parada. O limite de operações é determinístico e
reproduzível; os limites de tempo, memória, disco e latência dependem do perfil e só interrompem
entre instantes fechados, nunca decidem o resultado de uma regra (contrato §7.5). O relatório
mostra a operação, o perfil e o limite aplicado; um número sem unidade e sem operação não é
orçamento.

**O que VIL-03 mede.** O piloto de um ano roda 100, 200 e 300 iniciais em baixa e alta atividade,
nos dois perfis quando for reivindicar o alcance publicável, com cenários de feira e crise,
diagnóstico ligado e desligado, retomada fria e quente, ramo restaurado no sexto mês e métricas de
persistência e apresentação separadas. Seus relatórios trazem todas as tentativas e a incerteza.
**O que VIL-05 mede.** A validação de 50 anos aplica o orçamento congelado por VIL-03, mede a
primeira e a última década e compara o custo real com a ficha; qualquer ultrapassagem é relatada,
não apagada. VIL-07 recebe o resultado e os limites declarados, sem usar uma cena ou oito pessoas
como medida da vila.

## 7. Aquecimento, repetições, ordem e resumo

**Aquecimento.** Antes de medir qualquer condição, executar uma cena simbólica de referência de
oito presentes por 50 passos para estabilizar o JIT, descartada da análise, e uma passagem também
descartada da própria variante — um ano, ou o horizonte inteiro quando for menor — com sementes
excluídas do plano. Registrar o que foi descartado. Para tempo frio, usar processo novo e não ler
o arquivo alvo antes de iniciar o cronômetro; para tempo quente, reabrir no mesmo processo depois
de uma leitura. Se o cache do sistema operacional for esvaziado, registrar o método; sem isso,
chamar de "processo frio", não de "disco frio".

**Repetições técnicas.** Cada condição — perfil × população × densidade × horizonte × modo de
persistência — tem ao menos cinco repetições técnicas depois do aquecimento, com ordem alternada
e pré-registrada. Todas aparecem no relatório; repetições técnicas não aumentam o número de
unidades independentes. Para uma afirmação de cauda de p95, usar tentativas independentes, não
repetições técnicas: 59 tentativas independentes sem ultrapassagem dão limite superior de 95%
abaixo de 5% (R16); com ultrapassagens, usar intervalo binomial exato e manter inconclusivo até
resolver a incerteza. Para contraste entre braços, dimensionar pela variância pareada do piloto,
com a fórmula de R12 — por exemplo, desvio de 4 horas e efeito mínimo de 2 horas sugerem cerca de
32 pares, antes de ajustes — e nunca usar a reserva final para dimensionar.

**Ordem e aleatorização.** Pré-registrar a sequência de perfis, tamanhos, densidades, braços e
repetições com uma semente de permutação. Alternar os braços e as variantes em pares A/B, ABBA ou
quadrado latino quando couber; não executar todas as variantes A antes de todas as B. Não escolher
a melhor semente nem a melhor ordem após ver o resultado. Onde a avaliação for cega, ocultar do
avaliador o algoritmo e o cenário. Controles pareados preservam o prefixo e endereçam choques
comuns por ocasião; dentro do par, só o fator planejado varia.

**Resumo.** Guardar as observações brutas, não apenas médias. Por condição reportar `n`, censura
e falhas por classe, média, mediana, p95 com a posição usada, mínimo, máximo, pico de memória e
bytes por ano. Resumir repetições técnicas pela mediana das médias e a dispersão entre repetições;
usar o máximo observado para o pico de memória, com a amostragem declarada. O tempo por ano é
reportado também por tentativa e por pessoa-dia; o custo de uma campanha inteira é a soma das
camadas, não a soma de percentis. Valores decimais de tempo nunca escondem a contagem de
operações nem a taxa de conclusão.

## 8. Censura, classes de falha e limites

O contrato da vila (§7.5) define o efeito de atingir um limite técnico. O protocolo acrescenta as
classes de término e a contabilidade de cada tentativa. Um limite técnico nunca autoriza reduzir
o domínio prometido em silêncio, apagar morador ou transformar resultado incompleto em sucesso.

| Código | Classe | Tratamento e contagem |
| --- | --- | --- |
| `completed` | Tentativa concluída dentro do limite | Conta como concluída; só é declarada assim se `elapsedMs ≤ deadlineMs` e a verificação de estado/hash passou. |
| `censored-operator` | Pausa ou cancelamento do operador | Registrada como não concluída e explicada; se o plano exigia conclusão, a tentativa é refeita apenas pela regra pré-registrada. Não é falha do motor. |
| `censored-deadline` | Teto de tempo de parede ou CPU atingido | Interrompe entre instantes fechados; a última revisão íntegra fica legível; conta como não concluída e censurada, com tempo reportado como `≥` ao teto. |
| `censored-memory` | Limite de memória atingido | O processo para antes de publicar estado parcial; a revisão anterior prevalece; conta como não concluída e censurada; não se remove morador nem se reduz a população. |
| `censored-disk` | Disco ou cota de armazenamento atingido | Idem, com o ponto de parada e o custo registrados; repetir depois de corrigir ou reduzir o domínio declarado. |
| `censored-operations` | Teto determinístico de operações atingido | Aborta o lote com diagnóstico, preserva a revisão anterior e registra inconclusivo; não prova impossibilidade sem esgotar o domínio. |
| `failed-contract` | Estado impossível, identidade duplicada, perda sem causa, violação de perspectiva, prazo perdido, divergência de replay ou erro de esquema | Falha dura: suspender a variante, guardar o menor caso, restaurar o último manifesto íntegro e repetir os controles em cópia. Conta como falha e bloqueia promoção daquele domínio. |
| `failed-environment` | Queda de processo/energia, OOM não atribuível ao limite declarado ou erro do host | Falha de infraestrutura, reportada à parte e contada; não prova que o orçamento foi atendido. Repetir e anexar a evidência. |
| `failed-version` | Versão desconhecida ou incompatível | Recusar antes de alterar o arquivo; diagnosticar; conta como falha; nunca há leitura permissiva. |
| `notStarted` | Item planejado que não iniciou | Reportado com o motivo; entra no denominador de planejadas e na taxa de conclusão planejada. |

Uma execução interrompida por memória é o caso típico de `censored-memory`: o processo atinge o
limite declarado, o lote em curso é descartado como candidato, o relatório conserva a tentativa
com o custo e o ponto de parada, e a última revisão íntegra continua publicada. O limite não vira
"população ajustada" nem justifica remover moradores. Depois da correção, a repetição recebe
identidade nova ligada à original; a original não é apagada e o custo das duas entra no
relatório.

**Falha dura e recusa.** O primeiro erro duro suspende a variante até o caso mínimo ser
compreendido e o controle repetido em cópia. Um erro de custo, de orçamento ou de distribuição
rejeita apenas o domínio afetado quando a separação for demonstrável; não se pode declarar que o
orçamento foi atendido enquanto houver tentativa técnica não concluída. Recusas e falhas também
recebem recibo; reenviar a mesma operação com o mesmo identificador devolve o mesmo recibo e não
duplica efeito. Esgotar o orçamento é **inconclusivo**; só a prova suficiente de esgotamento do
domínio com massa zero declara **inviabilidade**.

## 9. Relatório, reconciliação e veredito

### 9.1 Conteúdo mínimo

Todo relatório de desempenho da vila contém: protocolo e versão; tarefa; hash do plano congelado;
perfil e inventário da máquina; versões de regras, presets, esquema, calendário e codecs; cenário,
fundação, ramo, sementes e horizonte; densidade e marcos; limites declarados de operações, tempo,
memória, disco e retomada; lista completa das tentativas planejadas com identidade, unidade,
desfecho, tempo, pico e causa; itens não iniciados com motivo; hashes inicial e final e intervalo
da primeira divergência; custos separados por camada; taxa de conclusão, censura por classe e
cobertura; artefatos brutos e como repetir; veredito e limitações. Relatos e prosa ficam fora do
estado e são identificados como apresentação.

### 9.2 Reconciliação

As igualdades abaixo valem para todo relatório e são conferidas antes de qualquer conclusão:

```text
planejadas = iniciadas + não iniciadas
iniciadas  = concluídas + censuradas + falhas
censuradas = soma das classes censuradas
falhas     = soma das classes de falha
```

A **taxa de conclusão primária** é `concluídas / iniciadas`; a **secundária** é
`concluídas / planejadas`. A **taxa de censura** é `censuradas / iniciadas`, com as classes
detalhadas. A **cobertura** de E3/E4 é `retornos válidos / tentativas planejadas` ou
`/ iniciadas`, sempre com numerador e denominador explícitos e com falhas e censuras no
denominador. Uma tentativa planejada ausente, uma tentativa não planejada, um id repetido ou um
item que sumiu da planilha tornam o relatório inválido. Não existe "só os retornos que
funcionaram".

### 9.3 p95, censura e a planilha que não pode ser editada

O p95 usa a posição `⌈0,95 n⌉` da amostra ordenada, a mesma convenção do painel de avaliação.
Quando há tentativa censurada por prazo, o tempo de conclusão dela é desconhecido e pelo menos o
teto; o p95 entre as concluídas é uma estatística **condicional aos concluídos** e não demonstra
que o orçamento foi atendido. O relatório deve mostrar o p95 condicional com o rótulo, a contagem
de censuradas e a taxa de conclusão; a decisão de orçamento exige o conjunto planejado completo e
sem tentativa técnica não concluída.

Remover da planilha uma volta que excedeu o prazo e recalcular o p95 só entre sucessos é
**recusado** pelo protocolo: a volta continua na lista com desfecho `censored-deadline` (ou classe
equivalente), o denominador a inclui, e o p95 recalculado só entre sucessos não substitui o
veredito. Trocar o desfecho de uma volta acima do prazo para `completed` também é recusado. Se a
volta precisa ser refeita, ela recebe nova identidade em uma nova execução; a primeira permanece.
O mesmo vale para cobertura de E3/E4: omitir retornos expirados do p95 ou da cobertura distorce a
conclusão e é recusado.

### 9.4 Veredito

"Limite atendido" exige todas as condições aplicáveis: todas as tentativas planejadas iniciadas e
concluídas; `elapsedMs ≤ deadlineMs` em cada uma; pico de memória e bytes por ano dentro do limite
congelado; retomada com o critério de 59 tentativas independentes sem exceder o teto; zero
violação de integridade; custo de busca e cobertura dentro do orçamento; e nenhuma censura ou
falha técnica no conjunto planejado. Se faltar alguma condição, o veredito é "não atendido" ou
"inconclusivo", com a condição faltante e a incerteza. Reduzir o domínio prometido depois de ver o
resultado exige decisão registrada e reserva nova; não se reescreve o limite congelado nem se
conclui por extrapolação de uma cena.

### 9.5 Validador e recusas executáveis

O contrato executável está em [scripts/eval/village-performance.ts](<../../scripts/eval/village-performance.ts>)
com os testes em [scripts/eval/village-performance.test.ts](<../../scripts/eval/village-performance.test.ts>).
`parseBudgetSheet` exige as linhas distintas de média, p95, pico de memória, bytes por ano e
retomada, com dono e unidade. `reservePlanSchema` exige `freezeDate ≤ reviewDate < openedAt`.
`reconcileVillageReport` confere o plano e o relatório e recusa: reserva ou hash divergente,
tentativa não planejada, repetida ou ausente, `completed` acima do prazo, limite declarado como
atendido com tentativa censurada, falha ou não iniciada. Os testes cobrem a planilha de exemplo,
as datas e a remoção/reclassificação da volta acima do prazo. Cenários extras de validação ficam
no [backlog de testes](<test-backlog.md>); a biblioteca é o ponto de entrada de VIL-03 e dos
relatórios de VIL-05.

Relatórios brutos e privados não entram no git nem em relatório público. O que se publica são
agregados, contagens, hashes, identificadores e limitações.

## 10. Ficha de orçamento

A ficha viva está em [eval/village/performance/budget-sheet.json](<../../eval/village/performance/budget-sheet.json>),
com `protocol: village-performance-v1`, revisão de 22/12/2026, os dois perfis da §3 e o perfil M1 USB. Cada
linha tem dimensão, unidade, responsável pela medição, revisor, hipótese inicial, fonte e campo
`frozen` preenchido por VIL-03. Os responsáveis são tarefas e papéis; a revisão de VIL-03 congela e a
VIL-07 confere o parecer. A ficha mantém **linhas distintas** para média, p95, pico de
memória, bytes por ano e tempo de retomada — este último separado em última revisão e ano antigo
—, além de diagnóstico, persistência, apresentação, operações, conclusão e busca.

| Id | Dimensão | Unidade | Responsável (mede) | Hipótese inicial e limite |
| --- | --- | --- | --- | --- |
| `engine-mean` | Tempo do motor — média | s por ano simulado | VIL-03 · motor | Envelope R16: 60 s/ano (100) e 180 s/ano (300) no dev; 120 s/ano e 360 s/ano no portátil. Inclui decisões e persistência amortizada; a média congela em VIL-03. |
| `engine-p95` | Tempo do motor — p95 | s por ano simulado | VIL-03 · motor | R16 não fixa p95 separado; o envelope é referência provisória. Congelar com o piloto; cauda exige amostra própria (59 tentativas independentes sem exceder o teto). |
| `campaign-mean` | Campanha de 50 anos — média | min por campanha | VIL-03 · VIL-05 · motor | 50 min (100) e 150 min (300) no dev; 100 min e 300 min no portátil (R16). Medir a primeira e a última década. |
| `campaign-p95` | Campanha de 50 anos — p95 | min por campanha | VIL-05 · motor | O prazo de campanha de R16 é o teto provisório; p95 separado congelado em VIL-03. |
| `diagnostic` | Diagnóstico — custo adicional | s por ano simulado (com − sem) e % do motor | VIL-03 · VIL-05 · instrumentação | Passivo, com estado, hash, agenda e próximo sorteio iguais; custo medido e incluído no envelope quando ligado. Sem número em R16. |
| `persistence` | Persistência — codificação, compressão, índice, commit e fotos | s por ano simulado (p50 e p95) e MiB/s | ARQ-03 · VIL-03 · persistência | Parcela do envelope de 180 s/ano para 300 iniciais a 24 registros/pessoa-dia (cerca de 68,5 µs por registro); medir cada etapa. |
| `memory-peak` | Pico de memória | MiB (pico somado, sem dupla contagem) | VIL-03 · VIL-05 · runtime | 1,5 GiB no portátil; 3 GiB no dev (R16). Heap, buffers externos, workers e páginas compartilhadas uma vez; máximo observado. |
| `bytes-year` | Bytes por ano | bytes por ano simulado (GB decimais no relatório) | ARQ-03 · VIL-03 · persistência | R05 central (24 registros/pessoa-dia, 256 B): 0,224 GB/ano (100) e 0,673 GB/ano (300) brutos, sem fotos, índices, cópia ou compressão. Não é meta; medir conteúdo real e reportar p95. |
| `storage-campaign` | Espaço de campanha de 50 anos | GB por campanha | ARQ-03 · VIL-05 · persistência | 16 GB (100) e 48 GB (300) (R16), incluindo conteúdo, índices, instantâneos e diário. Cópia e migração à parte. |
| `restore-latest` | Retomada — última revisão | s (p95 frio) | ARQ-03 · VIL-03 · persistência | p95 ≤ 2 s (dev) e ≤ 5 s (portátil) (R16), com verificação de hash e próximo sorteio. |
| `restore-old` | Retomada — abrir ano antigo de dez anos | s (p95 frio) | ARQ-03 · VIL-03 · persistência | p95 ≤ 15 s (dev) e ≤ 30 s (portátil) (R16). Reconstrução de intervalo oculto é custo de E3/RET-07, não este tempo. |
| `presentation` | Apresentação — abertura, renderização e leitura | ms por abertura/renderização (p95) | OBSERV-01 · ENT-04 · site | Fora do envelope da campanha; medir no navegador sobre revisão fechada, sem alterar estado. Sem número em R16; congelar com a avaliação de uso. |
| `operations` | Limite técnico determinístico | operações por instante e por lote | TEM-05 · VIL-03 · motor | Declarado por perfil e operação antes da execução; R04 usa 64 ondas e 65.536 entradas por instante como parâmetros iniciais de teste. |
| `completion` | Conclusão e censura | % de tentativas, com contagens por classe | VIL-03 · VIL-05 | Todas as tentativas contam; limite atendido sem tentativa técnica não concluída. E3: 299 histórias independentes sem falha para < 1% (limite superior de 95%); retomada: 59 sem exceder o teto. |
| `search` | Custo de busca de E3 e E4 | operações e tentativas por história; MiB de pico | RET-07 · APR-03 · REG-06 | Bancada inicial de E3: 64 tentativas, 128 partículas quando aplicável e 10.000 retrocessos por componente; ajustar na bancada e congelar antes da validação. |

A tabela acima preserva as hipóteses iniciais. A ficha recebeu os limites de VIL-03,
`freezeDate`, `reviewDate` e o hash do relatório do piloto. A média e o p95 do motor, o pico de
memória, os bytes por ano e cada tempo de retomada não podem ser deduzidos uns dos outros. O
espaço de uma campanha de 50 anos é reportado junto com os bytes por ano, mas não é o mesmo
número: um é taxa, o outro é volume acumulado. O tempo de retomada de um ano antigo não se
confunde com o tempo de reconstruir um intervalo oculto.

## 11. Congelamento com o piloto antes do ensaio final

1. **Separar o piloto.** VIL-03 registra antes de coletar: cenário, fundações, sementes, perfis,
   densidades, horizontes, versões, limites provisórios, regra de análise e datas. O piloto é
   representativo: inclui 100, 200 e 300 iniciais, baixa e alta atividade, feira e crise, retomada
   fria e quente, diagnóstico ligado e desligado e o ramo restaurado no sexto mês. O piloto não
   entra na reserva final e suas sementes não são reaproveitadas.
2. **Medir a distribuição.** Coletar as repetições e todas as tentativas conforme §§6–9.
   Reportar média, mediana, p95, pico de memória, bytes por ano, cada tempo de retomada, taxas de
   conclusão e censura e a incerteza. Calcular a variância pareada e o custo por pessoa-dia e por
   operação. Se o piloto for só ocioso ou uma única cena, o congelamento é bloqueado.
3. **Derivar os limites.** Para cada linha da ficha, fixar o limite a partir do intervalo do
   piloto e do envelope de R16; se o envelope não for atingido, registrar a redução do domínio
   prometido ou corrigir o gargalo e repetir o protocolo antes do ensaio final. Não se ajusta o
   limite depois de ver a reserva. Registrar o limite, a data de congelamento, a data de revisão,
   o hash do relatório de evidência e quem congelou.
4. **Revisar antes de abrir a reserva.** A revisão confere: linhas distintas e completas; dono e
   unidade; piloto separado; nenhuma semente da reserva usada; datas de congelamento e revisão
   estritamente anteriores à abertura; perfis e inventário; limites de operações, tempo, memória,
   disco e retomada; semente de aleatorização e cegamento; tamanho amostral e potência calculados
   com o piloto; classes de falha e regras de parada; escopo, hash e custódia da reserva.
5. **Congelar e só então abrir.** Registrar `freezeDate` e `reviewDate`; só depois registrar
   `openedAt` e o primeiro acesso. A condição verificada é `freezeDate ≤ reviewDate < openedAt`
   (datas ISO, ambas estritamente anteriores à abertura). Sem essa ordem, o validador recusa o
   plano e a reserva não é aberta. A revisão não pode ser feita depois do acesso para legitimar
   uma decisão já vista.
6. **Ensaio final e depois.** VIL-05, sob o parecer de VIL-07, abre a reserva uma vez e aplica o
   orçamento congelado. Se falhar, o relatório mostra a falha, a taxa de conclusão e a censura;
   corrigir o gargalo e
   repetir com protocolo e reserva novos, ou reduzir o domínio declarado com decisão registrada.
   O orçamento anterior, o relatório do piloto e as evidências continuam no histórico. Mudar uma
   linha congelada exige nova versão do protocolo/ficha e nova reserva; não se edita a anterior.

O congelamento é o que separa o piloto do ensaio final. As datas de congelamento e revisão são
registradas antes do acesso a cada reserva; um relatório ou reserva com data ausente, invertida
ou igual à abertura é recusado pelo protocolo e pelo validador.

## 12. Proteção das amostras e datas das reservas

**Partição.** Piloto, ajuste e reserva são partições separadas por história inteira, incluindo
descendentes e ramificações. A unidade independente é a fundação ou o bloco independente de
choques, nunca a linha da planilha, a semente ou a janela. Uma fundação não pode aparecer em duas
partições; duas sementes da mesma fundação não são duas unidades. Onde a versão do motor mudar, a
chave da história é preservada para permitir comparação, mas a reserva antiga não é reaberta como
nova.

**Registro de reserva.** Cada reserva tem `reserveId`, protocolo e versão, `planHash`, escopo
(fundações, regiões, tempo e janelas), unidade independente, lista de itens planejados,
`freezeDate`, `reviewDate`, `openedAt`, responsável, custódia e registro de acesso. O plano é
congelado e o hash verificado no início do relatório; o validador exige que o relatório corresponda
ao plano. As datas de congelamento e revisão precedem o acesso; qualquer acesso anterior, mesmo
para "espiar" o desempenho, contamina a reserva e exige declaração e reserva nova.

**Cegamento e aleatorização.** Em E1–E4, sortear a ordem dos braços e ocultar do avaliador o
algoritmo e o cenário quando possível; não escolher a melhor semente. Em E3, ocultar do
reconstrutor as escolhas e a fita de referência; em E4, não fornecer totais futuros ao candidato
que prevê e usar reserva própria para a transição região–mundo. O plano de análise, as exclusões
técnicas e a família de testes são registrados antes da primeira amostra confirmatória.

**Sem edição posterior.** Relatórios brutos, contagens, tentativas, censuras e falhas não são
apagados nem reclassificados depois de vistos. Uma tentativa repetida recebe identidade nova e o
relatório conserva a original. Se houver contaminação, versão errada ou violação de custódia,
registrar o fato, excluir a reserva da conclusão confirmatória e abrir outra com data nova;
nunca se declara sucesso ou cobertura sobre a parte que sobrou.

## 13. Registro de E1 a E4 antes das amostras de confirmação

### 13.1 Campos comuns do registro

Antes da primeira amostra de confirmação, cada protocolo registra um documento versionado com:
identificador e versão; tarefa e pergunta; hipótese rival; cenário, fundação, versões e hashes de
regras, presets, esquema e calendário; unidade independente e exposição; braços, controles e
contraste; métrica primária, unidade e denominador; efeito mínimo e regra de decisão, inclusive
para resultado nulo ou inconclusivo; tamanho amostral e potência calculados com o piloto; perfis
de máquina, limites de operações, tempo, memória, disco e retomada; custos de busca e picos
esperados; aleatorização, ordem e cegamento; classes de falha, censura e regras de parada;
partição piloto/ajuste/reserva, `planHash`, `freezeDate`, `reviewDate` e `openedAt`; estimador,
intervalos por blocos, multiplicidade e análise; artefatos e como repetir. Nenhum campo é
preenchido depois de ver a reserva.

### 13.2 E1 — Um mês com dois lares

- **Pergunta e controles.** A data do recebimento muda os acontecimentos pelas regras de
  liquidação ou pela ordem de processamento? Dois lares, casa alugada de um pelo outro, trabalho,
  lazer combinável, prazo e encontro com retratação; salário contratado de 9, obrigação de 7,
  caixa inicial zero. Cruzar grade de referência e heap; salário no prazo ou um segundo depois;
  retratação entregue ou ausente; execução contínua ou restaurada depois do dia 15; leitura
  ausente, frequente ou com falha simulada; duas ordens de inserção. São 96 combinações
  determinísticas por cenário, além do mês autônomo em série separada.
- **Unidade independente.** Os 96 casos dirigidos são cobertura combinatória, não 96 histórias
  independentes; o mês autônomo usa a fundação ou o bloco de choques como unidade. Exigir
  igualdade exata de fatos, recibos, crenças visíveis, agenda e próximo sorteio nas variantes
  equivalentes; nas intervenções, comparar o prefixo até a mudança e a cadeia de consequências.
- **Efeito mínimo e decisão.** Para o caso dirigido, o efeito é a própria igualdade semântica ou o
  primeiro desvio, sem inferência estatística. O mês autônomo que estimar frequência declara
  efeito mínimo e potência antes da reserva; uma conduta nunca observada não confirma
  naturalidade. Registrar caixa, reserva, obrigação, vigência, tempo sem moradia, horas de lazer
  e trabalho, autor, ouvintes e crenças.
- **Máquina, aleatorização e custos.** Rodar no perfil de referência e, se houver promessa de
  experiência, no portátil; declarar limites de operações, tempo e memória por caso. Sortear a
  ordem das variantes e inserções, sem escolher semente. Medir pico e tempo por mecanismo; até
  96 meses equivalentes por cenário mais restauração e I/O. Não usar a reserva de frequência para
  os casos dirigidos.
- **Falhas, censura e reserva.** Falha determinística bloqueia mais sementes até a correção;
  interrupção por limite usa as classes do §8 e conta como tentativa. Guardar os casos dirigidos
  fora do denominador da frequência autônoma; reservar as sementes e fundações do mês autônomo e
  congelar o plano antes de abri-la.

### 13.3 E2 — Uma venda e uma inovação

- **Pergunta e desenho.** No caso de ECO-09, fixar dívida, transferência e cláusula que preserva
  o emprego; variar a notícia recebida por Tomás. Até a informação chegar, a avaliação privada
  dele é a mesma; saber da cláusula permite rever o conflito sem impor perdão. Em VIL-06,
  compare por fundação a disponibilidade da técnica de moagem no ano 10: primeiro uma repetição
  idêntica A/A; depois um par sob controle privado e um par sob controle comum; dentro de cada
  par, só a oferta varia; prefixo igual e choques comuns endereçados por ocasião; adoção é
  escolha posterior.
- **Unidade independente.** Fundação (ou par fundação × regime); a história inteira, incluindo
  descendentes e ramos, é uma unidade. O par A/B não é duas fundações independentes para a
  variância; a estimativa de diferença pareada usa o par. A série autônoma inclui histórias sem
  venda e sem adoção.
- **Medida e efeito mínimo.** Primária: horas semanais de lazer por pessoa exposta nos lares
  trabalhadores, anos 11–15; reportar coorte inicial, sobreviventes, saídas, entrantes e
  pessoa-tempo. Comparar oferta menos controle no mesmo regime e subtrair a diferença entre
  regimes. Acompanhar até o ano 50 aprendizagem, produtividade, preço nas trocas realizadas,
  renda líquida, jornada e cuidado, dívida, consumo, moradia, concentração, mobilidade e efeitos
  sobre compradores, com primeiro desvio e incerteza por grupo. O efeito mínimo de planejamento é
  de 2 horas semanais; com desvio de 4 horas, cerca de 32 pares, e com 8 horas, cerca de 126,
  antes de ajustes; corrigir multiplicidade. Se o intervalo comportar danos e benefícios
  relevantes, classificar como inconclusivo.
- **Máquina, aleatorização e custos.** Medir nos dois perfis; cada tamanho, dois regimes e dois
  braços custam `4n` campanhas, mais A/A (com 32 fundações em cada um dos dois tamanhos, 256
  campanhas de 50 anos antes dos controles, conforme R12). Orçar pico de memória, tempo e busca de
  campanhas a partir do piloto; não incluir apresentação por modelos. Sortear a ordem dos braços e
  cegar o avaliador; preservar os pares e choques comuns.
- **Falhas, censura e reserva.** Reportar todas as fundações, inclusive as sem adoção, as
  interrompidas e as falhas; conservar o resultado nulo. O piloto dimensiona, mas não entra na
  reserva. Congelar hipótese, efeito mínimo, tamanho e análise antes de abrir a reserva; se o poder
  for insuficiente em um grupo, declarar a evidência daquele grupo inconclusiva.

### 13.4 E3 — Reconstrução

- **Fases e unidade.** A fase exata pertence a RET-00 (ano, dez anos, ponte binária e trinta dias
  com os casos de R14); a fase cega pertence a RET-07. A unidade independente é a história direta
  ou a fundação; várias pontes, janelas e ramos da mesma fundação não aumentam `n`. A campanha de
  cobertura (uma tentativa de retorno por fundação sob orçamento) é separada da subamostra
  estratificada de diversidade.
- **Controles.** Casos exatos e massas de referência; controle separado com a fita completa de
  sorteios; comparação entre referência gulosa, rejeição limitada e híbrido com o mesmo orçamento
  de operações; ordem de consulta e de leitura invertida; horizontes de um mês, um ano e uma
  década, baixa e alta dependência externa, períodos comuns e crises. Integridade: zero violação
  de identidade, elegibilidade, causalidade, saldo ou perspectiva; cada dia vivo coberto,
  inclusive inatividade; duas ordens devolvem o mesmo trecho.
- **Qualidade, efeitos mínimos e decisão.** Estimar a distribuição de eventos ocultos com
  múltiplas pontes; medir perda de Brier, calibração, variação total, diversidade, suporte
  perdido, parentesco, cuidado, renda, durações e comportamento posterior. Como hipótese inicial:
  limite superior unilateral de 95% abaixo de 1% de falha técnica entre casos viáveis — com zero
  falhas são necessárias 299 histórias independentes — e variação total primária até 0,05, sem
  piora de Brier acima de 0,01 contra o controle válido. Um erro de integridade bloqueia o
  domínio. Diferenciar sucesso, inviabilidade provada, inconclusivo por orçamento e erro de
  versão/contrato; nunca publicar fração do intervalo.
- **Máquina, busca e picos.** Declarar perfis, operações máximas por tentativa, tempo, memória,
  disco e latência; medir curvas por orçamento e o custo da verificação. Bancada inicial: até 64
  tentativas, 128 partículas quando aplicável e 10.000 retrocessos por componente, ajustados na
  bancada e congelados antes da validação. Registrar pico de memória e tentativas fracassadas; a
  busca esgotada dentro do orçamento é inconclusiva. Sortear a ordem das variantes e cegar o
  avaliador; manter a fita e as chaves ocultas fora do alcance do reconstrutor.
- **Falhas, censura e reserva.** Cobertura e p95 incluem falhas, censuras e tentativas expiradas
  no denominador; "só os retornos que funcionaram" é recusado. Guardar a revisão anterior quando
  o orçamento acaba, registrar a tentativa e o custo, e abrir a reserva uma só vez depois de
  congelar caso, exposição, hipótese rival, efeito mínimo, limites e análise. Amostras da mesma
  história não contam como novas fundações.

### 13.5 E4 — Região, retorno e cadeia até o planeta

- **Desenho e unidade.** Dois municípios, viajantes e trocas; referência toda detalhada, mesmas
  entradas autorizadas e mesmos choques. Comparar persistência, coortes, tabelas condicionadas
  com e sem rede, regressão, árvore e, somente se justificado, perceptron multicamadas
  quantizado. A unidade independente é a fundação/história regional; janelas e ramos da mesma
  história não multiplicam `n`; a reserva é formada por bloco de região e tempo.
- **Horizontes e controles.** Avaliar margens futuras sem ver o resultado real; usar E3 com margens
  corretas; reconstruir as margens previstas e medir a década posterior. Horizontes de 1, 2, 5, 10
  e 50 janelas com duração declarada. Preservar transições impossíveis com probabilidade zero e
  usar detalhe ou recusa explícita em todos os controles fora do suporte. Separar municípios,
  grupos sub-representados e migrantes; reportar quantis, extinção, adoção, fluxos brutos e
  líquidos, rejeições, abstenções e massa descartada. Sortear a ordem dos candidatos e das janelas
  e cegar o avaliador ao método; não escolher semente ou janela pelo resultado.
- **Efeitos mínimos e decisão.** Contra a melhor referência simples viável: redução de perda de
  pelo menos 10%, com intervalo pareado de 95% excluindo ganho zero, variação total primária até
  0,05 e piora por grupo de até 0,02, sem violação. Para substituir o detalhe por agregação, o
  limite inferior do intervalo para a economia total deve superar 20%, mantendo a espera fria no
  orçamento. Congelar por perfil antes de abrir a reserva; se a referência simples já satisfaz,
  preferi-la. Erro de um estágio não se anula por erro de sinal contrário em outro.
- **Máquina, busca e picos.** Medir tempo de predição, certificação, retorno e espera fria nos
  perfis, com pico de memória e disco; separar treino e campanha. Orçar `n` fundações, variantes e
  retornos; calcular potência por reamostragem das fundações do piloto antes de lacrar a reserva.
  Custo de busca, abstenções e cobertura entram no relatório. Não aprender o planeta diretamente
  de cidades nem certificar escala nova com os dados que escolheram o resumo.
- **Falhas, censura e reserva.** Registrar integridade, deriva, extrapolação, teto rompido e
  recusas; violação de integridade ou domínio sem suporte retira a variante daquele domínio. A
  reserva da transição região–mundo é outra e anterior ao acesso; combinar os mesmos cuidados dos
  §§9–12. O limite é congelado por perfil antes de abrir a reserva e comparado ao orçamento total,
  incluindo certificação e retornos.

### 13.6 Regras comuns dos quatro protocolos

Parar ao primeiro erro duro; contar toda interrupção e seu motivo; divulgar dispersão e intervalo
de confiança por blocos e diferenças pareadas; não escolher a melhor semente; manter separados
piloto, ajuste e reserva; não usar a reserva para calibrar; publicar resultado nulo, inconclusivo
e falha; não chamar modelo nem gastar inferência sem autorização própria; e não concluir nada
sobre naturalidade ou credibilidade sem a rubrica humana correspondente. Se faltar potência em um
grupo, dizer que a evidência daquele grupo é inconclusiva. A unidade de comparação é a fundação
ou o bloco independente de choques, não a linha da planilha.

## 14. Casos da lista de testes

| Caso | Como o protocolo resolve | Seção |
| --- | --- | --- |
| **Vila ociosa e dia de feira** | Os dois são perfis de densidade obrigatórios e extremos. `ociosa` mede o piso de calendário e obrigações, mas nunca é a única fonte do orçamento; `feira` mede o pico de pares, atenção, filas e transações, com o número real de presentes e pares resolvidos. A ficha e o piloto separam esses custos por perfil e densidade. | §4.1, §6, §7 e §10 |
| **Reabertura após dez anos** | O horizonte `H-década` e o critério de retomada distinguem a abertura fria de uma revisão fechada de dez anos atrás do tempo de reconstruir um intervalo oculto. A ficha tem linha própria `restore-old` (p95 ≤ 15 s no dev e ≤ 30 s no portátil, R16), separada de `restore-latest`; o relatório informa data, hash, versão e tentativas. Reconstrução oculta é custo de E3/RET-07, não deste tempo. | §4.2, §5, §9 e §10 |
| **Execução interrompida por memória** | Vira `censored-memory` (§8): o lote em curso é descartado, a última revisão íntegra fica legível, a tentativa permanece no denominador com custo e ponto de parada, a taxa de conclusão e a censura aparecem no relatório e a repetição recebe identidade nova. Não se apaga morador nem se declara o orçamento atendido. | §6, §8, §9.2–§9.4 e §10 |
| **Remover da planilha uma volta que excedeu o prazo e recalcular o p95 só entre sucessos** | O protocolo **recusa**: a volta acima do prazo é `censored-deadline`, não pode ser apagada nem reclassificada como `completed`; o p95 entre concluídas é condicional e não prova o limite; o veredito exige o conjunto planejado completo; o validador rejeita relatório com tentativa ausente, fora do plano, acima do prazo ou com limite declarado atendido havendo censura/falha/não iniciada. Refaça a volta com identidade nova ou repita o caso com plano novo; a primeira evidência permanece. | §8, §9.2–§9.5 e §12 |

## 15. Evidência dos critérios e decisões locais

| Critério de BASE-03 | Onde está |
| --- | --- |
| A ficha distingue média, p95, pico de memória, bytes por ano e tempo de retomada. | §10, linhas `engine-mean`, `engine-p95`, `memory-peak`, `bytes-year`, `restore-latest` e `restore-old`; a ficha JSON conserva as mesmas linhas; o validador exige as linhas distintas. |
| Define como congelar os limites com o piloto antes do ensaio final. | §11 (passos 1–6, datas e revisão), §6 (limites declarados e piloto representativo), §12 (partições) e validador de datas. |
| O relatório reconcilia todas as tentativas, mostra censura e taxa de conclusão; datas de congelamento e revisão precedem o acesso a cada reserva. | §9.2–§9.4 (igualdades, taxas, cobertura e veredito), §12 (registro e datas), §8 (classes), §9.5 e `scripts/eval/village-performance.ts`; testes em `scripts/eval/village-performance.test.ts`. |
| Lista de testes revista e apontada. | §14. |

Decisões locais tomadas por falta de número explícito no prompt ou no contrato:

- O perfil `dev-8c-16g` é a máquina de referência; `portable-4c-8g` é o mínimo publicado. CI não
  é máquina de desempenho e não congela limites.
- O "prazo por ano" de R16 foi tratado como envelope externo da campanha, incluindo decisões e
  persistência amortizada; a ficha separa as parcelas e só VIL-03 congela os limites internos.
  Nenhum valor de R16 foi promovido a resultado medido.
- O p95 usa a posição `⌈0,95 n⌉` do painel de avaliação; o p95 entre concluídas é condicional e
  nunca substitui o veredito com censura. A taxa primária é concluídas/iniciadas e a secundária,
  concluídas/planejadas.
- A ordem das datas é `freezeDate ≤ reviewDate < openedAt`, com datas ISO; congelamento e revisão
  precisam preceder a abertura. A mesma regra foi implementada como esquema do plano de reserva.
- O aquecimento usa uma cena simbólica de oito presentes por 50 passos, descartada, e uma
  passagem descartada da variante; tempo frio exige processo novo e ausência de leitura do arquivo
  alvo, e o cache do sistema operacional só é chamado de frio se houver método registrado.
- A ficha legível por máquina fica em `eval/village/performance/budget-sheet.json`; o contrato
  executável (esquemas e reconciliação) fica em `scripts/eval/village-performance.ts`. A ficha
  humana e a resolução dos casos ficam neste documento.
- A contribuição de diagnóstico, persistência e apresentação é medida em separado; a narração e
  a inferência não entram no avanço nem no envelope de campanha, e sua execução paga continua
  dependendo de autorização própria.

## 16. Preservação, limites e reversão

- **Preservado.** Campanhas da modalidade de conversa, formatos, leitores, cenas douradas, coortes
  de 17/12, relatórios da rodada anterior e a rubrica humana pendente. Nenhum artefato publicado
  é reescrito, migrado ou reavaliado por este protocolo. O motor de conversa e o passo de 16 ms
  continuam regidos por suas versões; a vila não importa esse orçamento.
- **Limites.** Este documento fixa o protocolo, não mede a vila. As hipóteses de R16/R05 são
  dimensionamento inicial. VIL-03 registrou a incerteza do piloto e VIL-05 só aplica as metas
  depois do registro de acesso. Naturalidade, plausibilidade histórica, retorno e viabilidade de
  cinquenta anos continuam sem parecer. Nenhuma inferência paga é autorizada por BASE-03.
- **Reversão.** Reverter o PR que introduziu este protocolo restaura os documentos, a ficha e o
  validador anteriores, sem migrar dados nem alterar campanhas publicadas. Se uma medição futura
  mostrar que o protocolo precisa mudar, abre-se nova versão (`village-performance-v2` ou
  superior), preservando a ficha, as reservas e os relatórios da versão anterior; reservas já
  abertas não são reabertas com regra nova. Em uma divergência, impede-se a promoção da
  combinação afetada, guarda-se o menor caso e repete-se o controle em cópia.

## 17. Registro de VIL-05

A [análise prévia](<village-pilot-analysis.md>) e a
[medição](<../evaluation/2026-12-22-vil-03-village-pilot.md>) sustentam a
[ficha congelada](<../../eval/village/performance/budget-sheet.json>).
O [plano de reserva](<../../eval/village/performance/reservation-plan-v2.json>)
mantém hipóteses, limites e evidências separados dos resultados que virão.
O [ADR 0077](<../architecture/adr/0077-village-pilot.md>) introduz o registro
`village-performance-v2` para VIL-05. As regras das seções 1 a 16 continuam
valendo. Para essa reserva os instantes usam UTC com três casas decimais
e sufixo Z. Não há conversão de registros antigos.

### Condições fixas

Usar uma fundação da rotina em cada extremo, com as regras da revisão
integrada de VIL-04. Preservar os dois blocos inteiros, os descendentes
e os retornos. O perfil de crescimento deve ser identificado antes do
primeiro acesso. As outras dez chaves alocadas no espaço de confirmação
ficam excluídas. Não se pode trocá-las por um resultado lento ou extinto.
A carga não inclui modelos. Em cada ano comparar saldos, fluxos, decisões,
hash lógico, agenda, sorteio e população. Destacar os anos 1 a 10 e 41 a
50. Uma extinção endógena recebe o diagnóstico natural correspondente.

| Modo | Intervenção sobre a mesma trajetória |
| --- | --- |
| CONTINUOUS | Avançar continuamente sem leitor e sem gravação externa. |
| PUBLISH | Gravar as revisões em mídia real e manter o leitor desligado. |
| REOPEN | Retomar de dados verificados nos anos 10 e 49 e abrir uma revisão de dez anos atrás. |
| DIAGNOSTIC | Ligar o rastro frequente ao longo da campanha. |
| DECADE_VIEW | Inspecionar o fim de uma década, desligar e conferir também a agenda do ano seguinte. |
| FAILED_READER | Simular um erro explícito no leitor, manter o mundo e confrontar os cortes. |

O [gerador da ordem](<../../scripts/eval/pilot-reserve.ts>) usa 25079
para permutar os modos, roda a lista em cada repetição e inverte a ordem
entre os tamanhos. Alterna o primeiro tamanho a cada rodada. As 60
tentativas são controles de engenharia. Dois blocos não suportam uma
alegação de cauda. Não há avaliador humano nem inferência de naturalidade.
Identificar à parte as referências e os aquecimentos descartados. Referência
e medidas pertencem ao mesmo acesso exclusivo. Usar chaves de aquecimento
externas à confirmação.

### Custódia e parada

O responsável de VIL-05 confere a integração da ficha e o registro de
revisão. Verifica os hashes SHA-256 da ficha, plano, evidência e lista
ordenada, incluindo a quebra de linha final. Confirma os limites
antes de gerar qualquer entrada. Registrar o primeiro acesso em arquivo
privado de criação exclusiva, exigir `frozenAt ≤ reviewedAt < openedAt`,
comparar a identidade com o registro revisado por `accessReceipt` e
impedir a reutilização do ID. A ata pública inclui os instantes e os
hashes. O relógio do coletor não entra no motor.

Cada tentativa tem os limites congelados para o tamanho inicial. O teto
de CPU acompanha o de parede. A CPU dos leitores entra separadamente.
Uma falha técnica ou limite encerra a coleta, preserva as revisões
íntegras e mantém o restante no denominador das planejadas. Reportar a
falha no mesmo ID. Retomar o desenvolvimento com chaves excluídas e
registrar outro plano e reserva antes de repetir a confirmação.
