# MEN-04 — Uma missão para sustentar o filho

## Perfil e reprodução

Execução de 2026-12-22 sobre a revisão `06b9a30` com as mudanças de
MEN-04, Node 24 e Mac mini. O [contrato](<../engineering/village-risk.md>)
fixou a lista de testes e os controles antes das medições. Usamos o
perfil 1, a tabela 1, a proposta e o endereço TEM-02 v1. As entradas
da agenda, da projeção, dos valores, da formação, das alegações e do
arquivo usam a versão 1. A abertura da família usa a chave 101 e 202,
a reflexão usa 17 e 23 e a proposta usa 123 e 456. A pessoa 0 está
no segundo 86.400 e compara o intervalo até 90.000.

O [roteiro](<../../eval/village/risk/README.md>) reproduz os pares
com `node scripts/eval/village-risk.ts`. O cenário é sintético. O
trabalho certo 10 vale três pontos. A missão 20 pode render dez ou
custar dez. Cada tarefa começa por 120 segundos e tem custo monetário
três. A espera inicialmente vale zero. O orçamento de MEN-03 é 64 nós,
a importância e a inteligência valem 10.000 e a perspicácia vale
8.000. A confiança inicial é de 5.000. A coragem começa em 2.500 e
pressão, estresse, impulsividade e paralisia começam em zero.

## Pistas e utilidade

| Controle | Esperado | Observado |
| --- | --- | --- |
| Dois relatos favoráveis em cinco, depois dois acertos em três tentativas diretas | A frequência e a experiência permanecem distinguíveis | 4.000 pontos-base na frequência e 6.000 na estimativa com as tentativas 12, 11 e 10 |
| Reduzir a inteligência de recuperação até restar a última tentativa | A estimativa reflete um único fracasso | 3.333 pontos-base com a tentativa 12 |
| Elevar só a confiança declarada a 10.000 | Conservar as chances e os pesos | O painel inteiro coincidiu após igualar o registro de confiança |
| Referência da missão | Média 2 e exposição 4 | 2 e 4 |
| Tolerância com ρ de um | −1 com 25% de coragem e 2 com 100% | −1 e 2, sem mudar as chances |
| Aversão com λ de dois | −2 sem desconto adicional | −2 |
| Alimentar o filho no sucesso | Somar dez ao saldo favorável e trocar a prioridade | A missão subiu de 2 para 8 e superou o trabalho de 3. Repetir o benefício preservou o painel |
| Perder o objeto em caso de fracasso | Subtrair dez do saldo desfavorável | O valor esperado da missão de sustento caiu de 8 para 4 |
| Espera com três fracassos e perda potencial de dez | Perder oito em média | −8 sem pressão e −18 com pressão máxima |
| Urgência física com estresse, impulsividade, pressão e paralisia máximos | Nenhuma chance para o trabalho recusado | Recusa `URGENT` com peso zero. Espera com toda a massa de 1.000.001 |

O filho é o alvo pessoal 2. Um estímulo de 10.000 deixa apego de
2.500 em PSI-05. O benefício de 40 pontos entra uma vez com valor 10.
A utilidade do objeto 7 é 5.000 e uma perda de 20 vale −10. Os
efeitos são hipóteses do titular. O ensaio não consulta o que o filho
pensa nem antecipa a resolução do mundo.

## Primeiro desvio e recibo

O estado de entrada manteve `26d8cd7d6c4f9376`. O painel de referência
teve `97742209dd1dba08`. Os dois painéis divergiram no intervalo
[86.400, 86.400] ao introduzir o benefício ao filho. A proposta completa
com esse benefício terminou em `a10113b070373991`. Reabrir os registros
e acrescentar uma tentativa futura no segundo 86.401 em controles
separados preservaram a proposta. Os intervalos de divergência desses
dois controles foram nulos.

Na proposta, a finalidade 84 de `DIRECT_CHOICE` usou a entidade 0,
o instante 86.400, a causa 17 e a posição zero. A palavra 160.509.254
foi aceita na primeira tentativa. Com pesos 6.738, 335 e 1.000.000,
a massa foi 1.007.073 e o índice escolhido foi 2, a tarefa 20.
O ensaio terminou ao devolver a proposta. Nenhuma etapa foi executada.

## Precisão e concentração

A [grade](<../../scripts/eval/village-risk-grid.ts>) passou pelo próprio
motor. Para cada temperatura 1, 2, 4, 8 e 16, comparar utilidades 3,
3 menos a diferença e zero. Variar a diferença por inteiros desde
zero até 16 vezes a temperatura mais um. A referência calcula a
exponencial positiva por 180 termos além da unidade com 40 casas
decimais em inteiros e toma o inverso. O maior argumento é 17.
A conversão em ponto flutuante acontece só na diferença final.

Em 506 casos o maior erro absoluto por opção foi 0,00000091314
arredondado. Por peso dividido por um milhão o maior erro foi
0,00000095861. A cauda além da tabela usa peso relativo 0,000001,
que também limita o erro nessa cauda. Com o pico em um e até 32
opções, o erro do numerador é no máximo 0,000001 e o da soma é
no máximo 0,000032. Ambas as somas são pelo menos um. Logo o erro
absoluto por opção fica limitado a 0,000033, abaixo do teto de 0,001.
A comparação antecede a transferência por paralisia.

Com cinco tarefas de 5 a 1 ponto e espera em zero, o controle dos
cinco usa o autocontrole neutro da conversa. A entropia usa logaritmo
natural.

| Regra | Maior probabilidade | Probabilidade da sexta opção | Entropia |
| --- | ---: | ---: | ---: |
| Máximo | 1 | 0 | 0 |
| Cinco da conversa | 0,333333 | 0 | 1,489750 |
| Tabela com temperatura 1 | 0,633691 | 0,004270 | 1,023261 |
| Tabela com temperatura 16 | 0,193748 | 0,141749 | 1,786083 |

O JSON registra a maior variação absoluta após retirar individualmente
cada peso e normalizar os demais. Com temperatura um, retirar o
primeiro peso alterou a distribuição em até 0,633691 e retirar o sexto
em até 0,004270. No máximo simples a retirada do único peso positivo
deixa a normalização sem suporte, registrada como nula.

## Revisão, custos e limites

A implementação mínima falhou nos nove comportamentos originais e na
superfície pública. A primeira amostra comparava cópias com a mesma
numeração e uma urgência sem o benefício da tarefa recusada. Na revisão
os [testes](<../../packages/engine/src/village/risk.test.ts>) mostraram
três problemas. Renumerar a etapa criava outra chance. Uma recusa
ou o corte de largura deixava uma parcela sem ramo e impedia avaliar
as opções restantes. A chave agora usa os efeitos e o motor desativa
as parcelas dos caminhos descartados. O controle de relato usou uma
cópia transmitida por outro morador.

Um controle aritmético adicional confirmou que 214.749 empates a
10.000 pontos de massa cada ultrapassariam 2³¹. Com a escala revista
cada máximo nesse cenário receberia 9.999. O ensaio verificou a conta
sem alocar essa lista. No teste de 33 grupos a última tarefa continuou
vencedora. Passaram 128 testes em 11 arquivos com um trabalhador,
incluindo a regressão de massa. O pico dos testes foi 465 MiB.

As 20 repetições da reconstrução completa dos pares, sem a grade
de precisão, tiveram média de 26,55 ms e p95 de 31,08 ms. O processo
de medição atingiu 232 MiB. Não houve inferência externa.
O ensaio verifica aritmética, admissão, perspectiva e reprodução.
Calibração com missões reservadas e execução de planos dependem de
etapas posteriores. A [decisão](<../architecture/adr/0079-village-risk.md>)
registra os limites de uso e a reversão.
