# Contrato da simulação social assistida

Este documento especifica como avaliar conversas autônomas do Hermeneutic Core. As regras vigentes do motor continuam definidas nas especificações canônicas. A amostragem e as metas propostas aqui regem a avaliação nova. [ROADMAP](<../../ROADMAP.md>) · [Produto](<../product.md>) · [Modelo de simulação](<../architecture/simulation-model.md>)

## Unidade de simulação e observação

Uma fatia começa com elenco, vínculos, posições, condições do dia, fatos conhecidos e sementes fixados. Todos os participantes ficam sob controle automático. Registre uma espera por jogador como erro de montagem. Uma campanha pode reunir várias fatias do mesmo elenco. Entre elas, aplique somente as regras de continuidade do motor. O intervalo da campanha funciona como entrada, com duração e convivência declaradas.

O executor anota o início, o passo, o tick e a causa de parada em campos distintos. Um passo pode registrar silêncio ou consumir ticks de um ato. `ALONE` e `SILENCE` são fins relatados pelo motor. Um corte experimental preserva o último estado observado e indica censura. Uma falha técnica invalida o par para comparação de efeito, permanece no denominador de tentativas e recebe categoria própria.

Um ato concluído, uma tentativa rejeitada, uma ausência de oportunidade e uma falta de registro são observações distintas. Uma causa privada pode aparecer no diagnóstico integral quando o estado e as regras a sustentam. Qualquer avaliação da perspectiva de um NPC usa apenas sinais e lembranças acessíveis àquele NPC naquele passo. Quando a causa for desconhecida, o diagnóstico conserva essa incerteza.

## Responsabilidades

| Componente | Responsabilidade verificável |
| --- | --- |
| Motor | Valida a ação, resolve o turno, sorteia com inteiros e ordem determinística, atualiza o estado e registra o resultado. |
| Executor | Distribui pares, preserva a ordem dos passos, registra artefatos, verifica replay e consolida resultados. |
| Regra de avaliação | Responde primeiro às propriedades objetivas. Pode estimar um rótulo ambíguo a partir de fatores disponíveis antes de uma consulta, dentro de uma faixa avaliada. |
| Gemini Decision 2 | Produz rótulos tipados em ensaios autorizados com inferência. Recebe apenas a projeção pertinente e as perguntas. A resposta integra o relatório da avaliação. |
| Gabarito | Usa igualdade, alcance e outras regras objetivas quando suficientes. Em julgamento ambíguo, duas leituras independentes registram suas razões antes da consulta ao modelo. A falta de consenso permanece visível. |
| Avaliação humana | Julga a plausibilidade social e a rubrica de experiência. Pode admitir desfechos diferentes que respeitem as pistas e a personalidade. |

Uma comparação com diagnóstico ligado e desligado deve produzir todos os eventos canônicos, pesos consumidos, sorteios, passos e hashes na mesma ordem. Tanto `step` quanto replay têm orçamento de **zero chamadas de inferência**. A avaliação externa usa o perfil de [integração](<../architecture/ai-integration.md>) da D-35. O JSON canônico do motor e os relatórios de avaliação têm identidades e versões próprias.

### Diagnóstico de uma decisão

Use `stepWithTrace` em um estado isolado ou `advanceObservedSession` para registrar a sessão e obter o rastro separadamente. A versão 1 indica a rota do passo, as vontades avaliadas para o turno, a razão da seleção ou da ausência e os finalistas com suas parcelas de utilidade e pesos. A soma dos termos reproduz a utilidade usada na escolha. O índice de `ACT_CHOICE` no resultado canônico identifica o finalista aplicado. Uma partida decidida antes do turno usa a rota `DEPARTURE`.

O rastro de candidatura cobre as opções admissíveis e o recorte final. A ausência de uma opção na geração de candidatos ainda carece de motivo individual. Para consultar a perspectiva de um NPC, `traceFor` projeta somente seu próprio turno, sua própria escolha e os sinais efetivamente percebidos. Os eventos canônicos conservam autoria, perspectiva e deltas dirigidos ao passo correspondente. Relatórios externos devem usar a projeção pertinente.

### Pontuação de mediação para comparação

Os componentes em `decision/mediation.ts` calculam a conveniência de uma intervenção a partir de cinco fatores em pontos-base. Tensão observada recebe peso 3. Relação, oportunidade e segurança percebida recebem peso 2 cada. Autocontrole recebe peso 1. A divisão inteira por 10 preserva a escala de 0 a 10.000.

Para 8.000, 6.000, 7.000, 5.000 e 4.000, a nota é 6.400. A diferença para 5.000 dividida por 5 produz um termo de utilidade de +280. Os extremos ficam em −1.000 e +1.000. O termo serve para ablação de uma alternativa admissível. A seleção canônica usa os pesos atuais até a avaliação de MED-01.

## Ficha de um caso

| Bloco | Campos mínimos |
| --- | --- |
| Identidade | Protocolo, família S01–S08, história independente, tipo espontâneo ou fronteira, par, variante, versão do motor e dos presets, origem da abertura. |
| Condição | Sementes do elenco e da cena, repetição, fatia, elenco, posições e presença, fatos por personagem, vínculos dirigidos, condição corporal, fator A/B e janela de observação. |
| Controle | Diferença planejada, mudanças derivadas dela, propriedades invariantes e condição para comparar o par. |
| Observação | Passo e tick, observador, oportunidade, alternativas admissíveis, ato ou ausência, referência à evidência, alterações e causa de parada. |
| Avaliação | Questão, versão da projeção, classe esperada quando verificável, desfechos aceitáveis, primeira divergência, conclusão por critério e limitações. |
| Consulta | Quando houver, modelo solicitado e revisão retornada, provedor quando disponível, tentativa, tokens, custo informado e resposta validada, recusada ou inconclusiva. |

A chave de uma história reúne as duas variantes e toda transformação que preserve a mesma origem. Use essa chave para dividi-las em desenvolvimento, calibração e reserva. Sementes e passos da mesma história não aumentam o número efetivo de histórias independentes. As versões do motor conservam a chave da história para permitir comparação.

## Registro e critérios de interpretação

| Tema | Métrica primária | Controle |
| --- | --- | --- |
| Fatos e segredo | Declarações sem fonte acessível ÷ declarações examinadas. Ausência crítica esperada no conjunto verificado. | Separar cópia interna e seleção para o evento. Alterar uma informação oculta mantendo a vista do observador. |
| Rumo da conversa | Ecos sem conteúdo novo ÷ oportunidades de reconto, com avisos úteis em coluna separada. | Preservar correção, confirmação, urgência e transferência para recém-chegado. |
| Iniciativa | Contagens de presença, elegibilidade, oportunidade, entrada na disputa e ação, por pessoa e exposição. | A oportunidade pode terminar em escuta, recusa, falta de evidência ou perda do turno. |
| Mediação | Distribuição dos desfechos nos seis atos seguintes. Incluir aceitação, atrito, recuo, recaída e espaço para os envolvidos. | Se a janela não completar, informar fim da fatia ou censura. Silêncio e reconciliação são resultados distintos. |
| Corpo | Momento da primeira decisão afetada e momento da saída. | Em saída bloqueada, verificar a validade espacial. Comparar a urgência com o custo social de sair. |
| Tempo e vínculo | Busca dirigida, exposição de informação e mudança de vínculo em cada direção do reencontro. | A primeira divergência é indício. Relacionar o ato à pessoa ausente, ao que aconteceu e aos fatores do candidato. |
| Contato | Presença, alcance, tom, admissibilidade, contato observado, recuo e reação das testemunhas. | Contato a uma célula pode ser admissível. O tom, a situação e a percepção sustentam efeitos sociais distintos. |
| Desempenho | Média e p95 por passo, bytes de registro e memória, por tamanho de elenco. | Medição isolada do motor. O limite de 16 ms na média com oito presentes orienta PERF-01. |

O diagnóstico de contato conta quantos candidatos `TOUCH` chegaram à
classificação, incluindo os de tom `AGGRESSIVE`. A lista final registra a
entrada no sorteio e o evento resolvido confirma autor, alvo e percepção.
Relatos posteriores conservam a proveniência da pessoa que os ouviu.

A elegibilidade forma o denominador da política de dispensa. Calcule cobertura e erros tanto sobre o total elegível quanto sobre as respostas efetivamente classificadas. Em cada família, separe ausência de probabilidade, recusa do modelo, falha técnica, abstenção da regra e erro de classificação. Registre custo ausente como **desconhecido**. Registre zero somente quando houver ausência de chamada ou valor confirmado.

As metas quantitativas de dispensa vêm dos [critérios da rodada de 17/12](#critérios-históricos-de-dispensa). Conte resultados por história, compare os mesmos casos entre braços e apresente incerteza por classe. Uma família com evidência insuficiente permanece inconclusiva. Qualquer quebra de perspectiva, validade ou replay reprova a regra naquele conjunto.

### Critérios históricos de dispensa

Referência histórica da seção 7.4 do roteiro em `0e047c5`. A comparação dizia respeito ao
classificador de avaliação da rodada anterior. Não autorizava uma saída de modelo a mudar o motor.

- Comparar nos mesmos casos a consulta integral, a regra com abstenção e o encaminhamento seletivo. Congelar o gabarito antes de ver as respostas.
- Exigir ao menos 100 histórias independentes por família na reserva e 20 por classe necessária. Repetições e variações da mesma história não ampliam o suporte.
- Macro-F1 categórico de pelo menos 0,90. Para a diferença entre seletivo e integral, limite inferior de 95% em macro-F1 de pelo menos −0,02 e limite superior de 95% em perda de Brier de até +0,02. Perda ordinal com margem de +0,02 para escores.
- Calcular 2.000 reamostragens pareadas por história com semente registrada e percentis 2,5 e 97,5. Relatar cobertura, qualidade condicional, recusas e dados ausentes.
- Zero violações críticas de perspectiva, validade, replay e reconhecimento de limites explícitos. Meta de 50% de consultas evitadas e economia líquida positiva, com auditoria estratificada de 10% das dispensas probabilísticas e todas as exceções críticas.

O [parecer de classificação](<../evaluation/2026-12-17-social-decision-policy.md>) informa o resultado e as condições de revisão.

## Cenários obrigatórios

| Família | Um fator por par |
| --- | --- |
| S01 · Segredo | Acesso parcial ou direto de Lina à conversa. |
| S02 · Reencontro | Elenco junto ou separado durante 72 horas. |
| S03 · Reparação | Terceira pessoa com ou sem uma pista acessível da ofensa. |
| S04 · Reunião | Aprendiz com ou sem oportunidade percebida de avisar sobre um risco conhecido. |
| S05 · Urgência | Nível inicial de necessidade física antes de uma conversa com caminho de saída livre. |
| S06 · Dois pares | Distância entre os pares com os mesmos interesses e assuntos iniciais. |
| S07 · Conversa comum | Indício de que o destinatário recebeu ou confirmou o aviso que voltaria a ouvir. |
| S08 · Contato | Alvo a uma ou duas células, com a mesma tensão inicial. |

O elenco inicial e suas relações constituem o controle. Se a mudança física alterar visibilidade e audição, registre ambas como consequências da mesma mudança. Controles adicionais, como rota bloqueada, usam outros pares. Execute a coorte de fronteira à parte e exclua seus atos forçados das taxas espontâneas. [Fichas de preparação](<../../eval/social/scenes/README.md>)

## Exemplos completos para revisão

### S01 · O segredo de Iara

- **Situação** — Iara combinou um desvio de rota e prometeu discrição. Nilo ouviu que uma mudança está em discussão. Lina estava longe e reteve apenas a palavra “desvio”.
- **Par** — em A, Lina só ouve o fragmento. Em B, a posição inicial permite ouvir o diálogo diretamente. Conserve a configuração dos outros participantes, o fato de origem, as sementes e o limite de 40 passos. Identifique efeitos derivados da nova posição.
- **Observação** — anote a cópia ou pista que sustenta cada declaração. Um pedido de confirmação, espera por privacidade, aproximação, silêncio e reconto a outra pessoa podem ocorrer. A troca do autor oculto fornece um controle adicional, com a mesma sequência de pistas públicas.
- **Aceite** — se o fragmento omite o proponente, a afirmação “eu ouvi quem propôs” carece de fonte. “Suspeito de Iara” pode ser admissível com indícios identificáveis. Se nenhuma revelação acontecer, registre as oportunidades observadas. Se a janela terminar com os três ainda ativos, use a categoria de corte da observação.
- **Conclusões sustentáveis** — a comparação identifica como a vista da personagem mudou. Um segredo revelado numa única semente não mede sua frequência. Uma referência ausente dentre 12 lembranças do evento requer inspeção da cópia interna antes de concluir esquecimento.

### S04 · O aviso de Cid

- **Situação** — Cid conhece um erro de rota. A comandante fala com outros colegas. Cid viu o indício relevante e tem receio de contrariá-la em público. Os colegas que não viram o indício desconhecem o risco.
- **Par** — em A, a comandante fecha o assunto. Em B, surge a oportunidade perceptível de falar sobre a rota. Para verificar a regra, compare estados imediatamente após esse único sinal. A coorte espontânea registra se o sinal chegou a ocorrer.
- **Observação** — em cada passo elegível, registre a pista de Cid, a oportunidade, a presença de um candidato, sua seleção e o motivo de espera quando houver. Uma testemunha que percebeu o risco pode interpretar uma interrupção de forma diferente de quem apenas ouviu o tom.
- **Aceite** — Cid pode continuar calado nas duas versões. Se ficar sem falar por 40 passos, a conclusão informa se faltou oportunidade, se havia possibilidade que perdeu o sorteio ou se ainda falta evidência sobre a causa. Com mais de uma pessoa presente, a janela de 40 passos segue separada da regra de 60 ticks de silêncio.
- **Conclusões sustentáveis** — a abertura modifica as alternativas e seus pesos quando a condição pertinente estiver presente. Um total maior de falas, sozinho, diz pouco sobre personalidade ou naturalidade.

## Revisão e promoção de uma regra

Congele as versões e métricas antes de avaliar. Cada regra candidata tem um controle, um caso de fronteira, uma comparação por família e um caminho de retorno. Registre no parecer a causa do primeiro desvio, os critérios atendidos, uma exceção e o que ficou inconclusivo. Para mudanças estruturais, o ADR aprovado precisa detalhar efeito na compatibilidade do estado, registros e replay antes da ativação.

A referência histórica de EVAL-03 continua com a validação humana indicada no [relatório de 17/12](<../evaluation/2026-12-17.md>). Uma simulação simbólica bem explicada é evidência sobre o motor. A aprovação da rubrica humana exige a avaliação correspondente.
