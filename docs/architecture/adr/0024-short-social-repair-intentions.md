# ADR 0024 — Retomar reparação conforme a oportunidade observada

- **Status** — Proposto em INT-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0023, S03, PR #71

## Contexto

Um pedido de desculpas compete com outras ações a cada turno. A presença de alguém
que pode ouvir pode adiar a reparação. Se a oportunidade reaparece, deve ser possível
ligar a decisão ao mesmo episódio. O pedido de desculpas também cria uma obrigação
de resposta, com ciclo próprio.

## Decisão

A intenção de reparação nasce de um ato recente da própria pessoa, registrado como
ofensa a um destinatário individual e com cópia direta. É reconstruída até 60 ticks
após a origem, dentro da mesma fatia. O rastro anota origem, alvo, prazo, estratégia
e id da pista. A mesma evidência recupera a intenção após uma mudança de posição.
A oportunidade privada exige que o alvo ouça em volume normal e que nenhum terceiro
visível esteja ao alcance da fala.

- **Retomar** — o primeiro pedido sincero sobre o episódio recebe um ajuste de 0 a
  +750. A expressão inteira é `500 + truncar(autocontrole / 40) −
  truncar((vergonha + medo) / 40)` antes dos limites.
- **Adiar** — a falta de privacidade reduz em 350 a utilidade do pedido sobre o
  episódio. O prazo continua correndo.
- **Aguardar ou esclarecer** — após um pedido, a proposta de repetição perde 350.
  Se a primeira reação direta do alvo for uma pergunta sobre o mesmo episódio, uma
  pergunta de esclarecimento recebe +250 quando há privacidade.
- **Encerrar** — uma aceitação ou recusa direta ligada ao pedido encerra a retomada
  automática sobre o episódio. Após o prazo, a intenção fica indisponível.

A intenção participa do ranking de candidatos válidos. O sorteio existente e as
obrigações conservam os seus próprios contratos. O rastro só projeta esta decisão
para o personagem que a tomou.

## Consequências

- O prazo pode acabar antes da próxima oportunidade de agir. Isso conserva o
  silêncio e permite comparar interrupções com recusa expressa.
- A primeira versão cobre reparação na mesma fatia. A origem, o prazo e a reação
  derivam dos fatos já registrados.
- O protocolo das gravações passa a 0.4.0. O ranking e os rastros podem mudar para
  entradas que disparem o ajuste.
- O custo cresce com as cópias consultadas para candidatos relacionados a fatos.
  O benchmark remoto mede a revisão que integra a decisão.

## Alternativas consideradas

- **Obrigar imediatamente a desculpa** — retiraria disputa com outros atos e
  converteria uma oportunidade em resultado garantido.
- **Guardar um plano permanente na campanha** — acrescentaria migração e regras
  para reencontros sem que a hipótese de curto prazo estivesse validada.

## Verificação

Compare o mesmo episódio com uma testemunha próxima e distante. Compare a recusa,
a ausência de resposta e a expiração. Altere apenas o medo privado do destinatário
e verifique o mesmo ajuste. Use as gravações douradas para validar o replay.

## Referências

- [S03 e INT-01](<../../../ROADMAP.md#int-01>)
- [Modelo de simulação e decisão](<../simulation-model.md#10-decisão-escolher-o-ato>)
