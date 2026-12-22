# Óbito, tempo exposto e compromissos da vila

## Plano de testes registrado antes da implementação

1. A pessoa 0 termina um turno e inicia outro. Morre antes do pagamento
   do primeiro. Manter o crédito, o saldo, a dívida, o título da casa e a
   responsabilidade de cuidado de 2 em pendências distintas. Atribuir as
   pendências ao espólio identificado por pessoa e fato. Manter a memória
   anterior de outro morador.
2. Interromper o segundo turno e recusar a oferta no mesmo instante do óbito.
   Conferir também a consulta para uma proposta nova após o óbito. Não
   descontar mais tempo de risco nem repetir o evento ao estender o corte.
3. Receber duas saídas no mesmo segundo em ordens opostas. Registrar só
   uma causa terminal e manter os candidatos da disputa no diagnóstico.
4. A testemunha recebe a notícia no instante. Um parente só a recebe se a
   testemunha a comunica. Recusar repasse anterior ao acesso, duplicação de
   morte e reutilização de identificação. A notícia preserva a procedência.
5. Conferir o relógio de risco sob taxa nula, mudança etária, episódio
   funcional e partições. Comparar os extremos da aproximação inteira e
   a primeira passagem com o relógio de referência. Repetir em ordem
   inversa, sem recorrer a tempo de máquina no motor.
6. Exigir a mesma solução na reabertura a partir de entradas serializadas.
   Reproduzir o relatório por comando e conferir a superfície pública.

## Contrato da VID-06

`mortalityAt(context, request, at)` projeta uma pessoa entre a abertura
e o corte inclusivo. O [pedido v1](<../../packages/engine/src/village/mortality-schema.ts>)
contém chave, pessoa, fato reservado, episódios funcionais de VID-03, choques
efetivos, atividades, ordens de salário ainda pendentes, testemunhas e
repasses. A validação antecede a publicação. O contexto fornece a fundação
e os livros já validados de vida, família, moradia, contas e arquivo.

O calendário e as datas de nascimento devem coincidir entre os registros.
A leitura parte sempre da mesma abertura comprometida. Variar o corte
mantém a identidade do episódio e a chave. A projeção usa o grafo de
cuidado e os saldos conhecidos na abertura e consulta os direitos pelo
instante de efeito. Uma mudança externa desses livros durante a exposição
exige levar o novo livro ao coordenador antes de entregar o espólio. Uma
consulta posterior não é uma nova abertura nem autoriza sortear de novo.
Para reconstituir, preservar a abertura, os identificadores e o diário.

### Primeira passagem

A idade muda nos aniversários observados de VID-01. Quem tem data desconhecida
mantém o passo declarado. Cada fronteira de idade e cada começo ou fim de
episódio de saúde divide a exposição em intervalos `[from, until)`. O perfil
vale à esquerda. No segundo exato de uma passagem, o risco acumulado pertence
ao intervalo que termina. Dois episódios da mesma causa ocupam a união de
seus intervalos. O cronômetro para ao primeiro choque explícito ou ao esgotar
o saldo. Um corte de leitura não encerra um episódio.

A unidade é um segundo de campanha. O ano de exposição fixo tem 31.536.000
segundos. O sorteio de espera usa `SHARED_SHOCK`, propósito 61, entidade
igual ao morador, instante da abertura, ocorrência 1 e posição 0. Para o
índice uniforme `i` em 2²⁴ posições, o centro é `u = (i + 0,5) / 2²⁴`.
Aproximamos `ceil(−ln(u) × 10⁷)` uma única vez. O cálculo usa normalização
binária, 48 bits fracionários de log₂ por quadraturas inteiras e a parte
inteira de `ln(2) × 2⁶⁴`. O produto por segundos do ano cabe no inteiro
seguro, inclusive no primeiro centro. O estado persistido só recebe números
inteiros seguros. As operações com inteiros grandes são temporárias.

A cada intervalo, seja `R` a soma das quatro taxas. Para saldo positivo
e `R > 0`, a duração efetiva é o menor entre o intervalo e
`1 + div(saldo − 1, R)`. Descontam-se exatamente `R × duração` unidades,
com piso zero. Isso evita multiplicar a taxa por todos os segundos de um
horizonte longo após a morte. Com taxa nula, passam todos os segundos sem
consumir saldo. Partições preservam o desconto em qualquer trecho com a
mesma taxa. Os segmentos, a espera, o saldo e a origem do sorteio ficam
disponíveis para auditoria.

Quando o saldo zera, a causa recebe os quatro pesos do último intervalo
e o propósito 63. Um choque explícito no mesmo instante prevalece.
Choques simultâneos entram por fato crescente em um único desempate uniforme
`TIE_BREAK`, propósito 62. O recibo guarda os candidatos, o vencedor e o
sorteio. Mesmo nessa coincidência, o saldo e a lista de segmentos preservam a
evidência da passagem de fundo. Choques posteriores ficam sem efeito.

### Hipóteses de cenário

As taxas abaixo são intensidades por dez milhões de anos de exposição.
São escolhas sintéticas do perfil v1 para exercitar o mecanismo de
[R09](<../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>).
A curva de fundo usa os passos funcionais de VID-01 para testar a queda
na infância e o crescimento na idade avançada. Os incrementos distinguem
três restrições de VID-03 por duração e sobreposição. Não há parâmetros
clínicos, simulação de órgãos ou inferência sobre pessoas reais.

| Origem | Condição | Intensidade |
| --- | --- | ---: |
| Passos 0 a 4 | nascimento, 1, 2, 6 e 12 anos | 120.000, 20.000, 18.000, 15.000, 15.000 |
| Passos 5 a 9 | 13, 16, 18, 25 e 50 anos | 18.000, 25.000, 40.000, 40.000, 100.000 |
| Passos 10 a 15 | 65, 70, 75, 80, 85 e 90 anos | 240.000, 400.000, 660.000, 1.100.000, 1.800.000, 3.000.000 |
| Episódio funcional | doença, lesão ou incapacidade em curso | 200.000, 350.000, 500.000 |
| Acidente ou desastre | fato terminal explícito do cenário | Sem taxa de fundo duplicada |

O perfil evita uma tabela compartilhada e escolhe resolução de 10⁻⁷
para manter a espera em inteiros seguros. A menor intensidade positiva
quantizada, o arredondamento para o segundo seguinte e os extremos dos
centros uniformes limitam a representação de eventos raros. A comparação
numérica do [ensaio](<../evaluation/2026-12-22-vid-06-village-mortality.md>)
cobre uma amostra fixa. Uma curva observada em campo exigiria outro perfil.

### Fechamento e notícia

`canActAt` admite uma proposta apenas no intervalo coberto e estritamente
antes da morte. A etapa de composição deve consultar essa condição ao
oferecer novas ações. A agenda preserva os segundos de cada turno encerrado,
interrompido ou cancelado. Um turno que termina no instante do óbito
conserva o crédito. Uma oferta que começa no mesmo segundo fica cancelada.

O par `resident` e `death` identifica o espólio. Ele mantém as contas
pessoais, reservas refletidas nos saldos, direitos na moradia, dívidas e
recebíveis em aberto, dependentes diretos de cuidado e pagamentos pendentes
de turnos inteiros cumpridos. O contrato por turno só recebe ordens ainda
sem recibo, uma por fato e operação, com destino em conta própria e moeda
conhecida. A interrupção conserva os segundos, sem atribuir um salário
inteiro. Contratos por minuto usam a folha específica. A sucessão decide a
alocação posterior. Os livros de origem permanecem íntegros.

O arquivo ARQ-01 atribui seu próprio identificador sequencial à ocorrência
`DEATH`. O fato causal de campanha continua em `terminal.fact`. A única
informação copiável é `DEATH_NOTICE`, valor 1 e sujeito igual à pessoa.
A lista de possíveis destinatários mantém o mesmo conteúdo em todos os
cortes. O arquivista vê o fato. Cada morador precisa de um recibo, mesmo
quando poderia receber a informação. A testemunha recebe a primeira cópia.
O repasse requer uma cópia anterior e conserva a raiz. No caso de várias
cópias usa-se a primeira, por instante, fonte e destinatário. A mensagem
chega somente no corte devido. Causa, contas e dependentes permanecem
privados. Um erro de referência invalida o rascunho completo.
