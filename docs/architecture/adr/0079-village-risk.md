# ADR 0079 — Separar chance percebida e disposição de arriscar

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [MEN-04](<../../planning/prompts/MEN-04.md>),
  [valores pessoais](<0065-village-values.md>),
  [agenda](<0072-village-goals.md>),
  [projeção de consequências](<0075-village-outcomes.md>)

## Contexto

Um trabalho certo e uma missão perigosa podem ter o mesmo ganho médio.
Se parte da recompensa sustenta um filho, a pessoa pode preferir a
missão. A espera também pode causar uma perda. Precisamos identificar
qual informação a pessoa usou e que parte da diferença veio da
disposição de enfrentar a perda.

## Decisão

Comparar as consequências percebidas por MEN-03 no corte da agenda.
Quando houver exemplos diretos comparáveis para uma pergunta binária,
ajustar a chance de sucesso pelo histórico próprio. A inteligência
limita quantos exemplos a pessoa recupera. A confiança declarada fica
no diagnóstico. Preservar hipóteses sobre terceiros e caminhos com
várias condições como MEN-03 os entregou.

Cada saldo já carrega o adiamento previsto pela agenda. A cada alvo
adicional atribuir uma mudança líquida por ramo, com o peso pessoal
de PSI-05. Uma segunda justificativa para o mesmo benefício não dá ao
alvo outro voto. Calcular a referência, a exposição a perdas e uma
única política de risco por vez. A coragem modula a tolerância. A
variante assimétrica altera o valor das perdas. A pressão encarece
esperar. A impulsividade dispersa a escolha. A paralisia transfere
massa à espera depois da comparação.

O painel individual é descartável e conserva os motivos de recusa.
Normalizar variantes por efeito antes de aplicar uma tabela inteira
de logit. Com mais de 32 efeitos, comparar toda a lista e sortear
entre os máximos, conservando a transferência para a espera. Usar
um único endereço TEM-02 para a proposta, independente dos eventos
que resolverão a ação. O coordenador conserva o recibo e revalida
as condições materiais antes de executar.

## Consequências

- Alterar a coragem com os mesmos recibos preserva as probabilidades.
  A diferença entre decidir e executar continua identificável.
- Os parâmetros são hipóteses do ensaio. Três tentativas pessoais
  podem representar mal a próxima missão. Tipos de tarefa distintos
  exigem proposições próprias.
- A agenda fornece identificadores de ofertas. Duas tarefas com
  os mesmos efeitos visíveis compartilham peso. Quem introduzir
  outro efeito terá de incluí-lo na chave de equivalência.
- A leitura da história pessoal custa uma projeção do arquivo.
  O limite de alternativas da tabela controla a seleção e não limita
  o tamanho de um arquivo de campanha.

## Alternativas consideradas

Combinar tolerância linear e aversão assimétrica cobraria a mesma
perda por dois caminhos. Escolher só os cinco primeiros excluiria
uma sexta opção viável. Simular um desfecho real durante a avaliação
misturaria previsão e experiência. Os controles comparam as políticas
sobre os mesmos saldos privados.

## Verificação e reversão

Consulte a [especificação](<../../engineering/village-risk.md>) e o
[relatório](<../../evaluation/2026-12-22-men-04-village-risk.md>).
Se a massa exceder o limite, um alvo receber valor duplicado ou a pessoa
souber de um resultado futuro, guardar entradas, endereço e primeiro
corte divergente. Voltar ao valor esperado de MEN-03 e reverter a
comparação, as exportações e o ensaio juntos. O formato de campanha
continua o mesmo.
