# ADR 0027 — Antecipar a urgência e recuperar reações dirigidas

- **Status** — Proposto em COR-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0024, S05, PR #75

## Contexto

O corpo já influencia a saída e a evolução das emoções. Dois personagens que
disputam o mesmo assunto também precisam poder mudar de assunto, fechar uma
pendência ou se afastar antes de sair. A reação a quem participou do episódio
pode durar um tempo limitado.

## Decisão

A maior necessidade usa as faixas vigentes do corpo. A pressão na escolha
vale `clamp(truncar((necessidade − 5000) / 5), 0, 900)`. Começar um assunto
novo com um relato, conversa ou pergunta perde esse valor. Uma resposta
devida ou um afastamento soma metade. A lista de candidatos e o sorteio
permanecem disponíveis. O alívio crítico precede a conversa e segue o
movimento normal até uma saída transitável.

A reação dirigida usa a última intervenção diretamente percebida daquele
interlocutor nesta fatia. Os exemplos calibráveis são uma ameaça dirigida,
uma provocação, uma acusação e uma oferta. A força inicial de reação usa as
emoções e os laços do observador, é limitada a 400 unidades em cada direção,
e se reduz linearmente até zero.

| Pista | Termo inicial | Duração máxima em ticks |
| --- | --- | ---: |
| Ameaça dirigida | `−truncar((susto + medo) / 50)` | 12 |
| Provocação | `−truncar(vergonha / 30)` | 24 |
| Acusação | `−truncar(ressentimento dirigido / 40)` | 48 |
| Oferta | `truncar(confiança dirigida / 40)` | 18 |

O disfarce que um personagem consegue sustentar se reduz com a urgência.
O autocontrole positivo disponível para a emissão perde
`max(0, truncar((necessidade − 7500) / 4))`, limitado a zero.
Os sinais continuam sendo sorteados e interpretados pela regra de percepção.
Uma aparência de nervosismo carrega incerteza sobre a causa.

## Consequências

- A pressão física pode encurtar uma conversa antes da saída. Em troca, a
  atenção a uma resposta pendente fica mais valiosa.
- A reação se extingue mesmo quando os sentimentos basais continuam no estado.
  O rastro recupera o episódio e a contribuição da reação.
- A passagem física bloqueada conserva a posição e o objetivo de saída. A
  ausência de uma partida no limite de observação continua nos resultados.
- O protocolo do motor muda para versionar a nova utilidade e os sorteios de
  sinais.

## Alternativas consideradas

- **Só medir a partida** — mantém os dados anteriores, mas cobre somente o
  efeito final da necessidade.
- **Impor uma despedida em toda urgência** — facilitaria observar a saída,
  com perda da disputa entre fechar, esperar e continuar.
- **Guardar todas as reações numa agenda persistente** — traz controle de
  múltiplas emoções com custo de estado e manutenção entre fatias.

## Verificação

Varie a bexiga mantendo o restante da situação. Compare uma introdução de
assunto e uma resposta devida. Troque o alvo e envelheça o episódio para
identificar a recuperação. Compare uma célula de saída livre com bloqueio
e mantenha as mesmas percepções de sinal para investigar atribuições.

## Referências

- [Modelo de simulação e decisão](<../simulation-model.md#10-decisão-escolher-o-ato>)
- [S05 e COR-01](<../../../ROADMAP.md#cor-01>)
