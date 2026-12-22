# MEN-06 — Planejar com os meios que a pessoa conhece

O [caso de R08](<../studies/AI-Fantasy-Pesquisa.md#ficha-de-projeção-limitada>)
compara a escolha local da aprendiz com uma sequência que depende de
outra pessoa. O perfil 1 usa a [agenda pessoal](<village-goals.md>),
a [imaginação](<village-outcomes.md>) e o [risco](<village-risk.md>).
A reserva e cada tentativa real pertencem ao coordenador da vila.

## Hipóteses e controles anteriores à execução

- A pessoa conhece até seis ações na janela e pode ligar até três.
  Cada ação tem uma origem pessoal já recebida e pertence a uma meta.
  A oferta inicial é uma tarefa de MEN-02 com o mesmo identificador,
  preço e duração. Um efeito habilitador permite buscar a única ação
  conhecida da mesma meta que exige aquele efeito. Rejeitar elo
  ausente, ambíguo, circular ou além da terceira etapa.
- Dinheiro e pontos são unidades distintas. Somar preços sem contar
  receita futura. Exigir que a pessoa acredite ter o dinheiro e as
  ferramentas necessárias. Considerar o primeiro prazo entre a janela
  e as metas atendidas. As alternativas simples dispensam projeção
  quando o valor inteiro já está na agenda. Conservar a espera e a
  reavaliação de urgência.
- Aplicar uma única vez os limites de MEN-03, até 64 nós com a raiz,
  ações, consultas mentais de MEN-01 e respostas. Ligar as fichas é
  uma consulta ao repertório, sem projetar efeitos. Descartar caminhos
  incompletos. Se faltar um nó, voltar à melhor opção local. Se o
  último nó concluir a árvore, aceitar o cálculo completo. Comparar
  utilidades de MEN-04 antes do sorteio. No empate preferir a ação
  local e a ordem estável da agenda. Ler só as pistas do titular.
- O livro de [LAR-04](<village-ledgers.md>) reserva, após aceitação,
  a soma dos preços e uma unidade de cada ferramenta distinta.
  O mundo confere acesso, autorização, pré-condição, termos, intervalo
  e recursos a cada tentativa. Só pagar o preço de um passo confirmado.
  Encerramento ou interrupção devolve os saldos ainda reservados.
  O ganho imaginado em pontos nunca cria moeda.
- Conservar causa, titular, prazo, sequência e origem da proposta.
  Guardar o último abandono com motivo, etapa e gasto já confirmado.
  Considerar a estratégia frustrada indisponível até uma nova
  aprendizagem da etapa. Uma pista contrária recebida após a escolha
  permite interromper a sequência. A desistência é voluntária.
  O próximo corte pode escolher outra meta.

## Lista de testes registrada antes do código

1. Trabalho imediato 10 de três pontos, espera de zero e aula 20 por
   dois pontos para atingir a encomenda 30 de dez. Com três relatos
   favoráveis de cinco, conferir os ramos 8 e −2 e a expectativa exata
   4. Com dois de cinco, voltar ao emprego de três. Inverter as fichas
   e reabrir os registros. Não gerar sorteio ou reserva na busca.
2. Trocar só o segredo da oficina. Até a entrega conservar a decisão
   privada inteira. Recusar memória alheia, ficha futura, estratégia
   desconhecida e leitura fora do corte. Verificar recebimento da
   notícia contrária, liberação, última explicação e revisão da meta.
3. Parar um nó antes da última resposta e medir perda de um ponto.
   Repetir com uma consulta à mente do informante, prazo insuficiente
   e ciclo. Conservar o gasto, a espera e o trabalho local.
4. Disputar uma ferramenta entre duas metas. Reservar uma vez.
   Revalidar o preço e a janela de cada etapa. Interromper diante da
   recusa do credor ou da oficina fechada. Manter o pagamento anterior,
   devolver as reservas restantes e impedir repetições indevidas.
5. Na execução completa, exigir a etapa anterior e a permissão atual
   antes de pagar. Recusar troca de titular, etapa ou compromisso.
   A desistência não autoriza cobrar a etapa seguinte. Verificar
   igualdade após reabrir e integridade do livro.
6. Medir os controles por comando, sem modelo. Variar só o número de
   relatos, o limite e a notícia. Comparar com enumeração independente,
   medir a fração de descartes e a perda de valor. Informar hashes,
   primeiro desvio, média, p95 e condições de encerramento.

## Revisão da primeira execução

Os doze controles iniciais passaram no primeiro perfil. Antes de
ampliar os dados, conferir também três fronteiras. A tentativa deve
reler a notícia entregue antes da cobrança mesmo se o coordenador
saltar a revisão intermediária. Um atraso da aula que inviabilize
a encomenda dentro da janela deve impedir o gasto. Com zero apoios
favoráveis, preservar no diagnóstico a perda de dois pontos do caminho
sem êxito, mesmo que o emprego seja a escolha. Registrar os pontos
esperados de cada projeção completa e deixar o valor nulo no descarte.

## Entrada privada e escolha

`composeVillagePlan(context, request)` compara as alternativas a partir
da agenda, formação, alegações, valores e arquivo do mesmo corte pessoal.
O arquivo é entrada do coordenador para recuperar as experiências próprias
de MEN-04. Na inferência, o leitor fica vinculado ao titular. A função
de planejamento não recebe o livro atual da oficina nem sua situação de
acesso. O contexto opcional `previous` é o último plano pessoal encerrado
pelo coordenador até essa data. Uma reserva ativa precisa ser encerrada
antes de substituir aquele plano.

O pedido v1 tem `resident`, `at`, `formatVersion`, os parâmetros mentais
de MEN-03, `limit`, as hipóteses `risk` de MEN-04 e os dados pessoais
abaixo. O mesmo corte fornece inteligência e autoconfiança às duas
comparações. Os identificadores de recurso, os preços e os instantes
da execução são inteiros sem sinal de 32 bits. O campo `cash` limita o
total aceito. Com até três passos, a soma intermediária dos preços
permanece inteira segura.

| Campo | Conteúdo |
| --- | --- |
| `account`, `currency`, `cash` | Conta pessoal, moeda e saldo que o morador julga livres. |
| `tools` | Até seis recursos distintos que o titular acredita ter. |
| `actions` | Até seis ações pessoais com `id` positivo único, `goal`, `owner`, `learnedAt` e `cause`. O coordenador autentica a origem local e o instante de aquisição. |
| `requires`, `grants` | Identificador do efeito anterior necessário e do efeito que habilita a próxima ação. Usar nulo no começo e no fim, respectivamente. |
| `seconds`, `gain`, `gate` | Duração positiva e mudança em pontos sobre a agenda. A condição facultativa de MEN-03 traz proposição, versão, trilha mental e perda diante de recusa. |
| `price`, `payee`, `tool` | Preço monetário do passo, conta recebedora distinta para preço positivo ou nula para passo gratuito e identificador opcional de uma ferramenta fungível. |

Reconstituir os elos pela meta e pela correspondência exata entre
efeito e requisito. A primeira ação começa sem requisito e deve servir a
uma das metas da tarefa. Uma tarefa que atende mais de uma meta usa o
menor prazo e conserva a prioridade de MEN-02. Uma opção imediata é uma
tarefa sem condição, de etapa única e sem ganho adicional ao valor da
agenda. As origens de lazer e de aquisição material mantêm seus próprios
mecanismos. Uma alternativa desconhecida, bloqueada, fora do prazo ou
sem recursos fica fora da escolha com seu motivo.

O painel pessoal registra `baseline`, `selected`, etapas, custos, prazo,
pistas da alternativa escolhida, contagem compartilhada e opções excluídas.
A avaliação de MEN-04 fornece as utilidades já ajustadas aos efeitos e à
experiência. A comparação é determinística e anterior ao sorteio da
proposta. Os pesos permanecem no painel como diagnóstico. Uma espera ou
urgência exige o mecanismo próprio da agenda e retorna `route` nula.
O cálculo não avança o relógio nem emite recibos de sorteio.

## Controles do compromisso no livro

Após a primeira série, verificar também dois riscos na passagem entre
a decisão e o livro. Se o coordenador perder a referência da ferramenta,
a continuação incompleta deve ser recusada antes de cobrar. Se a pessoa
acreditava conhecer o destinatário e o livro não reconhecer a conta no
momento de pagar, devolver as reservas e guardar a mudança de termos.
Como controle, distribuir o preço em duas etapas e verificar o saldo
reservado remanescente, o custo de cada etapa e a ausência de crédito
futuro. Confirmar a aceitação só diante da revisão original da decisão.

## Aceitação e execução pelo coordenador

`reserveVillagePlan(ledger, decision, booking)` confere o morador,
o instante de aceitação e a revisão da decisão. O coordenador produz
o livro válido, a recomendação e a confirmação da oportunidade. Um
recebimento de pedido de ajuda ou um objetivo alheio sem autorização
não pode fornecer uma conta de débito. A conta precisa pertencer ao
morador. O preço inteiro é reservado na moeda indicada e as unidades
de bens são reservadas por identificador crescente, uma unidade por
ferramenta distinta. A falta de saldo disponível encerra a proposta
com `RESOURCE`. O livro permanece íntegro.

`advanceVillagePlan(world, command)` lê o estado pessoal, o livro
atual e o leitor de alegações do titular. O comando carregado é v1
e tem `resident`, `at`, `expected` e `operation`, os mesmos campos
da aceitação. Cada lote precisa de até cinco operações contíguas,
da base até a base mais quatro, por haver uma moeda, até três bens e
uma transferência. O coordenador atribui bases livres até 4.294.967.291.

| Comando | Verificação e consequência |
| --- | --- |
| `NEWS` | Conferir prazo e reservas. Uma nova pista que levou o titular a aceitar outra versão em alguma condição restante encerra o compromisso. Sem isso, só o instante da revisão avança. |
| `QUIT` | Desistir voluntariamente da etapa corrente. Liberar o que resta. |
| `ATTEMPT` | Exigir a etapa seguinte, prazo para terminar toda a sequência e uma nova leitura das pistas. Validar a situação atual antes da cobrança. |

O recibo real de tentativa informa `step`, `from`, `at`, `freeUntil`,
`access`, `qualified`, `price`, `payee` e `tool`. O coordenador
recalcula esses dados no mundo, depois dos eventos concorrentes.
O intervalo começa a partir da confirmação anterior, tem a duração
exata da etapa e termina até o fim da janela livre. A qualificação
atual é obrigatória mesmo com o comprovante da etapa anterior.
Acesso negado, local fechado, horário ocupado, tempo insuficiente,
termos alterados ou pré-condição perdida encerram o plano. O bloqueio
de acesso é informado apenas ao tentar. A aceitação não revela o
estado da oficina. A confirmação real de outro morador, como a
permissão do credor, deve preceder o acesso `OPEN`.

Apenas a etapa confirmada paga o devido à conta combinada. O livro
libera essa parcela antes da transferência no mesmo lote. A ferramenta
permanece reservada até o fim, inclusive durante a aula. A confirmação
final ou o abandono libera as reservas remanescentes. O estado guarda
as etapas concluídas, o total pago e o último abandono com meta, raiz,
etapa, motivo, causa percebida, gasto, instante e eventual versão
aprendida. A revisão conserva a falha mesmo se o próximo plano
for concluído. O recibo de tentativa pode alimentar o arquivo pessoal
por um fato de percepção direta. A contagem de tentativas de MEN-04
continua exigindo esse fato. Não inferir experiência apenas da projeção.

## Integridade e restauração

O coordenador publica estado e livro juntos. Cada confirmação
`expected` reproduz o `hashState` da decisão original ou do estado
ativo anterior, obtido do diário autenticado. Essa igualdade detecta
uso de uma revisão velha. A autenticação, o controle de concorrência,
a verificação da aprendizagem e o acesso a dados privados continuam
sob responsabilidade do coordenador. Não aceitar um novo resumo
calculado pelo chamador sobre dados que ele mesmo forneceu.

- `INVALID_PLAN` identifica pedidos fora do esquema ou sem rota aceita.
- `INVALID_VIEW` recusa leituras de outro titular, corte incompatível
  ou substituição de um compromisso pessoal ainda ativo.
- `STALE_PLAN` recusa revisão, titular, instante ou etapa incompatível.
- `INVALID_WORLD` indica inconsistência estrutural do livro, do registro
  das reservas ou do lote, inclusive uma operação contábil repetida.

Nesses erros, o coordenador preserva o corte íntegro, reconstitui a
situação e reapresenta o pedido corrigido. Uma reserva perdida no livro
real representa uma falta de recurso. As demais são liberadas, sem
tocar a conta de outra pessoa. Uma continuação que nem guarda todas as
referências contratadas é inconsistente e não autoriza alterações.

Para reabrir, validar o livro com `parseVillageLedger`, validar arquivo,
anotações e índices pessoais, repetir os comandos aceitos da versão 1
e conferir a revisão reconstituída. O estado interno contém as causas
e hipóteses do titular. Não o mostrar a outros moradores ou enviar
para modelos. O [ensaio](<../../eval/village/plans/README.md>) compara
os cortes de aceitação, aula e encomenda. A
[medição](<../evaluation/2026-12-22-men-06-village-plans.md>) descreve
os dados sintéticos e a primeira divergência nos dois controles.

## Nova oportunidade após uma recusa

Para o cenário pendente de MEN-04, incluir no arquivo duas cópias
diretas da mesma recusa do passo 30 e reabrir a decisão no segundo
87.121, depois de renovar a aprendizagem daquela etapa. A condição
de acesso tem frequência anterior de 6.000 pontos-base. A única
experiência deve mudar a estimativa para 3.333 e favorecer o emprego.
Manter a causa do abandono. Comparar em separado os recibos de proposta
de MEN-04 para a mesma receita nas duas datas. Exigir outro endereço
de sorteio apenas quando a nova proposta for solicitada.

## Ações aprendidas por contato

Para ofertas que exigem uma técnica, o coordenador usa
`composeLearnedVillagePlan` de [MEN-07](<village-skills.md>).
O repertório do mesmo titular e instante fornece as provas de prática.
Uma ficha de oferta não pode inventar sua causa, dono ou data de
aprendizagem. As demais etapas de autorização conservam as regras
deste documento.
