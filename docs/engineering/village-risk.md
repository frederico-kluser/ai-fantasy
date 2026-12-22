# Ponderar consequências sob risco

MEN-04 compara as [projeções do morador](<village-outcomes.md>) com
a importância que ele dá a outras pessoas e objetos. Na
[ficha de R07](<../studies/AI-Fantasy-Pesquisa.md#ficha-de-decisão-sob-risco-e-ruptura-de-princípio>)
as curvas são hipóteses sintéticas. O perfil 1 fixa as seguintes
regras antes da execução.

## Hipóteses do perfil 1

| Parcela | Unidade e regra |
| --- | --- |
| Corte | Usar MEN-03, PSI-05 e cópias diretas no arquivo do titular até o instante. Manter toda opção, inclusive espera e motivos de recusa. |
| Experiência | Para uma condição binária baseada em frequência ou para uma ameaça ao esperar, procurar a proposição em tentativas diretas. Cada tentativa tem uma versão observada e conta uma vez. Selecionar as mais recentes, de 1 a 16 conforme a inteligência. |
| Chance | Com s sucessos em n tentativas comparáveis, truncar 10.000 × (s + 1) ÷ (n + 2). O fracasso conserva o resto. Sem tentativas, preservar a percepção de MEN-03. Confiança declarada é um registro à parte. |
| Valor | A cada desfecho somar ao saldo pessoal a variação de cada alvo, ponderada pelo maior entre apego, dever e utilidade pessoal em PSI-05. Uma parcela por alvo e desfecho no horizonte. Nunca ler o valor interno de outro morador. |
| Perda | Calcular a média E dos saldos e a média R dos módulos dos saldos negativos, em pontos inteiros. Truncar apenas após somar produtos. A pressão representa custo adicional de esperar, de zero a dez pontos. MEN-02 já incluiu o adiamento da agenda. |
| Comparação | Usar E como referência. A tolerância desconta ρ × (1 − coragem) × R. A aversão assimétrica multiplica apenas saldos negativos por λ, de uma a duas vezes. As duas variantes são mutuamente exclusivas. Descontar a pressão por último. |
| Seleção | Comparar até 32 efeitos distintos e quatro desfechos por opção. A impulsividade aumenta a temperatura do logit de 1 a 16 em potências de dois. Agrupar equivalentes antes de sortear. Acima de 32, atribuir massa aos máximos entre todas as opções e registrar o excesso. |
| Paralisia | Mover uma fração da massa de cada ato para a espera. No extremo, apenas a espera recebe massa. Manter as recusas fora de todo sorteio. |
| Reprodução | Devolver o painel sem consumir sorteios. Somente a proposta recebe um sorteio endereçado com recibo. Não executar o ato. |

## Lista de testes antes da implementação

1. Com 60% de ganhar dez e 40% de perder dez, esperar E = 2 e R = 4.
   Com ρ de um e coragem de 25% ou 100%, obter −1 ou 2. Com λ de
   dois, obter −2. Preservar a chance, rejeitar a soma dos mecanismos.
2. Pagar três num trabalho simples ou assumir a missão para sustentar
   o filho. Verificar a troca de prioridade com benefício ao filho,
   a perda de um bem, a repetição da parcela e o conflito de valores.
3. Usar dois êxitos em três tentativas e uma derrota mais recente.
   Variar o acesso aos exemplos e a confiança sem nova informação.
   Preservar o resultado ao acrescentar recibo futuro, alheio ou repetido.
4. Contrapor espera com perda provável e pressão adicional. Variar
   impulsividade e paralisia mantendo o resto fixo. Levar o estresse
   de busca e a urgência física ao limite sem restaurar uma recusa.
5. Reordenar e repetir efeitos, exceder 32, comparar o sexto colocado.
   Recusar massas inválidas, titular trocado e alvo sem memória própria.
   Comparar recibos, hashes e estado ao reabrir e ao apenas observar.
6. Medir o erro da tabela inteira fora do motor contra logit de alta
   precisão em cada intervalo e temperatura, incluindo a cauda.
   Exigir erro absoluto por opção abaixo de 0,001. Comparar máximo,
   regra dos cinco da conversa e logit por concentração e entropia.
   Retirar um peso por vez no controle de seis opções.

## Revisão após a primeira amostra

O ensaio inicial usou a mesma etapa nas cópias e suprimiu o benefício
junto com a oferta recusada. Antes de repetir, ampliar os controles
para incluir dois identificadores locais de etapa com efeitos iguais,
reter a intenção de ajudar o filho mesmo quando a tarefa se tornar
impossível e trocar um recibo direto por relato. Nenhum dos três
deve criar uma chance extra. Comparar ainda um ganho certo e o jogo
de mesma média sob a mesma tolerância ao risco.

A revisão do limite de massa encontrou ofertas de lazer e de metas
materiais sem teto conjunto. Verificar aritmeticamente 214.749 empates
pela mesma função de escala da seleção. A amostra não precisa criar
centenas de milhares de alternativas na memória.

## Entrada e perspectiva

`assessVillageRisk(context, request)` recebe o resultado de
`projectVillageOutcomes`, a [leitura PSI-05](<village-values.md>)
e uma revisão do arquivo. O cenário fornece ao motor as duas
projeções privadas do mesmo titular e segundo. O pedido estrito v1
identifica esse corte, as hipóteses e os parâmetros. A API recebe as
projeções já construídas pelo motor. Qualquer integração por rede ou
disco deve reabrir os respectivos registros de origem antes da chamada.

Os dados de tentativa usam os próprios recibos do morador na projeção
ARQ-01. Uma cópia direta de profundidade zero, observada pelo próprio
destinatário, deve trazer quatro campos de histórico direto referidos
ao mesmo evento visível.

| Campo | Conteúdo |
| --- | --- |
| `FLAG` | 704 identifica uma tentativa própria no perfil 1. |
| `COUNT` | Número positivo de tentativa visível pela pessoa. |
| `TERM` | Proposição comparável, identificada por inteiro positivo. |
| `VALUE` | Versão positiva que a pessoa observou. Igualar a versão esperada conta como êxito. |

Contar a primeira cópia de cada tentativa. Versões ou proposições
conflitantes para o mesmo número invalidam a leitura. A seleção usa a
ordem decrescente de recebimento e, no empate, de número da tentativa.
Selecionar os últimos 1 + truncar(15 × inteligência ÷ 10.000) exemplos
da proposição. A regra supõe tentativas comparáveis. Uma sequência de
relatos sobre o êxito de outro morador nunca equivale a experiência própria.

Substituir a frequência inicial pela estimativa pessoal apenas quando
MEN-03 entregar uma única condição baseada em frequência com ramos de
sucesso e recusa. Se houver apenas um ramo, uma hipótese sobre outra
mente ou condições correlacionadas, conservar toda a distribuição.
A confiança declarada não amplia a amostra. A pressão atual não lhe
acrescenta evidência. O estresse da busca já entrou em MEN-03.

`waiting` pode indicar uma proposição de proteção contra perda, a
versão favorável e uma perda adicional entre −10.000 e −1. Com histórico
direto, abrir dois ramos na etapa zero da espera. O sucesso preserva
o saldo de MEN-02 e a falha soma essa perda. Sem exemplos manter o
saldo original. A opção determinística usa `BASELINE` e etapa zero.

## Parcela pessoal e cálculo inteiro

Cada item de `stakes` associa oferta, etapa, resultado, alvo e variação
de −10.000 a +10.000 pontos. O cenário registra até 4.096 itens apenas
para efeitos adicionais ao saldo de MEN-03. A parcela tem de representar
a alteração líquida no mesmo horizonte. Uma justificativa de dever e
outra de apego não criam dois alívios para o filho. Não há como inferir
automaticamente se o autor do cenário já incluiu o mesmo valor num
ganho escalar da receita. Essa separação é contrato da entrada.

Para uma pessoa diferente do titular ou objeto conhecido, tomar o
maior entre apego, dever e utilidade. Multiplicar esse peso pela
variação e dividir por 10.000, truncando em direção a zero. Consolidar
repetições exatas. Recusar divergências para o mesmo alvo na mesma
oferta, ramo e etapa. Uma recusa material desativa todas as parcelas
da opção. Uma projeção descartada desativa os impactos condicionais.
Conservar ali só a avaliação imediata. Uma oferta desconhecida ou um
ramo incompatível na projeção concluída invalida a comparação.

Conferir primeiro os ramos de MEN-03. O saldo precisa ser inteiro
com módulo até 4.294.967.295. Cada probabilidade representada é positiva
e a soma vale 10.000. Exigir a mesma expectativa que a projeção, mesmo
quando haverá correção pela experiência. Somar as parcelas adicionais
ao saldo de cada ramo. O módulo do novo saldo fica abaixo de 4,34
bilhões, incluindo a ameaça da espera. Mesmo com λ de dois e a massa
total, os produtos e as somas ficam abaixo de 87 trilhões, dentro dos
inteiros seguros.

A tabela resume a ordem do cálculo. Cada divisão trunca em direção
a zero. Os fatores usam pontos-base.

| Termo | Regra |
| --- | --- |
| E | Somar saldo × chance e dividir por 10.000. |
| R | Somar apenas o módulo das perdas × chance e dividir por 10.000. |
| `EXPECTED` | Partir de E. |
| `TOLERANCE` | Multiplicar ρ pelo complemento da coragem e dividir por 10.000. Multiplicar R pelo fator resultante, dividir por 10.000 e subtrair de E. |
| `ASYMMETRIC` | Para cada saldo negativo multiplicar por λ e dividir por 10.000 antes da média ponderada. Registrar como penalidade a diferença entre E e essa média. |
| Pressão | Só para a espera descontar 10 × pressão dividido por 10.000. |

## Peso e proposta

Cada linha de `options` guarda a estimativa quando ajustável, saldos,
parcelas, motivo, utilidade, grupo e peso efetivo. Ordenar por tipo de
origem e número. Em tarefas, agrupar metas, necessidade, tempo, dinheiro,
condições e desfechos iguais. Os números locais da oferta e da etapa
não alteram o efeito. Para outras origens, manter também o identificador
do item, evento ou necessidade. Ordenar grupos pela representação
canônica. O primeiro membro de cada grupo representa os demais no sorteio.
A recomendação `best` indica o primeiro máximo antes da paralisia.

A tabela v1 usa temperaturas 1, 2, 4, 8 e 16, com faixas de 2.000
pontos-base de impulsividade e o extremo de 10.000 na última faixa.
Subtrair do máximo a utilidade de cada grupo e multiplicar a diferença por 16
dividido pela temperatura. Esse índice é inteiro. A tabela começa em
um bilhão de unidades internas. Multiplicar por 939.413 e dividir por
um milhão com arredondamento ao inteiro mais próximo em cada um dos
256 passos. Dividir cada entrada por mil com o mesmo arredondamento e
aplicar piso um. Usar um para o resto da cauda. O pico vale um milhão
e a massa não passa de 32 milhões.

Com mais de 32 grupos, registrar o excesso e conservar todos os
máximos com o mesmo peso. Usar o menor entre 10.000 e a parte inteira
de 2³¹ dividida pelo número de grupos. Recusar mais de 2³¹ grupos.
Em qualquer política, transferir para a espera a parte inteira do
peso de cada ato multiplicado pela paralisia e dividido por 10.000.
Isso preserva a massa. Uma opção recusada não participa.

`proposeVillageAction(context, request, draw)` recebe a chave de
campanha e uma causa estável de 24 bits. Usar `DIRECT_CHOICE`,
finalidade 84, entidade igual ao titular, instante do corte e posição
zero. O recibo TEM-02 traz chave, endereço, pesos, suporte e resultado.
O coordenador deve guardar a proposta com a causa, sem reutilizar a
ocasião para outro ato. A execução ainda exige admissão pelo mundo.
Nenhum dos caminhos avança o gerador de eventos, reserva recursos ou
informa outro morador. O painel e o recibo técnico permanecem privados.

A comparação reconstrói a projeção do arquivo, ordena as tentativas e
as alternativas e trata até quatro desfechos por opção. Para cada
parcela explícita busca o alvo na lista de PSI-05. O limite de busca
de MEN-03 continua independente do custo dessas leituras.

Consulte o [ADR 0079](<../architecture/adr/0079-village-risk.md>),
o [ensaio](<../../eval/village/risk/README.md>) e os
[resultados](<../evaluation/2026-12-22-men-04-village-risk.md>).
