# ADR 0033 — Coordenar a vida de uma vila e separar sua narração

- **Status** — Proposto. A direção de produto foi escolhida. O contrato observável está em
  [village.md](<../village.md>) (BASE-01, 2026-12-18); a implementação e os ensaios seguem nas
  tarefas do roteiro. O protocolo de medição e orçamento está em
  [village-performance.md](<../../engineering/village-performance.md>) (BASE-03, 2026-12-18); as
  hipóteses e os controles históricos, em
  [validação histórica](<../../engineering/historical-validation.md>) (BASE-04, 2026-12-18); o
  catálogo de fontes, licenças e lacunas, em [fontes históricas](<../../engineering/historical-sources.md>)
  (HIS-01, 2026-12-18); as máscaras, os conversores versionados e as partições seladas, em
  [harmonização histórica](<../../engineering/historical-harmonization.md>) (HIS-02, 2026-12-18);
  o oráculo finito de reconstrução, em
  [reconstruction-oracle.md](<../../engineering/reconstruction-oracle.md>) (RET-00, 2026-12-18).
  O controle das portas de IA disponíveis, da prosa e do cache está em
  [independência da narração](<../../engineering/independence-control.md>) (BASE-05, 2026-12-18).
  O tempo civil versionado e a identidade estável da vila estão no
  [ADR 0034](<0034-village-civil-time-and-identities.md>) e em
  [tempo civil e identidade estável](<../../engineering/village-time.md>) (TEM-01, 2026-12-19).
  Os sorteios endereçados e os domínios isolados estão em
  [sorteios endereçados](<../../engineering/village-draws.md>) e no
  [ADR 0035](<0035-village-addressed-draws.md>) (TEM-02, 2026-12-19).
  A agenda lógica, o cancelamento e as cascatas estão em
  [agenda lógica](<../../engineering/village-schedule.md>) e no
  [ADR 0036](<0036-village-schedule.md>) (TEM-03, 2026-12-19).
  As transações atômicas, a arbitragem de pedidos e o registro causal estão em
  [transações da vila](<../../engineering/village-transactions.md>) e no
  [ADR 0037](<0037-village-transactions.md>) (TEM-04, 2026-12-19).
  O avanço até uma data, os contadores passivos com restos e a referência de passos curtos
  estão em [avanço da vila](<../../engineering/village-advance.md>) e no
  [ADR 0038](<0038-village-advance.md>) (TEM-05, 2026-12-19).
  O arquivo canônico de fatos, as cópias privadas e as projeções versionadas
  estão em [arquivo da vila](<../../engineering/village-archive.md>) e no
  [ADR 0039](<0039-village-archive-and-projections.md>) (ARQ-01, 2026-12-19).
  O índice de recibos e as projeções de memória individual estão em
  [memória da vila](<../../engineering/village-episodes.md>) e no
  [ADR 0051](<0051-village-private-episodes.md>) (PSI-01, 2026-12-22).
  A revisão privada de versões, ecos e retratações está em
  [crenças da vila](<../../engineering/village-claims.md>) e no
  [ADR 0052](<0052-village-private-claims.md>) (PSI-02, 2026-12-22).
  Os instantâneos versionados, o log por páginas, o manifesto confirmado e a
  retomada que reaplica só o sufixo estão em
  [checkpoints da vila](<../../engineering/village-checkpoints.md>) e no
  [ADR 0041](<0041-village-checkpoints.md>) (ARQ-02, 2026-12-19).
  A fundação de moradores, domicílios, parentesco e locais funcionais está em
  [fundação da vila](<../../engineering/village-foundation.md>) e no
  [ADR 0040](<0040-village-foundation-and-households.md>) (LAR-01, 2026-12-19).
  Os livros de recursos, moeda e obrigações financeiras estão em
  [livros da vila](<../../engineering/village-ledgers.md>) e no
  [ADR 0043](<0043-village-ledgers.md>) (LAR-04, 2026-12-19).
  Os estágios de vida, a capacidade funcional, a dependência de cuidados e as
  datas aproximadas estão em
  [estágios de vida](<../../engineering/village-life-stages.md>) e no
  [ADR 0044](<0044-village-life-stages-and-functional-capacity.md>) (VID-01, 2026-12-19).
  A ascendência, os papéis de criação e as sensibilidades iniciais estão em
  [família na vila](<../../engineering/village-family.md>) e no
  [ADR 0050](<0050-village-family.md>) (VID-04, 2026-12-22).
  As visitas, a presença, a mudança de local com indisponibilidade e os encontros com
  atenção própria estão em [visitas da vila](<../../engineering/village-visits.md>) e no
  [ADR 0042](<0042-village-visits-and-local-encounters.md>) (LAR-02, 2026-12-19).
  Os direitos de moradia, uso, posse e título, as transições de ocupação e as
  notícias separadas da data de efeito estão em
  [direitos de moradia](<../../engineering/village-rights.md>) e no
  [ADR 0048](<0048-village-housing-rights.md>) (LAR-05, 2026-12-19).
  A gravação local em blocos canônicos, o índice atômico, a revisão esperada e a
  separação entre histórico, projeção privada e cache de apresentação estão em
  [armazenamento da vila](<../../engineering/village-storage.md>) e no
  [ADR 0045](<0045-village-chunked-storage.md>) (ARQ-03, 2026-12-19).
  O adaptador puro do encontro, a continuação serializável, a projeção de participantes e o
  intercalamento de eventos externos estão em
  [encontros locais](<../../engineering/village-encounters.md>) e no
  [ADR 0046](<0046-village-local-encounters.md>) (LAR-03, 2026-12-19).
  A escolha entre trabalho, descanso, alimentação e lazer está em
  [rotinas da vila](<../../engineering/village-routines.md>) e no
  [ADR 0049](<0049-village-routines.md>) (LAR-06, 2026-12-22).
  A ligação entre necessidades, estoque e interrupções está em
  [necessidades da vila](<../../engineering/village-needs.md>) e no
  [ADR 0053](<0053-village-needs.md>) (VID-02, 2026-12-22).
  A exposição até o óbito e a passagem das pendências ao espólio estão em
  [óbito e notícia](<../../engineering/village-mortality.md>) e no
  [ADR 0061](<0061-village-mortality.md>) (VID-06, 2026-12-22).
  Os episódios funcionais, as restrições e as reservas de cuidado estão em
  [capacidade e cuidado](<../../engineering/village-health.md>) e no
  [ADR 0056](<0056-village-health.md>) (VID-03, 2026-12-22).
  A mudança de lar durante a gestação, o ingresso do bebê e a continuidade
  do cuidado estão em [nascimentos](<../../engineering/village-births.md>)
  e no [ADR 0060](<0060-village-births.md>) (VID-05, 2026-12-22).
  As curvas individuais de recuperação e as pistas públicas de tensão estão
  em [emoções na vila](<../../engineering/village-emotions.md>) e no
  [ADR 0057](<0057-village-emotions.md>) (PSI-03, 2026-12-22).
  As oportunidades e os limites de tempo da reflexão pessoal estão em
  [reflexão privada](<../../engineering/village-reflections.md>) e no
  [ADR 0064](<0064-village-reflections.md>) (PSI-08, 2026-12-22).
- **Data** — 2026-12-18
- **Decisor da direção** — maintainer do AI Fantasy
- **Relacionado** — D-36 a D-43, BASE-01, BASE-02, BASE-03, BASE-04, BASE-05, HIS-01, RET-00, ADRs 0013 a 0017, 0019, 0022, 0028, 0040, 0041, 0042, 0043, 0044, 0045, 0046, 0048, 0049, 0051, 0052, 0053, 0056, 0057 e 0064

## Contexto

O motor atual resolve uma fatia, espera a ação manual e aplica regras de continuidade entre encontros. A primeira entrega escolhida exige acompanhar por 50 anos uma vila fundada com 100 a 300 moradores, inclusive quando ninguém está conversando. O elenco de oito pessoas e o limite de lembranças da cena não são limites pretendidos para a história da vila.

Os resultados históricos e o custo medido constam do [caderno de decisões](<../../planning/village-vision.md>). O alvo da vila amplia o escopo definido pelo ADR 0013. Os formatos antigos precisam continuar identificáveis.

## Decisão proposta

1. Criar uma modalidade de campanha com calendário, identidades estáveis, locais funcionais e eventos concorrentes. Integrar o motor de encontros por projeção dos participantes. Preservar o modo de conversa e a leitura de seus arquivos conforme suas versões.
2. Separar fatos e causas persistentes, memórias individuais falíveis, hipóteses privadas e apresentação. O diagnóstico é passivo. O avanço e a reconstrução não podem ler classificações narrativas nem acionar provedores.
3. Congelar por campanha as regras, perfis, sementes e formatos. Adotar aritmética inteira, ordem explícita e gravação segmentada com pontos de restauração. Toda entrada externa passa por validação.
4. Permitir ao SOM classificar o que aconteceu, a pedido de um leitor. A LLM encena fatos e perspectivas autorizadas. Guardar a interpretação por período, ramo, fonte, versão e ponto de vista fora do estado histórico. Preservar o papel anterior do SOM somente na experiência histórica de conversa.
5. Avaliar reduções de escala de baixo para cima. Ao retornar, consolidar apenas intervalos cronologicamente válidos. Uma aproximação aprendida precisa de evidência independente e de decisão específica sobre dependências, licença, distribuição e determinismo. Este ADR não seleciona modelo, banco, linguagem nova ou infraestrutura de treino.

## Restrições adotadas no planejamento após a pesquisa

A [revisão do estudo](<../../planning/research-findings.md>) fixa os critérios para avaliar esta proposta. Os ensaios de implementação permanecem futuros.

- **Tempo.** A época monotônica usa segundos inteiros. O calendário civil tem versão. No mesmo instante, cada fase lê uma visão estável. Os pedidos que competem por bens, vagas ou saldo são arbitrados em conjunto. Um identificador usado para ordenar a fila não concede prioridade social.
- **Reprodução.** O histórico inclui as escolhas condicionadas que já foram confirmadas. Choques fixados, decisões ainda livres e tentativas privadas de busca têm espaços de sorteio separados. Uma reconstituição válida pode divergir de uma trajetória selada em campos nunca comprometidos.
- **Fronteira.** Para permitir efeito externo, exigir prova de que o prefixo inteiro ainda pode ser realizado em conjunto ou simular diretamente os participantes afetados. Uma trajetória testemunha prova existência. A escolha entre trajetórias continua sujeita aos pesos admissíveis e à validação cega.
- **Recuperação.** Confirmar de uma só vez a revisão das cidades envolvidas, o diário de fronteira e os recibos. Distinguir esgotamento de recursos de inviabilidade provada. A revisão anterior prevalece até a confirmação.
- **Perfil.** Conservar elegibilidade, identidades expostas e direitos fora do resumo aprendido. A troca de política depende de comparação com controles simples, custo dos retornos e reserva por escala. A campanha aberta conserva a versão com que foi iniciada.

## Consequências

A história pode ser reproduzida sem narrador e os encontros existentes servem de controles. O custo passa a incluir agenda, índices, manutenção de direitos, arquivo durável e recomposição de intervalos. O risco principal é um agregado impossível de realizar ou muito caro para reconstruir. Antes de confirmar o retorno, a versão anterior continua legível.

O calendário, a API pública, os esquemas e os perfis recebem especificações próprias nas tarefas correspondentes. A aceitação desta proposta não autoriza migração destrutiva, execução paga ou distribuição de pesos.

## Alternativas consideradas

- Aumentar apenas o limite do elenco e percorrer todos os personagens a cada cinco segundos acoplaria as rotinas de décadas à frequência de uma reunião.
- Manter todas as cidades detalhadas durante toda a história oferece uma referência para amostras pequenas. Seu custo precisa entrar na comparação de escalas.
- Consultar um modelo de linguagem para resolver fatos ou atribuir intenção privada contraria a autoridade definida para a nova modalidade.

## Critérios de verificação

- Mesmas entradas, sementes e versões reproduzem estado, agenda e próximo sorteio após pausa e
  restauração; o instantâneo confirmado e a leitura integral convergem para o mesmo hash e a
  primeira divergência é diagnosticada (ARQ-02).
- O [manifesto legado](<../../../eval/legacy/README.md>) congela versões, sementes, comandos tipados,
  cópias privadas, oito fluxos e recibos da conversa; a versão suportada repete exatamente e a
  desconhecida é recusada antes de alterar o arquivo (BASE-02).
- Dois [ramos independentes](<../../engineering/village-branches.md>) conservam o prefixo
  até a revisão escolhida e podem reabrir os sufixos em ordens opostas (ARQ-04).
- Ligar ou desligar narração, diagnóstico e exportação preserva a mesma trajetória.
- O controle de BASE-05 isola as portas de inferência disponíveis antes do calendário: zero
  chamadas de modelo na criação programada, evolução, reprodução e escrita, com adaptador que
  falha se consultado, observador ausente, ativo ou em falha e a mesma comparação para saída e
  volta; VIL-05 e RET-05 repetem a mesma assinatura.
- Transferências, sucessão, alternância de foco e migração mantêm identidades, direitos, balanços e fatos consolidados.
- Os experimentos separam plausibilidade, custo, integridade, naturalidade e casos sem evidência suficiente. O [ROADMAP](<../../../ROADMAP.md#marcos>) explicita os marcos.
- As hipóteses históricas e os controles de comparação estão em [validação histórica](<../../engineering/historical-validation.md>) (BASE-04, 2026-12-18); a comparação mede plausibilidade e não prova a regra.
- As fontes históricas, suas licenças e seus limites estão em [fontes históricas](<../../engineering/historical-sources.md>) (HIS-01, 2026-12-18); nenhuma fonte vira regra ou parâmetro sem proposta separada de calibração.
- Cada variável de [fontes históricas](<../../engineering/historical-sources.md>) tem máscara de observação e os conversores versionados preservam origem, unidade, exposição e tipo de falta; as partições de vila, nação (com poder e conflitos nacionais) e planeta mantêm reservas próprias lacradas (HIS-02, 2026-12-18).
- O oráculo finito de [reconstruction-oracle](<../../engineering/reconstruction-oracle.md>) (RET-00, 2026-12-18) verifica existência e distribuição em domínios pequenos: quatro, um e zero caminhos, massas exatas e saídas distintas para impossibilidade, candidato, esgotamento e erro de contrato. Ele não cobre a vila nem cinquenta anos.

## Reversão

Manter o leitor do formato anterior e a última campanha íntegra. Diante de uma divergência, impedir a promoção da combinação afetada e reproduzir o menor caso. Reverter código por PR e restaurar em cópia. O histórico aceito permanece preservado.
