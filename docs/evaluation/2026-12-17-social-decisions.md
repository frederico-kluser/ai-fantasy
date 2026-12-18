# Respostas de referência do Gemini Decision 2 · 17/12/2026

DEC-03 executou somente `google/gemini-decision-2` pela Decisions API v1 do
OpenRouter. As duas coletas confirmaram a revisão retornada
`google/gemini-decision-2-20261215`. O Prompt Builder foi fixado no commit
`d2ed388e9ae9c5eae5742297395851027409b5a0`. O servidor em loopback enviou só
o contexto sintético observado e as três perguntas. Os gabaritos permaneceram
com o avaliador. [Modelo no OpenRouter](<https://openrouter.ai/google/gemini-decision-2>).

| Lote | Casos × repetições | Consultas válidas | Tokens de entrada | Custo por recibo |
| --- | ---: | ---: | ---: | ---: |
| Desenvolvimento | 29 × 2 | 58/58 | 28.020 | US$ 0,0028020 |
| Calibração | 27 × 2 | 54/54 | 26.092 | US$ 0,0026092 |
| Total confirmado | 56 × 2 | 112/112 | 54.112 | US$ 0,0054112 |

O relatório do Prompt Builder e os recibos ficam nos artefatos de
[desenvolvimento](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50178866793/artifacts/17174746142>)
e [calibração](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50179139354/artifacts/17174801359>).
Os índices permanentes de [desenvolvimento](<../../eval/social/decisions/reference/development.json>)
e [calibração](<../../eval/social/decisions/reference/calibration.json>) ligam caso, repetição,
resposta, distribuição, recibo, digest da pergunta e provedor. Os pedidos podem ser
reconstruídos pelos casos e perguntas versionados em
[desenvolvimento](<../../eval/social/decisions/development.json>) e
[calibração](<../../eval/social/decisions/calibration.json>).

## Variação e divergências

| Pergunta | Desenvolvimento | Calibração | Critério |
| --- | ---: | ---: | --- |
| Atitude | 56/58 | 54/54 | Classe declarada |
| Limite físico explícito | 56/58 | 54/54 | Probabilidade maior ou igual a 0,5 |
| Tensão observável | 50/58 | 48/54 | Faixa de maior probabilidade |

As duas repetições concordaram nas três classificações discretas para os 56 casos.
A distribuição de probabilidade pode variar mesmo com a mesma classe. As 112
respostas tiveram contrato válido e zero recusas. O OpenRouter registrou 48 chamadas
com provedor `Google` e 64 com `Google AI Studio`.

Em `S05-d01`, o modelo marcou `limite` nas duas repetições, ante `outro`
no gabarito. Em `S08-d03`, a postura de mediação coexistiu com uma inferência de
limite físico explícito em ambas as tentativas. O gabarito marcava ausência desse
limite. Esses casos são candidatos a revisão independente. A concordância com
rótulos provisórios permite comparar abordagens e avaliar desacordos. A promoção
depende de anotação independente, volume por família e validação na reserva.

## Contabilidade e interrupções

O teto operacional foi US$ 0,25. A abertura dos dois lotes concluídos foi limitada a
US$ 0,115 por lote. Foram reservados US$ 0,02 para duas tentativas sem recibo em
[execuções anteriores](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50176590978>)
e [50177430413](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50177430413>).
Uma perdeu a resposta de rede. A outra foi interrompida enquanto a primeira requisição
estava em andamento. Seu custo permanece desconhecido e fora do total confirmado.
A verificação de autenticação em separado retornou HTTP 200 sem inferência.

A ponte passou a aguardar cada recibo mesmo quando o Prompt Builder apresenta
pedidos em paralelo. O contador conservador arredondou cada custo confirmado para
cima em milionésimos de dólar e somou US$ 0,005462. O valor de uso do provedor
é US$ 0,0054112. O workflow bloqueia repetição automática de lotes pagos.
O ambiente da coleta permite apenas a ramificação principal após a execução do PR.

A reserva final de 25 casos permaneceu intacta nesta etapa. Seu uso posterior
está na [avaliação de MAT-03](<2026-12-17-held-out-routing.md>). O motor usa as
regras determinísticas para simular. Estas respostas são material de
desenvolvimento e calibração para MAT-02.
