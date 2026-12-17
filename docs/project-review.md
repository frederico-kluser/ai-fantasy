# AI Fantasy — análise do projeto e oportunidades de melhoria

**Revisão de 17 de dezembro de 2026** · Base `618de4c` · Hermeneutic Core `0.2.0` · Presets `0.1.0`

**Se o passado de dois personagens muda e a situação presente continua a mesma, quem lê o diálogo consegue perceber a diferença?** Essa é a pergunta que eu priorizaria na próxima rodada. Nos ensaios desta revisão, três dias de ausência alteraram as decisões do motor. O roteiro do reencontro, porém, fixa justamente a ação em que essa diferença poderia aparecer.

O investimento mais útil agora é tornar as consequências perceptíveis, proteger as escolhas e o progresso do jogador e medir o que os NPCs realmente disseram. Ainda faltam as notas humanas para concluir a [EVAL-03](<planning/prompts/EVAL-03.md>). Recomendo manter o motor em TypeScript e os modelos atuais durante a comparação. Das **52 propostas** deste documento, estas cinco merecem atenção primeiro.

| Ordem | O que eu faria primeiro | Evidência que muda a prioridade |
| --- | --- | --- |
| 1 | Impedir que o jogador confirme uma versão anterior da fala | No Chromium, editei o texto de uma confirmação pendente e a frase antiga entrou na conversa. |
| 2 | Garantir um caminho de salvamento para fatias grandes | A gravação de uma cena válida passou de 32 MiB ainda em andamento, mesmo sem usar IA real. |
| 3 | Separar a autoria das falas antes de interpretar a nota de naturalidade | A rubrica atual também aceita frases escritas pelo próprio jogador. |
| 4 | Dar prioridade à memória citada pelo ato | Em 8 de 49 pedidos de encenação com referência a fato, o personagem tinha a lembrança e o resumo omitiu o fato citado. |
| 5 | Avaliar os reencontros com a mesma premissa e ações autônomas | Em 50 pares de simulações, todos divergiram até o sexto ato. Resta medir se a diferença chega ao leitor e faz sentido. |

## Guia de leitura

| Para decidir sobre… | Seções | Propostas |
| --- | --- | --- |
| A ideia e o momento do projeto | [Produto](#1-ideia-e-produto) e [validação](#2-estado-da-validação) | [Cinco prioridades](#3-cinco-prioridades) · 01 a 05 |
| Como os personagens escolhem e falam | [Motor](#4-motor-e-comportamento-social) e [IA](#5-da-intenção-à-fala) | 06 a 20 |
| A experiência e a forma de avaliá-la | [Interface](#6-experiência-de-quem-joga) e [avaliação](#7-como-medir-o-que-importa) | 21 a 34 |
| Confiabilidade e manutenção | [Operação](#8-sessões-custo-e-desempenho) e [engenharia](#9-engenharia-e-evolução) | 35 a 52 |
| O que fazer em seguida e como conferir os dados | [Ordem de execução](#10-ordem-de-execução) e [método](#11-método-e-limites) | Síntese e reprodução |

## 1. Ideia e produto

A melhor demonstração do AI Fantasy cabe numa mesa com três pessoas. Iara sussurra algo a Nilo. Lina escuta um pedaço. Mais tarde, alguém cobra uma explicação. O interesse está em **quem pode dizer o quê, com que convicção e a que custo para a relação**. Para o jogador, a prova é reconhecer por que Lina entendeu mal, se arrepender de ter falado naquele lugar ou procurar outro jeito de agir no reencontro.

A [cena 07](<../eval/scenes/07-carta-em-voz-baixa.json>) já prepara esse conflito. O roteiro termina logo após o sussurro. Assim, verifica a distribuição do conhecimento, mas deixa de observar o momento mais revelador para o jogador, quando a testemunha usa o que ouviu. É uma oportunidade de extrair mais valor das regras existentes com poucos turnos extras.

### O que vale preservar

| Escolha | Valor para o produto | Custo que vale aceitar |
| --- | --- | --- |
| [Motor decide e modelos traduzem](<architecture/adr/0016-engine-decides-models-translate.md>) | Permite mudar a voz sem delegar a um modelo quem perdoa, mente ou sai. | Toda intenção precisa caber num vocabulário verificável. Manter os catálogos exige trabalho editorial. |
| [Sorteios registrados, replay e ramificação](<architecture/adr/0017-determinism-replay-and-forced-paths.md>) | Uma fala estranha pode ser investigada no mesmo ponto da conversa. O jogador pode experimentar outra decisão. | Histórico volumoso e compatibilidade entre versões exigem uma estratégia de conservação. |
| [Perspectivas individuais e continuidade](<architecture/simulation-model.md>) | Duas pessoas podem sair da mesma conversa com lembranças distintas. A próxima cena pode testar a diferença. | O texto precisa respeitar a cópia de cada pessoa, inclusive quando ela está enganada. |
| [Fatia de conversa e pausa na vez do jogador](<product.md>) | Dá tempo para entender e escolher. Torna viável comparar duas versões do mesmo encontro. | A passagem do tempo entre cenas precisa ser comunicada sem sugerir que eventos fora delas foram simulados. |
| [Servidor local e caminho sem chave](<architecture/overview.md>) | O motor continua demonstrável com o menu e as falas prontas. A chave fica no servidor. | Instalação e configuração ficam com quem roda o projeto. O modo com IA ainda envia contexto ao provedor. |

### Para quem a experiência cria valor

- **Quem joga** precisa conseguir entrar numa situação compreensível, fazer uma escolha e reconhecer o efeito. Uma reação inesperada pode ser boa se, depois, fizer sentido.
- **Quem cria ou calibra personagens** precisa comparar duas versões da mesma situação e descobrir se a diferença veio da leitura do texto, do ato, da memória ou da encenação.
- **Quem integrar o motor a um jogo ou mod**, objetivo futuro da D-24, precisará de um contrato pequeno e versionado. Hoje a evidência mais útil para essa pessoa seria uma cena executável sem a interface que mostre consequências persistentes.

O maior risco da ideia é confundir riqueza interna com profundidade percebida. O jogador vê uma fala, um gesto, um silêncio ou uma saída. Se duas histórias distintas chegam ao mesmo texto genérico, mais eixos de personalidade podem aumentar o custo de calibração sem melhorar a experiência. O risco inverso também existe. Uma premissa que já conta a resposta pode produzir uma fala convincente mesmo quando a informação social se perdeu no caminho.

## 2. Estado da validação

O [ROADMAP](<../ROADMAP.md>) registra 22 das 23 tarefas obrigatórias integradas. A [D-35](<planning/decisions.md>) selecionou Gemini Decision 2 para o SOM, que interpreta texto em rótulos, e DeepSeek V4.1 Flash 1214 para encenar o ato. A tabela usa a **última passagem calibrada** do [relatório de 17/12](<evaluation/2026-12-17.md>), com 20 cenas em cinco cenários e 22 fatias. Os ensaios novos desta análise estão identificados separadamente.

| Pergunta | Resultado registrado | O que ainda falta saber |
| --- | --- | --- |
| O SOM leu a fala conforme o roteiro? | 11/12, ou 91,7%, para a meta de 90% | Um erro adicional levaria a 10/12, ou 83,3%. Os mesmos roteiros orientaram a calibração. |
| A encenação foi rápida? | p95 de 3,209 s. As 140 observações ficaram em até 5 s. | O tempo inclui a espera pela resposta da rota. A experiência desde o envio da fala até a primeira reação visível é mais ampla. |
| Quanto custou? | US$ 0,024086 no total e até US$ 0,005950 por fatia. Nenhuma cobrança desconhecida. | A meta era US$ 0,01 por fatia, com interrupção por gasto desligada. Faltam conversas longas e criação livre com elenco grande. |
| A fala respeitou os fatos? | Uma fala pronta e zero suspeitas automáticas. | A heurística tem alcance estreito. A rubrica humana exige zero invenções. |
| O motor coube no orçamento? | Médias de 8,19 a 8,36 ms para a meta de 16 ms. | O elenco diminui durante o ensaio. A seção 8 separa os passos com oito presentes. |
| Os personagens parecem pessoas? | Naturalidade, impressão de pessoa, coerência e fatos seguem pendentes. | O [pacote B](<engineering/evaluation.md>) pede médias de pelo menos 4/5, coerência de pelo menos 90%, zero invenções e, depois, maioria favorável no teste cego. |

**Decisão sugerida.** Preservar a rodada atual como referência e colher suas notas antes de misturar versões de prompt, regra ou elenco. A aprovação técnica permite avançar para essa etapa. A validação do produto continua em aberto.

## 3. Cinco prioridades

Os números identificam propostas para discussão. **P0** indica risco imediato para a escolha, o progresso ou a validade da avaliação. **P1** indica a próxima rodada de melhoria. **P2** depende de medição ou demanda. O esforço relativo é **pequeno** quando a mudança é localizada, **médio** quando atravessa componentes ou requer uma rodada e **grande** quando muda contratos persistidos ou regras. São estimativas, sem compromisso de prazo.

### 01. Vincular a confirmação à frase que foi lida

**P0 · Esforço pequeno · Reproduzido no navegador.** No modo de teste, com Ana na vez, enviei a pergunta “Como vai?” e esperei aparecer “Entendido como”. Substituí o texto por “Espera. Mudei de ideia.” e o botão continuou habilitado. Ao confirmar, vi a pergunta antiga na transcrição. A cena ainda estava no mesmo passo, mas a intenção visível havia mudado.

[PlayerInput](<../apps/web/src/scene/player-input/PlayerInput.tsx>) edita o texto. [usePlayerInput](<../apps/web/src/scene/player-input/usePlayerInput.ts>) mantém a seleção anterior até outro envio. O [registro](<../apps/web/src/engine/player-line-log.ts>) conserva a frase correspondente àquela leitura.

- **Mudança.** Ao editar depois da leitura, desvincular a seleção, o destino e a correção associados à frase anterior. Explicar que a nova redação precisa ser enviada. Manter a leitura antiga no histórico, sem aplicá-la.
- **Trade-off.** Corrigir um detalhe pode exigir nova chamada e gerar custo. Oferecer voltar à versão lida evita cobrar de novo quando a pessoa desiste da edição.
- **Aceite.** Editar durante confirmação, correção ou seleção de célula jamais aplica o rótulo anterior ao novo texto. O tick fica parado até uma ação válida. O replay preserva a frase efetivamente escolhida.

### 02. Proteger a gravação antes do limite de tamanho

**P0 · Esforço médio para recuperação, grande para gravação incremental · Medido localmente.** Com o cenário padrão de oito personagens, sem chamadas externas, o JSONL com apresentação passou de **33.540.801 bytes no passo 603 para 33.577.581 no 604**. O [limite padrão](<../apps/server/src/config.ts>) é 33.554.432 bytes. A cena ainda tinha dois participantes. O número do passo é específico desta simulação.

O site [envia o arquivo inteiro](<../apps/web/src/sessions/api.ts>) e a rota [limita o corpo do pedido](<../apps/server/src/session-routes.ts>). [Continuar a campanha](<../apps/web/src/sessions/control.ts>) também exige salvar. O Markdown da transcrição preserva a leitura, mas omite as entradas necessárias para retomar o estado.

- **Mudança.** Primeiro medir os bytes do arquivo a salvar, avisar com antecedência e oferecer cópia local integral, com caminho de reabertura validado. Em seguida, se confirmado o uso de sessões longas, gravar blocos numerados com confirmação do último passo íntegro e fechar a fatia com um índice.
- **Trade-off.** A cópia contém a conversa e precisa de aviso de privacidade. Blocos acrescentam migração, ordenação, retomada de escrita e tratamento de duplicatas. Subir o limite adia a falha e amplia o uso de memória por operação.
- **Aceite.** Recuperar a simulação da seção 11 além do passo 604, inclusive após interrupção da escrita, mantendo o último salvamento válido, o hash, as falas e as notas. Nenhuma chamada paga ao reabrir.

### 03. Saber de quem é a fala avaliada

**P0 · Esforço médio · Confirmado no fluxo de dados.** [presentEvent](<../apps/web/src/scene/transcript.ts>) mostra a fala original quando a leitura foi mantida. [spokenLines](<../apps/web/src/evaluation/ratings.ts>) seleciona qualquer fala não vazia com falante. [summarize](<../apps/web/src/evaluation/metrics.ts>) agrega todas as notas. Uma frase escrita por uma pessoa pode aumentar ou diminuir a nota atribuída à impressão de humanidade dos NPCs.

- **Mudança.** Guardar separadamente quem decidiu o ato e quem escreveu o texto. Distinguir personagem manual ou automático, texto digitado, encenado ou pronto e uso de cache. Manter a série oficial e acrescentar um recorte de NPCs, outro de texto gerado e outro da experiência completa. Identificar origem desconhecida em gravações antigas.
- **Trade-off.** Mais grupos reduzem a amostra de cada um. Mostrar a origem antes da nota introduziria viés. Derivar o recorte depois da avaliação preserva o modo cego.
- **Aceite.** Numa fatia com frase digitada, resposta do modelo e fala pronta, o relatório explica os três denominadores e reproduz o agregado anterior. Qualquer mudança na meta oficial volta ao maintainer.

### 04. Reservar espaço para o fato que motivou o ato

**P0 · Esforço médio · Medido no ouro.** Dos 159 eventos `RenderRequested`, 49 têm um tópico que referencia um fato. Em oito deles o fato ficou fora das 12 cópias selecionadas por [knownFactsOf](<../packages/engine/src/scene/events.ts>). Eram sete lembranças diretas e uma recebida por relato. Nos oito casos o ato era `TELL`, e [recalledTopic](<../packages/ai/src/staging/facts.ts>) produziu “um acontecimento sobre o qual pergunta”.

- **Mudança.** Na montagem da encenação, procurar primeiro a cópia do fato citado pelo falante. Se houver cópia, reservar um dos 12 lugares para ela e preencher o restante por importância. Preservar perspectiva, fidelidade e a versão de culpa em que ele acredita. Se não houver cópia, usar descrição neutra adequada ao ato.
- **Trade-off.** Outra memória sai do pacote. Há uma leitura adicional e o texto pode mudar. Fazer a experiência na apresentação mantém a decisão intacta. Alterar a seleção do evento do motor exigiria rever a especificação, o ouro e o versionamento.
- **Aceite.** Conferir a cena [17](<../eval/scenes/17-saida-da-cabine.json>) nos passos 18, 20, 23 e 28 e a [18](<../eval/scenes/18-turno-sem-pressa.json>) nos passos 22, 29, 30 e 31. Oito referências recuperadas, limite de 12 respeitado e nenhum detalhe novo para quem desconhece o fato.

### 05. Isolar o efeito do reencontro

**P0 · Esforço médio · Experimento pareado.** Nas cenas [05](<../eval/scenes/05-tres-dias-fora.json>) e [06](<../eval/scenes/06-mesmo-teto.json>), os amigos passam 72 horas separados ou juntos. Na volta, o déficit de intimidade de cada um em direção ao outro é 1.500 pontos na primeira condição e zero na segunda. O roteiro fixa a iniciativa e o mesmo segredo sussurrado. Comparando os pacotes preparados para o modelo, **só `premise` difere**. A premissa já descreve a separação.

Retirei o roteiro da segunda fatia em memória, usei a mesma premissa neutra e deixei os dois NPCs agir por 12 passos, variando a seed da segunda fatia em 50 pares. Comparei autor, ato, tom, alvos e tópico, na mesma posição de cada par.

| Observação nova | Resultado |
| --- | --- |
| Pelo menos uma diferença no primeiro ato | 32 de 50 pares |
| Pelo menos uma diferença até o terceiro ato | 48 de 50 |
| Pelo menos uma diferença até o sexto ato | 50 de 50 |
| Primeira escolha em cada condição | 23 pedidos e 27 relatos, com o mesmo autor e tipo de ato dentro de cada par |
| Primeiro ponto de diferença com a seed 2 | A mesma pessoa conta algo em tom brincalhão. O tópico muda de amenidades para o interlocutor. |

Uma contagem por tipo de ato daria a impressão de igualdade. Já uma diferença de hash seria esperada desde a abertura. O resultado relevante está entre esses extremos. **A regra altera a trajetória, mas ainda não sabemos se alguém reconhece a saudade.**

- **Mudança.** Conservar o par roteirizado como teste de continuidade. Acrescentar o par autônomo à avaliação exploratória com premissa neutra, mesma configuração e ordem sorteada. Depois das notas, pedir que o leitor identifique em qual versão ficaram separados, admitindo “não percebi”, e cite uma pista.
- **Trade-off.** Avaliar pares custa mais e pode induzir o leitor a procurar diferenças. Registrar primeiro a impressão espontânea e incluir pares de controle com a mesma condição para medir esse efeito.
- **Aceite.** Relatar acertos, incertezas e pistas por par. Se as pessoas percebem mudança de assunto sem reconhecer o vínculo, testar uma pista social na encenação antes de aumentar o peso da intimidade.

## 4. Motor e comportamento social

A [decisão automática](<../packages/engine/src/decision/candidates.ts>) monta combinações de ato, tom, assunto e alvo, calcula utilidades e sorteia entre as cinco melhores. Há obrigações de resposta, uma penalidade para repetição e regras próprias para sair. A primeira questão de calibração é identificar **em qual dessas etapas a variedade se perde**.

### O que aconteceu em 4.800 atos autônomos

Executei 40 passos sem intervenção por combinação de cena e seeds. Cada coluna abaixo representa 20 execuções e 800 atos por cena. No primeiro conjunto mantive a seed do elenco em 11. No segundo, variei também o elenco. As contagens incluem atos sem fala.

| Cena | `TELL` com elenco de seed fixa | `TELL` variando as duas seeds | Todos agiram pelo menos uma vez |
| --- | ---: | ---: | ---: |
| [04 · Mesa sem jogador](<../eval/scenes/04-mesa-sem-jogador.json>) | 244/800 (30,5%) | 263/800 (32,9%) | 40/40 execuções |
| [18 · Turno sem pressa](<../eval/scenes/18-turno-sem-pressa.json>) | 446/800 (55,8%) | 389/800 (48,6%) | 40/40 |
| [19 · Turno de navegação](<../eval/scenes/19-turno-de-navegacao.json>) | 464/800 (58,0%) | 482/800 (60,3%) | 35/40 |

O ato de contar algo predominou na ponte da nave. Mesmo assim, na cena 19 só nove transições repetiram de imediato o mesmo autor, ato, tópico e alvos nas 40 execuções. Um diálogo pode ser cansativo alternando falantes e assuntos. Também pode ser uma sequência excelente de revelações. A distribuição aponta onde ouvir as gravações. Ela não mede qualidade literária. As cenas diferem em elenco, ambiente e relações, portanto a comparação não isola o efeito de cada um.

### Mudanças propostas no motor e em seu diagnóstico

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **06 · P1 · Médio. Mostrar por que uma alternativa venceu.** A [escolha](<../packages/engine/src/decision/choice.ts>) já calcula candidatos e pesos. O [inspetor](<../apps/web/src/inspector/projection.ts>) mostra sorteios e estado, mas falta ligar a escolha às alternativas. Mostrar os principais termos da utilidade, a obrigação atendida e a segunda opção. | A explicação ocupa espaço e pode estragar o modo cego. Recalcular sob demanda exige preservar o ponto anterior. | Em replay, explicar um pedido e uma recusa com os pesos originais, sem consumir sorteios nem alterar hashes. |
| **07 · P1 · Médio. Diagnosticar repetição por intenção.** Medir a variedade das cinco melhores opções por ato, alvo e tópico. Cruzar sequências de `TELL` com avaliações de interesse. Só então testar um ajuste no peso ou na janela de [repetição](<../packages/engine/src/decision/utility.ts>). | Uma penalidade alta quebra insistência plausível, como repetir a cobrança de uma dívida. Diversificar o conjunto de candidatos muda a regra e pede ADR. | Comparar os mesmos elencos e seeds. Exigir melhora de interesse ao lado de coerência, preservando respostas devidas e personagens insistentes. |
| **08 · P1 · Pequeno. Explicar o silêncio de terceiros.** Na cena 19 faltou a participação de alguém em cinco execuções. Separar ausência de oportunidade, baixa [vontade de agir](<../packages/engine/src/turns/urge.ts>), derrota no sorteio e escolha explícita de silêncio. | Uma meta de participação igual apagaria a timidez. Instrumentar cada decisão também tem custo. | No ensaio de 40 passos, explicar cada ausência e comparar o mesmo personagem antes e depois de uma pergunta direta. |
| **09 · P1 · Médio. Calibrar o peso do corpo por contraste.** A [supressão das vontades](<../packages/engine/src/character/maslow.ts>) cresce acima de 5.000. Medir personagens equivalentes descansados, desconfortáveis e em condição crítica, inclusive sob chuva e abrigo. | Perto dos limiares, pequenas diferenças podem mudar toda a conversa. Suavizar demais enfraquece a urgência e a saída. | Comparar tempo até a saída, variedade de atos e percepção de urgência. Manter monotonicidade, controle manual e saída crítica quando houver caminho. |
| **10 · P1 · Médio. Seguir a consequência por três fatias.** Combinar pedido, recusa, relato a terceiro e reencontro. Observar [cópias](<../packages/engine/src/memory/copy.ts>), [intervalo](<../packages/engine/src/continuity/gap.ts>) e [cristalização](<../packages/engine/src/personality/crystallization.ts>) em uma campanha longa. | Testes longos são mais frágeis se fixarem toda a transcrição. Memória excessiva pode tornar uma impressão antiga permanente. | Conferir marcos de fidelidade, disposição e traço. Um incidente isolado não deve fixar a personalidade. Um padrão persistente deve passar pelos limiares especificados. |
| **11 · P2 · Grande. Representar compromissos persistentes se a rubrica pedir.** Uma resposta pendente tem prazo curto. Cumprir ou cobrar depois uma promessa é outro problema. Se jogadores cobrarem esse retorno, propor via ADR uma referência mínima ao fato, às partes e à situação do compromisso. | Adiciona estado, expiração, migração e risco de virar um sistema de missões. Uma referência mal definida inventaria obrigações. | Primeiro reproduzir falhas em cenas de dívida e promessa. Só implementar se o histórico atual for insuficiente. O motor teria de registrar cada transição, sem deduzir novos fatos do texto gerado. |

**Caminho para dar profundidade sem ampliar o mundo.** Uma sequência útil para a proposta 10 combina a carta da cena 07, uma pergunta feita à testemunha e uma conversa privada posterior. O sinal de sucesso é a diferença entre o que ela arrisca dizer, o que o destinatário sabe e o que a pessoa que contou consegue negar. A regra detalhada de escuta está em [simulação, seção 8](<architecture/simulation-model.md>).

## 5. Da intenção à fala

Há três falhas diferentes que podem produzir a mesma reclamação de que “o NPC respondeu errado”. O SOM pode ter entendido outra intenção. O motor pode ter escolhido uma consequência inadequada. O modelo pode ter encenado mal uma decisão adequada. Antes de mudar um prompt ou um peso, vale localizar a primeira divergência.

### Um caso concreto de leitura

Na [cena 03](<../eval/scenes/03-ultima-moeda.json>), o jogador cobra a devolução das moedas. A correção da última rodada dizia respeito ao tópico. O SOM apontou o acontecimento do empréstimo e o roteiro esperava a pessoa cobrada. Ato, alvo, tom e objeto coincidiam. A diferença pode ser linguisticamente razoável e ainda ter consequências mecânicas. O critério de [comparação do executor](<../scripts/eval/player.ts>) ignora a intensidade e compara os demais campos.

A [confiança da leitura](<../packages/ai/src/reading.ts>) usa o menor valor entre ato e alvo. O limiar atual é 7.000 pontos, com confirmação também quando há lacunas. A [etiqueta de confirmação](<../apps/web/src/scene/player-input/confirmation.ts>) resume ato, tom, destinatário e intensidade. Justamente o tópico que distinguiu as duas interpretações fica fora desse resumo.

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **12 · P1 · Pequeno. Mostrar os campos que mudam o sentido.** Na confirmação, exibir tópico e, quando se aplicarem, objeto, volume e versão da mentira. Usar linguagem da cena, como “pedir a Nilo a devolução das moedas em voz baixa”. | Etiquetas extensas interrompem a leitura. Mostrar apenas campos relevantes e deixar detalhes expansíveis. | Distinguir duas leituras que só diferem no tópico ou volume sem abrir o inspetor. Manter a correção pelo menu. |
| **13 · P1 · Médio. Medir erro confiante por campo.** Comparar ato, alvo, tom, tópico, objeto e volume em falas novas, com faixas de confiança. Testar em paralelo quanto custaria pedir confirmação extra para um segredo ou acusação ambígua. | Mais confirmações evitam alguns erros e tornam a conversa lenta. Alterar a política de aplicação automática exige rever a D-20. | Reportar erros aplicados, confirmações por dez falas e tempo de decisão. Manter o limiar vigente até haver evidência de ganho. |
| **14 · P1 · Médio. Tratar correção como escolha de autoria.** Hoje, uma leitura corrigida pode levar à reencenação da fala. Antes de aplicar, avisar se o texto será substituído e oferecer voltar para editar. | Manter sempre a frase original pode contradizer o ato corrigido. Uma etapa extra atrapalha o fluxo. | Ao corrigir o tom, a pessoa consegue prever o que vai aparecer na transcrição. O replay conserva a opção adotada. |

### O que o modelo de texto recebe

No ouro, **85 dos 159** pedidos simbólicos de encenação têm um único alvo e mais de um ouvinte. Em 32 desses 85 o tópico nem sequer é do tipo pessoa. O [pacote](<../packages/ai/src/staging/package.ts>) envia uma lista de ouvintes e o tema. O [esquema](<../packages/ai/src/staging/schema.ts>) guarda o destinatário individual no envelope da fala pronta, fora do pacote enviado ao modelo. Um nome no assunto pode ser suficiente para inferir a direção em alguns casos. Inferir é especialmente arriscado numa acusação a uma pessoa sobre outra.

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **15 · P1 · Médio. Distinguir destinatário, assunto e testemunhas.** Traduzir para palavras os alvos do ato, inclusive grupo ou ninguém em particular. Quando o motor marcar uma interrupção, informar que a fala entrou no meio da conversa. | Mais contexto e risco de a fala virar uma descrição mecânica. A percepção privada de uma testemunha não deve aparecer como conhecimento do autor. | Trocar só o alvo de uma fala sobre terceiro. O pacote e o vocativo devem mudar, com os mesmos ouvintes e assunto. Avaliar as oito interrupções do ouro. |
| **16 · P1 · Médio. Respeitar conhecimento parcial.** [recentInWords](<../packages/ai/src/staging/facts.ts>) já filtra falas ouvidas por inteiro. O resumo dos fatos usa uma descrição comum e acrescenta perspectiva e fidelidade. Traduzir um fragmento como pista parcial e diferenciar o que se viu do que se ouviu. Em relatos falsos, preservar a versão acreditada. | O texto pode ficar vago demais. Distinguir baixa fidelidade de informação inacessível exige uma regra explícita. | Na cena 07, conferir os pacotes de cada participante depois do segredo. A testemunha pode reagir a uma pista observada. Só quem recebeu a informação pode reproduzir seu conteúdo. |
| **17 · P1 · Médio. Descrever o contexto imediato da resposta.** Resumir o pedido ao qual a recusa responde e a versão que o falante pretende sustentar. Hoje o pacote envia o resultado e um booleano de mentira. | Mais palavras por chamada e maior risco de repetir literalmente o pedido. Uma descrição incorreta pode expor o fato real a quem acredita na versão falsa. | Fazer dois pedidos sucessivos a uma pessoa. Identificar o compromisso recusado e preservar o engano num reconto sem expor o original. |
| **18 · P1 · Médio. Dar identidade à voz.** A [ficha](<../apps/web/src/playground/CastFields.tsx>) coleta papel, pronomes e descrição. [speakerInWords](<../packages/ai/src/staging/characters.ts>) usa nome, idade, registro, arquétipo, traços e estado. Testar pronomes e uma pista curta de papel revisada pelo jogador. | Descrições livres podem trazer segredos, contradições e custo. Exigir que a pista seja pública, breve e opcional. | Com nomes ocultos, comparar o reconhecimento de quem fala, erros de referência e caricaturas em dois personagens do mesmo arquétipo. |
| **19 · P1 · Médio. Encarnar a motivação com um sinal observável.** Testar uma pista curta sobre a vontade dirigida relevante ao ato, sem valor numérico ou explicação didática. Nas cenas 09 e 11 só a premissa mudou no pacote inicial. Entre 09 e 10 mudou também o volume. | Tornar toda emoção explícita elimina subtexto. Uma vontade pode existir sem se manifestar naquele turno. | Comparar pacotes atuais e enriquecidos sobre o mesmo ato gravado. Pedir que leitores apontem a pista de saudade ou segurança e verificar se o tom decidido foi mantido. |
| **20 · P1 · Pequeno. Tornar a fala pronta específica ao resultado.** Começar por recusa firme, aceite parcial, segredo e despedida. O [catálogo atual](<../packages/ai/src/prompts/fallback-data.ts>) usa ato e tom, com vocativo opcional. | Mais combinações exigem revisão editorial. Texto específico demais inventa detalhes. | Sem chave, uma recusa firme continua distinguível de um aceite parcial. Toda variante é determinística, passa pela validação e respeita os fatos disponíveis. |

## 6. Experiência de quem joga

No Chromium, abri o site compilado com IA falsa, montei a ficha manual de Ana e Bruno e tomei a vez de Ana. A largura do documento coube nas duas janelas testadas. A distância vertical até a ação principal merece mais atenção.

| Medida no fluxo observado | 1366 × 768 | 390 × 844 |
| --- | ---: | ---: |
| Altura do playground inicial | 1.839 px | 2.267 px |
| Altura da ficha manual com dois personagens | 2.467 px | 4.137 px |
| Posição de “Revisar ficha” a partir do topo | 2.409 px | 4.079 px |
| Posição de “Sua fala” na primeira vez de Ana | 1.048 px | 1.321 px |

A ficha de duas pessoas mostrou 47 elementos visíveis entre botões e campos. Isso inclui controles opcionais. A medição descreve a página, sem estimar abandono ou dificuldade de uma pessoa. Em dois testes adicionais, uma premissa digitada e uma fala ainda não enviada ficaram vazias ao navegar para outra tela e voltar.

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **21 · P1 · Médio. Oferecer uma primeira cena jogável.** Uma entrada “Experimentar uma conversa” abriria um caso curto com elenco pronto, possibilidade de assumir alguém e um reencontro. A [tela inicial](<../apps/web/src/playground/PlaygroundPage.tsx>) hoje apresenta premissa e criação manual. | Uma demonstração roteirizada pode exagerar a qualidade. Declarar o modo usado, permitir mudar a seed e reservar outras cenas para avaliação cega. | Medir tempo até a primeira escolha e até a primeira reação. Quem chega sem chave deve conseguir jogar sem preparar elenco, laços e grade. |
| **22 · P1 · Médio. Separar a criação básica dos ajustes finos.** Começar por situação, participantes e papel do jogador. Agrupar seeds, posições, travas e detalhes por personagem, com resumo editável e alertas de aproximações do SOM. | Usuários avançados podem precisar de mais interações. Manter um atalho para abrir a ficha completa e uma lista dos campos com problemas. | Montar a mesma cena pelos dois caminhos e obter a mesma configuração. Um campo inválido abre o grupo correto e recebe foco. |
| **23 · P1 · Pequeno. Preservar rascunhos durante a navegação.** Manter premissa e ficha na sessão da interface. Vincular a fala ainda não enviada à geração, ao passo e ao personagem. Ver [navegação](<../apps/web/src/App.tsx>) e [entrada](<../apps/web/src/scene/player-input/usePlayerInput.ts>). | Texto livre fica em memória por mais tempo. Descartar no envio, na troca de sessão ou por ação explícita. Persistência em disco exigiria outra escolha. | Voltar da avaliação restaura o texto no mesmo turno. Abrir outra campanha não transfere a fala nem reenvia o pedido. |
| **24 · P1 · Médio. Aproximar a transcrição e a resposta.** No [modo de cena](<../apps/web/src/scene/ScenePage.tsx>), priorizar última fala, destinatário e compositor. Recolher mapa e ferramentas quando não forem necessários. Expandir o mapa ao escolher movimento. | Ocultar espaço demais torna distância e audição difíceis de perceber. Conservar posições e mudanças relevantes em texto curto. | Com teclado virtual aberto, a pessoa consegue reler a última fala, responder, corrigir e escolher uma célula. Conferir também em aparelho físico. |
| **25 · P1 · Médio. Separar a visão de quem joga da visão de quem assiste.** [presentationEvents](<../apps/web/src/engine/scene-view.ts>) leva cada ato para a transcrição sem a perspectiva do ouvinte. Oferecer uma leitura opcional limitada ao personagem, mantendo a visão completa para observação. | É uma escolha de produto. Ocultar falas pode fazer a simulação parecer parada. Exigir decisão sobre o grau de informação e aplicar a mesma visão ao replay e à exportação. | No caso do sussurro, o destinatário lê a frase, a testemunha recebe uma pista compatível e o observador pode consultar o todo. A troca de visão preserva o hash. |
| **26 · P1 · Pequeno. Respeitar o ritmo de leitura.** A [transcrição](<../apps/web/src/scene/SceneTranscript.tsx>) rola até o fim a cada nova entrada. Preservar a posição de quem voltou ao histórico, oferecer “novas falas” e anunciar a chegada da vez com parcimônia. | A pessoa pode deixar de perceber atividade nova. Um aviso persistente compensa sem deslocar o foco. | Em automático, ler uma fala anterior sem saltos, voltar ao fim por teclado e ouvir cada atualização relevante uma única vez. |
| **27 · P1 · Médio. Facilitar o movimento com teclado.** A [grade](<../apps/web/src/scene/SceneGrid.tsx>) oferece um botão por célula transitável na escolha de destino. Permitir navegação por setas, entrada por coordenada e descrição de terreno, saída e ocupação. | A navegação especializada exige instruções e testes de foco. Preservar clique e lista textual de posições. | Selecionar uma célula distante sem percorrer cada quadrado com Tab. Cancelar devolve o foco ao controle de origem. |
| **28 · P2 · Médio. Resumir a virada da conversa.** Ao sair de uma fatia ou ramificar, mostrar o que mudou a partir dos eventos registrados, como uma pergunta ignorada, uma saída e uma memória que persistiu. Oferecer comparação a partir do último passo comum. | Explicar demais revela estados privados e reduz a ambiguidade dramática. Reservar a explicação completa para o inspetor desbloqueado. | Uma pessoa consegue encontrar o ponto de divergência, voltar ao original e apontar uma consequência que persistiu, sem gastar com nova encenação. |

Uma boa primeira experiência permitiria sussurrar, perceber a reação de quem ficou perto e repetir a decisão em voz normal por uma ramificação. A comparação usa uma diferença compreensível para o jogador e exercita grade, escuta, memória e replay em poucos minutos.

## 7. Como medir o que importa

### Até onde as 20 cenas sustentam a conclusão

O conjunto de [roteiros](<../eval/README.md>) funciona bem como regressão determinística. Ele permite repetir condições delicadas, como uma saída por necessidade corporal. A mesma concentração de condições reduz o alcance de uma conclusão sobre uso livre.

| Medição desta revisão | Leitura para a validação |
| --- | --- |
| 20 cenas, quatro por cenário. Sete abrem com duas pessoas e 13 com três. Todas abrem com tempo limpo. | Há diversidade temática. Elencos de quatro a oito e efeito combinado de clima e distância precisam de outra amostra. |
| Todas usam `castSeed = 11`. Em 18, a seed de abertura da cena é 23. Nas outras duas é 21. Quatorze roteiros usam `FORCE_DRAW` ou `SET_DRAW_MODE`. | As comparações controladas são úteis. Seria inadequado inferir daí a frequência espontânea de cada comportamento. |
| 22 fatias, 215 passos e 169 atos resolvidos. Sete fatias têm até dois passos. Há um único `SceneEnded`. | Muitas observações são trechos. Uma nota de trecho interessante não garante que a conversa preserve o interesse até o fim. |
| Das 159 solicitações simbólicas de encenação, 66 são das cenas 17 e 18, ou 41,5%. | Uma média por fala pode ser muito sensível à nave. O peso final depende das falas exibidas e avaliadas. |
| 12 falas livres previstas em 11 cenas, com oito tipos de ato. Todas têm um nome explícito no início. | Há pouco sinal sobre ironia sem vocativo, respostas como “ele de novo?”, mudança de assunto ou destinatário implícito. |
| Só 1 dos 159 pedidos simbólicos traz `knownFacts` vazio. | A regra automática de suspeita exige essa condição e expressões de passado. Sua capacidade de sinalizar problemas neste conjunto é muito limitada. |

**São contagens de fontes diferentes.** Os 159 eventos vêm do ouro simbólico. As 140 medições de tempo pertencem à rodada real calibrada. Uma fala digitada aceita pode ser exibida sem encenação. Além disso, [o executor aceita intensidade diferente](<../scripts/eval/player.ts>), o que pode mudar os passos seguintes. Não há base para chamar a diferença entre os dois totais de falha.

### Melhorias no protocolo

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **29 · P1 · Médio. Reservar falas inéditas antes de calibrar.** Criar um conjunto separado por situação e intenção, com elipses, referências indiretas, ironia, dupla intenção e ambiguidade. Registrar antecipadamente leituras equivalentes e o que exigiria correção. | Mais trabalho de anotação e chamadas. Depois de usado para ajustar o prompt, o caso perde valor como prova inédita. | Publicar acertos e denominadores por campo em treino e conjunto reservado, além do resultado integral da D-23. Não mover a régua depois de ver as respostas. |
| **30 · P1 · Médio. Separar aceitação de interpretação correta.** O [painel](<../apps/web/src/evaluation/metrics.ts>) conta `DIRECT` e `CONFIRMED`. Em uso livre, alguém pode aceitar uma leitura ruim sem perceber. Perguntar depois de uma amostra de turnos se o personagem fez o que a pessoa queria. | Perguntar toda hora muda o comportamento e induz correção. Limitar a checagem e separar seu tempo do tempo da IA. | Distinguir intenção correta, aceitação sem revisão, correção e falha. Comparar as respostas com os modos registrados. |
| **31 · P1 · Pequeno. Publicar a cobertura da rubrica.** Manter a média por fala e mostrar média por cena com peso igual, mínimo por cenário, falas elegíveis e avaliadas, trechos concluídos e motivos de ausência. | Mais números podem confundir. Mostrar uma síntese e deixar a decomposição na exportação. | Com duas cenas de comprimentos diferentes e notas incompletas, o leitor consegue recalcular as duas médias e localizar o que falta. |
| **32 · P1 · Médio. Tratar fatos inventados como revisão de evidências.** [possibleInventedFact](<../packages/ai/src/staging/render.ts>) procura poucas expressões de passado quando não há fatos. Revisar afirmações concretas contra a perspectiva do falante. Distinguir invenção, menção incerta, mentira decidida pelo motor e erro de lembrança. | Exige leitura humana e pode haver discordância. A origem do fato deve ser consultada depois da nota cega. | Preservar a marca original e registrar a classificação revisada com a referência ao fato. Incluir um caso com uma memória válida e outra alegação sem suporte. |
| **33 · P1 · Médio. Separar rodada, original e ramificações.** O [leitor de campanhas](<../apps/web/src/evaluation/archive.ts>) soma todas as fatias escolhidas. Uma ramificação reaproveita o prefixo. Identificar rodada, origem e passo de bifurcação. | Um prefixo pode contar em duas experiências de leitura, mas foi cobrado uma vez. São necessários dois critérios de agregação. | Ao selecionar original e ramo, mostrar exposição por trajetória e custo efetivamente novo. Impedir mistura silenciosa de versões de prompt ou modelo. |
| **34 · P1 · Médio. Fazer um teste cego que consiga orientar a próxima mudança.** Seguir a rubrica do maintainer. Depois das metas, três a cinco pessoas sem contato prévio jogam ao menos três cenas cada. Variar a ordem e registrar uma evidência espontânea de humanidade e uma quebra de credibilidade. | Uma amostra pequena dá pistas qualitativas e é sensível à seleção. Um facilitador explicando o motor pode influenciar as respostas. | Contar a maioria por pessoa conforme D-23, preservar discordâncias e classificar o primeiro ponto de quebra por camada. Manter as respostas sem identificação pessoal. |

### Como decidir após a rodada

| Se o resultado for este | Investigar primeiro | O que manter fixo |
| --- | --- | --- |
| A frase parece boa, mas o personagem fez outra coisa | Leitura do SOM e confirmação, propostas 01 e 12–14 | Texto do jogador e estado anterior |
| A ação tem sentido, mas a voz parece genérica | Assunto recuperado, destinatário, identidade e gesto, propostas 04 e 15–20 | Ato resolvido e versão dos fatos |
| As falas isoladas agradam, mas a conversa não vai a lugar algum | Repetição, distribuição de turnos e obrigações, propostas 06–08 | Elenco, contexto e seeds pareadas |
| O reencontro parece igual em ambas as versões | Diferença no estado, na decisão e no pacote, nessa ordem, propostas 05 e 10 | Premissa neutra e instruções ao avaliador |
| A experiência piora no fim | Separar troca para fala pronta, espera, repetição e tamanho do registro | Mesma trajetória e configuração de custo |

## 8. Sessões, custo e desempenho

### O limite mais próximo está no arquivo

O [benchmark oficial](<../packages/engine/bench/run.ts>) mede o passo puro. Já uma partida acumula eventos, sorteios, chamadas e apresentação. A [gravação](<../packages/engine/src/session/record.ts>) copia a lista de entradas ao acrescentar um passo ou chamada. A [serialização](<../packages/engine/src/session/log.ts>) percorre a sessão inteira. O servidor faz [escrita atômica](<../apps/server/src/atomic-write.ts>) por arquivo. Esses três custos precisam ser vistos separadamente.

| Passo | Presentes depois do passo | JSONL do motor sem IA | Arquivo com falas prontas e apresentação |
| ---: | ---: | ---: | ---: |
| 200 | 4 | 14.879.273 bytes | 15.689.230 bytes |
| 400 | 3 | 23.152.253 bytes | 24.770.891 bytes |
| 600 | 2 | 31.016.086 bytes | 33.470.080 bytes |
| 604 | 2 | — | **33.577.581 bytes**, acima do limite |
| 671 | 1 | 32.832.339 bytes, fim da fatia | — |

Sem o cabeçalho de apresentação, o registro com falas prontas cruzou o limite no passo 606. O arquivo completo já o havia cruzado no 604. Os traços indicam pontos que não medi. A configuração, o elenco e o modo de encenação mudam a taxa de crescimento.

### O que significa o orçamento de 16 ms

No `npm run check` desta revisão, o benchmark teve **média de 9,05 ms e p95 de 13,63 ms**. Dos 200 passos medidos, 74 começaram com oito pessoas, um com sete, 32 com seis, 42 com cinco e 51 com quatro. Nas três medições complementares, restringindo a leitura aos 74 passos com oito presentes, a média ficou entre 10,32 e 11,95 ms e o p95 entre 17,07 e 18,99 ms.

A [estratégia de testes](<engineering/testing-strategy.md>) usa o orçamento de desenvolvimento e deixa margem mais ampla no CI. A média observada permanece abaixo de 16 ms. O p95 do recorte merece acompanhamento. Mudar a métrica que aciona a [PERF-01](<planning/prompts/PERF-01.md>) seria uma decisão separada.

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **35 · P1 · Pequeno. Manter duas séries de benchmark.** Preservar a série histórica e mostrar em paralelo quantos participantes estavam presentes, a distribuição com oito e o tamanho do histórico. Medir também tempo do worker até a tela. | Uma janela curta tem p95 ruidoso. Uma cena mantida artificialmente cheia deixa de representar saídas naturais. | Repetir na mesma máquina, documentar aquecimento, quantidade de passos, média e p95. Investigar por perfil de execução antes de trocar linguagem. |
| **36 · P2 · Médio. Remover trabalho repetido onde o perfil confirmar.** Avaliar índices por id de fato, últimos atos por autor e a janela usada por [repetitions](<../packages/engine/src/decision/utility.ts>). Testar armazenamento em blocos na sessão longa da proposta 02. | Índices ocupam memória e podem divergir do estado. Ordem de iteração e desempates alterados quebrariam a reprodutibilidade. | Reexecutar ouro, replay, ramificações e os 671 passos. Exigir igualdade de eventos, sorteios e hashes, além de ganho medido. |
| **37 · P1 · Médio. Reduzir picos ao abrir campanhas.** O [painel](<../apps/web/src/evaluation/archive.ts>) carrega campanhas e fatias com `Promise.all` e interpreta os JSONL. Limitar leituras simultâneas, agregar progressivamente e tirar processamento pesado da interface. | Pode aumentar o tempo total em campanhas pequenas. Um arquivo inválido precisa continuar sendo identificado, sem mostrar o parcial como resultado final. | Medir tempo, memória e resposta da tela ao selecionar 22 fatias e ao trocar a seleção. Comparar os totais com a leitura integral. |
| **38 · P2 · Médio. Acelerar saltos no replay sob demanda.** O [cursor](<../apps/web/src/engine/replay-cursor.ts>) avança um passo por vez, mas um salto refaz o prefixo. Avaliar pontos intermediários verificados em memória, limitados à sessão ativa. | Consome memória e aumenta a complexidade. Persistir fotografias mudaria a estratégia de replay e pediria decisão arquitetural. | Ir do fim ao meio de uma sessão longa e ramificar. Medir tempo e conferir o resultado contra replay desde o zero. |
| **39 · P1 · Médio. Distinguir custo conhecido, desconhecido e limite configurado.** O [servidor](<../apps/server/src/routes/text.ts>) verifica o gasto antes de encenar. A [contabilização](<../apps/web/src/evaluation/metrics.ts>) soma o conhecido e conta valores nulos à parte. Mostrar custo incompleto, separar premissa, SOM e encenação e explicar o alcance do limiar. | Uma reserva conservadora antecipa falas prontas. Estimativas imprecisas podem assustar ou induzir confiança excessiva. | Uma tentativa sem preço deixa o total marcado como parcial. Falha cobrada conta uma vez, cache custa zero e retomar uma fatia conserva o gasto. |
| **40 · P1 · Médio. Medir a espera percebida.** [stageLine](<../apps/web/src/scene/staging/client.ts>) encerra o cronômetro antes de [registrar no worker e atualizar a tela](<../apps/web/src/scene/useSceneRun.ts>). Separar leitura, motor, encenação, exibição e primeira reação do NPC. | Novos tempos dificultam comparar com a série antiga. O tempo que o jogador leva para confirmar ou pedir um passo deve ficar separado. | Com atrasos simulados em cada etapa, identificar a origem da demora. Publicar p50, p95, amostra e proporção de alternativas por etapa, mantendo o indicador anterior. |
| **41 · P1 · Médio. Dar progresso e recuperação à montagem da ficha.** Com oito linhas, [os lotes](<../packages/ai/src/prompts/premise.ts>) somam uma chamada de cena, quatro de personagens e dez para 28 pares. A [leitura é sequencial](<../packages/ai/src/premise/read.ts>). Mostrar etapa e permitir reaproveitar respostas validadas quando um lote falhar. | Cancelar no navegador pode não evitar custo já incorrido. Retomar exige identificar o pedido, a versão e os campos que mudaram. | Simular falha no último lote. Preservar edições, devolver controle manual e não faturar de novo lotes válidos reaproveitados. |
| **42 · P1 · Médio. Limitar a vida do cache.** A [rota de texto](<../apps/server/src/routes/text.ts>) mantém mapas por conversa e pacote no processo. O [worker](<../apps/web/src/scene/staging/worker.ts>) cria outro identificador ao abrir a encenação. Separar o saldo do conteúdo em cache, limitar tamanho e expirar conversas inativas. | Expirar cedo reduz acertos. Esquecer o saldo junto com o texto permitiria gastar outra vez. | Abrir e encerrar muitas conversas com modelos falsos. Conferir estabilização do número de entradas e manutenção do saldo ao retomar. |
| **43 · P1 · Pequeno. Explicar o caminho dos dados antes do primeiro envio.** Indicar qual modo está ativo, o que segue para o OpenRouter e o que fica na gravação local. Diferenciar a [transcrição](<../apps/web/src/sessions/markdown.ts>), o arquivo integral e o [relatório agregado](<../apps/web/src/evaluation/MetricsPanel.tsx>). | Um aviso longo distrai. Resumir no ponto de decisão e oferecer detalhes opcionais, sem reproduzir a conversa nos diagnósticos. | Antes de digitar, um usuário consegue dizer se há chamada externa. Conferir que exportar métricas continua excluindo texto, nomes e comentários. |

## 9. Engenharia e evolução

O `npm run check` passou localmente com Node 24.22.3. Rodaram **3.706 testes em 180 arquivos**, 17 testes de ponta a ponta em Chromium, lint, tipos, cobertura, licenças, benchmark, documentação e governança. A cobertura total foi de 92,69% das linhas e 85,75% dos ramos. A mutação incremental encontrou zero arquivos de produção alterados. Não houve medição nova da eficácia da suíte por mutação.

| Área no relatório LCOV desta execução | Linhas | Ramos | Leitura prática |
| --- | ---: | ---: | --- |
| `packages/engine` | 98,94% | 97,24% | Priorizar propriedades em longas trajetórias e significado das decisões. |
| `packages/ai` | 95,76% | 85,13% | Conferir contexto, interpretação e compatibilidade das respostas gravadas. |
| `apps/server` | 97,48% | 93,02% | Exercitar a recuperação entre operações, além da escrita de arquivo isolada. |
| `apps/web` | 80,25% | 67,00% | A confirmação obsoleta e a perda de rascunhos orientam os primeiros testes de regressão. |
| `scripts/eval` | 67,26% | 58,33% | Cobrir coleta e transformação dos dados que sustentam a decisão de validação. |

São recortes do arquivo `coverage/lcov.info`, sem incorporar cobertura de navegador. O [ADR 0022](<architecture/adr/0022-lean-tests-in-the-second-round.md>) define limiares para o conjunto e para o motor. Os recortes individuais de web e avaliação ajudam a priorizar testes, sem constituir reprovação de gate.

Na auditoria de governança, o `oss-doctor.sh` registrou 36 verificações positivas, nenhuma falta e três avisos. O diagnóstico apontou ausência de `commitlint` com hook alternativo instalado, Scorecard de 6,8 para a referência de 7 da ferramenta e ausência da regra remota de metadados de commit com controle local e no CI. A simulação de `oss-enforce.sh --dry-run` também indicou divergência na regra de nomes de branch. Essa leitura é um retrato da data da revisão. Nenhuma regra remota foi alterada.

| Proposta e motivo | Trade-off | Como verificar |
| --- | --- | --- |
| **44 · P1 · Médio. Priorizar regressões entre componentes.** Cobrir confirmação após edição, salvamento grande, fato fora dos 12, controle automático e manual e autoria na rubrica. Confrontar os 19 itens marcados A no [backlog](<engineering/test-backlog.md>) com os testes já existentes. | Uma matriz completa de combinações tornaria o CI lento. Escolher um exemplo mínimo por falha e propriedades das invariantes críticas. | Cada correção começa com um teste que falha antes. Separar itens já cobertos dos ainda pendentes e manter D-32 até a decisão pós-EVAL-03. |
| **45 · P1 · Médio. Atualizar as gravações de contrato por geração.** Os dez arquivos de [respostas gravadas](<../packages/ai/test/recordings/>) identificam o SOM anterior no pedido. O [adaptador atual](<../packages/ai/src/openrouter/decisions.test.ts>) já testa a rota e os nomes das perguntas. Acrescentar casos sanitizados representativos da D-35 e da encenação. | Capturas reais custam e envelhecem. Manter um conjunto pequeno, com origem e versão, sem credenciais nem conteúdo pessoal. | CI offline interpreta os dois formatos, confiança opcional, chaves traduzidas, recusas e uso faturado. Chamadas ao vivo continuam manuais. |
| **46 · P1 · Médio. Extrair o código comum da avaliação e do site.** O [executor do jogador](<../scripts/eval/player.ts>) e a [encenação de avaliação](<../scripts/eval/text.ts>) importam arquivos internos de `apps/web`. Manter uma implementação compartilhada para projeção, aplicação, encenação e métricas, com interfaces pequenas. | Uma extração prematura cria uma camada adicional. Começar por funções puras e manter transporte, DOM e relógio fora do motor. | Mover a interface de uma página sem alterar o executor. Com IA falsa, comparar rótulos, telemetria e hashes dos dois percursos. |
| **47 · P2 · Médio. Delimitar a API de integração.** O [ponto de entrada do motor](<../packages/engine/src/index.ts>) reexporta muitos módulos. Documentar o subconjunto estável para criar, avançar, continuar, reproduzir e ramificar uma sessão. | Prometer estabilidade reduz liberdade de refatoração. Aguardar um consumidor de exemplo antes de congelar a API inteira. | Uma pequena integração de referência executa duas fatias sem React, servidor ou chamadas de IA, usando apenas a superfície documentada. |
| **48 · P1 · Médio. Distinguir replay verificado de apresentação recuperada.** O [replay](<../packages/engine/src/session/replay.ts>) verifica versões e hashes de estado. A [apresentação](<../apps/web/src/engine/session-presentation.ts>) também lê falas armazenadas. Exibir separadamente falha de simulação, lacuna de apresentação e versão incompatível. | Verificar cada evento reconstruído aumenta tempo. Evoluir o formato exige conservar leitores ou oferecer migração explícita. | Uma sessão antiga recebe diagnóstico útil, o original é preservado e uma fala ausente é sinalizada sem gerar texto pago. Mudanças em notas continuam fora do hash do motor. |
| **49 · P1 · Médio. Detectar salvamentos concorrentes ou parciais.** A [fila do servidor](<../apps/server/src/session-store.ts>) protege cada arquivo. O [cliente](<../apps/web/src/sessions/api.ts>) pode escrever campanha e fatia em requisições distintas. Propor revisão esperada por gravação e retomada da operação incompleta. | Exige lidar com conflito e recuperação. Em uso individual com uma aba, o ganho é menor. | Simular duas abas editando notas e falha entre as duas escritas. Avisar sobre a divergência e oferecer preservar ambas as versões. |
| **50 · P2 · Pequeno. Medir o ganho de carregar ferramentas sob demanda.** O build avisou sobre tamanho. O JavaScript principal ficou em 609.085 bytes e o worker em 310.340, minificados em disco. [App](<../apps/web/src/App.tsx>) importa todas as páginas. Testar separar avaliação, sessões e inspetor. | No uso local pode haver pouco ganho. O primeiro acesso a uma ferramenta pode ficar mais lento. | Comparar tempo de abertura até a primeira interação e tempo de abrir o inspetor em máquina modesta. Adotar só se o ganho justificar mais arquivos. |
| **51 · P1 · Pequeno. Dar uma fonte única ao estado atual.** [Produto, seção 5](<product.md>) ainda lista os modelos anteriores. O [índice de documentação](<README.md>) anuncia CORE-01 e SRV-01 como próximas tarefas. Apontar para a configuração, D-35 e ROADMAP e datar as páginas históricas. | Menos repetição exige um clique adicional. Preservar os resultados e decisões originais para entender por que houve troca. | Uma pessoa nova encontra em dois passos os modelos ativos, a tarefa pendente e o relatório correto. |
| **52 · P2 · Pequeno. Alinhar as regras de contribuição.** O [CI](<../.github/workflows/ci.yml>) e a [regra de commits](<../.github/rulesets/regras-commits.json>) incluem `chore` e não listam `hotfix` ou `release` como tipos de commit. O [contrato](<../AGENTS.md>) lista tipos de branch. Explicitar as duas listas e testar exemplos aceitos e rejeitados. | Branches e commits podem legitimamente ter vocabulários diferentes. Mudar regras remotas sem necessidade pode interromper automações. | Conferir títulos, hooks e CI com a mesma matriz de exemplos e documentar exceções de automação. |

## 10. Ordem de execução

A sequência abaixo preserva a medição anterior e separa correção de software, experimento e mudança de regra. As propostas são independentes do estado oficial das tarefas no ROADMAP.

| Etapa | Trabalho e dependências | Sinal para avançar |
| --- | --- | --- |
| **Agora, preservar a referência** | Manter as 22 fatias da D-35 identificadas e colher a rubrica existente sem exibir a origem da fala. Registrar versão, escopo e cobertura. Usar 03, 31 e 33 para interpretar os resultados. | Saber quantas falas foram vistas, de quem eram, o que foi avaliado e quais cenas continuam pendentes. |
| **Primeiras correções** | Abrir trabalhos separados para 01 e 02. Resolver primeiro a confirmação obsoleta e a recuperação da gravação. Usar 23 e 44 para impedir regressão. | Escolha, texto e estado recuperáveis em edição, navegação e sessão longa. |
| **Primeira experiência de qualidade** | Aplicar 04 e testar 15 em separado. Comparar os mesmos atos com os pacotes antigo e novo. Observar as cenas 03, 07, 17 e 18. | Zero omissões nos oito casos identificados, preservação da perspectiva e melhora observável na rubrica. Custo e tempo continuam dentro das metas. |
| **Decidir a direção de produto** | Executar 05, 29, 30, 32 e 34. Se o problema estiver na voz, testar 18 ou 19. Se estiver na decisão, usar 06 antes de 07 a 10. | A evidência distingue falha de leitura, falha de decisão e falha de expressão. Seguir os critérios oficiais para declarar validação. |
| **Expandir com evidência** | Priorizar 21, 22 e 24 a 28 conforme a dificuldade observada. Usar 35 a 43 e 45 a 52 conforme volume, custo, incompatibilidades e manutenção. | A primeira conversa fica mais fácil e a segunda demonstra consequências sem piorar a rubrica. |

### Experimento mínimo para a próxima rodada

1. **Congelar a comparação.** Anotar versão do motor, presets, prompts, modelos solicitado e resolvido, seeds, roteiro, condição de gasto e identificação da rodada. Separar exemplos de calibração dos inéditos.
2. **Reaproveitar as gravações.** Avaliar primeiro a referência salva. Para comparar apenas a encenação, conservar os mesmos atos, fatos e falas anteriores. Alterar uma variável por comparação. Registrar separadamente as novas chamadas e o custo.
3. **Testar a experiência completa.** Deixar o motor agir nos reencontros e incluir perguntas espontâneas. Coletar naturalidade, impressão de pessoa, coerência, fatos, interesse e consequência antes de abrir o inspetor.
4. **Ler os desacordos.** Em cada caso ruim, guardar localmente o passo, a intenção esperada, a leitura, o ato, a informação disponível ao autor e a primeira divergência. Publicar apenas agregados e exemplos fictícios revisados.
5. **Tomar a decisão.** Se as metas do pacote B forem alcançadas, realizar o teste cego externo previsto na D-23. Se uma meta falhar, escolher a menor mudança que ataca a causa e repetir. Se tudo passar, registrar a decisão e reavaliar os gates temporários da D-32 com o maintainer.

### O que eu adiaria

| Alternativa | Benefício possível | Custo e condição para voltar ao assunto |
| --- | --- | --- |
| Portar o motor para WebAssembly agora | Mais margem de CPU no trecho crítico | Acrescenta outra ferramenta e exige equivalência de replay. Reabrir quando o orçamento de desenvolvimento for excedido consistentemente e houver perfil do trecho caro. |
| Trocar novamente os dois modelos | Outra combinação de qualidade, latência e custo | Confunde o efeito da troca com o do contexto e do prompt. Reconsiderar um papel por vez se os problemas persistirem em casos inéditos com pacotes corretos. |
| Aumentar indiscriminadamente a memória enviada | Mais chance de incluir detalhes antigos | Contexto e custo crescem e aumenta a quantidade de informações concorrentes. Testar primeiro a recuperação dirigida da proposta 04. |
| Criar mais eixos e catálogos para todo cenário | Representar intenções hoje aproximadas | Mais combinações exigem calibração e testes. Voltar a isso quando correções recorrentes apontarem a mesma lacuna de expressão. |
| Retomar mundo contínuo, combate, economia ou IA local | Novas experiências e possibilidades de distribuição | São itens fora do [produto atual](<product.md>). Mudariam a pergunta que a EVAL-03 tenta responder e exigem nova decisão do maintainer. |

## 11. Método e limites

Foram cruzados a memória local CoALA, [produto](<product.md>), [decisões](<planning/decisions.md>), [ADRs](<architecture/adr/README.md>), [diário](<planning/build-log.md>), [estudos históricos](<studies/README.md>), especificações, implementação dos quatro pacotes, roteiros, testes, ferramentas e fluxos de CI. Para resolver divergências de estado, considerei a decisão vigente, a configuração executável e a medição datada. O texto é uma análise técnica e de produto, sem alterar as regras vigentes.

### Como conferir as medições

| Ensaio | Procedimento reproduzível |
| --- | --- |
| Qualidade local | Windows, Node 24.22.3, dependências já disponíveis. Executar `npm run check`. Para reproduzir os recortes de cobertura, somar `LH` e `LF`, `BRH` e `BRF` por prefixo de `SF` no LCOV. Dividir os totais cobertos pelos respectivos totais instrumentados. |
| Ouro e encenação | `npm run eval:fake` verifica o conjunto. Contar as entradas por `kind` em [eval/golden](<../eval/golden/>), separando cena e fatia. Para as oito omissões, executar [runScene](<../scripts/eval/run.ts>) com `scriptedRead`. Em cada `RenderRequested` com `topic.fact`, comparar o id com `knownFacts` e com as cópias do autor antes do ato. Conferir o tema em `SceneStaging.request`. |
| Pacotes comparados | Preparar a apresentação com [fixturePresentation](<../scripts/eval/scenes.ts>) e o lugar da fatia. Comparar os campos do pacote da segunda fatia de 05/06 e do primeiro ato de 09/10/11. Não comparar o envelope com identificador aleatório da conversa. |
| Reencontro autônomo | Em cópias em memória de 05/06, manter a primeira fatia. Usar “Reencontro na cozinha.” nas duas premissas, `next.setup.player = null`, nenhuma entrada e 12 passos automáticos na segunda fatia. Usar `next.sceneSeed` de 1 a 50 em pares. Comparar os eventos `ActResolved` por ordem, nos cinco campos da seção 3. |
| Variedade automática | Usar o `setup` de 04, 18 e 19. Para cada `sceneSeed` de 1 a 20, executar `createScene` e 40 chamadas a `step` sem entrada. Primeiro fixar `castSeed = 11` e depois usar `castSeed = 100 + sceneSeed`. São 120 execuções, sem encerramento antecipado. Comparar repetições apenas dentro de cada execução. |
| Passo com oito presentes | Usar [standardSetup](<../packages/engine/bench/run.ts>), aquecer 50 passos com seed 1 e medir três sequências de 200 com seed 202, reiniciando a cena entre elas. Cronometrar externamente só `step`. Agrupar pela quantidade presente **antes** do passo. P95 pela posição `⌈0,95 × n⌉`. |
| Tamanho da sessão | Partir de `startSession` com `standardSetup(202)` e chamar `advanceSession` sem entrada. Medir bytes UTF-8 de `serializeSessionLog`. Repetir com premissa vazia, identidade do elenco padrão, `SceneStaging` e `readyText` com motivo `MISSING_KEY`, latência zero. Registrar cada apresentação e medir [archived](<../apps/web/src/engine/session-operations.ts>) com `presentationAt`. Comparar com o limite de 32 MiB. |
| Navegação e confirmação | No site compilado com `AI_MODE=fake` e armazenamento isolado, repetir [o preparo de Ana e Bruno](<../apps/web/e2e/scene.spec.ts>) nas duas dimensões da seção 6. Medir a posição em pixels CSS a partir do topo do documento. Enviar “Como vai?”, editar antes de confirmar e conferir a transcrição. Repetir com rascunhos sem envio e troca de tela. |

**Limites.** As simulações extras foram executadas localmente, em memória, sem regravar o ouro, alterar sessões pessoais ou fazer chamadas pagas. A comparação de tamanho mede o arquivo serializado diante do limite configurado. A resposta HTTP acima do limite tem [teste próprio](<../apps/server/src/session-routes.test.ts>). O ensaio de tamanho não tentou gravar uma campanha real. Os tempos variam por máquina. As janelas Chromium não substituem aparelhos físicos nem testes com tecnologias assistivas. Nenhum ensaio desta revisão atribuiu notas humanas, validou o produto ou promoveu uma hipótese a decisão.
