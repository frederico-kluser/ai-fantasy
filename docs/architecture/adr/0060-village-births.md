# ADR 0060 — Uma identidade por nascimento e apoio rastreável

- **Status** — Proposto
- **Data** — 2026-12-22
- **Decisores** — @frederico-kluser
- **Relacionado** — [VID-05](<../../planning/prompts/VID-05.md>),
  [VID-01](<0044-village-life-stages-and-functional-capacity.md>),
  [LAR-05](<0048-village-housing-rights.md>),
  [VID-04](<0050-village-family.md>),
  [VID-03](<0056-village-health.md>) e
  [R09](<../../studies/AI-Fantasy-Pesquisa.md>)

## Contexto

Um corte da campanha pode coincidir com a mudança de endereço ou com o
nascimento. Usar a casa como chave da gestação duplicaria o caso na mudança.
Lançar toda identidade na população inicial faria uma criança aparecer
antes do nascimento. Confundir responsável com genitor apagaria arranjos
familiares com outros cuidadores.

## Decisão

1. Uma oportunidade dirigida ou sorteada é um fato estável ligado à pessoa.
   As fases, o desfecho e a mudança residencial usam o mesmo relógio.
   O histórico avança somente pelos instantes de mudança.
2. No nascimento, a consolidação usa o alocador de fatos e o registro de
   moradores. O bebê recebe um fato próprio, uma data exata e, quando há
   família de residência identificada, um ordinal local. O ingresso amplia a
   coorte de vida e parentesco. O perfil de cada pessoa anterior e as
   relações passadas são preservados. Consultas familiares anteriores ao
   nascimento omitem o bebê.
3. A moradia usa uma transição datada de LAR-05, com a pessoa acompanhada
   já ocupante da casa. O direito fica separado de posse, título, entrada
   e residência fundadora. Uma casa lotada deixa pendência explícita. A
   falta de lar ou de cuidador não elimina a identidade.
4. O papel de cuidado de VID-04 registra os responsáveis disponíveis. Uma
   perda identificada por fato, instante e pessoa encerra os vínculos de
   cuidado pertinentes. Preservar a demanda e a parcela sem responsável.
   VID-03 continua sendo a autoridade sobre o atendimento efetivo.
5. Para retomar, validar a revisão de abertura, reconstruir a sequência pelo
   plano versão 1 e verificar o hash do estado no corte. Repetir um corte
   concluído preserva o resultado. Nenhum efeito parcial sai de uma
   transição recusada.

## Consequências

O coordenador de VID-07 pode conciliar os fatos de nascimento e óbito
usando a mesma tríade de fato, instante e morador. A identidade permanece
no registro histórico mesmo quando há perda. A interpretação demográfica
dos óbitos pertence à etapa seguinte. Um recibo de perda de responsável
serve à gestão de cuidado e não deve ser contado novamente como óbito.

Os [parâmetros](<../../engineering/village-births.md>) têm função de
controle sintético. O ensaio não estima taxas reais, condições clínicas
ou probabilidades de atendimento. Estes dados permanecem internos ao motor.

## Verificação e reversão

Confrontar o avanço inteiro com retomadas antes, durante e após o
nascimento, inclusive quando falta vaga ou responsável. Preservar o plano
e o primeiro corte divergente. Reverter a revisão completa e reconstruir
a partir da abertura anterior ao primeiro ingresso, pois um consumidor
antigo desconhece a nova transição de moradia.
