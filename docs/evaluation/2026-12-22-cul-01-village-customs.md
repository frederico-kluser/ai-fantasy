# CUL-01 — Um mesmo gesto por dois motivos

## Condições e reprodução

Em 2026-12-22, Mac mini com Node 24.22.3 e um trabalhador. Base
`343c5ba` com as mudanças de CUL-01. A [especificação](<../engineering/village-customs.md>)
e o [plano de controle](<../../eval/village/society/customs/README.md>)
fixaram a escala, a matriz e os critérios antes de medir. O
[ensaio](<../../scripts/eval/village-customs.ts>) usa o perfil de costumes
v1 sobre os contratos v1 de família, conhecimento, percepções, encontros,
relações e livro. A chave de família é 101 e 202. A projeção dos costumes
não sorteia. O cenário sintético dispensa modelo, servidor, rede e reserva.

Para reproduzir com as dependências instaladas, na raiz do projeto, usar os
comandos abaixo.

```bash
node scripts/eval/village-customs.ts
npx vitest run --project engine src/village/customs.test.ts src/index.test.ts --maxWorkers=1
npx vitest run --project scripts scripts/eval/village-customs.test.ts --maxWorkers=1
```

## Experiência e pressão

No segundo 85.400 começa a leitura do mestre 4 na
[sala de MEN-07](<../../scripts/eval/village-skills-fixtures.ts>).
O morador 2 recebe a aula no segundo 85.570, imita no segundo 85.600 e
pratica no segundo 85.630. O gesto 9 é a segunda etapa do método 10.
O morador 4 adotou o aprendiz. O cuidador é 5. O primeiro controle
termina a sequência de aprendizagem na aula para isolar o efeito do exemplo.

O encontro 400 reúne 0, 2, 4 e 8 na praça entre 86.000 e 86.400.
A pessoa 4 fundou a norma de praticar no grupo 1 e 8 fundou a de recusar
no grupo 2. As ocasiões de 2 ocorrem em 86.100 e 86.300. O aviso de
custo 5 chega em 86.000. A retirada chega em 86.200. O corte final
é 86.400. A presença por si só não transmite uma regra.

| Entrada | Previsão | Observado |
| --- | --- | --- |
| Sem prática própria, confiança 4.000 ou 0 no mestre | A adoção familiar por si só não decide | Prestígio 2 levou à imitação. Com 0 houve espera. |
| Qualidade 2.000, custo 5 e depois 0 | Aprovação −3 nas duas ocasiões | Com saldo +2 o morador cumpriu sob coerção. Com −3 recusou por experiência própria. |
| Qualidade 8.000 sem ameaça | Mesma conduta inicial por outra causa | A testemunha 0 viu o mesmo ato do controle sob ameaça. O histórico privado registrou experiência. |
| Sem prática, prestígio 0, avisos opostos de custo 5 | Pressão do próprio grupo ou cancelamento no cruzamento | Isolado com a norma de 8, o titular recusou. Nos dois grupos, aguardou. |
| Encerrar a participação em 86.200 mantendo a ameaça | Prefixo preservado e perda da pressão | Histórico idêntico até 86.100. A pressão caiu a zero na segunda oportunidade. |

Mantida a ameaça no controle, o primeiro desvio de comunicação ocorre no
intervalo [86.200, 86.200] e o da conduta no intervalo [86.300, 86.300].
O [teste do motor](<../../packages/engine/src/village/customs.test.ts>)
também verificou readmissão, cuidado efetivo, silêncio por esquecimento e
veto bilateral a uma proposta de reconciliação. Nenhuma aplicação de
sanção, alteração de confiança ou aprendizagem técnica foi gerada pelo gesto.

## Variação individual

Cruzar as onze qualidades de 0 a 10.000, de mil em mil, com os onze custos
de 0 a 10, nas duas orientações. Comparar cada decisão com o sinal da
soma e com o sinal da aprovação ao retirar a pressão. Em cada combinação
há prática própria. Os controles de influência estão fora da matriz.

| Casos | Praticou | Recusou | Aguardou | Atribuição à coerção | Atribuição à experiência |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 242 | 115 | 115 | 12 | 90 | 140 |

Em cada um dos 230 atos a causa prevista coincidiu com o registro. As
12 esperas foram empates. Com a mesma norma e o mesmo custo há respostas
diferentes conforme a experiência. A variação verifica a sensibilidade
das regras. O desenho simétrico não mede frequências em uma população.

## Integridade, reabertura e custo

A primeira execução dos oito testes falhou pela ausência da API.
Depois da primeira passagem da matriz acrescentamos duas regressões.
A primeira versão aceitava uma ameaça passada na entrada de um novo
vínculo e um custo alterado de 5 para 9 na cópia. As duas falharam de
forma isolada, com os oito casos originais verdes. Após a conferência
de instante e valores com o fato visível, os dois avisos indevidos
ficaram fora da projeção. O ensaio foi repetido sem mudar a escala.

A entrada pessoal em 85.999 teve hash `0df1d84182b31b9b`. Depois da
reabertura por JSON da família, fontes, livro, diário de ensino,
relação, avisos e diário de costumes, recalculamos as projeções.
Invertemos também as coleções de normas, vínculos e ocasiões. O histórico
final de costumes em 86.400 teve hash `daab75ead1817258` nas duas
execuções. Não houve intervalo de divergência entre as decisões.

Depois de uma passagem de aquecimento, as dez baterias confirmaram o
resumo `5635973ed12d9ed7`. Cada uma incluiu a matriz, os controles e a
reabertura. Média de 105,02 ms e p95 de 121,07 ms pelo posto superior,
o maior tempo das dez. O processo atingiu 195 MiB de memória residente.
A execução encerrou na décima comparação. Divergência de resultado,
atribuição ou prefixo interrompe o ensaio.

Os tempos descrevem o microcaso. A escolha de usar a satisfação com a
prática como indicador de aprovação, o peso do cuidado e os limites de
custo são hipóteses locais. O perfil não estima a preferência de uma
testemunha, a capacidade de punir ou a evolução de uma instituição.
Para reverter, preservar as entradas e o último corte verificado e
retirar o perfil por PR conforme o [ADR 0088](<../architecture/adr/0088-village-customs.md>).
