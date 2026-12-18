# ADR 0032 — Usar o histórico por interlocutor no reencontro

- **Status** — Proposto em VIN-02
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0023, ADR 0028, ADR 0030, S02

## Contexto

O mesmo NPC pode procurar alguém de quem sentiu falta e hesitar em pedir
ajuda a outra pessoa. Uma reputação pode divergir entre testemunhas e
destinatários de relatos.

## Decisão

O motor deriva a reputação e a expectativa de cooperação de até 18
episódios detalhados do próprio ator. A contribuição por episódio depende da
fidelidade. Uma ofensa pesa até 500 pontos observada diretamente ou 250
relatada. Uma oferta de ajuda pesa até 400 ou 200, respectivamente. A
reputação fica entre −1500 e 1500. Metade dela pesa a disposição para
contar um segredo a esse interlocutor.

Respostas a pedidos percebidas diretamente pelo ator registram experiências
por contraparte. Uma recusa vale −300, aceite parcial 100 e aceite
integral 350. A soma limitada a ±900 ajusta os candidatos de pedido a essa
pessoa. Experiências posteriores podem recuperar a expectativa pelo
mesmo cálculo. O diagnóstico do turno oferece os ids da evidência e o
déficit dirigido de intimidade. A saudade deriva da separação, do tempo
decorrido e do vínculo com aquela pessoa. Aproximar, saudar ou conversar
com ela usa um terço desse déficit, limitado a 600 unidades de utilidade,
somado aos termos dos atos disponíveis.

A reputação vem da própria versão aceita do fato. Uma terceira pessoa
sem essa memória tem expectativa neutra sobre o episódio. A cristalização
do traço conserva os limiares de repetição, magnitude e múltiplas fatias.

## Consequências

- Alguém pode preferir contar um segredo a um amigo e pedir ajuda a outro.
  Trajetórias diferentes permitem que essa preferência mude depois de
  respostas contrárias às anteriores.
- A janela compacta favorece experiências recentes ainda lembradas. A
  influência de um episódio pode desaparecer quando ele deixa a janela.
- A evidência mede padrões simbólicos de iniciativa. A plausibilidade
  social ainda pode ser examinada por avaliação humana.
