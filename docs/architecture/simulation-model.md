# Modelo de simulação — Hermeneutic Core

> **Especificação v1.13 — 2026-12-17.** As **regras** deste documento são contrato do motor. Os
> **números** (taxas, limiares, pesos) são valores iniciais e calibráveis: mudar um número exige
> teste atualizado e nota no PR, não decisão nova. Mudar uma regra exige ADR. Produto em
> [`docs/product.md`](<../product.md>); atos, tabelas de efeito e vieses em
> [atos de conversa](<dialogue-acts.md>); catálogos em [presets](<presets.md>). A v1.1 fechou as
> lacunas apontadas na revisão da v1: números da decisão e da avaliação, ordem do passo,
> movimento, luz, uso da percepção, obrigações de resposta e regras entre fatias; a v1.2
> completou tópicos por ato, respostas, mentiras, saídas e sorteios de abertura; a v1.3 fixou os
> detalhes do sorteio (variante do `splitmix32`, rejeição, registro e forçar caminho) e da
> serialização canônica do hash (CORE-01); a v1.4 fixou o gabarito da grade, a supercobertura, os
> desempates de caminho e de destino, o passo de movimento e as reduções de alcance da fala
> (CORE-02); a v1.5 tabelou os rótulos de laço (tipo e recíproca) e deu nomes de exibição aos
> sinais (CORE-03); a v1.6 fixou o estado do personagem e a ordem das coleções, a leitura dentro
> do tick, quem conta na presença, o envelhecimento da percepção e o modelo de fatos e cópias
> (CORE-04); a v1.7 fixou os sorteios da escuta, as respostas às obrigações e a gravação de
> um ato em fatos e cópias (SOC-01); a v1.8 fixou a ordem e as finalidades dos sorteios dos sinais,
> quem pode notar, a ordem dos pesos da interpretação e o que conta como atualização da percepção
> (SOC-02); a v1.9 fixou o contador de tentativa da stream `generation` (CORE-05); a v1.10 fixou
> a composição das consequências e o que a avaliação passa à gravação (SOC-03); a v1.11 fixou os
> detalhes da decisão e dos turnos (SOC-04); a v1.12 fixou os detalhes do passo, as obrigações de
> quem sai, o hash por passo e o registro, o replay e a ramificação da sessão (SOC-05); a
> v1.13 fechou os detalhes da personalidade e da continuidade (SOC-06).

## 1. Princípios

1. **O motor decide tudo.** Quem fala, o que pretende, como cada um percebe e reage, quando
   alguém vai embora: tudo sai de regras e sorteios do motor. Os modelos de IA só traduzem
   (texto → labels; labels → texto).
2. **Determinismo.** Mesma seed + mesmas entradas ⇒ mesmos eventos e mesmo hash de estado.
3. **Inteiros.** Todo valor de estado é inteiro. Escalas em *basis points* (bp).
4. **Presets.** O motor só conhece catálogos fechados (lugares, arquétipos, atos…). Texto livre
   nunca entra no estado.
5. **Maslow no centro.** As vontades seguem a pirâmide de Maslow, e necessidades de baixo, quando
   não atendidas, abafam as de cima.
6. **Tudo é recalculado a cada fala dita ou ouvida**, considerando corpo, emoções, vontades,
   laços, percepção, traços, lugar, horário, clima e quem está perto.
7. **Sem lacuna para inventar.** Se uma regra precisar de um número que não está aqui nem em
   [atos de conversa](<dialogue-acts.md>) ou [presets](<presets.md>), a tarefa para e o número
   entra primeiro na especificação, no mesmo PR, com teste.

## 2. Unidades e convenções

| Conceito | Convenção |
| --- | --- |
| Escala unipolar | inteiro `0..=10000` bp (0 = nada/bem; 10000 = máximo) |
| Escala bipolar | inteiro `-10000..=10000` bp |
| Probabilidade | inteiro em bp; sorteio uniforme `u ∈ [0, 10000)`; sucesso se `u < p` |
| Divisão | **toda divisão é inteira**, truncada em direção a zero: `div(a, b) = Math.trunc(a / b)`; nas fórmulas, `/` significa `div`; divisor 0 ou argumento que não é inteiro seguro é erro de programação |
| Multiplicação em bp | `mulBp(a, b) = div(a × b, 10000)`; fatores como "×1,5" são escritos `mulBp(x, 15000)` |
| Aproximação de um alvo | `approach(v, alvo, k) = v + div((alvo − v) × k, 10000)` |
| Volta à base | `relax(v, base, r) = base + div((v − base) × r, 10000)` |
| Limites | todo valor passa por `clamp` na faixa da sua escala ao fim de cada regra |
| Tick | **5 segundos** de ficção (`TICK_SECONDS = 5`); 12 ticks = 1 minuto |
| Relógio | `minuteOfDay = (startMinute + div(tick × 5, 60)) mod 1440` |
| Unidade de efeito | `u = mulBp(800, intensidade do ato)` (detalhes em [atos de conversa](<dialogue-acts.md>), seção 7) |

Os produtos intermediários cabem com folga em inteiros seguros do JavaScript (< 2^53). Nada de
`Math.random`, `Date.now`, `Math.pow`, `Math.exp`, trigonometria ou números quebrados no estado.
Ver [regras de desenvolvimento](<../engineering/development-rules.md>).

## 3. A fatia (cena)

Uma **fatia** é uma conversa num lugar, num intervalo de tempo, com um conjunto de pessoas. O
motor simula só a fatia; entre fatias, aplica as regras de continuidade da seção 14.

### 3.1 Lugar e grade

O lugar vem de um **preset de lugar** (ver [presets](<presets.md>)) e é uma grade `W × H`, com
no máximo 48 × 48 células. O índice de uma célula é `y × W + x`; todo desempate espacial usa o
menor índice.

| Tipo de célula | Símbolo | Atravessar | Visão | Fala normal |
| --- | --- | --- | --- | --- |
| `FLOOR` (piso) | `.` | 1 tick | livre | livre |
| `ROUGH` (terreno difícil) | `,` | 2 ticks | livre | livre |
| `DOOR_OPEN` | `d` | 1 tick | livre | livre |
| `DOOR_CLOSED` | `D` | 2 ticks (abre, passa e fecha; continua fechada) | bloqueia | bloqueia |
| `WINDOW` | `=` | não | livre | alcance pela metade |
| `LOW_OBSTACLE` (mesa, balcão) | `o` | não | livre | livre |
| `WALL` | `#` | não | bloqueia | bloqueia |

- Cada célula tem duas marcas: `exit` (saída da cena; só em células atravessáveis da borda) e
  `roofed` (coberta). No preset, "exposto ao clima" **não** = todas cobertas; **sim** = nenhuma;
  **parcial** = o gabarito marca quais.
- **Gabarito.** A grade de um preset vem num gabarito, no formato comum dos presets
  ([presets](<presets.md>), seção 2), validado inteiro na carga: um gabarito inválido é um erro
  que diz o campo e a posição, nunca uma grade pela metade. Os campos e as regras:

  | Campo | Conteúdo | Regras |
  | --- | --- | --- |
  | `rows` | `H` linhas de `W` símbolos da tabela acima | `1 ≤ W, H ≤ 48` (`GRID_MAX`); todas as linhas com a mesma largura; só os sete símbolos |
  | `exits` | as células `exit`, como `{ x, y }` | pelo menos uma; distintas; na borda (`x = 0`, `y = 0`, `x = W − 1` ou `y = H − 1`); de tipo atravessável |
  | `roofed` | `ALL` (todas cobertas), `NONE` (nenhuma) ou máscara | a máscara tem `H` linhas de `W` caracteres: `r` coberta, `.` descoberta |
  | `starts` | posições iniciais sugeridas, como `{ x, y }` | pelo menos 8; distintas; de tipo atravessável |

  A validação segue a ordem da tabela e para no primeiro erro, que aponta, quando há, a primeira
  linha (de `rows` ou da máscara) ou o primeiro item (de `exits` ou de `starts`) que falha. Em
  `exits` e `starts`, a contagem (pelo menos uma; pelo menos 8) vem antes dos itens.
- Propriedades do lugar em bp: `danger` (perigo), `comfort` (conforto), `privacy` (privacidade),
  `noise` (ruído ambiente) e `baseTemperature` (bipolar; "clima" no preset significa 0). Além
  disso, `lit` (iluminado à noite) e `tags` (por exemplo `forest`, `water`, `dark`, `crowd`,
  `enclosed`), usadas pelas associações (5.7).
- **Distância:** Chebyshev (`max(|dx|, |dy|)`), em células.
- **Linha de visão:** supercobertura da reta entre os centros das células; `WALL` e
  `DOOR_CLOSED` bloqueiam. A supercobertura são as células que a reta atravessa e, quando ela
  passa exatamente por um canto, as **duas** células que dividem aquele canto (qualquer uma que
  bloqueie, bloqueia). Só contam as células **entre** as duas pontas: a célula de quem vê e a de
  quem é visto nunca bloqueiam. O cálculo é só com inteiros, em coordenadas dobradas: com
  `nx = |dx|`, `ny = |dy|` e `ix`, `iy` passos já dados em x e em y, o próximo passo compara
  `(1 + 2 × ix) × ny` com `(1 + 2 × iy) × nx`: menor, passo em x; maior, passo em y; igual,
  canto exato (entram as duas células do canto e depois a diagonal). A cobertura de A para B é a
  mesma de B para A, então a visão é simétrica.
- **Caminho:** menor custo em ticks pelas células atravessáveis, com vizinhança de 8 direções;
  entre caminhos de mesmo custo, o que passa pela sequência de menores índices. Uma célula
  ocupada por outro personagem conta como bloqueada. Em detalhe:
  - o custo é o de **entrar** em cada célula do caminho (a coluna "Atravessar": `FLOOR` e
    `DOOR_OPEN` 1, `ROUGH` e `DOOR_CLOSED` 2); a célula de partida não conta;
  - **sem cortar cantos:** um passo na diagonal só vale se as duas células ortogonais vizinhas
    (as que dividem o canto) forem de tipo atravessável; a ocupação não conta para essa regra;
  - **desempate:** vale a sequência de índices lexicograficamente menor. Na prática, a partir de
    cada célula, o próximo passo é o vizinho de menor `custo de entrar + custo restante até o
    destino` e, no empate, o de menor índice.
- **Ocupação:** no máximo um personagem por célula; as posições iniciais são distintas.

### 3.2 Contexto: horário, clima e luz

**Fases do dia** por `minuteOfDay`: `DAWN` `[0, 300)`, `MORNING` `[300, 720)`, `AFTERNOON`
`[720, 1080)`, `EVENING` `[1080, 1320)`, `LATE_NIGHT` `[1320, 1440)`.

**Clima** vem de um preset: temperatura, ruído extra e efeitos (ver [presets](<presets.md>),
seção 3). A tempestade acrescenta a tag `storm` à cena.

**Luz** é um nível da cena, `DAY`, `DIM` ou `DARK`, recalculado a cada tick por
`lightLevel(fase, clima, lugar)`:

1. Base pela fase: `MORNING` e `AFTERNOON` → `DAY`; `EVENING` → `DIM`; `LATE_NIGHT` e `DAWN` →
   `DARK`.
2. Lugar com `lit` e base `DARK` → `DIM`.
3. Lugar com a tag `dark` → um nível mais escuro.
4. Clima `storm` num lugar exposto (sim ou parcial) → um nível mais escuro.

| Nível | Alcance visual |
| --- | --- |
| `DAY` | 20 células |
| `DIM` | 8 células |
| `DARK` | 3 células |

Neblina (`fog`) num lugar exposto reduz o alcance à metade (mínimo 1). Com luz `DARK`, a tag
`dark` passa a valer como presente na cena (para as associações). Ver uma célula exige linha de
visão (3.1) e distância de Chebyshev até o alcance visual.

**Temperatura sentida:** o alvo térmico de cada personagem é
`baseTemperature + mulBp(temperatura do clima, roofed ? 2500 : 10000)`, pela célula onde ele
está.

### 3.3 Participantes

Cada participante tem uma posição na grade e um **modo de controle**: `MANUAL` (o jogador decide
os atos) ou `AUTO` (o motor decide; vale para NPCs e para o jogador que largou o controle). Pode
haver zero ou um personagem do jogador; com zero, a cena é só observada.

## 4. O personagem

| Parte | Conteúdo | Persiste entre fatias? |
| --- | --- | --- |
| Identidade | nome, faixa etária, papel, registro de fala — **apresentação, fora do hash** | sim |
| Traços e aptidões | 5.6 | sim (mudam devagar, seção 13) |
| Tendências e contadores de cristalização | sinal recente de cada traço e há quanto tempo ele se mantém (seção 13) | sim |
| Corpo | 5.1 | sim, com recuperação entre fatias |
| Emoções | 5.2 | não (voltam à linha de base) |
| Vontades | 5.3 | sim |
| Laços | 5.4, um registro por pessoa conhecida | sim |
| Percepção do momento | 5.5, um registro por presente | não |
| Associações | 5.7 | sim |
| Memórias | cópias de fatos (seção 12) | só as memórias marcantes |
| Efeitos de história aplicados | fatos de história cujos efeitos adiados já valeram para ele ([presets](<presets.md>), seção 7) | sim |
| Obrigações, destino de movimento e contadores da fatia (silêncio, repetições, cumprimentos, objetivo da cena) | seções 8, 10 e 11 | não |

**Estado × identidade.** O **estado** do personagem (o que as regras leem e o hash cobre) tem a
posição, traços, tendências, aptidões, deslocamentos de base da história, linhas de base,
emoções, corpo, vontades, laços,
associações, percepções, memórias, os fatos de história cujos efeitos adiados já se aplicaram
(ordenados por id) e a ameaça do último tick (seção 6). A **identidade** (nome,
pronomes, descrição, faixa etária, papel, registro de fala e o arquétipo de origem, para
exibição) é
apresentação, fica fora do hash e nenhuma regra a lê. Toda coleção por pessoa (vontades
dirigidas, laços, percepções) é uma lista ordenada por id crescente do outro, e as memórias são
ordenadas por id do fato; uma entrada ausente vale o padrão da regra (0, laço de desconhecido ou
a prévia da percepção) e é criada quando uma regra a muda. Coisas (objetos, posses, apegos) têm
um id inteiro (`ThingId`); o nome delas também é apresentação.

## 5. Camadas de status

### 5.1 Corpo

Necessidades unipolares (0 = bem; 10000 = crítico), exceto o térmico (`thermal`), que é bipolar.

| Id | Nome | Variação por tick | Modificadores |
| --- | --- | --- | --- |
| `fatigue` | cansaço | +2 | `DAWN`: `mulBp(2, 20000)` = +4; `LATE_NIGHT`: `mulBp(2, 15000)` = +3; +5 por célula andada; +1 com medo ou raiva ≥ 7000 |
| `hunger` | fome | +1 | — |
| `thirst` | sede | +2 | +3 com térmico ≥ 3000 (calor) |
| `bladder` | necessidade fisiológica | +3 | — |
| `pain` | dor | −1 (recupera) | definida pela cena ou por eventos |
| `thermal` | frio (−) ↔ calor (+) | `approach(thermal, alvo, 50)` | alvo pela seção 3.2 |
| `intoxication` | alteração (álcool, febre…) | −1 | definida pela cena |

Faixas: **incômodo** ≥ 5000; **urgente** ≥ 7500; **crítico** ≥ 9000 (para o térmico, o módulo).
A **maior necessidade** é o máximo entre `fatigue`, `hunger`, `thirst`, `bladder`, `pain`,
`|thermal|` e `intoxication`. O valor inicial de cada necessidade vem do estado do dia da cena
(presets, seção 9).

Os modificadores leem o estado do início do tick: o +1 de cansaço, as emoções de antes da
atualização deste tick; o +3 de sede, o térmico de antes do `approach` deste tick (seção 16).

### 5.2 Emoções

A [recuperação na vila](<../engineering/village-emotions.md>) usa as
dez emoções desta seção com curvas em tempo civil. As taxas por passo
abaixo continuam válidas na conversa.

Intensidade unipolar.

| Id | Nome | Id | Nome |
| --- | --- | --- | --- |
| `joy` | alegria | `surprise` | surpresa |
| `sadness` | tristeza | `shame` | vergonha |
| `fear` | medo | `guilt` | culpa |
| `anger` | raiva | `jealousy` | ciúme |
| `disgust` | nojo | `boredom` | tédio |

**Linha de base** de cada personagem (calculada na geração e recalculada quando um traço
cristaliza), limitada a `0..3000`:

| Emoção | Linha de base |
| --- | --- |
| `joy` | `1000 + humor / 4 + sociability / 10` |
| `sadness` | `500 − humor / 10` |
| `fear` | `500 − courage / 10` |
| `anger` | `500 + temper / 10` |
| demais | 0 |

Os acontecimentos de história somam deslocamentos à linha de base (presets, seção 7). O estado
guarda esses deslocamentos por emoção (bipolares, sem limite) e a linha de base é sempre
derivada: `clamp(fórmula + deslocamento, 0, 3000)`. Assim, quando um traço cristaliza (seção 13,
item 5), a linha de base é recalculada sem perder o que o limite de 3000 tinha cortado.

**A cada tick**, primeiro o decaimento e depois os ganhos do tick (associações, tédio, corpo):

- Decaimento: `relax(v, base, 9900)` (meia-vida ≈ 69 ticks, quase 6 minutos de ficção); a
  surpresa usa 9500. O tédio não decai.
- **Tédio** (exceção): sobe +25 por tick em que o ato em andamento não interessa ao personagem e
  +50 por tick de silêncio; cai 1000 a cada ato que lhe interessa ouvido como `DIRECT`, e 2000 se
  esse ato for dirigido a ele com valência positiva (o alívio entra com as consequências do ato,
  `appraiseAct`; [atos de conversa](<dialogue-acts.md>), seção 7.5). Um ato **interessa** a X quando X é alvo, o
  tópico é X, um presente com quem X tem afeto, ressentimento ou atração ≥ 5000, um alvo de vontade
  dirigida de X, uma tag ou coisa associada a X, ou um fato de que X tem cópia.

Ganhos de emoção vindos de atos entram na hora em que o ato é resolvido (seção 9).

Cada associação com uma tag presente conta sozinha (duas associações negativas presentes dão +40
de medo por tick). Os ganhos do corpo leem o corpo **já atualizado** neste tick (seção 16), e cada
linha da tabela abaixo soma uma vez: fome, sede e necessidade fisiológica urgentes ao mesmo tempo
dão `anger` +5, não +15.

**Corpo nas emoções** (ganhos por tick, sem fator de traço):

| Condição | Por tick |
| --- | --- |
| `pain` ≥ 5000 | `sadness` +5, `anger` +5 |
| `hunger`, `thirst` ou `bladder` ≥ 7500 | `anger` +5 |
| `fatigue` ≥ 7500 | `sadness` +5 |
| módulo de `thermal` ≥ 5000 | `joy` −5 |
| `intoxication` ≥ 5000 | `joy` +5, `fear` −5 |

### 5.3 Vontades (pirâmide de Maslow)

Cada vontade tem um **déficit** (0 = satisfeita; 10000 = desesperada) e um **peso** por
personagem (o quanto aquilo importa para ele). Cada personagem tem de 2 a 3 vontades
**dominantes** (peso ≥ 7000). As vontades `intimacy`, `desire`, `care` e `justice` são
**dirigidas**: têm uma entrada por pessoa conhecida (cada personagem da campanha), todas com o
mesmo peso e déficit inicial 0, salvo as criadas por laço ou acontecimento ([presets](<presets.md>),
seções 6 e 7); as demais têm um déficit só. Quando uma regra cita "o alvo" de uma vontade
dirigida sem dizer qual, vale o presente com o maior déficit (empate: menor id).

| Nível | Id | Nome | Como o déficit muda (por tick e por evento) |
| --- | --- | --- | --- |
| 1 Fisiológico | `physical_relief` | alívio físico | **calculado**: `clamp((maior necessidade − 5000) × 2, 0, 10000)` |
| 2 Segurança | `physical_safety` | segurança física | `approach(déficit, ameaça, 1000)` por tick (seção 6) |
| 2 Segurança | `material_security` | segurança material | eventos com objetos `MONEY` e `ITEM` e acontecimentos de história |
| 2 Segurança | `predictability` | previsibilidade | −1 por tick; +2000 ao descobrir uma mentira; + metade de cada ganho de surpresa |
| 3 Pertença | `company` | companhia | +1 por tick; em tick de silêncio, `+ (sociability + 10000) / 4000`; cai com cumprimentos, papos que interessam e aproximações recebidos |
| 3 Pertença | `intimacy` | intimidade (dirigida) | cai com segredo contado, toque caloroso aceito e papo que interessa com o alvo; saudade entre fatias (seção 14) |
| 3 Pertença | `desire` | desejo (dirigida) | `approach(déficit, attraction(X→Y), 500)` por tick com Y presente e visível; cai com flerte bem recebido |
| 3 Pertença | `care` | cuidado (dirigida) | `approach(déficit, aflição aparente de Y, 1000)` por tick com Y presente (abaixo) |
| 4 Estima | `recognition` | reconhecimento | sobe ao ser ignorado ou interrompido; cai com elogios |
| 4 Estima | `dignity` | dignidade | sobe com acusação, ameaça, provocação ofensiva e toque indesejado |
| 4 Estima | `influence` | influência | sobe com pedidos recusados; cai com pedidos aceitos |
| 5 Realização | `curiosity` | curiosidade | +1 por tick; cai ao ouvir fato novo e papo que interessa |
| 5 Realização | `purpose` | propósito | cai quando uma oferta sua é aceita; sobe quando é recusada |
| 5 Realização | `fun` | diversão | +2 por tick com tédio ≥ 5000; cai com provocação brincalhona que diverte |
| 5 Realização | `justice` | justiça, inclui vingança (dirigida) | sobe com ofensas de Y; cai com desculpa de Y aceita, com Y exposto ou ferido |

A tabela acima resume; os valores dos eventos (em múltiplos da unidade `u`) estão na tabela de
avaliação, que é a fonte, em
[atos de conversa](<dialogue-acts.md>), seção 7. **Aflição aparente** de Y para X: a intensidade
de `apparentEmotion(X→Y)` quando ela é `fear` ou `sadness` (senão 0), mais 3000 se
`apparentState(X→Y)` tiver alguma marca; limitada a 10000.

**Precedência de Maslow.** Para cada nível `L`, seja `maxLower` o maior déficit entre as vontades
dos níveis abaixo de `L` (nas dirigidas, o maior entre os alvos). Então:

```text
suppression(L) = clamp((maxLower − 5000) × 2, 0, 10000)
effectiveWeight(v) = mulBp(weight(v), 10000 − suppression(level(v)))
```

Com o alívio físico em 7500, as vontades de cima pesam metade; em 10000, somem da decisão.

### 5.4 Laços

Registro **direcionado** (o que A sente por B), com oito eixos unipolares e rótulos. Todo par de
presentes tem um registro; desconhecidos começam perto de 0.

| Id | Nome | Id | Nome |
| --- | --- | --- | --- |
| `trust` | confiança | `attraction` | atração |
| `affection` | afeto | `fearOf` | medo de B |
| `respect` | respeito | `resentment` | ressentimento |
| `dependence` | dependência | `closeness` | proximidade (quanto se conhecem) |

Os eixos `fearOf` e `closeness` não se confundem com a emoção `fear` nem com a vontade
`intimacy`.

Rótulos (removíveis). Os familiares e os de papel têm recíproca obrigatória: se A tem o rótulo
por B, B tem a recíproca por A. Os sociais não têm (a paixão de `unrequited_love`, por exemplo, é
`CRUSH` de um lado e `ACQUAINTANCE` do outro).

| Id | Nome | Tipo | Recíproca |
| --- | --- | --- | --- |
| `PARENT` | pai ou mãe | familiar | `CHILD` |
| `CHILD` | filho(a) | familiar | `PARENT` |
| `SIBLING` | irmão(ã) | familiar | `SIBLING` |
| `GRANDPARENT` | avô ou avó | familiar | `GRANDCHILD` |
| `GRANDCHILD` | neto(a) | familiar | `GRANDPARENT` |
| `SPOUSE` | cônjuge | familiar | `SPOUSE` |
| `EX` | ex-parceiro(a) | social | — |
| `PARTNER` | namorado(a) | social | — |
| `FRIEND` | amigo(a) | social | — |
| `RIVAL` | rival | social | — |
| `ENEMY` | inimigo(a) | social | — |
| `CREDITOR` | credor(a) | de papel | `DEBTOR` |
| `DEBTOR` | devedor(a) | de papel | `CREDITOR` |
| `MENTOR` | mentor(a) | de papel | `APPRENTICE` |
| `APPRENTICE` | aprendiz | de papel | `MENTOR` |
| `BOSS` | patrão ou patroa | de papel | `EMPLOYEE` |
| `EMPLOYEE` | empregado(a) | de papel | `BOSS` |
| `COLLEAGUE` | colega | social | — |
| `NEIGHBOR` | vizinho(a) | social | — |
| `ACQUAINTANCE` | conhecido(a) | social | — |
| `STRANGER` | desconhecido(a) | social | — |
| `CRUSH` | paixão | social | — |
| `PROTECTOR` | protetor(a) | de papel | `PROTECTED` |
| `PROTECTED` | protegido(a) | de papel | `PROTECTOR` |

### 5.5 Percepção do momento

Registro **direcionado** do observador X sobre cada presente Y. Não persiste entre fatias.

| Id | Significado | Prévia (valor sem sinais) |
| --- | --- | --- |
| `perceivedThreat` | quanto Y parece perigoso agora | `fearOf(X→Y)` |
| `perceivedHostility` | quanto Y parece hostil a X | `resentment(X→Y) / 2 + max(0, −trustInOthers(X)) / 4` |
| `perceivedInterest` | quanto Y parece interessado em X | `(affection + attraction)(X→Y) / 4` |
| `perceivedSincerity` | quanto Y parece sincero | `5000 + (trust − resentment)(X→Y) / 2 + trustInOthers(X) / 4` |
| `apparentEmotion` | emoção que Y parece sentir (id + intensidade) — pode estar errada | nenhuma |
| `apparentState` | marcas visíveis: cansado, com frio, alterado, ferido | vazio |

Todas as prévias são limitadas a `0..10000`. Os valores mudam por sinais interpretados (seção 7)
e por atos (seção 9). A cada tick sem atualização vinda de Y, cada valor faz
`relax(v, prévia, 9800)`. A intensidade de `apparentEmotion` faz o mesmo rumo a 0 e a emoção se
apaga abaixo de 1000 (`APPARENT_EMOTION_FLOOR`); as marcas de `apparentState` somem depois de 60
ticks sem confirmação (`APPARENT_MARK_TTL_TICKS`). Em detalhe: cada marca guarda os ticks desde a
última confirmação; cada tick sem atualização soma 1, e a marca sai quando a conta chega a 60. Sem
registro de X sobre Y, vale a prévia, sem emoção aparente nem marcas.

**Onde a percepção pesa:** na ameaça (seção 6), nos vieses da decisão (seção 10), na chance de
aceitar um pedido e de acreditar numa mentira ([atos de conversa](<dialogue-acts.md>), seções 5 e
8) e no cuidado (5.3).

### 5.6 Traços e aptidões

Traços bipolares (`-10000..=10000`), estáveis, mudados só pela cristalização (seção 13):

| Id | Polo negativo ↔ positivo | Id | Polo negativo ↔ positivo |
| --- | --- | --- | --- |
| `courage` | medroso ↔ corajoso | `empathy` | frio ↔ empático |
| `trustInOthers` | desconfiado ↔ crédulo | `pride` | humilde ↔ orgulhoso |
| `temper` | calmo ↔ explosivo | `honesty` | mentiroso ↔ honesto |
| `sociability` | reservado ↔ expansivo | `humor` | sério ↔ brincalhão |
| `selfControl` | impulsivo ↔ contido | `romanticBoldness` | recatado ↔ galanteador |

Aptidões unipolares: `perceptiveness` (perspicácia: ler sinais e intenções), `eloquence`
(eloquência: convencer, seduzir, ferir com palavras) e `memory` (memória: lembrar fatos com
fidelidade).

Toda regra usa o **traço efetivo** (seção 13). Fatores de traço sobre ganhos de emoção vindos de
atos, de interrupções e de testemunhar (seção 9); ganhos por tick (associações, corpo, tédio) não
usam fator:

| Ganho | Fator |
| --- | --- |
| raiva | `mulBp(ganho, 10000 + temper / 2)` |
| medo | `mulBp(ganho, 10000 − courage / 2)` |
| culpa | `mulBp(ganho, 10000 + honesty / 2)` |

`selfControl` reduz a emissão de sinais (seção 7) e a aleatoriedade da escolha (seção 10);
`trustInOthers` puxa as prévias da percepção e a leitura de atos e sinais ambíguos.

### 5.7 Associações: medos e apegos

Valência bipolar de um personagem com uma **tag** (`forest`, `water`, `dark`, `crowd`,
`storm`…), uma **coisa** (um objeto ou tópico) ou uma **pessoa ausente**. **Tags presentes** são
as tags do lugar, mais `storm` com tempestade e `dark` com luz `DARK`.

- Associação negativa com uma tag presente: `mulBp(|valência|, 5000)` na ameaça (seção 6) e +20
  de medo por tick. **Exemplo do produto:** quem tem medo da floresta sente mais as ameaças lá e
  a própria segurança cai.
- Associação positiva com uma tag presente: `−mulBp(valência, 3000)` na ameaça e +10 de alegria
  por tick.
- Associação com uma coisa ou pessoa ausente vira tópico preferido (valência positiva) ou evitado
  (negativa) nas conversas ([atos de conversa](<dialogue-acts.md>), seção 9.3).

## 6. Contexto e presença

A cada tick, o motor calcula para cada personagem `X` um **nível de ameaça** (0..10000), que
alimenta o déficit de `physical_safety`:

```text
threat(X) = clamp(
    danger(lugar) / 2
  + Σ tags presentes com associação negativa de X:  mulBp(|valência|, 5000)
  − Σ tags presentes com associação positiva de X:  mulBp(valência, 3000)
  + 1000 se a luz é DARK
  + Σ presentes Y:  mulBp(max(fearOf, resentment, perceivedThreat)(X→Y), proximity(d)) / 2
  − Σ presentes Y:  mulBp((trust + affection)(X→Y) / 2, proximity(d)) / 4
  − mulBp(comfort(lugar), 2000)
, 0, 10000)
```

`proximity(d)`, por distância em células e só se X vê ou ouve Y: `d ≤ 1` → 10000; `d ≤ 3` →
7000; `d ≤ 6` → 4000; `d ≤ 12` → 2000; acima disso ou sem percepção → 0.

"X vê Y" é a regra de 3.2 (linha de visão e alcance visual do tick); "X ouve Y" é estar no alcance
de uma fala `NORMAL` de Y com o ruído da cena (8.2), mesmo que Y esteja calado: quem está ao
alcance da voz sente a presença. Cada termo de presença é truncado sozinho (o `/ 2` e o `/ 4`
valem por presente), e a soma é limitada no fim. A ameaça do tick fica no estado do personagem.

**Exemplo do produto:** um filho com confiança 8000, afeto 9000 e nenhum medo do pai reduz a
própria ameaça em 2125 com o pai ao lado (`d ≤ 1`) e só em 425 com o pai do outro lado do salão
(`d ≤ 12`). Quem teme esse pai sente o oposto.

Outros efeitos de contexto:

- **Horário:** em `LATE_NIGHT` e `DAWN`, +1500 na vontade de ir embora (seção 11).
- **Clima:** chuva ou tempestade com o personagem numa célula descoberta somam +1000 à vontade de
  ir embora; o clima muda o alvo térmico (3.2).
- **Ruído:** `noise` do lugar mais o ruído do clima (limitado a 10000) reduz o alcance da fala
  normal (8.2).

## 7. Sinais e transparência

O estado de cada personagem **transparece** em sinais que os outros podem perceber. Vale também
para o personagem do jogador.

| Causa | Intensidade usada |
| --- | --- |
| `fear`, `sadness`, `anger`, `disgust`, `shame`, `guilt`, `jealousy`, `joy`, `boredom` | a emoção |
| `attraction` | maior `attraction(X→Y)` entre os presentes que X vê |
| `lying` | 7000 durante os ticks de um ato próprio com `isFalse`; 0 fora deles |
| `cold` | `max(0, −thermal)` |
| `fatigue`, `pain`, `intoxication` | a necessidade do corpo |

| Sinal | Nome | Canal | Causas possíveis |
| --- | --- | --- | --- |
| `tremor` | tremor | visual | `fear`, `cold` |
| `shakyVoice` | voz trêmula | vocal | `fear`, `sadness` |
| `avertedGaze` | olhar desviado | visual | `shame`, `guilt`, `fear`, `lying` |
| `stepBack` | passo atrás | visual | `fear`, `disgust` |
| `clenchedFists` | punhos cerrados | visual | `anger` |
| `raisedVoice` | voz alta | vocal | `anger`, `joy` |
| `blush` | rubor | visual | `shame`, `attraction`, `anger` |
| `fixedStare` | olhar fixo | visual | `anger`, `jealousy`, `attraction` |
| `lowGaze` | olhar baixo | visual | `shame`, `sadness` |
| `nervousLaugh` | riso nervoso | vocal | `shame`, `fear` |
| `smile` | sorriso | visual | `joy`, `attraction` |
| `laugh` | risada | vocal | `joy` |
| `quietVoice` | voz baixa | vocal | `sadness`, `fatigue` |
| `tears` | lágrimas | visual | `sadness`, `joy` |
| `grimace` | careta | visual | `disgust`, `pain` |
| `yawn` | bocejo | visual | `fatigue`, `boredom` |
| `slump` | ombros caídos | visual | `fatigue`, `sadness` |
| `slurredSpeech` | fala arrastada | vocal | `intoxication`, `fatigue` |

**Emissão** (stream `signal`). A cada tick, para cada causa com intensidade `i ≥ 5000` e cada
sinal ligado a ela:

```text
p = clamp(mulBp(clamp((i − 5000) × 2, 0, 10000), 10000 − selfControl / 2), 0, 10000)
```

`selfControl = +10000` emite metade; `−10000` emite 50% a mais (até o limite). Um sinal emitido
por mais de uma causa no mesmo tick sai uma vez só, com a causa de maior intensidade como causa
verdadeira (empate: a primeira da lista do sinal).

Sob urgência, o autocontrole positivo disponível para emissão diminui em
`max(0, truncar((maior necessidade − 7500) / 4))`, com piso zero. O fator conserva o sinal
original e o sorteio. O observador continua a interpretar a aparência com a evidência que
percebeu. [ADR 0027](<adr/0027-body-and-directed-reaction.md>).

**Notar** (stream `perception`). Sinais visuais exigem linha de visão e alcance visual; vocais
exigem estar no alcance da fala normal (8.2). Chance:

```text
notice = clamp(7000 + perceptiveness / 5, 0, 9500)
       − 2000 se fatigue ≥ 7500 ou intoxication ≥ 5000
       − 1000 × faixas de distância acima de 3 células   (4–6: 1; 7–12: 2; mais: 3)
```

**Interpretar** (stream `perception`). Quem nota sorteia uma causa entre as possíveis do sinal,
com pesos:

| Peso | Valor |
| --- | --- |
| base de cada causa possível | 10000 |
| causa verdadeira | `+ perceptiveness` |
| `cold` com alvo térmico do emissor ≤ −2000 | `mulBp(peso, 20000)` |
| `fatigue` em `DAWN` ou `LATE_NIGHT` | `mulBp(peso, 20000)` |
| causas ameaçadoras (`anger`, `disgust`, `jealousy`, `lying`) | `mulBp(peso, 10000 − trustInOthers / 2)` e depois, se o observador tem `resentment` ou `fearOf` ≥ 5000 pelo emissor, `mulBp(peso, 15000)` |

A causa escolhida atualiza a percepção do observador sobre o emissor — e **pode estar errada**,
que é de onde vêm os mal-entendidos:

| Causa interpretada | Efeito na percepção |
| --- | --- |
| `anger` | `perceivedHostility` +1500, `perceivedThreat` +1000 |
| `disgust` | `perceivedHostility` +1000 |
| `jealousy` | `perceivedHostility` +500 |
| `lying` | `perceivedSincerity` −1500 |
| `attraction` | `perceivedInterest` +1500 |
| `joy` | `perceivedInterest` +500 |
| `boredom` | `perceivedInterest` −1000 |
| `cold`, `fatigue`, `pain`, `intoxication` | marca correspondente em `apparentState` |

Toda causa que é emoção também vira `apparentEmotion` com intensidade 6000.

Em detalhe (`signalsTick`, em `packages/engine/src/signals/tick.ts`; é o sub-passo 6.5 da seção
16, num drawer aberto pelo chamador para o tick):

- **Causas.** `attraction` é a maior `attraction(X→Y)` entre os outros presentes que X vê neste
  tick (3.2, nas posições depois do movimento); sem ninguém à vista, 0. `lying` vale 7000 para
  quem o chamador diz que está mentindo neste tick (o autor de um ato com `isFalse`, durante os
  ticks dele). `selfControl` é o traço efetivo (seção 13).
- **Emissão.** Os emissores vão em id crescente. Para cada um, os sinais vão na ordem da tabela
  acima e, em cada sinal, as causas na ordem da lista dele; cada causa com `i ≥ 5000` faz um
  sorteio de chance na stream `signal` com a finalidade `SIGNAL_EMIT` e o emissor como alvo (com
  `i = 5000` a chance é 0, mas o sorteio acontece). A causa verdadeira é a de maior intensidade
  entre as que emitiram o sinal (empate: a primeira da lista).
- **Notar e interpretar.** Depois de todas as emissões, os observadores vão em id crescente e
  percorrem os sinais dos **outros** na ordem em que saíram (ninguém nota os próprios). Um sinal
  visual só chega a quem vê o emissor; um vocal, a quem está no alcance de uma fala `NORMAL` dele
  (`DIRECT` na 8.2). Quem não é alcançado não sorteia. Quem é alcançado sorteia a chance de notar
  (stream `perception`, finalidade `SIGNAL_NOTICE`, o observador como alvo); quem nota sorteia
  logo em seguida a causa (`drawWeighted` na stream `perception`, finalidade `SIGNAL_INTERPRET`, o
  observador como alvo), com os pesos na ordem da lista de causas do sinal. A distância é a de
  Chebyshev; a fórmula de notar nunca dá menos de 2000.
- **Pesos.** As linhas da tabela de pesos valem nessa ordem: base, `+ perceptiveness` na causa
  verdadeira, o dobro do contexto (`cold` com o alvo térmico do emissor pela célula dele, `fatigue`
  pela fase do tick) e, por fim, os fatores das causas ameaçadoras. O laço lido é o do observador
  pelo emissor; `trustInOthers` é o traço efetivo. Todo peso fica ≥ 5000, então toda causa possível
  pode sair.
- **Efeitos.** A percepção de X sobre Y parte do registro existente (ou da prévia, sem
  registro); cada interpretação, na ordem, soma os deltas da tabela, cada valor limitado a
  `0..10000`; a emoção interpretada substitui a `apparentEmotion` anterior; a marca de `cold`,
  `fatigue`, `pain` ou `intoxication` volta a 0 ticks se já existe (no mesmo lugar) ou entra no fim
  da lista. A lista de percepções fica ordenada por id do alvo.
- **Sem atualização.** No sub-passo 6.5, "atualização vinda de Y" é ter interpretado pelo menos um
  sinal de Y neste tick. Todo registro de X sobre quem não teve sinal interpretado faz o `relax` e
  o envelhecimento de 5.5, com a prévia lida dos laços e do `trustInOthers` efetivo de X.
- **Eventos.** Cada sinal notado gera um `SignalPerceived` (forma na
  [arquitetura](<overview.md>), seção 3.2), em ordem de observador e, dentro dele, de emissão. O
  resultado também lista os sinais emitidos, para o inspetor.

## 8. Atos, escuta e interpretação

### 8.1 O ato

Cada ação é um **ato** com ato × tom × tópico e valores. Catálogo, custos e efeitos em
[atos de conversa](<dialogue-acts.md>). Um ato custa ticks; durante esses ticks o mundo da fatia
avança (corpo, emoções, sinais, movimentos).

**Movimento.** `MOVE`, `APPROACH`, `WITHDRAW`, `LEAVE` e `FAREWELL` (de quem está saindo) custam
1 tick e definem um **destino**. O deslocamento acontece nos ticks seguintes, em paralelo aos
atos dos outros: 1 célula por tick (2 ticks em `ROUGH` e `DOOR_CLOSED`), pelo caminho de menor
custo, recalculado a cada tick. Se o próximo passo está ocupado, o personagem espera aquele tick.

| Ato | Destino |
| --- | --- |
| `MOVE` | a célula escolhida |
| `APPROACH` | a célula livre a distância 1 do alvo mais perto do personagem; para ao chegar a `d ≤ 1` |
| `WITHDRAW` | a célula livre mais perto do personagem com distância ≥ 4 do alvo (sem nenhuma, a mais distante alcançável) |
| `LEAVE` / `FAREWELL` de saída | a célula `exit` alcançável mais perto; ao chegar, o personagem deixa a fatia |

Sem caminho até o destino, o ato acontece (o personagem tenta) mas ninguém se move; uma saída sem
caminho é cancelada. "Sem caminho" se mede **só pelas paredes e pelos tipos de célula, ignorando
as pessoas** (`findPath(grid, de, para, [])`): alguém parado no caminho ou na porta não cancela
nada; o personagem anda até a fila e espera (veja "Espera e fila" abaixo).

Em detalhe:

- **Destinos.** "Mais perto" é pelo custo do caminho (3.1), com as ocupações daquele momento;
  "livre" é sem outro personagem; "distância" é a de Chebyshev; todo empate vai para o menor
  índice. No `WITHDRAW` sem nenhuma célula livre e alcançável a 4 ou mais do alvo, vale a célula
  alcançável de maior distância do alvo (empate: menor índice), que pode ser a do próprio
  personagem. Se nenhuma célula livre serve agora, a escolha do `APPROACH` e da saída é refeita
  ignorando as pessoas; o `APPROACH` só fica sem destino, e a saída só é cancelada, quando as
  paredes não deixam chegar a nenhuma célula a distância 1 do alvo ou a nenhuma `exit`.
- **O que se recalcula.** O `MOVE` e o `WITHDRAW` guardam a célula escolhida no ato. O
  `APPROACH` e a saída recalculam o destino a cada tick, porque o alvo e as ocupações mudam. O
  deslocamento termina ao alcançar o destino; o do `APPROACH` termina já quando o personagem fica
  a `d ≤ 1` do alvo ou quando o alvo deixa a fatia, e o da saída, numa célula `exit`.
- **Ordem.** Em cada tick, quem tem destino anda em ordem de id crescente, e cada um vê as
  posições já atualizadas pelos anteriores.
- **Esforço.** Cada tick de deslocamento soma 1 de esforço; o personagem entra na próxima célula
  do caminho quando o esforço alcança o custo dela (1 ou 2), e o esforço volta a 0. Assim, entrar
  em `ROUGH` ou `DOOR_CLOSED` leva 2 ticks, e a porta continua fechada. O esforço vale para a
  próxima célula daquele tick, mesmo que o caminho recalculado tenha mudado.
- **Espera e fila.** O destino e o caminho evitam as células ocupadas (3.1). Se naquele tick não
  há destino livre alcançável ou caminho livre até ele, o personagem refaz a conta ignorando as
  ocupações e olha o próximo passo desse caminho: se a célula está livre, anda (com a regra do
  esforço); se está ocupada, espera aquele tick e o esforço volta a 0. Assim, quem não consegue
  contornar alguém faz fila atrás dele, e quem anda atrás de alguém num corredor entra na
  célula que ele acabou de deixar. Sem caminho nem ignorando as ocupações, também espera. Em
  todos esses casos o destino continua. Num impasse de frente (dois personagens num corredor,
  cada um querendo passar pelo outro), os dois ficam parados até a SOC mudar o destino de um
  deles; o espaço não resolve impasses sozinho.

### 8.2 Quem ouve

| Volume | Alcance (células) | Paredes e portas |
| --- | --- | --- |
| `WHISPER` (sussurro) | 1 | bloqueado por qualquer bloqueio de visão |
| `NORMAL` | `max(3, 8 − ruído / 2000)` | `WALL` e `DOOR_CLOSED` bloqueiam; `WINDOW` reduz o alcance à metade |
| `SHOUT` (grito) | 30 | `WALL` reduz o alcance à metade; atravessa portas |

O alcance vale para cada par de quem fala e quem ouve:

- A distância é a de Chebyshev, e as paredes e portas que contam são as células **entre** os dois
  na linha de visão (3.1), sem as duas pontas.
- **Metade uma vez:** uma ou mais `WINDOW` entre os dois reduzem a fala normal a
  `div(alcance, 2)` uma vez só; uma ou mais `WALL` reduzem o grito a `div(30, 2) = 15` uma vez
  só. A `WINDOW` não muda o sussurro nem o grito, e portas não mudam o grito. Um bloqueio vale
  mais que uma redução: na fala normal, uma `WALL` ou uma `DOOR_CLOSED` bloqueia mesmo com uma
  `WINDOW` na linha.
- O ruído da fala normal é o do lugar mais o do clima, já limitado a `0..10000` (seção 6).
- Quem está a `d ≤ alcance` está no alcance (`DIRECT`); quem está a `alcance < d ≤ 2 × alcance`
  é candidato a `FRAGMENT` (o sorteio está na tabela abaixo). Bloqueado é alcance 0: ninguém
  ouve, nem fragmento.

Cada presente recebe uma **perspectiva** do ato:

| Perspectiva | Quando | O que sabe |
| --- | --- | --- |
| `DIRECT` | dentro do alcance, com atenção suficiente | o conteúdo da fala e os participantes |
| `FRAGMENT` | fala ao alcance de alguém distraído ou até o dobro do alcance físico, com chance 3000 (5000 para sussurro), stream `perception` | ocorrência e participantes percebidos |
| `SEEN` | não ouviu, mas vê quem agiu | quem fez e para quem; num ato sem fala, o ato inteiro |
| nenhuma | o resto | nada |

Em **atos sem fala**, recebem `DIRECT` os alvos e todo presente que vê o autor; os demais não
percebem o ato. Só quem recebe `DIRECT` sofre as consequências completas do ato (seção 9). `FRAGMENT` e `SEEN`
geram cópia do fato (seção 12) e, num ato de valência ≤ −2, `perceivedHostility` +500 sobre o
autor.

Uma pessoa ao alcance pode prestar atenção a um interlocutor com quem trocou um ato dirigido
nos últimos 24 ticks. A regra examina até 12 atos e exige que o interlocutor ainda esteja
presente. Uma fala dirigida à pessoa ou ao grupo, volume alto, afeto ou temor pelo falante
podem chamar a atenção. O detalhe do episódio só é registrado quando a percepção for
`DIRECT`. [ADR 0029](<adr/0029-selective-conversation-attention.md>).

Em detalhe (`perceiveAct`, em `packages/engine/src/acts/perspectives.ts`): os presentes são
tratados em ordem de id; quem está entre o alcance e o dobro dele sorteia o fragmento na stream
`perception`, com a finalidade `HEAR_FRAGMENT` e o ouvinte como alvo; quem não ouviu (além do
dobro, bloqueado ou com o fragmento falho) recebe `SEEN` se vê o autor (3.2), senão nada. Um
sussurro só pode ser fragmento a 2 células, por isso a chance de fragmento de um sussurro é
sempre 5000.

### 8.3 Interpretação

Cada ouvinte `DIRECT` interpreta o ato. O tom pode ser **lido errado**: a chance vem da
ambiguidade do tom, da distância, do ruído, da perspicácia, da desconfiança e do laço com o autor
(fórmula em [atos de conversa](<dialogue-acts.md>), seção 3). Um tom `IRONIC` dito por alguém de
quem se desconfia tende a ser lido como `AGGRESSIVE`; um `PLAYFUL` dito por um amigo tende a ser
lido certo. A interpretação, não o ato real, gera as consequências para aquele ouvinte; o ato
real fica no registro.

## 9. Consequências (avaliação emocional)

Para cada ouvinte `DIRECT`, em ordem de id, o ato interpretado gera, nesta ordem (os **alvos**
recebem a linha inteira da tabela de avaliação; os demais ouvintes `DIRECT`, só as regras de
testemunha de [atos de conversa](<dialogue-acts.md>), seção 7.4):

1. **Emoções:** deltas da tabela de avaliação, em múltiplos da unidade `u`, com os
   multiplicadores do tom e os fatores de traço (5.6).
2. **Laços com quem agiu:** deltas em meias unidades, limitados a ±1500 por eixo por ato
   (`BOND_DELTA_CAP`).
3. **Vontades:** deltas de déficit da tabela de avaliação.
4. **Percepção do momento** do alvo sobre o autor (só alvos; testemunhas seguem a seção 7.4 de
   atos de conversa): valência ≤ −1 → `perceivedHostility` `+ 1000 × |valência|`; valência ≥ 1 →
   `perceivedInterest` `+ 500 × valência`; `THREATEN` → `perceivedThreat` +2000.
5. **Obrigação de resposta** (seção 10). A faixa de resultado de um pedido é sorteada depois,
   quando o devedor em `AUTO` ganha a vez ([atos de conversa](<dialogue-acts.md>), seção 8).

Depois, os efeitos **em quem agiu** (culpa por mentir, por ferir quem se ama; alívio de justiça
por ferir um ofensor) e, se houve, os efeitos da **interrupção** (seção 11). Tabelas, unidade,
multiplicadores e pedidos estão em [atos de conversa](<dialogue-acts.md>), seções 5, 7 e 8.

A função de consequências (`appraiseAct`, em `packages/engine/src/acts/appraisal.ts`) é pura:
recebe o ato real, a leitura de cada ouvinte e o estado de antes do ato (registro, cópias,
obrigações pendentes) e devolve os deltas já somados e limitados, os personagens com eles e o
que a gravação (seção 12) recebe. Nesta ordem: a mentira sobre um fato (detecção e crença, por
ouvinte em ordem de id), as leituras dos alvos e das testemunhas, o ciúme, os efeitos em quem
agiu (inclusive os de responder a um pedido), a interrupção, as obrigações que o ato ignorou
(seção 10) e os efeitos da mentira. O sinal de traço do interruptor fica com as tendências
(seção 13).

## 10. Decisão: escolher o ato

Na vila, a decisão anterior ao encontro pode envolver um
[plano com várias etapas](<../engineering/village-plans.md>).
O perfil de [MEN-06](<adr/0081-village-plans.md>) mantém a
projeção privada até a aceitação. Se o próximo passo envolver uma
conversa, ainda valem a percepção e as regras de turno do encontro.

Quando um personagem em modo `AUTO` ganha a vez:

1. **Obrigação primeiro.** Se ele deve respostas, só entram como candidatos as **respostas
   possíveis** de cada obrigação pendente (com bônus `OBLIGATION_BONUS = 4000` na utilidade) e
   `STAY_SILENT` (ignorar, que tem custo social):

   | Ato recebido | Respostas possíveis |
   | --- | --- |
   | `ASK` | `TELL` sobre o tópico perguntado (pode ser mentira); `REFUSE` (não responder) |
   | `ACCUSE` | `APOLOGIZE` (admitir); `REFUSE` (negar, com `isFalse` se a acusação for verdadeira); `ACCUSE` de volta ao autor |
   | `REQUEST`, `OFFER`, `APOLOGIZE`, `THREATEN` | **a resposta fixada pela faixa**, sorteada agora se ainda não foi ([atos de conversa](<dialogue-acts.md>), seção 8) |

   Sem obrigação, seguem os passos 2 a 4.
2. **Candidatos.** Combinações de ato × alvo × tom × tópico, com os valores, montadas assim:
   - **Atos:** os 20 menos `MOVE`, `ACCEPT`, `REFUSE`, `FAREWELL` e `LEAVE` (estes cinco só
     aparecem como resposta ou pela regra de saída), respeitando as pré-condições de
     [atos de conversa](<dialogue-acts.md>), seção 9.1.
   - **Alvos:** cada presente que ouviria o ato (`NORMAL`, ou `SHOUT` se só assim ouviria);
     `GROUP` em `GREET`, `CHAT` e `TELL` quando há dois ou mais ouvintes; para `TOUCH`, só quem
     está a 1 célula; para `APPROACH`, quem está visível e a mais de 1 célula; para `WITHDRAW`,
     quem está a até 3 células.
   - **Tons:** os 3 de maior viés para aquele ato e alvo (seção 9.3 de atos de conversa); empate
     pela ordem `WARM`, `NEUTRAL`, `PLAYFUL`, `SEDUCTIVE`, `IRONIC`, `AGGRESSIVE`.
   - **Tópicos** ([atos de conversa](<dialogue-acts.md>), seção 4):
     - atos sem fala: `NONE`; `STAY_SILENT` entra uma vez só, com `targets = []`;
     - `GREET`, `FAREWELL`, `REQUEST` e `OFFER`: `PERSON` (o alvo);
     - `ACCUSE`: o fato mais importante para o autor em que o alvo é o ofensor;
     - `APOLOGIZE`: o episódio da intenção de reparação para aquele alvo, quando disponível.
       A busca comum usa o fato mais importante em que o autor é o ofensor e o alvo é alvo ou
       tópico, com `PERSON` para o caso sem fato.
     - `THREATEN`: `PERSON` (o alvo) e, se houver, o fato secreto mais importante em que o alvo é
       o ofensor (chantagem);
     - `TELL` de `SECRET`: o segredo mais importante de que o autor tem cópia;
     - `CHAT`, `ASK`, `TELL`, `PRAISE` e `TEASE`: os **tópicos salientes** do autor para aquele
       alvo, primeiro filtrados pelos tipos que o ato aceita e só então limitados a 4, nesta ordem
       e sem repetir: o tópico do último ato dirigido ao autor; o alvo de uma vontade dominante
       dirigida do autor; o fato de maior importância de que o autor tem cópia envolvendo um
       presente; um sentimento (`FEELING`) se afeto, atração ou ressentimento pelo alvo ≥ 6000; o
       próprio alvo (`PERSON`); uma coisa ou tag associada presente; `SMALL_TALK`;
     - "mais importante" é a cópia do autor com maior importância (empate: o fato mais recente).
   - **Valores:** intensidade, volume, mentira e objeto pelas regras de
     [atos de conversa](<dialogue-acts.md>), seção 5.
3. **Utilidade** (inteiro) de cada candidato:

   ```text
   U = Σ_vontades mulBp(mulBp(effectiveWeight(v), deficit(v)), satisfaction(ato, tom, v))
     + viés das emoções + viés dos traços + viés do laço com o alvo
     + viés da percepção do alvo + viés das associações do tópico
     + Σ vontades dominantes dirigidas ao alvo com satisfaction ≥ 6000:  mulBp(deficit(v, alvo), 2000)
     − 1500 × repetições do mesmo ato e tópico entre os últimos 6 atos do próprio personagem
     + ajuste da intenção em curso
     + ajuste de eco da notícia
     + pressão física + reação emocional dirigida
     + ajuste por histórico dirigido
     + ajuste de intervenção da testemunha
   ```

   - Nas vontades dirigidas, `deficit(v)` é o déficit dirigido ao alvo do candidato (0 em
     `GROUP` e sem alvo).
   - `satisfaction(ato, tom, v)` está na seção 9.2 de atos de conversa; os vieses, na seção 9.3.
   - Em `GROUP`, o viés do laço e o da percepção são a média (truncada) entre os alvos.
   - A [intenção de reparação](<adr/0024-short-social-repair-intentions.md>) deriva da própria
     cópia direta de uma ofensa recente. O ajuste depende de privacidade, reação observada e
     prazo. A intenção integra o rastro privado da decisão.
   - O [ajuste de eco](<adr/0026-observed-report-echoes.md>) pesa a fração dos ouvintes
     aos quais o autor já dirigiu aquele relato recente.
   - A [pressão física](<adr/0027-body-and-directed-reaction.md>) desestimula novos assuntos
     e favorece encerrar uma pendência antes do limite crítico. A reação dirigida decai pelo
     tempo e usa somente o episódio que o próprio personagem percebeu com aquele interlocutor.
   - O [histórico dirigido](<adr/0032-directed-history-and-reunions.md>) pondera a procura pelo
     interlocutor, a confiança necessária para contar um segredo e a expectativa de cooperação.
   - A [testemunha](<adr/0031-evidence-based-witness-mediation.md>) pode ponderar apoio,
     esclarecimento e distância diante de conflito que percebeu e ainda pode acompanhar.
     Quem foi envolvido conserva sua própria vez e seu próprio julgamento.
4. **Escolha** (stream `choice`). Rótulos iguais ocupam uma posição e preservam a maior
   utilidade. Os 5 melhores candidatos distintos (`TOP_K`; empate pela ordem de geração)
   entram num sorteio ponderado:

   ```text
   w = min(U − U_min5 + 1, 10000)          // U_min5 = menor U entre os 5
   selfControl ≥ 3000:   w = w × w          // escolha mais previsível
   selfControl ≤ −3000:  w = w + 2000       // mais impulsivo
   ```

   O total dos pesos fica abaixo de 2^31.

O personagem do jogador em `AUTO` usa exatamente a mesma regra. Em `MANUAL`, o motor nunca escolhe
atos por ele.

**Obrigações.** Um ato `ASK`, `ACCUSE`, `REQUEST`, `OFFER`, `APOLOGIZE` ou `THREATEN` dirigido a
alguém (não em `GROUP` nem sem alvo) cria, para cada alvo que o ouviu como `DIRECT`, uma
obrigação de resposta. Quando o alvo age, a obrigação a que o ato responde termina como
respondida; se o ato não responde a nenhuma, todas as pendentes terminam como ignoradas. Uma
obrigação também é ignorada ao completar `OBLIGATION_TTL_TICKS = 12` ticks sem resposta
(verificado a cada tick). Ignorar aplica a linha de `STAY_SILENT` devido (atos de conversa, seção
7.1) ao autor do ato que criou a obrigação, com intensidade fixa de 5000 (`IGNORE_INTENSITY`).

Em detalhe (`packages/engine/src/acts/obligations.ts`):

- Uma obrigação guarda o devedor, o credor (o autor do ato), o fato, o ato, o tópico e o tick em
  que o ato foi resolvido.
- Um ato do devedor **responde** a uma obrigação quando é uma das respostas possíveis da tabela
  acima, dirigido ao credor (na lista de alvos) e, quando a resposta mantém o assunto, com o
  mesmo tópico: `TELL` e `REFUSE` a um `ASK`; `REFUSE` a um `ACCUSE`; `ACCEPT` e `REFUSE` a um
  pedido. `APOLOGIZE` e `ACCUSE` de volta respondem a um `ACCUSE` com qualquer tópico. Se o ato
  responde a várias, termina a mais antiga (a de menor fato); as outras continuam pendentes.
- No sub-passo 6.6 do tick `t` termina como ignorada toda obrigação criada no tick `c` com
  `t − c ≥ 12`: criada no tick 10, ainda pende no 21 e é ignorada no 22 (invariante 12).
- **Interrupção** (seção 11, item 4): o "último ato" é o fato de ato de maior id; quem age
  interrompe quando há obrigação pendente desse fato e não é o autor dele nem um devedor dela.

**Detalhes da decisão** (fixados na SOC-04; `packages/engine/src/decision/`):

- **Nesta fatia** são os fatos de id maior ou igual ao primeiro fato da fatia (o motor guarda esse
  id ao abrir a cena). Um ato é **dirigido a** X quando X está na lista de alvos, ou quando é para
  `GROUP` e X tem cópia `DIRECT` do fato. O "último ato dirigido ao autor" é o fato de ato de maior
  id dirigido a ele. "Cumprimentou o alvo nesta fatia" é um `GREET` do autor nesta fatia dirigido
  ao alvo; "o alvo acusou o autor nesta fatia", um `ACCUSE` do alvo nesta fatia dirigido ao autor.
- **Ordem de geração** (desempate do passo 4): atos na ordem do catálogo; em cada ato, os alvos
  em ordem crescente de id e depois `GROUP`; em cada alvo, os tons; em cada tom, os tópicos na
  ordem da regra; em cada tópico, os objetos na ordem do catálogo; a versão verdadeira antes da
  variante mentirosa.
- **Ouvintes** de `GROUP`: os presentes que ouviriam o autor como `DIRECT` em volume `NORMAL`. Uma
  pré-condição sobre "o alvo" vale em `GROUP` quando vale para cada ouvinte. Em `GROUP` o `GREET`
  leva o tópico `SMALL_TALK`, e os tópicos salientes pulam os dois itens que dependem do alvo (o
  sentimento e o próprio alvo).
- **Tons:** o viés de um tom é o viés do candidato sem o das associações (que depende só do
  tópico). `STAY_SILENT` entra uma vez, com o tom de maior viés.
- **Ofensor segundo o autor:** o da cópia do autor (a versão falsa, quando ele acreditou numa
  mentira). Vale para `ACCUSE` (tópico `EVENT` do fato), `APOLOGIZE` (tópico `EVENT`; o alvo é
  alvo ou tópico do ato, ou o lado B do acontecimento de história), a chantagem de `THREATEN`
  (tópico `SECRET`, só fato secreto) e as mentiras.
- **Tópicos salientes:** o tipo do fato é `SECRET` se o fato é secreto, `RUMOR` se a cópia do
  autor é `TOLD`, senão `EVENT`; "envolvendo um presente" é ter outro presente como autor, alvo
  ou tópico (ou como lado de um acontecimento de história). A vontade dominante dirigida dá, em
  ordem de catálogo, o seu alvo entre os outros presentes. O sentimento é o eixo de laço maior
  entre `affection`, `attraction` e `resentment` (empate nessa ordem). A coisa ou tag é a
  primeira associação, na ordem guardada, com uma coisa ou com uma tag presente (tópico `PLACE`
  da tag); associações com pessoas não entram. O filtro dos tipos aceitos inclui a cópia exigida
  por `TELL` de fato. O segredo de `TELL` de `SECRET` entra depois dos salientes, se não repetir.
- **Intensidade:** a emoção que mais somou viés positivo é a de maior parcela positiva da tabela
  de emoções (empate: ordem do catálogo de emoções).
- **Mentira:** a variante de `TELL` sobre fato nega quando um ofensor (segundo o autor) é o próprio
  autor ou alguém por quem ele tem afeto ≥ 6000; senão culpa o outro presente de maior
  ressentimento ≥ 3000 que não seja um desses ofensores (empate: menor id).
- **Objeto de `REQUEST`:** as duas vontades de maior pressão, empate pela ordem do catálogo de
  vontades.
- **Satisfação condicional:** o `TELL` serve `justice` 1 quando o fato do tópico é ruim para
  alguém (atos de conversa, seção 4); o `AGGRESSIVE` serve `influence` 2 sempre e `justice` 2 com
  `justice` dirigida ao alvo ≥ 5000. O `ACCEPT` serve a vontade do pedido no alvo: em `REQUEST`, a
  de quem dá o objeto; em `OFFER`, a de quem recebe; em `APOLOGIZE`, `intimacy`; em `THREATEN`,
  `physical_safety`.
- **Repetições:** entre os 6 fatos de ato de maior id do autor (de qualquer fatia), os de mesmo
  ato e mesmo tópico.
- **Respostas devidas:** cada obrigação pendente do autor, em ordem de fato, com o credor presente
  e ao alcance (`NORMAL` ou, se só assim, `SHOUT`), dá as suas respostas: a um `ASK`, `TELL` do
  tópico (só com cópia, se for fato; com variante mentirosa) e `REFUSE`; a um `ACCUSE`,
  `APOLOGIZE` (tópico `EVENT` do fato), `REFUSE` do mesmo tópico (com `isFalse` quando os
  ofensores reais do fato incluem o autor) e `ACCUSE` do fato mais importante em que o credor é o
  ofensor; a um pedido, a resposta fixada (com dois tons, o de maior viés; empate `WARM`). Cada
  resposta segue a regra de tons e valores dos outros candidatos; `STAY_SILENT` vem por último, sem
  bônus.
- **Faixas:** quando o devedor em `AUTO` ganha a vez, cada obrigação de pedido dele ainda sem
  faixa, em ordem de fato e com o autor presente, sorteia a sua (`REQUEST_BAND`). "Outro ouvinte
  `DIRECT`" é outro presente com cópia `DIRECT` do pedido. A faixa fica guardada até a obrigação
  terminar; em `MANUAL` nada é sorteado.
- **Pesos:** cinco pesos de no máximo `10000 × 10000` somam 5 × 10^8, abaixo de 2^31. O sorteio
  usa a finalidade `ACT_CHOICE`, com o autor, mesmo com um só candidato.

## 11. Vontade de agir, turnos, silêncio e saída

Em cada **ponto de decisão** (fim de um ato ou de um tick de silêncio), na ordem da seção 16:

1. **Saída.** Para cada personagem em `AUTO` que não está saindo, em ordem de id (a avaliação
   para no primeiro que decide sair: no máximo um começa a sair por ponto de decisão):

   ```text
   leave = max(0, maior necessidade do corpo − 5000)
         + max(0, ameaça − 6000)
         + max(0, boredom − 6000)
         + 1500 se o horário é LATE_NIGHT ou DAWN
         + 1000 se está numa célula descoberta com chuva ou tempestade
         + 3000 se cumpriu ou perdeu de vez o objetivo da cena
   stay  = mulBp(company, 3000)
         + mulBp(maior desire dirigido a um presente, 4000)
         + mulBp(curiosity, 2000)
         + 3000 se deve uma resposta
   ```

   - Cumprir o objetivo: uma vontade dominante dirigida a um presente caiu abaixo de 1000 nesta
     fatia. Perder de vez: um pedido dele a esse presente recebeu `HARD_REFUSE`.
   - Se `leave − stay ≥ 3000` (`LEAVE_MARGIN`), sorteia-se a saída no stream `leave` com
     `p = clamp((leave − stay) × 2, 0, 9500)`.
   - Maior necessidade do corpo ≥ 9000 força a saída de um NPC, sem sorteio.
   - O personagem do jogador em `MANUAL` nunca sai sozinho: recebe aviso e emite sinais.
   - Quem decide sair age imediatamente, antes do sorteio da vez. Se agiu ou recebeu um ato nos
     últimos 12 ticks, faz `FAREWELL` para `GROUP`, em `WARM` se tem afeto ≥ 6000 por algum
     ouvinte (senão `NEUTRAL`), tópico `SMALL_TALK`, intensidade 3000 e volume `NORMAL`; senão,
     `LEAVE` com `targets = []`, tópico `NONE` e intensidade 3000. Daí em diante caminha até a
     saída e não disputa mais a vez.
2. **Vontade de agir** de cada presente que não está saindo:

   ```text
   urge = 2000 + (sociability + 10000) × 3000 / 20000
        + 4000 se o último ato foi dirigido a ele (+1000 se lhe deixou uma obrigação)
        + mulBp(maior emoção, 3000)
        + mulBp(pressão social, 2000)
        + min(ticks de silêncio × 50, 3000) × (sociability + 10000) / 20000
        − max(0, fatigue − 5000) / 2
        + oportunidade percebida
   ```

   **Pressão social** = maior `mulBp(effectiveWeight(v), deficit(v))` entre as vontades dos
   níveis 3 a 5 (nas dirigidas, o maior entre os alvos presentes).
   A [oportunidade percebida](<adr/0025-speaking-opportunities.md>) soma abertura pública,
   pausa e familiaridade. A ameaça percebida e a relação conhecida de autoridade reduzem
   a pontuação de quem observa.
3. **Quem age:** se o jogador pediu a vez (`TAKE_TURN`), é ele. Senão, entre quem tem
   `urge ≥ 4000` (`URGE_THRESHOLD`), sorteio ponderado pela vontade no stream `turn`. Se ninguém
   passa do limiar, há **um tick de silêncio**: o tédio sobe (5.2), a companhia sobe para os
   expansivos (5.3) e o contador de silêncio cresce. Qualquer ato zera o contador.
4. **Interrupção:** se há uma obrigação pendente do último ato e quem age não é o devedor nem o
   autor desse ato, o ato é marcado como interrupção. O devedor que percebe a intervenção
   diretamente sofre raiva `+1u` (com o fator de `temper`), `recognition` `+1u` e perde meia
   unidade de `respect` pelo interruptor. Se o relato menciona alguém que o devedor já percebe
   como ameaçador a partir de 6.000 pontos-base, aplica-se apenas `recognition` `+1u`.
   O interruptor recebe o sinal de traço `selfControl` − leve. A obrigação segue até vencer.
5. **Jogador:** se quem age é o personagem do jogador em `MANUAL`, o motor **pausa e espera** a
   entrada (o mundo espera). Em qualquer ponto de decisão o jogador também pode tomar a vez; se
   alguém devia uma resposta, isso conta como interrupção.
6. **Fim da fatia:** quando resta uma pessoa ou menos (quem está saindo conta até chegar à
   saída), ou após 60 ticks seguidos de silêncio (`SILENCE_END_TICKS`, "a conversa morreu").

**Detalhes dos turnos** (fixados na SOC-04; `packages/engine/src/turns/`):

- **Estado dos turnos** da fatia: o contador de silêncio, quem pediu a vez (`TAKE_TURN`), quem
  está saindo e quem cumpriu o objetivo. Um tick de silêncio soma 1 ao contador; um ato zera o
  contador e o pedido de vez.
- **Saída:** "agiu ou recebeu um ato nos últimos 12 ticks" é ter um fato de ato com
  `tick − tick do fato < 12` de que é autor ou a quem foi dirigido (seção 10). Os ouvintes do
  `FAREWELL` são os presentes que o ouvem como `DIRECT` em `NORMAL`; o `LEAVE` vai em `NEUTRAL`. O sorteio usa a finalidade
  `LEAVE_DECISION`, com o personagem. A saída forçada é só de NPC; o jogador em `AUTO` passa pela
  regra comum. "Cumpriu o objetivo": numa atualização desta fatia, o déficit de uma vontade
  dominante dirigida a um presente passou de ≥ 1000 para < 1000 (o motor anota). "Perdeu de vez":
  ele tem alguma vontade dominante dirigida e, nesta fatia, um presente lhe dirigiu uma resposta de
  faixa `HARD_REFUSE`. "Célula descoberta" é a não coberta, com o clima `rain` ou `storm`.
- **Vontade de agir:** "o último ato foi dirigido a ele" lê o fato de ato de maior id (seção 10);
  a obrigação é uma pendente desse fato com ele como devedor; "maior emoção" é a maior das dez.
  As divisões são `div((sociability + 10000) × 3000, 20000)`,
  `div(min(silêncio × 50, 3000) × (sociability + 10000), 20000)` e `div(max(0, fatigue − 5000), 2)`,
  com `sociability` efetiva. A vontade não é estado e não é limitada.
- **Quem age:** o sorteio usa a finalidade `TURN_ACTOR`, sem alvo, com os pesos dos que passam do
  limiar em ordem de id (mesmo com um só). Com `TAKE_TURN` nada é sorteado.

## 12. Memória, fatos e perspectiva

**Fiado na prova nativa.** O [ADR 0098](<adr/0098-witnessed-credit.md>) vincula a percepção da promessa à escuta e ao local. A [resposta a novo pedido](<../engineering/native-credit.md>) distingue o atraso do saldo devedor. Só a cópia autorizada entra na memória do leitor.

As regras de transição desta seção se aplicam às fatias da conversa. A
[memória individual na vila](<../engineering/village-episodes.md>) reaproveita
a fidelidade inicial e guarda os episódios por recibo. A leitura no tempo
civil não sofre o limite de 50 cópias entre fatias. Para a vila, a
[revisão de crenças](<../engineering/village-claims.md>) calcula a confiança
com pistas da própria memória. Uma correção requer um recibo vinculado ao
relato do destinatário. A história do mundo permanece intacta.

- Cada ato vira um **fato** no registro: `id`, tick, autor, ato, tom, tópico, alvos, volume,
  faixa de resultado, ofensor e marca de mentira. Acontecimentos da história gerada entram como
  fatos anteriores à primeira fatia; quem sabe deles ganha cópia `DIRECT` com fidelidade 8000
  (`HISTORY_FIDELITY`; ver [presets](<presets.md>), seção 7).
- Cada personagem guarda **cópias** dos fatos que percebeu, com perspectiva e **fidelidade**
  inicial:

  | Perspectiva | Fidelidade inicial |
  | --- | --- |
  | `DIRECT` | 10000 |
  | `FRAGMENT` | 5000 |
  | `SEEN` | 3000 |
  | `TOLD` (alguém contou) | `mulBp(fidelidade da cópia de quem contou, 8000)` |

- **Detalhe e fonte.** `DIRECT` pode sustentar uma afirmação sobre o fato. `FRAGMENT` e `SEEN`
  registram a ocorrência e os participantes percebidos. O tópico e os ofensores ficam
  indisponíveis para o personagem. Acusações e relatos exigem uma cópia `DIRECT` ou `TOLD`.
- **`TOLD`:** quando um `TELL` tem como tópico um fato (`EVENT`, `SECRET` ou `RUMOR`), cada
  ouvinte `DIRECT` recebe a versão comunicada. A cópia guarda o id do episódio e o informante
  imediato em `reportedBy`. Uma testemunha direta que ainda guarda os detalhes conserva a
  própria cópia. O ouvinte guarda até duas versões e só pode usar os detalhes de uma versão
  aceita. Relatos novos podem reabrir a dúvida. [ADR 0028](<adr/0028-private-claim-revision.md>).
- **Importância** de um fato para um personagem:

  ```text
  importance = clamp(Σ |deltas de emoção| + 2 × Σ |deltas de laço| + 3000 se é autor, alvo ou tópico, 0, 10000)
  ```

  Nos acontecimentos de história, os deslocamentos de base contam como deltas de emoção.

  Cópias com importância ≥ 6000 (`MEMORY_IMPORTANCE`) são **memórias marcantes**: só elas
  persistem entre fatias, até 50 por personagem (`MEMORIES_MAX`; sai a de menor importância,
  empate pelo fato mais antigo).
- Após um intervalo positivo, fidelidade inferior a 3000 conserva apenas a impressão.
  A perda de detalhes elimina a lista de ofensores disponível e as evidências desta cópia.
- Contar de novo um fato devolve a cópia de quem conta à maior fidelidade que ela já teve.
- **Modelo de dados.** Os ids de fato são inteiros em sequência (0, 1, 2…), na ordem de criação:
  maior id, fato mais recente. Um fato de ato guarda id, tick, autor, o rótulo do ato inteiro
  (ato, tom, tópico, alvos, intensidade, volume e `isFalse`, que é a marca de mentira;
  [atos de conversa](<dialogue-acts.md>), seção 1), a faixa de resultado (ou nenhuma), os
  ofensores e a marca de segredo. Um fato de história guarda o acontecimento, A (autor), B e os
  mesmos dois campos. Os ofensores são uma lista ordenada por id: vazia, o autor de um ato de
  valência ≤ −1, ou o lado marcado no acontecimento (os dois em `violent_fight`). Uma cópia
  guarda o fato, a perspectiva, a fidelidade atual, a maior fidelidade que já teve, a
  importância e, se for a versão falsa de uma mentira acreditada, a lista dos ofensores falsos
  (vazia na negação); a versão verdadeira não tem essa lista.
- **Gravar um ato** (`recordAct`, em `packages/engine/src/memory/record.ts`; seção 16, passo
  5.4): o fato ganha o próximo id e guarda o rótulo real (o tom real, não o lido). O autor guarda
  uma cópia `DIRECT`; cada um que percebeu o ato, uma cópia com a sua perspectiva. Num `TELL`
  sobre um fato, a cópia `TOLD` usa a fidelidade **atual** da cópia de quem conta (antes de ela
  voltar ao pico por contar de novo) e registra a versão comunicada junto das evidências
  privadas do ouvinte. A avaliação passa os ofensores do fato, a importância de cada cópia
  e a faixa de uma resposta a pedido. Sem ela, em gravação avulsa, o
  fato não tem ofensores nem faixa, e a importância de cada cópia é a sem deltas: 3000 para quem
  está no fato (o autor, um alvo — no `GROUP`, quem ouviu `DIRECT` — ou a pessoa do tópico; num
  fato de história, A e B) e 0 para os demais. Um fato de ato nunca é segredo.
- **Seleção para o evento.** A cópia detalhada do fato em discussão tem prioridade entre as
  12 vagas. As demais vagas seguem importância e recência. Dar prioridade a uma referência antiga
  pode deslocar a última cópia da seleção. As cópias do falante permanecem no estado.

## 13. Personalidade que muda

A vila conserva a [formação de traços](<../engineering/village-traits.md>)
e o [repertório aprendido](<../engineering/village-skills.md>) em
registros separados. A sensibilidade estável ao ritmo modula a duração
da memória de uma técnica. Parentesco e personalidade não fornecem
os gestos necessários para executá-la. O registro das conversas
existentes mantém as regras desta seção.

1. Cada ato escolhido emite **sinais de traço** (tabela em
   [atos de conversa](<dialogue-acts.md>), seção 10): forte = ±10000; leve = ±5000.
2. A **tendência** de cada traço sinalizado no ato segue o sinal, com mais peso para o imediato:
   `tend ← tend + (sinal − tend) × 1000 / 10000`. Traços não sinalizados no ato não mudam.
3. O **traço efetivo** usado em todas as regras é `clamp(trait + mulBp(tend, 3000), −10000,
   10000)`: o comportamento recente colore a personalidade de agora.
4. **Contador de cristalização** por traço: a cada ato do personagem, se `|tend| ≥ 6000`, soma 1
   e anota a fatia; se a tendência muda de sinal ou cai abaixo de 6000, zera o contador e as
   fatias anotadas.
5. **Cristalização**, avaliada só no fim de cada fatia (`endSlice`): com contador ≥ 30 e pelo
   menos 2 fatias anotadas, o traço anda 500 bp na direção da tendência, as linhas de base das
   emoções são recalculadas e o contador recomeça. É assim que um padrão mantido vira
   característica fixa.

Só sinais fortes levam a tendência a 6000 (com 9 atos seguidos); sinais leves param em 5000 e
não cristalizam.

Quando mais de uma linha sinaliza o mesmo traço, somam-se os sinais e limita-se a soma à
escala do traço antes de atualizar a tendência. O contador avalia a tendência depois dessa
atualização em todo ato do personagem, inclusive quando o ato não sinaliza o traço. As fatias
são numeradas a partir de 0 e contadas uma vez cada. A cristalização usa a tendência no fim da
fatia, antes do decaimento pelo intervalo.

## 14. Entre uma fatia e outra

Na vila, [PSI-03](<../engineering/village-emotions.md>) conserva a origem
das curvas e o corpo de VID-02 entre atividades. O controle diário de
justiça carrega os segundos restantes. Para a reprodução das campanhas
de conversa, o intervalo continua seguindo as regras abaixo.

O usuário escolhe o intervalo até a próxima fatia: um número inteiro de horas
(`TimeGap = { hours, together }`), em que `together` lista os grupos de personagens que passaram o
intervalo juntos. `endSlice` não sorteia nada.

Os compromissos aceitos são mantidos no registro privado de cada uma das
duas partes. A validade é contada em fatias. Se venceu, o compromisso
passa a expirado na continuidade. A aceitação, a quitação e a retirada
referenciam atos praticados em cena. [ADR 0030](<adr/0030-forgiveness-and-social-commitments.md>).

**Uma vez por intervalo**, de qualquer duração:

- **Emoções:** voltam à linha de base.
- **Descarte:** percepção, obrigações, contadores da fatia e cópias não marcantes.
- **Corpo:** é refeito por `createSlice` com o estado do dia da nova cena (padrão `rested`;
  [presets](<presets.md>), seção 9), sorteado no stream `setup` da seed da nova cena.

**Por dia**, com `days = div(hours, 24)` (nada se `hours < 24`), aplicando cada regra `days` vezes,
uma a uma, em inteiros:

- **Saudade:** para cada par que não passou o intervalo junto, se `closeness` ou `affection`
  ≥ 6000, a vontade `intimacy` dirigida ao outro sobe +500 por dia.
- **Vingança:** `justice` dirigida faz `−mulBp(déficit, 1000)` por dia.
- **Memória:** a fidelidade de cada memória marcante faz `−mulBp(fidelidade, 100 − memory / 200)`
  por dia (de 1% a 0,5% ao dia, conforme a aptidão `memory`).
- **Tendências:** `−mulBp(tend, 1000)` por dia. Os contadores de cristalização continuam.

Um par passou o intervalo junto se os dois ids aparecerem em um mesmo grupo. Grupos sobrepostos
valem pelos pares que contêm. A saudade preserva o sentido do laço e limita o déficit a 10000.
Na memória, `memory / 200` usa divisão inteira. Uma cópia marcante guarda seu pico de fidelidade
para o próximo reconto.

A campanha conserva os personagens presentes, os que saíram e os que ficaram fora da fatia.
O estado de quem sai fica congelado durante os ticks seguintes. Cada personagem conserva suas
50 cópias mais importantes, empatadas a favor do id de fato mais recente. Conservam-se os fatos
da história gerada, os fatos das cópias retidas e suas referências anteriores. As fatias gravadas
guardam o registro completo de seus atos. A campanha mantém o próximo id de fato mesmo que o
último fato tenha saído da memória.

`createSlice` aceita escolher os participantes pelos ids persistentes, com todos por padrão.
As posições e os estados do dia são indexados pelo id. A criação reinicia o relógio, os sorteios,
as obrigações, a percepção e os contadores da fatia. O estado do dia pode ajustar os valores de
abertura conforme a seção 9 de [presets](<presets.md>). O assunto imediato e a vontade de agir
leem o último ato da fatia atual. As memórias anteriores continuam disponíveis como fatos
conhecidos pelo personagem.

## 15. Aleatoriedade, replay e forçar caminho

- **Seeds:** duas por sessão, a do elenco e a da cena, inteiros em `[0, 2^32)`.
- **Streams:** uma por finalidade — `generation`, `setup`, `turn`, `choice`, `signal`,
  `perception`, `resolution`, `leave`. A seed do elenco alimenta só `generation` (personagens,
  laços, história); a seed da cena alimenta as demais, e `setup` sorteia os valores de abertura
  (estado do dia e posições). Assim se varia uma sem mexer na outra. Gerar o elenco de novo
  mantendo os travados usa a mesma seed do elenco com um **contador de tentativa** `n`: a stream
  `generation` da tentativa `n` nasce de `hash32(castSeed, "generation#<n>")`, e a tentativa 0 é
  a stream normal ([presets](<presets.md>), seção 10.1).
- **`hash32(seed, nome)`:** FNV-1a de 32 bits sobre os bytes UTF-8 de `"<seed>:<nome>"`, com a
  seed em decimal sem zeros à esquerda (por exemplo, `"42:turn"`). Os bytes UTF-8 são os do
  codificador WHATWG (`TextEncoder`): um surrogate sozinho vira U+FFFD.
- **Gerador:** `sfc32` (32 bits, estado de 4 palavras, só operações inteiras: `+` com `| 0`,
  `Math.imul`, `|`, `^`, `<<`, `>>>`). As palavras iniciais `a, b, c, d` de cada stream são 4
  saídas seguidas de `splitmix32` começado em `hash32(seed, nome)`, e as 12 primeiras saídas do
  `sfc32` são descartadas. As duas funções, exatamente (tudo módulo 2^32; o `splitmix32` tem
  variantes, e esta é a usada):

  ```text
  splitmix32:  s = s + 0x9e3779b9
               z = s
               z = (z ^ (z >>> 16)) × 0x21f0aaad
               z = (z ^ (z >>> 15)) × 0x735a2d97
               saída: z ^ (z >>> 15)

  sfc32:       t = a + b + d
               d = d + 1
               a = b ^ (b >>> 9)
               b = c + (c << 3)
               c = ((c << 21) | (c >>> 11)) + t
               saída: t
  ```

- **Sorteio sem viés:** `draw(stream, bound)`, com `bound` inteiro em `1..2^31`, entrega um inteiro
  uniforme em `[0, bound)` por rejeição: tira saídas `x` do `sfc32` até que
  `x < 2^32 − (2^32 mod bound)` e devolve `x mod bound`. `drawChance(p)`, com `p` inteiro em
  `0..10000`, é `draw(stream, 10000) < p`. `drawWeighted(pesos)`, com pesos inteiros `≥ 0` e total
  em `1..2^31`, sorteia `u = draw(stream, total)` e escolhe o primeiro índice cuja soma acumulada
  dos pesos passa de `u` (peso 0 nunca sai). Argumento fora dessas faixas é erro de programação e
  não consome a stream. As regras sorteiam **só entre opções válidas** (peso 0 nas inválidas, ou
  um índice numa lista das válidas) e nunca "sorteiam de novo até dar válido": com um seletor por
  finalidade forçado, cada nova tentativa receberia o mesmo resultado inválido, sem fim.
- **Registro:** todo sorteio entra no registro da sessão com número de sequência (`seq`: 0, 1, 2…
  ao longo da sessão inteira, sem recomeçar a cada passo), tick (o tick em que o sorteio acontece:
  o motor abre um drawer por tick e passa o estado do sorteio de um para o outro, também quando
  um passo avança vários ticks), stream, tipo (`RAW`, `CHANCE` ou `WEIGHTED`), finalidade (em
  `SCREAMING_SNAKE_CASE`, como `TURN_ORDER`), alvo (se houver), limite (o `bound`; 10000 na
  chance; o total no ponderado), valor natural sorteado, probabilidade (se houver) e resultado
  aplicado (o valor; 1 ou 0 na chance; o índice no ponderado). Leva ainda `forced` quando um
  resultado forçado foi aplicado e `mode: MOST_LIKELY` quando o sorteio correu nesse modo.
- **Forçar caminho (testes):** o inspetor pode forçar o resultado de um sorteio identificado
  (por sequência ou por finalidade e alvo) ou ligar o modo "mais provável" (`MOST_LIKELY`), em
  que cada sorteio vira o resultado mais provável: `drawChance(p)` dá sucesso se e só se
  `p ≥ 5000`; `drawWeighted` escolhe o maior peso (empate: o menor índice); a faixa de um pedido
  é um `drawWeighted` das larguras das cinco faixas; um `draw` cru devolve `(bound − 1) / 2`.
  Forçar é uma **entrada** registrada e reproduzível. Em detalhe:
  - um seletor por sequência casa com um único sorteio; um seletor por finalidade casa com todo
    sorteio dessa finalidade (e desse alvo, quando dado). Na lista de forçados, só o primeiro
    seletor que casar decide;
  - cada `FORCE_DRAW` novo entra no **início** da lista: o mais recente vence um forçado antigo que
    case com o mesmo sorteio;
  - o resultado forçado só se aplica se o sorteio natural pudesse dá-lo (valor em `[0, bound)`;
    sucesso só com `p > 0` e falha só com `p < 10000`; índice com peso `> 0`). Senão, o sorteio
    segue natural (ou o mais provável, em `MOST_LIKELY`), não leva a marca `forced` e os
    seletores seguintes da lista não são tentados: um caminho forçado é sempre um caminho
    possível;
  - o resultado forçado vence o modo `MOST_LIKELY`;
  - forçar e `MOST_LIKELY` consomem a stream exatamente como o sorteio natural, e o valor natural
    fica no registro: só aquele resultado muda, e os sorteios seguintes continuam alinhados com a
    sessão sem força (invariante 8).
- **Hash do estado:** FNV-1a de 64 bits (calculado em quatro blocos de 16 bits, sem `BigInt`)
  sobre os bytes UTF-8 da serialização canônica do estado, em 16 dígitos hexadecimais minúsculos.
  A serialização canônica é JSON sem
  espaços: chaves dos objetos ordenadas por unidades de código UTF-16 (o `sort()` padrão), arrays
  na ordem dada, inteiros seguros em decimal (`-0` é escrito `0`), booleanos, `null` e strings
  entre aspas com os escapes do JSON e só eles: `"` vira `\"` e `\` vira `\\`; U+0008, U+0009,
  U+000A, U+000C e U+000D viram `\b`, `\t`, `\n`, `\f` e `\r`; os demais caracteres abaixo de
  U+0020 viram `\u00xx` e um surrogate sozinho vira `\udxxx` (hexadecimal minúsculo); todo o resto
  vai literal (inclusive acentos, U+007F e U+2028). Qualquer outro valor (número não inteiro,
  `NaN`, `Infinity`, `undefined`, função, `BigInt`, símbolo, chave símbolo, array com buraco ou
  propriedade extra, `Map`, `Set` ou objeto que não seja simples) é erro de programação. Não é
  criptográfico; só confere o replay.
- **Replay exato:** seed + versões (motor e presets) + cena + entradas (atos do jogador, respostas
  do SOM, correções, sorteios forçados, trocas de modo de controle) + falas do modelo de texto
  gravadas reproduzem a sessão. O hash do estado é conferido a cada passo.
- **Hash por passo e registro** (SOC-05; `packages/engine/src/session/`): o hash de um passo é o
  do **estado dinâmico**, isto é, tudo menos o mundo (presets, cena, privacidade, jogador e início
  da fatia), que não muda na fatia e tem hash próprio no cabeçalho do registro. O registro da
  sessão (formato na [visão geral](<overview.md>), seção 8) guarda o cabeçalho, cada entrada com o
  hash depois do passo, os sorteios, os eventos e as chamadas de IA. O replay recusa um registro de
  outra versão do motor (`ENGINE_VERSION`) ou dos presets, cria a cena de novo pelo `setup`
  (conferindo o hash do mundo e o do tick 0) e dá as entradas em ordem, conferindo o hash depois de
  cada passo; a primeira diferença volta com o número do passo. Uma mudança de regra que altere
  uma transcrição de ouro ou uma sessão gravada sobe o `ENGINE_VERSION`.
- **Ramificar (fork):** ramificar no passo `k` (0 é logo depois da criação) é o replay do registro
  até `k`, com as linhas até ali (chamadas de IA incluídas), seguido das entradas novas. Não há
  fotografia do estado; o registro original não muda.
- **Referência congelada:** a versão `0.12.0` e a referência anterior `0.2.0` têm manifesto,
  recibos, comandos tipados, cópias privadas e os oito fluxos congelados em
  [`eval/legacy/`](<../../eval/legacy/README.md>), com o roteiro de conferência em
  [referência legada](<../engineering/legacy-reference.md>). Versão fora da referência é recusada
  antes de qualquer escrita; a conferência não usa rede nem repete chamadas de IA.

## 16. O passo do motor (ordem de execução)

Esta ordem é normativa. Desempates por id crescente do personagem. Cada chamada de `step`
resolve **um ponto de decisão**:

1. **Entrada:** aplicar a entrada recebida (`SET_CONTROL`, `FORCE_DRAW` e `SET_DRAW_MODE` mudam o
   estado; `TAKE_TURN` marca o jogador como próximo a agir; `PLAYER_ACT` é o ato do jogador que
   estava sendo aguardado e vai direto ao passo 5).
2. **Saídas** (seção 11, item 1): quem decide sair age agora e pula para o passo 5.
3. **Quem age** (seção 11, itens 2 e 3) ou um tick de silêncio (vai ao passo 6 com 1 tick).
4. **Jogador em `MANUAL`:** devolver `awaiting` e parar.
5. **Resolver o ato** — o de saída (passo 2), o do jogador (`PLAYER_ACT`) ou o escolhido pela
   seção 10 para quem está em `AUTO` (sorteando antes a faixa de um pedido pendente, se for o
   caso):
   1. validar e marcar interrupção;
   2. ouvintes, perspectivas e interpretação (seção 8);
   3. consequências (seção 9) e obrigações (seção 10);
   4. fatos e cópias (seção 12);
   5. tendências de quem agiu (seção 13);
   6. destino de movimento (8.1).
6. **Avançar os ticks** do custo do ato (ou o tick de silêncio). Em cada tick, nesta ordem, para
   todos os presentes:
   1. movimento de quem tem destino (8.1), com cansaço por célula andada;
   2. corpo (5.1), incluindo o alvo térmico pela célula;
   3. emoções: decaimento, depois ganhos do tick (associações, tédio, corpo) (5.2);
   4. luz, tags presentes, ameaça (seção 6) e vontades (5.3);
   5. sinais: emissão de todos, depois notar e interpretar de cada observador, depois `relax` da
      percepção sem atualização (seção 7 e 5.5);
   6. obrigações que completaram 12 ticks viram ignoradas (seção 10);
   7. quem **está saindo** e alcança uma célula `exit` deixa a fatia (passar por uma saída sem
      estar saindo não tira ninguém da cena).

   Os sub-itens 2 a 4 leem o que os anteriores deixaram: as emoções leem o corpo já atualizado, e
   as vontades leem o corpo, o tédio e a ameaça deste tick. O +1 de cansaço por medo ou raiva usa
   as emoções do início do tick, e o +3 de sede pelo calor usa o térmico do início do tick (antes
   do `approach` deste tick), e a ameaça e as vontades leem as posições (depois do sub-item 1),
   os laços e as percepções do início do tick; por isso a ordem entre os personagens não muda o
   resultado. O relógio do tick `t` é `minuteOfDay(startMinute, t)` (seção 2).
7. **Fim da fatia** (seção 11, item 6).
8. **Eventos e hash:** emitir `ActResolved`, `SignalPerceived`, `StatusChanged`, `Silence`,
   `CharacterLeft`, `SceneEnded` e `RenderRequested` (um por ato de fala, com os dados simbólicos
   para o pacote de encenação), e atualizar o hash.

**Detalhes do passo** (fixados na SOC-05; `packages/engine/src/scene/`):

- **Chamada:** `step(state, input?)` devolve o passo (estado, eventos, sorteios, `awaiting`, fim e
  hash) ou o motivo da recusa, e o estado dado fica como estava: fatia já encerrada;
  `PLAYER_ACT` sem o motor esperar o jogador; `TAKE_TURN` ou `SET_CONTROL` de quem não é o
  personagem do jogador presente; ato do jogador inválido aqui (atos de conversa, seção 1). Um ato
  inválido escolhido pelo próprio motor é erro de programação.
- **Esperando o jogador** (passo 4): o ponto de decisão fecha o drawer do tick (os sorteios de
  saída e de vez ficam no registro), guarda quem é esperado e não avança o tick. Enquanto espera,
  `PLAYER_ACT` vai ao passo 5; `SET_CONTROL` para `AUTO` faz o motor escolher o ato do personagem
  agora (seção 10, com a faixa de pedido antes); qualquer outra entrada, ou nenhuma, só muda o
  estado e a espera continua, sem tick e sem evento. `TAKE_TURN` durante a espera não muda nada.
- **Ticks e drawers:** o ponto de decisão do tick `t` sorteia no drawer de `t`; o ato de custo `c`
  ocupa os ticks `t` a `t + c − 1`, o primeiro no mesmo drawer do ponto de decisão e cada seguinte
  no seu; o próximo ponto de decisão é `t + c`. O silêncio ocupa 1 tick.
- **Ato do motor:** quem está em `AUTO` (NPC ou jogador) sorteia antes as faixas dos pedidos que
  deve e escolhe o ato (seção 10); a faixa do pedido que o ato responde vai com ele para as
  consequências. O ato de quem decidiu sair (passo 2) é o rótulo dado pela regra de saída.
- **Quem o ato interessa** (tédio, 5.2): o autor e cada ouvinte `DIRECT` a quem o ato se dirige (um
  alvo, ou qualquer ouvinte `DIRECT` de um ato em `GROUP`) ou cujo tópico o interessa.
- **Destino** (sub-passo 5.6): um destino novo substitui o anterior e mantém o esforço já gasto na
  célula; o destino de saída (o do `LEAVE` e o do `FAREWELL` de quem já está saindo) faz o autor
  passar a **estar saindo** (assim um `LEAVE` do jogador também tira o personagem da cena); um
  `MOVE` até uma célula de saída não. Uma saída cancelada (nenhuma saída ao alcance) faz o autor
  deixar de estar saindo.
- **Mentira nos ticks:** quem fez um ato com `isFalse` está mentindo durante os ticks dele, para os
  sinais (seção 7).
- **Obrigações vencidas** (sub-passo 6.6): o credor de cada uma recebe os efeitos de ser ignorado
  (seção 10), uma obrigação por vez, na ordem em que estavam pendentes.
- **Quem sai** (sub-passo 6.7): sai em ordem de id e leva as suas obrigações: as que devia terminam
  como ignoradas (o credor presente recebe os efeitos), e as que cobrava terminam sem efeito. A
  faixa sorteada de um pedido some quando a obrigação dele termina.
- **Tendências** (sub-passo 5.5): a função é chamada depois de cada ato e, até a SOC-06, não muda
  nada.
- **Ordem dos eventos:** num ato, `ActResolved`, um `StatusChanged` por personagem com deltas (em
  ordem de id, causa `ACT`) e, se for ato de fala, `RenderRequested`; num silêncio, `Silence`;
  depois, tick a tick, `SignalPerceived`, `StatusChanged` (causa `IGNORED`) e `CharacterLeft`; no
  fim, `SceneEnded`.
- **`RenderRequested`:** só dados simbólicos, nunca texto livre: o fato do ato, quem fala, o rótulo
  (ato, tom, tópico, intensidade, volume, mentira, objeto), a faixa, os ouvintes com a perspectiva
  de cada um e os fatos que o falante conhece: das cópias dele de fatos anteriores ao ato, as 12
  de maior importância (empate: o fato mais recente), em ordem de fato, com a perspectiva, a
  fidelidade e os ofensores em que ele acredita.

## 17. Constantes iniciais

Na [prova nativa de fiado](<../engineering/native-credit.md>), a confiança inicial varia em +1.000 pelo pagamento pontual e −3.000 pela quebra do prazo. A escala vai de −10.000 a 10.000 e a recusa ocorre em −3.000 ou abaixo. A cópia pessoal tem importância 3.000 e fidelidade 10.000.

As tabelas das seções 3 a 16, de [atos de conversa](<dialogue-acts.md>) e de [presets](<presets.md>)
também são constantes: o código as declara como dados nomeados. Esta tabela reúne os números que
aparecem soltos no texto.

| Constante | Valor | Seção |
| --- | --- | --- |
| `TICK_SECONDS` | 5 | 2 |
| `GRID_MAX` | 48 | 3.1 |
| `VISION_DAY` / `VISION_DIM` / `VISION_DARK` | 20 / 8 / 3 | 3.2 |
| `ROOFED_WEATHER_SHARE` | 2500 | 3.2 |
| `DISCOMFORT` / `URGENT` / `CRITICAL` | 5000 / 7500 / 9000 | 5.1 |
| `EMOTION_DECAY` / `SURPRISE_DECAY` | 9900 / 9500 por tick | 5.2 |
| `EMOTION_BASELINE_MAX` | 3000 | 5.2 |
| `BOREDOM_RATE` / `BOREDOM_SILENCE_RATE` | 25 / 50 por tick | 5.2 |
| `BOREDOM_RELIEF` / `BOREDOM_RELIEF_ADDRESSED` | 1000 / 2000 | 5.2 |
| `ASSOCIATION_FEAR_RATE` / `ASSOCIATION_JOY_RATE` | 20 / 10 por tick | 5.7 |
| `DOMINANT_DRIVE_WEIGHT` | 7000 | 5.3 |
| `PERCEPTION_RELAX` | 9800 por tick | 5.5 |
| `APPARENT_EMOTION_FLOOR` / `APPARENT_MARK_TTL_TICKS` | 1000 / 60 ticks | 5.5 |
| `DARK_THREAT` | 1000 | 6 |
| `APPARENT_EMOTION_INTENSITY` | 6000 | 7 |
| `EFFECT_UNIT_MAX` | 800 | 2 |
| `BOND_DELTA_CAP` | 1500 por eixo por ato | 9 |
| `OBLIGATION_BONUS` / `OBLIGATION_TTL_TICKS` / `IGNORE_INTENSITY` | 4000 / 12 / 5000 | 10 |
| `BODY_EMOTION_RATE` | 5 por tick | 5.2 |
| `LEAVE_ACT_INTENSITY` | 3000 | 11 |
| `TONES_PER_ACT` / `TOPICS_MAX` / `TOP_K` | 3 / 4 / 5 | 10 |
| `REPEAT_PENALTY` / `REPEAT_WINDOW` | 1500 / 6 atos | 10 |
| `GOAL_BONUS` | 2000 | 10 |
| `URGE_THRESHOLD` | 4000 | 11 |
| `LEAVE_MARGIN` | 3000 | 11 |
| `SILENCE_END_TICKS` | 60 | 11 |
| `WITHDRAW_DISTANCE` | 4 | 8.1 |
| `MEMORY_IMPORTANCE` / `MEMORIES_MAX` | 6000 / 50 | 12 |
| `TOLD_FIDELITY` / `HISTORY_FIDELITY` | 8000 / 8000 | 12 |
| `TENDENCY_RATE` / `TENDENCY_WEIGHT` | 1000 / 3000 | 13 |
| `CRYSTAL_THRESHOLD` / `CRYSTAL_ACTS` / `CRYSTAL_SLICES` / `CRYSTAL_STEP` | 6000 / 30 / 2 / 500 | 13 |

## 18. Invariantes testáveis

Cada uma vira teste (unitário ou de propriedade) no pacote do motor:

1. Mesma seed e mesmas entradas ⇒ mesma lista de eventos e mesmo hash, em qualquer máquina.
2. Depois de qualquer passo, todo valor está dentro da faixa da sua escala.
3. O estado não contém texto livre; nomes e premissa ficam no registro de apresentação, fora do
   hash.
4. Se X não tem medo, ressentimento nem ameaça percebida por Y (`fearOf`, `resentment` e
   `perceivedThreat` = 0) e tem confiança e afeto ≥ 6000 por Y, a ameaça de X com Y a 1 célula é
   menor ou igual à ameaça com Y a 12 células, com Y percebido nas duas posições (o exemplo do
   pai).
5. Um sussurro nunca chega como `DIRECT` a quem está a mais de 1 célula; paredes bloqueiam a
   fala normal.
6. Aumentar um déficit de nível baixo nunca aumenta o peso efetivo de uma vontade de nível alto.
7. Um NPC com necessidade do corpo crítica sai da cena em número finito de pontos de decisão,
   se houver caminho até uma saída.
8. Forçar um sorteio muda só aquele resultado e o que dele decorre, e o replay com o mesmo
   sorteio forçado é idêntico.
9. O personagem do jogador em `MANUAL` nunca recebe um ato escolhido pelo motor.
10. Nenhuma saída de modelo de IA altera o estado sem passar por um ato ou preset validado.
11. Nenhum personagem ocupa célula não atravessável, e nunca há dois personagens na mesma célula.
12. Toda obrigação de resposta termina (respondida ou ignorada) em no máximo 12 ticks.
