# Alcance do contato e reação social

LIM-01 verifica o ato `TOUCH` existente no motor e dá visibilidade a
admissibilidade, classificação para o sorteio e contato observado. A mesma
distância permite leituras sociais diferentes quando o tom percebido muda.

| Controle | Resultado exigido |
| --- | --- |
| Mesmo estado de alta raiva, alvo a uma célula | O gerador pode propor o contato e a validação espacial é satisfeita. |
| Mesmo estado, alvo a duas células | O gerador exclui o contato e a validação devolve `TARGET_TOO_FAR`. |
| Mesma distância, destinatário lê tom caloroso ou agressivo | A valência da leitura muda de +2 para −3 no caso controlado. |
| Alguém chega após o episódio | A pessoa pode receber o relato por um participante como `TOLD`. |
| Observador que não percebeu o contato | O ato não produz deltas naquele observador. |

Os diagnósticos passivos contam todos os candidatos de contato antes da
classificação. Contam também a parte deles em tom agressivo. A gravação
canônica mantém o evento para o contato efetivamente resolvido. Dessa
forma, a coorte pode registrar distância, falta de oportunidade, ou a
escolha de outro ato sem usar o número de contagens físicas como meta.

## Coorte espontânea

A [rodada no GitHub Actions](https://github.com/frederico-kluser/ai-fantasy/actions/runs/50199840547)
reproduziu 400 pares com zero inferências. A unidade desta tabela é a
escolha do NPC. Uma escolha pode conter vários candidatos de contato.

| Família e condição | Escolhas | Contato admissível | Tom agressivo admissível | Contato no sorteio final | Contato resolvido |
| --- | ---: | ---: | ---: | ---: | ---: |
| S03 A | 2.000 | 725 | 99 | 0 | 0 |
| S03 B | 1.998 | 1.130 | 525 | 0 | 0 |
| S08 A | 1.993 | 1.175 | 638 | 0 | 0 |
| S08 B | 2.000 | 0 | 0 | 0 | 0 |

O contraste de alcance aparece na lista de candidatos de S08.
Mesmo com contato válido em S08 A, outras ações ocuparam as posições do
sorteio. Em S03, há [intervenções verbais observadas](<2026-12-17-witness-mediation.md>).
A associação entre uma mediação e contato posterior fica sem denominador
natural nesta rodada. Os testes controlados sustentam a avaliação de
alcance, valência e entrada tardia da testemunha.
