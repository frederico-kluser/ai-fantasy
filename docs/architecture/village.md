# Contrato observável da vila — Hermeneutic Core

> **Especificação v1 — 2026-12-18 · BASE-01.** Fixa o que pode ser observado na modalidade
> `vila` e a fronteira com a modalidade de conversa existente. Não implementa regras, formatos
> nem interfaces: as tarefas do [ROADMAP](<../../ROADMAP.md#dag>) constroem o que este documento
> descreve. A modalidade de conversa continua regida por
> [D-09 a D-21](<../planning/decisions.md>), pelo
> [modelo de simulação](<simulation-model.md>), pelos [atos](<dialogue-acts.md>), pelos
> [presets](<presets.md>) e pela [integração de IA](<ai-integration.md>). A direção da vila está
> em [produto, §9](<../product.md#9-direção-de-produto-para-a-vila>), em
> [D-36 a D-43](<../planning/decisions.md>) e no
> [ADR 0033](<adr/0033-village-and-world.md>). A linha de base reproduzível está em
> [linha de base da vila](<../engineering/village-baseline.md>). O protocolo de medição e
> orçamento está em [village-performance](<../engineering/village-performance.md>) (BASE-03);
> o oráculo finito de reconstrução, em
> [reconstruction-oracle](<../engineering/reconstruction-oracle.md>) (RET-00).
> A implementação do tempo civil e da identidade estável está em
> [tempo civil e identidade estável](<../engineering/village-time.md>) e no
> [ADR 0034](<adr/0034-village-civil-time-and-identities.md>) (TEM-01).
> O sorteio endereçado e os domínios isolados estão em
> [sorteios endereçados](<../engineering/village-draws.md>) e no
> [ADR 0035](<adr/0035-village-addressed-draws.md>) (TEM-02).
> A agenda lógica, o protocolo de cancelamento e as cascatas estão em
> [agenda lógica](<../engineering/village-schedule.md>) e no
> [ADR 0036](<adr/0036-village-schedule.md>) (TEM-03).
> As transações atômicas, a idempotência por operação e a arbitragem de pedidos estão em
> [transações da vila](<../engineering/village-transactions.md>) e no
> [ADR 0037](<adr/0037-village-transactions.md>) (TEM-04).
> O avanço até uma data, os contadores passivos com restos e a referência de passos curtos
> estão em [avanço da vila](<../engineering/village-advance.md>) e no
> [ADR 0038](<adr/0038-village-advance.md>) (TEM-05).
> O arquivo canônico de fatos, as cópias privadas com linhagem, os diagnósticos
> técnicos separados e as projeções versionadas estão em
> [arquivo da vila](<../engineering/village-archive.md>) e no
> [ADR 0039](<adr/0039-village-archive-and-projections.md>) (ARQ-01).
> As leituras privadas e o esquecimento a partir de recibos estão em
> [memória da vila](<../engineering/village-episodes.md>) e no
> [ADR 0051](<adr/0051-village-private-episodes.md>) (PSI-01).
> A concorrência de versões e a retratação por destinatário estão em
> [crenças da vila](<../engineering/village-claims.md>) e no
> [ADR 0052](<adr/0052-village-private-claims.md>) (PSI-02).
> A leitura privada de relatos e seu custo compartilhado com os passos
> imaginados estão em [hipóteses sobre terceiros](<../engineering/village-inference.md>)
> e no [ADR 0066](<adr/0066-village-inference.md>) (MEN-01).
> Os instantâneos versionados, o log por páginas, o manifesto confirmado e a
> retomada que reaplica só o sufixo estão em
> [checkpoints da vila](<../engineering/village-checkpoints.md>) e no
> [ADR 0041](<adr/0041-village-checkpoints.md>) (ARQ-02).
> O esquema de fundação com moradores, domicílios, parentesco, presença,
> residência, propriedade, acesso, capacidade, ofertas e ocupação está em
> [fundação da vila](<../engineering/village-foundation.md>) e no
> [ADR 0040](<adr/0040-village-foundation-and-households.md>) (LAR-01).
> Os livros de recursos, moeda, reservas e obrigações financeiras estão em
> [livros da vila](<../engineering/village-ledgers.md>) e no
> [ADR 0043](<adr/0043-village-ledgers.md>) (LAR-04).
> A escolha pessoal entre trabalho, descanso, alimentação e lazer está em
> [rotinas da vila](<../engineering/village-routines.md>) e no
> [ADR 0049](<adr/0049-village-routines.md>) (LAR-06).
> As regras de consumo, sono e interrupção por urgência estão em
> [necessidades da vila](<../engineering/village-needs.md>) e no
> [ADR 0053](<adr/0053-village-needs.md>) (VID-02).
> As restrições funcionais, a leitura de sinais e as reservas de cuidado estão
> em [capacidade e cuidado](<../engineering/village-health.md>) e no
> [ADR 0056](<adr/0056-village-health.md>) (VID-03).
> O ingresso de novos moradores e a atribuição de apoio estão em
> [nascimentos](<../engineering/village-births.md>) e no
> [ADR 0060](<adr/0060-village-births.md>) (VID-05).
> A recuperação entre atividades e a expressão observável de tensão estão
> em [emoções na vila](<../engineering/village-emotions.md>) e no
> [ADR 0057](<adr/0057-village-emotions.md>) (PSI-03).
> A agenda pessoal de retornos à mesma hipótese está em
> [reflexão privada](<../engineering/village-reflections.md>) e no
> [ADR 0064](<adr/0064-village-reflections.md>) (PSI-08).
> Os estágios de vida, a capacidade funcional, a dependência de cuidados e as
> datas aproximadas estão em
> [estágios de vida](<../engineering/village-life-stages.md>) e no
> [ADR 0044](<adr/0044-village-life-stages-and-functional-capacity.md>) (VID-01).
> A filiação conhecida, os vínculos de criação e a variação individual
> estão em [família na vila](<../engineering/village-family.md>) e no
> [ADR 0050](<adr/0050-village-family.md>) (VID-04).
> A agenda individual, o índice de presença, a mudança de local com tempo de
> indisponibilidade e os encontros com atenção separada estão em
> [visitas da vila](<../engineering/village-visits.md>) e no
> [ADR 0042](<adr/0042-village-visits-and-local-encounters.md>) (LAR-02).
> A busca por presença, parentesco conhecido, fonte identificada e vencimento
> está em [contatos da vila](<../engineering/village-contacts.md>) e no
> [ADR 0074](<adr/0074-village-contacts.md>) (VIL-02).
> Os direitos de moradia, uso, posse e título, as transições de ocupação e as
> notícias separadas da data de efeito estão em
> [direitos de moradia](<../engineering/village-rights.md>) e no
> [ADR 0048](<adr/0048-village-housing-rights.md>) (LAR-05).
> Os lotes por origem, a transmissão de cotas e o reparo de ferramentas estão em
> [economia da vila](<../engineering/village-economy.md>) e no
> [ADR 0054](<adr/0054-village-economy.md>) (ECO-01).
> A gravação local em blocos canônicos, o índice atômico e a separação entre
> arquivo histórico, projeção privada e cache de apresentação estão em
> [armazenamento da vila](<../engineering/village-storage.md>) e no
> [ADR 0045](<adr/0045-village-chunked-storage.md>) (ARQ-03).
> O adaptador puro do encontro, a continuação serializável, a projeção de
> participantes e o intercalamento de eventos externos estão em
> [encontros locais](<../engineering/village-encounters.md>) e no
> [ADR 0046](<adr/0046-village-local-encounters.md>) (LAR-03).

## 1. Escopo e vocabulário

### 1.1 O que este contrato fixa

O contrato fixa cinco coisas verificáveis:

1. **Entidades observáveis** — campanha, morador persistente, instituição, época e observador,
   com identidade, persistência e limites claros.
2. **Autoridade de escrita** — quem pode escrever o quê, em que ordem e com que validação; e a
   prova de que o mundo avança sem narrador, Decision 2 ou qualquer porta de modelo.
3. **Camadas de informação** — fato público, conhecimento privado e relato; o que entra no
   estado canônico e o que permanece fora dele.
4. **Demografia e limites** — fundação entre 100 e 300 moradores, nascimentos, óbitos e fluxos
   depois dela, população em trânsito explícita e interrupção técnica com a última revisão
   íntegra.
5. **Repetição** — quando repetir exige igualdade exata e quando várias histórias são possíveis
   e válidas.

**Não são objeto desta especificação** a escolha de algoritmo, os números de desempenho, os
orçamentos de máquina, os formatos de arquivo, os esquemas definitivos nem a calibração dos
parâmetros da vila. Onde um número é hipótese de um ensaio, ele aparece como referência, não
como resultado. A especificação de medição fica em
[village-performance](<../engineering/village-performance.md>) (BASE-03); as hipóteses e os
controles históricos, em [validação histórica](<../engineering/historical-validation.md>)
(BASE-04); o oráculo finito de suporte e massas, em
[reconstruction-oracle](<../engineering/reconstruction-oracle.md>) (RET-00).

### 1.2 O que fica fora e o que se preserva

- **Fora deste contrato:** mexer no comportamento da modalidade de conversa, mudar regras de
  `step` ou de replay, alterar `eval/golden`, `eval/social` ou campanhas publicadas, implementar
  o calendário, a demografia, a economia ou a leitura da vila, e criar manifesto de referência
  das conversas. Este último pertence a BASE-02.
- **Preservado:** o motor de conversas, seus formatos versionados, seus leitores, as evidências
  de 17/12/2026 e a rubrica humana que continua pendente. Abrir um arquivo de versão
  desconhecida é recusa com diagnóstico, nunca sobrescrita do original.
- **Condição de bloqueio:** se alguma escolha deste contrato alterar sessões antigas ou exigir um
  narrador para o mundo avançar, a mudança é inválida. A retomada é separar as modalidades,
  registrar a divergência e repetir o caso afetado com a evidência.

### 1.3 Vocabulário normativo

| Termo | Significado neste contrato |
| --- | --- |
| **Modalidade** | Uma das duas experiências governadas pelo mesmo motor: `conversa` (fatias de diálogo existentes) e `vila` (campanha persistente). |
| **Campanha** | Unidade máxima de história e versão; reúne fundação, revisões, agenda, estado privado, fatos, recibos e ramos (§3.1). |
| **Fundação** | Escrita inicial, única e tipada que constitui uma campanha: moradores, locais, instituições, estoques, direitos, época, calendário, versões e sementes (§7.1). |
| **Morador persistente** | Pessoa simulada com identidade estável, estado próprio e história que atravessa encontros, ausências e gerações (§3.2). |
| **Instituição** | Arranjo persistente de direitos, deveres, cargos e procedimentos reconhecido pelas regras, sem rótulo no estado (§3.3). |
| **Época** | Origem imutável do tempo da campanha e segundos inteiros transcorridos desde ela; o calendário civil versionado liga a época a datas (§3.4). |
| **Observador** | Sujeito e ponto de vista autorizado que lê uma revisão imutável; nunca escreve no histórico (§3.5 e §6). |
| **Fato público** | Registro consolidado na história autorizada, com identidade, tempo, causa, efeitos e recibos. Público significa autoritativo, não universalmente conhecido (§5.2). |
| **Conhecimento privado** | Cópia estruturada de fatos e relatos na perspectiva de um morador, com fonte, fidelidade e aceitação; pode ser incompleta ou falsa (§5.3). |
| **Relato** | Leitura sob demanda produzida por Decision 2 e/ou modelo de texto a partir de uma projeção autorizada; fica fora do estado histórico (§5.4). |
| **Revisão** | Identificador imutável de um conjunto fechado de fatos, estado, agenda e recibos publicados (§4.2). |
| **Última revisão íntegra** | Último conjunto publicado por inteiro, com hashes, recibos e confirmação conjunta válidos, legível e restaurável (§7.5). |
| **Entrada fixada** | Dado externo validado — choque, certificado, âncora, total de janela ou comando — que a regra aplica na fase declarada; não escolhe resultados internos (§4.1). |
| **Escolha ainda livre** | Decisão interna de massa positiva ainda não registrada em uma reconstrução; ao ser sorteada, condicionada às restrições, vira entrada registrada (§8.3). |
| **Trajetória** | Sequência de estados e fatos de um ramo, com entradas fixadas e escolhas já registradas; repeti-la exige igualdade exata (§8.2). |
| **Reconstrução** | Recompõe um intervalo com totais e âncoras fixados e escolhas internas ainda livres; várias histórias podem ser compatíveis (§8.3). |
| **Leitura** | Operação passiva de um observador sobre uma revisão e um corte; não altera estado, agenda, direitos ou sorteios (§6). |
| **Limite técnico** | Orçamento declarado por perfil e operação que, ao ser atingido, interrompe sem publicar parcial e registra a observação incompleta (§7.5). |

## 2. As duas modalidades

### 2.1 Regra zero nas duas modalidades

O **motor decide**; o SOM e o modelo de texto só traduzem. Na modalidade `conversa`, o SOM
converte a fala livre do jogador e a premissa em atos e presets candidatos, e o modelo de texto
encena um ato já resolvido; nenhum dos dois altera estado sem virar ato ou preset validado. Na
modalidade `vila`, o Decision 2 classifica evidências já estabelecidas e o modelo de texto narra,
**exclusivamente na leitura**; o avanço, a reconstrução e a reprodução não chamam nenhum dos dois
(D-37). Mesma versão de regras, mesmas sementes e mesmas entradas produzem o mesmo estado, o
mesmo hash e o mesmo próximo sorteio.

### 2.2 Matriz das regras D-09 a D-21 por modalidade

| Regra | Modalidade de conversa (preservada) | Modalidade da vila (este contrato) | Fronteira |
| --- | --- | --- | --- |
| **D-09** · o motor é o produto | O Hermeneutic Core resolve fatias de conversa; SOM e texto apenas traduzem e encenam. | O mesmo núcleo ganha campanha persistente; regras e sorteios decidem a vila inteira e a leitura é opcional. | A modalidade de conversa não é redefinida nem migrada; permanece como referência. |
| **D-10** · a fatia, não o mundo | Simula-se uma fatia; fora dela nada é simulado. | A vida entre encontros é simulada pelo calendário e pelo estado persistente; o encontro é uma projeção local (grade e participantes) sobre esse estado. | A fatia continua sendo a unidade de um encontro; não é a unidade da campanha. |
| **D-11** · o mundo espera o jogador | Ticks avançam pelos atos; na vez do jogador tudo pausa. | O mundo **não espera** o jogador: vencimento, cobrança, rotina, nascimento e morte ocorrem sem ele. Só um encontro com controle manual pausa localmente. | A pausa do encontro não bloqueia agenda, obrigações nem demografia. |
| **D-12** · status em camadas | Corpo, emoções, vontades, laços, percepção e traços são recalculados a cada fala. | As mesmas camadas valem para o morador e persistem ou evoluem ao longo do calendário, com corpo, idade e memória privada próprios. | Os limites de cena (os oito personagens, o tick de cinco segundos) continuam do encontro, não da vila. |
| **D-13** · ato × tom × tópico | Cada fala é um ato com valores de catálogo fechado. | Encontros falam pelos mesmos atos; a vila acrescenta eventos e operações não verbais tipadas (trabalho, dívida, nascimento, óbito, troca, posse). | Fala não é o formato geral de evento da vila nem cria fato por texto livre. |
| **D-14** · jogador e personalidade | Jogador simulado como os outros; decide atos, sente tudo, pode largar o controle; tendências e traços valem para todos. | O jogador é opcional e não tem privilégio no estado: pode controlar um morador em encontro autorizado, mas o mundo continua sem ele. Personalidade persiste como no legado. | Nenhuma escolha manual é presumida ou exigida para a vila progredir. |
| **D-15** · turnos e fins | A vez sai da vontade de agir; interrupções, silêncio, saída; a fatia termina por `ALONE` ou `SILENCE`. | Essas regras governam somente o encontro; fora dele, fases explícitas, obrigações e agenda ordenam os eventos. | Turno não é unidade global; não há turno para um vencimento ou para uma colheita. |
| **D-16** · grade e paredes | A cena é uma grade; distância e audição saem da geometria local. | Lugar funcional indica presença, acesso e privacidade; o encontro projeta os participantes na grade local. Não há mapa contínuo nem trajeto obrigatório entre lugares. | A grade fica restrita ao encontro; a vila não exige geometria contínua. |
| **D-17** · arquétipos e história | Elenco nasce de arquétipos com história gerada; a criação manual usa as mesmas peças. | A fundação fixa moradores com identidade e história persistentes; arquétipos são origem e apresentação. A história viva substitui a geração a cada fatia e não se recria uma pessoa a partir de um formulário. | Criação de campanha não usa texto livre nem modelo para gerar cultura, passado ou fatos. |
| **D-18** · TypeScript puro e WASM condicional | Núcleo TypeScript puro e determinístico; WebAssembly só se a medição do passo pedir. | O mesmo núcleo, com inteiros, ordem explícita, versões por campanha, registro e hash; WebAssembly continua condicional e depende de medição própria da vila. | O limite de 16 ms com oito presentes não é orçamento da vila; BASE-03 define a medição. |
| **D-19** · IA via OpenRouter | SOM lê fala, premissa e descrição; o texto encena; chave só no servidor; sem IA local por agora. | Nenhum modelo participa de criação, evolução, reconstrução ou reprodução. Decision 2 classifica evidência e o texto narra, só na leitura. | Servidor, chave e papéis continuam no legado; a vila progride sem chave e sem inferência. |
| **D-20** · entrada livre do jogador | Fala livre vira ato candidato do SOM, com confirmação abaixo de 7000 bp e menu alternativo. | Texto livre não é entrada da vila; o jogador envia comandos e atos tipados validados. A leitura interpreta o registro para narrar, não para agir no estado. | D-20 permanece exclusivamente na experiência de conversa. |
| **D-21** · qualquer cenário e Maslow | Premissa livre vira presets pelo SOM; o motor só conhece presets; Maslow organiza as vontades. | Cenário, época, instituições, população e recursos vêm de fundação tipada; Maslow continua como vocabulário das vontades; a LLM só narra o autorizado. | Premissa textual não gera presets nem fixa resultados na vila; qualquer cenário segue possível por parâmetros explícitos. |

### 2.3 Matriz operacional por modalidade

| Aspecto | Modalidade de conversa | Modalidade da vila | Consequência observável |
| --- | --- | --- | --- |
| Unidade | Fatia de conversa. | Campanha com calendário, moradores e instituições; o encontro é uma projeção local. | Um conjunto de fatias não é uma vila sem estado persistente (§3.1). |
| Relógio | Ticks de 5 s dentro da fatia; intervalo de horas inteiras entre fatias. | Segundos inteiros desde a época e calendário civil versionado; o tick de 5 s só existe no encontro. | Nenhum evento da vila é truncado à grade de 5 s; o encontro continua com seu contrato. |
| Jogador | Presente ou observado; em `MANUAL`, o mundo pausa. | Opcional e nunca bloqueante; controle manual só dentro de um encontro, com pausa local. | A cobrança do §9.1 ocorre sem jogador e sem pausa global. |
| Entrada | Fala livre lida pelo SOM; premissa vira presets. | Fundação e entradas fixadas tipadas; comandos tipados; sem texto livre. | Premissa textual não cria fato nem resultado (§4.4). |
| Persistência | Campanha com elenco e fatos; entre fatias só as regras de continuidade. | Moradores, instituições, patrimônio, obrigações, memória privada, agenda e arquivo histórico. | O estado sobrevive à ausência de foco e à morte do morador. |
| Modelos | SOM e texto participam da preparação e da encenação. | Nenhum participa do avanço; ambos só na leitura, se o observador pedir. | Desligar, trocar ou fazer falhar o narrador preserva o mundo (§4.3). |
| Repetição | Replay exato da sessão grava e confere hashes por passo. | Igualdade exata na trajetória selada e na revisão aceita; suporte e massas exatos na reconstrução; texto de relato não é histórico. | O quadro de repetição está em §8.5. |
| Limite | Fim por `ALONE`/`SILENCE`, corte experimental ou falha técnica. | Limite técnico interrompe, marca a observação incompleta e preserva a última revisão íntegra. | Não há corte de moradores para caber na faixa da fundação (§7.5). |
| Arquivos | Formato de sessão e campanha versionados; leitor legado recusa outra versão. | Formatos novos e versionados para fundação, revisões, arquivo e leitura; sem migração destrutiva. | Campanhas publicadas continuam legíveis nas versões em que foram feitas. |

## 3. Unidades do contrato

### 3.1 Campanha

**Definição.** Campanha é a unidade máxima de história e de versão. Tem identidade estável
(`campaignId`), ramo e revisão. Na criação, fixa por referência as versões das regras, dos
presets, dos esquemas, do calendário e do perfil, além da época, da fundação e das sementes.
Contém a fundação, as revisões publicadas, a agenda, o estado privado dos moradores, os fatos
públicos e os recibos; a camada de leitura gravada fica fora do histórico e identificada como
tal.

**Ramos e histórico.** Um ramo novo parte de um prefixo exato e tem sufixo independente. O
prefixo aceito nunca é reescrito; apagar, renomear ou fundir ramos não é operação do contrato.
Leitura, exportação, diagnóstico, troca de narrador ou nova tentativa de busca não criam ramo
por si sós. Uma campanha da modalidade de conversa continua governada por suas versões; não há
migração automática para a vila.

**Persistência e recuperação.** O arquivo é segmentado e confirmado por transação, com pontos de
restauração. A campanha publicada é sempre uma revisão íntegra; uma execução interrompida deixa
legível a última revisão íntegra e a observação incompleta (§7.5). Restaurar, ramificar ou ler
uma revisão não consome sorteios nem altera a agenda. O instantâneo versionado e assinado, o log
por páginas, o manifesto confirmado e a retomada que reaplica só o sufixo estão em
[checkpoints da vila](<../engineering/village-checkpoints.md>) e no
[ADR 0041](<adr/0041-village-checkpoints.md>) (ARQ-02); uma versão desconhecida é recusada
antes de qualquer uso e a última raiz íntegra permanece legível.

### 3.2 Morador persistente

**Identidade.** O morador tem identificador estável, imutável e nunca reciclado, ligado ao evento
de criação e ao ordinal local do filho (TEM-01). Nome, pronomes, descrição, registro de fala e
arquétipo de origem são apresentação, ficam fora do estado canônico e nenhuma regra os lê. Duas
pessoas com o mesmo nome têm identidades distintas.

**Chave estável.** Os ids de morador, domicílio, lugar e fato são inteiros seguros ≥ 0,
sequenciais por tipo na ordem de criação e nunca reciclados. O fato de criação é a chave
idempotente do registro; o morador guarda também o domicílio e o ordinal local do filho, único no
domicílio e contado a partir de 1, além do instante absoluto de nascimento quando conhecido.
Nome, rótulo de idade e demais apresentação ficam fora do estado; a idade cronológica é derivada
pela regra civil do §3.4. A implementação está em
[tempo civil e identidade estável](<../engineering/village-time.md>) (TEM-01).

**Estado que persiste.** Cada morador guarda data de nascimento e idade derivada, corpo e saúde,
traços e aptidões, vontades, laços dirigidos, bens e direitos, posse, uso e apego, compromissos
com vigência no calendário, conhecimento privado com fonte e fidelidade, planos e estado de
residência. Emoções, percepção do momento e obrigações de cena podem ser recalculadas ou
descartadas conforme o encontro, mas o que tem efeito duradouro entra no estado persistente.

**Idade, estágios e capacidade funcional (VID-01).** O estado de vida guarda o instante de
nascimento ou a incerteza de origem (intervalo explícito e imputação identificada, ou ausência
de data), o calendário civil versionado e a posição usada nas decisões: etapa, dependência de
cuidados e capacidades funcionais. Cada transição de passo acontece uma única vez no
aniversário observado e permanece no estado; a idade cronológica segue derivada do nascimento,
sem ser guardada. A faixa de apresentação legada permanece apresentação: não fornece data
individual retroativa e não muda o estado causal. Capacidade funcional e cuidado ficam
separados de parâmetros clínicos, diagnóstico e simulação de órgãos. Os detalhes estão em
[estágios de vida](<../engineering/village-life-stages.md>) e no
[ADR 0044](<adr/0044-village-life-stages-and-functional-capacity.md>).

**Ingresso por nascimento (VID-05).** O caso acompanha a pessoa durante
a mudança. A consolidação atribui uma identidade datada, estende as coortes
de vida e parentesco e registra o direito de ocupação ou uma pendência.
Cada dependente tem um demonstrativo de responsabilidade. A perda de um
cuidador conserva os vínculos passados e expõe qualquer demanda descoberta.

**Ascendência e criação (VID-04).** Cada morador pode ter genitores conhecidos,
responsáveis legais, adotantes, cuidadores e pessoas com quem vive. Cada papel
social começa e termina por fato próprio. Mudar de responsável preserva a
ascendência e os vínculos anteriores. O motor confere idades e ciclos e combina
duas sensibilidades iniciais com sorteios individuais reproduzíveis. Crenças,
competências, moralidade e resultados sociais ficam fora dessa conta. A consulta
ao grafo respeita o tempo observado e o acesso de um NPC à informação continua
dependendo de evidência própria. Consulte [família na vila](<../engineering/village-family.md>)
e o [ADR 0050](<adr/0050-village-family.md>).

**Decisão e limite epistêmico.** O morador decide com o que sabe: sua cópia dos fatos, seus
sinais percebidos, seus laços e suas necessidades. Ele não lê o estado público inteiro, não lê a
memória de outro morador, não conhece o futuro e não recebe do narrador uma intenção ou emoção
para explicar um resultado. Atribuir um pensamento a outra pessoa é hipótese privada, não fato.

**Valor pessoal (PSI-05).** A experiência recebida por cada pessoa sustenta
seu histórico de apego, dever e identidade. Troca, utilidade, confiança
e raiva têm medidas independentes. Ao avaliar uma alternativa, o motor
reúne benefícios por destinatário, dimensão, período e causa antes de aplicar
a supressão. O diagnóstico antecede a escolha. Consulte
[valor pessoal](<../engineering/village-values.md>) e o
[ADR 0065](<adr/0065-village-values.md>).

**Moradia e posses (PSI-06).** Um aluguel pode cobrir o abrigo e
deixar a privacidade abaixo da desejada. A mesma residência admite
prioridades diferentes quando as histórias de identidade e apego
divergem. Toda comparação com conhecidos exige um sinal pessoal.
A proposta mantém sua origem e seu custo se faltarem caixa livre
ou tempo. A satisfação e a desistência exigem recibo posterior.
Consulte [metas materiais](<../engineering/village-material-goals.md>)
e o [ADR 0068](<adr/0068-village-material-goals.md>).

**Projetos pessoais (MEN-02).** Uma intenção atravessa mudanças de
atividade. O morador pode adiar, suspender, retomar, substituir ou
encerrar um projeto e reconhecer o custo de esperar. Uma tarefa pode
servir a dois projetos com uma única reserva. A escolha compara a
janela comum de tempo e preserva as alternativas recusadas, inclusive
quando uma urgência pede revisão imediata. A retomada por viuvez exige
uma notícia pessoal. Consulte a [agenda](<../engineering/village-goals.md>)
e o [ADR 0072](<adr/0072-village-goals.md>).

**Consequências imaginadas (MEN-03).** A pessoa pode imaginar até
três etapas de uma ação conhecida. Cada consulta sobre outra mente e
cada resposta disputa o orçamento da decisão. Esperar continua possível.
O valor de um caminho considera tanto a confirmação quanto a recusa.
Uma notícia pessoal posterior pode desmentir a expectativa anterior.
A projeção não reserva tempo nem utiliza sorteios reais. Consulte a
[projeção pessoal](<../engineering/village-outcomes.md>) e o
[ADR 0075](<adr/0075-village-outcomes.md>).

**Decidir sob risco (MEN-04).** A pessoa pode recorrer às próprias
tentativas para estimar a chance de uma missão. Os efeitos sobre
pessoas e bens entram uma vez por alvo e desfecho. O painel mantém
separados a chance, a confiança, a exposição a perdas, a tolerância e
o custo de esperar. A impulsividade dispersa a escolha e a paralisia
pode favorecer a espera. A comparação privada mantém as recusas.
Só a proposta recebe um sorteio endereçado. Consulte a
[regra de risco](<../engineering/village-risk.md>) e o
[ADR 0079](<adr/0079-village-risk.md>).

**Ruptura e remorso (MEN-05).** A pessoa pode enfrentar um conflito
entre cumprir a palavra e proteger um dependente. A convicção pesa
depois do risco e antes do sorteio. Nenhuma urgência torna viável
uma ação recusada. Só a percepção da violação executada pode provocar
culpa no autor, alterar sua resistência futura e motivar reparação.
O aceite ou a recusa não apagam o fato nem determinam perdão e
confiança. Consulte a [regra de convicção](<../engineering/village-principles.md>)
e o [ADR 0080](<adr/0080-village-principles.md>).

**Meios e planos (MEN-06).** Uma pessoa compara o que pode fazer
agora com uma sequência de etapas conhecidas. Entregar uma nova
pista pode interromper o plano. O coordenador confere a admissão de
cada etapa, libera as reservas na interrupção e conserva os custos
pagos. O motivo do último abandono pertence ao titular. Consulte
[planos do morador](<../engineering/village-plans.md>) e o
[ADR 0081](<adr/0081-village-plans.md>).

**Transmissão por contato (MEN-07).** Aprender um processo requer
uma fonte acessível e prática documentada. A atenção durante o encontro
delimita as etapas visíveis. O exercício ocupa tempo e gasta insumo,
mesmo quando o aprendiz repete um erro. O repertório disponível no
corte da decisão reflete uso, esquecimento e saída do praticante.
Consulte o [perfil de aprendizagem](<../engineering/village-skills.md>)
e o [ADR 0085](<adr/0085-village-skills.md>).

**Morte, ausência e trânsito.** Um morador que sai do foco, viaja ou está ausente continua no
registro com estado recuperável. A morte encerra a agenda e as obrigações pessoais cabíveis,
aciona a sucessão segundo as regras e preserva filiação, dívidas, bens e memórias passadas; o
identificador não é reutilizado e o morador não é apagado. Retirar um morador para ajustar a
contagem de população é proibido (§7.4). O estado de residência e o trânsito são explícitos
(§7.3).

Na VID-06, a primeira passagem ou o choque encerra a exposição e o
trabalho. O espólio registra o saldo, as obrigações, os direitos de moradia,
os salários vencidos e as pessoas que ainda precisam de cuidado. O arquivista
recebe o fato. O morador só conhece a notícia quando há um recibo pessoal.
Consulte [óbito e notícia](<../engineering/village-mortality.md>) e o
[ADR 0061](<adr/0061-village-mortality.md>).

A [conferência demográfica de VID-07](<../engineering/village-demography.md>)
reabre dez anos de vidas. O livro fecha com as identidades vivas, a
exposição de cada uma e os movimentos brutos entre origem, trânsito e
destino. O [ADR 0067](<adr/0067-village-demography.md>) separa os registros
dirigidos e as trajetórias com riscos sorteados.

**Direitos de moradia (LAR-05).** Casa e lugar guardam título exclusivo, uso, posse e ocupação
como direitos distintos, cada um com titular, escopo, vigência, autorização de transferência e
causa de encerramento. Transferir o título preserva os direitos ainda válidos; uma ocupação nunca
é encerrada pela transferência, e uso ou posse só são encerrados por causa contratual. Convite,
coabitação, mudança com dependentes, saída voluntária e expulsão seguem regras locais explícitas,
e nenhum morador é removido ao perder a moradia: sua situação e suas alternativas continuam
observáveis. A data de efeito de uma transição fica separada da data em que um morador soube
dela. O registro por período e as transições de ocupação estão em
[direitos de moradia](<../engineering/village-rights.md>) e no
[ADR 0048](<adr/0048-village-housing-rights.md>).

**Inventário econômico (ECO-01).** Cada unidade física pertence a uma raiz do lote de abertura.
Uma baixa identifica as porções e a operação no livro. A ferramenta mantém uma identidade
durante o empréstimo, o reparo e a divisão de suas 10.000 cotas. O imóvel conserva o ID do
lugar e os direitos de moradia no instante consultado. Consulte o
[contrato econômico](<../engineering/village-economy.md>) e o
[ADR 0054](<adr/0054-village-economy.md>).

**Produção da oficina (ECO-02).** Cada pedido ocupa um turno aceito e reserva
material livre. O menor limite entre trabalho, capacidade e insumo determina
os lotes completos. O diário liga os créditos às baixas físicas, às sobras e
às perdas. Consulte o [contrato de produção](<../engineering/village-production.md>)
e o [ADR 0058](<adr/0058-village-production.md>).

**Contratos e folha (ECO-03).** A unidade responde com caixa próprio pelo
serviço prestado. O turno precisa de aceite, acesso, capacidade funcional e
insumo. Uma saída preserva a remuneração acumulada. O livro registra a
transferência e a folha registra o valor que continua devido ao lar.
Consulte o [contrato de trabalho](<../engineering/village-payroll.md>) e
o [ADR 0062](<adr/0062-village-payroll.md>).

**Crédito e mora (ECO-06).** Um empréstimo exige objeto financeiro,
aceite dos dois representantes e desembolso. Cada encargo, pagamento
ou perdão modifica o direito do credor e a dívida na mesma operação.
A prorrogação bilateral de uma parcela conserva o identificador
do contrato, a garantia e os atrasos já apurados. Uma notícia de
quitação pode influenciar o limite seguinte sem movimentar o livro.
Consulte o [contrato de crédito](<../engineering/village-credit.md>)
e o [ADR 0082](<adr/0082-village-credit.md>).

### 3.3 Instituição

**Definição.** Instituição é um arranjo persistente de direitos, deveres, cargos e procedimentos
reconhecido pelas regras: quem indica ou nomeia, quem veta, quem recolhe tributos, quem herda,
quem pode contestar, como se destitui e com que capacidade efetiva de imposição. Ela existe nos
fatos e nas regras aplicáveis, não como uma palavra que descreve o regime.

**Representação e causalidade.** A instituição é escrita pelas autoridades do §4.1, por fatos
tipados, mandatos, registros de decisão, direitos e obrigações. Só regras explícitas, fundação e
ações registradas podem criar ou alterar uma instituição. Um rótulo como “monarquia”, “conselho”
ou “comuna” é classificação de leitura; não é campo do estado, não causa sucessão, não legitima
poder e não substitui a ficha observável de quem manda, quem obedece, quem herda e quem pode
contestar. A classificação pode ser reutilizada como relato quando a evidência e a perspectiva
permitirem (§5.4), mas nunca escreve no histórico.

**Poder e resistência.** Mandato, possibilidade material de impor ou recusar, direitos e efeito
observado são registrados separadamente. Quem sofre coerção conserva sua própria agência,
família e vínculos; a coerção não é apagada da história. Uma instituição emergente é resultado
das regras e das ações, não um enredo predeterminado.

**Costumes e dissenso (CUL-01).** O motor distingue o gesto observado, a
aprovação íntima derivada da própria experiência e a pressão percebida.
Grupos simultâneos podem discordar. Cada influência remete ao exemplo
presenciado, ao cuidado efetivo ou ao aviso recebido em um vínculo datado.
Uma ameaça pode mudar a conduta em público sem conceder consentimento.
A testemunha só conhece o ato visível. Consulte o
[contrato de costumes](<../engineering/village-customs.md>) e o
[ADR 0088](<adr/0088-village-customs.md>).

### 3.4 Época

**Instante e calendário.** A época é um instante de origem imutável e o tempo transcorrido é um
inteiro de segundos. O calendário civil, versionado, converte o inteiro em dia local, mês, ano e
aniversário. Uma reforma de calendário cria uma nova tabela com vigência e nunca remapeia fatos
já registrados. Data inexistente ou ambígua exige erro ou indicação explícita de era e
ocorrência. A idade é função da data de nascimento e da regra civil; aniversário suprimido tem
regra declarada.

**Regra civil declarada (TEM-01).** Cada tabela de calendário tem id, início de vigência no
início de um dia, âncora civil, tamanhos de meses e a regra declarada para aniversário
suprimido; as datas civis das versões são disjuntas e só avançam. A conversão de um instante usa
a versão vigente nele; a de uma data exige uma única versão que a contenha. Data inexistente ou
ambígua, versão desconhecida e estouro da representação são erros tipados. O aniversário usa o
mês/dia do nascimento original no ano nominal e a idade muda no primeiro segundo do aniversário
observado; no ano do nascimento não há aniversário. A regra `NEXT_VALID_DAY` escolhe o primeiro
dia existente do ano a partir do nominal e, se não houver nenhum, o último dia existente do ano.
Um contrato fixa a versão vigente na contratação, a data devida nessa tabela e o instante do
vencimento; uma reforma posterior não o move. Cada aniversário é identificado por (morador, ano
nominal) e cada vencimento pelo fato que o criou; a chave estável é processada uma única vez. Os
detalhes e as evidências estão em
[tempo civil e identidade estável](<../engineering/village-time.md>) e no
[ADR 0034](<adr/0034-village-civil-time-and-identities.md>) (TEM-01).
Os sorteios de cada regra usam o endereço estável de
[sorteios endereçados](<../engineering/village-draws.md>): chave de campanha,
domínio isolado, recibo e próximo endereço (TEM-02).

**Estágios e eventos de vida (VID-01).** A posição de vida do morador (etapa, cuidado e
capacidades funcionais) é escrita na fundação ou derivada da idade no início da campanha e
depois atualizada pelas regras. Uma transição de passo usa a chave estável `(morador, passo)`
e o aniversário observado de `birthdayInYear`; data suprimida e reforma de calendário seguem a
regra declarada, e uma transição já aplicada não se repete. Os eventos pendentes do calendário
de vida são listados depois do último instante fechado, em ordem canônica; um encontro não
pausa nem duplica o calendário de vida. Um nascimento aproximado identifica a imputação
gravada uma vez, e um fundador sem data não recebe aniversário, idade nem transição. A
especificação está em [estágios de vida](<../engineering/village-life-stages.md>) e a decisão
no [ADR 0044](<adr/0044-village-life-stages-and-functional-capacity.md>).

**Ordem no mesmo instante.** Eventos do mesmo instante são ordenados por chave estável
(`tempo`, `onda`, `fase`, `id causal`, `revisão`). Cada fase lê uma visão congelada e recebe os
resultados fechados da anterior: encerrar intervalos e liberar reservas, aplicar choques e
mudanças de elegibilidade, liquidar transferências válidas, apurar obrigações vencidas, congelar
as leituras, recolher intenções e arbitrar. Um efeito direto só fica visível na fase seguinte; um
evento instantâneo disparado por regra reaparece na onda seguinte. Nenhuma ordem de leitura do
observador, de trabalhadores ou de inserção dos eventos altera o resultado.
A agenda lógica, o protocolo de cancelamento e o limite de cascata estão em
[agenda lógica](<../engineering/village-schedule.md>) e no
[ADR 0036](<adr/0036-village-schedule.md>) (TEM-03).
As transações atômicas, os recibos idempotentes e a arbitragem de pedidos que compartilham vagas
ou saldo estão em [transações da vila](<../engineering/village-transactions.md>) e no
[ADR 0037](<adr/0037-village-transactions.md>) (TEM-04).
O avanço até uma data, os contadores passivos com resto e o primeiro limiar pertinente estão
em [avanço da vila](<../engineering/village-advance.md>) e no
[ADR 0038](<adr/0038-village-advance.md>) (TEM-05).
Os livros de recursos, moeda e obrigações financeiras, com origens e destinos, reservas,
liquidação parcial e chaves de operação, estão em
[livros da vila](<../engineering/village-ledgers.md>) e no
[ADR 0043](<adr/0043-village-ledgers.md>) (LAR-04).
O fechamento individual de tempo e moeda, as alternativas preteridas e a disputa
por um recurso exclusivo estão em [rotinas da vila](<../engineering/village-routines.md>)
e no [ADR 0049](<adr/0049-village-routines.md>) (LAR-06).
A opção de avançar uma atividade até o primeiro alarme ou limiar e baixar
um recurso no consumo está em [necessidades da vila](<../engineering/village-needs.md>)
e no [ADR 0053](<adr/0053-village-needs.md>) (VID-02).
Um episódio funcional pode interromper o turno e cessar no mesmo dia.
A reserva de cuidado ocupa tempo de ambas as pessoas. A leitura do
atendimento efetivo e o sinal acessível a um observador estão em
[capacidade e cuidado](<../engineering/village-health.md>) e no
[ADR 0056](<adr/0056-village-health.md>) (VID-03).

O tempo de atividade realmente percorrido determina a recuperação das
[emoções e do estresse](<../engineering/village-emotions.md>). Uma nova
percepção pode mudar a curva pessoal. A pista de tensão que outra pessoa
consegue perceber omite a causa privada.
Os instantâneos versionados, o log por páginas com assinatura canônica, o manifesto confirmado
e a reaplicação apenas do trecho posterior estão em
[checkpoints da vila](<../engineering/village-checkpoints.md>) e no
[ADR 0041](<adr/0041-village-checkpoints.md>) (ARQ-02).

**Encontro local.** O encontro projeta participantes e lugar na grade local e usa intervalos de
cinco segundos, como no legado. Uma fala de quinze segundos interrompida aos sete preserva o
primeiro intervalo de cinco segundos e os dois segundos restantes; o tick já encerrado não é
repetido nem reescrito. O encontro não é a fonte do relógio da vila. O cenário e a ambientação
de época são apresentação; tudo que produz consequência precisa de regra e registro. A
continuação serializável (comando decidido, ouvintes da emissão, ticks pendentes e próximo
instante), a projeção de grupos com o limite de elenco visível e o intercalamento de eventos
externos durante a fala estão em [encontros locais](<../engineering/village-encounters.md>) e no
[ADR 0046](<adr/0046-village-local-encounters.md>) (LAR-03).

**Sentido da conversa (DIL-01).** O motor vincula uma emissão aos
termos declarados, à intenção e à omissão registradas, aos recibos de
escuta e às interpretações pessoais. Um fragmento ou a visão de uma
assinatura preserva a ocorrência sem revelar as condições. Uma oferta
de promessa ou um relato de pagamento mantém o saldo inalterado.
A comprovação financeira exige o lançamento correspondente. Consulte
[atos estruturados](<../engineering/village-exchanges.md>) e o
[ADR 0076](<adr/0076-village-exchanges.md>).

**Consequências da conversa (DIL-02).** A dupla conserva um histórico
por sentido. A retratação só muda a versão de quem a recebeu. Uma
testemunha identificada pode reacender o conflito. O ofendido controla
o contato e o perdão. Uma promessa diretamente ouvida e aceita só
recupera confiança mediante prova pessoal de cumprimento posterior.
A mesma quitação tem um único efeito. O coordenador confere a permissão
dos dois lados antes de autorizar contato direto. Consulte
[relações dirigidas](<../engineering/village-relationships.md>) e o
[ADR 0084](<adr/0084-village-relationships.md>).

**Agenda, presença e atenção.** A agenda individual de jornada, visita, descanso e lazer, o
índice de presença formado pela ocupação inicial e pelas estadias planejadas, a mudança de local
como evento lógico com tempo de indisponibilidade configurável e o encontro com atenção separada
da presença estão em [visitas da vila](<../engineering/village-visits.md>) e no
[ADR 0042](<adr/0042-village-visits-and-local-encounters.md>) (LAR-02).

### 3.5 Observador

O observador é um sujeito e um ponto de vista autorizado: pode ser um morador, um arquivista, o
jogador ou um autor externo. O pedido de leitura fixa campanha e ramo, revisão, corte, perspectiva
e autorização, pergunta ou rubrica, idioma e formato. O observador recebe uma projeção filtrada
do que a revisão e aquele corte permitem, com fontes, incertezas e lacunas declaradas.

O observador **não** tem acesso de escrita: não altera estado, agenda, direitos, compromissos,
estoques, memórias alheias, história nem sorteios; não dispara recomposição nem troca de foco.
Ver um intervalo ainda aberto devolve “intervalo pendente”; não o preenche. Observadores
diferentes podem obter relatos diferentes da mesma revisão, inclusive sobre o mesmo episódio,
sem que o mundo mude. O detalhe da leitura está no §6.

## 4. Autoridade de escrita

### 4.1 Autoridades de escrita

Há exatamente **cinco autoridades de escrita** neste contrato. Esta tabela é a única enumeração
normativa delas; as demais seções apenas citam os identificadores A1 a A5. Todo dado autoritativo
tem um único responsável primário.

| Id | Autoridade | O que pode escrever | Entrada, validação e momento | O que nunca escreve |
| --- | --- | --- | --- | --- |
| **A1** | Fundação | Parâmetros iniciais, moradores, locais, instituições, estoques, direitos, obrigações iniciais, época, calendário, versões e sementes. | Documento tipado e versionado, validado antes de criar a campanha; 100 a 300 residentes; sem prosa, sem campo narrativo e sem resultado derivado de modelo. Ocorre uma vez na criação; um ramo herda o prefixo sem reescrevê-lo. | Fatos posteriores, alteração de campanha existente, escolha interna ainda não decidida ou resultado de leitura. |
| **A2** | Entrada fixada e comando | Registro de entrada externa validada: choque externo, evento externo pré-registrado, certificado, âncora, total de janela, e comandos tipados do operador (foco, ramo, pausa, retomada e ato manual validado de encontro). | Esquema, versão, identificador de operação e conteúdo; operação idempotente; o recebimento entra no corte vigente e a ocorrência descrita pode ser anterior, sem retroagir efeito já aceito; comando só entre revisões fechadas; sem texto livre. O registro entra no diário de entradas; o efeito no estado é aplicado por A3 na fase declarada. | Escolher uma escolha interna, alterar fato aceito ou comandar efeito fora de regra; criar fato por afirmação de texto. |
| **A3** | Motor (regras e sorteios) | Estado canônico, agenda, sorteios, fatos públicos, cópias privadas, direitos, obrigações, estoques, nascimentos, óbitos, fluxos e recibos da evolução. É a única autoridade da evolução normal. | Regra e versão vigentes; candidatos válidos; aritmética inteira; ordem explícita de fases; lote atômico; cada sorteio registrado; recibo por operação. Aplica A1 e A2 e usa as escolhas já confirmadas por A4. | Classificação narrativa, saída de modelo, fato sem regra ou entrada, mudança de versão, prosa no estado. |
| **A4** | Reconstrução | Escolha condicionada registrada (suporte, massa, finalidade, resultado, versão e próxima chave), revisão consolidada e os recibos semânticos da recomposição, depois da validação. | Intervalo com âncoras e totais fixados; candidato montado em cópia privada; confere regras diretas, perspectiva, saldos, agenda e eventos obrigatórios; confirmação conjunta das localidades implicadas; troca de raiz atômica; orçamento declarado. Candidato rejeitado não é publicado. | Reescrever fato já aceito, inventar parentesco, transação ou emoção para fechar saldo, impor a semente oculta, publicar candidato incompleto ou inconclusivo. |
| **A5** | Publicação de arquivo | Persiste, em formato durável e atômico, a revisão fechada por A1–A4 e seus metadados: segmentos, pontos de restauração, ponteiro da última revisão íntegra, índice e diário de fronteira. Não cria nem altera fato semântico. | Confirmação atômica depois de revisão fechada e válida de A1–A4; escrita entre instantes; retorno idempotente de recibo; restauração sempre em cópia. | Criar ou modificar fato semântico, publicar parcial, sobrescrever a última revisão íntegra antes de a nova validar, chamar modelo. |

O observador, o inspetor, o diagnóstico, a exportação, a leitura, o Decision 2, o modelo de texto
e a premissa textual **não** são autoridades de escrita; não há outra entrada de estado além de
A1 a A5.

### 4.2 Escrita, validação, transação e falha

- **Validação como porta.** Toda entrada externa — fundação, entrada fixada, comando ou pedido de
  leitura — é validada por esquema, versão e regra de elegibilidade antes de qualquer efeito.
  Falha esperada recusa a operação e vira diagnóstico; não deixa estado pela metade.
- **Lote e publicação.** Cada instante ou lote é fechado em uma transação privada. Só depois de
  validado ele é publicado junto com agenda, fatos, sorteios, saldos e recibos. Não há publicação
  parcial; conflito material dentro de uma fase usa a regra explícita do recurso, e falha
  estrutural ou contábil reverte o instante inteiro.
  O redutor puro das fases, o identificador idempotente de operação e o registro causal estão em
  [transações da vila](<../engineering/village-transactions.md>) e no
  [ADR 0037](<adr/0037-village-transactions.md>) (TEM-04).
- **Avanço e pausa.** Avançar até uma data integra os contadores passivos com resto, acorda no
  primeiro evento ou limiar e fecha cada instante em lote atômico; a pausa do operador só se
  publica entre instantes fechados e o evento posterior ao limite permanece pendente
  ([avanço da vila](<../engineering/village-advance.md>), TEM-05).
- **Idempotência.** Reenviar a mesma operação, com o mesmo identificador e conteúdo, devolve o
  recibo já emitido e não repete o efeito. Conteúdo diferente com a mesma chave é conflito e
  recusa. A recusa também ganha recibo.
- **Leitura sem escrita.** Inspeção, diagnóstico, exportação, replay, leitura e abertura de tela
  não consomem sorteios, não alteram agenda nem criam fato. Pausa do operador só se publica entre
  instantes fechados.
- **Falha e recuperação.** Uma falha de armazenamento, esquema ou contabilidade impede a
  promoção da nova revisão; a anterior permanece legível. Uma divergência na reprodução para no
  primeiro desvio, guarda a prova e restaura em cópia. Versão desconhecida não ganha leitura
  permissiva.
- **Gravação em blocos.** A publicação de A5 grava o arquivo histórico em blocos canônicos
  encadeados por digest, com um manifesto por revisão e um índice atômico de ponteiro, revisões e
  recibos; o manifesto e o índice só se tornam visíveis juntos, e a revisão esperada e a chave de
  idempotência impedem sobrescrita e publicação duplicada. Projeção privada e cache de apresentação
  ficam fora dessa cadeia. O contrato está em
  [armazenamento da vila](<../engineering/village-storage.md>) e no
  [ADR 0045](<adr/0045-village-chunked-storage.md>) (ARQ-03).
- **Ramos.** O corte fixa campanha, ancestral, revisão e confirmação. Os identificadores
  de arquivo e cache são separados das chaves de sorteio. Apenas a história confirmada
  até o corte compõe o prefixo. Consulte [ramos da vila](<../engineering/village-branches.md>)
  e o [ADR 0047](<adr/0047-independent-village-branches.md>) (ARQ-04).
- **Limite técnico.** O orçamento é declarado antes da execução, em unidades de operação do
  perfil (BASE-03). Ao estourar, a operação para, a observação é marcada incompleta e a última
  revisão íntegra fica preservada (§7.5).

### 4.3 O mundo progride sem modelos

A cadeia de avanço é fechada:

```text
fundação (A1)
  → época, calendário e agenda
  → fases do instante com entradas fixadas (A2) e regras e sorteios (A3)
  → fatos, direitos, obrigações, memória privada e recibos
  → publicação atômica (A5)

leitura (observador + Decision 2 + modelo de texto)
  → projeção autorizada → relato → arquivo de leitura
  (sem seta de volta para o estado, sem sorteio, sem agenda)
```

- Nenhuma chamada a provedor de modelo, classificador ou inferência ocorre no avanço, no replay,
  na reconstrução ou na correção. Ausência de chave, falha de rede, recusa do provedor, demora,
  texto hostil, troca de modelo ou desligamento do narrador não mudam estado, agenda, direitos,
  compromissos, hashes nem próximo sorteio.
- Toda saída de modelo é dado não confiável: é validada e, na modalidade de conversa, só vira ato
  candidato ou preset com confirmação das regras; na vila, só vira relato de leitura.
- A autoridade narrativa é **zero**. O Decision 2 pode classificar evidência já estabelecida e
  o modelo de texto pode dar voz ou narrar; nenhum dos dois gera parâmetro cultural, ideia, preço,
  cotação, evolução coletiva, passado, sucessão ou legitimidade.
- A demonstração observável é a do quadro de repetição (§8.5): com narração ligada, desligada,
  lenta, recusada ou trocada, o mesmo ramo mantém estado, agenda e próximo sorteio. O controle
  das portas disponíveis nesta etapa está em
  [independência da narração](<../engineering/independence-control.md>) (BASE-05); VIL-05 e
  RET-05 repetem a mesma comparação com a campanha e a reconstrução, e NAR-07 completa a matriz
  de leitura. O contrato já exige zero inferência no motor.

### 4.4 Estado canônico e dados narrativos

**Dado narrativo** é qualquer conteúdo de sentido aberto — prosa, nome, descrição, título, legenda,
premissa, fala, gesto, relato, texto de modelo — cujo efeito exigiria interpretação semântica. O
estado canônico aceita apenas dados tipados: identificadores estáveis, enumerações fechadas,
inteiros e racionais canônicos, instantes, versões, referências e recibos. Onde a apresentação
precisa de nome ou descrição, isso fica na camada de apresentação, fora das regras e do hash.
Um ato de fala entra no estado como rótulo tipado (ato, tom, tópico, alvos e valores); a frase
dita é apresentação, não estado.

| Origem | Forma permitida | Onde vive | Entra no estado canônico? |
| --- | --- | --- | --- |
| Fundação, entrada fixada e comando | Campos tipados e versão de esquema. | Diário de entradas e revisão publicada. | Sim, pela aplicação das autoridades do §4.1. |
| Estado dos moradores, agenda, instituições, direitos, obrigações, estoques e fatos | IDs, enums, inteiros, instantes, papéis, referências e recibos. | Estado e histórico autorizados. | Sim. |
| Conhecimento privado | Cópia de fato, perspectiva, fonte, fidelidade, aceitação e instante. | Estado de cada morador. | Sim, estruturado; nunca como frase. |
| Nome, descrição, premissa, legenda, fala, gesto, interpretação, relato e cache de leitura | Texto ou campo de apresentação. | Camada de apresentação e arquivo de leitura, fora do histórico. | Não. |
| Inspeção, diagnóstico, exportação e rascunho de busca | Vista derivada ou cópia privada com validade limitada. | Fora do estado autorizado; candidato rejeitado não é publicado. | Não alteram o estado. |

**Nenhum dado narrativo entra no estado.** Validar um campo narrativo no estado é erro de
esquema. Uma legenda ou um relato que afirme um acontecimento não o cria: só as autoridades do
§4.1 escrevem fatos, e um relato sem fato correspondente devolve ficha local ou lacuna, nunca
uma afirmação como ocorrida. Um texto de premissa que tente fixar “a dívida foi paga”, “Fulano
morreu” ou “o casamento acabou” não chega ao motor; se o autor quiser fixar um resultado, deve
fornecê-lo como entrada fixada, âncora ou total de janela tipado, sujeito a validação, e a regra
decide se o resultado é compatível. Na vila não há caminho de premissa textual para presets nem
para fatos (D-20, D-37).

## 5. Fato público, conhecimento privado e relato

### 5.1 As três camadas

| Camada | O que é | Como nasce | Onde vive | Efeito nas decisões futuras |
| --- | --- | --- | --- | --- |
| **Fato público** | Registro consolidado e autoritativo de um evento ou estado, com identidade, tempo, causa, valores, efeitos e recibo. | Escrita de A1–A4 conforme §4.1; predominantemente regra e sorteio. | Histórico da campanha e revisão publicada. | Sim, por regra; é a única base do que as regras podem tratar como ocorrido. |
| **Conhecimento privado** | Cópia estruturada na perspectiva de um morador: fato, fonte, fidelidade, aceitação e tempo; pode ser parcial ou falso. | Percepção, recebimento de fala ou conhecimento inicial tipado; nunca por modelo. | Estado do próprio morador. | Sim, apenas para as decisões desse morador e para a sua leitura. |
| **Relato** | Interpretação solicitada e texto narrativo sobre uma projeção autorizada, com rubrica e corte. | Decision 2 e/ou modelo de texto, sob pedido de um observador. | Arquivo de leitura, fora do histórico. | Não; é saída de apresentação e pode ser reutilizado só nas condições do §6.3. |

### 5.2 Fato público

Fato público é o que a história autorizada afirma ter ocorrido, com identidade estável, instante,
participantes, causa, valores, efeitos e recibos. “Público” opõe-se a **conhecimento privado**:
o fato é autoritativo para regras e reconstrução, não necessariamente sabido por todos. Um
morador só o conhece se tiver cópia privada; a leitura pode restringir campos mesmo a um
observador autorizado.

Fatos públicos não são editados nem removidos. Uma retratação, uma correção ou um novo
testemunho são novos fatos; revisam o conhecimento de quem os recebe, não o fato anterior. Para
uma mesma revisão e um mesmo corte, o fato público é o mesmo para todos os observadores; o que
varia é a projeção a que cada um tem acesso. Onde há versões conflitantes de um relato, a
história registra cada recebimento e a versão conhecida em cada data; a verdade do conteúdo só
é obrigatória quando outra evidência a estabelece.

O formato canônico do arquivo, por campo e com direitos de leitura, causas,
sujeitos e instantes de visibilidade, além da separação entre ocorrência,
percepção, recebimento, versão alegada e linhagem das notícias privadas, está em
[arquivo da vila](<../engineering/village-archive.md>) e no
[ADR 0039](<adr/0039-village-archive-and-projections.md>) (ARQ-01).

### 5.3 Conhecimento privado

O conhecimento privado guarda o que um morador efetivamente recebeu ou percebeu: cópia direta,
fragmento, testemunho, relato contado por alguém, inferência declarada. Cada entrada tem fonte
imediata, fidelidade, tempo e estado de aceitação; versões falsas e retratações são distintas e
conservadas. O morador pode estar enganado sem que o fato público mude.

As regras de decisão de um morador leem apenas seus laços, necessidades, percepções e cópias.
Atribuir a ele um fato que nunca recebeu é vazamento de perspectiva. Nenhum modelo, leitura ou
observador pode escrever uma emoção, crença, intenção ou lembrança para justificar um resultado;
o fato de um morador ter percebido algo precisa ter causa em ato, sinal ou entrada validada. Um
fato conhecido por muitos, ou repetido por um modelo, não se torna automaticamente público; e um
relato público da história não se torna automaticamente conhecido pelos moradores.

A [memória individual](<../engineering/village-episodes.md>) e o
[ADR 0051](<adr/0051-village-private-episodes.md>) definem a leitura dos recibos de
cada morador por instante. Só a projeção pronta entra na decisão. Esquecer um
detalhe mantém o arquivo e as referências das obrigações no livro de contas.

A [revisão privada de crenças](<../engineering/village-claims.md>) compara
versões usando os relatos que esse morador consegue recordar. Cada origem
reconhecida conta uma vez. Ecos anônimos compatíveis compartilham um apoio
incerto. Um empate mantém a dúvida. Só o destinatário que reconhece o vínculo
com o relato anterior aplica uma retratação. O diagnóstico técnico conserva
a origem real, que pode estar oculta para o morador.

### 5.4 Relato

O relato é a saída da leitura de um observador (§6). O Decision 2 responde apenas a perguntas
tipadas sobre evidência já registrada e pode oferecer classificação por dimensão, confiança e
alternativas; a confiança não vira taxa de transição, rótulo único não substitui a ficha
observável, e resposta ausente, recusada ou fora do contrato não é preenchida com zero. O modelo
de texto encena ou narra apenas fatos e perspectivas autorizados, com validação de nomes,
referências, tempo, quantidade, fonte e ato; falha, recusa ou demora levam a uma ficha local
segura.

Relato não é testemunho. Quando um morador conta algo a outro, isso é um ato de fala — portanto
um fato público de que houve fala, com a perspectiva de quem ouviu — e gera conhecimento privado
no ouvinte. O conteúdo contado não se torna fato público pela narração. Já o relato de leitura é
produção de apresentação fora do histórico e não tem autoridade sobre o que ocorreu.

### 5.5 Circulação e persistência

- Só fatos públicos e regras explícitas podem produzir efeitos no mundo; conhecimento privado
  influencia apenas o próprio morador; relato não produz efeito.
- Um rumor recebido fixa a existência da mensagem, não a verdade de seu conteúdo, salvo quando
  outra evidência a estabelece. A retificação restringe-se a quem a recebeu.
- A memória privada tem limites e pode esquecer; o histórico público conserva os fatos do
  período fechado. Esquecer não apaga o fato público; ouvir de novo não cria fato novo.
- Toda leitura de um observador usa a revisão, o corte e a autorização; não existe “leitura
  geral” que revele estado privado alheio.

## 6. Leitura por observador

### 6.1 Pedido, corte e autorização

Um pedido de leitura identifica campanha e ramo, revisão, corte (instante), observador,
perspectiva, autorização e pergunta ou rubrica, além de idioma e formato. A revisão é imutável
e a leitura não recebe alça de escrita, gerador de sorteio nem agenda. O corte fixa o estado de
memória e de permissão que a leitura pode usar.

Ler não inicia recomposição, não troca o foco, não altera o estado e não consome sorteio. Um
intervalo ainda aberto responde “intervalo pendente”; uma observação não pode transformar uma
lacuna em passado. Uma leitura feita anos depois pode contrastar o que um morador pensava com o
que ele soube depois, se a revisão e o corte permitirem; uma fala reencenada no instante do
vencimento continua limitada ao corte daquele instante. Ocorrência, hora da percepção, hora do
relato e revisão do arquivo são datas distintas.

### 6.2 Projeção autorizada

A projeção filtra campos e cópias pelo estado de memória à data do corte. Ordenação e paginação
vêm depois do filtro lógico. Referências internas são substituídas por aliases locais opacos;
contagens de campos omitidos, saltos de identificador, indicação de causa oculta, motivos de
erro e cursores não podem vazar segredo. A saída declara a cobertura, a origem de cada alegação
e o que é incerto ou omitido.

Quando falta autorização, chave, consentimento ou evidência, a leitura devolve uma ficha local
segura com o que é permitido e o motivo; não completa a lacuna com narrativa. Um observador não
obtém acesso ao estado privado de outro morador, à agenda oculta nem à causa privada de uma
decisão que não lhe foi revelada. Duas projeções com os mesmos fatos públicos e diferentes fatos
ocultos sem efeito observável devem ser idênticas.

O esquema de projeções com versão, aliases locais opacos para fatos e notícias,
filtragem por campo e direitos de leitura e omissão de diagnósticos técnicos
está em [arquivo da vila](<../engineering/village-archive.md>) e no
[ADR 0039](<adr/0039-village-archive-and-projections.md>) (ARQ-01).

### 6.3 Reuso, custo e falha

Uma interpretação ou encenação só é reutilizada se coincidirem campanha, ramo, corte, intervalo,
revisão consolidada, hash do conteúdo projetado com versões e proveniência, perspectiva, modo de
leitura, permissões, papel, idioma, rubrica, pergunta, instruções, versão do codec e, quando
houver, provedor, modelo e revisão do prompt. Não há correspondência semântica entre ramos. Uma
chave de cache incompatível força nova leitura; revogação de permissão invalida a entrada.

Pedidos simultâneos da mesma chave compartilham uma execução. Cancelamento depois de a cobrança
ocorrer conserva um recibo por execução, sem duplicar o custo no reenvio; custo ausente fica
**desconhecido**, distinto de zero. Recusa, erro, tempo esgotado, resposta fora do esquema ou
versão incompatível produzem motivos separados e levam à ficha local; nunca a um estado
inventado. O relato é validado contra as alegações e fontes autorizadas; texto que invente
promessa, troque moedas, crie parentesco ou preencha silêncio é recusado.

### 6.4 Leitura sem retroação

Ligar, desligar, trocar, atrasar ou fazer falhar o narrador, o classificador, o cache ou a
exportação não muda estado lógico, agenda, direitos, compromissos, hashes nem próximo sorteio em
cópia. Um segredo que não altera efeitos observáveis não pode aparecer na projeção de quem não
o recebeu, nem no cache. Mudar ano, ramo, modelo, rubrica ou permissão impede reutilização
incompatível. Nenhum vazamento confirmado pode ser promovido; a variante volta à ficha local e
registra o motivo.

## 7. Parâmetros iniciais e demografia

### 7.1 Parâmetros da fundação

| Parâmetro | Contrato | Observação |
| --- | --- | --- |
| População fundadora | 100 a 300 moradores residentes, inclusive. | Faixa fechada de fundação (D-36, D-39); fora dela, A1 recusa. Não é limite posterior. |
| Horizonte da primeira entrega | 50 anos. | Meta de produto; 50 anos de 365 dias são 18.250 dias e 1.576.800.000 segundos inteiros. O calendário civil versionado define as datas. |
| Tempo | Época de origem fixa e segundos inteiros transcorridos. | O tick de 5 s pertence ao encontro local (§3.4), não ao relógio da vila. |
| Fundação | Documento tipado com moradores, locais, instituições, estoques, direitos, obrigações, conhecimento inicial, época, calendário, versões e sementes. | Escrita única de A1; sem texto livre, legenda ou resultado de modelo. |
| Versões e sementes | Versões de regras, presets, esquema, calendário e perfil, e sementes, fixadas por campanha. | Mudar versão ou semente é outra campanha/ramo; não se reescreve o prefixo. |
| Entradas externas | Choques, certificados, âncoras, totais e comandos tipados e validados. | A2; o efeito no estado ocorre pela fase de A3. Não escolhe resultado interno. |
| Demografia posterior | Nascimentos, óbitos, fluxos e trânsito explícitos (§7.2 e §7.3). | Não há teto de população depois da fundação; 305 é válido. |
| Conhecimento inicial | Cópias estruturadas com fonte, perspectiva, fidelidade e tempo. | Produzido na fundação ou por evento; nunca por premissa textual. |
| Limite técnico | Orçamento por perfil e operação, declarado em [village-performance](<../engineering/village-performance.md>) (BASE-03). | Não é número deste contrato nem motivo para apagar morador (§7.5). |
| Campanhas publicadas | Mantidas em suas versões e formatos originais. | Preservação das campanhas, sessões e evidências da modalidade de conversa; sem migração destrutiva. |

A [fundação de VIL-01](<../engineering/village-population.md>) registra os parâmetros,
as referências, os recibos e o bloco de avaliação. O registro de exposição inclui o
trânsito e separa os visitantes conforme o §7.3.

### 7.2 Fundação, nascimentos, óbitos e fluxos

O balanço de moradores de uma localidade é:

```text
R_fim = R_início + N − M + E − S
```

onde `R` é o número de moradores vivos residentes, `N` são nascimentos, `M` são óbitos, `E` são
entradas que constituem residência e `S` são saídas que encerram residência. Cada parcela é um
conjunto de fatos com identidade, causa, instante e recibo. Nascimento cria um identificador novo
e é registrado uma única vez; óbito encerra a agenda e as obrigações cabíveis e preserva o
passado; entrada e saída que mudam a residência têm recibos de fronteira. Visitantes não fazem
parte de `R`; moradores em trânsito fazem parte de `R`, mas não das presenças (§7.3).

A fundação é a única etapa limitada a 100–300 residentes. Depois dela valem nascimentos, óbitos
e fluxos; o motor não impõe a faixa antiga ao saldo vivo. Apenas regras sociais explícitas podem
alterar migração ou permanência; não se move nem se remove uma pessoa para fechar uma conta ou
caber em um banco. Fluxos entre localidades usam recibos da mesma viagem, com débito na origem e
crédito no destino, sem duplicar a pessoa.

### 7.3 População em trânsito

**Presente** é o morador fisicamente na localidade no instante. **Em trânsito** é o morador com
residência reconhecida que se encontra ausente em viagem ou deslocamento declarado. Os dois
estados são explícitos no estado e no cálculo:

```text
R = residentes vivos = presentes + em trânsito
```

Um residente em trânsito não desaparece do saldo: o registro guarda causa, início, destino,
previsão e retorno observado; no retorno, o mesmo identificador volta a presente mediante fato e
recibo. Quem viaja para outra localidade aparece na saída de uma e na entrada da outra, com a
mesma identidade e o mesmo recibo de viagem. Um visitante que não constitui residência é
registrado em conjunto próprio e não altera `R`. O trânsito nunca é uma diferença implícita nem
uma reserva para esconder gente que não fecha o balanço.

### 7.4 O caso 305 e as recusas

**Fundar com 300 pessoas, registrar seis nascimentos, dois óbitos e uma entrada.** O cálculo é
direto: `R_fim = 300 + 6 − 2 + 1 − 0 = 305`. A fundação de 300 está dentro da faixa; os seis
nascimentos criam seis moradores; os dois óbitos encerram dois moradores; a entrada constitui um
morador residente; o resultado aceito é **305**. Se um dos 305 estiver em trânsito, o livro mostra
`R = 305`, `P = 304` e `T = 1`; nem o trânsito altera o total de residentes.

**Tentar cortar o excedente.** A tentativa de remover cinco moradores para voltar a 300 é
recusada. A faixa de 100 a 300 vale na fundação, não como teto permanente; só um óbito, uma
saída que encerra residência ou outra regra explícita reduz o saldo. Um limite técnico não
autoriza exclusão: ele interrompe, registra a observação incompleta e preserva a última revisão
íntegra (§7.5). Se o orçamento acabou, o resultado é “incompleto”, não “população ajustada”.

**Usar uma legenda para criar um evento.** Uma legenda, título, descrição ou frase de relato não
tem autoridade de escrita. Se a legenda diz que alguém morreu, nasceu, pagou ou comprou, nada
disso ocorre no estado a menos que um fato correspondente tenha sido escrito pelas autoridades do
§4.1. Uma leitura posterior não pode apresentar a legenda como prova de ocorrência; quando não
há fato, a resposta é lacuna, ficha local ou intervalo pendente.

### 7.5 Limite técnico e última revisão íntegra

Cada execução declara seus limites por perfil e operação — operações processadas, bytes de
registro e transporte, memória, disco, latência de retomada e custo — conforme a ficha que BASE-03
congela em [village-performance](<../engineering/village-performance.md#10-ficha-de-orçamento>).
O limite é um orçamento de **operações**, não um relógio de parede que decide o
resultado; o instante de parede só interrompe a execução entre instantes fechados.

Ao atingir o limite:

1. **Não publica estado parcial.** O lote ou instante em curso é descartado como candidato; a
   última revisão íntegra continua sendo a publicada.
2. **Registra a interrupção.** O registro informa tarefa, campanha, ramo, revisão, versão do
   esquema e das regras, perfil, sementes, orçamento atingido, ponto de parada, custo observado,
   motivo e a marca de observação incompleta. Conta a tentativa no denominador de custos.
3. **Preserva o retomável.** A última revisão íntegra guarda estado individual recuperável,
   calendário, perfil, compromissos, agenda e diário de fronteira; ela pode ser lida, exportada e
   restaurada em cópia. O pendente é refeito de forma idempotente, sem repetir efeito já
   publicado.
4. **Distingue os resultados.** Esgotar o orçamento é **inconclusivo**; não prova impossibilidade.
   Só a prova suficiente de que o domínio inteiro foi esgotado e a massa é zero declara
   **inviável**, apontando o conflito mínimo. Candidato testemunha descartado não altera o mundo
   nem os próximos sorteios.

Uma interrupção por memória, disco ou tempo não reduz o domínio prometido em silêncio. Se o
detalhe integral exceder o orçamento, a publicação daquela janela não ocorre; a campanha
continua na revisão anterior e o limite vira diagnóstico para a decisão de produto.

## 8. Trajetória, reconstrução e leitura

### 8.1 As três operações

| Operação | O que fixa | O que ainda está livre | O que precisa ser igual | O que pode diferir |
| --- | --- | --- | --- | --- |
| **Trajetória com entradas fixadas** | Fundação, versões, sementes, entradas fixadas, comandos e escolhas já registradas. | Nada no trecho selado; toda escolha futura só existe depois de sorteada e registrada. | Estado canônico, hash, agenda, próximo sorteio e recibos, na mesma versão. | Nada no estado; apresentação e relato ficam em outra camada. |
| **Reconstrução com escolhas livres** | Corte inicial, fatos e totais fixados, âncoras, restrições, versão e orçamento. | Escolhas internas ainda não registradas, com suporte positivo condicionado. | Suporte, massas condicionadas, invariantes e recibos; depois de aceita, a história escolhida. | A história escolhida entre as válidas e os detalhes nunca fixados; o relato. |
| **Leitura por observador** | Campanha, ramo, revisão, corte, perspectiva, autorização e rubrica. | Redação, estilo e continuação narrativa. | Fatos, atribuições, fontes e lacunas autorizadas; estado do mundo preservado. | O texto de um relato regerado; duas leituras válidas diferem na forma. |

### 8.2 Trajetória com entradas fixadas: igualdade exata

A repetição exige **igualdade exata** quando se repete uma trajetória com entradas fixadas: mesma
campanha ou ramo, mesma revisão de origem, mesmas versões de regras, presets, esquema e
calendário, mesmas sementes, mesmas entradas fixadas e comandos com as mesmas chaves causais e
instantes (a ordem de inserção não altera o resultado) e as mesmas escolhas confirmadas. São
iguais o estado canônico, o hash, a agenda, o próximo sorteio, os fatos
públicos, o conhecimento privado, os direitos, os compromissos, os saldos, os recibos e o diário
de fronteira.

- Retomar de uma revisão fechada e pausada reproduz exatamente a continuação, inclusive quando
  a execução foi interrompida e refeita; o lote abandonado não muda o próximo sorteio.
- Um instantâneo confirmado do log reaplica apenas o sufixo posterior, por páginas, e converge
  com a leitura integral para o mesmo hash e o mesmo próximo sorteio; a primeira divergência é
  diagnosticada com o prefixo íntegro (ARQ-02).
- Avançar em partes até a mesma data reproduz o avanço integral: mesmo estado, histórico,
  restos, agenda e próxima chave, com o evento futuro pendente (TEM-05).
- Confirmar uma história aceita — por trajetória direta ou por reconstrução — a torna entrada
  registrada. A partir dali, repeti-la é replay exato daquele ramo; a escolha confirmada não é
  reaberta por leitura, exportação ou nova tentativa.
- Uma divergência na reprodução para no primeiro desvio e é diagnosticada; nunca há tolerância
  entre versões nem sobrescrita silenciosa. Versão desconhecida é recusa antes de alterar o
  arquivo.
- A igualdade exata não exige que uma semente legada produza espontaneamente a sequência
  reconstruída. Ela exige que, dadas as mesmas entradas e escolhas condicionadas registradas, o
  replay produza o mesmo estado e o mesmo próximo sorteio. A semente direta oculta não é
  contrato de igualdade para escolhas livres (R14).
- Trocar o narrador, a leitura, o diagnóstico ou a forma de inspeção não muda a trajetória; essas
  operações não são entradas do motor.

### 8.3 Reconstrução com escolhas livres: várias histórias possíveis

Quando uma escolha interna ainda não foi registrada, o mesmo conjunto de totais e âncoras pode
admitir **várias histórias possíveis**. O contrato exige que:

1. **O suporte e as massas sejam exatos.** Cada continuação admissível tem probabilidade positiva
   proporcional à lei direta, condicionada a todas as restrições, com o mesmo peso das
   observações; uma história válida não pode ser escolhida em distribuição uniforme só porque é
   possível, nem sempre a modal, nem por testemunha única. A escolha é proporcional à massa
   condicionada; massas podem ser representadas em inteiros exatos nos casos pequenos, com
   resíduos e precisão controlados nos demais.
   O caso finito que verifica suporte, massas e direções independentes está em
   [reconstruction-oracle](<../engineering/reconstruction-oracle.md>) e nos
   [artefatos de RET-00](<../../eval/reconstruction/oracle/README.md>).
2. **Nada exija a história oculta.** Uma reconstrução válida pode divergir da trajetória
   selada em campos nunca comprometidos. Uma trajetória testemunha prova existência, não a lei
   condicionada. A escolha condicionada entra no registro com finalidade, evento, suporte, massa,
   resultado, versão e próxima chave, e o replay a reaplica como entrada. A trajetória testemunha
   e os candidatos rejeitados permanecem privados; ela prova existência, não escolhe a história
   definitiva nem garante a distribuição.
3. **A validação seja direta e conjunta.** Cada candidato é montado em cópia privada, sem
   publicar, e passa pela regra direta de cada próxima ação, pela perspectiva de então, por
   saldos, calendário, agenda, eventos obrigatórios, inação e fronteiras. Para efeito externo, o
   componente inteiro afetado precisa de extensão conjunta ou de simulação direta antes de
   confirmar; certificados locais isolados não bastam. A ordem das leituras e o número de
   trabalhadores não selecionam o primeiro resultado por corrida.
4. **A publicação seja atômica e a história aceita, estável.** Confirmadas as revisões das
   localidades implicadas, o diário de fronteira e os recibos, troca-se a raiz em uma operação
   conjunta. A partir daí, a história aceita é exata a cada retorno e não é reaberta por uma
   leitura posterior nem por uma nova semente. Uma evidência nova que a contrarie não reescreve
   o aceito: aponta o conflito e, se cabível, recomputa a menor janela ainda aberta.

Se o orçamento acabar antes de uma história válida, o resultado é **inconclusivo**: preserva-se
a revisão anterior, registra-se a tentativa e o custo, e o domínio continua em avaliação. Só se
o domínio inteiro for esgotado com massa zero há **inviabilidade provada**, com o núcleo mínimo
do conflito. Nunca se fabrica um parente, uma transação, um bem ou uma emoção para fechar o
saldo, e nenhuma escolha já fixada por fato ou compromisso é tratada como livre.

### 8.4 Leitura por observador: sem igualdade de prosa

A leitura não faz parte da trajetória. Duas leituras da mesma revisão, com o mesmo corte, a mesma
perspectiva, a mesma autorização e a mesma rubrica devem concordar nos **fatos, fontes,
atribuições e lacunas** autorizados, e deixar o estado do mundo exatamente igual. O texto pode
ser diferente quando regerado sem cache; se o cache exato do §6.3 for usado, os bytes podem ser
os mesmos. Um relato mal formado, hostil ou infiel às fontes é recusado e cai na ficha local;
nunca se torna fato, conhecimento privado ou escolha registrada.

O relato pedido dez anos depois de um episódio é permitido como leitura sobre a revisão e o corte
do pedido; não é permitido inserir informação nova na memória de um instante passado, nem
transformar uma versão de outro observador em fato público. Desligar todos os modelos deixa o
mesmo histórico e as mesmas escolhas; o que falta é só apresentação.

### 8.5 Quadro de repetição

| Situação repetida | O que se compara | Igualdade exigida? | O que pode diferir |
| --- | --- | --- | --- |
| Replay de trajetória selada ou retomada de revisão fechada | Estado, hash, agenda, próximo sorteio, fatos, direitos, recibos. | **Sim, exata**, com as mesmas versões, sementes, entradas e escolhas registradas. | Nada no estado; a apresentação externa. |
| Reconstrução do mesmo intervalo com os mesmos totais e âncoras | Suporte, massas condicionadas, invariantes e recibos. | **Sim** para suporte e massas; **não** para a história entre as válidas antes de aceitar. | A escolha de história possível com massa positiva; depois de aceita, a história escolhida é fixa. |
| Mesma revisão aceita revisitada | Fatos, identidades, saldos, direitos e agenda. | **Sim**, exata; o histórico aceito permanece estável. | Relatos regerados e forma de apresentação. |
| Leitura repetida da mesma revisão, corte, perspectiva e rubrica | Fatos, fontes e lacunas autorizados; estado do mundo. | **Sim** para o que é autorizado; **não** para a prosa. | Redação, estilo e continuação narrativa; cache exato pode repetir os bytes. |
| Mundo com narração ligada, desligada, recusada, lenta ou com outro modelo | Estado, agenda, direitos, compromissos, hashes e próximo sorteio. | **Sim**, exata; a leitura não é entrada. | A apresentação e a disponibilidade do relato. |
| Mesma campanha com versão, semente ou entrada fixada diferente | Estado, hashes, fatos e agenda. | Não se exige igualdade; é outra trajetória ou outro ramo. | Tudo o que a regra determinar; a primeira divergência é registrada. |
| Ramificação a partir de um passo | Prefixo até o passo escolhido. | **Sim** para o prefixo; sufixo é livre. | O sufixo a partir do passo da ramificação. |
| Execução interrompida por limite técnico | Última revisão íntegra e recibos do que foi feito. | A revisão anterior é preservada; nenhum estado parcial é promovido. | A observação incompleta e o custo; a retomada refaz o lote abandonado. |

## 9. Dois exemplos narrados de uma cobrança

Os exemplos são ilustrativos, com números didáticos; não são uma campanha executada. A vila de
exemplo foi fundada com 300 residentes. Os nomes são apresentação. Em ambos os casos, a cobrança
é uma obrigação de 7 unidades devida por Damião a Carla, com salário contratado de 9 para
Damião e caixa inicial zero.

### 9.1 Cobrança sem jogador — trajetória com entradas fixadas

A fundação registra, por A1, os dois domicílios, o contrato de trabalho de 9, a obrigação de 7
com vencimento no fim do dia 15, a época, o calendário, a versão das regras, as sementes e o
perfil. Nenhum jogador controla Damião e nenhuma porta de modelo é chamada. A vila pode ser
observada, mas observação não é entrada nem pausa.

Nos dias 1 a 14, o motor avança pelas fases com as regras de rotina. No instante do fim do dia
15, a ordem é a do §3.4:

| Fase do instante | O que a regra faz | Escrita | Estado observável |
| --- | --- | --- | --- |
| Fechar intervalos e liberar reservas | Nada além da rotina fecha o dia. | A3 | Saldo de Damião zero; obrigação ainda pendente. |
| Aplicar choques e elegibilidade | Nenhuma entrada fixada nova. | A2 sem registro; A3 confere | Elegibilidade da transferência salarial válida. |
| Liquidar transferências válidas | O salário contratado de 9 é liquidado no fechamento do dia 15. | A3 | Caixa de Damião: 0 → 9; recibo do salário. |
| Apurar obrigações vencidas | A dívida de 7 vence e é debitada. | A3 | Caixa de Damião: 9 → 2; caixa de Carla recebe 7; obrigação quitada; mora zero; recibo da cobrança. |
| Congelar leitura, recolher intenções e arbitrar | Nenhuma intenção nova relevante; a vista do instante é congelada. | A3 | Uma única ordem de eventos; nenhum efeito de modelo. |
| Publicar o instante | O instante fechado vira revisão. | A5 | Nova revisão íntegra, com hash, agenda e os recibos acima. |

Os fatos públicos do instante são o contrato de trabalho, o recibo do salário, o recibo da
cobrança e a quitação de 7; o saldo de Damião termina em 2 e o de Carla recebe 7. O conhecimento
privado de cada um registra o que percebeu ou recebeu; os demais moradores só sabem se
receberam um relato. Nenhum relato foi pedido, então o arquivo de leitura está vazio. A cobrança
aconteceu **sem jogador**, sem pausa global, sem rede, sem chave e sem chamada a qualquer
modelo. Se houvesse um encontro local com Damião controlado manualmente, só esse encontro
pausaria; o vencimento na agenda continuaria.

Um segundo contraste mostra por que a ordem importa. Se o salário fosse fixado para o segundo
seguinte, não para o fechamento do dia 15, a obrigação vencida seria apurada antes do recebimento
e a mora já estaria registrada; o pagamento posterior não apagaria esse fato, ainda que os saldos
finais fossem 2 e 7. As duas campanhas têm os mesmos totais, mas histórias diferentes: cada uma
só é reproduzida com igualdade exata quando suas entradas fixadas e a ordem das fases são as
mesmas (§8.2).

O fechamento demográfico do primeiro ano registra seis nascimentos, dois óbitos e uma entrada,
todos com fato, identidade e causa. O saldo de residentes passa de 300 a 305: `300 + 6 − 2 + 1
= 305`. Nenhum deles é removido para voltar a 300; a faixa 100–300 só valeu na fundação (§7.2 e
§7.4).

### 9.2 Cobrança reconstruída e relatada dez anos depois

Considere agora uma variante ilustrativa em que o intervalo ficou **fora de foco**. Ao voltar, a
evidência externa fixa os totais da janela: o contrato de 7, o salário de 9, o recibo do
pagamento de 7, o saldo final 2 e nenhum outro fluxo. O instante exato do salário em relação ao
vencimento não foi observado. Para A4, há **duas histórias possíveis** com suporte positivo: em
H1, o salário foi liquidado antes da apuração e não houve mora; em H2, o salário chegou um
segundo depois da apuração, que registrou a mora; o pagamento posterior não apagou esse fato.
Suponha, apenas para o exemplo,
que as massas condicionadas sejam 3/4 para H1 e 1/4 para H2. A escolha não é uniforme, não é
sempre a modal e não é decidida pela primeira testemunha; é um sorteio condicionado às âncoras,
registrado como suporte {H1, H2}, massas 3/4 e 1/4, finalidade, versão e resultado.

A reconstrução roda em cópia privada, valida as duas histórias pelas regras diretas, pela
perspectiva de cada morador, pelos saldos, agenda e eventos obrigatórios, e confirma a raiz em
conjunto com os recibos e o diário de fronteira. Se o sorteio desta tentativa escolher H2, a
revisão aceita passa a ter o fato da mora, ainda que a trajetória direta em outro ramo tivesse
H1. Isso é permitido: a igualdade exigida era a do suporte e das massas, não a da história
oculta; depois de aceita, H2 é história fixada e qualquer retorno a ela reproduce H2 com
igualdade exata. Se o orçamento tivesse acabado antes da validação, a revisão anterior ficaria
no lugar, a tentativa seria registrada como inconclusiva e nenhum efeito externo seria publicado
(§8.3). A história aceita do intervalo, incluindo o balanço demográfico, tem **305
residentes** — 300 iniciais, 6 nascimentos, 2 óbitos e 1 entrada — e não abre exceção para
apagar moradores.

Dez anos depois do vencimento, uma leitura é pedida sobre aquela cobrança. O pedido fixa ramo,
revisão aceita, corte do pedido, observador, autorização, idioma e rubrica:

- **Arquivista com autorização integral.** Recebe uma projeção dos fatos públicos: contrato,
  salário, recibo de 7, quitação e, na história aceita, o fato da mora; os recibos e a revisão
  aceita mostram a origem dos fatos, mas a trajetória testemunha e os candidatos descartados
  permanecem privados. O relato pode dizer “a dívida foi paga; na história aceita
  houve mora registrada antes do salário”. Nada no estado muda. Desligar o Decision 2 e o modelo
  de texto reduz o relato à ficha local com os mesmos fatos; os hashes, a agenda e o próximo
  sorteio continuam iguais.
- **Vizinha que só ouviu um relato.** A projeção contém apenas o que ela recebeu e sua fonte.
  O relato pode dizer “Damião me disse que pagou”, mas não certifica o pagamento nem mostra a
  mora que ela nunca recebeu. Se ela perguntar se Damião “realmente pagou”, a
  leitura devolve a lacuna ou a atribuição, nunca um fato novo.
- **Damião, anos depois.** Sua leitura usa o que ele viveu e recebeu, e o corte do pedido; pode
  contrastar o que sabia antes com o que soube depois, mas não pode inserir no ano do vencimento
  uma informação que só obteve anos mais tarde. O que ele imaginava sobre Carla não se torna
  leitura autorizada do pensamento dela.

Uma fala reencenada no instante do vencimento continua limitada ao corte daquele instante. Uma
legenda produzida nessa leitura que afirmasse “houve mora” sem o fato correspondente na revisão
aceita seria rejeitada; o máximo que ela poderia fazer é nomear a hipótese como não confirmada.
O relato pedido dez anos depois está resolvido por §5.4, §6.1 a §6.4 e §8.4: ele lê uma revisão e
um corte, não escreve, não consome sorteio e não confunde a passagem do tempo com permissão para
mudar o passado.

### 9.3 O que os exemplos fixam

| Pergunta | Resposta observável |
| --- | --- |
| Quem agiu na cobrança sem jogador? | A regra e o sorteio do motor, na ordem de fases; nenhuma porta de modelo, nenhum jogador obrigatório. |
| O que a vila guarda? | Fatos públicos com identidade, tempo, causa, valores e recibos; conhecimento privado de cada morador; relato só na leitura. |
| Quem pode mudar o passado? | Ninguém: fatos aceitos não são editados; correções e retratações são fatos novos; a leitura fica fora do histórico. |
| Quando repetir exige igualdade exata? | Na trajetória selada, na revisão fechada e na história aceita, com mesmas versões, sementes, entradas e escolhas registradas (§8.2 e §8.5). |
| Quando há várias histórias possíveis? | Em escolhas ainda livres na reconstrução, com suporte e massas condicionados; depois de aceita, a história é fixa (§8.3 e §8.5). |

## 10. As 20 escolhas: evidência futura e limite

As 20 escolhas de produto estão em [village-vision](<../planning/village-vision.md>) e no
[ROADMAP](<../../ROADMAP.md#decisões>). A coluna de evidência aponta a tarefa futura que pode
refutar ou confirmar o comportamento; a coluna de limite registra o que este contrato **não**
garante e o que não pode ser concluído antes dessa evidência.

| Escolha | Evidência futura | Limite |
| --- | --- | --- |
| **01 · Finalidade** — a mesma história sustenta jogos, fantasia e crônicas. | USO-05 | O contrato não promete adoção externa nem naturalidade; cada uso lê projeções autorizadas do mesmo ramo, sem reescrever a história. |
| **02 · Autoridade** — a simulação evolui sem porta de modelo narrativo. | BASE-05, NAR-07 | Provar que ligar, desligar ou trocar o narrador preserva estado, agenda e próximo sorteio; não impede que a leitura use modelos. |
| **03 · Escalas** — cidade por pessoa, estado e país por transições, planeta por populações. | MUN-03 | Só a localidade em foco é detalhada; a agregação das escalas superiores não está demonstrada e precisa de extensão conjunta (REG-03). |
| **04 · Fora de foco · B** — totais agregados e atribuição individual em aberto até o retorno. | REG-03, RET-02 | Atribuir acontecimentos depois exige história compatível com todas as restrições; o retorno pode ser inconclusivo e não cria efeito externo sem prova. |
| **05 · Reconstrução · C** — recompor o cotidiano e conferir o caminho até o estado conhecido. | RET-00, RET-04, RET-07 | Vários passados válidos podem existir; o contrato não garante cobertura nem taxa de acerto exato para cinquenta anos (R14). |
| **06 · Aprendizado · C** — aprender de baixo para cima, revalidar e fixar versão. | APR-05, MUN-01 | Aprender com histórias diretas não valida passado oculto; treino, versões candidatas e campanha aberta ficam separados. |
| **07 · Calibração** — referências históricas de renda, população, poder, guerra, coerção e escravidão, com lacunas. | HIS-01, PAI-02, PAI-03 | A comparação mede plausibilidade, não prova a regra; lacunas e casos fora do universo de observação têm tratamento explícito. |
| **08 · Plausibilidade · C** — medir distribuições de histórias e consequências técnicas. | VIL-06, HIS-05, MUN-05 | Disponibilidade de uma técnica, adoção e efeito são desfechos distintos; o contrato não promete que a inovação seja adotada nem que o ganho se difunda. |
| **09 · Instituições** — a organização do poder antecede o rótulo. | POD-02, NAR-02 | Rótulo é relato, nunca causa; poder, sucessão e legitimidade precisam de mandato, capacidade e consequência registrados. |
| **10 · Narrativa · C** — interpretação sob demanda, reutilizada só com evidência e perspectiva. | NAR-03 | A interpretação não altera estado; o reuso exige campanha, ramo, corte, revisão, projeção, rubrica e versão compatíveis; sem cache o texto pode variar. |
| **11 · Conversa · C** — conteúdo, intenção, omissão e leituras distintas antes das palavras. | DIL-01 | Registrar atos e leituras não mede naturalidade nem prova teoria da mente; intenção não se deduz de escolha sem alternativa. |
| **12 · Teoria da mente · C** — profundidade variável e limite computacional. | MEN-01 | Inferir a mente alheia é hipótese privada com custo; nunca vira fato público nem lê o estado mental de outro. |
| **13 · Reflexão · C** — uma preocupação pode voltar à rotina e mudar decisões. | PSI-08 | O retorno de uma preocupação é oportunidade de decisão, não garantia de arrependimento ou mudança; não se escreve emoção para explicar desfecho. |
| **14 · Antecipação · C** — imaginar futuros imperfeitos sem consumir o futuro. | MEN-03 | Planos usam cópias privadas e não gastam sorteios futuros; um plano coerente pode falhar e não fixa o resultado. |
| **15 · Planos e risco · C** — planejar, aprender e ponderar inteligência, experiência, coragem, estresse, importância e inação. | MEN-04, MEN-07 | Esperar é alternativa, mas preferência não se deduz de escolha sem alternativa; o orçamento de busca é limitado e pode faltar evidência. |
| **16 · Princípios · C** — ruptura excepcional, culpa, reparação e mudança duradoura. | MEN-05, DIL-02 | Ruptura é excepcional e não obrigatória; reparação não apaga o fato nem impõe perdão; confiança não vem automaticamente. |
| **17 · Desejos · C** — predisposição, infância, cultura e experiência geram moradia, posses e lazer. | PSI-04, PSI-06, PSI-07 | Desejos podem não se realizar; recursos e instituições limitam; desejos são privados e não são parâmetros culturais escritos por modelo. |
| **18 · Corpo · B** — biologia por sistemas, cuidado, reprodução, hábitos, envelhecimento e morte. | VID-07 | Fisiologia de órgão fica fora; taxas são hipóteses a documentar; um balanço demográfico não prova saúde individual. |
| **19 · Economia · C** — economia emergente, bens relevantes, recursos comuns, propriedade, posse, uso e apego. | ECO-09 | Preços, renda e concentração são resultados das regras e trocas, não escritas por narrador; a identidade contábil não prova bem-estar. |
| **20 · Entrega · B** — uma vila de 100 a 300 habitantes por 50 anos. | VIL-07 | A faixa vale na fundação; 305 depois de nascimentos, óbitos e fluxos é válido; a viabilidade e o custo de cinquenta anos ainda precisam ser medidos. |

## 11. Casos de teste

Os casos da lista de testes do prompt são tratados no contrato nas seções abaixo. Eles são casos
de revisão documental; os testes de implementação pertencem às tarefas que construírem cada
regra.

| Caso | Resolução no contrato | Seção que resolve |
| --- | --- | --- |
| **Cobrança sem jogador** | O vencimento é apurado na ordem de fases por A3 e publicado por A5; a ausência de jogador não pausa agenda nem cria obrigação de entrada. Não há chamada a modelo na cadeia; a cobrança é um fato do motor. | §2.2 (D-11), §4.3, §7.5, §9.1 |
| **Relato pedido dez anos depois** | A leitura fixa ramo, revisão, corte, perspectiva e autorização; usa somente fatos e conhecimento permitidos; não altera estado, agenda ou sorteios; não insere informação nova em memória antiga; sem autorização devolve ficha local. | §5.2 a §5.4, §6.1 a §6.4, §8.4, §9.2 |
| **Premissa textual tentando fixar um resultado** | Texto livre não é entrada da vila: não vira preset, fato, emoção, dívida ou morte. Se o autor quiser fixar um resultado, precisa de entrada fixada, âncora ou total de janela tipado e validado; ainda assim a regra decide a compatibilidade. | §2.2 (D-20, D-21), §4.4, §7.1, §8.3 |
| **Fundar com 300, registrar seis nascimentos, dois óbitos e uma entrada** | `R_fim = 300 + 6 − 2 + 1 = 305`; cada evento tem identidade, causa e recibo; a faixa 100–300 vale só na fundação; o trânsito é mostrado à parte e não altera `R`. | §7.1, §7.2, §7.4, §9.1, §9.2 |
| **Tentar cortar o excedente** | Recusa: não existe teto posterior à fundação; só óbito, saída que encerra residência ou regra explícita reduz o saldo. Limite técnico interrompe e registra observação incompleta, sem apagar moradores. | §7.2, §7.4, §7.5 |
| **Usar uma legenda para criar um evento** | Legenda e relato têm zero autoridade de escrita; só fatos escritos pelas autoridades do §4.1 alteram o estado. A leitura sem fato correspondente devolve lacuna ou ficha local, não ocorrência. | §4.1, §4.4, §5.4, §7.4, §9.2 |

## 12. Referências, preservação e reversão

### 12.1 Referências normativas

- [Produto, §9](<../product.md#9-direção-de-produto-para-a-vila>), [decisões D-36 a D-43](<../planning/decisions.md>),
  [ADR 0033](<adr/0033-village-and-world.md>) e [ROADMAP](<../../ROADMAP.md>), incluindo o
  [contrato de execução](<../../ROADMAP.md#contrato-de-execução>) e [P00](<../../ROADMAP.md#p00>).
- [Transações atômicas da vila](<../engineering/village-transactions.md>) e
  [ADR 0037](<adr/0037-village-transactions.md>) (TEM-04).
- [Livros de recursos, moeda e obrigações da vila](<../engineering/village-ledgers.md>) e
  [ADR 0043](<adr/0043-village-ledgers.md>) (LAR-04).
- [Rotinas da vila](<../engineering/village-routines.md>) e
  [ADR 0049](<adr/0049-village-routines.md>) (LAR-06), com o
  [caso reproduzível](<../../eval/village/routines/README.md>).
- [Primeiro mês de autonomia](<../engineering/village-first-month.md>) e
  [ADR 0055](<adr/0055-village-first-month.md>) (LAR-07), com os
  [quatro resultados do protocolo E1](<../evaluation/2026-12-22-lar-07-first-month.md>).
- [Necessidades da vila](<../engineering/village-needs.md>) e
  [ADR 0053](<adr/0053-village-needs.md>) (VID-02), com o
  [caso reproduzível](<../../eval/village/needs/README.md>).
- [Capacidade funcional e cuidado](<../engineering/village-health.md>) e
  [ADR 0056](<adr/0056-village-health.md>) (VID-03), com o
  [caso reproduzível](<../../eval/village/health/README.md>).
- [Nascimentos e cuidado](<../engineering/village-births.md>) e
  [ADR 0060](<adr/0060-village-births.md>) (VID-05), com o
  [ensaio de retomada](<../evaluation/2026-12-22-vid-05-village-births.md>).
- [Emoções e estresse](<../engineering/village-emotions.md>) e
  [ADR 0057](<adr/0057-village-emotions.md>) (PSI-03), com o
  [ensaio de recuperação](<../evaluation/2026-12-22-psi-03-village-emotions.md>).
- [Reflexão privada](<../engineering/village-reflections.md>) e
  [ADR 0064](<adr/0064-village-reflections.md>) (PSI-08), com o
  [ensaio de ruminação](<../evaluation/2026-12-22-psi-08-village-reflections.md>).
- [Avanço da vila](<../engineering/village-advance.md>) e
  [ADR 0038](<adr/0038-village-advance.md>) (TEM-05).
- [Encontros locais](<../engineering/village-encounters.md>) e
  [ADR 0046](<adr/0046-village-local-encounters.md>) (LAR-03), com o
  [caso reproduzível](<../../eval/village/encounters/README.md>).
- [Direitos de moradia da vila](<../engineering/village-rights.md>) e
  [ADR 0048](<adr/0048-village-housing-rights.md>) (LAR-05).
- [Inventário econômico](<../engineering/village-economy.md>) e
  [ADR 0054](<adr/0054-village-economy.md>) (ECO-01), com o
  [ensaio dos dois lares](<../evaluation/2026-12-22-eco-01-village-economy.md>).
- [Contratos e folha](<../engineering/village-payroll.md>) e
  [ADR 0062](<adr/0062-village-payroll.md>) (ECO-03), com a
  [verificação de salários](<../evaluation/2026-12-22-eco-03-village-payroll.md>).
- [Produção da oficina](<../engineering/village-production.md>) e
  [ADR 0058](<adr/0058-village-production.md>) (ECO-02), com o
  [ensaio da cadeia do grão](<../evaluation/2026-12-22-eco-02-village-production.md>).
- [Memória individual](<../engineering/village-episodes.md>) e
  [ADR 0051](<adr/0051-village-private-episodes.md>) (PSI-01), com a
  [verificação dos episódios](<../evaluation/2026-12-22-psi-01-village-episodes.md>).
- [Crenças e correções](<../engineering/village-claims.md>) e
  [ADR 0052](<adr/0052-village-private-claims.md>) (PSI-02), com a
  [retratação de E1](<../evaluation/2026-12-22-psi-02-village-claims.md>).
- [Hipóteses sobre terceiros](<../engineering/village-inference.md>) e
  [ADR 0066](<adr/0066-village-inference.md>) (MEN-01), com a
  [verificação do limite e das pistas](<../evaluation/2026-12-22-men-01-village-inference.md>).
- [Pontos de restauração e replay incremental](<../engineering/village-checkpoints.md>) e
  [ADR 0041](<adr/0041-village-checkpoints.md>) (ARQ-02), com o
  [arquivo de exemplo](<../../eval/village/checkpoints/README.md>).
- [Estágios de vida](<../engineering/village-life-stages.md>) e
  [ADR 0044](<adr/0044-village-life-stages-and-functional-capacity.md>) (VID-01).
- [Filiação e família de criação](<../engineering/village-family.md>) e
  [ADR 0050](<adr/0050-village-family.md>) (VID-04), com a
  [verificação de parentesco](<../evaluation/2026-12-22-vid-04-village-family.md>).
- [Armazenamento local em blocos](<../engineering/village-storage.md>) e
  [ADR 0045](<adr/0045-village-chunked-storage.md>) (ARQ-03), com a
  [verificação do armazenamento](<../evaluation/2026-12-19-arq-03-village-storage.md>).
- [Protocolo de medição e orçamento](<../engineering/village-performance.md>) (BASE-03) e a
  [ficha de orçamento](<../../eval/village/performance/budget-sheet.json>), com as hipóteses de
  R16/R05 e as regras de reporte, censura e reserva.
- [Independência da narração](<../engineering/independence-control.md>) (BASE-05) e o
  [manifesto do controle](<../../eval/independence/manifest.json>), com a mesma comparação para
  a saída e a volta.
- [Oráculo finito de reconstrução](<../engineering/reconstruction-oracle.md>) (RET-00) e os
  [artefatos em eval/reconstruction/oracle](<../../eval/reconstruction/oracle/README.md>), com
  o [contrato para APR-01](<../../eval/reconstruction/oracle/apr-01-contract.md>).
- [Síntese da pesquisa](<../planning/research-findings.md>) e as seções
  [R04](<../studies/AI-Fantasy-Pesquisa.md#r04--como-avançar-o-tempo-e-resolver-disputas>),
  [R14](<../studies/AI-Fantasy-Pesquisa.md#r14--é-possível-voltar-dez-anos-depois-e-descobrir-o-que-cada-pessoa-fez>)
  e [R15](<../studies/AI-Fantasy-Pesquisa.md#r15--o-que-cada-narrador-pode-saber>) do estudo.
- Contratos preservados: [modelo de simulação](<simulation-model.md>),
  [atos de conversa](<dialogue-acts.md>), [presets](<presets.md>),
  [integração de IA](<ai-integration.md>), [arquitetura](<overview.md>) e
  [avaliação](<../engineering/evaluation.md>).
- Evidência da rodada anterior: [relatório de 17/12](<../evaluation/2026-12-17.md>),
  [coortes integradas](<../evaluation/2026-12-17-composed-social-cohorts.md>), `eval/golden`,
  `eval/social` e a [linha de base da vila](<../engineering/village-baseline.md>).

### 12.2 Preservação, limites e reversão

- **Preservado:** as campanhas publicadas da modalidade de conversa, seus formatos e leitores,
  as evidências de 17/12/2026, os números de referência e a rubrica humana pendente. Nenhuma
  campanha publicada é migrada, reescrita ou reinterpretada por este contrato.
- **Limites:** este documento fixa o contrato observável, não a implementação nem resultados de
  cinquenta anos. O protocolo e a ficha de orçamento estão em
  [village-performance](<../engineering/village-performance.md>) (BASE-03); formatos de arquivo,
  esquemas definitivos e calibração pertencem às tarefas de P01 a P17. O oráculo de RET-00
  cobre apenas domínios pequenos e não antecipa a vila nem cinquenta anos. O parecer de
  viabilidade de longo prazo continua aberto; a vila ainda não foi implementada.
- **Reversão:** reverter o PR que introduziu este contrato restaura os documentos anteriores sem
  dados migrados, sem alteração de código e sem perda de campanha. Se uma escolha futura alterar
  sessões antigas ou exigir narrador para avançar, a aplicação é bloqueada: separam-se as
  modalidades, registra-se a divergência e repete-se o caso afetado.

### 12.3 Evidência dos critérios de aceite

| Critério de BASE-01 | Onde está |
| --- | --- |
| Cada autoridade de escrita aparece uma vez; o mundo progride sem modelos. | §4.1 (tabela única A1–A5), §4.2, §4.3 |
| Cada uma das 20 escolhas aponta a uma evidência futura e a um limite. | §10 |
| O resultado é 305 e nenhum dado narrativo entra no estado. | §4.4, §7.2, §7.4, §9.1, §9.2, §11 |
| O contrato especifica igualdade exata e várias histórias possíveis. | §8.2, §8.3, §8.5, §9.3 |
| Matriz por modo e dois exemplos narrados de uma cobrança. | §2.2, §2.3, §9.1, §9.2 |
