# AI Fantasy — uma vila por 50 anos

> **Decisões da vila de 18/12.** Consulte [D-44 a D-47](<decisions.md#motor-nativo-em-rust-e-gpu>) para a nova plataforma e a delimitação entre motor e aplicação.

**18 de dezembro de 2026** · Hermeneutic Core · [Roteiro de entrega](<../../ROADMAP.md>) · [Pesquisa incorporada](<research-findings.md>) · [ADR 0033](<../architecture/adr/0033-village-and-world.md>)

Este caderno reúne as escolhas da conversa com o maintainer. As decisões 01 a 20 definem a direção. As análises, os experimentos e a ordem sugerida para desenvolvê-la são propostas. Os números de desempenho se referem à revisão `0e047c5`.

## A primeira entrega

A primeira entrega do Hermeneutic Core vai acompanhar a vida de cada morador e permitir que se investigue como decisões pessoais transformam uma comunidade.

- **100 a 300** habitantes na vila.
- **50 anos** de tempo simulado.
- **20** decisões de produto.

> No ano 32, Lia vendeu o moinho que jurou guardar para os filhos. Quem fez a oferta, o que ela temia perder e por que o irmão ainda a culpa?

### Um exemplo de uso

Uma única venda pode reunir uma dívida, o desejo de manter a família na mesma casa e um irmão que desconhece o acordo. O motor precisa explicar a transferência do bem e as diferentes versões do episódio. A narrativa pode vir anos depois.

### Minha recomendação

Preservar o motor de encontros e construir o calendário da vila ao redor dele. Começar com uma família, uma obrigação e uma escolha que tenha consequências meses depois. Avançar até a vila completa quando for possível recuperar essas causas sem recorrer a um narrador.

### O que foi decidido

A vila é a primeira grande entrega. A família é uma etapa proposta para desenvolvê-la. O produto atual é um simulador de conversas. Este relatório registra a nova direção e a análise do código. A implementação continua em aberto.

## Do indivíduo ao mundo

Síntese das dez primeiras escolhas. As respostas sobre o papel da IA foram refinadas durante a conversa. Aqui vale a definição final.

| Tema | Direção escolhida |
| --- | --- |
| 01 · Finalidade | Simular pessoas e sociedades com regras e probabilidades. A mesma história poderá alimentar NPCs, jogos, mods, livros e mundos de fantasia. |
| 02 · Autoridade | O motor determina atos, interpretações pessoais e consequências. O Decision 2 e a LLM só participam da apresentação posterior. A evolução da vila independe de ambos. |
| 03 · Escalas | Na localidade observada, simular cada habitante. Usar menos detalhe no estado ou país e estatísticas populacionais no planeta. Casas, trabalho e lazer podem ser destinos sem trajetos no mapa. |
| 04 · Fora de foco · B | Ao sair de uma cidade, continuar calculando resultados agregados. Atribuir os acontecimentos individuais pendentes quando o foco voltar, respeitando o que já ficou estabelecido. |
| 05 · Reconstrução · C | Recompor o histórico completo do intervalo, incluindo cotidiano, interações e emoções. O resultado final limita quais passados são possíveis. |
| 06 · Aprendizado · C | Treinar antes do uso, colher novas experiências e validar versões periodicamente. Fixar as versões por campanha. Aprender com cidades para representar regiões, depois com regiões para representar o mundo. |
| 07 · Calibração | Comparar com dados da história humana. Considerar riqueza, produção, poder, coerção, guerras e escravidão ao estudar diferentes sociedades e seus efeitos sobre as pessoas. |
| 08 · Plausibilidade · C | Comparar muitas trajetórias com padrões históricos. Permitir cronologias e desfechos diferentes. Uma tecnologia pode transformar o trabalho, as relações e as instituições. |
| 09 · Instituições | Modelar quem manda, quem obedece, quem herda e quem pode contestar. O Decision 2 pode identificar uma monarquia a partir desses fatos. A classificação pertence ao relato. |
| 10 · Narrativa · C | Interpretar sob demanda e guardar a interpretação para reutilização. A LLM escreve histórias e diálogos com os fatos e a perspectiva permitida. O texto mantém o passado intacto. |

### Como ler as escolhas

Os números acompanham a conversa. Os itens sem letra resumem respostas abertas ou reformulações. Os conceitos de um mundo de fantasia também precisam de regras concretas para produzir consequências.

## A vida de cada morador

As escolhas 11 a 20 definem o comportamento desejado. A vila vai exigir regras para transformar intenções em ações e para que os resultados alterem escolhas futuras.

| Tema | Direção escolhida |
| --- | --- |
| 11 · Conversa · C | Guardar conteúdo, propósito, expectativas, omissões e a leitura de cada pessoa. Um diálogo precisa poder acontecer inteiro antes que alguém peça suas palavras. |
| 12 · Teoria da mente · C | Permitir que alguém faça suposições sobre o que o outro pensa. Variar a profundidade conforme aptidão, experiência, estado emocional e familiaridade, com custo limitado. |
| 13 · Reflexão · C | Lembranças, preocupações e desejos podem voltar espontaneamente. Alguém sozinho pode se arrepender, planejar ou se convencer de uma hipótese equivocada. |
| 14 · Antecipação · C | Imaginar sequências de acontecimentos e reações possíveis a partir do que a pessoa acredita saber. Um plano coerente pode falhar por partir de uma crença falsa. |
| 15 · Planos e risco · C | Combinar ações, aprender com outras pessoas e transmitir conhecimento. Inteligência e experiência afetam expectativas. Coragem, estresse, urgência e valor atribuído a pessoas e coisas alteram as escolhas. |
| 16 · Princípios · C | Convicções profundas resistem à maioria das tentações. Uma situação excepcional pode levar à ruptura, com culpa, reparação e possíveis mudanças duradouras. |
| 17 · Desejos · C | Combinar predisposições com infância, educação, cultura e vivências. Moradia, posses, lazer, reconhecimento, vocação e sonhos podem se tornar objetivos de longa duração. |
| 18 · Corpo · B | Simular alimentação, higiene, doenças, lesões, fertilidade, gravidez, hereditariedade, incapacidades, hábitos, envelhecimento e morte por sistemas. A fisiologia de cada órgão fica fora deste nível. |
| 19 · Economia · C | Produção, troca, preços, trabalho, empresas, impostos, dívidas e heranças. Distinguir propriedade, posse, uso e afeto. Individualizar bens relevantes e agrupar recursos comuns por quantidade. |
| 20 · Entrega · B | Uma vila de 100 a 300 habitantes por 50 anos. Acompanhar famílias, trabalho, cultura, economia, conflitos e gerações. Comparar duas vilas diante de uma inovação é um experimento sugerido. |

### Ponto de atenção

Cada morador merece uma história própria. A frequência de cálculo pode acompanhar o que acontece com ele, preservando seus compromissos, seus riscos e suas oportunidades.

## O que já funciona

Na revisão 0e047c5, o Hermeneutic Core 0.12.0 resolve conversas locais. A maior vantagem para a vila é conseguir explicar por que duas pessoas saem da mesma cena com crenças diferentes.

- **8** personagens por elenco, no máximo.
- **15** vontades com pesos individuais.
- **800** execuções da versão integrada sem inferência.

### Uma capacidade que vale preservar

Um teste dá a dois ouvintes a mesma acusação falsa. Apenas um escuta a retratação. Três dias depois, cada um ainda responsabiliza uma pessoa diferente. A mesma lógica pode explicar por que um morador nega crédito a alguém que o restante da vila considera confiável.

| Componente | O que existe hoje | O que a vila exige |
| --- | --- | --- |
| Decisão | O motor avalia atos, sorteia entre candidatos e registra os resultados. | Criar objetivos persistentes e comparar alternativas, incluindo a possibilidade de esperar. |
| Memória | Cada pessoa possui lembranças, fontes, crenças, laços e compromissos. | Separar registro histórico durável, memórias falíveis e hipóteses sobre terceiros. |
| Corpo e idade | Fadiga, fome e outras necessidades afetam a cena. A faixa etária é de apresentação. | Datas de nascimento, desenvolvimento, ciclos de vida e efeitos acumulados das condições de vida. |
| Economia | Objetos aparecem como assuntos e apegos. Dinheiro pode ser objeto de um pedido. | Manter quantidades, pessoas com direitos sobre bens, custos, produção, obrigações e transferências. |
| Tempo | O intervalo ajusta saudade, tendências, memória e alguns compromissos. | Permitir que o trabalho, a vida doméstica e os conflitos continuem fora dos encontros. |

### O que a evidência permite dizer

Em 44 de 50 pares, passar três dias juntos ou separados mudou ao menos um dos seis primeiros atos do reencontro. A rodada integrada reproduziu 900 trechos de conversa sem divergências. A percepção humana de naturalidade segue pendente. Esses ensaios não mediram décadas de vida em uma vila.

Consulte [Versão do motor](<../../packages/engine/src/meta.ts>) · [Elenco](<../../packages/engine/src/generation/input.ts>) · [Vontades](<../../packages/engine/src/presets/drives.ts>) · [Retratação privada](<../../packages/engine/src/memory/record.test.ts>) · [Intervalos](<../../packages/engine/src/continuity/gap.ts>) · [Coortes e perfil](<../../docs/evaluation/2026-12-17-composed-social-cohorts.md>) · [Avaliação humana](<../../docs/evaluation/2026-12-17.md>).

## Um calendário para a vila

A mudança central é passar da pergunta “quem age nesta conversa?” para “o que acontece a seguir na vida de qualquer morador?”. O mecanismo de encontros passa a atender ao calendário.

**Calendário e obrigações → Escolhas dos envolvidos → Fatos e efeitos → Próximos eventos**

### 01   Agendar a próxima mudança relevante

Um turno de trabalho termina, uma dívida vence, uma preocupação volta à mente. O motor ordena os eventos por tempo e por critérios estáveis de desempate. Um morador adormecido ainda tem necessidades, relações e planos. O motor pode calcular sua evolução até a próxima mudança relevante.

### 02   Reunir apenas quem pode participar

Casa, oficina e praça indicam presença e acesso. Uma visita pode produzir uma conversa em grupo pequeno. Conservar a grade nas cenas atuais enquanto se isola a lógica de audição e privacidade da necessidade de representar trajetos.

### 03   Resolver escolhas e conflitos

Cada pessoa consulta apenas suas informações. Se dois compradores disputam a mesma casa, o motor confere disponibilidade, direitos e recursos ao concluir cada negócio. A segunda oferta deve encontrar a titularidade atualizada.

### 04   Preservar causa e versão

Gravar as consequências, os fatos anteriores relevantes, as versões das regras e os sorteios. Separar o arquivo da vila das memórias limitadas das pessoas. Salvar por blocos e manter pontos de restauração para retomar uma campanha longa.

### O custo de repetir o relógio atual

Em 50 anos de 365 dias há 315.360.000 intervalos de cinco segundos. Uma varredura de 300 moradores em cada intervalo faria 94,6 bilhões de atualizações individuais, antes de calcular relações. Esse cálculo ilustra a escala. Um ato de conversa pode consumir vários intervalos.

### Outro limite já visível

O ensaio longo com oito personagens iniciais gerou 49,25 MB de registro em 600 passos. O limite padrão por pedido de salvamento é 32 MiB. Os formatos podem diferir. Medir os bytes efetivamente enviados e a recuperação antes de ampliar o elenco.

Consulte [Relógio](<../../packages/engine/src/domain/constants.ts>) · [Ciclo da cena](<../../packages/engine/src/scene/ticks.ts>) · [Salvamento](<../../apps/server/src/config.ts>) · [Reprodução](<../../packages/engine/src/session/replay.ts>) · [Coortes e perfil](<../../docs/evaluation/2026-12-17-composed-social-cohorts.md>).

## A venda do moinho

Exemplo hipotético para especificar o motor. Os nomes e os acontecimentos são ilustrativos. Nada nesta página corresponde a uma campanha já executada.

| Momento | Fato registrável | O que cada pessoa pode saber |
| --- | --- | --- |
| Ano 04 | Lia e o irmão, Tomás, perdem a moradia. Uma tia os acolhe. | Lia passa a valorizar estabilidade. Para Tomás, o que mais importa é manter a família reunida. |
| Ano 22 | Lia herda a propriedade do moinho. Tomás conserva o direito de trabalhar ali. | Os dois conhecem a herança. Lia promete guardar o moinho para os filhos. |
| Ano 31 | A renda diminui. Lia contrai uma dívida para manter a casa. | Ela e a credora conhecem o prazo. Tomás ouve apenas que o moinho atravessa dificuldades. |
| Ano 32 | Lia rejeita uma oferta baixa e depois aceita outra que preserva o uso do irmão. | Tomás vê a venda antes de saber da cláusula. Pode entender que ela quebrou a promessa por ganância. |
| Ano 33 | Tomás descobre a cláusula quando volta a trabalhar. | A nova informação pode reduzir o ressentimento. A confiança ainda depende do que acontece depois. |

### O que deve entrar no cálculo

Comparar vender, renegociar ou esperar. Para cada alternativa, ponderar desfechos percebidos pelo valor pessoal da casa, da promessa e do vínculo. Distinguir estimativa de risco, tolerância ao risco e confiança na própria previsão. A inação também pode levar à perda da casa.

### Como verificar a explicação

Repetir a situação alterando só o acesso de Tomás à cláusula. Antes de receber a notícia, o conhecimento dele precisa ser idêntico nos dois casos. Depois, a interpretação pode divergir. O teste deve admitir que a raiva continue.

### Uma história, três leituras

O arquivo registra venda, dívida e direito de uso. A biografia de Lia pode mencionar a dívida. Uma fala de Tomás anterior à descoberta da cláusula não pode tratar a proteção do emprego como algo que ele já sabia.

Consulte [Retratação privada](<../../packages/engine/src/memory/record.test.ts>) · [Compromissos](<../../packages/engine/src/acts/commitments.ts>) · [Pesos por necessidade](<../../packages/engine/src/character/maslow.ts>).

## Duas vilas e uma inovação

A pergunta é se o ganho de produtividade chega às famílias e por quais caminhos. O experimento precisa admitir aumento de lazer, concentração de riqueza, pouca mudança ou outros resultados.

| Condição | Como comparar |
| --- | --- |
| Ponto de partida | Copiar a mesma vila com os mesmos moradores, idades, patrimônios e vínculos. Usar 100 habitantes iniciais no primeiro ensaio completo e repetir com 300. |
| Única intervenção | No ano 10, disponibilizar em uma das cópias uma técnica que exige menos trabalho para moer a mesma quantidade de grãos. Manter iguais os choques externos e as condições iniciais de propriedade. |
| Adoção | Os moradores escolhem se usam a técnica. Registrar acesso, aquisição e uso. Separar o efeito da disponibilidade do resultado observado entre quem decidiu adotá-la. |
| Controle | Primeiro executar uma dupla sem inovação para verificar igualdade. Na comparação principal, preservar os mesmos choques externos e separar os sorteios por finalidade. Repetir com outras sementes. |

### O que medir ao longo dos 50 anos

Acompanhar grãos processados por hora, preço da farinha, horas de trabalho e de lazer, consumo por família, concentração de patrimônio, dívidas e mudanças de moradia. Ver quem recebeu o benefício e quem perdeu renda. Comparar distribuições e também episódios individuais.

### Como distinguir uma causa de uma boa história

Começar pelo primeiro evento que mudou entre as cópias. Seguir seus efeitos nos registros de trabalho, preço, renda e escolha. Uma diferença tardia, sozinha, não prova o efeito de uma regra. Se ninguém adotou a técnica, investigar o acesso antes de concluir algo sobre produtividade.

### Uma hipótese rival

Planejar desde o início dois pares por fundação, sob propriedade privada e compartilhada. Dentro de cada par varia só a oferta da técnica. Acompanhar como resultado principal o lazer semanal dos lares trabalhadores nos anos 11 a 15. Comparar as diferenças entre os regimes conforme [E2](<../../ROADMAP.md#e2>).

## Quando avançar de etapa

A vila é a meta. As etapas menores servem para descobrir cedo se o motor consegue preservar causas, resolver conflitos e avançar no tempo com um custo aceitável.

| Etapa | Entrega verificável | Sinal para avançar |
| --- | --- | --- |
| 01 · Escopo | Registrar a mudança de produto. Isolar o modo de conversa atual e definir como a vila chama os encontros. | O contrato diferencia fatos, crenças e relato. As campanhas de referência mantêm a reprodução em suas versões. |
| 02 · Primeiro mês | Dois domicílios, uma moradia, uma dívida, renda, lazer e um encontro. Permitir pagar, adiar, negociar ou mudar de casa. | A cobrança pode acontecer sem o jogador. É possível explicar o saldo, a ocupação e quem conhece cada fato. |
| 03 · Uma família | Acompanhar anos de vida, infância, planos, compromissos, perdas, novos desejos, natalidade, morte e herança. | Vínculos e bens atravessam gerações. Uma morte encerra a agenda da pessoa e desencadeia as sucessões cabíveis. |
| 04 · Cem pessoas | Integrar famílias, produção, preços, trabalho, aprendizado social e vida coletiva. Medir um ano, depois dez e cinquenta. | Retomar a partir de um ano salvo reproduz a continuação. Registrar tempo, memória e volume de dados por ano. |
| 05 · Vila completa | Chegar ao outro extremo da faixa, repetir os 50 anos e comparar as vilas em várias sementes. | Acompanhar trajetórias individuais e comparar resultados coletivos sem alterar o mundo ao pedir um relato. |

### Quando interromper a expansão

Uma família perde dinheiro sem causa registrada, uma pessoa reage a um segredo que nunca recebeu ou uma retomada muda o resultado. Qualquer uma dessas ocorrências compromete a interpretação dos 50 anos. Corrigir a primeira divergência antes de aumentar a população.

### Minha escolha técnica inicial

Continuar em TypeScript e medir o custo do calendário, das decisões e do registro separadamente. O perfil de oito participantes ainda não permite escolher a tecnologia da vila. Evitaria uma reescrita completa antes de localizar o gargalo.

Consulte [Escopo vigente](<../../docs/product.md>) · [Decisões anteriores](<../../docs/planning/decisions.md>) · [Reprodução](<../../packages/engine/src/session/replay.ts>) · [Coortes e perfil](<../../docs/evaluation/2026-12-17-composed-social-cohorts.md>).

## Como ampliar a escala

O aprendizado segue da cidade para o estado ou país e daí para o mundo. Uma simulação mais rápida precisa conservar as relações relevantes mesmo quando a história individual fica temporariamente em aberto.

### Provar que os compromissos podem coexistir

Antes da expansão, [RET-00](<prompts/RET-00.md>) separa três questões. Existe algum passado possível? Qual é o peso de cada alternativa? Quanto custa encontrá-la? Um município pode fechar um ano com um único bem nas mãos de Caio e projetar o seguinte com Dora como titular. Sem transferência, os dois anos não formam uma história. O motor deve provar a continuação conjunta ou simular em detalhe o componente antes de produzir efeitos externos.

### Projetar um intervalo

Coletar histórias produzidas diretamente pela vila. Medir distribuições de nascimentos, mortes, migração, dívida e concentração de bens em conjunto. Se as regras explícitas forem insuficientes, comparar uma rede neural, como um perceptron multicamadas, com uma referência simples. Começar por persistência, coortes e tabelas condicionadas. Um resumo que sabe quantas pessoas dominam uma técnica também pode precisar saber quem consegue ensiná-la. O [protocolo E4](<../../ROADMAP.md#e4>) decide a promoção por domínio.

### Recompor a vida individual ao voltar

Guardar o estado inicial, os totais do período e os fatos que tiveram efeitos fora da localidade. Ao voltar, construir um histórico compatível com idade, parentesco, encontros, compromissos e recursos. Uma morte registrada fora da vila já restringe a história local. Para as decisões em aberto, usar probabilidades condicionadas às restrições. Cada morador continua limitado ao que sabia na ocasião. Validar o percurso em ordem cronológica e fixar a versão aceita. Repetir uma história confirmada exige reproduzir inclusive as escolhas condicionadas. Esgotar o orçamento de busca deixa a resposta inconclusiva.

### O caso que pode inviabilizar a reconstrução

Se o resumo exige cinco heranças de um bem que nunca existiu, nenhuma história válida fecha a conta. Conferir a viabilidade dos totais antes de consolidá-los. Em caso de conflito, preservar o que já foi observado e recalcular o menor trecho ainda em aberto. Medir o custo dessa operação cedo.

### Verificar o que se aprendeu

Ocultar o período intermediário de histórias completas e tentar recompô-las. Verificar os totais, a legalidade das transições pelas regras da campanha e as trajetórias de famílias específicas. Vários passados podem ser compatíveis. Identificar simulações diretas e reconstruídas separadamente para evitar validação circular.

### O papel da história humana

Reservar períodos e sociedades para comparação independente. Avaliar dispersão, frequência, duração e relações entre indicadores. As hipóteses e os controles escolhidos estão em [hipóteses históricas](<../engineering/historical-validation.md>) (BASE-04). Uma trajetória histórica meramente possível pode ser extremamente improvável no modelo. Reconhecer também as lacunas dos registros, sobretudo sob coerção e escravidão.

### Fronteira de implementação proposta

Enquanto a vila não demonstrar validade e desempenho, manter o aprendizado regional como pesquisa posterior. O Decision 2 e o modelo de texto permanecem fora de toda evolução e reconstrução.

## O que ainda falta provar

O projeto tem uma base social reaproveitável. A viabilidade de cinquenta anos com centenas de habitantes, o custo da reconstrução e a credibilidade histórica continuam em aberto.

### O alcance desta análise

Conferi o código e os relatórios da revisão 0e047c5. As medições foram realizadas pelo projeto em 17 de dezembro de 2026. A análise do motor usou o código e medições já registradas. O plano amplia o escopo de produto. A vila ainda não foi implementada.

### Hipóteses adotadas no plano

A faixa de 100 a 300 define a população inicial. O plano inclui crescimento, morte e migração. O moinho, o ano 10 e os dois domicílios são controles dos ensaios E1 e E2. O orçamento de tempo e armazenamento da vila ainda precisa de medição. O treinamento de redes neurais é uma possibilidade futura.

### Como proteger a separação entre história e IA

Hoje o SOM também lê a premissa e a fala livre. No novo modo, os dados iniciais e as ações vêm de parâmetros explícitos e regras. Para narrar, o motor fornece um recorte autorizado dos fatos. Um registro de interpretação pode ser reutilizado se coincidirem período, versão, fatos e perspectiva. Conferir que narrar ou omitir uma cena preserva o mesmo estado e os mesmos sorteios.

### Arquivos conferidos na revisão

| Assunto | Documentação ou código |
| --- | --- |
| Produto | [Escopo vigente](<../../docs/product.md>) · [Decisões anteriores](<../../docs/planning/decisions.md>) · [Papéis de IA](<../../packages/ai/src/ports.ts>) · [Validação](<../../docs/engineering/evaluation.md>) |
| Personagens | [Faixa etária](<../../packages/engine/src/character/state.ts>) · [Vontades](<../../packages/engine/src/presets/drives.ts>) · [Pesos por necessidade](<../../packages/engine/src/character/maslow.ts>) · [Estado e vínculos](<../../packages/engine/src/character/state.ts>) |
| Decisão | [Decisão de cada personagem](<../../packages/engine/src/scene/step.ts>) · [Revisão de crenças](<../../packages/engine/src/memory/beliefs.ts>) · [Compromissos](<../../packages/engine/src/acts/commitments.ts>) · [Comportamento de reparação](<../../packages/engine/src/decision/intentions.ts>) |
| Tempo e estado | [Relógio](<../../packages/engine/src/domain/constants.ts>) · [Ciclo da cena](<../../packages/engine/src/scene/ticks.ts>) · [Intervalos](<../../packages/engine/src/continuity/gap.ts>) · [Elenco](<../../packages/engine/src/generation/input.ts>) · [Relação entre grade e encontro](<../../packages/engine/src/scene/setup.ts>) |
| Persistência | [Salvamento](<../../apps/server/src/config.ts>) · [Reprodução](<../../packages/engine/src/session/replay.ts>) · [Histórico da sessão](<../../packages/engine/src/session/log.ts>) |
| Evidência | [Retratação privada](<../../packages/engine/src/memory/record.test.ts>) · [Coortes e perfil](<../../docs/evaluation/2026-12-17-composed-social-cohorts.md>) · [Limites das evidências](<../../docs/evaluation/2026-12-17-social-engine-evidence.md>) · [Avaliação humana](<../../docs/evaluation/2026-12-17.md>) |

### Próxima decisão de engenharia proposta

Detalhar no contrato da vila as mudanças em relação a D-09, D-10, D-11, D-16 e D-20. Preservar o ambiente de conversas como referência. A primeira especificação deve descrever o mês de dois domicílios e o critério para reproduzi-lo.
