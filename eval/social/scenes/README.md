# Preparação dos cenários autônomos

O [catálogo de pares](<pairs.json>) contém as oito famílias do [contrato](<../../../docs/engineering/social-simulation.md>) e a condição controlada de cada comparação. Cada entrada indica uma cena de origem, o que congelar, o fator que muda, o caso de fronteira e o desfecho que pode surgir. Os campos descritivos são insumos para materialização por CEN-01. Aberturas e verificações de alcance ainda aguardam o executor e o CI remoto.

| Par | Cenário | Diferença entre A e B |
| --- | --- | --- |
| S01 | O segredo de Iara | posição inicial de Lina |
| S02 | O reencontro | configuração de convivência no intervalo |
| S03 | Ofensa e reparação | evidência percebida pela testemunha sobre a ofensa |
| S04 | Cid na reunião | oportunidade percebida de avisar |
| S05 | Urgência na cabine | estado corporal inicial de Iara |
| S06 | Dois pares na mesma sala | distância entre os pares |
| S07 | Mesa sem crise | evidência acessível ao autor de que o destinatário entendeu |
| S08 | Contato, mediação e recuo | distância inicial entre autor e alvo de TOUCH |

## Materializar os pares

1. Leia a cena de origem em [`eval/scenes`](<../../README.md>). Preserve-a como referência histórica e use uma cópia preparada. A montagem nova conserva apenas dados da abertura. Use `player: null` e controle automático em cada fatia.
2. Derive os dois estados da mesma base, inclusive posições válidas e projeção de fatos. Fixe ID, elenco, sementes e janela. Produza um diff de configuração que mostre o único fator de cada par e enumere os efeitos derivados. Quando faltar um recurso do motor para construir a variante, registre a lacuna.
3. Para o caso de fronteira, posicione a avaliação imediatamente antes da decisão sensível, com pré-condições verificáveis. Para o ensaio espontâneo, deixe a regra do NPC decidir a sequência. Colete todos os pares. Inclua no denominador ausência do evento de interesse e a parte que não completou a janela.
4. Conserve A/B, retomadas, paráfrases e sementes da mesma história na mesma partição. As oito histórias aqui formam uma base de cenários, sem tamanho efetivo para aprovar dispensa de consultas.
5. Integre o contrato SIM-01 e use o [prompt CEN-01](<../../../docs/planning/prompts/CEN-01.md>) para transformar a preparação em pares executáveis. As cenas originárias, o ouro existente e a camada de avaliação do produto têm seus próprios formatos.

## Sementes e observação

O piloto usa as sementes de cena 1–5 e a coorte principal usa 1–50, com semente de elenco 11. Cada lado abre seu próprio estado. S02 reutiliza o fechamento canônico da primeira fatia para os dois intervalos comparados de 72 horas, com uma janela de 12 passos no reencontro e destaque para os seis primeiros atos. O limite geral é 40 passos por fatia. Em cada execução, registre separadamente ticks, atos, passo em que acabou a observação e motivo de parada.

Exemplo de chave de observação em S04:

```text
familia=S04; historia=reuniao-rota-v1; castSeed=11; sceneSeed=3; lado=B
fatia=1; passo=<observado>; npc=Cid; oportunidade=<observada>
elegivel=<sim|nao>; candidato=<sim|nao>; escolhido=<sim|nao>
causa=<causa comprovada ou indeterminada>; hash=<hash real do executor>
```

Os exemplos acima são de preparação. Os campos entre sinais de menor e maior devem ser preenchidos somente com dados produzidos pela execução remota.
