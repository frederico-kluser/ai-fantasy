# ADR 0030 — Separar perdão, confiança e compromisso

- **Status** — Proposto em VIN-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0024, ADR 0028, S02, S03, PR 78

## Contexto

Um pedido de desculpas pode aliviar uma ofensa enquanto a disposição para
confiar um segredo continua baixa. Um compromisso aceito pode sobreviver
à conversa que lhe deu origem.

## Decisão

Uma desculpa percebida como sincera pode reduzir raiva, tristeza e
ressentimento. Aceitá-la reduz a demanda de justiça e aumenta a proximidade.
Esses termos afetam escolhas de conversa. A confiança continua a responder
às suas próprias evidências.

O compromisso de ajudar usa a oferta existente com objeto `PROMISE`. A
aceitação integral percebida diretamente por ambas as partes cria um
registro bilateral com ids da oferta, do aceite, de quem promete e de
quem recebe a promessa. Aceites parciais, recusas da oferta e ofertas sem
aceite integral podem ter efeitos imediatos na conversa.

Cada pessoa conserva até 12 compromissos. Um par pode ter um compromisso
ativo dessa classe. A validade inclui a fatia em que foi aceito e as duas
seguintes. Um `OFFER HELP` integralmente aceito entre as mesmas partes
liquida a promessa ao nível simbólico da cena e soma 600 pontos-base de
confiança no vínculo do beneficiário ao autor. Uma cobrança com
`REQUEST PROMISE` seguida de `REFUSE` diretamente recebido registra a
retirada. A validade vencida fecha o compromisso na transição de fatia
sem produzir um acontecimento. Um registro fechado conserva a referência
à quitação quando houve resposta.

Uma pessoa pode usar o próprio compromisso ativo para favorecer em 700
unidades uma cobrança ou oferta de ajuda existente. Os demais critérios
e o sorteio continuam a decidir qual ato acontece. As transições de
compromisso passam pelo mesmo registro de fatos e pelo replay. A
continuidade aceita campanhas anteriores sem esse campo.

## Consequências

- A reaproximação pode reduzir o conflito sem restabelecer a confiança
  acumulada. O aceite de ajuda oferece uma evidência posterior verificável.
- A interpretação de uma promessa como compromisso de ajuda é deliberada
  e limitada aos objetos existentes. Outros compromissos exigem um objeto
  e uma condição explícita de cumprimento.
- A validade por fatias é reproduzível e depende do recorte do
  experimento. Ela pode durar horas ou dias do mundo simulado.
- Reverter o PR 78 requer reverter os arquivos de replay correspondentes.
  A versão anterior do motor carrega o export anterior à inclusão dos
  compromissos.
