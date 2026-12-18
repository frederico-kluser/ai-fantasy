# Oráculo finito de reconstrução

> **RET-00 · 2026-12-18.** Referência finita independente do motor regional para separar uma
> história admissível de uma história provável. As provas estão em
> [E3](<../../ROADMAP.md#e3>) e os dados publicados em
> [R14](<../studies/AI-Fantasy-Pesquisa.md>). O [contrato observável da vila](<../architecture/village.md>)
> §8.3 descreve o uso geral da reconstrução; este documento fixa o domínio exato, o
> verificador e os limites do oráculo. Os artefatos e a repetição estão em
> [eval/reconstruction/oracle](<../../eval/reconstruction/oracle/README.md>), e o contrato de
> âncoras, classes, suporte e proveniência para APR-01, em
> [apr-01-contract](<../../eval/reconstruction/oracle/apr-01-contract.md>).

## 1. Escopo e autoridade

O oráculo existe para verificar **existência e distribuição** de passados em domínios
pequenos, em inteiros exatos, sem depender da vila, do motor regional ou de uma semente
legada. Ele não implementa a vila, o aprendizado entre escalas, a interface de retorno nem o
algoritmo de produção; essas peças pertencem a RET-01 e seguintes e a APR-01. Encontrar uma
história admissível não é amostrá-la na distribuição correta (R14).

O verificador tem duas direções independentes no caso de 30 dias (propagação para a frente e
recorrência reversa) e um enumerador fechado no caso da década e nos caminhos binários. Os
casos e tabelas ficam em `eval/reconstruction/oracle/`; o enumerador, o verificador e os
testes ficam em `scripts/eval/reconstruction/`, porque o projeto `scripts` do Vitest descobre
`scripts/**/*.test.ts` e a mutação incremental dispensa `scripts/`. Nenhum teste depende de
rede, chave, relógio real ou modelo; as massas usam `BigInt` e nenhum número fracionário
atravessa o estado.

## 2. Saídas e publicação

Cada tentativa devolve exatamente uma das quatro saídas de
[outcome.ts](<../../scripts/eval/reconstruction/outcome.ts>):

| Saída | Significado | Publicação |
| --- | --- | --- |
| `valid-candidate` | Há um candidato inteiro que passou nas restrições e tem massa positiva. | O intervalo inteiro é publicado; nunca um prefixo ou fração. |
| `proved-impossible` | O domínio inteiro foi enumerado ou esgotado com massa zero. | Núcleo mínimo do conflito; sem candidato. |
| `inconclusive` | O orçamento terminou antes de esgotar o domínio e sem candidato. | Diagnóstico e orçamento; sem candidato. |
| `contract-error` | A entrada viola o esquema, a posse ou a permutabilidade. | Código e detalhe; sem candidato nem núcleo de âncoras. |

Uma tentativa só declara impossibilidade depois de esgotar o domínio: o orçamento curto na
década A–B devolve `inconclusive` com dois de seis candidatos examinados e só o orçamento de
seis devolve `proved-impossible`. Um candidato rejeitado não é publicado; uma testemunha não
escolhe a distribuição. As âncoras, classes, suporte e proveniência estão fixados no
[contrato para APR-01](<../../eval/reconstruction/oracle/apr-01-contract.md>).

## 3. Década em Vale e Porto

A, B, C e D vivem no Vale; E, em Porto, possui F7. No ano 1, A forma união com B, C ou D com
pesos 4, 3 e 1. N nasce no ano 2. B sai para Porto no ano 3, recebe F7 no ano 4 e volta no
ano 6; no ano 5 B está ausente do Vale e a separação no Vale exige os dois presentes. No ano
8, morre C ou D com pesos 1 e 3. O balanço do Vale é `4 + 1 − 1 − 1 + 1 = 4` e há cinco
residentes nas duas localidades.

| Alternativa | União | Óbito | Peso | Válida | Massa bruta | Massa condicionada |
| --- | --- | --- | ---: | --- | ---: | ---: |
| BC | A–B | C | 4 | não | — | — |
| BD | A–B | D | 12 | não | — | — |
| CC | A–C | C | 3 | sim | 3/32 | 3/16 |
| CD | A–C | D | 9 | sim | 9/32 | 9/16 |
| DC | A–D | C | 1 | sim | 1/32 | 1/16 |
| DD | A–D | D | 3 | sim | 3/32 | 3/16 |

- **Livres:** quatro caminhos válidos, massas condicionadas 3/16, 9/16, 1/16 e 3/16. A união
  A–B tem peso 16 de 32 e é excluída pela ausência de B no ano 5.
- **Com união A–C e óbito de D documentados:** um caminho, CD, massa condicionada 1.
- **Com união A–B fixada:** zero caminhos. O núcleo mínimo tem cinco restrições:
  `union-certificate:AB`, `unique-union-year1`, `separation-year5`,
  `separation-requires-both-present-in-Vale` e `B-absent-from-Vale-year5`; retirar qualquer
  uma restaura a satisfatibilidade.
- **Distribuições:** a escolha uniforme entre as quatro válidas tem variação total exata 5/16
  contra a proporcional; escolher sempre a modal (CD) tem 7/16; duas amostras corretas
  independentes coincidem com probabilidade 25/64. Encontrar CD não é amostrá-lo.
- **F7 e duas cidades:** E transfere F7 a B no ano 4; a posse acompanha B no retorno do ano 6;
  há um único titular em cada passo. Segunda venda por E sem reaquisição é erro de contrato
  (`ASSET_NOT_HELD`), ainda que o balanço populacional continue fechado. Janelas que terminam
  com F7 em C e começam com F7 em D não se unem; o núcleo é
  `window-1-end:F7=C`, `window-2-start:F7=D` e `single-holder-at-instant`. Consultar Vale e
  Porto em qualquer ordem devolve a mesma projeção e o mesmo hash.

## 4. Reflexão binária

Para oportunidades independentes e permutáveis de probabilidade inicial 1/2, com `r`
reflexões ainda requeridas em `n` dias, a chance condicional de reflexão hoje é `r/n`. A
regra é recusada como `contract-error` (`NON_PERMUTABLE_DAYS`) quando os dias não são
permutáveis, e o modelo deve ser substituído por um estado que retenha a dependência.

- Os **1.022 caminhos binários** de 1 a 9 dias fecham **54 classes** `(n, r)`: cada caminho
  tem massa exata `1/C(n, r)` e cada classe soma 1.
- O alvo de **1.825 reflexões em 3.650 dias** tem `C(3650, 1825)` com 1.097 algarismos. O
  sorteio condicional com guarda de suporte termina em exatamente 1.825 reflexões e `r = 0`
  nos modos determinísticos `zero`, `max` e da semente fixada; a última decisão permanece no
  suporte (`zero` termina em falha, `max` em sucesso, com 1.825 decisões forçadas cada). A
  rejeição direta tem chance `C(3650, 1825)/2^3650 ≈ 0.013206` por tentativa.

## 5. Ponte de 30 dias

Dias 10 a 12 são de viagem; há 27 dias em casa, 17 deles até o dia 20. O total de cuidado é 12
e o prazo exige ao menos 8 dias trabalhados até o dia 20. O rumor chega antes da decisão do
dia 6; a retratação, quando presente, chega antes da decisão do dia 16. O peso direto de
cuidar é 1/4 se houve cuidado ontem ou se persiste o rumor sem retratação, e 3/4 nos demais
dias; o peso de trabalhar é o complemento. Todos os pesos têm denominador 4, inclusive a
viagem com 4/4. O estado suficiente guarda dia, contagem de cuidado e escolha de ontem.

| Variante | Numerador aceito sobre 4³⁰ | Aceite direto | Condicional exata do dia 16 | Percentual do dia 16 |
| --- | ---: | ---: | ---: | ---: |
| Sem retratação | 40.703.631.919.100.928 | 3,5305% | 263479773/673163653 | 39,1405% |
| Com retratação | 263.193.393.090.714.624 | 22,8284% | 36202815503845/57116621764478 | 63,3840% |
| Controle uniforme | 140.692.408.378.589.184 | 12,2031% | 4283/9843 | 43,5132% |

Cada variante aceita **16.378.752** padrões, dos quais **7.126.912** têm cuidado no dia 16; o
denominador comum é `4^30 = 1.152.921.504.606.846.976`. A soma para trás e a propagação para a
frente concordam em massa, contagem, massa do dia 16 e contagem do dia 16 nas três variantes.
As margens admitem `Σ_{c=2}^{9} C(17,c) · C(10,12−c)` padrões. As três variantes têm o mesmo
suporte e a mesma margem, mas o condicionado do dia 16 muda 24,24 pontos percentuais entre
dois modelos: peso e memória fazem parte da classe, não do total final.

## 6. Evidência, repetição e limites

| Exigência | Onde está |
| --- | --- |
| Quatro, um e zero caminhos; massas 3/16, 9/16, 1/16 e 3/16; venda duplicada recusada | `decade.test.ts`, `two-cities.test.ts`; [decade-cases.json](<../../eval/reconstruction/oracle/decade-cases.json>) e [two-cities.json](<../../eval/reconstruction/oracle/two-cities.json>) |
| Variação total 5/16 e 7/16; controle binário fecha o total no suporte | `decade.test.ts`, `reflection.test.ts`; [reflection.json](<../../eval/reconstruction/oracle/reflection.json>) |
| Duas direções concordam nos 16.378.752 padrões e nas condicionais do dia 16 | `bridge30.test.ts`; [thirty-day-bridge.json](<../../eval/reconstruction/oracle/thirty-day-bridge.json>) |
| Impossibilidade, candidato, inconclusivo e erro de contrato distintos; nada parcial | `oracle.test.ts`, [attempts.json](<../../eval/reconstruction/oracle/attempts.json>) e [minimal-restrictions.json](<../../eval/reconstruction/oracle/minimal-restrictions.json>) |
| Âncoras, classes, suporte, proveniência e exemplos impossíveis para APR-01 | [apr-01-contract.md](<../../eval/reconstruction/oracle/apr-01-contract.md>) |

Os comandos de reprodução, a tabela de artefatos, a versão `reconstruction-oracle-v1`, a
semente determinística e os hashes estão em
[eval/reconstruction/oracle/README.md](<../../eval/reconstruction/oracle/README.md>) e
[manifest.json](<../../eval/reconstruction/oracle/manifest.json>). A contagem de estados
visitados depende da poda: esta implementação registra 370/368 estados por variante e a de
R14 registrava 558, mas as massas, contagens e condicionais são as publicadas.

**Limites.** O oráculo cobre apenas os três controles finitos. Não mede cinquenta anos, não
valida a vila nem o motor regional, não estima frequências históricas, não aprende nem escolhe
um algoritmo de produção. As massas são condicionais às âncoras; uma semente legada não é
contrato de igualdade para escolhas livres. O teste cego de cobertura, diversidade e custo
continua em RET-07; a integração no motor fica em RET-01 a RET-06; o aprendizado, em APR-01.
**Reversão.** Reverter o PR remove este documento, o oráculo e seus links, sem tocar em
campanhas publicadas, regras do motor, formatos existentes ou dados de `eval/`.
