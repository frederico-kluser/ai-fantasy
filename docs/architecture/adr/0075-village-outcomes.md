# ADR 0075 — Comparar futuros curtos com pistas pessoais

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [MEN-03](<../../planning/prompts/MEN-03.md>),
  [inferência](<0066-village-inference.md>),
  [agenda](<0072-village-goals.md>)

## Contexto

Uma aprendiz pode acreditar que a oficina aceita encomendas mesmo
depois de fechada. Consultar o estado atual do estabelecimento daria
à personagem uma informação que ainda não recebeu. Ignorar o segundo
passo de um plano faria a aula parecer sempre pior que o emprego
imediato. Imaginar apenas a resposta favorável também distorceria a
comparação.

## Decisão

Projetar até três etapas de uma sequência conhecida para cada opção
estudada da agenda. O motor só recebe a agenda pessoal, a formação,
o leitor de alegações do morador e suas hipóteses registradas. Uma
previsão pessoal anterior pode ser comparada às notícias do novo corte.
Nenhuma operação de projeção altera o mundo, aciona um modelo ou
avança um sorteio.

Usar a mesma leitura de pistas e a mesma contagem de nós de MEN-01.
As etapas de uma sequência podem depender de uma versão declarada.
Para o nível zero, contar a parcela de apoios independentes percebidos
daquela versão. Quando a etapa depende de uma crença atribuída,
seguir uma trilha de informantes com evidência reconhecida. Cobrar
cada consulta antes de fazê-la. A hipótese é privada e pode estar errada.

Manter uma referência imediata para cada alternativa de MEN-02, inclusive
a espera. Registrar o valor de confirmação e o de recusa de cada etapa
condicional. Só a confirmação dá acesso à próxima etapa. Conservar a
massa total de probabilidade e somar todos os desfechos antes da divisão.
Se a sequência perder uma resposta por falta de orçamento, descartar
a avaliação inteira da receita e conservar o custo computacional gasto.

Uma versão contrária aceita pela pessoa com apoio posterior à previsão
original permite identificar uma expectativa desmentida. O diagnóstico
não entra na decisão. A aplicação de um ato real exige nova verificação
de acesso, prazo, dinheiro e agenda.

## Consequências

### Benefícios

- Duas oficinas que só diferem por uma conversa privada permanecem
  indistinguíveis para uma pessoa sem notícia.
- Os motivos de interrupção distinguem risco percebido, falta de pista,
  prazo, ciclo e limites de busca.
- MEN-04 recebe os valores e as massas terminais separados da tolerância
  individual ao risco. A agenda preserva seu conjunto original.

### Custos e riscos

- A frequência dos relatos é uma hipótese de trabalho. A proporção de
  versões favoráveis pode superestimar a chance de sucesso.
- As sequências locais não representam todas as combinações possíveis.
  A limitação de profundidade pode ocultar uma vantagem tardia.
- O limite de nós controla as expansões. A construção do índice de
  evidências e a leitura da agenda têm custo próprio. Medir vários anos
  de decisões exige um ensaio maior.

## Alternativas consideradas

Executar uma cópia integral do mundo abriria acesso a informações
desconhecidas. Sortear uma única resposta ocultaria os outros desfechos
e exigiria geradores adicionais. Uma busca geral teria de demonstrar
ganho sobre a receita curta em exemplos reservados. O controle de
dois passos já permite calcular o valor exato da sequência conhecida.

## Verificação e reversão

A [especificação](<../../engineering/village-outcomes.md>) contém os
limites e a lista inicial. O [relatório](<../../evaluation/2026-12-22-men-03-village-outcomes.md>)
compara o cálculo com a enumeração, o acesso às notícias e a reabertura.
Se a projeção antecipar uma pista, preservar as duas entradas e o
primeiro corte diferente. Retomar a agenda imediata e reverter a
projeção com sua exportação e a extração da leitura de MEN-01.
Os formatos persistidos das dependências continuam válidos.
