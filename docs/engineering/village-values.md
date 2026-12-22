# Valor pessoal, motivos e benefícios da vila

## Lista de testes registrada antes da implementação

1. Distinguir a cotação baixa de um anel herdado, sua utilidade e o apego.
   Alterar a cotação sem mexer nos demais e variar uma experiência sem
   mudar o preço. Consultar a trilha pelas datas reais de recebimento.
2. Vender a casa por LAR-05 e retirar o título. Preservar o apego. Receber
   a notícia da morte do pai e conservar afeto alto, dever, raiva e pouca
   confiança em eixos distintos. Atribuir identidade a um ideal.
3. Recusar a cópia alheia, o recibo futuro, o sujeito trocado, o mesmo
   episódio repetido e a formação de outro morador. Confirmar igualdade
   após reabrir e inverter os registros. A influência de PSI-04 só pode
   usar passos duradouros já efetivos na data da experiência.
4. Em privação máxima, comparar os saldos de repartir e comer só sob piso
   zero, piso de 20% e piso zero com penalidade de 1.500. Exigir diferenças
   de −1.000, +200 e +500, isolar a quebra e retirar apenas a promessa.
   Recusar alternativa indisponível antes da seleção.
5. Contar um cuidado por beneficiário, dimensão, período e causa. Recusar
   versões contraditórias, combinar alívios simultâneos antes de pontuar,
   separar beneficiários e contrastar o benefício linear com o quadrático.
6. Repetir o caso por comando, registrar os hashes e conferir a API pública.

## Experiências e motivos

`villageValuesAt(context, request, at)` reconstitui os motivos de uma
pessoa até o segundo pedido. O contexto contém o resultado de PSI-04
da própria pessoa e a revisão do arquivo. O pedido v1 registra o
morador e as experiências classificadas pelo cenário. Os identificadores
de pessoa, casa, objeto e ideal pertencem a conjuntos distintos. Um
número de objeto nunca equivale ao mesmo número de pessoa.

A cada experiência, o motor reabre a projeção daquele morador no instante
original e confere o recibo pelo alias local, a data, a causa e o sujeito.
O número visível da experiência vem de `COUNT`. A cotação vem de `AMOUNT`
na moeda da campanha. Os outros sinais vêm de `VALUE` em pontos de 0 a
10.000. Uma experiência sobre pessoa ou casa exige o sujeito `RESIDENT`
ou `PLACE` correspondente. O arquivo de objetos e ideais usa o próprio
evento, o identificador conhecido em `TERM` e o tipo em `FLAG` (1 para
objeto, 2 para ideal). Na ausência de um campo autorizado, a atualização
inteira falha. O identificador técnico do fato fica fora dos motivos.

O diário classifica o significado do estímulo, como em PSI-04. É uma
entrada do cenário consolidada pelo motor. A origem permanece explícita.
Cada número de experiência contribui uma vez por diário. O motor recusa
sua repetição e ordena o restante por segundo e alias. Uma ocorrência
posterior ao corte ainda não participa. O corte precisa estar no intervalo
de formação. Uma leitura vale para a revisão de arquivo que produziu os
aliases. Reabrir um registro depois de mudar essa revisão exige conferir
novamente as correspondências.

`valueOfTarget(state, target)` devolve o histórico da pessoa com um alvo
ou `null` para um alvo desconhecido. Para cada mudança, o registro conserva
o estímulo percebido, a experiência, o eixo, a empatia aplicável e os
valores de entrada e de saída. A tabela define o perfil local 1.

| Eixo | Unidade e atualização |
| --- | --- |
| Troca | Última cotação conhecida na moeda da campanha. O valor inicial é desconhecido. Zero é uma cotação válida. |
| Utilidade | Último sinal funcional recebido em pontos. |
| Confiança e raiva | Últimos julgamentos dirigidos ao alvo. Podem coexistir com apego e dever. |
| Apego, dever e identidade | Cada experiência aproxima o valor anterior de seu alvo por um quarto da diferença, com truncamento em direção a zero. |
| Dever para com uma pessoa | Antes da aproximação, acrescentar ao alvo um décimo do último passo fixo de empatia já efetivo. Limitar a soma entre 0 e 10.000. |

A aproximação vem da hipótese de
[R06](<../studies/AI-Fantasy-Pesquisa.md#r06--quando-uma-necessidade-deve-ceder-a-outra>).
O coeficiente de empatia e o início neutro são escolhas sintéticas do
perfil. A variação passageira fica na [formação](<village-traits.md>).
O eixo de raiva registra uma avaliação da relação e não cria um segundo
relógio de emoção. O estado corporal de PSI-03 conserva seu próprio curso.
Uma venda altera o registro de [moradia](<village-rights.md>). Uma morte
pode encerrar os atos da outra pessoa. Nenhuma das duas apaga o histórico
de valor. A aprendizagem seguinte exige outro recibo do observador.

## Benefício de uma alternativa

`scoreVillageBenefits(request)` recebe uma projeção já autorizada para
o período comum `[from, until)`. Cada alternativa usa um documento v1.
A disponibilidade vem dos consumidores que conhecem tempo, acesso e
crédito. Uma alternativa indisponível devolve `UNAVAILABLE`. Todo benefício
declara o beneficiário, a dimensão, a causa, a privação inicial, o déficit
que resultaria daquela causa isolada e o peso pessoal. A saída registra
as causas, o período, os valores, a fração retida, o resultado de cada
parcela, os custos e o total anterior a qualquer sorteio.

1. Para o período e alternativa, agrupar por beneficiário e dimensão.
   Cada causa idêntica entra uma vez. Duplicatas iguais aumentam apenas
   o contador. Versões divergentes ou referências incompatíveis ao mesmo
   déficit inicial e peso devolvem `BENEFIT_CONFLICT`.
2. Somar as diferenças entre a privação inicial e a final de cada causa.
   Aplicar o limite físico uma única vez ao déficit combinado. O resultado
   bruto é a diferença entre as avaliações inicial e final. A curva
   `LINEAR` usa o próprio déficit. A curva `SQUARED` usa seu quadrado
   em pontos-base. Um pior resultado pode ser negativo.
3. Para alimentação, água, sono e abrigo, reter o peso integral. Nas outras
   dimensões, reutilizar a pressão de §5.3 do modelo social sobre a maior
   privação inferior. A fração preservada é
   `10000 − mulBp(10000 − piso, pressão)`. A parcela da alternativa é
   `mulBp(mulBp(peso, fração), bruto)`. Nenhum termo monetário vira apego.
4. Subtrair o custo de oportunidade residual uma vez. Subtrair a penalidade
   de compromisso apenas quando a alternativa viola a promessa indicada.
   O diagnóstico mantém causa e custo da promessa independentes do piso.

A unidade de pontuação é um ponto de preferência. O cenário atribui os
custos fora das parcelas já calculadas. O perfil recebe até 4.096 linhas
por alternativa e preserva somas inteiras seguras. As quinze vontades do
modo de conversa seguem com sua própria precedência. A partir deste
contrato, consumidores distintos podem comparar dois benefícios mantendo
o mesmo horizonte e a mesma disponibilidade. Previsão, planejamento,
escolha ou execução de ato ficam a cargo dos consumidores.

A leitura de [metas materiais](<village-material-goals.md>) usa a história
dos ideais para ponderar carências de moradia e o apreço pela casa ou
objeto para estimar o ganho de manter ou recuperar o acesso.

Consulte o [caso reproduzível](<../../eval/village/values/README.md>),
a [medição](<../evaluation/2026-12-22-psi-05-village-values.md>) e o
[ADR 0065](<../architecture/adr/0065-village-values.md>).
