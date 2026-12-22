# Imaginar consequências com as pistas do morador

MEN-03 projeta caminhos curtos a partir da
[agenda da pessoa](<village-goals.md>) e da
[inferência privada](<village-inference.md>). As projeções servem
para comparar valores esperados. Não fazem sorteios nem executam atos.

## Hipóteses do perfil 1 registradas antes das execuções

O controle de [R07](<../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>)
separa o relato percebido do diagnóstico real. O caso da aprendiz em
[R08](<../studies/AI-Fantasy-Pesquisa.md#r08--até-onde-planejar-e-como-uma-técnica-se-espalha>)
permite conferir o cálculo por enumeração. A proposta limita o trabalho
por contagem de nós, sem usar a velocidade da máquina como entrada.

| Regra | Hipótese anterior à medição |
| --- | --- |
| Entrada | Agenda do titular, sua formação, leitura pessoal de uma proposição no corte, perfil registrado e receitas locais ligadas a opções conhecidas. |
| Capacidade | Subtrair o estresse do menor entre importância e inteligência. Aplicar piso zero. Os três parâmetros vão de 0 a 10.000. |
| Largura | Reservar a espera. Projetar mais uma a cinco receitas, somando a uma a parte inteira de quatro vezes a capacidade dividida por 10.000. |
| Profundidade | Uma etapa, mais uma ao alcançar 3.500 e mais uma ao alcançar 7.000. Cada receita pode conter até três etapas. |
| Custo | Menor entre o teto pedido de 1 a 64 e quatro mais a parte inteira de 60 vezes a capacidade dividida por 10.000. Raiz, ação, consulta mental e cada resposta custam um nó. |
| Ordem | Maior valor imediato, prazo mais próximo e ordem estável de MEN-02. O limite reduz apenas a quantidade de projeções. Todas as opções originais permanecem visíveis. |
| Expectativa | Na ausência de hipótese sobre alguém, usar a frequência entre apoios independentes percebidos. Para um caminho mental, usar a estimativa de MEN-01 e sua certeza. Sem pista ou em ciclo, descartar a tentativa e reter a avaliação local. |
| Respostas | A aprovação avança à etapa seguinte. A recusa termina a sequência com o efeito de falha. A soma das massas terminais é 10.000. A falha conserva o resto do produto truncado. |
| Ganho | Somar à pontuação pessoal de MEN-02 os ganhos e perdas condicionais do caminho. Comparar no mesmo horizonte. O valor esperado usa a soma ponderada de todos os desfechos antes de truncar. |
| Revisão | Uma versão contrária aceita em PSI-02 precisa de evidência posterior entregue ao titular para revelar o erro de uma expectativa anterior. |

## Lista de testes antes da implementação

1. Um morador julga a vaga aberta. Alterar apenas um segredo recebido
   por outro residente e incluir a entrega futura no arquivo. Conservar
   a projeção individual inteira até o primeiro recibo. Identificar
   a divergência e o erro após a pista. Dúvida sem pista nova não basta.
2. Comparar trabalho imediato de 3, espera de 0 e aula de custo 2.
   Com 60% de chance percebida para uma encomenda de 10, conferir a
   enumeração exata de 4. Abaixo de 50%, voltar ao trabalho. Registrar
   a perda de valor e o descarte quando faltar orçamento.
3. Interromper uma sequência por risco antes do ganho futuro. Conferir
   uma etapa determinística, a perda de um ramo interrompido e a
   conservação da massa nas alternativas com duas respostas.
4. Variar importância, estresse, profundidade, largura e prazo.
   Preservar a espera, o custo de inação, as recusas e os pesos
   originais. Uma opinião parcial não pode substituir a ação local.
5. Contar consulta, ação e resposta no mesmo limite de MEN-01. Cortar
   um ciclo e a falta do último nó. Impedir leitura de outra mente
   sem pista. Conferir a contagem máxima e a ausência de reembolso.
6. Ampliar o diagnóstico e inverter receitas independentes. Manter
   iguais as opções, a referência, o valor e o custo de busca. Conservar
   agenda, saldos, arquivo, estado de inferência e sorteios reais.
7. Recusar versão, corte, identidade, proposta, caminho e campos
   externos inconsistentes. Reconstruir as projeções por dados
   reabertos em JSON e localizar o primeiro intervalo divergente.
8. Repetir o controle de dois passos por comando e medir custos,
   sensibilidade ao limite e diferença entre dois mundos privados.

## Controles pareados

Antes de variar a hipótese, fixar o mesmo morador, recursos, ocupação,
conjunto de ações, relógio, formação e teto de busca. O ensaio do
emprego abre com um anúncio favorável e uma conversa privada entre
terceiros. Alterar apenas a versão nessa conversa. Repetir o primeiro
corte com e sem o sufixo posterior já presente no arquivo. A segunda
medição acontece depois que o ouvinte desse segredo cita a origem ao
morador da agenda.

O controle aritmético prevê a encomenda favorável em três de cinco
relatos independentes. Espera-se receber oito pontos líquidos no ramo
favorável e perder dois no desfavorável. Sem o último nó, descartar
a receita, conservar a referência de três pontos do trabalho e medir
um ponto de diferença. Exibir a fração de receitas descartadas em cada
execução. A escolha simples mantém o mesmo conjunto de ações.

Aumentar o diagnóstico só altera a trilha privada. Reabrir em JSON o
diário e os dados das alegações e reconstruir a formação e a agenda.
Medir os dois cortes, a primeira divergência entre os ramos e o custo
por repetição do ensaio. O teste é sintético e não estima a precisão
de crenças humanas.

Na revisão de fronteira, verificar duas notícias sucessivas. A primeira
cria empate e a segunda sustenta outra versão. Conferir o erro no corte
em que a nova versão foi aceita. Recusar uma leitura que declare o
corte certo e contenha um apoio vindo do futuro. Conferir também a
massa dos três resultados terminais em duas etapas condicionais.

## Entrada e isolamento

`projectVillageOutcomes(context, request)` retorna um
`Result<VillageOutlook, VillageOutcomeError>`. O coordenador fornece
valores já produzidos pelo motor. A formação e a agenda precisam
pertencer à mesma pessoa e ao mesmo corte. Uma projeção anterior
opcional deve ser da mesma pessoa em instante anterior. O coordenador
a conserva em memória enquanto compara as avaliações ou a reconstrói
a partir dos dados de origem. Ela não se torna um fato do mundo.

| Campo de contexto | Uso |
| --- | --- |
| `agenda` | Projeção pessoal de MEN-02 antes da escolha, com horizonte e opções inclusive as recusadas. |
| `formation` | Formação pessoal de PSI-04, inclusive o traço efetivo de confiança nos outros. |
| `claims` | Somente `read` de PSI-02 para o titular, a proposição e o instante da decisão. Uma leitura por proposição em cada chamada. |
| `prior` | Avaliação facultativa e descartável da própria pessoa para confrontar com a informação atual. |

O pedido externo é estrito. A versão 1 exige `formatVersion`,
`resident`, `at`, `intelligence`, `perceptiveness`, `selfConfidence`,
`importance`, `stress`, `limit`, `detail` e `plans`. Os três atributos
mentais de MEN-01 também vão de zero a 10.000. O identificador pessoal
`resident` e o instante `at` usam o contrato de MEN-01. O diário
fornece hipóteses da pessoa sem valores reais de futuros acontecimentos.

Cada uma das até 64 receitas tem a chave `source` e `id` de uma opção
de tarefa, material ou lazer e uma a três etapas em `steps`. Só uma
receita pode se referir a cada chave. `WAIT` e o pedido de revisão de
uma necessidade urgente conservam o valor imediato. A ausência de
receita preserva a comparação local.

Uma etapa tem um `id` positivo, uma duração `seconds` positiva, um
efeito condicional `gain` de −10.000 a 10.000 e uma condição `gate`.
A duração inicial deve coincidir com a da opção pessoal. A soma das
durações não pode ultrapassar a janela ou o prazo mais próximo dos
projetos atendidos. O número de pontos da etapa representa só a
diferença projetada em relação ao valor já presente na agenda.

Com condição nula, a etapa tem um único resultado. Para duas respostas,
a condição indica a proposição `proposition`, a versão esperada
`version`, a trilha mental `path` e o efeito de recusa `loss` de
−10.000 a zero. Os identificadores das etapas e das proposições e as
versões são inteiros positivos de 32 bits sem sinal. A duração usa o
mesmo domínio em segundos. A lista de até três sujeitos não pode começar
pelo próprio observador.

## Expansão das etapas

A referência `baseline` considera toda a agenda. O perfil seleciona
quais receitas merecem projeção pela ordem registrada e garante um
lugar para a espera. Se uma tarefa servir a vários projetos, prevalece
o prazo mais próximo entre eles. Para o
comparativo final `best`, um empate conserva a ordem original da agenda.
Essas duas leituras são recomendações de valor esperado. A escolha real
e a tolerância ao risco pertencem aos consumidores.

A raiz gasta o primeiro nó compartilhado. Cada etapa debita uma ação
antes de examinar o prazo e o caminho. Uma hipótese de MEN-01 consome
um nó por consulta. Uma etapa sem condição consome um nó pela resposta
única. Uma etapa condicionada debita duas respostas, mesmo quando a
estimativa exclui uma delas. A falta do último nó descarta o prefixo
inteiro e mantém o gasto. Uma trilha mental não reutiliza a mesma
pessoa. A sequência não reutiliza identificadores de etapa ou a mesma
proposição na mesma trilha.

A frequência de uma versão divide o número de apoios retidos a seu
favor pelo total de apoios da questão, em pontos-base inteiros. Um
relator sem nome não permite atribuição. Com uma trilha reconhecida,
usar a certeza do último nível de MEN-01 se a versão atribuída for a
esperada. Uma outra versão identificada recebe probabilidade zero para
o resultado esperado. A suspeita de blefe mantém a incerteza.

Toda sequência começa com massa de 10.000 e o valor imediato da opção.
Em cada condição, truncar o produto da massa restante pela chance
percebida em pontos-base e atribuir esse resultado à confirmação.
A recusa conserva a diferença, encerra aquele ramo e soma somente
`loss` ao valor já obtido. A confirmação soma `gain` e segue adiante.
Uma massa positiva no fim da sequência forma o desfecho bem-sucedido.
A soma ponderada dos valores finais é dividida por 10.000 com
truncamento em direção a zero. Esse cálculo serve ao perfil de hipótese
e não mede a frequência real de ganhos da vila.

## Leitura da saída

A lista `options` conserva a ordem, os pesos e os impedimentos da
agenda. Cada linha acrescenta `expected`, `stop`, `outcomes` e
`expectations`. As massas terminais indicam valor, probabilidade,
etapa e motivo. As expectativas preservam proposição, versão, base de
cálculo, apoios retidos, instantes de recebimento, informantes percebidos
e estimativas mentais. O leitor não usa o diagnóstico do arquivo.

| Término | Interpretação |
| --- | --- |
| `BASELINE` | A comparação mantém o valor imediato da opção, sem receita. |
| `INELIGIBLE` | A recusa pessoal continua em vigor com valor esperado nulo. |
| `WIDTH` | A receita ficou fora da largura de busca. Não consome nós. |
| `COMPLETE` | A proposta atingiu a última etapa com alguma massa de sucesso. |
| `RISK` | A probabilidade restante de avançar chegou a zero. Os ramos encerrados sustentam o valor esperado. |
| `BUDGET`, `DEPTH`, `TIME` | Faltou orçamento, profundidade ou janela para terminar. A opção volta ao valor imediato. |
| `NO_CUE`, `AMBIGUOUS`, `CYCLE`, `UNCERTAIN` | Pista ausente ou ambígua, repetição ou versão incerta impedem a previsão. O prefixo é descartado. |

O diagnóstico `cost` é o de MEN-01. `discarded` conta tentativas de
expansão incompletas. A largura pode deixar receitas sem tentativa.
Com `detail` ativo, `trace` identifica o prazo, a ordem de expansão,
o gasto próprio e o motivo de término de cada receita elegível. A
comparação, os desfechos e o custo não dependem dessa exibição.

Para cada expectativa positiva anteriormente aceita, `errors` registra
uma contradição se houver outra versão aceita e pelo menos um apoio
novo a ela. O instante é o da revisão que identificou a mudança.
Uma pista recebida durante um empate não retroage o erro. A recusa
`INVALID_VIEW` cobre leitor inconsistente, instante futuro de evidência,
formação alheia ou troca de titular entre as revisões. `INVALID_OUTCOMES`
cobre pedido inválido, receita repetida ou sem opção e divergência
entre a duração inicial e a agenda.

Consulte o [ADR 0075](<../architecture/adr/0075-village-outcomes.md>),
o [roteiro](<../../eval/village/outcomes/README.md>) e o
[relatório](<../evaluation/2026-12-22-men-03-village-outcomes.md>).
