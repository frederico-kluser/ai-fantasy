# Arquivo histórico do roteiro de 125 tarefas

> **Encerrado em 22/12/2026.** Esta fotografia de `b5b06fd` preserva evidências e referências do protótipo. As instruções de retomada abaixo perderam a vigência. Siga o [roteiro Rust e GPU](<ROADMAP.md>) e a [decisão 0090](<docs/architecture/adr/0090-native-gpu-engine.md>).

**Revisão após a pesquisa de 18 de dezembro de 2026** · 125 tarefas · 18 frentes · 235 dependências diretas · 53 níveis. O plano parte do motor de conversas e termina em [ENT-06](#ent-06). As tabelas do [DAG](#dag) registram o andamento das tarefas e as evidências das 424 situações de teste e dos 299 critérios de aceite.

[Retomar o trabalho](#retomada) · [Rota até a entrega](#rota-até-a-entrega) · [Contrato inicial](#base-01) · [O que mudou](#o-que-a-pesquisa-mudou) · [Ensaios](#protocolos-de-decisão) · [Fontes e decisões](<docs/planning/research-findings.md>) · [Decisões](#decisões) · [Marcos](#marcos) · [DAG](#dag) · [Paralelismo](#paralelismo) · [Prompts completos](#prompts-completos) · [Histórico](#histórico)

> **Primeira entrega escolhida — uma vila com 100 a 300 habitantes iniciais durante 50 anos.** Qualquer pessoa pode ser acompanhada desde a infância, ter uma ideia, formar relações, poupar para comprar uma casa, falhar, mudar de opinião e deixar bens ou costumes para a próxima geração. A vila inteira evolui sem jogador, Decision 2 ou LLM. A família serve de ensaio. O primeiro parecer de entrega é [VIL-07](#vil-07).

## Retomada

**Pausa de 22/12/2026.** A `main` em `e7da73d` integrou [ECO-06 no PR #155](https://github.com/frederico-kluser/ai-fantasy/pull/155). Das 125 tarefas, **60 estão integradas, 5 podem prosseguir e 60 aguardam dependências**. Na cadeia da primeira entrega, [VIL-07](#vil-07), faltam **17 de 72**. As outras 48 pendências levam até [ENT-06](#ent-06). O plano anterior das conversas tem contagem própria.

**Comece pelo [PR #158 de CUL-01](https://github.com/frederico-kluser/ai-fantasy/pull/158).** Ficou aberto. A [execução de CI](https://github.com/frederico-kluser/ai-fantasy/actions/runs/51057092190) foi cancelada na pausa. Confirme o estado atual e repita as verificações pendentes na revisão que será integrada. O ✅ na branch do PR ainda depende do merge. Para medir o progresso em outra data, consulte a versão do [DAG](#dag) em `origin/main`.

### Trabalho salvo

Na pausa, `origin` continha apenas `main` e a branch de CUL-01. As demais pontas desta tabela estão **somente no repositório local**. Os diretórios ficam em `../ai-fantasy.worktrees/`. Um clone de `origin` sozinho deixaria trabalho para trás. O roteiro e o patch estão na branch local `docs/roadmap-retomada`.

| Tarefa e diretório | Branch e último commit na pausa | Próxima ação e prova de aceite |
| --- | --- | --- |
| [CUL-01](#cul-01) · `cul-01` | `feat/cul-01-transmit-norms-through-observed-conduct` · `a5f6322` | Rever o #158. Conferir as 242 situações e a preservação do passado após troca de grupo. A integração libera CUL-02 e POD-01. |
| [DIL-03](#dil-03) · `dil-03` | `test/dil-03-compare-life-histories-under-matched-conditions` · `e4ab18c` | Sincronizar e preparar PR. Reproduzir 48 trajetórias em 72 pares. Demonstrar a causa de cada diferença e a igualdade nos controles cegos. |
| [TEC-01](#tec-01) · `tec-01` | `feat/tec-01-diffuse-production-techniques-through-learning` · `30bd331` | Integrar a [regressão do inventor](#regressão-do-inventor) quando CUL-01 estiver disponível. Repetir o controle de leitura dos registros antigos e conferir custos e adoção. |
| [OBSERV-03](#observ-03) · `observ-03` | `feat/observ-03-compare-village-distributions-and-timelines` · `a939150` | Revalidar o painel após sincronizar. Conferir as lacunas, a soma pelos lançamentos e a alternativa textual. A projeção pública deve continuar dentro de `apps/web`. |
| [ECO-07](#eco-07) · `eco-07` | `feat/eco-07-transfer-valued-property-and-usage-rights` · `01a3fc9` | Só a preparação da branch foi registrada. Começar pelo teste vermelho da venda com emprego preservado. Incluir ofertas incompatíveis e doação sentimental. Distinguir quem possui, usa e é dono em cada data. |
| [RET-00](#ret-00) · `ret-00` | `fix/ret-00-preserve-joined-asset-boundaries` · `9bd7702` | Correção separada de tarefa já contabilizada. Preparar PR antes de reutilizar a junção de intervalos. Conferir os titulares nas duas extremidades e as 256 junções válidas em 4.096 casos. |

### Como voltar ao trabalho

1. Confira o repositório e o PR a partir da raiz. Compare cada ponta com a tabela. Se já houver um squash, confira o PR e a evidência na `main` antes de reaplicar qualquer mudança.
2. Reutilize a worktree correspondente. Se houver alterações locais, preserve-as antes de sincronizar. Na branch da tarefa, faça `git merge origin/main`. Ao resolver conflitos, mantenha as evidências que já entraram no DAG e confira as exportações do motor, os testes e o backlog das duas revisões.
3. Leia o [guia](<docs/planning/prompts/README.md>) e o prompt do ID. Consulte o relatório de cada branch em `docs/evaluation/2026-12-22-<id-em-minúsculas>-*.md`. ECO-07 ainda precisa produzir o seu. Refaça primeiro o menor caso alterado e depois os [gates](#contrato-de-execução) na mesma revisão.
4. Abra um PR por tarefa com evidência e plano de reversão. Registre a prova na linha do ID e libere apenas sucessores com **todas** as dependências atendidas. Após os checks verdes, integre por squash, confira a `main` e só então remova a branch integrada. Atualize este resumo ao fazer uma nova pausa.

```bash
git fetch origin
git worktree list
git branch -avv
gh pr list --state open
gh pr view 158 --json state,headRefOid,mergeStateStatus,url
gh pr checks 158
git -C ../ai-fantasy.worktrees/cul-01 status --short --branch
```

**Recuperação em outra máquina.** A cópia local desta pausa fica em `.work/roadmap-20261222/retomada-2026-12-22.bundle`, fora do Git. Copie o arquivo junto com o projeto. Em um clone novo, use os comandos abaixo a partir da raiz, ajustando o caminho do arquivo. Eles recuperam as referências em `retomada/` sem alterar a `main`. Compare as pontas com a tabela antes de criar as worktrees ausentes pelo [guia](<docs/planning/prompts/README.md>), usando como base `retomada/<branch>` para cada trabalho recuperado.

```bash
arquivo=.work/roadmap-20261222/retomada-2026-12-22.bundle
git bundle verify "$arquivo"
git fetch --no-tags "$arquivo" 'refs/heads/*:refs/remotes/retomada/*'
git branch -r --list 'retomada/*'
```

**Execução com pouca memória.** Use Node 24 e uma carga por vez. No Acer, acompanhe `MemAvailable` em `/proc/meminfo`. Com 10 GiB disponíveis, suspenda o início de novas cargas. Interrompa a carga em curso ao chegar a 5 GiB ou antes se houver pressão crítica. No Mac mini, a rodada usou um trabalhador, limite de 2.600 MiB por carga e 2.304 MiB para VIL-04 a VIL-07. Interrompa se a pressão sair do nível normal ou se a memória recuperável cair abaixo de 3.584 MiB. Para o teste dirigido, use `npm run test -- --maxWorkers=1 <arquivo>`. Para o navegador, `npm run e2e -- --workers=1`. Sem cota no GitHub, registre as provas locais por commit e deixe o PR aberto até os checks obrigatórios passarem.

### Regressão do inventor

O ensaio conjunto revelou que um inventor no mesmo grupo do aprendiz podia receber `INVALID_EVIDENCE` por falta de uma relação consigo mesmo. O [patch com teste e correção](<docs/planning/retomada-2026-12-22-inventor.patch>) reproduz os dois arquivos validados no ensaio. Ele ainda precisa entrar no código de TEC-01. A ordem sugerida aqui evita adicionar uma dependência artificial ao DAG.

Na worktree de TEC-01, **depois de incorporar CUL-01 pela main**, confira se o caso já foi corrigido. O exemplo supõe as worktrees `tec-01` e `roadmap-retomada` lado a lado. Se o roteiro já estiver integrado, use o arquivo em `docs/planning/` da própria branch. Se a verificação de aplicação falhar, compare os dois trechos com o código atual. Preserve a regressão ao adaptar a correção.

```bash
patch=../roadmap-retomada/docs/planning/retomada-2026-12-22-inventor.patch
git apply --check "$patch"
```

Se a verificação passar, aplique primeiro o teste e confira a falha esperada. Em seguida, aplique a correção e repita os dois testes. Formate as mudanças, atualize a especificação e o relatório de TEC-01 e rode os gates completos antes de submeter.

```bash
git apply --include='packages/engine/src/village/techniques.test.ts' "$patch"
npm run test -- --maxWorkers=1 packages/engine/src/village/techniques.test.ts
git apply --include='packages/engine/src/village/custom-example.ts' "$patch"
npm run test -- --maxWorkers=1 packages/engine/src/village/techniques.test.ts packages/engine/src/village/customs.test.ts
```

**Resultado esperado.** A descoberta mantém a autoria e o evento 12, com influência e prestígio externos iguais a zero. No encontro 54, o inventor age por experiência após a prática. Sem prática, espera. Com erro, falta a opção. O pertencimento ao grupo preserva os três resultados.

**Limite da evidência.** O ensaio temporário reuniu ECO-06, DIL-03, CUL-01, TEC-01, OBSERV-03, a correção de RET-00 e o patch sobre a base `343c5ba`. No Mac mini, passaram 5.236 testes em 339 arquivos, com 92,71% de linhas e 81,13% de ramos cobertos. Esses números descrevem aquela combinação. Cada PR precisa de verificação própria após a sincronização.

### Rota até a entrega

Esta é uma ordem possível para trabalhar em série a partir de `e7da73d`. Dentro de cada linha, siga da esquerda para a direita. O [DAG](#dag) permite antecipar uma tarefa quando seus pré-requisitos já estiverem integrados.

| Etapa | Ordem sugerida | O que precisa ficar demonstrado |
| --- | --- | --- |
| 1 · Retomar as cinco frentes | [CUL-01](#cul-01) → [DIL-03](#dil-03) → [TEC-01](#tec-01) → [OBSERV-03](#observ-03) → [ECO-07](#eco-07) | História, costumes e prática afetam decisões de forma rastreável. Direitos e indicadores podem ser auditados. |
| 2 · Fechar família e poder | [ECO-08](#eco-08) → [CUL-02](#cul-02) → [POD-01](#pod-01) → [OBSERV-02](#observ-02) | Heranças, vínculos, autoridade e histórico de bens continuam verificáveis ao mudar o foco. |
| 3 · Integrar os ciclos da vila | [ECO-09](#eco-09) → [POD-02](#pod-02) → [POD-03](#pod-03) → [TEC-02](#tec-02) → [VIL-04](#vil-04) | Fechar uma década de contas, integrar instituições, medir inovação e reconciliar população e fluxos. |
| 4 · Decidir a primeira entrega | [VIL-05](#vil-05) → [VIL-06](#vil-06) → [VIL-07](#vil-07) | Medir 50 anos nos dois extremos, comparar vilas gêmeas e publicar um parecer limitado ao que foi medido. |
| 5 · Narrativa, história e aprendizado | [NAR-01 a 07](#p09) → [HIS-03 a 05](#p10) → [APR-01 a 05](#p11) | Preservar a trajetória com e sem narrador, separar calibração da reserva e medir o ganho frente à referência. |
| 6 · Região e retorno | [REG-01 a 06](#p12) → [RET-01 a 07](#p13) | Reconciliar fluxos e recuperar uma história admissível com probabilidades verificadas, inclusive no ensaio cego. |
| 7 · Países e mundo | [PAI-01 a 05](#p14) → [MUN-01 a 05](#p15) | Medir erro, cobertura e custo em cada escala e na troca de foco. |
| 8 · Usos e encerramento | [USO-01 a 05](#p16) → [ENT-02 a 06](#p17) | Confirmar os três usos, instalação, privacidade, acessibilidade, compatibilidade e reversão. Encerrar em [ENT-06](#ent-06). |

**Antes de abrir a reserva.** [VIL-03](<docs/evaluation/2026-12-22-vil-03-village-pilot.md>) mediu um piloto de um ano. Mantenha a reserva fechada até integrar VIL-04, OBSERV-02 e OBSERV-03. Confira o [protocolo de VIL-05](<docs/engineering/village-performance.md#17-registro-de-vil-05>), a [ficha congelada](<eval/village/performance/budget-sheet.json>) e o [plano v2](<eval/village/performance/reservation-plan-v2.json>). Registre a abertura após a revisão. Preserve as fundações de 100 e 300 habitantes e registre interrupções por memória como tentativas censuradas.

**Avaliação humana e conclusão.** A [avaliação histórica das conversas](<docs/evaluation/2026-12-17.md>) segue separada. Em VIL-07, distinga funcionamento, plausibilidade e percepção humana. Em [NAR-07](#nar-07) e [ENT-03](#ent-03), informe quantos leitores participaram e marque a avaliação como pendente se faltarem dados. Com bloqueio crítico em ENT-06, emita parecer parcial e reabra os IDs responsáveis. Publicar uma versão é uma decisão separada.

## O que a pesquisa mudou

A simulação precisa conseguir responder a uma pergunta antes de publicar o resultado de uma cidade ausente. **Existe pelo menos uma sequência de vidas que produz todos esses números e respeita o que as outras cidades já viram?** A resposta precisa valer para o período inteiro. Uma peça única que termina o primeiro ano com Caio não pode começar o segundo com Dora sem uma transferência entre os dois.

A [pesquisa recebida](<docs/studies/AI-Fantasy-Pesquisa.md>) e os [ensaios originais](<docs/studies/AI-Fantasy-Ensaios.zip>) fundamentam esta revisão. A [síntese por mecanismo](<docs/planning/research-findings.md>) relaciona R01 a R16 às tarefas e às evidências disponíveis. O relato de um jogo comercial inspira alternativas. Um teste aritmético pode eliminar uma delas. A validade de uma vila durante 50 anos continua em aberto.

| Mudança adotada | Como verificar no plano |
| --- | --- |
| Antecipar a prova de que um passado é possível e de que suas probabilidades estão corretas | [RET-00](#ret-00) entra no nível 3. A prova cega integrada continua em [RET-07](#ret-07). A vila progride independentemente. |
| Distinguir fatos já fixados, escolhas abertas e tentativas de busca | [BASE-01](#base-01), [TEM-02](#tem-02) e [RET-05](#ret-05) exigem registros separados. A inspeção não consome sorteios. |
| Tratar o tempo como parte das regras | [TEM-03](#tem-03) a [TEM-05](#tem-05) comparam agendas, resolvem conflitos e preservam frações de tempo. A conversa continua com intervalos locais de cinco segundos. |
| Testar cedo dinheiro, ocupação, consentimento e informação | [E1](#e1) combina as quatro dimensões com recuperação no dia 15. [E2](#e2) separa a notícia da venda do efeito da tecnologia. |
| Cobrar evidência antes de aumentar a complexidade | [E3](#e3) separa reconstrução e reprodução. [E4](#e4) mede perda de informação, ganho sobre uma referência simples e custo total da mudança de escala. |

### Ordem inicial das dependências

1. [BASE-01](#base-01) fixa o contrato da vila. Em paralelo, [PES-01](#pes-01) confere as fontes primárias das decisões de maior risco. O relatório entregue já orienta os prompts. A [conferência independente de 2026-12-18](<docs/planning/research-audit-2026-12-18.md>) registra o resultado.
2. Com BASE-01 integrado, prepare a referência histórica das conversas em [BASE-02](#base-02), o desenho dos ensaios em [BASE-03](#base-03) e as comparações da história humana em [BASE-04](#base-04).
3. [RET-00](#ret-00) usa apenas PES-01 e BASE-03. [BASE-05](#base-05) comprova o isolamento das portas de inferência disponíveis antes do calendário. [HIS-01](#his-01) cataloga fontes. As três tarefas podem evoluir em paralelo.
4. O primeiro resultado visível é [um mês de dois lares](#lar-07). A entrega de produto continua em [VIL-07](#vil-07). A prova de reconstrução bloqueia [APR-01](#apr-01) e seus sucessores enquanto estiver pendente.

### O que fica comprometido ao sair de uma cidade

| Classe | Regra de execução | Exemplo de falha |
| --- | --- | --- |
| Fato ou escolha já registrados | Reaplicar a entrada e sua versão. Preservar agenda, sorteios seguintes, origem e efeitos. | Mudar o dono de F7 depois que a outra cidade recebeu o recibo. |
| Escolha individual ainda livre | Sortear entre continuações de probabilidade positiva, condicionadas a todas as restrições. Registrar suporte, massa, finalidade, versão e escolha confirmada. | Impor o mesmo peso a todos os passados só porque são possíveis. |
| Tentativa interna de busca | Usar sorteios isolados e orçamento por operação. Abandonar o candidato sem alterar o mundo. | Uma tentativa fracassada muda a próxima chuva ou o saldo de alguém. |
| Testemunho, rumor ou lembrança | Fixar a emissão ou o recebimento ocorrido. Preservar a versão conhecida em cada data. | Tratar uma acusação ou a classificação do narrador como prova do que aconteceu. |

Na saída, fechar o último instante completo e guardar o estado individual recuperável, o calendário, o perfil, compromissos e um diário de fatos entre localidades. **Antes de qualquer efeito externo**, [REG-03](#reg-03) precisa apresentar uma construção que admita extensão conjunta ou uma trajetória completa reexecutável que satisfaça todas as janelas. Uma trajetória usada para provar existência permanece privada. Sua distribuição pode ser inadequada para escolher a história definitiva.

Se faltar garantia, simular diretamente o componente inteiro afetado antes de comprometer o resultado. Se o componente abranger toda a cidade, registrar o custo do detalhe integral. Sem alternativa válida no orçamento, a proposta permanece provisória e sem efeitos externos. Preservar a última revisão íntegra e a possibilidade de retomada. Nunca fabricar um parente, uma transação ou uma emoção para fechar o saldo.

Ao voltar, o mecanismo de busca pode usar o destino para testar uma hipótese. O morador em cada instante só conhece o que recebeu até ali. Reaplicar as regras diretas a cada escolha, confirmar em conjunto as localidades implicadas e tornar a história aceita estável nas visitas seguintes. A existência de uma semente antiga capaz de produzir espontaneamente a mesma sequência fica fora do contrato. O registro das escolhas condicionadas passa a integrar as entradas de reprodução.

**A fundação define a população inicial.** Começar com 300, registrar seis nascimentos, duas mortes e uma entrada resulta em 305. Medir o pico e o tempo de exposição de cada grupo. Um limite de máquina interrompe e identifica a observação incompleta. Apenas regras sociais explícitas podem alterar migração ou permanência.

## Direção

Imagine duas famílias que dependem de um moinho. A proprietária vende o bem para manter a casa. O irmão sabe da promessa feita aos filhos e só descobre meses depois que o contrato preservou seu emprego. O arquivo deve mostrar quem comprou, quando a dívida venceu e quem conhecia a cláusula. A relação entre os irmãos pode se recuperar ou piorar. O autor de uma história pode pedir as duas versões anos depois. O [exemplo completo](<docs/planning/village-vision.md#a-venda-do-moinho>) é um caso de projeto.

### Onde estamos

O [produto existente](<docs/product.md>) encena conversas por fatias. O [elenco](<packages/engine/src/generation/input.ts>) admite oito personagens. A [continuidade](<packages/engine/src/continuity/gap.ts>) ajusta saudade, esquecimento e tendências. A [idade](<packages/engine/src/character/state.ts>) ainda é uma faixa de apresentação. As [15 vontades](<packages/engine/src/presets/drives.ts>) ajudam a escolher atos. O [arquivo da sessão](<packages/engine/src/session/log.ts>) já registra entradas, sorteios e eventos. A vila precisa executar tudo o que ocorre entre os encontros e preservar os efeitos.

A [rodada social integrada](<docs/evaluation/2026-12-17-composed-social-cohorts.md>) teve 800 execuções, 900 fatias, zero divergências de replay e zero inferências. Em oito participantes fixos, a mediana das médias sem rastro foi de 14,28 ms por passo. Uma fatia observada de 600 passos, iniciada com oito NPCs, chegou a 49,25 MB de log. O [servidor](<apps/server/src/config.ts>) aceita por padrão 32 MiB por pedido de gravação. Medir os bytes de transporte antes de decidir o formato da vila. A [avaliação humana](<docs/evaluation/2026-12-17.md#validação-humana>) do simulador de conversa continua pendente.

| Preservar | Adaptar | Construir |
| --- | --- | --- |
| Aritmética inteira, sorteios registrados, replays e cenários de referência | O relógio de cinco segundos fica dentro dos encontros. Uma agenda maior coordena a vila. | Calendário, identidades duráveis, disputas simultâneas, arquivo histórico e restauração incremental. |
| Memória por perspectiva, fontes, laços, atos, reparação e compromissos | Dar validade em tempo de calendário aos compromissos. Separar intimidade, dever, medo, preço e apego. | Desenvolvimento ao longo da vida, pensamento privado, planos falíveis, casa, trabalho e direitos. |
| Inspetor, ramificação, avaliação e portas de apresentação | Separar a entrada livre da experiência anterior da campanha programada. | Comparador de sociedades, reconstrução condicionada, formatos de integração e leitura sob demanda. |

A estratégia proposta é manter o núcleo em TypeScript enquanto se mede a carga real. Cinquenta anos de 365 dias equivalem a 315.360.000 intervalos de cinco segundos. Varrer 300 pessoas em cada intervalo custaria 94,6 bilhões de atualizações individuais antes das relações. Um avanço por evento ainda simula todos os moradores. Precisa demonstrar que não perde um despertar, uma cobrança ou uma oportunidade de reflexão.

### Limites do produto

- A localidade em foco acompanha cada pessoa. O estado ou país opera com menos detalhe. A escala planetária acompanha populações e fluxos. Locais funcionais, presença e acesso bastam para mudar de casa, encontrar amigos ou ir ao trabalho. Um mapa contínuo não é requisito.
- O mundo evolui por regras e sorteios. O motor conhece a realidade consolidada. Cada morador consulta só o que aprendeu ou inferiu. Atribuir um pensamento a outra pessoa não permite ler a mente dela.
- Uma ação sugerida por um jogo externo passa por elegibilidade e validação. Um usuário pode inspecionar ou ramificar uma campanha. Escrever uma história, trocar narrador ou desligar a IA conserva as decisões e os próximos sorteios.
- Na vila, o Decision 2 classifica evidências já estabelecidas para a apresentação. A LLM dá voz ou narra. Não se usa nenhum dos dois para gerar parâmetros culturais, ideias, cotações, evolução coletiva ou passados. A aplicação de conversa existente mantém seu contrato de entrada livre até uma migração própria.
- Algoritmos estatísticos aprendidos para as escalas superiores são uma linha separada. Podem incluir redes do tipo perceptron multicamadas se passarem nos controles e na decisão arquitetural correspondente. O perfil ativo deve ser local, versionado, reprodutível e independente dos serviços de linguagem.
- Veja o [caderno de decisões e análise](<docs/planning/village-vision.md>), a [proposta arquitetural](<docs/architecture/adr/0033-village-and-world.md>) e o [guia dos prompts](<docs/planning/prompts/README.md>). Os nomes das tarefas, arranjos de código, sequência de experimentos e orçamentos são propostas de execução. A população evolui naturalmente depois da fundação.

## Decisões

As 20 escolhas de produto permanecem. A numeração acompanha a conversa de produto. As letras aparecem somente quando a opção foi escolhida. As decisões posteriores sobre o narrador substituem a ideia inicial de deixar o SOM intervir na evolução.

| Escolha | Comportamento a demonstrar | Evidência principal |
| --- | --- | --- |
| 01 · finalidade | A mesma história sustenta personagens de jogos, fantasia e crônicas. | [USO-05](#uso-05) |
| 02 · autoridade | A simulação evolui sem qualquer porta de modelo narrativo. | [BASE-05](#base-05), [NAR-07](#nar-07) |
| 03 · escalas | Cidade por pessoa, estado e país por transições reduzidas, planeta por populações. | [MUN-03](#mun-03) |
| 04 · B | Totais fora de foco. Atribuição individual em aberto até o retorno. | [REG-03](#reg-03), [RET-02](#ret-02) |
| 05 · C | Reconstruir todo o cotidiano e conferir o caminho até o estado conhecido. | [RET-00](#ret-00), [RET-04](#ret-04), [RET-07](#ret-07) |
| 06 · C | Aprender de baixo para cima, coletar experiências, revalidar e fixar versão por campanha. | [APR-05](#apr-05), [MUN-01](#mun-01) |
| 07 · calibração | Usar referências históricas de renda, população, poder, guerra, coerção e escravidão com suas lacunas. | [HIS-01](#his-01), [PAI-02](#pai-02), [PAI-03](#pai-03) |
| 08 · C | Medir distribuições de histórias plausíveis e consequências de mudanças técnicas. | [VIL-06](#vil-06), [HIS-05](#his-05), [MUN-05](#mun-05) |
| 09 · instituições | A organização do poder antecede o rótulo de monarquia ou conselho. | [POD-02](#pod-02), [NAR-02](#nar-02) |
| 10 · C | Interpretação solicitada sob demanda, reutilizada só se evidência e perspectiva permitirem. | [NAR-03](#nar-03) |
| 11 · C | Uma conversa registra conteúdo, intenção, omissão e leituras distintas antes das palavras. | [DIL-01](#dil-01) |
| 12 · C | A profundidade da teoria da mente varia com a pessoa e tem limites computacionais. | [MEN-01](#men-01) |
| 13 · C | Uma preocupação pode reaparecer durante a rotina e alterar decisões futuras. | [PSI-08](#psi-08) |
| 14 · C | Imaginar futuros imperfeitos sem consumir o futuro da simulação. | [MEN-03](#men-03) |
| 15 · C | Planejar, aprender com outros e ponderar inteligência, experiência, coragem, estresse, importância e inação. | [MEN-04](#men-04), [MEN-07](#men-07) |
| 16 · C | Ruptura excepcional de princípios, culpa, reparação e mudança duradoura. | [MEN-05](#men-05), [DIL-02](#dil-02) |
| 17 · C | Predisposição, infância, cultura e experiência geram sonhos de moradia, posses e lazer. | [PSI-04](#psi-04), [PSI-06](#psi-06), [PSI-07](#psi-07) |
| 18 · B | Biologia por sistemas, cuidado, reprodução, hábitos, envelhecimento e morte. | [VID-07](#vid-07) |
| 19 · C | Economia emergente, bens próprios relevantes, recursos comuns por quantidade, propriedade, posse, uso e apego. | [ECO-09](#eco-09) |
| 20 · B | A primeira entrega acompanha uma vila de 100 a 300 habitantes por 50 anos. | [VIL-07](#vil-07) |

## Marcos

| Resultado verificável | Tarefa de saída | Evidência para avançar |
| --- | --- | --- |
| Prova inicial da reconstrução | [RET-00](#ret-00) | Quatro, um e zero passados possíveis conforme a evidência, com massas exatas e diagnóstico de esgotamento. Resultado independente da aceitação da vila. |
| Primeiro mês | [LAR-07](#lar-07) | Dois lares, um empréstimo, tempo para trabalho e lazer, um encontro, retomada no dia 15 sem divergência. [Evidência dos 96 casos de E1](<docs/evaluation/2026-12-22-lar-07-first-month.md>). |
| Vida familiar | [VID-07](#vid-07), [DIL-03](#dil-03), [ECO-09](#eco-09) | Uma década com balanço demográfico, sucessão, memórias e obrigações auditáveis. [Balanço da década](<docs/evaluation/2026-12-22-vid-07-village-demography.md>) conferido. Sucessão, memórias e obrigações aguardam DIL-03 e ECO-09. |
| **Vila de 50 anos** | [VIL-07](#vil-07) | Concluir as 72 tarefas da cadeia de dependências da vila, incluindo o parecer. Acompanhar os dois extremos de população inicial e casos individuais. |
| Narrativa opcional | [NAR-07](#nar-07) | Ausência, falha, uso frequente ou troca do narrador deixam a trajetória intacta. |
| História e aprendizado | [HIS-05](#his-05), [APR-05](#apr-05) | Reserva independente, versões congeladas e comparação contra uma referência simples. |
| Região e retorno | [REG-06](#reg-06), [RET-07](#ret-07) | Fechar fluxos entre cidades e recuperar um intervalo completo sem romper fatos conhecidos. |
| Países e planeta | [PAI-05](#pai-05), [MUN-05](#mun-05) | Cobertura, incerteza e erro medidos separadamente a cada escala. |
| Usos finais | [USO-05](#uso-05) | O jogo, o caderno de fantasia e a crônica referenciam o mesmo ramo e respeitam o ponto de vista de cada pessoa. |
| Produto completo | [ENT-06](#ent-06) | Instalação, compatibilidade, capacidade, privacidade, acesso, avaliação humana e reversão documentados e verificados. |

### Experimento da vila

A venda do moinho tem duas leituras experimentais. [E1](#e1) estabelece a sequência de prazos e direitos entre lares. [E2](#e2) usa essa base para separar conhecimento privado, mudança técnica e distribuição de renda. [E3](#e3) e [E4](#e4) avaliam o custo e as consequências de sair de uma cidade e voltar a ela.

## Protocolos de decisão

Os quatro protocolos são futuros. O [caderno de pesquisa](<docs/planning/research-findings.md>) distingue os números de ensaio recebidos das hipóteses de orçamento. O capítulo [Protocolos do relatório](<docs/studies/AI-Fantasy-Pesquisa.md#protocolos-que-permitem-refutar-as-propostas>) contém as derivações e os desenhos de comparação.

Em BASE-03, definir o que registrar. Antes da validação de cada etapa, congelar o cenário, versões, exposição, hipótese rival, efeito mínimo, unidades, hardware, limites de operações, custo e regras de parada. Sortear a ordem das variantes. Separar piloto, ajuste e reserva por história inteira, incluindo descendentes e ramificações. Divulgar a contagem de todas as tentativas, interrupções e recusas por grupo. A unidade de comparação é a fundação ou o bloco independente de choques.

### E1

**Um mês com dois lares.** [LAR-07](#lar-07) reúne casa alugada, credora, trabalho, lazer combinado e um encontro com retratação. Caixa inicial zero, salário contratado de 9 e obrigação de 7. O recebimento no segundo final do dia 15 precede a apuração de mora e deixa saldo 2. Um segundo mais tarde, a mora já foi registrada. O pagamento posterior não apaga esse fato. O efeito sobre a moradia depende das regras e das decisões dos envolvidos.

| Dimensão | Variações do caso dirigido |
| --- | --- |
| Calendário | Grade de referência e fila de eventos |
| Salário | No prazo ou um segundo depois |
| Informação | Retratação entregue ou ausente |
| Continuidade | Sem parada ou restauração após o dia 15 |
| Leitura | Ausente, frequente ou com falha simulada |
| Entrada | Duas ordens de inserção dos mesmos eventos |

São **96 combinações por cenário**. Compare somente variantes equivalentes ao exigir igualdade de fatos, recibos, crenças visíveis, agenda e próximos sorteios. Nas intervenções compare o prefixo até a mudança e a cadeia de consequências. Uma fala de 15 segundos interrompida no sétimo segundo preserva o primeiro intervalo de cinco e os dois segundos restantes. Uma falha no instante impede a publicação parcial.

O caso dirigido isola a regra. Execute em outra série o mês autônomo, no qual ajuda e renegociação podem ocorrer. Aguarde as tarefas de percepção e releia o caso com o repertório ampliado. A ausência espontânea de uma conduta é informação sobre a série observada.

### E2

**Uma venda e uma inovação.** No caso de [ECO-09](#eco-09), fixe dívida, transferência e cláusula que preserva o emprego. Varie a notícia recebida por Tomás. Até a informação chegar, a sua avaliação privada é a mesma. Saber da cláusula permite rever o conflito sem impor perdão. No ensaio autônomo, preserve também as histórias sem venda.

Em [VIL-06](#vil-06), compare por fundação a disponibilidade da técnica de moagem no ano 10. Faça primeiro uma repetição idêntica A/A. Depois forme um par sob controle privado e outro sob controle comum. Dentro de cada par, só a oferta varia. Garanta igualdade de prefixo e enderece choques comuns por ocasião. Adoção é uma escolha posterior.

- **Medida principal.** Horas semanais de lazer por pessoa exposta nos lares trabalhadores entre os anos 11 e 15. Acompanhe separadamente a coorte inicial, sobreviventes, saídas, entrantes e pessoa-tempo. Compare oferta menos controle no mesmo regime. Subtraia as diferenças dos regimes para investigar a partilha do ganho.
- **Até o ano 50.** Acompanhe aprendizagem, produtividade, preço nas trocas realizadas, renda líquida, jornada e cuidado, dívida, consumo, moradia, concentração, mobilidade e efeitos sobre compradores. Registre o primeiro desvio e a incerteza por grupo.
- **Decisão.** Dimensione pelo piloto e pela variância pareada de cada contraste. Um desvio de 4 horas para efeito de 2 sugere cerca de 32 pares na comparação simples, antes de ajustes. É uma hipótese de dimensionamento. Conserve os resultados sem adoção ou efeito. Se o intervalo comportar danos e benefícios relevantes, classifique a conclusão como inconclusiva.

### E3

**A vida fora do foco.** A etapa exata cabe a [RET-00](#ret-00). A avaliação cega da integração cabe a [RET-07](#ret-07). As duas respondem a perguntas diferentes.

#### Referência finita

1. **Uma década em Vale e Porto.** A, B, C e D vivem no Vale. E possui F7 em Porto. No ano 1, A forma união com B, C ou D com pesos 4, 3 e 1. N nasce no ano 2. B sai no 3, recebe F7 em Porto no 4 e volta no 6. A separação exige presença dos dois no Vale no 5. No ano 8 morre C ou D com pesos 1 e 3. No fim há quatro residentes no Vale e cinco nas duas localidades. Uma certidão de união com C e óbito de D fixa CD. Uma união obrigatória com B torna a sequência impossível.
2. **Reflexão binária.** Para oportunidades independentes e permutáveis de probabilidade inicial de metade, com r reflexões ainda requeridas em n dias, use r/n. Confira os 1.022 caminhos de um a nove dias e a meta de 1.825 reflexões em 3.650. Se a decisão de hoje alterar a distribuição de amanhã, substitua esse controle por um modelo que retenha o estado relevante.
3. **Trinta dias de trabalho e cuidado.** Viagem nos dias 10 a 12, oito ou mais dias trabalhados até o dia 20 e doze dias de cuidado ao todo. O rumor chega antes da decisão do dia 6. A retratação, quando presente, chega antes da decisão do dia 16. No Vale, o peso de cuidar é 1/4 se houve cuidado ontem ou se persiste o rumor, e 3/4 nos demais casos. A viagem interrompe a sequência de cuidado. Confira a massa por duas somas independentes.

| Caminho livre na década | CC | CD | DC | DD |
| --- | --- | --- | --- | --- |
| Par de A e pessoa falecida, após excluir B | 3/16 | 9/16 | 1/16 | 3/16 |

A variação total, metade da soma das diferenças absolutas entre probabilidades, é 5/16 para a escolha uniforme e 7/16 para a escolha sempre modal. Duas amostras corretas só coincidem com probabilidade 25/64. Nos trinta dias, cada variante aceita 16.378.752 padrões de rotina. As [massas de referência](<docs/planning/research-findings.md#controles-exatos>) distinguem o efeito da informação mesmo quando as contagens coincidem.

#### Validação cega

O avaliador sela vidas diretas e entrega ao reconstrutor apenas o início, os totais verdadeiros e as restrições externas. Separe o controle com a sequência completa de sorteios. O candidato não recebe chaves que revelem escolhas ocultas. Compare atribuição gulosa, rejeição limitada e método híbrido em um mês, um ano e dez anos. Cruze relações externas escassas ou densas com períodos comuns e crises. Aumente o horizonte até 50 anos só quando o anterior demonstrar validade, diversidade e custo.

- **Integridade.** Nenhuma violação de identidade, elegibilidade, causalidade, saldo ou perspectiva. Justifique os intervalos de cada dia vivo, inclusive inatividade. Confira a próxima decisão e repita a leitura nas duas ordens de visita. Inviabilidade provada, busca inconclusiva, erro de versão e sucesso são resultados distintos.
- **Qualidade.** Meça suporte perdido, diversidade, variação total, calibração, parentesco, cuidado, renda, durações e comportamento posterior. Para evento binário, a perda de Brier é a média dos quadrados de probabilidade prevista menos resultado. A avaliação inclui fracassos. Várias amostras do mesmo marco estimam diversidade, sem aumentar o número de fundações independentes.
- **Custo e evidência.** Compare curvas por orçamento de operações, CPU, pico de memória, disco, p95 da volta fria, interrupções e uso do detalhe. Como hipótese inicial, use limite superior unilateral de 95% abaixo de 1% de falha técnica entre casos viáveis. Com zero falhas são necessárias 299 histórias independentes para uma afirmação pontual. Corrija para vários grupos. Comece com limite superior de variação total de 0,05 e piora de Brier de até 0,01 frente ao controle válido. Congele a decisão antes da reserva. Um único erro de integridade bloqueia o domínio.

### E4

**Da vila ao planeta.** Trabalhe com dois municípios, viajantes e trocas. Inclua a referência toda detalhada, as mesmas entradas autorizadas e os mesmos choques. Use 1, 2, 5, 10 e 50 janelas de duração declarada. Meça também quando surgiram as diferenças, inclusive se desapareceram ao fim.

| Pergunta | Entrada do candidato | Onde decidir |
| --- | --- | --- |
| O resumo prevê bem a próxima janela? | Estado disponível na saída, sem os totais futuros | [APR-02](#apr-02), [APR-03](#apr-03) e [REG-06](#reg-06) comparam previsão, caudas e custo de certificação. |
| O passado pode ser reconstituído quando os totais estão certos? | Totais verdadeiros e contatos externos do braço detalhado | [RET-07](#ret-07) aplica E3 em uma reserva cega. |
| A combinação funciona melhor que manter tudo detalhado? | Totais efetivamente previstos e restrições confirmadas | [RET-07](#ret-07) mede a primeira volta e a década posterior. [PAI-05](#pai-05) restringe o que segue para o mundo. [MUN-05](#mun-05) repete a comparação em outra reserva. |

Um agregado ruim continua enviesado mesmo com uma reconstrução perfeita. Na linha de ensino de quatro pessoas de R13, os inícios 1100 e 1010 têm dois conhecedores, mas a adoção completa na décima janela tem probabilidades diretas de aproximadamente 51,55% e 82,21%. A tabela por contagem prevê 82,68% em ambos. Use esse par para detectar a informação que a redução perdeu. Repita por estrato, duração de exposição, laços e direitos.

Comece com persistência, coortes e tabelas condicionais. Compare regressão, árvore e, se justificado, perceptron multicamadas quantizado. Preserve as transições impossíveis com probabilidade zero. Congele versões e use detalhe ou recusa explícita em todos os controles fora do suporte. O treino é separado da campanha. Somente histórias diretas elegíveis e suas agregações verificadas entram como referência. O planeta aprende de histórias regionais.

**Critérios propostos para o piloto.** Compare o candidato complexo à melhor referência simples viável. Exija redução de perda de pelo menos 10% com intervalo pareado excluindo ganho zero, variação total primária até 0,05 e piora por grupo até 0,02. Registre quantis, extinção, adoção, fluxos brutos, rejeições e abstenções. Para substituir detalhe por agregação, exija que o limite inferior do intervalo para a economia total ultrapasse 20%, mantendo a espera fria no orçamento. Congele esses valores por perfil antes de abrir a reserva. A aprovação prospectiva autoriza a comparação integrada, sem antecipar sua conclusão.

### Capacidade e interrupção

[BASE-03](#base-03) especifica as medições. [VIL-03](#vil-03) mede o ano piloto com 100, 200 e 300 iniciais, por atividade e perfil, e congela o orçamento. [VIL-05](#vil-05) valida as duas pontas. [ENT-04](#ent-04) repete com os usos finais. As faixas abaixo são **hipóteses da pesquisa**, sujeitas ao piloto. Elas não descrevem velocidade já observada.

| Perfil com SSD | 100 iniciais, ano e 50 anos | 300 iniciais, ano e 50 anos | Pico total | p95 para retomar e para consultar ano antigo |
| --- | --- | --- | --- | --- |
| Portátil, 4 núcleos, 8 GiB | 120 s e 100 min | 360 s e 300 min | 1,5 GiB | 5 s e 30 s |
| Desenvolvimento, 8 núcleos, 16 GiB | 60 s e 50 min | 180 s e 150 min | 3 GiB | 2 s e 15 s |

O ensaio de capacidade começa com 16 GB para 100 e 48 GB para 300, além de cópia e migração. Com 300 constantes por 50 anos de 365 dias, 24 registros de 256 bytes por pessoa-dia gerariam 33.638.400.000 bytes brutos. Medir conteúdo variável, índices, instantâneos, transmissão, compressão, manutenção e recuperação. Um passo de conversa não mede o custo de uma rotina de vida.

Para cada ausência, compare **G + p × R + F** ao custo direto **D** na mesma unidade. G inclui projeção e prova de continuidade, p é a chance de ao menos uma volta, R é o custo da primeira volta e F reúne falhas ainda não contabilizadas. Releituras usam o trecho consolidado. Se o detalhe integral for mais barato, mantenha-o no domínio afetado.

### O que bloqueia a execução ou a promoção

| Situação | Decisão e condição de retomada |
| --- | --- |
| Dependência ainda aberta ou tarefa sem pedido de execução | Manter em planejamento. Só iniciar trabalho autorizado cujas dependências diretas estejam integradas. |
| Estado impossível, duplicação de pessoa ou patrimônio, prazo perdido ou replay divergente | Interromper a publicação do trecho, preservar o último marco íntegro, localizar a primeira diferença e incluir o caso de regressão. |
| Uma pessoa conhece o que nunca percebeu ou o narrador altera o mundo | Isolar o canal, retirar a projeção afetada e comparar os mesmos ramos com o recurso ligado e desligado. |
| Evidência insuficiente, parâmetro sem fonte, custo desconhecido ou grupo mal coberto | Declarar a incerteza. O relatório pode concluir a investigação com resultado negativo. Uma funcionalidade sem evidência continua fora do domínio aprovado. |
| Um resumo regional não admite história consistente | Preservar a campanha anterior, apontar restrições incompatíveis e recompor a menor janela ainda aberta. Proibido editar silenciosamente fatos observados. |
| Vazamento de dados, licença incompatível ou revisão de formato ilegível | Suspender o artefato, testar restauração em cópia independente e registrar o responsável pelo tratamento. |
| Tempo, memória, disco ou latência de retomada excedem o orçamento do piloto | Reduzir o domínio prometido ou corrigir o gargalo e repetir o protocolo. A vila completa continua exigindo os dois extremos e os 50 anos. |

## Contrato de execução

- **Pedido e escopo.** Este documento planeja. Ele não autoriza iniciar as 125 tarefas, enviar dados a terceiros, gastar em inferência ou publicar versões. Comece pelo [guia de agentes](<docs/planning/prompts/README.md>) e pela memória local. O produto histórico e o novo modo têm fronteiras diferentes. Uma mudança de regra exige especificação e ADR.
- **Estados.** “Disponível” significa sem dependência de implementação pendente. “Aguarda” traz os IDs diretos. Quando começar, anote “Em andamento” e a branch. Para “Bloqueada”, registre motivo, responsável, evidência e ação para retomar. “Concluída” exige critérios satisfeitos, prova e PR integrado. No mesmo PR atualize a linha, a evidência do marco e a disponibilidade imediata dos sucessores. Não numere de novo as tarefas existentes.
- **Um PR por tarefa.** Branch própria e mensagem convencional. Integração por squash após verificações verdes. Sincronização por merge. Os arquivos em `docs/planning/prompts/` e as cópias abaixo devem ter o mesmo conteúdo. Modificar as duas cópias, o índice e as arestas afetadas na mesma revisão.
- **Teste primeiro e enxuto.** Antes da implementação liste os casos. Para código, guarde o teste vermelho do comportamento central e das invariantes, depois verde e refatoração. Cenários extras vão para o [backlog](<docs/engineering/test-backlog.md>). Para documentação, valide exemplos e links. Uma alteração em uma hipótese exige identificar a amostra que já foi vista. As [regras](<docs/engineering/development-rules.md>) e a [estratégia de testes](<docs/engineering/testing-strategy.md>) continuam valendo.
- **Provas técnicas.** Um artefato de execução informa tarefa, revisão, versão dos esquemas e regras, perfil, sementes, cenário, relógio simulado, hashes inicial e final, custo observado, causa de término e intervalo da primeira divergência. Registre em cada caso entrada, esperado, observado e como repetir. Acompanhe a média e o p95 sem impor um orçamento de conversa à vila.
- **Gates.** Lint, tipos, testes, E2E, cobertura, licenças, documentação, governança e varredura de segredos conforme o repositório. Linhas/ramos mínimos de 80%/70%, no motor 85%/75%, linhas novas 60%. A mutação publica evidência. Na retomada de 22/12, o maintainer autorizou execução local e no Mac mini. Siga os [limites de memória e a sequência de verificação](#como-voltar-ao-trabalho). A indisponibilidade do CI mantém pendentes os checks obrigatórios. Não invente comandos para módulos futuros.
- **Segurança.** Nenhum teste de PR depende de chave, rede de inferência, modelo real ou relógio real. A demonstração opcional com modelos usa somente o servidor local em 127.0.0.1, chave no ambiente do servidor, limites explícitos e autorização própria. O código usa os papéis `systemOne` e `textModel`. Nunca grave conteúdo privado em relatório público.
- **Reversão.** Conserve a versão anterior, a semente, o perfil e o último marco verificado. Use PR de reversão para a menor mudança causal confirmada. Versão incompatível não ganha leitura permissiva. Dados de treinamento, perfis candidatos e relatos ficam separados do estado autorizado.
- **Pesquisa.** O [pedido de pesquisa](<docs/planning/deep-research.md>) contém um índice atualizado para futuras consultas. O relatório mantém o retrato anterior. O DAG desta página rege a execução. Cada prompt informa quais seções R01 a R16 sustentam seus controles. A revisão de fontes de [PES-01](#pes-01) está na [auditoria de 2026-12-18](<docs/planning/research-audit-2026-12-18.md>); a vila pode avançar em paralelo. Uma falha no teste ou no critério complementar também bloqueia a tarefa. Documente a divergência e refaça o controle antes de liberar os dependentes.

## DAG

Cada seta parte de um pré-requisito e chega à tarefa consumidora. As tabelas são a lista de adjacência completa por destino. Cada diagrama mostra todas as arestas que terminam na frente correspondente, inclusive as que vêm de outra frente. Uma referência externa no desenho representa a mesma tarefa do índice. As frentes organizam a leitura e podem se sobrepor.

**Duas entradas independentes** — [BASE-01](#base-01) e [PES-01](#pes-01). **Uma saída** — [ENT-06](#ent-06). A numeração P00–P17 indica assunto, sem impor uma barreira global entre frentes.

| Frente | Objetivo | Tarefas | Prompts |
| --- | --- | --- | --- |
| [P00](#p00) · Contrato e linha de base | Distinguir o simulador que já existe da vila e tornar a comparação reproduzível. | 5 | [Abrir](#prompts-p00) |
| [P01](#p01) · Tempo, identidade e arquivo da vila | Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas. | 9 | [Abrir](#prompts-p01) |
| [P02](#p02) · Dois domicílios e um mês | Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador. | 7 | [Abrir](#prompts-p02) |
| [P03](#p03) · Corpo, gerações e ciclo de vida | Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas. | 7 | [Abrir](#prompts-p03) |
| [P04](#p04) · Percepção, emoção e desejos | Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas. | 8 | [Abrir](#prompts-p04) |
| [P05](#p05) · Cognição, deliberação e relações | Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências. | 10 | [Abrir](#prompts-p05) |
| [P06](#p06) · Produção, comércio e patrimônio | Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio. | 9 | [Abrir](#prompts-p06) |
| [P07](#p07) · Cultura, instituições e mudança tecnológica | Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes. | 7 | [Abrir](#prompts-p07) |
| [P08](#p08) · Vila observável e comparação dos 50 anos | Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes. | 10 | [Abrir](#prompts-p08) |
| [P09](#p09) · Interpretação e narrativa sob demanda | Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos. | 7 | [Abrir](#prompts-p09) |
| [P10](#p10) · Pesquisa, história e calibração | Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos. | 6 | [Abrir](#prompts-p10) |
| [P11](#p11) · Aprendizado entre escalas | Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha. | 5 | [Abrir](#prompts-p11) |
| [P12](#p12) · Estado, país e localidades fora de foco | Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada. | 6 | [Abrir](#prompts-p12) |
| [P13](#p13) · Volta ao foco e reconstrução completa | Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado. | 8 | [Abrir](#prompts-p13) |
| [P14](#p14) · Países, poder e conflitos históricos | Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado. | 5 | [Abrir](#prompts-p14) |
| [P15](#p15) · Mundo populacional e foco móvel | Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores. | 5 | [Abrir](#prompts-p15) |
| [P16](#p16) · NPCs, fantasia e autoria | Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva. | 5 | [Abrir](#prompts-p16) |
| [P17](#p17) · Qualidade, distribuição e manutenção | Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas. | 6 | [Abrir](#prompts-p17) |

### P00

Contrato e linha de base · [Prompts da frente](#prompts-p00) · [Índice](#dag)

Distinguir o simulador que já existe da vila e tornar a comparação reproduzível. Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [BASE-01](<docs/planning/prompts/BASE-01.md>) | [Fixar o contrato observável da vila](#base-01) | — | ✅ contrato observável em docs/architecture/village.md no PR #89 |
| [BASE-02](<docs/planning/prompts/BASE-02.md>) | [Preservar a referência das conversas](#base-02) | [BASE-01](#base-01) | ✅ manifesto em eval/legacy/manifest.json e conferência em npm run eval:legacy no PR #93 |
| [BASE-03](<docs/planning/prompts/BASE-03.md>) | [Definir o protocolo de medição antes de otimizar](#base-03) | [BASE-01](#base-01) | ✅ protocolo em docs/engineering/village-performance.md no PR #92 |
| [BASE-04](<docs/planning/prompts/BASE-04.md>) | [Escolher as hipóteses históricas e os controles](#base-04) | [BASE-01](#base-01) | ✅ [Hipóteses históricas e critérios de inconclusão](<docs/engineering/historical-validation.md>) no PR #91 |
| [BASE-05](<docs/planning/prompts/BASE-05.md>) | [Isolar o núcleo de toda inferência narrativa](#base-05) | [BASE-02](#base-02) | ✅ controle de fronteira em eval/independence/manifest.json e scripts/eval/independence.test.ts no PR #96 |

```mermaid
flowchart LR
  BASE01["BASE-01"]
  BASE02["BASE-02"]
  BASE03["BASE-03"]
  BASE04["BASE-04"]
  BASE05["BASE-05"]
  BASE01 --> BASE02
  BASE01 --> BASE03
  BASE01 --> BASE04
  BASE02 --> BASE05
```

### P01

Tempo, identidade e arquivo da vila · [Prompts da frente](#prompts-p01) · [Índice](#dag)

Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas. O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [TEM-01](<docs/planning/prompts/TEM-01.md>) | [Criar identidade persistente e calendário civil](#tem-01) | [BASE-05](#base-05) | ✅ identidade e calendário em [docs/engineering/village-time.md](<docs/engineering/village-time.md>) e packages/engine/src/village/ no PR #99 |
| [TEM-02](<docs/planning/prompts/TEM-02.md>) | [Separar sorteios por propósito e entidade](#tem-02) | [TEM-01](#tem-01) | ✅ sorteios endereçados em [docs/engineering/village-draws.md](<docs/engineering/village-draws.md>), vetores em [eval/village/draws](<eval/village/draws/README.md>) no PR #100 |
| [TEM-03](<docs/planning/prompts/TEM-03.md>) | [Ordenar, cancelar e reagendar eventos](#tem-03) | [TEM-01](#tem-01) | ✅ agenda lógica, cancelamento e cascatas em [docs/engineering/village-schedule.md](<docs/engineering/village-schedule.md>), comparação em [eval/village/schedule](<eval/village/schedule/README.md>) no PR #101 |
| [TEM-04](<docs/planning/prompts/TEM-04.md>) | [Resolver disputas no mesmo instante](#tem-04) | [TEM-02](#tem-02), [TEM-03](#tem-03) | ✅ redutor de transações, arbitragem e registro causal em [docs/engineering/village-transactions.md](<docs/engineering/village-transactions.md>) no PR #102 |
| [TEM-05](<docs/planning/prompts/TEM-05.md>) | [Executar até uma data sem varrer segundos vazios](#tem-05) | [TEM-04](#tem-04), [BASE-03](#base-03) | ✅ avanço puro, contadores passivos com restos, resultados separados e cenário de um mês em [docs/engineering/village-advance.md](<docs/engineering/village-advance.md>), comparação em [eval/village/advance](<eval/village/advance/README.md>) no PR #103 |
| [ARQ-01](<docs/planning/prompts/ARQ-01.md>) | [Versionar fatos, evidências e registros privados](#arq-01) | [TEM-04](#tem-04) | ✅ arquivo canônico, cópias privadas e projeções versionadas em [docs/engineering/village-archive.md](<docs/engineering/village-archive.md>) no PR #104 |
| [ARQ-02](<docs/planning/prompts/ARQ-02.md>) | [Criar pontos de restauração e replay incremental](#arq-02) | [ARQ-01](#arq-01), [TEM-05](#tem-05) | ✅ instantâneos versionados, log por páginas e manifesto confirmado em [docs/engineering/village-checkpoints.md](<docs/engineering/village-checkpoints.md>), exemplo em [eval/village/checkpoints](<eval/village/checkpoints/README.md>) no PR #106 |
| [ARQ-03](<docs/planning/prompts/ARQ-03.md>) | [Persistir campanhas longas sem um único envio gigante](#arq-03) | [ARQ-02](#arq-02) | ✅ blocos canônicos, índice atômico, revisão esperada e recibos idempotentes em [docs/engineering/village-storage.md](<docs/engineering/village-storage.md>) no PR #110 |
| [ARQ-04](<docs/planning/prompts/ARQ-04.md>) | [Abrir ramos independentes da mesma campanha](#arq-04) | [ARQ-03](#arq-03) | ✅ Corte no dia 15 e reabertura em duas ordens com saldos isolados em [verificação de ARQ-04](<docs/evaluation/2026-12-22-arq-04-village-branches.md>) no PR #121 |

```mermaid
flowchart LR
  BASE05["BASE-05"]
  TEM01["TEM-01"]
  TEM02["TEM-02"]
  TEM03["TEM-03"]
  TEM04["TEM-04"]
  BASE03["BASE-03"]
  TEM05["TEM-05"]
  ARQ01["ARQ-01"]
  ARQ02["ARQ-02"]
  ARQ03["ARQ-03"]
  ARQ04["ARQ-04"]
  BASE05 --> TEM01
  TEM01 --> TEM02
  TEM01 --> TEM03
  TEM02 --> TEM04
  TEM03 --> TEM04
  TEM04 --> TEM05
  BASE03 --> TEM05
  TEM04 --> ARQ01
  ARQ01 --> ARQ02
  TEM05 --> ARQ02
  ARQ02 --> ARQ03
  ARQ03 --> ARQ04
```

### P02

Dois domicílios e um mês · [Prompts da frente](#prompts-p02) · [Índice](#dag)

Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador. Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [LAR-01](<docs/planning/prompts/LAR-01.md>) | [Criar pessoas, domicílios e locais funcionais](#lar-01) | [TEM-05](#tem-05) | ✅ fundação, moradores, domicílios e locais em [docs/engineering/village-foundation.md](<docs/engineering/village-foundation.md>), caso em [eval/village/foundation](<eval/village/foundation/README.md>) no PR #105 |
| [LAR-02](<docs/planning/prompts/LAR-02.md>) | [Simular saídas, encontros e retorno a casa](#lar-02) | [LAR-01](#lar-01) | ✅ agenda, presença, trânsito e encontros em [docs/engineering/village-visits.md](<docs/engineering/village-visits.md>), caso em [eval/village/visits](<eval/village/visits/README.md>) no PR #107 |
| [LAR-03](<docs/planning/prompts/LAR-03.md>) | [Conectar o motor de conversas ao calendário](#lar-03) | [LAR-02](#lar-02), [ARQ-01](#arq-01) | ✅ adaptador de encontro, continuação, projeção e fatos temporais em [docs/engineering/village-encounters.md](<docs/engineering/village-encounters.md>), caso em [eval/village/encounters](<eval/village/encounters/README.md>) no PR #111 |
| [LAR-04](<docs/planning/prompts/LAR-04.md>) | [Escriturar estoques, moeda e compromissos financeiros](#lar-04) | [LAR-01](#lar-01), [ARQ-01](#arq-01) | ✅ livros, reservas e obrigações em [docs/engineering/village-ledgers.md](<docs/engineering/village-ledgers.md>), caso em [eval/village/ledgers](<eval/village/ledgers/README.md>) no PR #109 |
| [LAR-05](<docs/planning/prompts/LAR-05.md>) | [Separar propriedade, uso, posse e moradia](#lar-05) | [LAR-02](#lar-02), [LAR-04](#lar-04) | ✅ Venda com ocupação preservada, despejo com alternativas e notícias datadas em [verificação de LAR-05](<docs/evaluation/2026-12-22-lar-05-village-rights.md>) no PR #120 |
| [LAR-06](<docs/planning/prompts/LAR-06.md>) | [Disputar tempo entre jornada, descanso e lazer](#lar-06) | [LAR-02](#lar-02), [LAR-04](#lar-04) | ✅ tempo, renda, alternativas e fila de uso sem sobreposição em [verificação de LAR-06](<docs/evaluation/2026-12-22-lar-06-village-routines.md>) no PR #119 |
| [LAR-07](<docs/planning/prompts/LAR-07.md>) | [Demonstrar o primeiro mês de autonomia](#lar-07) | [LAR-03](#lar-03), [LAR-05](#lar-05), [LAR-06](#lar-06), [ARQ-04](#arq-04) | ✅ Primeiro mês com 96 cruzamentos sem divergência e 16 sementes de decisões livres em [verificação de LAR-07](<docs/evaluation/2026-12-22-lar-07-first-month.md>) no PR #129 |

```mermaid
flowchart LR
  TEM05["TEM-05"]
  LAR01["LAR-01"]
  LAR02["LAR-02"]
  ARQ01["ARQ-01"]
  LAR03["LAR-03"]
  LAR04["LAR-04"]
  LAR05["LAR-05"]
  LAR06["LAR-06"]
  ARQ04["ARQ-04"]
  LAR07["LAR-07"]
  TEM05 --> LAR01
  LAR01 --> LAR02
  LAR02 --> LAR03
  ARQ01 --> LAR03
  LAR01 --> LAR04
  ARQ01 --> LAR04
  LAR02 --> LAR05
  LAR04 --> LAR05
  LAR02 --> LAR06
  LAR04 --> LAR06
  LAR03 --> LAR07
  LAR05 --> LAR07
  LAR06 --> LAR07
  ARQ04 --> LAR07
```

### P03

Corpo, gerações e ciclo de vida · [Prompts da frente](#prompts-p03) · [Índice](#dag)

Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas. As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [VID-01](<docs/planning/prompts/VID-01.md>) | [Representar infância, maturidade e envelhecimento](#vid-01) | [LAR-01](#lar-01) | ✅ estágios de vida, capacidade funcional, incerteza de nascimento e eventos em [docs/engineering/village-life-stages.md](<docs/engineering/village-life-stages.md>), caso em [eval/village/life](<eval/village/life/README.md>) no PR #108 |
| [VID-02](<docs/planning/prompts/VID-02.md>) | [Integrar sono, alimentação, água e higiene](#vid-02) | [VID-01](#vid-01), [LAR-06](#lar-06) | ✅ Consumo único e interrupção no mesmo segundo em avanços contínuos e fracionados em [verificação de VID-02](<docs/evaluation/2026-12-22-vid-02-village-needs.md>) no PR #122 |
| [VID-03](<docs/planning/prompts/VID-03.md>) | [Modelar saúde funcional, lesões e recuperação](#vid-03) | [VID-02](#vid-02) | ✅ Limites funcionais, reservas e atendimento conciliados por minuto, inclusive nas interrupções em [verificação de VID-03](<docs/evaluation/2026-12-22-vid-03-village-health.md>) no PR #128 |
| [VID-04](<docs/planning/prompts/VID-04.md>) | [Representar parentesco e predisposições herdadas](#vid-04) | [VID-01](#vid-01), [TEM-02](#tem-02) | ✅ Parentesco, criação e herança reconciliados após a retomada da coorte em [verificação de VID-04](<docs/evaluation/2026-12-22-vid-04-village-family.md>) no PR #125 |
| [VID-05](<docs/planning/prompts/VID-05.md>) | [Acompanhar fertilidade, gestação, nascimento e cuidado](#vid-05) | [VID-03](#vid-03), [VID-04](#vid-04), [LAR-05](#lar-05) | ✅ O nascimento registrou uma identidade nos quatro cortes e a perda do cuidador deixou 80 minutos de falta visível em [verificação de VID-05](<docs/evaluation/2026-12-22-vid-05-village-births.md>) no PR #133 |
| [VID-06](<docs/planning/prompts/VID-06.md>) | [Encerrar a vida e cancelar compromissos futuros](#vid-06) | [VID-03](#vid-03), [VID-04](#vid-04), [LAR-05](#lar-05) | ✅ Uma morte interrompeu o turno, preservou a dívida e o salário e só chegou ao parente 120 segundos depois em [verificação de VID-06](<docs/evaluation/2026-12-22-vid-06-village-mortality.md>) no PR #134 |
| [VID-07](<docs/planning/prompts/VID-07.md>) | [Conferir balanço demográfico de uma família](#vid-07) | [VID-05](#vid-05), [VID-06](#vid-06), [LAR-07](#lar-07) | ✅ Os 140 balanços anuais fecharam, a demanda de 80 minutos sobreviveu à perda do cuidador e a região voltou a 13 moradores em [verificação de VID-07](<docs/evaluation/2026-12-22-vid-07-village-demography.md>) no PR #138 |

```mermaid
flowchart LR
  LAR01["LAR-01"]
  VID01["VID-01"]
  LAR06["LAR-06"]
  VID02["VID-02"]
  VID03["VID-03"]
  TEM02["TEM-02"]
  VID04["VID-04"]
  LAR05["LAR-05"]
  VID05["VID-05"]
  VID06["VID-06"]
  LAR07["LAR-07"]
  VID07["VID-07"]
  LAR01 --> VID01
  VID01 --> VID02
  LAR06 --> VID02
  VID02 --> VID03
  VID01 --> VID04
  TEM02 --> VID04
  VID03 --> VID05
  VID04 --> VID05
  LAR05 --> VID05
  VID03 --> VID06
  VID04 --> VID06
  LAR05 --> VID06
  VID05 --> VID07
  VID06 --> VID07
  LAR07 --> VID07
```

### P04

Percepção, emoção e desejos · [Prompts da frente](#prompts-p04) · [Índice](#dag)

Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas. Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [PSI-01](<docs/planning/prompts/PSI-01.md>) | [Separar a história da memória dos moradores](#psi-01) | [LAR-03](#lar-03), [ARQ-02](#arq-02) | ✅ episódios privados, esquecimento e dívida preservada em [verificação de PSI-01](<docs/evaluation/2026-12-22-psi-01-village-episodes.md>) no PR #117 |
| [PSI-02](<docs/planning/prompts/PSI-02.md>) | [Revisar crenças, rumores e correções](#psi-02) | [PSI-01](#psi-01) | ✅ Dez ecos conservaram a mesma raiz e a retratação de E1 mudou só a leitura de quem a ouviu em [verificação de PSI-02](<docs/evaluation/2026-12-22-psi-02-village-claims.md>) no PR #131 |
| [PSI-03](<docs/planning/prompts/PSI-03.md>) | [Fazer emoções e estresse persistirem pelo tempo certo](#psi-03) | [VID-02](#vid-02), [PSI-01](#psi-01) | ✅ Recuperação emocional por atividade e transporte dos restos conferidos em janelas de 12 e 24 horas em [verificação de PSI-03](<docs/evaluation/2026-12-22-psi-03-village-emotions.md>) no PR #127 |
| [PSI-04](<docs/planning/prompts/PSI-04.md>) | [Formar traços a partir da infância e da convivência](#psi-04) | [VID-04](#vid-04), [PSI-03](#psi-03) | ✅ Duas infâncias com a mesma predisposição conservaram traços distintos após 20 anos e a reabertura em [verificação de PSI-04](<docs/evaluation/2026-12-22-psi-04-village-traits.md>) no PR #132 |
| [PSI-05](<docs/planning/prompts/PSI-05.md>) | [Atribuir valor pessoal a pessoas, coisas e ideais](#psi-05) | [PSI-04](#psi-04), [LAR-05](#lar-05) | ✅ O título da casa passou para outro dono com apego intacto e os três controles de partilha fecharam em [verificação de PSI-05](<docs/evaluation/2026-12-22-psi-05-village-values.md>) no PR #135 |
| [PSI-06](<docs/planning/prompts/PSI-06.md>) | [Transformar necessidades em desejos de moradia e posses](#psi-06) | [PSI-05](#psi-05), [LAR-06](#lar-06) | ✅ A história pessoal inverteu prioridades de moradia e os 18 reservados deixaram só 2 livres para um aluguel de 5 em [verificação de PSI-06](<docs/evaluation/2026-12-22-psi-06-village-material-goals.md>) no PR #141 |
| [PSI-07](<docs/planning/prompts/PSI-07.md>) | [Dar preferências, amizades e custo ao lazer](#psi-07) | [PSI-05](#psi-05), [LAR-06](#lar-06) | ✅ Uma hora de lazer respeitou o caixa e a agenda de cada participante, com prática e perda de interesse após quatro sessões em [verificação de PSI-07](<docs/evaluation/2026-12-22-psi-07-village-leisure.md>) no PR #140 |
| [PSI-08](<docs/planning/prompts/PSI-08.md>) | [Permitir reflexão espontânea e ruminação](#psi-08) | [PSI-02](#psi-02), [PSI-03](#psi-03) | ✅ Dez reflexões consumiram 600 segundos com uma só fonte e oito retomadas sem divergência em [verificação de PSI-08](<docs/evaluation/2026-12-22-psi-08-village-reflections.md>) no PR #139 |

```mermaid
flowchart LR
  LAR03["LAR-03"]
  ARQ02["ARQ-02"]
  PSI01["PSI-01"]
  PSI02["PSI-02"]
  VID02["VID-02"]
  PSI03["PSI-03"]
  VID04["VID-04"]
  PSI04["PSI-04"]
  LAR05["LAR-05"]
  PSI05["PSI-05"]
  LAR06["LAR-06"]
  PSI06["PSI-06"]
  PSI07["PSI-07"]
  PSI08["PSI-08"]
  LAR03 --> PSI01
  ARQ02 --> PSI01
  PSI01 --> PSI02
  VID02 --> PSI03
  PSI01 --> PSI03
  VID04 --> PSI04
  PSI03 --> PSI04
  PSI04 --> PSI05
  LAR05 --> PSI05
  PSI05 --> PSI06
  LAR06 --> PSI06
  PSI05 --> PSI07
  LAR06 --> PSI07
  PSI02 --> PSI08
  PSI03 --> PSI08
```

### P05

Cognição, deliberação e relações · [Prompts da frente](#prompts-p05) · [Índice](#dag)

Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências. Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [MEN-01](<docs/planning/prompts/MEN-01.md>) | [Limitar o raciocínio sobre a mente alheia](#men-01) | [PSI-02](#psi-02), [PSI-04](#psi-04) | ✅ O segredo privado só alterou a leitura após a primeira pista e a consulta cíclica respeitou o teto de 64 nós em [verificação de MEN-01](<docs/evaluation/2026-12-22-men-01-village-inference.md>) no PR #143 |
| [MEN-02](<docs/planning/prompts/MEN-02.md>) | [Organizar projetos de vida e objetivos conflitantes](#men-02) | [PSI-06](#psi-06), [PSI-07](#psi-07), [PSI-08](#psi-08) | ✅ Metas persistentes, adiamento e reservas sem sobreposição em [verificação de MEN-02](<docs/evaluation/2026-12-22-men-02-village-goals.md>) no PR #144 |
| [MEN-03](<docs/planning/prompts/MEN-03.md>) | [Imaginar futuros com conhecimento incompleto](#men-03) | [MEN-01](#men-01), [MEN-02](#men-02) | ✅ A notícia recebida mudou a escolha da aula de 4 para o trabalho de 3 sem movimentar recursos nem alterar o sorteio. em [verificação de MEN-03](<docs/evaluation/2026-12-22-men-03-village-outcomes.md>) no PR #148 |
| [MEN-04](<docs/planning/prompts/MEN-04.md>) | [Ponderar ganho, risco, coragem e estresse](#men-04) | [MEN-03](#men-03) | ✅ O efeito sobre o filho elevou a missão de 2 para 8 e a espera sob pressão caiu de −8 para −18. em [verificação de MEN-04](<docs/evaluation/2026-12-22-men-04-village-risk.md>) no PR #150 |
| [MEN-05](<docs/planning/prompts/MEN-05.md>) | [Permitir ruptura excepcional de princípios](#men-05) | [MEN-04](#men-04) | ✅ As 16 combinações separaram benefício, urgência e convicção. A culpa dependeu do recibo percebido da execução. As 20 repetições coincidiram. em [verificação de MEN-05](<docs/evaluation/2026-12-22-men-05-village-principles.md>) no PR #153 |
| [MEN-06](<docs/planning/prompts/MEN-06.md>) | [Montar e revisar planos por ações conhecidas](#men-06) | [MEN-04](#men-04) | ✅ O compromisso reservou recursos e uma pista pessoal interrompeu o plano sem desfazer custos pagos. As dez repetições e a retomada coincidiram. em [verificação de MEN-06](<docs/evaluation/2026-12-22-men-06-village-plans.md>) no PR #154 |
| [MEN-07](<docs/planning/prompts/MEN-07.md>) | [Transmitir estratégias e conhecimentos entre gerações](#men-07) | [MEN-06](#men-06), [PSI-04](#psi-04) | ✅ Os irmãos aprenderam só após exposição e prática. Nas 560 combinações, houve 70 aquisições e 15 transmissões possíveis. em [verificação de MEN-07](<docs/evaluation/2026-12-22-men-07-village-skills.md>) no PR #156 |
| [DIL-01](<docs/planning/prompts/DIL-01.md>) | [Resolver o significado de uma conversa sem palavras](#dil-01) | [MEN-01](#men-01), [MEN-02](#men-02), [LAR-03](#lar-03) | ✅ A percepção parcial preservou o sigilo dos termos e só o desembolso comprovado transferiu as 100 moedas. em [verificação de DIL-01](<docs/evaluation/2026-12-22-dil-01-village-exchanges.md>) no PR #149 |
| [DIL-02](<docs/planning/prompts/DIL-02.md>) | [Sustentar confiança, conflito e reparação no tempo](#dil-02) | [DIL-01](#dil-01), [MEN-05](#men-05) | ✅ A retratação mudou só a crença de quem a ouviu. Nas 2.016 leituras de compromisso a confiança subiu uma única vez por quitação. [Verificação de DIL-02](<docs/evaluation/2026-12-22-dil-02-village-relationships.md>) no PR #157 |
| [DIL-03](<docs/planning/prompts/DIL-03.md>) | [Verificar que uma história de vida muda decisões](#dil-03) | [DIL-02](#dil-02), [MEN-07](#men-07), [VID-07](#vid-07) | Disponível |

```mermaid
flowchart LR
  PSI02["PSI-02"]
  PSI04["PSI-04"]
  MEN01["MEN-01"]
  PSI06["PSI-06"]
  PSI07["PSI-07"]
  PSI08["PSI-08"]
  MEN02["MEN-02"]
  MEN03["MEN-03"]
  MEN04["MEN-04"]
  MEN05["MEN-05"]
  MEN06["MEN-06"]
  MEN07["MEN-07"]
  LAR03["LAR-03"]
  DIL01["DIL-01"]
  DIL02["DIL-02"]
  VID07["VID-07"]
  DIL03["DIL-03"]
  PSI02 --> MEN01
  PSI04 --> MEN01
  PSI06 --> MEN02
  PSI07 --> MEN02
  PSI08 --> MEN02
  MEN01 --> MEN03
  MEN02 --> MEN03
  MEN03 --> MEN04
  MEN04 --> MEN05
  MEN04 --> MEN06
  MEN06 --> MEN07
  PSI04 --> MEN07
  MEN01 --> DIL01
  MEN02 --> DIL01
  LAR03 --> DIL01
  DIL01 --> DIL02
  MEN05 --> DIL02
  DIL02 --> DIL03
  MEN07 --> DIL03
  VID07 --> DIL03
```

### P06

Produção, comércio e patrimônio · [Prompts da frente](#prompts-p06) · [Índice](#dag)

Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio. Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [ECO-01](<docs/planning/prompts/ECO-01.md>) | [Distinguir lotes de bens únicos](#eco-01) | [LAR-05](#lar-05) | ✅ Lotes com origem, reparo, cotas e direitos de imóveis reconciliados em 11 cortes em [verificação de ECO-01](<docs/evaluation/2026-12-22-eco-01-village-economy.md>) no PR #124 |
| [ECO-02](<docs/planning/prompts/ECO-02.md>) | [Converter trabalho e recursos em produção](#eco-02) | [ECO-01](#eco-01), [LAR-06](#lar-06) | ✅ Colheita, moagem e alimento reconciliados com reservas, perdas e trabalho realizado em seis cenários em [verificação de ECO-02](<docs/evaluation/2026-12-22-eco-02-village-production.md>) no PR #130 |
| [ECO-03](<docs/planning/prompts/ECO-03.md>) | [Contratar pessoas e remunerar trabalho](#eco-03) | [ECO-02](#eco-02), [VID-03](#vid-03) | ✅ Sete folhas reconciliadas, 1.817 segundos de trabalho até o corte e cobrança duplicada recusada no espólio em [verificação de ECO-03](<docs/evaluation/2026-12-22-eco-03-village-payroll.md>) no PR #136 |
| [ECO-04](<docs/planning/prompts/ECO-04.md>) | [Formar preços em mercados locais](#eco-04) | [ECO-02](#eco-02), [LAR-04](#lar-04) | ✅ As 2.166 permutações repetiram os mesmos pares com preços 9 e 8 e dois mercados sem cotação em [verificação de ECO-04](<docs/evaluation/2026-12-22-eco-04-village-market.md>) no PR #137 |
| [ECO-05](<docs/planning/prompts/ECO-05.md>) | [Disputar orçamento entre moradia, consumo e lazer](#eco-05) | [ECO-03](#eco-03), [ECO-04](#eco-04), [PSI-07](#psi-07) | ✅ Caixa do lar, consumo autorizado e cuidado com patrimônios separados em [verificação de ECO-05](<docs/evaluation/2026-12-22-eco-05-village-budget.md>) no PR #145 |
| [ECO-06](<docs/planning/prompts/ECO-06.md>) | [Ligar promessas financeiras a crédito e inadimplência](#eco-06) | [ECO-04](#eco-04), [DIL-01](#dil-01), [MEN-04](#men-04) | ✅ As parcelas conservaram os direitos e a identidade do contrato. O rumor não quitou o saldo e os 495 pares de pagamentos reconciliaram caixas e garantias. em [verificação de ECO-06](<docs/evaluation/2026-12-22-eco-06-village-credit.md>) no PR #155 |
| [ECO-07](<docs/planning/prompts/ECO-07.md>) | [Transferir patrimônio preservando vínculos e direitos](#eco-07) | [ECO-06](#eco-06), [ECO-05](#eco-05), [PSI-05](#psi-05) | Disponível |
| [ECO-08](<docs/planning/prompts/ECO-08.md>) | [Resolver dívidas e heranças entre gerações](#eco-08) | [ECO-07](#eco-07), [VID-07](#vid-07) | Aguarda |
| [ECO-09](<docs/planning/prompts/ECO-09.md>) | [Auditar uma economia doméstica durante uma década](#eco-09) | [ECO-08](#eco-08), [DIL-03](#dil-03) | Aguarda |

```mermaid
flowchart LR
  LAR05["LAR-05"]
  ECO01["ECO-01"]
  LAR06["LAR-06"]
  ECO02["ECO-02"]
  VID03["VID-03"]
  ECO03["ECO-03"]
  LAR04["LAR-04"]
  ECO04["ECO-04"]
  PSI07["PSI-07"]
  ECO05["ECO-05"]
  DIL01["DIL-01"]
  MEN04["MEN-04"]
  ECO06["ECO-06"]
  PSI05["PSI-05"]
  ECO07["ECO-07"]
  VID07["VID-07"]
  ECO08["ECO-08"]
  DIL03["DIL-03"]
  ECO09["ECO-09"]
  LAR05 --> ECO01
  ECO01 --> ECO02
  LAR06 --> ECO02
  ECO02 --> ECO03
  VID03 --> ECO03
  ECO02 --> ECO04
  LAR04 --> ECO04
  ECO03 --> ECO05
  ECO04 --> ECO05
  PSI07 --> ECO05
  ECO04 --> ECO06
  DIL01 --> ECO06
  MEN04 --> ECO06
  ECO06 --> ECO07
  ECO05 --> ECO07
  PSI05 --> ECO07
  ECO07 --> ECO08
  VID07 --> ECO08
  ECO08 --> ECO09
  DIL03 --> ECO09
```

### P07

Cultura, instituições e mudança tecnológica · [Prompts da frente](#prompts-p07) · [Índice](#dag)

Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes. O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [CUL-01](<docs/planning/prompts/CUL-01.md>) | [Transmitir e contestar costumes](#cul-01) | [MEN-07](#men-07), [DIL-02](#dil-02) | Disponível |
| [CUL-02](<docs/planning/prompts/CUL-02.md>) | [Formar, manter e dissolver relações domésticas](#cul-02) | [CUL-01](#cul-01), [VID-05](#vid-05), [LAR-05](#lar-05) | Aguarda |
| [POD-01](<docs/planning/prompts/POD-01.md>) | [Representar autoridade, delegação e contestação](#pod-01) | [CUL-01](#cul-01), [ECO-03](#eco-03) | Aguarda |
| [POD-02](<docs/planning/prompts/POD-02.md>) | [Simular sucessão, perda de poder e transformação institucional](#pod-02) | [POD-01](#pod-01), [ECO-08](#eco-08), [CUL-02](#cul-02) | Aguarda |
| [POD-03](<docs/planning/prompts/POD-03.md>) | [Cobrar impostos e financiar bens comuns](#pod-03) | [POD-01](#pod-01), [ECO-06](#eco-06) | Aguarda |
| [TEC-01](<docs/planning/prompts/TEC-01.md>) | [Permitir invenção e adoção de técnicas](#tec-01) | [MEN-07](#men-07), [ECO-02](#eco-02) | Disponível |
| [TEC-02](<docs/planning/prompts/TEC-02.md>) | [Medir efeitos indiretos da inovação](#tec-02) | [TEC-01](#tec-01), [POD-03](#pod-03), [ECO-07](#eco-07) | Aguarda |

```mermaid
flowchart LR
  MEN07["MEN-07"]
  DIL02["DIL-02"]
  CUL01["CUL-01"]
  VID05["VID-05"]
  LAR05["LAR-05"]
  CUL02["CUL-02"]
  ECO03["ECO-03"]
  POD01["POD-01"]
  ECO08["ECO-08"]
  POD02["POD-02"]
  ECO06["ECO-06"]
  POD03["POD-03"]
  ECO02["ECO-02"]
  TEC01["TEC-01"]
  ECO07["ECO-07"]
  TEC02["TEC-02"]
  MEN07 --> CUL01
  DIL02 --> CUL01
  CUL01 --> CUL02
  VID05 --> CUL02
  LAR05 --> CUL02
  CUL01 --> POD01
  ECO03 --> POD01
  POD01 --> POD02
  ECO08 --> POD02
  CUL02 --> POD02
  POD01 --> POD03
  ECO06 --> POD03
  MEN07 --> TEC01
  ECO02 --> TEC01
  TEC01 --> TEC02
  POD03 --> TEC02
  ECO07 --> TEC02
```

### P08

Vila observável e comparação dos 50 anos · [Prompts da frente](#prompts-p08) · [Índice](#dag)

Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes. A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [VIL-01](<docs/planning/prompts/VIL-01.md>) | [Fundar uma população por parâmetros explícitos](#vil-01) | [LAR-07](#lar-07), [VID-07](#vid-07) | ✅ As 325 configurações fecharam lares, vínculos e recursos, com até 300 fundadores e saldo de 305 no censo dirigido em [verificação de VIL-01](<docs/evaluation/2026-12-22-vil-01-village-population.md>) no PR #142 |
| [VIL-02](<docs/planning/prompts/VIL-02.md>) | [Indexar relações e compromissos ativos](#vil-02) | [VIL-01](#vil-01), [PSI-01](#psi-01) | ✅ Contatos, prazos remotos e empates confirmados contra varredura integral em [verificação de VIL-02](<docs/evaluation/2026-12-22-vil-02-village-contacts.md>) no PR #146 |
| [VIL-03](<docs/planning/prompts/VIL-03.md>) | [Medir o piloto de um ano e congelar orçamento](#vil-03) | [VIL-02](#vil-02), [BASE-03](#base-03), [ECO-05](#eco-05) | ✅ Os 60 pares anuais e os 60 ramos de junho fecharam a conta em 12 fundações. A ficha foi congelada e a reserva segue fechada. em [verificação de VIL-03](<docs/evaluation/2026-12-22-vil-03-village-pilot.md>) no PR #151 |
| [OBSERV-01](<docs/planning/prompts/OBSERV-01.md>) | [Criar e acompanhar uma vila no navegador](#observ-01) | [VIL-01](#vil-01), [ARQ-04](#arq-04) | ✅ Configuração, pausa e retomada por teclado com publicação confirmada em [verificação de OBSERV-01](<docs/evaluation/2026-12-22-observ-01-village-observatory.md>) no PR #147 |
| [OBSERV-02](<docs/planning/prompts/OBSERV-02.md>) | [Explorar a vida de um morador e de seus bens](#observ-02) | [OBSERV-01](#observ-01), [DIL-03](#dil-03), [ECO-07](#eco-07) | Aguarda |
| [OBSERV-03](<docs/planning/prompts/OBSERV-03.md>) | [Comparar indicadores coletivos com histórias individuais](#observ-03) | [OBSERV-01](#observ-01), [VIL-03](#vil-03) | Disponível |
| [VIL-04](<docs/planning/prompts/VIL-04.md>) | [Integrar crescimento, migração e ciclos coletivos](#vil-04) | [VIL-03](#vil-03), [ECO-09](#eco-09), [POD-02](#pod-02), [TEC-02](#tec-02) | Aguarda |
| [VIL-05](<docs/planning/prompts/VIL-05.md>) | [Validar cinquenta anos nos dois tamanhos de vila](#vil-05) | [VIL-04](#vil-04), [OBSERV-02](#observ-02), [OBSERV-03](#observ-03) | Aguarda |
| [VIL-06](<docs/planning/prompts/VIL-06.md>) | [Comparar vilas gêmeas com e sem inovação](#vil-06) | [VIL-05](#vil-05), [BASE-04](#base-04) | Aguarda |
| [VIL-07](<docs/planning/prompts/VIL-07.md>) | [Decidir a primeira entrega da vila](#vil-07) | [VIL-06](#vil-06) | Aguarda |

```mermaid
flowchart LR
  LAR07["LAR-07"]
  VID07["VID-07"]
  VIL01["VIL-01"]
  PSI01["PSI-01"]
  VIL02["VIL-02"]
  BASE03["BASE-03"]
  ECO05["ECO-05"]
  VIL03["VIL-03"]
  ARQ04["ARQ-04"]
  OBSERV01["OBSERV-01"]
  DIL03["DIL-03"]
  ECO07["ECO-07"]
  OBSERV02["OBSERV-02"]
  OBSERV03["OBSERV-03"]
  ECO09["ECO-09"]
  POD02["POD-02"]
  TEC02["TEC-02"]
  VIL04["VIL-04"]
  VIL05["VIL-05"]
  BASE04["BASE-04"]
  VIL06["VIL-06"]
  VIL07["VIL-07"]
  LAR07 --> VIL01
  VID07 --> VIL01
  VIL01 --> VIL02
  PSI01 --> VIL02
  VIL02 --> VIL03
  BASE03 --> VIL03
  ECO05 --> VIL03
  VIL01 --> OBSERV01
  ARQ04 --> OBSERV01
  OBSERV01 --> OBSERV02
  DIL03 --> OBSERV02
  ECO07 --> OBSERV02
  OBSERV01 --> OBSERV03
  VIL03 --> OBSERV03
  VIL03 --> VIL04
  ECO09 --> VIL04
  POD02 --> VIL04
  TEC02 --> VIL04
  VIL04 --> VIL05
  OBSERV02 --> VIL05
  OBSERV03 --> VIL05
  VIL05 --> VIL06
  BASE04 --> VIL06
  VIL06 --> VIL07
```

### P09

Interpretação e narrativa sob demanda · [Prompts da frente](#prompts-p09) · [Índice](#dag)

Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos. Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [NAR-01](<docs/planning/prompts/NAR-01.md>) | [Selecionar evidência por época e observador](#nar-01) | [OBSERV-02](#observ-02), [POD-02](#pod-02) | Aguarda |
| [NAR-02](<docs/planning/prompts/NAR-02.md>) | [Classificar fenômenos com o Decision 2](#nar-02) | [NAR-01](#nar-01) | Aguarda |
| [NAR-03](<docs/planning/prompts/NAR-03.md>) | [Reutilizar interpretações compatíveis](#nar-03) | [NAR-02](#nar-02), [ARQ-04](#arq-04) | Aguarda |
| [NAR-04](<docs/planning/prompts/NAR-04.md>) | [Transformar atos e pensamentos em diálogos](#nar-04) | [NAR-03](#nar-03) | Aguarda |
| [NAR-05](<docs/planning/prompts/NAR-05.md>) | [Gerar crônicas e biografias com procedência](#nar-05) | [NAR-03](#nar-03), [VIL-04](#vil-04) | Aguarda |
| [NAR-06](<docs/planning/prompts/NAR-06.md>) | [Oferecer leitura sob demanda com custo visível](#nar-06) | [NAR-04](#nar-04), [NAR-05](#nar-05) | Aguarda |
| [NAR-07](<docs/planning/prompts/NAR-07.md>) | [Provar que a história independe da narração](#nar-07) | [NAR-06](#nar-06), [VIL-05](#vil-05) | Aguarda |

```mermaid
flowchart LR
  OBSERV02["OBSERV-02"]
  POD02["POD-02"]
  NAR01["NAR-01"]
  NAR02["NAR-02"]
  ARQ04["ARQ-04"]
  NAR03["NAR-03"]
  NAR04["NAR-04"]
  VIL04["VIL-04"]
  NAR05["NAR-05"]
  NAR06["NAR-06"]
  VIL05["VIL-05"]
  NAR07["NAR-07"]
  OBSERV02 --> NAR01
  POD02 --> NAR01
  NAR01 --> NAR02
  NAR02 --> NAR03
  ARQ04 --> NAR03
  NAR03 --> NAR04
  NAR03 --> NAR05
  VIL04 --> NAR05
  NAR04 --> NAR06
  NAR05 --> NAR06
  NAR06 --> NAR07
  VIL05 --> NAR07
```

### P10

Pesquisa, história e calibração · [Prompts da frente](#prompts-p10) · [Índice](#dag)

Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos. Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [PES-01](<docs/planning/prompts/PES-01.md>) | [Revisar a pesquisa e mapear mudanças no plano](#pes-01) | — | ✅ [Auditoria de fontes e revisão da matriz](<docs/planning/research-audit-2026-12-18.md>) no PR #90 |
| [HIS-01](<docs/planning/prompts/HIS-01.md>) | [Catalogar referências históricas utilizáveis](#his-01) | [BASE-04](#base-04) | ✅ [Fontes históricas, licenças e lacunas](<docs/engineering/historical-sources.md>) no PR #94 |
| [HIS-02](<docs/planning/prompts/HIS-02.md>) | [Harmonizar observações sem misturar sociedades](#his-02) | [HIS-01](#his-01) | ✅ [Harmonização, máscaras e partições históricas](<docs/engineering/historical-harmonization.md>) no PR #97 |
| [HIS-03](<docs/planning/prompts/HIS-03.md>) | [Construir réplicas e controles históricos](#his-03) | [HIS-02](#his-02), [VIL-04](#vil-04) | Aguarda |
| [HIS-04](<docs/planning/prompts/HIS-04.md>) | [Calibrar parâmetros e medir sensibilidade](#his-04) | [HIS-03](#his-03), [VIL-06](#vil-06) | Aguarda |
| [HIS-05](<docs/planning/prompts/HIS-05.md>) | [Validar plausibilidade fora da calibração](#his-05) | [HIS-04](#his-04) | Aguarda |

```mermaid
flowchart LR
  PES01["PES-01"]
  BASE04["BASE-04"]
  HIS01["HIS-01"]
  HIS02["HIS-02"]
  VIL04["VIL-04"]
  HIS03["HIS-03"]
  VIL06["VIL-06"]
  HIS04["HIS-04"]
  HIS05["HIS-05"]
  BASE04 --> HIS01
  HIS01 --> HIS02
  HIS02 --> HIS03
  VIL04 --> HIS03
  HIS03 --> HIS04
  VIL06 --> HIS04
  HIS04 --> HIS05
```

### P11

Aprendizado entre escalas · [Prompts da frente](#prompts-p11) · [Índice](#dag)

Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha. Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [APR-01](<docs/planning/prompts/APR-01.md>) | [Extrair pares entre estado inicial e resultado municipal](#apr-01) | [VIL-07](#vil-07), [HIS-05](#his-05), [RET-00](#ret-00) | Aguarda |
| [APR-02](<docs/planning/prompts/APR-02.md>) | [Montar uma referência matemática para transições agregadas](#apr-02) | [APR-01](#apr-01) | Aguarda |
| [APR-03](<docs/planning/prompts/APR-03.md>) | [Comparar regras, tabelas e modelos aprendidos](#apr-03) | [APR-02](#apr-02), [PES-01](#pes-01) | Aguarda |
| [APR-04](<docs/planning/prompts/APR-04.md>) | [Congelar e carregar uma política de transição](#apr-04) | [APR-03](#apr-03) | Aguarda |
| [APR-05](<docs/planning/prompts/APR-05.md>) | [Gerir novas experiências, versões e reversão](#apr-05) | [APR-04](#apr-04) | Aguarda |

```mermaid
flowchart LR
  VIL07["VIL-07"]
  HIS05["HIS-05"]
  RET00["RET-00"]
  APR01["APR-01"]
  APR02["APR-02"]
  PES01["PES-01"]
  APR03["APR-03"]
  APR04["APR-04"]
  APR05["APR-05"]
  VIL07 --> APR01
  HIS05 --> APR01
  RET00 --> APR01
  APR01 --> APR02
  APR02 --> APR03
  PES01 --> APR03
  APR03 --> APR04
  APR04 --> APR05
```

### P12

Estado, país e localidades fora de foco · [Prompts da frente](#prompts-p12) · [Índice](#dag)

Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada. O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [REG-01](<docs/planning/prompts/REG-01.md>) | [Definir a contabilidade de uma região](#reg-01) | [APR-04](#apr-04), [VIL-04](#vil-04) | Aguarda |
| [REG-02](<docs/planning/prompts/REG-02.md>) | [Reduzir uma cidade ao sair do foco](#reg-02) | [REG-01](#reg-01) | Aguarda |
| [REG-03](<docs/planning/prompts/REG-03.md>) | [Avançar períodos com totais condicionados](#reg-03) | [REG-02](#reg-02), [APR-05](#apr-05) | Aguarda |
| [REG-04](<docs/planning/prompts/REG-04.md>) | [Conciliar comércio, migração e notícias entre cidades](#reg-04) | [REG-03](#reg-03), [ECO-08](#eco-08) | Aguarda |
| [REG-05](<docs/planning/prompts/REG-05.md>) | [Delegar decisões a instituições regionais](#reg-05) | [REG-04](#reg-04), [POD-03](#pod-03) | Aguarda |
| [REG-06](<docs/planning/prompts/REG-06.md>) | [Comparar a região com municípios totalmente simulados](#reg-06) | [REG-05](#reg-05) | Aguarda |

```mermaid
flowchart LR
  APR04["APR-04"]
  VIL04["VIL-04"]
  REG01["REG-01"]
  REG02["REG-02"]
  APR05["APR-05"]
  REG03["REG-03"]
  ECO08["ECO-08"]
  REG04["REG-04"]
  POD03["POD-03"]
  REG05["REG-05"]
  REG06["REG-06"]
  APR04 --> REG01
  VIL04 --> REG01
  REG01 --> REG02
  REG02 --> REG03
  APR05 --> REG03
  REG03 --> REG04
  ECO08 --> REG04
  REG04 --> REG05
  POD03 --> REG05
  REG05 --> REG06
```

### P13

Volta ao foco e reconstrução completa · [Prompts da frente](#prompts-p13) · [Índice](#dag)

Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado. O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [RET-00](<docs/planning/prompts/RET-00.md>) | [Verificar a existência e a distribuição dos passados em domínios pequenos](#ret-00) | [PES-01](#pes-01), [BASE-03](#base-03) | ✅ [Oráculo finito de reconstrução](<docs/engineering/reconstruction-oracle.md>) no PR #95 |
| [RET-01](<docs/planning/prompts/RET-01.md>) | [Classificar fatos fixos e variáveis do intervalo](#ret-01) | [REG-04](#reg-04) | Aguarda |
| [RET-02](<docs/planning/prompts/RET-02.md>) | [Atribuir eventos de vida à população elegível](#ret-02) | [RET-01](#ret-01), [VID-07](#vid-07) | Aguarda |
| [RET-03](<docs/planning/prompts/RET-03.md>) | [Reconstruir empregos, moradias e circulação de bens](#ret-03) | [RET-02](#ret-02), [ECO-08](#eco-08) | Aguarda |
| [RET-04](<docs/planning/prompts/RET-04.md>) | [Recompor o cotidiano e a vida mental](#ret-04) | [RET-03](#ret-03), [DIL-03](#dil-03) | Aguarda |
| [RET-05](<docs/planning/prompts/RET-05.md>) | [Reexecutar e consolidar o retorno de forma atômica](#ret-05) | [RET-04](#ret-04) | Aguarda |
| [RET-06](<docs/planning/prompts/RET-06.md>) | [Permitir trocar de cidade e investigar a ausência](#ret-06) | [RET-05](#ret-05), [REG-06](#reg-06), [OBSERV-02](#observ-02) | Aguarda |
| [RET-07](<docs/planning/prompts/RET-07.md>) | [Medir fidelidade com histórias ocultadas](#ret-07) | [RET-06](#ret-06) | Aguarda |

```mermaid
flowchart LR
  PES01["PES-01"]
  BASE03["BASE-03"]
  RET00["RET-00"]
  REG04["REG-04"]
  RET01["RET-01"]
  VID07["VID-07"]
  RET02["RET-02"]
  ECO08["ECO-08"]
  RET03["RET-03"]
  DIL03["DIL-03"]
  RET04["RET-04"]
  RET05["RET-05"]
  REG06["REG-06"]
  OBSERV02["OBSERV-02"]
  RET06["RET-06"]
  RET07["RET-07"]
  PES01 --> RET00
  BASE03 --> RET00
  REG04 --> RET01
  RET01 --> RET02
  VID07 --> RET02
  RET02 --> RET03
  ECO08 --> RET03
  RET03 --> RET04
  DIL03 --> RET04
  RET04 --> RET05
  RET05 --> RET06
  REG06 --> RET06
  OBSERV02 --> RET06
  RET06 --> RET07
```

### P14

Países, poder e conflitos históricos · [Prompts da frente](#prompts-p14) · [Índice](#dag)

Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado. Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [PAI-01](<docs/planning/prompts/PAI-01.md>) | [Representar países e jurisdições sobrepostas](#pai-01) | [REG-06](#reg-06), [POD-02](#pod-02) | Aguarda |
| [PAI-02](<docs/planning/prompts/PAI-02.md>) | [Modelar coerção, escravidão e emancipação como processos históricos](#pai-02) | [PAI-01](#pai-01), [CUL-02](#cul-02), [HIS-05](#his-05) | Aguarda |
| [PAI-03](<docs/planning/prompts/PAI-03.md>) | [Representar diplomacia, guerra e paz em escala social](#pai-03) | [PAI-01](#pai-01), [REG-05](#reg-05) | Aguarda |
| [PAI-04](<docs/planning/prompts/PAI-04.md>) | [Verificar mudança institucional sob pressão material](#pai-04) | [PAI-02](#pai-02), [PAI-03](#pai-03), [TEC-02](#tec-02) | Aguarda |
| [PAI-05](<docs/planning/prompts/PAI-05.md>) | [Validar países antes de aprender o nível mundial](#pai-05) | [PAI-04](#pai-04), [RET-07](#ret-07) | Aguarda |

```mermaid
flowchart LR
  REG06["REG-06"]
  POD02["POD-02"]
  PAI01["PAI-01"]
  CUL02["CUL-02"]
  HIS05["HIS-05"]
  PAI02["PAI-02"]
  REG05["REG-05"]
  PAI03["PAI-03"]
  TEC02["TEC-02"]
  PAI04["PAI-04"]
  RET07["RET-07"]
  PAI05["PAI-05"]
  REG06 --> PAI01
  POD02 --> PAI01
  PAI01 --> PAI02
  CUL02 --> PAI02
  HIS05 --> PAI02
  PAI01 --> PAI03
  REG05 --> PAI03
  PAI02 --> PAI04
  PAI03 --> PAI04
  TEC02 --> PAI04
  PAI04 --> PAI05
  RET07 --> PAI05
```

### P15

Mundo populacional e foco móvel · [Prompts da frente](#prompts-p15) · [Índice](#dag)

Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores. Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [MUN-01](<docs/planning/prompts/MUN-01.md>) | [Derivar transições planetárias de histórias regionais](#mun-01) | [PAI-05](#pai-05), [APR-05](#apr-05) | Aguarda |
| [MUN-02](<docs/planning/prompts/MUN-02.md>) | [Fechar fluxos internacionais e efeitos comuns](#mun-02) | [MUN-01](#mun-01) | Aguarda |
| [MUN-03](<docs/planning/prompts/MUN-03.md>) | [Conciliar cidade, região e planeta no mesmo relógio](#mun-03) | [MUN-02](#mun-02), [RET-07](#ret-07) | Aguarda |
| [MUN-04](<docs/planning/prompts/MUN-04.md>) | [Navegar do planeta à vida de uma pessoa](#mun-04) | [MUN-03](#mun-03), [OBSERV-03](#observ-03) | Aguarda |
| [MUN-05](<docs/planning/prompts/MUN-05.md>) | [Avaliar múltiplas histórias do planeta](#mun-05) | [MUN-04](#mun-04), [HIS-05](#his-05) | Aguarda |

```mermaid
flowchart LR
  PAI05["PAI-05"]
  APR05["APR-05"]
  MUN01["MUN-01"]
  MUN02["MUN-02"]
  RET07["RET-07"]
  MUN03["MUN-03"]
  OBSERV03["OBSERV-03"]
  MUN04["MUN-04"]
  HIS05["HIS-05"]
  MUN05["MUN-05"]
  PAI05 --> MUN01
  APR05 --> MUN01
  MUN01 --> MUN02
  MUN02 --> MUN03
  RET07 --> MUN03
  MUN03 --> MUN04
  OBSERV03 --> MUN04
  MUN04 --> MUN05
  HIS05 --> MUN05
```

### P16

NPCs, fantasia e autoria · [Prompts da frente](#prompts-p16) · [Índice](#dag)

Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva. Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [USO-01](<docs/planning/prompts/USO-01.md>) | [Publicar um contrato de integração independente da interface](#uso-01) | [VIL-07](#vil-07) | Aguarda |
| [USO-02](<docs/planning/prompts/USO-02.md>) | [Integrar um NPC em um cenário original](#uso-02) | [USO-01](#uso-01), [NAR-07](#nar-07) | Aguarda |
| [USO-03](<docs/planning/prompts/USO-03.md>) | [Configurar regras de fantasia por dados](#uso-03) | [USO-01](#uso-01), [TEC-02](#tec-02) | Aguarda |
| [USO-04](<docs/planning/prompts/USO-04.md>) | [Preparar um caderno de histórias de fantasia](#uso-04) | [NAR-07](#nar-07), [USO-03](#uso-03) | Aguarda |
| [USO-05](<docs/planning/prompts/USO-05.md>) | [Verificar a mesma história nos três usos](#uso-05) | [USO-04](#uso-04), [USO-02](#uso-02), [MUN-04](#mun-04) | Aguarda |

```mermaid
flowchart LR
  VIL07["VIL-07"]
  USO01["USO-01"]
  NAR07["NAR-07"]
  USO02["USO-02"]
  TEC02["TEC-02"]
  USO03["USO-03"]
  USO04["USO-04"]
  MUN04["MUN-04"]
  USO05["USO-05"]
  VIL07 --> USO01
  USO01 --> USO02
  NAR07 --> USO02
  USO01 --> USO03
  TEC02 --> USO03
  NAR07 --> USO04
  USO03 --> USO04
  USO04 --> USO05
  USO02 --> USO05
  MUN04 --> USO05
```

### P17

Qualidade, distribuição e manutenção · [Prompts da frente](#prompts-p17) · [Índice](#dag)

Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas. Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [ENT-01](<docs/planning/prompts/ENT-01.md>) | [Ensaiar migração, cópia e recuperação de campanhas](#ent-01) | [ARQ-04](#arq-04), [OBSERV-01](#observ-01) | ✅ As três restaurações conferiram. Os oito controles de falha preservaram a origem. A campanha de 300 fundadores reabriu por código na revisão 204. em [verificação de ENT-01](<docs/evaluation/2026-12-22-ent-01-campaign-recovery.md>) no PR #152 |
| [ENT-02](<docs/planning/prompts/ENT-02.md>) | [Revisar privacidade e limites das integrações](#ent-02) | [ENT-01](#ent-01), [NAR-06](#nar-06), [USO-01](#uso-01) | Aguarda |
| [ENT-03](<docs/planning/prompts/ENT-03.md>) | [Validar uso humano e acessibilidade de ponta a ponta](#ent-03) | [MUN-05](#mun-05), [USO-05](#uso-05) | Aguarda |
| [ENT-04](<docs/planning/prompts/ENT-04.md>) | [Medir uma campanha completa e sua recuperação](#ent-04) | [MUN-05](#mun-05), [ENT-02](#ent-02) | Aguarda |
| [ENT-05](<docs/planning/prompts/ENT-05.md>) | [Preparar distribuição local e contratos de evolução](#ent-05) | [ENT-04](#ent-04), [ENT-03](#ent-03) | Aguarda |
| [ENT-06](<docs/planning/prompts/ENT-06.md>) | [Emitir o parecer de entrega do produto completo](#ent-06) | [ENT-05](#ent-05) | Aguarda |

```mermaid
flowchart LR
  ARQ04["ARQ-04"]
  OBSERV01["OBSERV-01"]
  ENT01["ENT-01"]
  NAR06["NAR-06"]
  USO01["USO-01"]
  ENT02["ENT-02"]
  MUN05["MUN-05"]
  USO05["USO-05"]
  ENT03["ENT-03"]
  ENT04["ENT-04"]
  ENT05["ENT-05"]
  ENT06["ENT-06"]
  ARQ04 --> ENT01
  OBSERV01 --> ENT01
  ENT01 --> ENT02
  NAR06 --> ENT02
  USO01 --> ENT02
  MUN05 --> ENT03
  USO05 --> ENT03
  MUN05 --> ENT04
  ENT02 --> ENT04
  ENT04 --> ENT05
  ENT03 --> ENT05
  ENT05 --> ENT06
```

## Paralelismo

Nível é a distância em tarefas desde uma raiz, incluindo a própria tarefa. O caminho mais longo tem 53 tarefas. Isso indica profundidade estrutural, sem estimativa de horas. Pode iniciar uma tarefa autorizada assim que seus próprios predecessores estiverem integrados. Não espere o término do nível inteiro.

Use uma área de trabalho por branch. Divida a propriedade de arquivos quando duas tarefas tocarem o mesmo esquema. Congele o contrato comum antes de abrir as implementações. Em uma mudança de dependência, verifique ciclos, tarefas órfãs e alcance da saída.

Uma sequência de profundidade máxima passa por [BASE-01](#base-01) → [BASE-02](#base-02) → [BASE-05](#base-05) → [TEM-01](#tem-01) → [TEM-02](#tem-02) → [TEM-04](#tem-04) → [TEM-05](#tem-05) → [LAR-01](#lar-01) → [LAR-02](#lar-02) → [LAR-06](#lar-06) → [VID-02](#vid-02) → [PSI-03](#psi-03) → [PSI-04](#psi-04) → [PSI-05](#psi-05) → [PSI-06](#psi-06) → [MEN-02](#men-02) → [MEN-03](#men-03) → [MEN-04](#men-04) → [MEN-06](#men-06) → [MEN-07](#men-07) → [CUL-01](#cul-01) → [POD-01](#pod-01) → [POD-03](#pod-03) → [TEC-02](#tec-02) → [VIL-04](#vil-04) → [VIL-05](#vil-05) → [VIL-06](#vil-06) → [HIS-04](#his-04) → [HIS-05](#his-05) → [APR-01](#apr-01) → [APR-02](#apr-02) → [APR-03](#apr-03) → [APR-04](#apr-04) → [REG-01](#reg-01) → [REG-02](#reg-02) → [REG-03](#reg-03) → [REG-04](#reg-04) → [RET-01](#ret-01) → [RET-02](#ret-02) → [RET-03](#ret-03) → [RET-04](#ret-04) → [RET-05](#ret-05) → [RET-06](#ret-06) → [RET-07](#ret-07) → [PAI-05](#pai-05) → [MUN-01](#mun-01) → [MUN-02](#mun-02) → [MUN-03](#mun-03) → [MUN-04](#mun-04) → [MUN-05](#mun-05) → [ENT-04](#ent-04) → [ENT-05](#ent-05) → [ENT-06](#ent-06).

| Nível | Tarefas independentes entre si neste nível |
| --- | --- |
| 1 | [BASE-01](#base-01) · [PES-01](#pes-01) |
| 2 | [BASE-02](#base-02) · [BASE-03](#base-03) · [BASE-04](#base-04) |
| 3 | [BASE-05](#base-05) · [HIS-01](#his-01) · [RET-00](#ret-00) |
| 4 | [TEM-01](#tem-01) · [HIS-02](#his-02) |
| 5 | [TEM-02](#tem-02) · [TEM-03](#tem-03) |
| 6 | [TEM-04](#tem-04) |
| 7 | [TEM-05](#tem-05) · [ARQ-01](#arq-01) |
| 8 | [ARQ-02](#arq-02) · [LAR-01](#lar-01) |
| 9 | [ARQ-03](#arq-03) · [LAR-02](#lar-02) · [LAR-04](#lar-04) · [VID-01](#vid-01) |
| 10 | [ARQ-04](#arq-04) · [LAR-03](#lar-03) · [LAR-05](#lar-05) · [LAR-06](#lar-06) · [VID-04](#vid-04) |
| 11 | [LAR-07](#lar-07) · [VID-02](#vid-02) · [PSI-01](#psi-01) · [ECO-01](#eco-01) |
| 12 | [VID-03](#vid-03) · [PSI-02](#psi-02) · [PSI-03](#psi-03) · [ECO-02](#eco-02) |
| 13 | [VID-05](#vid-05) · [VID-06](#vid-06) · [PSI-04](#psi-04) · [PSI-08](#psi-08) · [ECO-03](#eco-03) · [ECO-04](#eco-04) |
| 14 | [VID-07](#vid-07) · [PSI-05](#psi-05) · [MEN-01](#men-01) |
| 15 | [PSI-06](#psi-06) · [PSI-07](#psi-07) · [VIL-01](#vil-01) |
| 16 | [MEN-02](#men-02) · [ECO-05](#eco-05) · [VIL-02](#vil-02) · [OBSERV-01](#observ-01) |
| 17 | [MEN-03](#men-03) · [DIL-01](#dil-01) · [VIL-03](#vil-03) · [ENT-01](#ent-01) |
| 18 | [MEN-04](#men-04) · [OBSERV-03](#observ-03) |
| 19 | [MEN-05](#men-05) · [MEN-06](#men-06) · [ECO-06](#eco-06) |
| 20 | [MEN-07](#men-07) · [DIL-02](#dil-02) · [ECO-07](#eco-07) |
| 21 | [DIL-03](#dil-03) · [ECO-08](#eco-08) · [CUL-01](#cul-01) · [TEC-01](#tec-01) |
| 22 | [ECO-09](#eco-09) · [CUL-02](#cul-02) · [POD-01](#pod-01) · [OBSERV-02](#observ-02) |
| 23 | [POD-02](#pod-02) · [POD-03](#pod-03) |
| 24 | [TEC-02](#tec-02) · [NAR-01](#nar-01) |
| 25 | [VIL-04](#vil-04) · [NAR-02](#nar-02) |
| 26 | [VIL-05](#vil-05) · [NAR-03](#nar-03) · [HIS-03](#his-03) |
| 27 | [VIL-06](#vil-06) · [NAR-04](#nar-04) · [NAR-05](#nar-05) |
| 28 | [VIL-07](#vil-07) · [NAR-06](#nar-06) · [HIS-04](#his-04) |
| 29 | [NAR-07](#nar-07) · [HIS-05](#his-05) · [USO-01](#uso-01) |
| 30 | [APR-01](#apr-01) · [USO-02](#uso-02) · [USO-03](#uso-03) · [ENT-02](#ent-02) |
| 31 | [APR-02](#apr-02) · [USO-04](#uso-04) |
| 32 | [APR-03](#apr-03) |
| 33 | [APR-04](#apr-04) |
| 34 | [APR-05](#apr-05) · [REG-01](#reg-01) |
| 35 | [REG-02](#reg-02) |
| 36 | [REG-03](#reg-03) |
| 37 | [REG-04](#reg-04) |
| 38 | [REG-05](#reg-05) · [RET-01](#ret-01) |
| 39 | [REG-06](#reg-06) · [RET-02](#ret-02) |
| 40 | [RET-03](#ret-03) · [PAI-01](#pai-01) |
| 41 | [RET-04](#ret-04) · [PAI-02](#pai-02) · [PAI-03](#pai-03) |
| 42 | [RET-05](#ret-05) · [PAI-04](#pai-04) |
| 43 | [RET-06](#ret-06) |
| 44 | [RET-07](#ret-07) |
| 45 | [PAI-05](#pai-05) |
| 46 | [MUN-01](#mun-01) |
| 47 | [MUN-02](#mun-02) |
| 48 | [MUN-03](#mun-03) |
| 49 | [MUN-04](#mun-04) |
| 50 | [MUN-05](#mun-05) · [USO-05](#uso-05) |
| 51 | [ENT-03](#ent-03) · [ENT-04](#ent-04) |
| 52 | [ENT-05](#ent-05) |
| 53 | [ENT-06](#ent-06) |

## Prompts completos

Abra uma tarefa e copie o bloco inteiro. O cabeçalho informa a branch sugerida e o título do PR. A linha da tabela na frente correspondente é a fonte do estado. Para este plano, o guia geral e as regras de qualidade complementam os testes e bloqueios específicos de cada prompt.

### Prompts P00

Contrato e linha de base · [Dependências e estado](#p00) · [Índice geral](#dag)

#### BASE-01

[Fixar o contrato observável da vila](<docs/planning/prompts/BASE-01.md>) · [Voltar a P00](#p00) · Sem pré-requisitos no grafo

<details>
<summary>Abrir o prompt de BASE-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# BASE-01 — Fixar o contrato observável da vila

Execute apenas BASE-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — Nenhuma
- **Branch** — `docs/base-01-specify-village-outcomes-and-boundaries`
- **Título do PR** — `docs(product): specify village outcomes and boundaries`

## Objetivo

Fixar o contrato observável da vila. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R14, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Descreva campanha, morador persistente, instituição, época e observador. Compare as regras D-09 a D-21 nas duas modalidades e separe fato público, conhecimento privado e relato. Explicite os parâmetros iniciais da vila.

Separe a trajetória com entradas fixadas, a reconstrução com escolhas ainda livres e a leitura por observador. A fundação admite de 100 a 300 moradores. Depois valem nascimentos, óbitos e fluxos, com população em trânsito explícita. Um limite técnico registra interrupção e a última revisão íntegra.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/architecture/village.md com matriz por modo e dois exemplos narrados de uma cobrança. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Cobrança sem jogador.
- Relato pedido dez anos depois.
- Premissa textual tentando fixar um resultado.
- Fundar com 300 pessoas, registrar seis nascimentos, dois óbitos e uma entrada. Tentar cortar o excedente e usar uma legenda para criar um evento.

## Critérios de aceite

- [ ] Cada autoridade de escrita aparece uma vez e o mundo progride sem modelos.
- [ ] Cada uma das 20 escolhas aponta a uma evidência futura e a um limite.
- [ ] O resultado é 305 e nenhum dado narrativo entra no estado. O contrato especifica quando a repetição exige igualdade exata e quando há várias histórias possíveis.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma escolha altera sessões antigas ou exige um narrador para avançar.
- **Retomada** — Separar as modalidades e registrar a divergência. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### BASE-02

[Preservar a referência das conversas](<docs/planning/prompts/BASE-02.md>) · [Voltar a P00](#p00) · Depende de [BASE-01](#base-01)

<details>
<summary>Abrir o prompt de BASE-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# BASE-02 — Preservar a referência das conversas

Execute apenas BASE-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-01
- **Branch** — `test/base-02-preserve-conversation-replay-fixtures`
- **Título do PR** — `test(legacy): preserve conversation replay fixtures`

## Objetivo

Preservar a referência das conversas. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inventarie formatos, versões, hashes e sementes do acervo. Separe os controles determinísticos das métricas exploratórias e escolha casos de retratação, promessa e atuação manual.

Congele por versão os comandos tipados da gravação, as cópias privadas, os oito fluxos e os recibos do leitor anterior. Diferencie tolerância entre versões de reprodução dentro da mesma versão. Guarde a distinção entre passo e intervalo de cinco segundos.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

Manifesto em eval/legacy/ e roteiro de conferência da revisão histórica. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Repetir uma sessão gravada.
- Abrir registro de outra versão.
- Conferir segredo ouvido por partes.
- Trocar o sorteador da sessão antiga e tentar reabrir a mesma gravação com versão desconhecida.

## Critérios de aceite

- [ ] Mesma versão reproduz todos os casos catalogados sem rede.
- [ ] Versão incompatível produz diagnóstico sem sobrescrever o original.
- [ ] Cada leitor suportado repete exatamente seus recibos. O outro recusa a versão antes de alterar o arquivo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Falta de proveniência ou divergência de hash.
- **Retomada** — Identificar a primeira entrada divergente e conservar a referência. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### BASE-03

[Definir o protocolo de medição antes de otimizar](<docs/planning/prompts/BASE-03.md>) · [Voltar a P00](#p00) · Depende de [BASE-01](#base-01)

<details>
<summary>Abrir o prompt de BASE-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# BASE-03 — Definir o protocolo de medição antes de otimizar

Execute apenas BASE-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-01
- **Branch** — `docs/base-03-define-village-resource-budgets`
- **Título do PR** — `docs(eval): define village resource budgets`

## Objetivo

Definir o protocolo de medição antes de otimizar. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R05, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina máquina de referência, aquecimento, repetições, perfis de densidade e horizontes. Separe tempo do motor, diagnóstico, persistência e apresentação. Planeje como medir limites por campanha em vez de extrapolar os 16 ms da cena.

Especifique como registrar E1 a E4 antes das amostras de confirmação. Defina a unidade independente, controles, efeitos mínimos, perfis de máquina, aleatorização, custos de busca, picos, classes de falha e proteção das amostras. VIL-03 medirá o piloto. As hipóteses de R16 servem ao dimensionamento inicial.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/engineering/village-performance.md e ficha de orçamento com responsáveis e unidades. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Vila ociosa e dia de feira.
- Reabertura após dez anos.
- Execução interrompida por memória.
- Remover da planilha uma volta que excedeu o prazo e recalcular o p95 só entre sucessos.

## Critérios de aceite

- [ ] Ficha distingue média, p95, pico de memória, bytes por ano e tempo de retomada.
- [ ] Define como congelar os limites com o piloto antes do ensaio final.
- [ ] O relatório reconcilia todas as tentativas, mostra censura e taxa de conclusão. Datas de congelamento e revisão precedem o acesso a cada reserva.

## Bloqueios e retomada

- **Sinal de bloqueio** — Orçamento derivado de uma única cena.
- **Retomada** — Exigir piloto representativo e descrever incerteza. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### BASE-04

[Escolher as hipóteses históricas e os controles](<docs/planning/prompts/BASE-04.md>) · [Voltar a P00](#p00) · Depende de [BASE-01](#base-01)

<details>
<summary>Abrir o prompt de BASE-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# BASE-04 — Escolher as hipóteses históricas e os controles

Execute apenas BASE-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-01
- **Branch** — `docs/base-04-preregister-historical-comparisons`
- **Título do PR** — `docs(eval): preregister historical comparisons`

## Objetivo

Escolher as hipóteses históricas e os controles. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R12, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Formule hipóteses sobre trabalho, riqueza, moradia, população e tecnologia. Delimite períodos, denominadores, mecanismos rivais, separação de dados e desfechos que enfraqueceriam cada hipótese.

Para cada padrão, declare população exposta, período, unidade e regra de observação. Registre pelo menos duas explicações compatíveis e a medida que as separaria.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/engineering/historical-validation.md com matriz de hipóteses e critérios de inconclusão. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Sociedade sem registro de preços.
- Períodos com fronteiras distintas.
- Choque observado só em uma série.

## Critérios de aceite

- [ ] Cada hipótese tem unidade, janela, referência simples e comparação fora do ajuste.
- [ ] Lacunas e vieses dos registros recebem tratamento explícito.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resultados reservados já vistos na calibração.
- **Retomada** — Isolar outra amostra e declarar a contaminação. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### BASE-05

[Isolar o núcleo de toda inferência narrativa](<docs/planning/prompts/BASE-05.md>) · [Voltar a P00](#p00) · Depende de [BASE-02](#base-02)

<details>
<summary>Abrir o prompt de BASE-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# BASE-05 — Isolar o núcleo de toda inferência narrativa

Execute apenas BASE-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-02
- **Branch** — `test/base-05-enforce-simulation-independence-from-narration`
- **Título do PR** — `test(engine): enforce simulation independence from narration`

## Objetivo

Isolar o núcleo de toda inferência narrativa. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mapeie todas as importações e entradas de campanha. Impeça que o novo ciclo consuma a porta de IA, a prosa ou o cache. Preserve a entrada textual do ambiente histórico sob seu contrato anterior.

Use um adaptador que acusa qualquer chamada e um observador passivo que consulta em toda oportunidade. Exercite as portas que existem nesta etapa. Defina a mesma comparação para a saída e a volta, a ser repetida com a campanha em VIL-05 e a reconstrução em RET-05, sem depender delas agora.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

Teste de fronteira em scripts/ e caso de controle com adaptador que falha se consultado. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Rodar sem chave.
- Alternar narrador falso durante replay.
- Tentar aplicar legenda como ação.
- Tentar impor chave de provedor ao avanço ou à reexecução e trocar a frequência de inspeção.

## Critérios de aceite

- [ ] Zero chamadas de modelo em criação programada, evolução e reprodução da vila.
- [ ] O modo histórico ainda aceita suas gravações e o teste detecta uma dependência proibida.
- [ ] Nenhuma chamada na escrita. Agendas lógicas, hashes e próximos sorteios permanecem iguais com o leitor ausente, ativo ou em falha.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma resposta textual alcança o estado.
- **Retomada** — Interromper na fronteira e reproduzir o fluxo mínimo. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P01

Tempo, identidade e arquivo da vila · [Dependências e estado](#p01) · [Índice geral](#dag)

#### TEM-01

[Criar identidade persistente e calendário civil](<docs/planning/prompts/TEM-01.md>) · [Voltar a P01](#p01) · Depende de [BASE-05](#base-05)

<details>
<summary>Abrir o prompt de TEM-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEM-01 — Criar identidade persistente e calendário civil

Execute apenas TEM-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — BASE-05
- **Branch** — `feat/tem-01-add-stable-village-identities-and-dates`
- **Título do PR** — `feat(engine): add stable village identities and dates`

## Objetivo

Criar identidade persistente e calendário civil. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Dê IDs estáveis a pessoas, domicílios, lugares e fatos. Converta datas em instantes inteiros com calendário declarado. Separe idade cronológica de rótulo de apresentação.

Use segundos inteiros a partir de uma época da campanha. Converta para datas por versão do calendário civil. Associe cada aniversário ao nascimento original e cada vencimento à regra vigente na contratação. Fixe o tratamento de uma data suprimida.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Tipos, esquemas e conversores de tempo com casos de referência para 50 anos. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Virada de ano.
- Aniversário na fronteira do dia.
- Dois homônimos em famílias diferentes.
- Reformar o calendário no dia de aniversário e retomar imediatamente antes e depois.

## Critérios de aceite

- [ ] Conversão de ida e volta preserva a data em todo o horizonte.
- [ ] IDs nunca são reaproveitados e instantes inválidos retornam erro tipado.
- [ ] A identidade permanece, cada aniversário e prazo é processado uma vez e a conversão não reescreve fatos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Estouro da representação numérica ou data ambígua.
- **Retomada** — Restringir a representação e repetir os casos de fronteira. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### TEM-02

[Separar sorteios por propósito e entidade](<docs/planning/prompts/TEM-02.md>) · [Voltar a P01](#p01) · Depende de [TEM-01](#tem-01)

<details>
<summary>Abrir o prompt de TEM-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEM-02 — Separar sorteios por propósito e entidade

Execute apenas TEM-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-01
- **Branch** — `feat/tem-02-isolate-random-draws-across-village-events`
- **Título do PR** — `feat(engine): isolate random draws across village events`

## Objetivo

Separar sorteios por propósito e entidade. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina subfluxos reprodutíveis por campanha, domínio e evento estável. Registre propósito, intervalo e resultado. Isole choques externos de decisões individuais em experimentos pareados.

Distinga choque compartilhado, escolha direta, escolha condicionada e tentativa privada de busca. Enderece cada ocasião por versão, domínio, finalidade, causa estável, entidade, instante e posição. Registre suporte e massa, limite de rejeição e próximo endereço. Compare um gerador por contador com a referência por vetores conhecidos. Recuse estouro antes de truncar.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Extensão versionada do sorteador e vetores de referência. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mudar ordem de cadastro.
- Inserir observação passiva.
- Alterar só uma decisão mantendo a chuva.
- Incluir leitura, ramificação e proposta de retorno rejeitada. Comparar a chuva da mesma bacia e os sorteios ainda comuns.

## Critérios de aceite

- [ ] Nada observacional consome sorteios.
- [ ] Mesmo conjunto independente gera as mesmas sequências em ordem de iteração oposta.
- [ ] Zero colisão nos casos de limite, desvio nas ocasiões comuns ou resultado fora do suporte. Repetir uma tentativa descartada não avança o mundo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Colisão de chaves ou sequência histórica alterada.
- **Retomada** — Versionar o domínio novo e separar sua inicialização. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### TEM-03

[Ordenar, cancelar e reagendar eventos](<docs/planning/prompts/TEM-03.md>) · [Voltar a P01](#p01) · Depende de [TEM-01](#tem-01)

<details>
<summary>Abrir o prompt de TEM-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEM-03 — Ordenar, cancelar e reagendar eventos

Execute apenas TEM-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-01
- **Branch** — `feat/tem-03-schedule-deterministic-village-events`
- **Título do PR** — `feat(engine): schedule deterministic village events`

## Objetivo

Ordenar, cancelar e reagendar eventos. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina a agenda lógica e sua ordem de processamento. Controle cancelamento, reagendamento e cascatas com diagnóstico da origem.

Ordene por segundo, onda causal, fase, identidade do evento e revisão. A identidade estabiliza a fila. A disputa por direitos cabe a TEM-04. Compare busca linear e heap mínimo em carga dinâmica. Para lotes conhecidos, inclua grade e ordenação. Invalide revisões superadas e limite eventos e filhos por instante.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Fila pura, protocolo de cancelamento e exemplos de desempate. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Vencimento simultâneo a uma transferência.
- Cancelar alarme duas vezes.
- Evento que se agenda sem avançar.
- Agendar no segundo 86.399, cancelar a revisão anterior, inverter a inserção e disparar um ciclo instantâneo.

## Critérios de aceite

- [ ] Reagendamento invalida a entrada antiga.
- [ ] Toda cascata termina ou devolve erro reproduzível antes de publicar estado parcial.
- [ ] As agendas válidas coincidem até o último segundo incluído. O ciclo devolve a cadeia de causas e a revisão anterior sem adiar artificialmente o evento.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ordem depende de coleção ou há ciclo silencioso.
- **Retomada** — Isolar o instante e declarar a prioridade. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### TEM-04

[Resolver disputas no mesmo instante](<docs/planning/prompts/TEM-04.md>) · [Voltar a P01](#p01) · Depende de [TEM-02](#tem-02), [TEM-03](#tem-03)

<details>
<summary>Abrir o prompt de TEM-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEM-04 — Resolver disputas no mesmo instante

Execute apenas TEM-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-02, TEM-03
- **Branch** — `feat/tem-04-resolve-competing-event-claims-atomically`
- **Título do PR** — `feat(engine): resolve competing event claims atomically`

## Objetivo

Resolver disputas no mesmo instante. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R01, R04, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe intenção, verificação de pré-condições e aplicação indivisível. Revalide a segunda ação quando a primeira consome um recurso. Relacione cada efeito às suas causas anteriores.

Libere intervalos encerrados, aplique choques, liquide contratos válidos e só então apure mora. Congele a leitura, receba intenções e arbitre componentes de pedidos que compartilham vagas ou saldo. Use direito, urgência, prazo, espera e sorteio nomeado entre iguais. Revalide o pedido inteiro e reserve cada uso em intervalo fechado no início e aberto no fim.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Redutor de transações, identificador idempotente e registro causal. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas reservas do último quarto.
- Reapresentar uma compra.
- Falha no último efeito da transação.
- Inverter a entrada de duas famílias que querem a mesma vaga e injetar falha no último lançamento de uma operação com duas contrapartes.

## Critérios de aceite

- [ ] Cada recurso exclusivo tem no máximo um novo titular por operação válida.
- [ ] Falha mantém o estado anterior e informa o conflito sem consumir efeitos duplicados.
- [ ] A mesma vaga tem um só ocupante. A permutação preserva resultados e uma falha não deixa reserva, saldo, evento ou sorteio parcial.

## Bloqueios e retomada

- **Sinal de bloqueio** — Saldo negativo ou referência causal futura.
- **Retomada** — Rejeitar o lote e localizar o efeito inicial. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### TEM-05

[Executar até uma data sem varrer segundos vazios](<docs/planning/prompts/TEM-05.md>) · [Voltar a P01](#p01) · Depende de [TEM-04](#tem-04), [BASE-03](#base-03)

<details>
<summary>Abrir o prompt de TEM-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEM-05 — Executar até uma data sem varrer segundos vazios

Execute apenas TEM-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-04, BASE-03
- **Branch** — `feat/tem-05-advance-the-village-to-a-target-instant`
- **Título do PR** — `feat(engine): advance the village to a target instant`

## Objetivo

Executar até uma data sem varrer segundos vazios. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Integre agenda, decisões e horizontes. Separe pausa do operador, término do intervalo, ausência de eventos e falha. Compare saltos com uma implementação de referência de passos curtos.

Carregue o resto da divisão por unidade de tempo e acorde no primeiro limiar pertinente. Para taxa constante represente o nível por z = escala × nível + resto e avance z antes de dividir. Prove equivalência ao dividir o intervalo. Mantenha os passos locais quando o arredondamento a cada passo alterar o desfecho.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

API de avanço puro, contadores passivos e cenário de um mês. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Um dia em quatro avanços.
- Ano vazio.
- Interrupção no meio de eventos simultâneos.
- Cortar em 7, 43.200, 86.399 e 86.400 segundos, com cobrança no limite e uma transferência futura.

## Critérios de aceite

- [ ] Avanço integral e dividido produzem o mesmo estado e histórico causal.
- [ ] Nenhum evento posterior ao limite é consumido.
- [ ] Execução contínua e particionada têm o mesmo histórico, restos, agenda e próxima chave. O evento futuro continua pendente.

## Bloqueios e retomada

- **Sinal de bloqueio** — Salto atravessa um limiar relevante.
- **Retomada** — Agendar a primeira mudança anterior ao limite e comparar os rastros. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ARQ-01

[Versionar fatos, evidências e registros privados](<docs/planning/prompts/ARQ-01.md>) · [Voltar a P01](#p01) · Depende de [TEM-04](#tem-04)

<details>
<summary>Abrir o prompt de ARQ-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ARQ-01 — Versionar fatos, evidências e registros privados

Execute apenas ARQ-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — TEM-04
- **Branch** — `feat/arq-01-encode-causally-linked-village-facts`
- **Título do PR** — `feat(engine): encode causally linked village facts`

## Objetivo

Versionar fatos, evidências e registros privados. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R05, R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele fato ocorrido, autoria, participantes, causas, direitos de leitura e projeções privadas. Separe os diagnósticos técnicos. Garanta encadeamento temporal com vínculos entre gerações.

Separe ocorrência, percepção, recebimento, versão alegada e linhagem da notícia. Registre por campo a origem, o sujeito, a causa, os direitos de acesso e o instante de visibilidade. Preserve no arquivo privado a diferença entre histórico direto, reconstituído e hipótese de apresentação.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Formato canônico do arquivo e esquema de projeções com versão. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Fato sem testemunha.
- Mesma causa em dois desfechos.
- Referência circular malformada.
- Fazer dez cópias de uma notícia privada e consultar a venda antes da entrega da cláusula.

## Critérios de aceite

- [ ] Toda referência aponta para evento já consolidado.
- [ ] Um observador parcial recebe somente atributos autorizados.
- [ ] Nenhuma referência ao futuro e nenhum dado privado em cópia proibida. Uma raiz factual sustenta os dez ecos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Vazamento pelo ID, texto ou metadados.
- **Retomada** — Reduzir a projeção e comparar casos espelhados. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ARQ-02

[Criar pontos de restauração e replay incremental](<docs/planning/prompts/ARQ-02.md>) · [Voltar a P01](#p01) · Depende de [ARQ-01](#arq-01), [TEM-05](#tem-05)

<details>
<summary>Abrir o prompt de ARQ-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ARQ-02 — Criar pontos de restauração e replay incremental

Execute apenas ARQ-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — ARQ-01, TEM-05
- **Branch** — `feat/arq-02-restore-versioned-village-checkpoints`
- **Título do PR** — `feat(engine): restore versioned village checkpoints`

## Objetivo

Criar pontos de restauração e replay incremental. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R05 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Capture estado, relógio, agenda, sorteios, versões e posição do registro. Reaplique só o trecho posterior. Defina assinatura canônica e verificação por segmento.

Inclua no ponto de restauração agenda lógica, cancelamentos, relógios e seus restos, reservas, versões, posições de leitura, sorteios e contatos entre cidades. Use um manifesto confirmado. Reaplique por páginas e compare causas, efeitos e hash com a leitura integral.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Codec de instantâneos, política de compatibilidade e arquivo de exemplo. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Reabrir no aniversário.
- Corromper um segmento.
- Abrir com versão desconhecida.
- Salvar no dia 15, truncar o último bloco numa cópia e alterar a versão em outra.

## Critérios de aceite

- [ ] Reprodução integral e retomada convergem ao mesmo hash e próximo sorteio.
- [ ] Corrupção identifica o primeiro segmento inválido e preserva o último íntegro.
- [ ] A última raiz íntegra permanece legível. A restauração válida preserva a próxima escolha e aponta a primeira divergência em caso de corrupção.

## Bloqueios e retomada

- **Sinal de bloqueio** — Instantâneo omite agenda ou versão.
- **Retomada** — Desabilitar sua publicação e reconstruir pela trilha verificada. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ARQ-03

[Persistir campanhas longas sem um único envio gigante](<docs/planning/prompts/ARQ-03.md>) · [Voltar a P01](#p01) · Depende de [ARQ-02](#arq-02)

<details>
<summary>Abrir o prompt de ARQ-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ARQ-03 — Persistir campanhas longas sem um único envio gigante

Execute apenas ARQ-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — ARQ-02
- **Branch** — `feat/arq-03-store-village-histories-in-recoverable-chunks`
- **Título do PR** — `feat(server): store village histories in recoverable chunks`

## Objetivo

Persistir campanhas longas sem um único envio gigante. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R05, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente gravação local em blocos com tamanho verificado, índice atômico, revisão esperada e confirmação. Diferencie arquivo histórico, projeção privada e cache de apresentação.

Meça bytes do pedido e da carga descomprimida. Encadeie blocos canônicos por digest e mantenha a revisão anterior visível até confirmar juntos manifesto, recibo e ponteiro. Repetir a chave e o corpo recupera a resposta. Reusar a chave com corpo diferente gera conflito. Compare tamanhos com dados repetidos e variáveis.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Rotas locais, repositório de blocos e guia de recuperação em docs/engineering/. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Queda entre bloco e índice.
- Dois escritores na mesma revisão.
- Carga que supera 32 MiB no total.
- Interromper entre o envio dos dados e a troca do manifesto, ou depois da troca e antes da resposta. Tentar transmitir a campanha como um único corpo excessivo.

## Critérios de aceite

- [ ] Leitor sempre encontra a última revisão completa.
- [ ] Retomar envio evita duplicatas e respeita limite por requisição sem registrar conteúdo sensível.
- [ ] Todos os pedidos respeitam a configuração e só há leitura integral da versão antiga ou da nova. Reenviar após resposta perdida publica uma vez.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ponteiro para bloco ausente ou gravação sobre revisão nova.
- **Retomada** — Manter índice anterior e identificar conflito. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ARQ-04

[Abrir ramos independentes da mesma campanha](<docs/planning/prompts/ARQ-04.md>) · [Voltar a P01](#p01) · Depende de [ARQ-03](#arq-03)

<details>
<summary>Abrir o prompt de ARQ-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ARQ-04 — Abrir ramos independentes da mesma campanha

Execute apenas ARQ-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — ARQ-03
- **Branch** — `feat/arq-04-fork-village-histories-without-shared-writes`
- **Título do PR** — `feat(server): fork village histories without shared writes`

## Objetivo

Abrir ramos independentes da mesma campanha. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R05 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique ancestral, posição de corte e política das sementes. Preserve a parte comum somente para leitura. Reabra ramos em ordens opostas e detalhe a origem de cada um.

Compartilhe somente prefixos imutáveis. Separe a identidade do ramo, usada em arquivos e caches, da chave comum escolhida para um choque pareado.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Comando de ramificação, manifesto e comparação de dois ramos. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Bifurcar antes do vencimento.
- Avançar apenas o segundo ramo.
- Restaurar o primeiro após fechar ambos.

## Critérios de aceite

- [ ] Prefixos coincidem até o corte.
- [ ] Nenhum efeito, cache ou escrita posterior atravessa a fronteira entre ramos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Colisão de identidade entre campanhas.
- **Retomada** — Separar as chaves de armazenamento da identidade simulada. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P02

Dois domicílios e um mês · [Dependências e estado](#p02) · [Índice geral](#dag)

#### LAR-01

[Criar pessoas, domicílios e locais funcionais](<docs/planning/prompts/LAR-01.md>) · [Voltar a P02](#p02) · Depende de [TEM-05](#tem-05)

<details>
<summary>Abrir o prompt de LAR-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-01 — Criar pessoas, domicílios e locais funcionais

Execute apenas LAR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — TEM-05
- **Branch** — `feat/lar-01-seed-residents-and-households`
- **Título do PR** — `feat(engine): seed residents and households`

## Objetivo

Criar pessoas, domicílios e locais funcionais. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R01, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inicialize parentes, casas, oficina e praça com vínculos explicitamente declarados. Distinga estar presente, residir, ser proprietário e poder entrar. Use IDs estáveis para conhecidos ausentes.

Declare no local a capacidade simultânea, o que pode ser oferecido, quem conhece a oferta e quando a ocupação termina. Um lugar vazio pode continuar inacessível.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Esquema de fundação da vila e duas famílias reproduzíveis. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Morador sem imóvel próprio.
- Casa desocupada.
- Referência a habitante inexistente.

## Critérios de aceite

- [ ] Uma pessoa mantém sua identidade ao trocar de endereço.
- [ ] Toda residência e vínculo inicial passa por verificação de existência e capacidade.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ciclo familiar impossível ou confusão entre posse e residência.
- **Retomada** — Recusar o cenário indicando o vínculo. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### LAR-02

[Simular saídas, encontros e retorno a casa](<docs/planning/prompts/LAR-02.md>) · [Voltar a P02](#p02) · Depende de [LAR-01](#lar-01)

<details>
<summary>Abrir o prompt de LAR-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-02 — Simular saídas, encontros e retorno a casa

Execute apenas LAR-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-01
- **Branch** — `feat/lar-02-resolve-visits-and-local-encounters`
- **Título do PR** — `feat(engine): resolve visits and local encounters`

## Objetivo

Simular saídas, encontros e retorno a casa. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R01, R04, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Agende jornada, visita, descanso e lazer. Separe autorização de entrada, presença e atenção. Modele mudança de local como evento lógico com tempo de indisponibilidade configurável.

Exija interseção comum de horário e lugar para o grupo inteiro. Casa e praça, praça e moinho, moinho e casa permitem cada dupla sem permitir o trio.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Agenda individual, índice de presença e eventos de encontro. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Visita com porta fechada.
- Dois compromissos coincidentes.
- Sair da oficina antes de um segredo.

## Critérios de aceite

- [ ] Uma pessoa não participa simultaneamente de encontros incompatíveis.
- [ ] Quem saiu não ganha lembranças do que ocorreu depois.

## Bloqueios e retomada

- **Sinal de bloqueio** — Presença duplicada ou informação à distância.
- **Retomada** — Invalidar o segundo ingresso e revisar os tempos. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### LAR-03

[Conectar o motor de conversas ao calendário](<docs/planning/prompts/LAR-03.md>) · [Voltar a P02](#p02) · Depende de [LAR-02](#lar-02), [ARQ-01](#arq-01)

<details>
<summary>Abrir o prompt de LAR-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-03 — Conectar o motor de conversas ao calendário

Execute apenas LAR-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-02, ARQ-01
- **Branch** — `refactor/lar-03-embed-local-scenes-in-village-time`
- **Título do PR** — `refactor(engine): embed local scenes in village time`

## Objetivo

Conectar o motor de conversas ao calendário. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R04, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Adapte o elenco pequeno a uma reunião local. Isole premissas da grade. Converta atos, silêncios e saídas em fatos temporais, preservando vínculos de quem não participou. Intercale eventos externos durante falas longas.

Salve o ato decidido, ouvintes da emissão, intervalos pendentes e próximo instante. Sem choque, compare ao passo da cena antiga. Para uma fala de 15 segundos interrompida aos 7, preserve a semântica já emitida, o passo de 5 e o resto corporal de 2. Cancele os passos futuros do ato interrompido.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Adaptador puro de encontro e contrato de projeção de participantes. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Terceiro entra após sussurro.
- Interromper conversa por urgência.
- Nove pessoas em um local.
- Entrar na sala no segundo 6 e disparar uma urgência no 7 com cobrança simultânea.

## Critérios de aceite

- [ ] Nenhum ausente vira ouvinte por pertencer à vila.
- [ ] Limites de elenco têm política visível de grupos e atenção sem descartar moradores.
- [ ] Nenhum ouvinte retroativo. Cada segundo e cada efeito pertence a uma única execução. O prazo externo continua valendo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma cena paralisa toda a vila ou duplica duração.
- **Retomada** — Separar duração local da conclusão global. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### LAR-04

[Escriturar estoques, moeda e compromissos financeiros](<docs/planning/prompts/LAR-04.md>) · [Voltar a P02](#p02) · Depende de [LAR-01](#lar-01), [ARQ-01](#arq-01)

<details>
<summary>Abrir o prompt de LAR-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-04 — Escriturar estoques, moeda e compromissos financeiros

Execute apenas LAR-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-01, ARQ-01
- **Branch** — `feat/lar-04-balance-household-ledgers`
- **Título do PR** — `feat(engine): balance household ledgers`

## Objetivo

Escriturar estoques, moeda e compromissos financeiros. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina unidades inteiras, lançamentos correspondentes, reserva e liquidação parcial. Registre origens e destinos inclusive para produção e perda. Faça o primeiro empréstimo e seu vencimento.

Mantenha livros por obrigação e por conta com chaves de operação. Na prova de mesa, o devedor começa com 150, o credor com zero e a dívida com 130. Reaplique o recibo de 60. Comparar só o total de moeda deixaria passar uma segunda baixa.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Razão de recursos e consulta de saldo por pessoa ou família. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Pagamento parcial.
- Dois pagamentos simultâneos do saldo final.
- Perda de alimento reservado.
- Repetir o pagamento de 60 que erroneamente levaria a dívida a 10 e depois mudar a quantia sob a mesma chave.

## Critérios de aceite

- [ ] Saldos fecham por recurso e fonte.
- [ ] Reaplicação de um pagamento preserva saldo e obrigação.
- [ ] Caixas finais de 90 e 60, dívida e direito de 70. O reenvio legítimo devolve o mesmo recibo. A chave conflitante é recusada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Recurso criado sem origem ou débito duplicado.
- **Retomada** — Desfazer a transação pelo estado anterior e explicar a discrepância. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### LAR-05

[Separar propriedade, uso, posse e moradia](<docs/planning/prompts/LAR-05.md>) · [Voltar a P02](#p02) · Depende de [LAR-02](#lar-02), [LAR-04](#lar-04)

<details>
<summary>Abrir o prompt de LAR-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-05 — Separar propriedade, uso, posse e moradia

Execute apenas LAR-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-02, LAR-04
- **Branch** — `feat/lar-05-model-independent-housing-rights`
- **Título do PR** — `feat(engine): model independent housing rights`

## Objetivo

Separar propriedade, uso, posse e moradia. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Dê a uma casa proprietário, ocupantes, direitos vigentes, custos e capacidade. Permita convite, coabitação, mudança, saída voluntária e expulsão segundo regras locais explícitas.

Represente cada direito por titular, escopo, vigência, autorização de transferência e causa de encerramento. A venda do título pode conservar uma cláusula de uso ou ocupação. Separe a data de efeito da data em que alguém soube dela.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Registro de direitos por período e transições de ocupação. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Vender casa ocupada.
- Expulsão solicitada sem poder para isso.
- Mudança com dependentes.
- Vender o título enquanto vigora um direito de uso e tentar revogá-lo na transferência sem causa contratual.

## Critérios de aceite

- [ ] Transferência preserva os direitos ainda válidos.
- [ ] Quem perde moradia continua existindo com situação e alternativas observáveis.
- [ ] Existe um titular exclusivo no caso simples e todos os demais direitos vigentes persistem até a causa válida de encerramento.

## Bloqueios e retomada

- **Sinal de bloqueio** — Transferência apaga um morador ou cria titularidade conflitante.
- **Retomada** — Bloquear o ato e mostrar a cadeia de direitos. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### LAR-06

[Disputar tempo entre jornada, descanso e lazer](<docs/planning/prompts/LAR-06.md>) · [Voltar a P02](#p02) · Depende de [LAR-02](#lar-02), [LAR-04](#lar-04)

<details>
<summary>Abrir o prompt de LAR-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-06 — Disputar tempo entre jornada, descanso e lazer

Execute apenas LAR-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-02, LAR-04
- **Branch** — `feat/lar-06-allocate-daily-time-and-earnings`
- **Título do PR** — `feat(engine): allocate daily time and earnings`

## Objetivo

Disputar tempo entre jornada, descanso e lazer. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R01, R04, R06 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Monte alternativas compatíveis com renda, horários, cansaço, presença dos amigos e preferências. Defina as primeiras rotinas de trabalho, refeição e lazer sem prescrever uma ocupação universal.

No controle de dois blocos, A ganha 8 ao dormir e 15 no turno seguinte se descansou. B ganha 10 ao dormir. Cada descanso rende uma vez. Cama e oficina admitem usos paralelos. Compare escolha imediata, sorteio entre os dois e reserva com prazo, respeitando a informação que cada um possui.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Escolha diária mínima e demonstrativo de tempo, renda e despesas. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dia livre com amigos ausentes.
- Hora extra contra descanso.
- Entrada proibida em local de lazer.
- Usar um bloqueio global que limita o máximo a 23 e permitir renovação sem uso. Repetir 100 disputas simétricas com prioridade de espera.

## Critérios de aceite

- [ ] Tempo disponível fecha por dia e renda exige atividade ou origem prevista.
- [ ] O diário permite identificar o custo da alternativa preterida.
- [ ] O controle imediato dá 18, o aleatório tem esperança 25,5 e a enumeração legal permite 33. A alternância dá 50 usos por pessoa neste par fechado e nenhuma sobreposição exclusiva.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duas remunerações para a mesma jornada ou lazer sem acesso.
- **Retomada** — Identificar o recurso agendado em duplicidade. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### LAR-07

[Demonstrar o primeiro mês de autonomia](<docs/planning/prompts/LAR-07.md>) · [Voltar a P02](#p02) · Depende de [LAR-03](#lar-03), [LAR-05](#lar-05), [LAR-06](#lar-06), [ARQ-04](#arq-04)

<details>
<summary>Abrir o prompt de LAR-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# LAR-07 — Demonstrar o primeiro mês de autonomia

Execute apenas LAR-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-03, LAR-05, LAR-06, ARQ-04
- **Branch** — `test/lar-07-verify-an-autonomous-household-month`
- **Título do PR** — `test(village): verify an autonomous household month`

## Objetivo

Demonstrar o primeiro mês de autonomia. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R04, R05, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Execute dois lares com uma casa alugada, um empréstimo e um encontro. Compare renda pontual e atrasada. Admita renegociação, atraso, ajuda, mudança ou permanência se explicáveis.

Aplique E1. No caso dirigido, salário 9, caixa zero, dívida 7 e prazo no último segundo do dia 15. O salário contratado pontual vem antes da cobrança. Um segundo de atraso deixa mora registrada. Use a percepção que o modo de conversa já fornece e repita a retratação com o modelo de crença ampliado em PSI-02.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Caso eval/village/first-month e relatório causal com duas ramificações. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- 30 dias sem operador.
- Carregar no dia 15.
- Trocar apenas a data de pagamento.
- Executar os 96 cruzamentos de E1, reabrir no dia 15 e procurar perda de atraso, acesso, consentimento ou conhecimento. Avaliar ajuda espontânea em série separada.

## Critérios de aceite

- [ ] Evidência liga cada saldo, domicílio e crença final a eventos válidos.
- [ ] Retomada e execução direta coincidem sem IA e o ramo alternativo preserva o prefixo.
- [ ] Saldo 2 e nenhuma mora no controle pontual. O atraso continua auditável. Variações equivalentes produzem os mesmos recibos, tempos, crenças visíveis, agenda e sorteios.

## Bloqueios e retomada

- **Sinal de bloqueio** — Desfecho só aparece por roteiro forçado.
- **Retomada** — Revisar oportunidades e conservar o caso espontâneo. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P03

Corpo, gerações e ciclo de vida · [Dependências e estado](#p03) · [Índice geral](#dag)

#### VID-01

[Representar infância, maturidade e envelhecimento](<docs/planning/prompts/VID-01.md>) · [Voltar a P03](#p03) · Depende de [LAR-01](#lar-01)

<details>
<summary>Abrir o prompt de VID-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-01 — Representar infância, maturidade e envelhecimento

Execute apenas VID-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — LAR-01
- **Branch** — `feat/vid-01-track-age-and-life-stages`
- **Título do PR** — `feat(life): track age and life stages`

## Objetivo

Representar infância, maturidade e envelhecimento. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Associe nascimento, idade e capacidades funcionais à evolução do morador. Preserve o rótulo estético das campanhas históricas. Defina dependência de cuidados e mudanças graduais por idade.

Mantenha instante de nascimento e incerteza de origem no novo estado. Faixa de apresentação legada não fornece uma data individual retroativa.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Modelo de estágios e eventos do calendário de vida. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Aniversário durante encontro.
- Reabrir após mudança de etapa.
- Fundador sem data detalhada.

## Critérios de aceite

- [ ] Cada transição ocorre uma vez e o valor usado nas decisões está no estado.
- [ ] Datas aproximadas são reproduzíveis e identificadas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Rótulo visual altera o comportamento ou a data regride.
- **Retomada** — Separar idade efetiva e apresentação. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VID-02

[Integrar sono, alimentação, água e higiene](<docs/planning/prompts/VID-02.md>) · [Voltar a P03](#p03) · Depende de [VID-01](#vid-01), [LAR-06](#lar-06)

<details>
<summary>Abrir o prompt de VID-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-02 — Integrar sono, alimentação, água e higiene

Execute apenas VID-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-01, LAR-06
- **Branch** — `feat/vid-02-couple-basic-needs-to-household-resources`
- **Título do PR** — `feat(life): couple basic needs to household resources`

## Objetivo

Integrar sono, alimentação, água e higiene. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R04, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Conecte rotinas a recursos consumidos, recuperação e primeiro limiar de urgência. Compare um período contínuo com o mesmo tempo em pequenas partes. Preserve a precisão inteira.

Programe o primeiro cruzamento de limiar válido. Uma pausa no calendário não recupera automaticamente sono, água ou energia.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Regras por intervalo com inventário e calendário de interrupções. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dormir durante uma cobrança.
- Racionar última refeição.
- Acordar antes de um compromisso.

## Critérios de aceite

- [ ] Comer altera estoque e necessidade uma única vez.
- [ ] Urgência interrompe a atividade no mesmo instante em avanços equivalentes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Recuperação gratuita ou diferença por arredondamento.
- **Retomada** — Carregar o resto inteiro entre intervalos. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VID-03

[Modelar saúde funcional, lesões e recuperação](<docs/planning/prompts/VID-03.md>) · [Voltar a P03](#p03) · Depende de [VID-02](#vid-02)

<details>
<summary>Abrir o prompt de VID-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-03 — Modelar saúde funcional, lesões e recuperação

Execute apenas VID-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-02
- **Branch** — `feat/vid-03-represent-health-limits-and-recovery`
- **Título do PR** — `feat(life): represent health limits and recovery`

## Objetivo

Modelar saúde funcional, lesões e recuperação. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Trate doença, lesão, incapacidade, cuidados disponíveis e histórico de hábitos em estados funcionais abstratos. Defina efeitos sobre trabalho, convívio e autonomia sem simulação de órgãos.

Conte minutos de cuidado necessários, reservados e efetivamente recebidos. A capacidade de ajudar muda com trabalho, deslocamento lógico e outros dependentes.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Transições de saúde, restrições de atividade e cenários de cuidado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Lesão de trabalhador.
- Falta de cuidador.
- Recuperação no mesmo dia de um compromisso.

## Critérios de aceite

- [ ] Restrições decorrem de estado registrado e podem cessar.
- [ ] O mesmo sintoma percebido não revela automaticamente sua causa a terceiros.

## Bloqueios e retomada

- **Sinal de bloqueio** — Condição sem saída prevista ou diagnóstico onisciente.
- **Retomada** — Revisar transições e projeções privadas. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VID-04

[Representar parentesco e predisposições herdadas](<docs/planning/prompts/VID-04.md>) · [Voltar a P03](#p03) · Depende de [VID-01](#vid-01), [TEM-02](#tem-02)

<details>
<summary>Abrir o prompt de VID-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-04 — Representar parentesco e predisposições herdadas

Execute apenas VID-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-01, TEM-02
- **Branch** — `feat/vid-04-model-kinship-and-inherited-variation`
- **Título do PR** — `feat(life): model kinship and inherited variation`

## Objetivo

Representar parentesco e predisposições herdadas. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe ascendência, vínculos legais, adoção, convivência e cuidado. Combine predisposições com variação individual reproduzível. Declare o que não pode ser inferido de ascendência.

Separe vínculo familiar, responsabilidade de cuidado e predisposição. Preserve filiação conhecida quando residência e responsáveis mudarem.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Grafo familiar validado e sorteios de predisposições identificados. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Adoção sem vínculo biológico.
- Irmãos com experiências distintas.
- Ascendente apontando para descendente.

## Critérios de aceite

- [ ] Família de criação pode diferir da ascendência.
- [ ] Nenhum ciclo genealógico e nenhum destino social imposto pela linhagem.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ciclo, idade impossível ou transmissão automática de crenças.
- **Retomada** — Impedir o vínculo e conservar a causa. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VID-05

[Acompanhar fertilidade, gestação, nascimento e cuidado](<docs/planning/prompts/VID-05.md>) · [Voltar a P03](#p03) · Depende de [VID-03](#vid-03), [VID-04](#vid-04), [LAR-05](#lar-05)

<details>
<summary>Abrir o prompt de VID-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-05 — Acompanhar fertilidade, gestação, nascimento e cuidado

Execute apenas VID-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-03, VID-04, LAR-05
- **Branch** — `feat/vid-05-schedule-births-and-dependent-care`
- **Título do PR** — `feat(life): schedule births and dependent care`

## Objetivo

Acompanhar fertilidade, gestação, nascimento e cuidado. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Use parâmetros abstratos por estágio e contexto. Registre início, curso, desfecho e demandas de cuidado. Atribua identidade, responsáveis e lar à criança sem depender de um único arranjo familiar.

Transfira o caso em curso junto da pessoa. Um corte antes e outro depois do nascimento devem produzir uma única identidade por recém-nascido.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Eventos de nascimento e responsabilidades de cuidado com estados incompletos explícitos. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mudança durante a gestação.
- Perda de responsável.
- Retomada no instante do nascimento.

## Critérios de aceite

- [ ] Um nascimento produz uma identidade e um incremento populacional.
- [ ] Toda dependência de cuidado tem responsável ou falta visível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duplicação de criança ou vínculo com pessoa inexistente.
- **Retomada** — Revalidar o evento antes da consolidação. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VID-06

[Encerrar a vida e cancelar compromissos futuros](<docs/planning/prompts/VID-06.md>) · [Voltar a P03](#p03) · Depende de [VID-03](#vid-03), [VID-04](#vid-04), [LAR-05](#lar-05)

<details>
<summary>Abrir o prompt de VID-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-06 — Encerrar a vida e cancelar compromissos futuros

Execute apenas VID-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-03, VID-04, LAR-05
- **Branch** — `feat/vid-06-reconcile-death-with-pending-obligations`
- **Título do PR** — `feat(life): reconcile death with pending obligations`

## Objetivo

Encerrar a vida e cancelar compromissos futuros. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina riscos condicionais por estado e intervalo. Consolide o instante da morte uma vez, encerre ações, mantenha memórias de terceiros e encaminhe bens e dependentes a pendências identificadas.

Encerre a exposição ao risco e as ofertas futuras na data do óbito. Conserve vínculos passados e identifique o responsável por obrigações pendentes.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Evento terminal, lista de pendências e sinalização de notícia por fonte. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Morte antes de salário.
- Duas causas simultâneas.
- Parente distante ainda sem notícia.

## Critérios de aceite

- [ ] Não há ato novo do falecido após a morte.
- [ ] Patrimônio e dependentes continuam rastreáveis e a informação se difunde com atraso.

## Bloqueios e retomada

- **Sinal de bloqueio** — Agendamento póstumo ou desaparecimento de dívida.
- **Retomada** — Localizar a primeira pendência sem tratamento. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VID-07

[Conferir balanço demográfico de uma família](<docs/planning/prompts/VID-07.md>) · [Voltar a P03](#p03) · Depende de [VID-05](#vid-05), [VID-06](#vid-06), [LAR-07](#lar-07)

<details>
<summary>Abrir o prompt de VID-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VID-07 — Conferir balanço demográfico de uma família

Execute apenas VID-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-05, VID-06, LAR-07
- **Branch** — `test/vid-07-reconcile-a-multigenerational-household`
- **Título do PR** — `test(life): reconcile a multigenerational household`

## Objetivo

Conferir balanço demográfico de uma família. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Acompanhe dez anos de uma família e inclua controles dirigidos de nascimento, incapacidade e morte. Separe eventos forçados para verificação dos observados livremente. Confira o estado antes da sucessão.

Use tempo em risco, exposições e mudanças de elegibilidade. Compare a sobrevivência sob causas concorrentes no ano inteiro e em partições. Registre entradas e saídas brutas por viagem e cuidado transferido. Para duas vilas, reconcilie o caso 8 + 5 de R09 inclusive depois do nascimento, mudança e óbito.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Livro demográfico por ano e caso de retomada entre gerações. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Família sem filhos.
- Casa com três gerações.
- Reabertura após perda de cuidador.
- Particionar o ano em 1, 2, 12 e 365 partes, cruzar uma fronteira e incluir indevidamente tempo já sem exposição.

## Critérios de aceite

- [ ] População final fecha por origem e saída a cada ano.
- [ ] Pendências familiares sobrevivem ao replay e toda ação tem autor vivo no instante.
- [ ] Mesma massa de referência antes da quantização, erro inteiro limitado e declarado. Nenhum viajante duplicado. População final regional 13 no caso de duas vilas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um caso dirigido é apresentado como frequência natural.
- **Retomada** — Separar os relatórios e repetir o controle. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P04

Percepção, emoção e desejos · [Dependências e estado](#p04) · [Índice geral](#dag)

#### PSI-01

[Separar a história da memória dos moradores](<docs/planning/prompts/PSI-01.md>) · [Voltar a P04](#p04) · Depende de [LAR-03](#lar-03), [ARQ-02](#arq-02)

<details>
<summary>Abrir o prompt de PSI-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-01 — Separar a história da memória dos moradores

Execute apenas PSI-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — LAR-03, ARQ-02
- **Branch** — `feat/psi-01-separate-public-history-from-personal-memory`
- **Título do PR** — `feat(mind): separate public history from personal memory`

## Objetivo

Separar a história da memória dos moradores. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mantenha fatos íntegros no arquivo. Dê a cada pessoa cópias parciais com fonte, fidelidade, importância e esquecimento. Preserve referências antigas necessárias a obrigações.

Conserve o registro causal e dê a cada morador cópias com alcance, precisão, tempo e procedência próprios. A lembrança pode perder o detalhe de uma quitação ou o nome da fonte. O arquivo e os direitos continuam íntegros.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Índice de episódios privados e leitor de fatos históricos por permissão. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ultrapassar as 50 lembranças de transição antigas.
- Esquecer detalhe de uma dívida.
- Reabrir episódio de infância.
- Ocultar a origem numa cópia fraca, esquecer um empréstimo e consultar o saldo em separado.

## Critérios de aceite

- [ ] Esquecimento individual preserva arquivo e dívida.
- [ ] Resumo de memória não revela autor oculto nem outras versões privadas.
- [ ] A conta preserva a obrigação. Nenhum detalhe esquecido reaparece por acesso à cópia de outro morador.

## Bloqueios e retomada

- **Sinal de bloqueio** — Consulta por ID contorna a perspectiva.
- **Retomada** — Negar leitura e verificar a projeção mínima. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-02

[Revisar crenças, rumores e correções](<docs/planning/prompts/PSI-02.md>) · [Voltar a P04](#p04) · Depende de [PSI-01](#psi-01)

<details>
<summary>Abrir o prompt de PSI-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-02 — Revisar crenças, rumores e correções

Execute apenas PSI-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-01
- **Branch** — `feat/psi-02-revise-claims-by-independent-evidence`
- **Título do PR** — `feat(mind): revise claims by independent evidence`

## Objetivo

Revisar crenças, rumores e correções. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Estenda a revisão por fonte a eventos da vila, distinguindo mentira, equívoco, observação e rumor. Propague a origem de um relato sem expor identidades desconhecidas ao ouvinte.

Agrupe relatos por origem reconhecível. Quando a independência for incerta, trate ecos anônimos compatíveis como um bloco de evidência incerta. Registre a origem real no diagnóstico e apenas pistas acessíveis na cópia pessoal. Reavalie a retratação de E1 por destinatário.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Regras de concorrência de versões e rastros privados de confiança. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Notícia volta à origem.
- Só um irmão recebe a correção.
- Duas fontes de força equivalente.
- Fazer circular dez versões do mesmo relato e entregar a correção só a B.

## Critérios de aceite

- [ ] Eco não multiplica evidência independente.
- [ ] Correção afeta apenas quem teve acesso e o empate preserva dúvida.
- [ ] Permanece uma raiz independente. Só B revê sua cópia até a próxima comunicação autorizada. A correção não altera o ocorrido.

## Bloqueios e retomada

- **Sinal de bloqueio** — Verdade global decide crença privada.
- **Retomada** — Repetir a cena trocando apenas o autor escondido. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-03

[Fazer emoções e estresse persistirem pelo tempo certo](<docs/planning/prompts/PSI-03.md>) · [Voltar a P04](#p04) · Depende de [VID-02](#vid-02), [PSI-01](#psi-01)

<details>
<summary>Abrir o prompt de PSI-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-03 — Fazer emoções e estresse persistirem pelo tempo certo

Execute apenas PSI-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — VID-02, PSI-01
- **Branch** — `feat/psi-03-carry-emotions-and-stress-across-activities`
- **Título do PR** — `feat(mind): carry emotions and stress across activities`

## Objetivo

Fazer emoções e estresse persistirem pelo tempo certo. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R04, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Conecte emoção a causa, pessoa ou situação. Defina acúmulo, recuperação, expressão observável e sobrecarga. Recalibre as taxas breves da cena para intervalos longos.

Ancore cada emoção na última mudança efetiva. Calcule a evolução pelo tempo acumulado, com arredondamento definido e sem reinicializar o corpo ao mudar de cena. Para conferir o transporte de restos, use a tendência de justiça do legado como controle separado das curvas emocionais.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Curvas inteiras versionadas e exemplos de recuperação por atividade. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Medo antes de dormir.
- Conflito com uma pessoa entre três.
- Segunda ofensa durante recuperação.
- Aplicar a queda diária de 10% sobre 1.000 em 24 horas e em duas janelas de 12 horas.

## Critérios de aceite

- [ ] Decaimento preserva limites e equivalência temporal.
- [ ] Quem nota tensão não recebe a lembrança privada associada.
- [ ] Na campanha o controle termina em 900 nos dois cortes. A reprodução antiga preserva inclusive o resultado 1.000 da divisão legada em duas janelas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Saturação permanente causada pela unidade errada.
- **Retomada** — Comparar a curva curta com o avanço por dia. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-04

[Formar traços a partir da infância e da convivência](<docs/planning/prompts/PSI-04.md>) · [Voltar a P04](#p04) · Depende de [VID-04](#vid-04), [PSI-03](#psi-03)

<details>
<summary>Abrir o prompt de PSI-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-04 — Formar traços a partir da infância e da convivência

Execute apenas PSI-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — VID-04, PSI-03
- **Branch** — `feat/psi-04-develop-traits-through-lived-experience`
- **Título do PR** — `feat(mind): develop traits through lived experience`

## Objetivo

Formar traços a partir da infância e da convivência. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Combine predisposição, educação, hábitos, modelos sociais observados e experiências acumuladas. Diferencie tendência de mudança persistente e deixe auditável a janela de formação.

Compare duas infâncias com a mesma predisposição inicial e acesso diferente ao ensino. Distinga resposta passageira do valor que persiste na vida adulta.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Histórico de formação de traços com controles de influência familiar. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Irmãos criados separados.
- Evento isolado contra padrão recorrente.
- Mudança de cuidador.

## Critérios de aceite

- [ ] Cada mudança duradoura tem evidências e limites.
- [ ] Crianças expostas ao mesmo ambiente podem apresentar trajetórias diferentes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um ato passageiro fixa personalidade sem critério.
- **Retomada** — Conferir limiar, recorrência e tempo decorrido. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-05

[Atribuir valor pessoal a pessoas, coisas e ideais](<docs/planning/prompts/PSI-05.md>) · [Voltar a P04](#p04) · Depende de [PSI-04](#psi-04), [LAR-05](#lar-05)

<details>
<summary>Abrir o prompt de PSI-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-05 — Atribuir valor pessoal a pessoas, coisas e ideais

Execute apenas PSI-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-04, LAR-05
- **Branch** — `feat/psi-05-value-people-possessions-and-personal-ideals`
- **Título do PR** — `feat(mind): value people possessions and personal ideals`

## Objetivo

Atribuir valor pessoal a pessoas, coisas e ideais. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe valor de troca, utilidade, apego, dever e identidade. Permita importância alta acompanhada de raiva ou pouca confiança. Conserve o vínculo afetivo após venda ou morte.

Pontue cada benefício uma vez por beneficiário, dimensão, período e causa. No controle de privação máxima, comer só dá 8.000. Repartir dá 7.000 mais 6.000 sociais antes da supressão. Compare piso social zero, piso de 20% e piso zero com custo de 1.500 por quebrar a promessa.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Consulta de motivos por pessoa e objeto e histórico de variação. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Anel barato de família.
- Casa já vendida.
- Pai amado e pouco confiável.
- Contar o cuidado da mesma pessoa em dois termos ou retirar apenas a promessa mantendo a privação.

## Critérios de aceite

- [ ] Preço e apego variam independentemente.
- [ ] Mudança relevante aponta para experiências do próprio personagem.
- [ ] As diferenças de valor de repartir frente a comer só são −1.000, +200 e +500 respectivamente. O diagnóstico expõe o termo que mudou antes do sorteio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um preço apaga o valor afetivo ou uma antipatia elimina todo dever.
- **Retomada** — Separar dimensões no cálculo. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-06

[Transformar necessidades em desejos de moradia e posses](<docs/planning/prompts/PSI-06.md>) · [Voltar a P04](#p04) · Depende de [PSI-05](#psi-05), [LAR-06](#lar-06)

<details>
<summary>Abrir o prompt de PSI-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-06 — Transformar necessidades em desejos de moradia e posses

Execute apenas PSI-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-05, LAR-06
- **Branch** — `feat/psi-06-derive-durable-housing-and-ownership-goals`
- **Título do PR** — `feat(mind): derive durable housing and ownership goals`

## Objetivo

Transformar necessidades em desejos de moradia e posses. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele abrigo, privacidade, estabilidade, autonomia, prestígio e comparação com conhecidos. Permita desejar comprar, alugar, dividir ou abandonar uma casa. Separe preferência duradoura da carência atual.

Uma casa alugada já pode prover abrigo. Avalie privacidade, autonomia, segurança de permanência e apego separadamente antes de atribuir vantagem à compra.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Catálogo de motivos, metas materiais e condições de satisfação ou desistência. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Casa segura com medo de despejo.
- Vizinho rico desconhecido.
- Família com moradia mas sem privacidade.

## Critérios de aceite

- [ ] O mesmo abrigo admite prioridades diferentes com histórias distintas.
- [ ] Cada aspiração tem origem, custo e evidência de satisfação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Patrimônio global do bairro alimenta desejo sem pista.
- **Retomada** — Restringir referências ao círculo percebido. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-07

[Dar preferências, amizades e custo ao lazer](<docs/planning/prompts/PSI-07.md>) · [Voltar a P04](#p04) · Depende de [PSI-05](#psi-05), [LAR-06](#lar-06)

<details>
<summary>Abrir o prompt de PSI-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-07 — Dar preferências, amizades e custo ao lazer

Execute apenas PSI-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-05, LAR-06
- **Branch** — `feat/psi-07-choose-leisure-and-social-activities`
- **Título do PR** — `feat(mind): choose leisure and social activities`

## Objetivo

Dar preferências, amizades e custo ao lazer. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione interesse adquirido, tédio, disponibilidade, renda e companhia. Inclua atividades gratuitas, hobbies a sós e convites. Defina como surgem gostos e quando se perde o interesse.

Uma caminhada gratuita consome tempo. Um encontro consome tempo de todos os participantes e requer aceite. Só credite ganho de habilidade quando houver prática.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Atividades de lazer ligadas ao calendário e motivos da escolha. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Convite de amigo distante.
- Dia livre sem renda.
- Atividade repetida com prazer decrescente.

## Critérios de aceite

- [ ] Lazer consome tempo e somente os recursos declarados.
- [ ] As preferências alteram as opções e respeitam acesso e oferta.

## Bloqueios e retomada

- **Sinal de bloqueio** — Atividade impossível vence a escolha.
- **Retomada** — Verificar acesso antes de pontuar. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PSI-08

[Permitir reflexão espontânea e ruminação](<docs/planning/prompts/PSI-08.md>) · [Voltar a P04](#p04) · Depende de [PSI-02](#psi-02), [PSI-03](#psi-03)

<details>
<summary>Abrir o prompt de PSI-08 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PSI-08 — Permitir reflexão espontânea e ruminação

Execute apenas PSI-08 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-02, PSI-03
- **Branch** — `feat/psi-08-schedule-spontaneous-reflection`
- **Título do PR** — `feat(mind): schedule spontaneous reflection`

## Objetivo

Permitir reflexão espontânea e ruminação. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Agende lembranças por saliência, pendência, estresse e intervalo. Dê à reflexão custo e possibilidade de terminar sem mudança. Separe recordar uma hipótese e receber nova evidência.

Compare reflexão escolhida e lembrança espontânea. Uma pendência repetida sem novidade pode perder saliência. Guarde a próxima oportunidade mesmo ao avançar em lote.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Eventos internos privados com próxima oportunidade e freio de repetição. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Arrependimento durante trabalho.
- Lembrança sem testemunha.
- Ruminar dez vezes o mesmo boato.

## Critérios de aceite

- [ ] O pensamento não se torna fala automática nem multiplica fontes.
- [ ] Toda sequência interna respeita o limite temporal e continua reproduzível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Reflexão autoalimentada paralisa o dia.
- **Retomada** — Limitar encadeamento e reagendar sem apagar a causa. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P05

Cognição, deliberação e relações · [Dependências e estado](#p05) · [Índice geral](#dag)

#### MEN-01

[Limitar o raciocínio sobre a mente alheia](<docs/planning/prompts/MEN-01.md>) · [Voltar a P05](#p05) · Depende de [PSI-02](#psi-02), [PSI-04](#psi-04)

<details>
<summary>Abrir o prompt de MEN-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-01 — Limitar o raciocínio sobre a mente alheia

Execute apenas MEN-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — PSI-02, PSI-04
- **Branch** — `feat/men-01-bound-nested-beliefs-about-others`
- **Título do PR** — `feat(mind): bound nested beliefs about others`

## Objetivo

Limitar o raciocínio sobre a mente alheia. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente hipóteses sobre crenças alheias com profundidade e confiança variáveis. Separe perspicácia, inteligência e autoconfiança. Defina limite de nós, descarte e incerteza ao atingir o limite.

Compartilhe o orçamento de inferência entre estimar crenças alheias e imaginar planos. No limite, volte ao que a pessoa observou e registre a incerteza.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Representação de crenças atribuídas e diagnóstico de custo. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Blefe percebido.
- Dois mentirosos desconfiados.
- Troca de segredo invisível ao observador.

## Critérios de aceite

- [ ] Mudança privada de terceiro deixa hipóteses iguais até a primeira pista.
- [ ] Recursão termina dentro do orçamento declarado inclusive em ciclos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Profundidade aumenta acesso à verdade.
- **Retomada** — Remover leitura privilegiada e repetir o caso espelho. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MEN-02

[Organizar projetos de vida e objetivos conflitantes](<docs/planning/prompts/MEN-02.md>) · [Voltar a P05](#p05) · Depende de [PSI-06](#psi-06), [PSI-07](#psi-07), [PSI-08](#psi-08)

<details>
<summary>Abrir o prompt de MEN-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-02 — Organizar projetos de vida e objetivos conflitantes

Execute apenas MEN-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — PSI-06, PSI-07, PSI-08
- **Branch** — `feat/men-02-manage-competing-long-term-goals`
- **Título do PR** — `feat(mind): manage competing long term goals`

## Objetivo

Organizar projetos de vida e objetivos conflitantes. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R01, R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Combine necessidades, sonhos, compromissos e prazos. Defina como iniciar, suspender, substituir e abandonar um objetivo. Registre o custo de adiar ou não agir.

Conserve o conjunto de opções, inclusive esperar, e registre por que cada uma saiu da disputa. Podar uma opção de baixa pontuação pode alterar os pesos das demais.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Agenda de objetivos com motivo, horizonte, prioridade e estado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Comprar casa ou estudar.
- Encontro de lazer durante urgência.
- Retomar vocação após viuvez.

## Critérios de aceite

- [ ] Metas sobrevivem a mudanças de atividade e têm causa de encerramento.
- [ ] A mesma obrigação não consome duas vezes o tempo da pessoa.

## Bloqueios e retomada

- **Sinal de bloqueio** — Meta sem oportunidade bloqueia indefinidamente as demais.
- **Retomada** — Criar revisão de viabilidade e prazo. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MEN-03

[Imaginar futuros com conhecimento incompleto](<docs/planning/prompts/MEN-03.md>) · [Voltar a P05](#p05) · Depende de [MEN-01](#men-01), [MEN-02](#men-02)

<details>
<summary>Abrir o prompt de MEN-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-03 — Imaginar futuros com conhecimento incompleto

Execute apenas MEN-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-01, MEN-02
- **Branch** — `feat/men-03-project-subjective-action-outcomes`
- **Título do PR** — `feat(mind): project subjective action outcomes`

## Objetivo

Imaginar futuros com conhecimento incompleto. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Simule encadeamentos curtos de ações possíveis e respostas esperadas. Limite alternativas, profundidade e custo por importância e condição da pessoa. Inclua espera como opção explícita.

Compare projeções feitas com o mesmo conhecimento em dois mundos que só diferem por um segredo alheio. Só uma pista recebida justifica a divergência de avaliação.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Projeções hipotéticas isoladas do estado e do gerador de fatos. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Emprego que o morador acredita estar aberto.
- Plano interrompido por risco.
- Aumentar diagnóstico sem mudar opções.

## Critérios de aceite

- [ ] A projeção não reserva recursos nem altera o mundo.
- [ ] Erros de expectativa aparecem quando uma informação nova desmente o plano.

## Bloqueios e retomada

- **Sinal de bloqueio** — Projeção usa resultado futuro real.
- **Retomada** — Isolar as entradas e registrar de onde veio cada expectativa. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MEN-04

[Ponderar ganho, risco, coragem e estresse](<docs/planning/prompts/MEN-04.md>) · [Voltar a P05](#p05) · Depende de [MEN-03](#men-03)

<details>
<summary>Abrir o prompt de MEN-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-04 — Ponderar ganho, risco, coragem e estresse

Execute apenas MEN-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-03
- **Branch** — `feat/men-04-balance-perceived-risk-and-personal-stakes`
- **Título do PR** — `feat(mind): balance perceived risk and personal stakes`

## Objetivo

Ponderar ganho, risco, coragem e estresse. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Estime probabilidades percebidas com inteligência e experiência. Pondere efeitos sobre pessoas e bens valorizados. Modele tolerância, coragem, pressão, paralisia e impulsividade separadamente. Registre pesos e sorteio.

Use como controle o ganho esperado incluindo inação. Compare tolerância ao risco e aversão assimétrica em variantes separadas para evitar penalizar a mesma perda duas vezes.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Regra de utilidade em inteiros e painel de alternativas elegíveis no diagnóstico. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Missão arriscada para sustentar filhos.
- Inação com perda provável.
- Maior confiança sem nova informação.

## Critérios de aceite

- [ ] É possível localizar a diferença entre estimativa e tolerância.
- [ ] Extremos de estresse não tornam ação impossível admissível e todos os pesos ficam válidos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Peso transborda ou o valor de um filho é contado duas vezes.
- **Retomada** — Decompor parcelas e revisar normalização. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MEN-05

[Permitir ruptura excepcional de princípios](<docs/planning/prompts/MEN-05.md>) · [Voltar a P05](#p05) · Depende de [MEN-04](#men-04)

<details>
<summary>Abrir o prompt de MEN-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-05 — Permitir ruptura excepcional de princípios

Execute apenas MEN-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-04
- **Branch** — `feat/men-05-track-costly-moral-transgressions`
- **Título do PR** — `feat(mind): track costly moral transgressions`

## Objetivo

Permitir ruptura excepcional de princípios. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Distinga convicção moral de impossibilidade física. Modele resistência, conflito, exceção, culpa e reparação. Compare necessidade extrema e recompensa comum mantendo oportunidades equivalentes.

No caso sintético, vantagem de 25 e convicção de 80 dão diferença −55. Proteger alguém de perda 90 muda para +35. Convicção 130 reduz para −15. Compare antes do sorteio.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Estado de convicção e rastros de conflito e arrependimento. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Oferta para trair amigo.
- Ameaça a dependente.
- Reparação rejeitada.

## Critérios de aceite

- [ ] A ruptura exige fatores identificáveis e pode não ocorrer.
- [ ] Culpa e consequências duradouras acompanham quem agiu segundo o que percebeu.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um incentivo trivial supera sempre um princípio profundo.
- **Retomada** — Apresentar curva e reavaliar pesos antes da integração. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MEN-06

[Montar e revisar planos por ações conhecidas](<docs/planning/prompts/MEN-06.md>) · [Voltar a P05](#p05) · Depende de [MEN-04](#men-04)

<details>
<summary>Abrir o prompt de MEN-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-06 — Montar e revisar planos por ações conhecidas

Execute apenas MEN-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-04
- **Branch** — `feat/men-06-compose-and-revise-feasible-plans`
- **Título do PR** — `feat(mind): compose and revise feasible plans`

## Objetivo

Montar e revisar planos por ações conhecidas. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Encadeie meios conhecidos, pré-condições, custo e prazo. Reavalie após notícia ou falha. Permita desistir e escolher um objetivo diferente sem conhecer o mapa global de possibilidades.

Compare escolha imediata e plano de dois passos. Um trabalho rende 3. Uma aula custa 2 e permite uma encomenda de 10 com chance percebida de 60%. A expectativa é 4. Use um limite conjunto de nós para imaginação e inferência sobre terceiros. Ao esgotá-lo, escolha uma ação local viável.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Planejador limitado e explicação do último plano abandonado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Aprendiz busca emprego.
- Credor nega recurso necessário.
- Duas metas pedem o mesmo bem.
- Ocultar o fechamento da oficina, tentar ler a memória de outro e esgotar o orçamento de busca antes da encomenda.

## Critérios de aceite

- [ ] Nenhum passo executa sem revalidar o mundo real.
- [ ] Plano interrompido libera reservas e conserva a experiência da falha.
- [ ] Enquanto a notícia não chega, a avaliação privada independe do fechamento real. Respeitam-se o limite de nós e a liberação das reservas, sem sorteios do mundo na projeção.

## Bloqueios e retomada

- **Sinal de bloqueio** — Explosão de opções ou estratégia desconhecida.
- **Retomada** — Limitar busca e conferir repertório aprendido. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MEN-07

[Transmitir estratégias e conhecimentos entre gerações](<docs/planning/prompts/MEN-07.md>) · [Voltar a P05](#p05) · Depende de [MEN-06](#men-06), [PSI-04](#psi-04)

<details>
<summary>Abrir o prompt de MEN-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MEN-07 — Transmitir estratégias e conhecimentos entre gerações

Execute apenas MEN-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-06, PSI-04
- **Branch** — `feat/men-07-pass-learned-skills-through-social-contact`
- **Título do PR** — `feat(mind): pass learned skills through social contact`

## Objetivo

Transmitir estratégias e conhecimentos entre gerações. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Diferencie observação, ensino, tentativa, equívoco e esquecimento. Registre quem pode ensinar e qual parte foi observada. Permita o desaparecimento de uma prática sem transmissão.

Separe observar, imitar, praticar e ensinar. Registre quem transmitiu, oportunidade, qualidade percebida e uso posterior. Um gesto visto pode ser mal aprendido.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Repertório aprendido, fontes e controles entre mestre e aprendiz. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Observar apenas o fim da tarefa.
- Mestre parte antes de ensinar.
- Filho criado por outro grupo.

## Critérios de aceite

- [ ] Habilidade adquirida tem caminho de exposição e prática.
- [ ] Conhecimento não se espalha automaticamente por parentesco ou proximidade.

## Bloqueios e retomada

- **Sinal de bloqueio** — Todos aprendem simultaneamente sem contato.
- **Retomada** — Reconstruir o primeiro salto sem fonte. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### DIL-01

[Resolver o significado de uma conversa sem palavras](<docs/planning/prompts/DIL-01.md>) · [Voltar a P05](#p05) · Depende de [MEN-01](#men-01), [MEN-02](#men-02), [LAR-03](#lar-03)

<details>
<summary>Abrir o prompt de DIL-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# DIL-01 — Resolver o significado de uma conversa sem palavras

Execute apenas DIL-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-01, MEN-02, LAR-03
- **Branch** — `feat/dil-01-record-structured-social-exchanges`
- **Título do PR** — `feat(dialogue): record structured social exchanges`

## Objetivo

Resolver o significado de uma conversa sem palavras. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Represente pedido, quantidade, prazo, destinatário, intenção, omissão e versões percebidas. Separe promessa, mero relato e transferência efetivada. Preserve a possibilidade de silêncio.

Vincule intenção, conteúdo, omissão, emissão, recepção e interpretação por identificadores distintos. Um observador que viu a assinatura pode desconhecer o acordo.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Esquema semântico e conversor dos atos existentes para encontros da vila. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Empréstimo de 100 por dez dias.
- Silêncio diante de cobrança.
- Montante ouvido parcialmente.

## Critérios de aceite

- [ ] Narrador ausente não impede o entendimento das partes.
- [ ] Nenhum ouvinte parcial recebe detalhes e um pedido sozinho não altera saldo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Falta um dado que só surgiria no texto.
- **Retomada** — Acrescentá-lo ao evento e revisar a projeção permitida. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### DIL-02

[Sustentar confiança, conflito e reparação no tempo](<docs/planning/prompts/DIL-02.md>) · [Voltar a P05](#p05) · Depende de [DIL-01](#dil-01), [MEN-05](#men-05)

<details>
<summary>Abrir o prompt de DIL-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# DIL-02 — Sustentar confiança, conflito e reparação no tempo

Execute apenas DIL-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — DIL-01, MEN-05
- **Branch** — `feat/dil-02-persist-social-consequences-beyond-scenes`
- **Título do PR** — `feat(dialogue): persist social consequences beyond scenes`

## Objetivo

Sustentar confiança, conflito e reparação no tempo. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione versões, dívida moral, promessas e reputação com duração em calendário. Modele testemunhas, mediação, recusa e perdão sem restaurar confiança automaticamente. Preserve limites de contato.

Corrigir uma crença não desfaz o dano anterior. A recuperação da confiança depende de evidências e oportunidades posteriores de reparação.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Histórico dirigido por dupla e casos de reencontro tardio. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Promessa cumprida uma vez.
- Retratação ouvida por uma parte.
- Testemunha reacende conflito.

## Critérios de aceite

- [ ] Perdão e confiança variam por evidências distintas.
- [ ] Aceite respeita percepção e uma quitação não produz nova recompensa.

## Bloqueios e retomada

- **Sinal de bloqueio** — Conhecimento coletivo instantâneo ou perdão obrigatório.
- **Retomada** — Separar as versões e repetir a cena com testemunha ausente. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### DIL-03

[Verificar que uma história de vida muda decisões](<docs/planning/prompts/DIL-03.md>) · [Voltar a P05](#p05) · Depende de [DIL-02](#dil-02), [MEN-07](#men-07), [VID-07](#vid-07)

<details>
<summary>Abrir o prompt de DIL-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# DIL-03 — Verificar que uma história de vida muda decisões

Execute apenas DIL-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — DIL-02, MEN-07, VID-07
- **Branch** — `test/dil-03-compare-life-histories-under-matched-conditions`
- **Título do PR** — `test(mind): compare life histories under matched conditions`

## Objetivo

Verificar que uma história de vida muda decisões. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare famílias com a mesma condição presente e diferenças passadas isoladas. Observe primeiro desvio, alternativa disponível, inação e eventos tardios. Inclua um controle sem acesso ao fato.

Compare histórias com os mesmos fatos públicos e acesso privado diferente. Localize a primeira escolha que mudou por uma lembrança disponível naquela data.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Relatório de trajetórias individuais com sementes, pares e exceções. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Infância com despejo ou estabilidade.
- Falsa notícia corrigida em segredo.
- Mesmo contexto sem pista.

## Critérios de aceite

- [ ] Cada alteração atribuída à experiência tem caminho causal observável.
- [ ] Ausência de reação permanece um resultado válido e o controle cego preserva a igualdade esperada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Diferença explicada pela troca de todos os sorteios.
- **Retomada** — Isolar o fluxo alterado e repetir o par. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P06

Produção, comércio e patrimônio · [Dependências e estado](#p06) · [Índice geral](#dag)

#### ECO-01

[Distinguir lotes de bens únicos](<docs/planning/prompts/ECO-01.md>) · [Voltar a P06](#p06) · Depende de [LAR-05](#lar-05)

<details>
<summary>Abrir o prompt de ECO-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-01 — Distinguir lotes de bens únicos

Execute apenas ECO-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — LAR-05
- **Branch** — `feat/eco-01-track-commodities-and-unique-property`
- **Título do PR** — `feat(economy): track commodities and unique property`

## Objetivo

Distinguir lotes de bens únicos. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina unidades, estado de conservação, qualidade, autor, titulares e histórico de cada bem relevante. Permita dividir e somar recursos fungíveis compatíveis sem criar matéria.

Ao fracionar um lote, preserve unidade, origem e perdas. Um bem singular conserva identidade própria mesmo que se repartam cotas ou direitos de uso.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Catálogo econômico e registros de lotes, imóveis e ferramentas. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Separar três sacas de dez.
- Reparar ferramenta herdada.
- Misturar lotes incompatíveis.

## Critérios de aceite

- [ ] Quantidades se conservam e o bem reparado preserva identidade.
- [ ] O histórico resolve direitos vigentes para qualquer data.

## Bloqueios e retomada

- **Sinal de bloqueio** — Objeto passa a existir duas vezes.
- **Retomada** — Localizar a origem comum e invalidar a transferência duplicada. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-02

[Converter trabalho e recursos em produção](<docs/planning/prompts/ECO-02.md>) · [Voltar a P06](#p06) · Depende de [ECO-01](#eco-01), [LAR-06](#lar-06)

<details>
<summary>Abrir o prompt de ECO-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-02 — Converter trabalho e recursos em produção

Execute apenas ECO-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-01, LAR-06
- **Branch** — `feat/eco-02-transform-inputs-through-scheduled-labor`
- **Título do PR** — `feat(economy): transform inputs through scheduled labor`

## Objetivo

Converter trabalho e recursos em produção. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Declare receitas, capacidade, sazonalidade, rendimentos, desperdício e fontes naturais. Reserve e consuma insumos conforme cada operação. Registre produto, perda e tempo empregado.

Calcule lotes completos pelo menor limite entre insumo reservado, minutos realizados e capacidade. Deixe sobras e perdas explícitas por unidade.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Cadeia mínima de grão, moagem e alimento com balanço verificável. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Colheita ruim.
- Moagem interrompida.
- Dois pedidos pelo último insumo.

## Critérios de aceite

- [ ] Produção respeita capacidade e disponibilidade.
- [ ] Interrupção devolve reservas livres e explica perdas já ocorridas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ciclo produz recursos sem trabalho, fonte ou tempo.
- **Retomada** — Suspender receita e fechar o balanço do ciclo mínimo. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-03

[Contratar pessoas e remunerar trabalho](<docs/planning/prompts/ECO-03.md>) · [Voltar a P06](#p06) · Depende de [ECO-02](#eco-02), [VID-03](#vid-03)

<details>
<summary>Abrir o prompt de ECO-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-03 — Contratar pessoas e remunerar trabalho

Execute apenas ECO-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-02, VID-03
- **Branch** — `feat/eco-03-implement-employment-and-payroll`
- **Título do PR** — `feat(economy): implement employment and payroll`

## Objetivo

Contratar pessoas e remunerar trabalho. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Crie oferta de trabalho, jornada, salário combinado, atividade executada, falta e saída. Separe conta da oficina e orçamento familiar. Registre remuneração devida quando faltar caixa.

Separe contrato, horas feitas, remuneração devida e recebimento. Um turno reservado e interrompido não gera automaticamente um lote completo.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Cadastro de unidades produtivas e ciclo de folha e demissão. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Funcionário adoecido.
- Oficina insolvente.
- Trabalho familiar sem salário.

## Critérios de aceite

- [ ] Horas pagas, valores em atraso e produção têm causas verificáveis.
- [ ] Encerrar vínculo preserva direitos já acumulados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Folha consome horas indisponíveis ou saldo negativo não registrado.
- **Retomada** — Revalidar contrato e caixa. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-04

[Formar preços em mercados locais](<docs/planning/prompts/ECO-04.md>) · [Voltar a P06](#p06) · Depende de [ECO-02](#eco-02), [LAR-04](#lar-04)

<details>
<summary>Abrir o prompt de ECO-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-04 — Formar preços em mercados locais

Execute apenas ECO-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-02, LAR-04
- **Branch** — `feat/eco-04-clear-local-bids-and-offers`
- **Título do PR** — `feat(economy): clear local bids and offers`

## Objetivo

Formar preços em mercados locais. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R03, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente propostas de compra e venda com estoque, reserva de fundos, prazo e informação local. Registre preço realizado separadamente de expectativa e preço pedido. Especifique desempate.

Tome preço anunciado como referência. Para grão homogêneo compare o leilão periódico de R10, um lado e uma unidade por participante. Reserve estoque e fundos, liquide pares elegíveis e registre as ordens recusadas. Compare ordenação completa com índice, usando as mesmas chaves de desempate.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Mercado de grãos com extrato de operações e ofertas vencidas. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mercado sem vendedores.
- Empate pelo último lote.
- Proposta acima do saldo.
- Permutar os quatro livros do ensaio em 720 + 720 + 720 + 6 arranjos, incluir livro vazio e impedir negócio pelo próprio titular.

## Critérios de aceite

- [ ] Toda venda transfere moeda e quantidade uma vez.
- [ ] Dias sem negócio conservam ausência de preço observado.
- [ ] Os pares coincidem nas 2.166 permutações. Os preços dos quatro controles são 9, 8, ausente e ausente. Sem troca inexiste cotação realizada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ordem de inserção define vencedor ou oferta cria preço fictício.
- **Retomada** — Fixar desempate e separar séries. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-05

[Disputar orçamento entre moradia, consumo e lazer](<docs/planning/prompts/ECO-05.md>) · [Voltar a P06](#p06) · Depende de [ECO-03](#eco-03), [ECO-04](#eco-04), [PSI-07](#psi-07)

<details>
<summary>Abrir o prompt de ECO-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-05 — Disputar orçamento entre moradia, consumo e lazer

Execute apenas ECO-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-03, ECO-04, PSI-07
- **Branch** — `feat/eco-05-plan-household-spending-and-shared-care`
- **Título do PR** — `feat(economy): plan household spending and shared care`

## Objetivo

Disputar orçamento entre moradia, consumo e lazer. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue objetivos materiais à renda, à poupança e à distribuição dentro da casa. Admita desacordo sobre prioridades, bens compartilhados e sacrifício por dependentes.

Diferencie crédito recebido, poupança, amortização e consumo. Projete o custo de moradia antes de tratar a renda inteira como disponível para lazer.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Orçamento por domicílio com efeitos individuais e motivos de compra. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Renda sobe sem moradia disponível.
- Responsável deixa de sair para pagar comida.
- Membros discordam sobre gasto.

## Critérios de aceite

- [ ] Consumo é atribuído a quem recebeu o benefício.
- [ ] Despesa registra custo de oportunidade e não ultrapassa recursos ou crédito.

## Bloqueios e retomada

- **Sinal de bloqueio** — Renda coletiva funciona como saldo integral de cada morador.
- **Retomada** — Separar autorização, caixa e consumo. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-06

[Ligar promessas financeiras a crédito e inadimplência](<docs/planning/prompts/ECO-06.md>) · [Voltar a P06](#p06) · Depende de [ECO-04](#eco-04), [DIL-01](#dil-01), [MEN-04](#men-04)

<details>
<summary>Abrir o prompt de ECO-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-06 — Ligar promessas financeiras a crédito e inadimplência

Execute apenas ECO-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-04, DIL-01, MEN-04
- **Branch** — `feat/eco-06-reconcile-loans-and-missed-payments`
- **Título do PR** — `feat(economy): reconcile loans and missed payments`

## Objetivo

Ligar promessas financeiras a crédito e inadimplência. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Registre credor, objeto, termos, risco percebido, vencimento, garantias, cobrança, quitação e renegociação. Separe reputação de prova do contrato e obrigação financeira de compromisso afetivo.

Conserve a identidade da obrigação na renegociação. Encargos, pagamento e perdão afetam os dois lados uma única vez, com os termos anteriores preservados.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Contrato de crédito e comparação do saldo antes e depois de cada ato. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Pagamento antecipado.
- Parcela em atraso renegociada.
- Rumor de quitação.

## Critérios de aceite

- [ ] Cada obrigação tem saldo e termos rastreáveis.
- [ ] Renegociação substitui apenas os direitos acordados e o rumor não quita dívida.

## Bloqueios e retomada

- **Sinal de bloqueio** — Dívida duplicada ou crédito com informação privada do devedor.
- **Retomada** — Rever evidência e identificador da obrigação. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-07

[Transferir patrimônio preservando vínculos e direitos](<docs/planning/prompts/ECO-07.md>) · [Voltar a P06](#p06) · Depende de [ECO-06](#eco-06), [ECO-05](#eco-05), [PSI-05](#psi-05)

<details>
<summary>Abrir o prompt de ECO-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-07 — Transferir patrimônio preservando vínculos e direitos

Execute apenas ECO-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-06, ECO-05, PSI-05
- **Branch** — `feat/eco-07-transfer-valued-property-and-usage-rights`
- **Título do PR** — `feat(economy): transfer valued property and usage rights`

## Objetivo

Transferir patrimônio preservando vínculos e direitos. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele venda, doação, aluguel, deterioração e disputa. Permita que uma pessoa conserve o uso enquanto outra herda ou compra. Preserve proveniência e afeto individual.

Uma mudança de titularidade tem revisão esperada e efeitos recíprocos. Transporte, posse, propriedade e uso podem mudar em datas diferentes.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

História do moinho com cláusula de uso e inspeção dos titulares. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Venda com emprego preservado.
- Duas ofertas incompatíveis.
- Doação de bem sentimental.

## Critérios de aceite

- [ ] O histórico permite identificar proprietário, usuário e possuidor em cada data.
- [ ] Valor afetivo permanece privado e independe do preço.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma venda remove direito independente sem regra.
- **Retomada** — Rejeitar efeitos e separar os títulos. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-08

[Resolver dívidas e heranças entre gerações](<docs/planning/prompts/ECO-08.md>) · [Voltar a P06](#p06) · Depende de [ECO-07](#eco-07), [VID-07](#vid-07)

<details>
<summary>Abrir o prompt de ECO-08 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-08 — Resolver dívidas e heranças entre gerações

Execute apenas ECO-08 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-07, VID-07
- **Branch** — `feat/eco-08-settle-estates-and-disputed-succession`
- **Título do PR** — `feat(economy): settle estates and disputed succession`

## Objetivo

Resolver dívidas e heranças entre gerações. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inventarie bens, passivos, dependentes, copropriedade e regras locais aplicáveis na data. Deixe disputas abertas quando a norma for insuficiente e registre a custódia provisória.

Use cotas inteiras e restos auditáveis na partilha. Quando faltar herdeiro elegível, aplique a regra do período ou registre impasse.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Fluxo sucessório versionado com extratos de antes e depois. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Herança sem sucessor.
- Casa compartilhada.
- Dívida maior que o patrimônio.

## Critérios de aceite

- [ ] Nenhum bem some nem se duplica ao encerrar o inventário.
- [ ] Soma repartida e resíduos inteiros têm destinação explícita.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sucessão circular ou partilha cria saldo.
- **Retomada** — Manter custódia e apresentar as reivindicações conflitantes. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ECO-09

[Auditar uma economia doméstica durante uma década](<docs/planning/prompts/ECO-09.md>) · [Voltar a P06](#p06) · Depende de [ECO-08](#eco-08), [DIL-03](#dil-03)

<details>
<summary>Abrir o prompt de ECO-09 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ECO-09 — Auditar uma economia doméstica durante uma década

Execute apenas ECO-09 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-08, DIL-03
- **Branch** — `test/eco-09-verify-household-accounts-across-a-decade`
- **Título do PR** — `test(economy): verify household accounts across a decade`

## Objetivo

Auditar uma economia doméstica durante uma década. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R07, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Siga renda, consumo, produção, dívida, saúde, lazer e transferência geracional. Confronte os totais anuais com a soma de eventos. Reproduza a venda do moinho sob duas perspectivas.

Isole a venda de Lia do experimento de produtividade. Mantenha dívida, venda e cláusula idênticas e varie quando Tomás recebe a informação. Compare testemunho, rumor e correção em cada corte. Siga toda a cadeia de direitos e balanços ao longo da década.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Relatório de balanço anual, trajetórias da família e primeira divergência do par. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Fechar dez balanços.
- Reiniciar após venda.
- Alternar apenas acesso do irmão à cláusula.
- Atribuir a Tomás culpa baseada na cláusula antes de recebê-la e usar uma crônica posterior como informação da época.

## Critérios de aceite

- [ ] Zero resíduos de recursos sem origem e destino.
- [ ] O observador consegue distinguir preço, motivos privados e crença do irmão.
- [ ] Os prefixos privados coincidem antes da notícia. Todos os anos fecham saldos e direitos. O acesso posterior permite opiniões divergentes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Balanço global fecha escondendo erro individual.
- **Retomada** — Reconciliar contas por titular e evento. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P07

Cultura, instituições e mudança tecnológica · [Dependências e estado](#p07) · [Índice geral](#dag)

#### CUL-01

[Transmitir e contestar costumes](<docs/planning/prompts/CUL-01.md>) · [Voltar a P07](#p07) · Depende de [MEN-07](#men-07), [DIL-02](#dil-02)

<details>
<summary>Abrir o prompt de CUL-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# CUL-01 — Transmitir e contestar costumes

Execute apenas CUL-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — MEN-07, DIL-02
- **Branch** — `feat/cul-01-transmit-norms-through-observed-conduct`
- **Título do PR** — `feat(society): transmit norms through observed conduct`

## Objetivo

Transmitir e contestar costumes. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue práticas a grupos, cuidadores e exemplos observados. Modele adesão privada, conformidade pública, prestígio, medo de sanção e dissenso. Permita grupos com normas conflitantes.

Distinga aprovação íntima, sanção percebida, prestígio observado e conduta pública. A adesão visível pode cessar quando a sanção desaparece.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Repertório de normas com origem, alcance e adoção individual. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Jovem imita mestre.
- Morador cumpre costume por medo.
- Grupo isolado mantém outra prática.

## Critérios de aceite

- [ ] Mudança de grupo não reescreve o passado.
- [ ] Cada adoção identifica influência, coerção ou aprendizado próprio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Etiqueta cultural determina todas as escolhas.
- **Retomada** — Remover o atalho e medir a variação individual. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### CUL-02

[Formar, manter e dissolver relações domésticas](<docs/planning/prompts/CUL-02.md>) · [Voltar a P07](#p07) · Depende de [CUL-01](#cul-01), [VID-05](#vid-05), [LAR-05](#lar-05)

<details>
<summary>Abrir o prompt de CUL-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# CUL-02 — Formar, manter e dissolver relações domésticas

Execute apenas CUL-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — CUL-01, VID-05, LAR-05
- **Branch** — `feat/cul-02-evolve-household-ties-and-separation`
- **Título do PR** — `feat(society): evolve household ties and separation`

## Objetivo

Formar, manter e dissolver relações domésticas. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe afeto, convivência, acordo, parentesco e direito de ocupação. Modele compromisso, união, separação, cuidado compartilhado e retorno segundo disponibilidade e regras do cenário.

Conte uniões por vínculo. Coabitação, consentimento, endereço, separação e dever de cuidado podem ter intervalos de validade diferentes.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Transições domésticas e responsabilidades por dependente. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Recusa de coabitação.
- Separação com dívida comum.
- Mudança de residência após reconciliação.

## Critérios de aceite

- [ ] União exige condições declaradas e a saída mantém obrigações vigentes.
- [ ] O registro separa preferência individual, imposição e situação do domicílio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um sorteio de casal apaga vontade individual ou dependente.
- **Retomada** — Refazer a transição pelas partes. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### POD-01

[Representar autoridade, delegação e contestação](<docs/planning/prompts/POD-01.md>) · [Voltar a P07](#p07) · Depende de [CUL-01](#cul-01), [ECO-03](#eco-03)

<details>
<summary>Abrir o prompt de POD-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# POD-01 — Representar autoridade, delegação e contestação

Execute apenas POD-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — CUL-01, ECO-03
- **Branch** — `feat/pod-01-model-mandates-and-contested-authority`
- **Título do PR** — `feat(society): model mandates and contested authority`

## Objetivo

Representar autoridade, delegação e contestação. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Crie papéis, jurisdição, obrigações, representação, apoio e recursos para fazer cumprir decisões. Registre obediência, contestação e custo. Permita que uma ordem falhe.

Compare validade do mandato, recursos para execução, capacidade de recusar e consentimento livre. Uma ordem obedecida sob ameaça não demonstra legitimidade.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Registro de mandatos e verificações de autorização por ato. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ordem fora da jurisdição.
- Conselho dividido.
- Autoridade sem meios para executar.

## Critérios de aceite

- [ ] Todo efeito coercitivo tem autor, meios e alcance.
- [ ] Comando e cumprimento são eventos separados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Cargo concede poder ilimitado ou dispensa ações.
- **Retomada** — Exigir capacidade observável e checar o mandato. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### POD-02

[Simular sucessão, perda de poder e transformação institucional](<docs/planning/prompts/POD-02.md>) · [Voltar a P07](#p07) · Depende de [POD-01](#pod-01), [ECO-08](#eco-08), [CUL-02](#cul-02)

<details>
<summary>Abrir o prompt de POD-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# POD-02 — Simular sucessão, perda de poder e transformação institucional

Execute apenas POD-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — POD-01, ECO-08, CUL-02
- **Branch** — `feat/pod-02-resolve-leadership-succession-and-collapse`
- **Título do PR** — `feat(society): resolve leadership succession and collapse`

## Objetivo

Simular sucessão, perda de poder e transformação institucional. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele designação, herança de funções, eleição, apoio, vazio de autoridade e mudança de norma. Permita interpretação posterior como dinastia, conselho ou outro arranjo sem consultar o SOM.

Aplique a regra da vacância no instante correto. Duas pretensões podem resultar em impasse. Só classifique a forma de governo depois de observar como o poder mudou.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Cenário de sucessão contestada e registro das regras aplicadas. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Sucessor recusado.
- Seis transmissões familiares.
- Conselho retira o direito hereditário.

## Critérios de aceite

- [ ] Toda mudança indica quem reconheceu, contestou e executou a decisão.
- [ ] Remover qualquer nome de regime preserva o resultado.

## Bloqueios e retomada

- **Sinal de bloqueio** — O rótulo monarquia muda probabilidades.
- **Retomada** — Substituir por relações de poder verificáveis. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### POD-03

[Cobrar impostos e financiar bens comuns](<docs/planning/prompts/POD-03.md>) · [Voltar a P07](#p07) · Depende de [POD-01](#pod-01), [ECO-06](#eco-06)

<details>
<summary>Abrir o prompt de POD-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# POD-03 — Cobrar impostos e financiar bens comuns

Execute apenas POD-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — POD-01, ECO-06
- **Branch** — `feat/pod-03-account-for-dues-and-common-goods`
- **Título do PR** — `feat(economy): account for dues and common goods`

## Objetivo

Cobrar impostos e financiar bens comuns. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R10, R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Associe contribuinte, base de cálculo, cobrador e caixa público. Permita atraso, contestação, desvio registrado e gasto coletivo com benefício desigual. Inclua prestação de contas local.

Separe base de cálculo, cobrança, contestação, recebimento e despesa. Dez unidades devidas e seis recebidas deixam quatro em aberto.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Razão pública conciliada com o caixa das famílias e um serviço compartilhado. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Família isenta.
- Cobrança sem autoridade.
- Obra interrompida por falta de recursos.

## Critérios de aceite

- [ ] Receita pública fecha com pagamentos privados e pendências.
- [ ] Gasto exige recurso e o serviço consome tempo ou insumos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Receita duplicada ou benefício instantâneo sem execução.
- **Retomada** — Auditar cada lançamento e o calendário da obra. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### TEC-01

[Permitir invenção e adoção de técnicas](<docs/planning/prompts/TEC-01.md>) · [Voltar a P07](#p07) · Depende de [MEN-07](#men-07), [ECO-02](#eco-02)

<details>
<summary>Abrir o prompt de TEC-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEC-01 — Permitir invenção e adoção de técnicas

Execute apenas TEC-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — MEN-07, ECO-02
- **Branch** — `feat/tec-01-diffuse-production-techniques-through-learning`
- **Título do PR** — `feat(society): diffuse production techniques through learning`

## Objetivo

Permitir invenção e adoção de técnicas. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Declare técnicas possíveis, pré-requisitos, custo de aprender e vantagem local. Separe descoberta, conhecimento, acesso ao equipamento e uso. Permita melhoria, recusa e esquecimento.

Registre conhecimento, pré-requisitos, materiais e prática. Descoberta, transmissão e adoção são eventos separados. Detecte dependências circulares sem técnica inicial acessível.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Versões de receitas e trilha de adoção de uma técnica de moagem. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Técnica conhecida sem equipamento.
- Aprendiz inventa alternativa.
- Conhecimento se perde com a partida do mestre.

## Critérios de aceite

- [ ] Disponibilidade não força adoção.
- [ ] Mudança de produtividade deriva de execução documentada e paga seu custo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Aprendizado coletivo automático ou material criado do nada.
- **Retomada** — Isolar difusão e balanço da receita. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### TEC-02

[Medir efeitos indiretos da inovação](<docs/planning/prompts/TEC-02.md>) · [Voltar a P07](#p07) · Depende de [TEC-01](#tec-01), [POD-03](#pod-03), [ECO-07](#eco-07)

<details>
<summary>Abrir o prompt de TEC-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# TEC-02 — Medir efeitos indiretos da inovação

Execute apenas TEC-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — TEC-01, POD-03, ECO-07
- **Branch** — `test/tec-02-trace-invention-effects-through-households`
- **Título do PR** — `test(society): trace invention effects through households`

## Objetivo

Medir efeitos indiretos da inovação. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare o uso de um moinho familiar e compartilhado, alterando um único fator em cada par. Siga emprego, tempo livre, preços e poder de negociação até o primeiro efeito indireto.

Mantenha a regra de partilha dentro do par. Reduzir de 20 para 10 horas o trabalho de um lote pode deslocar renda para o proprietário sem aumentar o lazer dos empregados.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Matriz de cenários e auditoria de trabalho deslocado ou liberado. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Sem interessados na técnica.
- Proprietário retém o ganho.
- Trabalhadores mudam de profissão.

## Critérios de aceite

- [ ] Os relatórios distinguem disponibilidade, uso e impacto observado.
- [ ] Queda de preço ou concentração de renda são hipóteses, nunca roteiros obrigatórios.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duas condições iniciais variam juntas.
- **Retomada** — Separar os ensaios e identificar o primeiro desvio. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P08

Vila observável e comparação dos 50 anos · [Dependências e estado](#p08) · [Índice geral](#dag)

#### VIL-01

[Fundar uma população por parâmetros explícitos](<docs/planning/prompts/VIL-01.md>) · [Voltar a P08](#p08) · Depende de [LAR-07](#lar-07), [VID-07](#vid-07)

<details>
<summary>Abrir o prompt de VIL-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-01 — Fundar uma população por parâmetros explícitos

Execute apenas VIL-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — LAR-07, VID-07
- **Branch** — `feat/vil-01-generate-consistent-founding-populations`
- **Título do PR** — `feat(village): generate consistent founding populations`

## Objetivo

Fundar uma população por parâmetros explícitos. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Gere pessoas, famílias, moradias, idades, ocupações e recursos a partir de parâmetros validados. Produza configurações de 100 e 300 habitantes iniciais. A população seguinte decorre de eventos.

Gere fundações independentes e preserve todos os descendentes de uma mesma condição inicial no mesmo bloco de avaliação. Registre pico e pessoa-dias efetivos.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Dois manifestos de fundação reproduzíveis e verificador de referências. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- 100 pessoas.
- 300 pessoas com nomes repetidos.
- Restrições incompatíveis de parentesco.

## Critérios de aceite

- [ ] A fundação fecha moradias, vínculos e contagens com a semente.
- [ ] Cenário inviável fornece motivo sem ajustar números em silêncio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Laço órfão ou truncamento para oito.
- **Retomada** — Separar o elenco de encontro da população. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VIL-02

[Indexar relações e compromissos ativos](<docs/planning/prompts/VIL-02.md>) · [Voltar a P08](#p08) · Depende de [VIL-01](#vil-01), [PSI-01](#psi-01)

<details>
<summary>Abrir o prompt de VIL-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-02 — Indexar relações e compromissos ativos

Execute apenas VIL-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-01, PSI-01
- **Branch** — `perf/vil-02-index-active-contacts-and-scheduled-work`
- **Título do PR** — `perf(village): index active contacts and scheduled work`

## Objetivo

Indexar relações e compromissos ativos. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R01, R04, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Evite materializar relações entre todos os pares. Use índices por local, família, notícia e vencimento. Preserve os habitantes isolados e compare com uma busca integral em conjuntos pequenos.

Compare listas canônicas indexadas e varredura integral em dia tranquilo, feira, contatos densos e cancelamentos. Confira alternativas descartadas e pesos antes da escolha.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Índices reconstruíveis e evidência de paridade com referência simples. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Morador sem contatos.
- Feira com dezenas de presentes.
- Contato recuperado após vinte anos.

## Critérios de aceite

- [ ] Mesmas decisões, empates e hashes da busca de referência.
- [ ] O índice mede custo por contato relevante e inclui prazos fora da vizinhança.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um contato distante desaparece ou o índice muda empates.
- **Retomada** — Retornar à busca simples até isolar a diferença. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VIL-03

[Medir o piloto de um ano e congelar orçamento](<docs/planning/prompts/VIL-03.md>) · [Voltar a P08](#p08) · Depende de [VIL-02](#vil-02), [BASE-03](#base-03), [ECO-05](#eco-05)

<details>
<summary>Abrir o prompt de VIL-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-03 — Medir o piloto de um ano e congelar orçamento

Execute apenas VIL-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-02, BASE-03, ECO-05
- **Branch** — `perf/vil-03-profile-a-year-of-autonomous-households`
- **Título do PR** — `perf(village): profile a year of autonomous households`

## Objetivo

Medir o piloto de um ano e congelar orçamento. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R05, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Execute cenários de baixa e alta atividade. Decomponha custo de calendário, percepção, decisão, memória, arquivo, retomada e navegador. Fixe metas e ambiente antes da validação de 50 anos.

Meça 100, 200 e 300 moradores iniciais em baixa e alta atividade. Alterne as variantes, registre tempos frios e quentes, custo de cada mecanismo, tamanho do arquivo, estado inicial e exposição efetiva. Compare com os perfis de R16 e guarde o motivo de cada corte.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Relatório do piloto com distribuição, metas versionadas e conjunto reservado. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- 100 e 300 habitantes.
- Dia de crise.
- Ramo restaurado no sexto mês.
- Tentar ajustar a meta com os resultados confirmatórios ou projetar 50 anos a partir de uma cena de oito pessoas.

## Critérios de aceite

- [ ] Medições discriminam custo real por ano e por evento com e sem diagnóstico.
- [ ] Orçamento para tempo, memória, disco e retomada registrado antes da reserva.
- [ ] Perfis registrados antes de abrir a reserva, com picos, falhas e limites publicados. O piloto não entra no teste confirmatório.

## Bloqueios e retomada

- **Sinal de bloqueio** — Amostra mistura aquecimento, renderização e motor.
- **Retomada** — Separar etapas, reter resultados antigos e repetir. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### OBSERV-01

[Criar e acompanhar uma vila no navegador](<docs/planning/prompts/OBSERV-01.md>) · [Voltar a P08](#p08) · Depende de [VIL-01](#vil-01), [ARQ-04](#arq-04)

<details>
<summary>Abrir o prompt de OBSERV-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# OBSERV-01 — Criar e acompanhar uma vila no navegador

Execute apenas OBSERV-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-01, ARQ-04
- **Branch** — `feat/observ-01-control-village-campaigns-without-model-access`
- **Título do PR** — `feat(web): control village campaigns without model access`

## Objetivo

Criar e acompanhar uma vila no navegador. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ofereça configuração manual, semente, avanço por data, pausa, cancelamento e retomada. Exponha progresso, última data confirmada e problemas de validação. A execução longa deve permitir interação.

Exiba o último instante confirmado durante processamento e recuperação. Pausar a atualização visual deve preservar o tempo simulado e permitir navegação por teclado.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Página de vila local com protocolo assíncrono, sem substituir o playground atual. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Iniciar sem chave.
- Pausar durante lote.
- Reabrir com outra modalidade ativa.

## Critérios de aceite

- [ ] O progresso corresponde ao último estado consolidado.
- [ ] Operação cancelada deixa campanha recuperável e os controles funcionam por teclado.

## Bloqueios e retomada

- **Sinal de bloqueio** — Interface apresenta data além do estado salvo.
- **Retomada** — Exigir confirmação do executor antes de publicar. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### OBSERV-02

[Explorar a vida de um morador e de seus bens](<docs/planning/prompts/OBSERV-02.md>) · [Voltar a P08](#p08) · Depende de [OBSERV-01](#observ-01), [DIL-03](#dil-03), [ECO-07](#eco-07)

<details>
<summary>Abrir o prompt de OBSERV-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# OBSERV-02 — Explorar a vida de um morador e de seus bens

Execute apenas OBSERV-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — OBSERV-01, DIL-03, ECO-07
- **Branch** — `feat/observ-02-inspect-personal-histories-and-property-chains`
- **Título do PR** — `feat(web): inspect personal histories and property chains`

## Objetivo

Explorar a vida de um morador e de seus bens. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R02, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue decisões, lembranças, expectativas, transferências e efeitos por uma linha do tempo navegável. Diferencie versão pessoal, fato consolidado e hipótese. Permita voltar ao último ponto de concordância de dois ramos.

Ao abrir um fato do arquivo, mostre quem podia sabê-lo naquele instante. Uma lembrança corrigida hoje não autoriza a frase de ontem.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Inspetor de trajetória, busca por identidade estável e leitura paginada. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Filtrar notícia falsa.
- Seguir herança até a origem.
- Abrir o inspetor enquanto corre um ano.

## Critérios de aceite

- [ ] Uma venda revela causa, autor e destinatário conforme o modo de leitura.
- [ ] Ativar diagnóstico deixa sorteios e estado idênticos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Informação do arquivo contamina perspectiva privada.
- **Retomada** — Separar consultas e verificar reações na simulação. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### OBSERV-03

[Comparar indicadores coletivos com histórias individuais](<docs/planning/prompts/OBSERV-03.md>) · [Voltar a P08](#p08) · Depende de [OBSERV-01](#observ-01), [VIL-03](#vil-03)

<details>
<summary>Abrir o prompt de OBSERV-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# OBSERV-03 — Comparar indicadores coletivos com histórias individuais

Execute apenas OBSERV-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — OBSERV-01, VIL-03
- **Branch** — `feat/observ-03-compare-village-distributions-and-timelines`
- **Título do PR** — `feat(web): compare village distributions and timelines`

## Objetivo

Comparar indicadores coletivos com histórias individuais. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mostre população, renda, riqueza, preços, trabalho, lazer e moradia com denominadores, lacunas e filtros temporais. Permita investigar famílias participantes de um agregado. Exporte um resumo sem dados privados.

Exiba população em risco, unidade, censura e intervalo de incerteza. Ofereça a tabela acessível e a cadeia de causas de um caso selecionado.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Painel de comparação acessível e exportação versionada de séries. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mercado sem vendas.
- Duas vilas com tamanhos distintos.
- Filtro de ano sem registros.

## Critérios de aceite

- [ ] Ausência de dado é distinta de zero.
- [ ] Uma seleção reproduz o total pelos lançamentos e a alternativa textual contém as mesmas medidas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Gráfico esconde denominador ou exporta pensamentos.
- **Retomada** — Bloquear o campo e revisar a projeção. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VIL-04

[Integrar crescimento, migração e ciclos coletivos](<docs/planning/prompts/VIL-04.md>) · [Voltar a P08](#p08) · Depende de [VIL-03](#vil-03), [ECO-09](#eco-09), [POD-02](#pod-02), [TEC-02](#tec-02)

<details>
<summary>Abrir o prompt de VIL-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-04 — Integrar crescimento, migração e ciclos coletivos

Execute apenas VIL-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-03, ECO-09, POD-02, TEC-02
- **Branch** — `feat/vil-04-integrate-migration-and-generational-change`
- **Título do PR** — `feat(village): integrate migration and generational change`

## Objetivo

Integrar crescimento, migração e ciclos coletivos. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R09, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Resolva entrada, saída, visitas longas e retorno entre vila e exterior delimitado. Integre sucessão, reprodução, emprego, inovação e vida familiar. Use fluxos explícitos para o exterior inicial.

Reconcilie entradas e saídas brutas mesmo quando o saldo for zero. Uma extinção natural e um encerramento por limite de recursos são resultados distintos.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Cenário completo de dez anos com domicílios e balanços anuais. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Família inteira muda de lugar.
- Saída de pessoa endividada.
- Vila perde todos os moradores.

## Critérios de aceite

- [ ] Nascimentos, óbitos, entradas e saídas explicam cada variação populacional.
- [ ] Direitos e dívidas sobrevivem à mudança e o vazio tem desfecho definido.

## Bloqueios e retomada

- **Sinal de bloqueio** — Migração gera uma segunda pessoa ou apaga obrigações.
- **Retomada** — Conferir livro de fronteira e identidade global. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VIL-05

[Validar cinquenta anos nos dois tamanhos de vila](<docs/planning/prompts/VIL-05.md>) · [Voltar a P08](#p08) · Depende de [VIL-04](#vil-04), [OBSERV-02](#observ-02), [OBSERV-03](#observ-03)

<details>
<summary>Abrir o prompt de VIL-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-05 — Validar cinquenta anos nos dois tamanhos de vila

Execute apenas VIL-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-04, OBSERV-02, OBSERV-03
- **Branch** — `test/vil-05-validate-fifty-years-at-both-population-bounds`
- **Título do PR** — `test(village): validate fifty years at both population bounds`

## Objetivo

Validar cinquenta anos nos dois tamanhos de vila. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R04, R05, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique o protocolo congelado a cenários iniciais de 100 e 300 habitantes. Compare continuidade, pontos de restauração, diagnóstico e o custo da primeira e última década. Identifique saídas naturais e cortes técnicos.

Cruze 100 e 300 iniciais com gravação, retomada, diagnóstico frequente, ausência do leitor e falha de um leitor falso. Separe mudanças demográficas espontâneas de cortes de capacidade. O adaptador de NAR-07 entra somente na revalidação posterior.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Matriz de desempenho e invariantes com recibos de execução e reprodução. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Retomar nos anos 10 e 49.
- Campanha sem narrativa.
- Expansão além da população inicial.
- Abrir o inspetor no fim de uma década, desligá-lo e comparar a agenda do primeiro ano seguinte.

## Critérios de aceite

- [ ] As execuções de referência chegam ao ano 50 com balanços fechados e hashes reproduzidos.
- [ ] Recursos cabem nas metas publicadas e restrições demográficas são relatadas.
- [ ] Ambos os tamanhos completam 50 anos no orçamento congelado, com zero divergência entre condições de leitura e todas as interrupções incluídas no relatório.

## Bloqueios e retomada

- **Sinal de bloqueio** — Queda, corte tratado como conclusão ou meta excedida.
- **Retomada** — Localizar primeiro ano problemático e repetir após correção. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VIL-06

[Comparar vilas gêmeas com e sem inovação](<docs/planning/prompts/VIL-06.md>) · [Voltar a P08](#p08) · Depende de [VIL-05](#vil-05), [BASE-04](#base-04)

<details>
<summary>Abrir o prompt de VIL-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-06 — Comparar vilas gêmeas com e sem inovação

Execute apenas VIL-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-05, BASE-04
- **Branch** — `test/vil-06-compare-paired-mill-adoption-scenarios`
- **Título do PR** — `test(village): compare paired mill adoption scenarios`

## Objetivo

Comparar vilas gêmeas com e sem inovação. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R10, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Copie o mesmo início. No ano 10 disponibilize somente a um ramo uma nova técnica de moagem. Use sementes pareadas e choques externos equivalentes. Analise adoção, preços, horas, moradia e concentração patrimonial.

Aplique E2. Para cada fundação, use um par com controle privado do moinho e outro com controle comum. Varie só a oferta da técnica dentro do par. Meça lazer semanal dos lares trabalhadores nos anos 11 a 15 e acompanhe composição e distribuição até o ano 50.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Relatório do moinho, pares reproduzíveis, distribuição dos efeitos e três trajetórias contrastantes. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Controle sem inovação.
- Técnica recusada.
- Repetição com moinho comunitário.
- Comparar apenas quem adotou com quem recusou, descartar vilas sem vendas ou romper o prefixo de um par antes da oferta.

## Critérios de aceite

- [ ] Antes da intervenção não há divergência causal.
- [ ] Cada conclusão separa acesso, adoção e impacto com incerteza e admite resultado nulo.
- [ ] A comparação principal é por oferta. O prefixo coincide dentro de cada par. Há incerteza por grupo e contraste entre regimes, com efeito nulo ou inconclusivo publicável.

## Bloqueios e retomada

- **Sinal de bloqueio** — Choques externos divergentes ou efeito roteirizado.
- **Retomada** — Restabelecer controle e repetir a comparação independente. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### VIL-07

[Decidir a primeira entrega da vila](<docs/planning/prompts/VIL-07.md>) · [Voltar a P08](#p08) · Depende de [VIL-06](#vil-06)

<details>
<summary>Abrir o prompt de VIL-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# VIL-07 — Decidir a primeira entrega da vila

Execute apenas VIL-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P08 · Vila observável e comparação dos 50 anos
- **Dependências diretas** — VIL-06
- **Branch** — `docs/vil-07-assess-the-first-village-milestone`
- **Título do PR** — `docs(village): assess the first village milestone`

## Objetivo

Decidir a primeira entrega da vila. Operar uma vila sem chave, inspecionar causas e demonstrar a faixa de 100 a 300 habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Leia docs/planning/research-findings.md e as seções R12, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reúna evidências do mês, da década e dos 50 anos. Escolha histórias sem conhecer o ramo, peça avaliação de causalidade sem prosa e mostre as falhas. Delimite o que está demonstrado para o uso seguinte.

Anexe o perfil testado, condições em que o motor deve parar, cenários sem efeito, custos e incerteza. Separe aceitação da vila detalhada de uso de narrador, validade histórica, desempenho agregado e viabilidade do retorno.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Parecer da vila em docs/evaluation/ com escopo aprovado, pendências e instruções de reprodução. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- História sem explicação suficiente.
- Análise humana ausente.
- Revisão de um ano crítico no navegador.
- Declarar naturalidade sem leitores ou rejeitar a vila somente por inexistir integração de narrativa.

## Critérios de aceite

- [ ] O parecer distingue execução, plausibilidade e avaliação pendente.
- [ ] A passagem à expansão exige invariantes aprovadas, orçamento atendido e classificação das ressalvas, com cada alegação de credibilidade limitada à evidência obtida.
- [ ] O parecer delimita versão, população inicial, horizonte, grupos e evidência de cada alegação. A entrega independe de NAR-07 e de RET-00.

## Bloqueios e retomada

- **Sinal de bloqueio** — Evidência humana ausente impede alegar credibilidade percebida.
- **Retomada** — Registrar a lacuna e concluir apenas o que os dados sustentam. Repita o caso afetado e anexe a evidência.

## Cuidados

A observação não avança a agenda. Separe dados do inspetor e dados que o personagem conhece.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P09

Interpretação e narrativa sob demanda · [Dependências e estado](#p09) · [Índice geral](#dag)

#### NAR-01

[Selecionar evidência por época e observador](<docs/planning/prompts/NAR-01.md>) · [Voltar a P09](#p09) · Depende de [OBSERV-02](#observ-02), [POD-02](#pod-02)

<details>
<summary>Abrir o prompt de NAR-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-01 — Selecionar evidência por época e observador

Execute apenas NAR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — OBSERV-02, POD-02
- **Branch** — `feat/nar-01-project-evidence-for-a-chosen-viewpoint`
- **Título do PR** — `feat(narrative): project evidence for a chosen viewpoint`

## Objetivo

Selecionar evidência por época e observador. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R02, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina narrador histórico, biografia individual e fala no instante do fato. Filtre causa, intenção, lembrança e segredo antes de montar qualquer pedido. Permita escolher a data de corte.

Compare três projeções da venda no ano 32. Arquivista, testemunha e vizinha recebem evidências distintas. A descoberta no ano 33 não pode vazar para nenhuma fala anterior.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Contrato de leitura somente, com referências aos fatos permitidos. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Irmão desconhece a dívida.
- Pessoa descobre anos depois.
- Observador sem acesso ao conselho.

## Critérios de aceite

- [ ] Cada campo tem fonte e horizonte permitido.
- [ ] O mesmo instante entrega evidência diferente conforme perspectiva sem inferir lacunas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um segredo pode ser deduzido de campos ocultos pelo nome ou contagem.
- **Retomada** — Reduzir a saída e testar o caso espelho. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### NAR-02

[Classificar fenômenos com o Decision 2](<docs/planning/prompts/NAR-02.md>) · [Voltar a P09](#p09) · Depende de [NAR-01](#nar-01)

<details>
<summary>Abrir o prompt de NAR-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-02 — Classificar fenômenos com o Decision 2

Execute apenas NAR-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-01
- **Branch** — `feat/nar-02-classify-social-patterns-for-presentation-only`
- **Título do PR** — `feat(ai): classify social patterns for presentation only`

## Objetivo

Classificar fenômenos com o Decision 2. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Prepare perguntas fechadas sobre sucessão, legitimidade, trabalho, rito e relações. Valide rótulo, distribuição e insuficiência de evidência. Mantenha papéis genéricos no código e identificadores de modelo na configuração.

Prefira descrever sucessão, veto, revogação e tributo antes de sugerir rótulos como monarquia. Compare regra local e classificação sob demanda. Valide o esquema da porta efetivamente usada com gravações. Distingua chance de resposta afirmativa, opção vencedora e concentração de escore.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Classificador systemOne no servidor, rubrica e exemplos de classes concorrentes. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Conselho limita herança.
- Regime desconhecido.
- Resposta incompleta ou com probabilidade inválida.
- Ler confiança de 0,92 na resposta negativa como 92% de chance de ocorrência, omitir uma recusa parcial ou inventar uma classe.

## Critérios de aceite

- [ ] O classificador devolve rótulo justificado por referências ou abstenção.
- [ ] Nenhum resultado altera direitos, atos, sorteios ou parâmetros culturais.
- [ ] Para p afirmativo de 0,08 a leitura negativa continua explícita. Recusas e ambiguidades permitem abstenção sem fato novo nem chamada durante o avanço.

## Bloqueios e retomada

- **Sinal de bloqueio** — Classe vira causa ou a confiança é usada como probabilidade histórica.
- **Retomada** — Rejeitar a escrita e isolar o adaptador. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### NAR-03

[Reutilizar interpretações compatíveis](<docs/planning/prompts/NAR-03.md>) · [Voltar a P09](#p09) · Depende de [NAR-02](#nar-02), [ARQ-04](#arq-04)

<details>
<summary>Abrir o prompt de NAR-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-03 — Reutilizar interpretações compatíveis

Execute apenas NAR-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-02, ARQ-04
- **Branch** — `feat/nar-03-cache-interpretations-by-evidence-and-viewpoint`
- **Título do PR** — `feat(server): cache interpretations by evidence and viewpoint`

## Objetivo

Reutilizar interpretações compatíveis. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique ramo, versão da projeção, conjunto de fatos, período, perspectiva, pergunta, modelo e revisão. Preserve resultados antigos separadamente. Evite chamadas repetidas para o mesmo pedido.

Inclua campanha, ramo, intervalo, corte de conhecimento, revisão, digest da projeção, origem, autorização, perspectiva, idioma e versões de interpretação na chave. Reautorize no acesso. Uma resposta indisponível mantém a ficha local.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Cache local de interpretações com origem e invalidação explícita. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Segunda leitura idêntica.
- Mesmos fatos sob testemunha diferente.
- Mudança de pergunta no mesmo ano.
- Alterar um campo por vez e reaproveitar a interpretação do arquivista para uma testemunha ou para o ano anterior.

## Critérios de aceite

- [ ] Acerto compatível não chama a porta nem duplica custo.
- [ ] Trocar qualquer fronteira relevante evita reaproveitamento indevido.
- [ ] Zero acertos indevidos nos controles negativos e nenhum campo privado exposto. A chave idêntica autorizada reutiliza a interpretação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resultado de outro ramo ou futuro reaparece.
- **Retomada** — Isolar a chave, invalidar o índice afetado e auditar vazamento. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### NAR-04

[Transformar atos e pensamentos em diálogos](<docs/planning/prompts/NAR-04.md>) · [Voltar a P09](#p09) · Depende de [NAR-03](#nar-03)

<details>
<summary>Abrir o prompt de NAR-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-04 — Transformar atos e pensamentos em diálogos

Execute apenas NAR-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-03
- **Branch** — `feat/nar-04-render-grounded-dialogue-from-recorded-acts`
- **Título do PR** — `feat(ai): render grounded dialogue from recorded acts`

## Objetivo

Transformar atos e pensamentos em diálogos. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Dê ao modelo de texto apenas a projeção permitida, a leitura disponível e a voz. Preserve gesto registrado, mentira deliberada, incerteza, quantidade e prazo. Disponibilize fala pronta quando falhar.

Vincule cada afirmação verificável ao ato ou à crença autorizada. Uma fala de quem ouviu um rumor conserva a incerteza e a fonte acessível.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Formato de encenação e validador de consistência com a versão dita. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mentira registrada de propósito.
- Troca de 100 moedas por 10.
- Silêncio que o modelo tenta preencher.

## Critérios de aceite

- [ ] A fala respeita o sentido do ato e pode reproduzir uma crença errada.
- [ ] Falha preserva o fato e usa saída previsível sem inventar consequência.

## Bloqueios e retomada

- **Sinal de bloqueio** — Texto cria promessa ou revela informação exclusiva.
- **Retomada** — Descartar a encenação e apresentar leitura segura. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### NAR-05

[Gerar crônicas e biografias com procedência](<docs/planning/prompts/NAR-05.md>) · [Voltar a P09](#p09) · Depende de [NAR-03](#nar-03), [VIL-04](#vil-04)

<details>
<summary>Abrir o prompt de NAR-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-05 — Gerar crônicas e biografias com procedência

Execute apenas NAR-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-03, VIL-04
- **Branch** — `feat/nar-05-compose-sourced-chronicles-and-biographies`
- **Título do PR** — `feat(narrative): compose sourced chronicles and biographies`

## Objetivo

Gerar crônicas e biografias com procedência. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Selecione episódios por época, personagem e vínculos causais. Resuma trechos longos em ordem. Mantenha versões incompatíveis atribuídas, intervenções do observador identificadas e períodos desconhecidos visíveis.

Permita ao leitor alternar biografia escrita depois e reencenação da época. Datas de corte e fontes precisam sobreviver à troca de narrador.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Gerador de capítulos com índice de eventos e representação sem modelo. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Biografia de duas gerações.
- Relatos contraditórios.
- Registro incompleto após mudança de foco.

## Critérios de aceite

- [ ] Qualquer alegação verificável leva ao registro ou fica marcada como hipótese.
- [ ] Reordenar a leitura dos capítulos não muda a campanha.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resumo transforma hipótese em fato.
- **Retomada** — Voltar aos episódios e publicar apenas o trecho respaldado. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### NAR-06

[Oferecer leitura sob demanda com custo visível](<docs/planning/prompts/NAR-06.md>) · [Voltar a P09](#p09) · Depende de [NAR-04](#nar-04), [NAR-05](#nar-05)

<details>
<summary>Abrir o prompt de NAR-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-06 — Oferecer leitura sob demanda com custo visível

Execute apenas NAR-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-04, NAR-05
- **Branch** — `feat/nar-06-request-and-inspect-optional-narratives`
- **Título do PR** — `feat(web): request and inspect optional narratives`

## Objetivo

Oferecer leitura sob demanda com custo visível. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Exponha período, observador, prévia do conteúdo permitido, custo conhecido e limite de gasto. Preserve a operação local sem chave. Registre recusas e interrupções sem exibir segredos.

Ofereça a ficha local também em recusa, resposta incompleta e indisponibilidade. Apresente o custo da leitura ao solicitante e mantenha os controles de tempo separados.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Leitor, cancelamento, exportação e rotas locais validadas. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ler sem chave.
- Cancelar geração já faturada.
- Modelo recusa ou demora.

## Critérios de aceite

- [ ] A campanha continua com todos os provedores indisponíveis.
- [ ] Custo ausente aparece como desconhecido e cada cobrança conhecida conta uma vez.

## Bloqueios e retomada

- **Sinal de bloqueio** — Chave, texto privado ou autorização aparece em log ou navegador.
- **Retomada** — Suspender a rota e revisar projeções e registros. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### NAR-07

[Provar que a história independe da narração](<docs/planning/prompts/NAR-07.md>) · [Voltar a P09](#p09) · Depende de [NAR-06](#nar-06), [VIL-05](#vil-05)

<details>
<summary>Abrir o prompt de NAR-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# NAR-07 — Provar que a história independe da narração

Execute apenas NAR-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-06, VIL-05
- **Branch** — `test/nar-07-prove-story-requests-preserve-world-history`
- **Título do PR** — `test(narrative): prove story requests preserve world history`

## Objetivo

Provar que a história independe da narração. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare campanhas idênticas com nenhuma leitura, leitura frequente, erro e troca de modelo falso. Revise cegamente as falas NPC separadas das entradas humanas e a coerência de relatos contraditórios.

Repita BASE-05 e VIL-05 com leitor desligado, resposta parcial, recusa, atraso, cache quente, texto hostil, troca de narrador e exportação. Compare em cada marco agenda, decisões, saldos, direitos e próxima chave. Meça compreensão em leitura cega independente.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Matriz de não interferência e rubrica de leitura humana em docs/evaluation/. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Modelo devolve instrução indevida.
- Repetir em dois ramos.
- Classificar após o fim da campanha.
- Deixar uma recusa consumir o próximo sorteio ou reconhecer uma frase convincente como prova de um fato.

## Critérios de aceite

- [ ] Mesmos hashes, agendas e próximos sorteios em todos os modos.
- [ ] Zero divulgação indevida nos controles e resultado humano separado de validação automática.
- [ ] Os modos preservam hashes, agendas e próximos sorteios. A avaliação humana informa fidelidade e naturalidade separadas da aceitação técnica.

## Bloqueios e retomada

- **Sinal de bloqueio** — Diferença no mundo ou vazamento.
- **Retomada** — Desativar narrativa afetada e comparar primeiro evento divergente. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P10

Pesquisa, história e calibração · [Dependências e estado](#p10) · [Índice geral](#dag)

#### PES-01

[Revisar a pesquisa e mapear mudanças no plano](<docs/planning/prompts/PES-01.md>) · [Voltar a P10](#p10) · Sem pré-requisitos no grafo

<details>
<summary>Abrir o prompt de PES-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PES-01 — Revisar a pesquisa e mapear mudanças no plano

Execute apenas PES-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — Nenhuma
- **Branch** — `docs/pes-01-map-independent-findings-to-roadmap-tasks`
- **Título do PR** — `docs(research): map independent findings to roadmap tasks`

## Objetivo

Revisar a pesquisa e mapear mudanças no plano. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R01, R02, R03, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

O relatório recebido e as decisões de planejamento já estão registrados. Faça a auditoria independente das referências que sustentam mudanças de alto custo. Compare docs/planning/deep-research.md com as alegações e os limites publicados. Registre versões, contradições, lacunas e propostas por ID.

Parta da síntese incorporada. Para cada decisão de alto custo, confira o trecho original, a versão, o direito de uso e a independência das referências. Mantenha separadas afirmações documentais, testes em miniatura, inferências, hipóteses e lacunas. Devolva as correções por tarefa e por sucessor.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Revisão datada da matriz de docs/planning/research-findings.md, com resultados de conferência, hipóteses refutáveis e eventuais correções de dependências. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Fórmula só descrita em wiki.
- Fonte contradiz relato de desenvolvedor.
- Tarefa afetada já tem consumidores.
- Usar o protótipo de 1997 como prova da implementação comercial ou a página de uma comunidade como fonte única da reconstrução.

## Critérios de aceite

- [ ] Cada recomendação tem origem, confiança, alternativa barata e teste que pode refutá-la.
- [ ] Mudanças sugeridas em dependências preservam DAG e decisões do maintainer.
- [ ] Cada proposta identifica a evidência delimitada, o rival mais simples, a condição de abandono e a ação se a fonte ficar indisponível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Mudança sustentada apenas por fonte não verificável.
- **Retomada** — Isolar a recomendação, explicitar a lacuna e manter a hipótese anterior como provisória. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### HIS-01

[Catalogar referências históricas utilizáveis](<docs/planning/prompts/HIS-01.md>) · [Voltar a P10](#p10) · Depende de [BASE-04](#base-04)

<details>
<summary>Abrir o prompt de HIS-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# HIS-01 — Catalogar referências históricas utilizáveis

Execute apenas HIS-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — BASE-04
- **Branch** — `docs/his-01-inventory-historical-series-and-limitations`
- **Título do PR** — `docs(history): inventory historical series and limitations`

## Objetivo

Catalogar referências históricas utilizáveis. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique séries demográficas, econômicas, políticas e de tempo de trabalho por sociedade e época. Registre origem, cobertura, incerteza, direitos de uso e termos de redistribuição. Identifique populações omitidas.

Comece por inventário, população e trabalho. Catalogue versões, unidade de observação, omissões e restrições de cada fonte. Só use exemplos sintéticos até confirmar o direito de uso.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Catálogo de variáveis, licenças, definições e lacunas sem copiar microdados pessoais. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Ano sem censo.
- Limite geográfico alterado.
- Série restrita ou sub-representada.

## Critérios de aceite

- [ ] Cada variável tem procedência, unidade, denominador e uso permitido.
- [ ] Dados inadequados são excluídos com justificativa e alternativa.

## Bloqueios e retomada

- **Sinal de bloqueio** — Não há base para redistribuir ou interpretar uma série.
- **Retomada** — Usar apontador documental ou referência permitida. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### HIS-02

[Harmonizar observações sem misturar sociedades](<docs/planning/prompts/HIS-02.md>) · [Voltar a P10](#p10) · Depende de [HIS-01](#his-01)

<details>
<summary>Abrir o prompt de HIS-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# HIS-02 — Harmonizar observações sem misturar sociedades

Execute apenas HIS-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-01
- **Branch** — `feat/his-02-harmonize-historical-indicators-and-masks`
- **Título do PR** — `feat(eval): harmonize historical indicators and masks`

## Objetivo

Harmonizar observações sem misturar sociedades. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina períodos, deflatores quando pertinentes, faixas etárias, trabalho informal e incerteza documental. Separe treinamento, validação e reserva por grupos de histórias, locais e tempo antes do ajuste.

Aplique uma máscara de observação a cada variável. Diferencie zero, lacuna, sub-registro, ausência estrutural e universo incompatível. Lacre blocos próprios para vila, poder e conflitos nacionais e planeta. Mantenha derivados e edições da mesma amostra no mesmo conjunto.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Conversores versionados e manifesto de partições com exemplos sintéticos. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Moedas não comparáveis.
- Dois nomes da mesma região.
- Valor ausente contra valor zero.
- Converter lacuna em zero ou deixar uma família de histórias atravessar calibração e reserva de outra escala.

## Critérios de aceite

- [ ] Cada transformação é reproduzível e conserva a origem.
- [ ] Histórias correlacionadas ficam na mesma partição e a reserva permanece fechada.
- [ ] Nenhuma família vaza entre partições. Origem, unidade, exposição, direito de uso, tipo de falta e motivo de exclusão são recuperáveis.

## Bloqueios e retomada

- **Sinal de bloqueio** — Vazamento entre lotes ou denominador incompatível.
- **Retomada** — Refazer partições antes de treinar. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### HIS-03

[Construir réplicas e controles históricos](<docs/planning/prompts/HIS-03.md>) · [Voltar a P10](#p10) · Depende de [HIS-02](#his-02), [VIL-04](#vil-04)

<details>
<summary>Abrir o prompt de HIS-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# HIS-03 — Construir réplicas e controles históricos

Execute apenas HIS-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-02, VIL-04
- **Branch** — `test/his-03-construct-paired-historical-benchmarks`
- **Título do PR** — `test(history): construct paired historical benchmarks`

## Objetivo

Construir réplicas e controles históricos. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare mecanismos de preços, estrutura familiar, saúde, trabalho, distribuição de riqueza e mobilidade em condições iniciais documentadas. Prepare controles simples, cenários sem mudança e limites físicos.

Aplique à simulação o mesmo recorte que gerou a estatística. Vínculos de trabalho formal, pessoas empregadas e horas de cuidado pedem observações distintas.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Conjunto de pares com ficha por período, hipótese e observável. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mesma riqueza com propriedade diferente.
- Choque ausente.
- Desigualdade com dados censurados.

## Critérios de aceite

- [ ] Cada indicador corresponde a definição observável e unidade comum.
- [ ] Intervenções e desfechos reservados não entram nas regras de geração.

## Bloqueios e retomada

- **Sinal de bloqueio** — Cenário exige reproduzir o próprio gabarito como entrada.
- **Retomada** — Separar condição inicial de consequência. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### HIS-04

[Calibrar parâmetros e medir sensibilidade](<docs/planning/prompts/HIS-04.md>) · [Voltar a P10](#p10) · Depende de [HIS-03](#his-03), [VIL-06](#vil-06)

<details>
<summary>Abrir o prompt de HIS-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# HIS-04 — Calibrar parâmetros e medir sensibilidade

Execute apenas HIS-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-03, VIL-06
- **Branch** — `feat/his-04-estimate-sensitivity-across-historical-ensembles`
- **Título do PR** — `feat(eval): estimate sensitivity across historical ensembles`

## Objetivo

Calibrar parâmetros e medir sensibilidade. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Priorize parâmetros por sensibilidade, teste interações e retire mecanismos isoladamente. Compare várias sementes e regiões. Registre conjuntos alternativos que explicam os mesmos dados e reserve hipóteses não identificáveis.

Compare controle constante e perda por distância à faixa documental. Conserve perfis indistinguíveis, teste sensibilidade dos pesos e documente a parcela do erro causada pela falta de cobertura.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Relatório de ajuste com intervalos, versões de parâmetros e comparação contra referência simples. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois parâmetros compensatórios.
- Resultado raro.
- Política que melhora renda e piora sobrevida simulada.

## Critérios de aceite

- [ ] Protocolo fixa métricas antes da avaliação externa e informa perdas por grupo.
- [ ] Perfis alternativos e custo ficam visíveis sem selecionar só o melhor caso.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ajuste consulta reserva ou disfarça erro num subgrupo.
- **Retomada** — Invalidar seleção e separar novo conjunto. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### HIS-05

[Validar plausibilidade fora da calibração](<docs/planning/prompts/HIS-05.md>) · [Voltar a P10](#p10) · Depende de [HIS-04](#his-04)

<details>
<summary>Abrir o prompt de HIS-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# HIS-05 — Validar plausibilidade fora da calibração

Execute apenas HIS-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P10 · Pesquisa, história e calibração
- **Dependências diretas** — HIS-04
- **Branch** — `test/his-05-evaluate-unseen-eras-and-societies`
- **Título do PR** — `test(history): evaluate unseen eras and societies`

## Objetivo

Validar plausibilidade fora da calibração. Distinguir explicações plausíveis de resultados ajustados ao próprio conjunto de exemplos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique o perfil congelado à reserva histórica. Compare distribuições, durações, taxas condicionais e dependência entre séries. Registre eventos plausíveis mas raros e exemplos em que a hipótese falha.

Compare previsões da vila após aplicar a máscara documental do conjunto municipal. Liste os mecanismos já implementados e os padrões que permanecem indistinguíveis. Conserve lacrados os blocos nacionais e mundiais.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Parecer por mecanismo, cobertura, limites de generalização e plano de reversão. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Período inédito.
- Sociedade com costume alternativo.
- Série curta com alta incerteza.
- Usar ajuste de jornadas ou renda municipal para validar coerção ou guerra ainda ausentes.

## Critérios de aceite

- [ ] Parecer informa desempenho e incerteza contra a referência sem exigir datas idênticas.
- [ ] Uma hipótese negativa ou inconclusiva não vira parâmetro promovido.
- [ ] Cada afirmação tem mecanismo implementado e reserva de vila correspondente. Os demais resultados ficam expressamente em aberto.

## Bloqueios e retomada

- **Sinal de bloqueio** — Reutilização da reserva para sustentar nova promoção após ajuste.
- **Retomada** — Classificar como desenvolvimento e obter reserva independente. Repita o caso afetado e anexe a evidência.

## Cuidados

Dados e artigos são evidência a avaliar. Separe observação histórica, aproximação, hipótese, ideia de jogo e escolha do produto.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P11

Aprendizado entre escalas · [Dependências e estado](#p11) · [Índice geral](#dag)

#### APR-01

[Extrair pares entre estado inicial e resultado municipal](<docs/planning/prompts/APR-01.md>) · [Voltar a P11](#p11) · Depende de [VIL-07](#vil-07), [HIS-05](#his-05), [RET-00](#ret-00)

<details>
<summary>Abrir o prompt de APR-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# APR-01 — Extrair pares entre estado inicial e resultado municipal

Execute apenas APR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — VIL-07, HIS-05, RET-00
- **Branch** — `feat/apr-01-derive-multiscale-learning-examples`
- **Título do PR** — `feat(eval): derive multiscale learning examples`

## Objetivo

Extrair pares entre estado inicial e resultado municipal. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina janelas, episódios completos e resumos com estoques, fluxos, redes, choques e direitos. Diferencie histórico direto e reconstruído. Separe famílias de sementes, incluindo ramificações e derivados.

Use os contratos de âncora e os exemplos negativos de RET-00 ao definir o que cada janela retém. Preserve origens, obrigações, identidades expostas e distribuição conjunta de recursos e vínculos. Treine transições somente sobre histórias diretas independentes. Separe retornos para diagnóstico.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Conjunto de aprendizado versionado e ficha de procedência por janela. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas cópias do mesmo ramo.
- Fim de período incompleto.
- História reconstruída marcada como direta.
- Misturar um ramo reconstruído ao treino direto, perder um prazo de fronteira ou colocar irmãos de ramo em treino e reserva.

## Critérios de aceite

- [ ] Cada exemplo aponta à execução que o originou.
- [ ] Nenhum derivado da reserva aparece em treino e os históricos reconstruídos são identificáveis.
- [ ] A origem de cada janela é demonstrável. Nenhum derivado cruza partições. Cada restrição ligada à janela é recuperável.

## Bloqueios e retomada

- **Sinal de bloqueio** — Origem ausente ou mistura com o próprio modelo.
- **Retomada** — Isolar o lote e refazer o manifesto. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### APR-02

[Montar uma referência matemática para transições agregadas](<docs/planning/prompts/APR-02.md>) · [Voltar a P11](#p11) · Depende de [APR-01](#apr-01)

<details>
<summary>Abrir o prompt de APR-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# APR-02 — Montar uma referência matemática para transições agregadas

Execute apenas APR-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-01
- **Branch** — `feat/apr-02-establish-constrained-aggregate-transitions`
- **Título do PR** — `feat(scales): establish constrained aggregate transitions`

## Objetivo

Montar uma referência matemática para transições agregadas. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare persistência, taxas por grupo e distribuições condicionais simples. Respeite população exposta, capacidade, saldos, dependência entre eventos e transições impossíveis. Defina incerteza fora do suporte.

Procure duas cidades que o resumo confunde. Na linha de ensino de R13 compare 1100 com 1010, tempo até adoção e classes por reflexão. Estime transições conjuntas admissíveis.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Modelo explícito interpretável e casos limite por janela. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- População zero.
- Taxa alta sem elegíveis.
- Migração simultânea à queda de produção.

## Critérios de aceite

- [ ] Contagens inteiras e balanços válidos em todos os casos controlados.
- [ ] A referência gera dispersão explicável em vários horizontes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Correção posterior mascara resultados impossíveis.
- **Retomada** — Restringir o suporte antes da amostragem. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### APR-03

[Comparar regras, tabelas e modelos aprendidos](<docs/planning/prompts/APR-03.md>) · [Voltar a P11](#p11) · Depende de [APR-02](#apr-02), [PES-01](#pes-01)

<details>
<summary>Abrir o prompt de APR-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# APR-03 — Comparar regras, tabelas e modelos aprendidos

Execute apenas APR-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-02, PES-01
- **Branch** — `test/apr-03-compare-analytical-and-learned-surrogates`
- **Título do PR** — `test(scales): compare analytical and learned surrogates`

## Objetivo

Comparar regras, tabelas e modelos aprendidos. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Selecione alternativas justificadas pela pesquisa. Compare erros conjuntos, caudas, custo, memória e deriva ao compor as transições.

Na parte prospectiva de E4 compare persistência, coortes, tabela com e sem rede, regressão e árvore. Um MLP local quantizado só entra com suporte e falha explicada das alternativas simples. Use o controle da cadeia de ensino de quatro pessoas e vários horizontes. O custo integrado será revisto em REG-06 e RET-07.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Experimento reprodutível, ficha do candidato e decisão por domínio. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mesmos dados para todos os candidatos.
- Choque raro na reserva.
- Queda de precisão ao repetir janelas.
- Promover uma previsão porque acertou a difusão final em 50 janelas apesar de errar a décima.

## Critérios de aceite

- [ ] O vencedor respeita restrições duras e orçamento medido.
- [ ] Relatório explica ganhos frente à referência ou recomenda conservá-la.
- [ ] A recomendação de candidato usa os critérios prospectivos de E4 fora do ajuste. Sem ganho demonstrado mantém-se o controle. A adoção regional espera o custo com retorno.

## Bloqueios e retomada

- **Sinal de bloqueio** — Promoção de candidato com dados insuficientes, custo excessivo ou sem ganho.
- **Retomada** — Documentar o resultado e conservar a referência simples, que também permite encerrar o estudo. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### APR-04

[Congelar e carregar uma política de transição](<docs/planning/prompts/APR-04.md>) · [Voltar a P11](#p11) · Depende de [APR-03](#apr-03)

<details>
<summary>Abrir o prompt de APR-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# APR-04 — Congelar e carregar uma política de transição

Execute apenas APR-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-03
- **Branch** — `feat/apr-04-load-deterministic-transition-profiles`
- **Título do PR** — `feat(scales): load deterministic transition profiles`

## Objetivo

Congelar e carregar uma política de transição. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina formato e assinatura de versão, domínio de validade, algoritmo de amostragem, limites numéricos e retorno seguro. Para rede candidata, avaliar representação inteira e paridade antes de permitir uso. Mantenha pesos externos fora do Git.

Confronte os vetores de saída antes e depois da representação inteira. Registre largura do acumulador, arredondamento, versão de inferência e política de recusa por falta de suporte.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Leitor validado, vetores de paridade e suporte à referência matemática sem rede. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Perfil adulterado.
- Tempo futuro além do suporte.
- Ambientes com ordens diferentes de leitura.

## Critérios de aceite

- [ ] Cada perfil válido devolve os mesmos sorteios e saídas em plataformas suportadas.
- [ ] Perfil ausente não troca silenciosamente a versão de uma campanha existente.

## Bloqueios e retomada

- **Sinal de bloqueio** — Arredondamento divergente ou direito de uso incerto.
- **Retomada** — Impedir a promoção e testar o perfil analítico. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### APR-05

[Gerir novas experiências, versões e reversão](<docs/planning/prompts/APR-05.md>) · [Voltar a P11](#p11) · Depende de [APR-04](#apr-04)

<details>
<summary>Abrir o prompt de APR-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# APR-05 — Gerir novas experiências, versões e reversão

Execute apenas APR-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-04
- **Branch** — `feat/apr-05-version-training-cohorts-and-promotion-records`
- **Título do PR** — `feat(scales): version training cohorts and promotion records`

## Objetivo

Gerir novas experiências, versões e reversão. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Recolha local opcional, treino periódico fora da campanha e ensaio de candidato em cópia independente. Registre versões, diferenças por grupo, regressões, decisão de promoção e caminho para restauração.

A coleta periódica usa consentimento e não altera a campanha aberta. Separe geração, validação, seleção e promoção. Repita o controle simples em toda revisão.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Catálogo de versões e procedimento de atualização e retorno com simulações sintéticas. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Abrir campanha antiga após melhoria.
- Candidato pior numa região.
- Recusar contribuição de sessão privada.

## Critérios de aceite

- [ ] Reabrir não muda regras fixadas e dados privados não saem da máquina.
- [ ] Reversão recupera o perfil original ou informa incompatibilidade sem corromper arquivos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Treino online altera uma trajetória já iniciada.
- **Retomada** — Congelar versão e restaurar a partir do último marco íntegro. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P12

Estado, país e localidades fora de foco · [Dependências e estado](#p12) · [Índice geral](#dag)

#### REG-01

[Definir a contabilidade de uma região](<docs/planning/prompts/REG-01.md>) · [Voltar a P12](#p12) · Depende de [APR-04](#apr-04), [VIL-04](#vil-04)

<details>
<summary>Abrir o prompt de REG-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# REG-01 — Definir a contabilidade de uma região

Execute apenas REG-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — APR-04, VIL-04
- **Branch** — `feat/reg-01-reconcile-local-and-regional-balances`
- **Título do PR** — `feat(region): reconcile local and regional balances`

## Objetivo

Definir a contabilidade de uma região. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione localidades, unidades políticas e direitos sem exigir coordenadas. Modele residência, presença temporária, moeda, bens e obrigações intermunicipais. Defina o que é contado uma única vez.

Declare quem contabiliza o viajante e o bem em trânsito. Elimine transferências internas apenas do saldo consolidado, preservando os fluxos brutos por contraparte.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Esquema regional e consolidador por janela com invariantes de fronteira. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Trabalhador mora em outra cidade.
- Duas moedas locais.
- Município muda de jurisdição.

## Critérios de aceite

- [ ] Totais descontam transações internas e pessoas em trânsito têm localização contábil inequívoca.
- [ ] Mudança administrativa conserva identidade física e série comparável.

## Bloqueios e retomada

- **Sinal de bloqueio** — População duplicada ou dívida intrarregional computada duas vezes.
- **Retomada** — Reconciliar duas localidades antes de ampliar. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### REG-02

[Reduzir uma cidade ao sair do foco](<docs/planning/prompts/REG-02.md>) · [Voltar a P12](#p12) · Depende de [REG-01](#reg-01)

<details>
<summary>Abrir o prompt de REG-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# REG-02 — Reduzir uma cidade ao sair do foco

Execute apenas REG-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-01
- **Branch** — `feat/reg-02-snapshot-an-unfocused-locality`
- **Título do PR** — `feat(region): snapshot an unfocused locality`

## Objetivo

Reduzir uma cidade ao sair do foco. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R02, R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Feche o calendário até a data de saída. Grave estado detalhado recuperável, distribuições condicionais, elegibilidade inicial, acordos e fatos conhecidos externamente. Reserve pendências que cruzam a data.

Ao mudar o foco, feche apenas instantes completos. Persista o estado de saída, versão civil, direitos em vigor, compromissos, sorteios já fixados, escolhas ainda livres e diário de fatos entre cidades. Ler uma ficha não constitui mudança de foco.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Pacote de saída versionado e resumo verificável por recomposição imediata. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Trocar foco no vencimento.
- Sair durante uma gestação.
- Cidade sem habitantes.
- Comprometer o mesmo bem em dois acordos durante a mesma janela e consultar uma biografia ainda aberta.

## Critérios de aceite

- [ ] Resumo confere com o arquivo detalhado e a saída não sorteia biografias futuras.
- [ ] Pendências continuam identificáveis fora do foco.
- [ ] A saída é reversível, detecta obrigações incompatíveis e mantém livre o interior não determinado. Uma consulta passiva não escolhe uma vida.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resumo perde direito individual conhecido.
- **Retomada** — Adicionar o vínculo necessário e repetir redução sem avanço. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### REG-03

[Avançar períodos com totais condicionados](<docs/planning/prompts/REG-03.md>) · [Voltar a P12](#p12) · Depende de [REG-02](#reg-02), [APR-05](#apr-05)

<details>
<summary>Abrir o prompt de REG-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# REG-03 — Avançar períodos com totais condicionados

Execute apenas REG-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-02, APR-05
- **Branch** — `feat/reg-03-simulate-feasible-aggregate-intervals`
- **Título do PR** — `feat(region): simulate feasible aggregate intervals`

## Objetivo

Avançar períodos com totais condicionados. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique a política congelada a nascimentos, mortes, uniões, produção, consumo e mudanças sociais. Construa restrições de viabilidade por período, grupo e saldo. Reserve margens para fatos já comprometidos.

Antes de expor um total, prove que as restrições de todos os períodos e cidades têm continuação comum. Use uma construção com estado residual, uma trajetória testemunha completa reexecutável ou detalhe direto no componente. Sem garantia, retenha a proposta sem efeito e a última revisão íntegra. Registre rejeições por classe.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Executor agregado e certificado de totais por janela. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mais divórcios que uniões disponíveis.
- Falta generalizada de alimento.
- Choque durante janela curta.
- Fechar F7 em posse de C e abrir a janela seguinte em D sem transferência. Ambos os balanços isolados fecham.

## Critérios de aceite

- [ ] Resultados incompatíveis são recusados antes de se tornarem fatos.
- [ ] Uma janela sem interação externa deixa os envolvidos individuais em aberto até o retorno.
- [ ] Nenhum total vinculante carece de prova conjunta. A demonstração de existência permanece separada da escolha probabilística do passado.

## Bloqueios e retomada

- **Sinal de bloqueio** — Não se encontra distribuição viável.
- **Retomada** — Subdividir a janela ou manter o último estado íntegro com diagnóstico. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### REG-04

[Conciliar comércio, migração e notícias entre cidades](<docs/planning/prompts/REG-04.md>) · [Voltar a P12](#p12) · Depende de [REG-03](#reg-03), [ECO-08](#eco-08)

<details>
<summary>Abrir o prompt de REG-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# REG-04 — Conciliar comércio, migração e notícias entre cidades

Execute apenas REG-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-03, ECO-08
- **Branch** — `feat/reg-04-record-cross-town-flows-and-evidence`
- **Título do PR** — `feat(region): record cross-town flows and evidence`

## Objetivo

Conciliar comércio, migração e notícias entre cidades. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R10, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Consolide expedição, trânsito e recebimento por um mesmo identificador. Preserve cidadãos que passaram ao foco, bens únicos e compromissos externos. Separe notícia falsa de fato real e de soma regional.

Conecte Vale e Porto pelo diário de fronteira. Uma viagem liga saída, trânsito e chegada de B. A transferência de F7 tem um só título e um recibo conjunto. Uma mensagem tem tempos distintos de envio e recebimento. Revalide a continuação das duas cidades a cada compromisso.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Diário de fronteira com correlação de eventos e projeções por observador. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Migrante chega antes da notícia.
- Venda de bem único à distância.
- Mercadoria perdida em trânsito.
- Permitir a E revender F7 sem readquirir o título ou registrar B nas duas cidades durante a viagem.

## Critérios de aceite

- [ ] Cada fluxo tem origem, destino, tempo e saldo conciliados.
- [ ] Somente fatos cruzados que exigem identidade são fixados sem inventar a biografia ausente.
- [ ] Cada viagem e cada transferência gera um par conciliado de efeitos. Não há presença incompatível, entrega antecipada ou segundo título.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um registro de notícia cria o acontecimento noticiado.
- **Retomada** — Separar fato da declaração e repetir o percurso. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### REG-05

[Delegar decisões a instituições regionais](<docs/planning/prompts/REG-05.md>) · [Voltar a P12](#p12) · Depende de [REG-04](#reg-04), [POD-03](#pod-03)

<details>
<summary>Abrir o prompt de REG-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# REG-05 — Delegar decisões a instituições regionais

Execute apenas REG-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-04, POD-03
- **Branch** — `feat/reg-05-model-public-actions-across-towns`
- **Título do PR** — `feat(region): model public actions across towns`

## Objetivo

Delegar decisões a instituições regionais. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue tributos, serviços, recursos, autoridade e decisões de construção de novas localidades. Distribua custos entre participantes e permita fracasso, dissenso ou abandono. Registre quem recebeu notícias dessas ações.

Antes de comprometer tributos ou obras, concilie trabalho, direitos, meios de execução e prazos de cada localidade. Uma autoridade declarada pode falhar na execução.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Calendário institucional e caso de fundação ou dissolução de um assentamento. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Nova vila sem excedente.
- Cobrança contestada.
- Trabalho transferido entre cidades.

## Critérios de aceite

- [ ] Criação redistribui pessoas e recursos com origem identificada.
- [ ] Decisões públicas exigem meios e alteram localidades sem duplicar trabalho.

## Bloqueios e retomada

- **Sinal de bloqueio** — Resultado macro impõe ação individual incompatível com fatos fixos.
- **Retomada** — Restringir a transição e preservar o compromisso. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### REG-06

[Comparar a região com municípios totalmente simulados](<docs/planning/prompts/REG-06.md>) · [Voltar a P12](#p12) · Depende de [REG-05](#reg-05)

<details>
<summary>Abrir o prompt de REG-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# REG-06 — Comparar a região com municípios totalmente simulados

Execute apenas REG-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P12 · Estado, país e localidades fora de foco
- **Dependências diretas** — REG-05
- **Branch** — `test/reg-06-validate-aggregate-drift-and-coupling`
- **Título do PR** — `test(region): validate aggregate drift and coupling`

## Objetivo

Comparar a região com municípios totalmente simulados. Projetar resultados nas cidades afastadas e conciliar trocas com a localidade acompanhada.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Construa região pequena toda detalhada e uma réplica com parte agregada. Use mesmos choques e várias durações. Compare margens, distribuições conjuntas, caudas, raridade e custo do modo reduzido.

Execute a etapa prospectiva de E4 sem entregar totais verdadeiros à previsão. Publique cobertura e custo de certificação. Reserve o parecer de economia total com retornos para RET-07.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Relatório de erro por horizonte, grupo e fronteira com limites de utilização. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Uma cidade isolada.
- Mercado altamente acoplado.
- Dez anos de migração líquida.

## Critérios de aceite

- [ ] Nenhuma perda contábil e domínio de validade publicado com incerteza.
- [ ] Falha em uma faixa impede promoção nessa faixa e identifica alternativa segura.

## Bloqueios e retomada

- **Sinal de bloqueio** — Deriva excede limite pré-registrado.
- **Retomada** — Encurtar janela ou usar granularidade validada e medir novamente. Repita o caso afetado e anexe a evidência.

## Cuidados

O que atravessa uma fronteira deixa lastro. Totais, fatos observados e identidades que já produziram efeitos limitam reconstruções futuras.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P13

Volta ao foco e reconstrução completa · [Dependências e estado](#p13) · [Índice geral](#dag)

#### RET-00

[Verificar a existência e a distribuição dos passados em domínios pequenos](<docs/planning/prompts/RET-00.md>) · [Voltar a P13](#p13) · Depende de [PES-01](#pes-01), [BASE-03](#base-03)

<details>
<summary>Abrir o prompt de RET-00 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-00 — Verificar a existência e a distribuição dos passados em domínios pequenos

Execute apenas RET-00 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — PES-01, BASE-03
- **Branch** — `test/ret-00-check-conditional-histories`
- **Título do PR** — `test(return): check exact support and weights of hidden histories`

## Objetivo

Verificar a existência e a distribuição dos passados em domínios pequenos. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Construa uma referência finita independente do motor regional. Use as três provas de E3 no ROADMAP e os dados publicados em R14. Enumere os pares de união e óbito no Vale, verifique o modelo de reflexão binária e derive as massas do caso de 30 dias em duas direções com inteiros exatos. Distinga encontrar um passado de amostrar a distribuição correta. Não implemente a vila, o aprendizado ou a interface de retorno.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Casos fechados, enumerador, verificador independente, tabelas de massa, restrições mínimas e relatório de limites em eval/reconstruction/oracle/. Entregue a APR-01 o contrato de âncoras, classes, suporte, proveniência e exemplos impossíveis. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Enumerar os seis pares livres e repetir com união A–C e morte de D documentadas, depois com união A–B fixada e B ausente no ano 5.
- Tentar segunda venda de F7 sem reaquisição, unir janelas com titulares incompatíveis e inverter a ordem de consulta de Vale e Porto.
- Comparar distribuição proporcional, uniforme e escolha sempre modal. Calcular a distância de variação total em frações.
- Conferir os 1.022 caminhos binários de 1 a 9 dias e a restrição de 1.825 reflexões em 3.650 dias. Usar r/n apenas com dias permutáveis.
- Comparar as três versões de 30 dias por soma direta e recorrência reversa. Esgotar deliberadamente a busca antes de uma prova.

## Critérios de aceite

- [ ] Há 4, 1 e 0 caminhos nos três cenários. As massas de CC, CD, DC e DD são 3/16, 9/16, 1/16 e 3/16. A venda duplicada é recusada.
- [ ] A distância de variação total é 5/16 para o uniforme e 7/16 para a moda. O controle binário fecha o total sem forçar a última decisão fora do suporte.
- [ ] As duas direções concordam nas massas exatas dos 16.378.752 padrões de 30 dias e nas probabilidades condicionais do dia 16 em cada variante.
- [ ] Impossibilidade provada, candidato válido, esgotamento inconclusivo e erro de contrato permanecem distintos. Nenhuma tentativa publica uma fração do intervalo.

## Bloqueios e retomada

- **Sinal de bloqueio** — O controle confunde existência, peso e falta de tempo, ou depende de resultados ainda indisponíveis da vila.
- **Retomada** — Reduzir o modelo, enumerar o suporte e conferir os dois sentidos da soma. Documentar inviabilidade pode encerrar a pesquisa sobre uma hipótese, mas não dispensa demonstrar a correção da referência. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-01

[Classificar fatos fixos e variáveis do intervalo](<docs/planning/prompts/RET-01.md>) · [Voltar a P13](#p13) · Depende de [REG-04](#reg-04)

<details>
<summary>Abrir o prompt de RET-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-01 — Classificar fatos fixos e variáveis do intervalo

Execute apenas RET-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — REG-04
- **Branch** — `feat/ret-01-encode-constraints-for-missing-histories`
- **Título do PR** — `feat(return): encode constraints for missing histories`

## Objetivo

Classificar fatos fixos e variáveis do intervalo. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reúna marco de saída, compromissos, saldos por janela, pessoas conhecidas, eventos externos e limites físicos. Separe fato, alegação, estimativa e campo ainda livre. Ordene restrições pela data em que passam a valer.

Classifique cada entrada por origem, data de vigência, versão e suporte. Separe a prova de que um rumor circulou da verdade alegada. Aplique o contrato de RET-00 ao histórico conjunto, incluindo intervalos e mudanças de calendário.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Grafo de restrições por intervalo e relatório de incompatibilidades mínimas. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois relatos incompatíveis.
- Pessoa comprovadamente em outro lugar.
- Óbito registrado antes de uma compra.
- Exigir como verdade duas versões opostas de uma venda ou fixar união com B e separação presencial durante sua ausência.

## Critérios de aceite

- [ ] Alegações contraditórias podem coexistir sem transformar ambas em verdade.
- [ ] Um fato fixo só admite trajetórias compatíveis.
- [ ] Conservam-se relatos incompatíveis como relatos. A impossibilidade do caso B aponta a menor combinação conflitante em vez de apagar uma âncora.

## Bloqueios e retomada

- **Sinal de bloqueio** — Fatos obrigatórios contraditórios.
- **Retomada** — Devolver diagnóstico das origens e manter a campanha anterior. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-02

[Atribuir eventos de vida à população elegível](<docs/planning/prompts/RET-02.md>) · [Voltar a P13](#p13) · Depende de [RET-01](#ret-01), [VID-07](#vid-07)

<details>
<summary>Abrir o prompt de RET-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-02 — Atribuir eventos de vida à população elegível

Execute apenas RET-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-01, VID-07
- **Branch** — `feat/ret-02-allocate-feasible-demographic-histories`
- **Título do PR** — `feat(return): allocate feasible demographic histories`

## Objetivo

Atribuir eventos de vida à população elegível. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R09, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Distribua eventos entre pessoas respeitando cronologia, vínculos, períodos de exposição, nascimentos, migrações e dissoluções de uniões. Pondere por experiências e registre a amostragem condicionada.

Mantenha a alocação provisória e reversível até considerar emprego, bens, memória e cuidado. Registre suporte, peso direto e chance de completar o restante. Uma escolha demográfica inviável adiante precisa permitir retrocesso.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Reconstrução demográfica com prova de compatibilidade por indivíduo e período. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- 120 divórcios com elegibilidade suficiente.
- Mesma cota impossível.
- Pessoa conhecida reaparece viva em outra cidade.
- Escolher B para a união que exige separação no Vale no ano 5, ou sortear uniformemente os quatro caminhos permitidos.

## Critérios de aceite

- [ ] Todos os totais válidos fecham e toda mudança tem participante elegível.
- [ ] Caso impossível conserva o estado de saída sem fabricar habitantes.
- [ ] No caso aberto restam CC, CD, DC e DD com pesos 3, 9, 1 e 3 sobre 16. No caso B fixado não há caminho. Uma busca incompleta informa incerteza.

## Bloqueios e retomada

- **Sinal de bloqueio** — Quota só fecha violando a idade ou uma morte.
- **Retomada** — Localizar a janela inviável e acionar tratamento de conflito. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-03

[Reconstruir empregos, moradias e circulação de bens](<docs/planning/prompts/RET-03.md>) · [Voltar a P13](#p13) · Depende de [RET-02](#ret-02), [ECO-08](#eco-08)

<details>
<summary>Abrir o prompt de RET-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-03 — Reconstruir empregos, moradias e circulação de bens

Execute apenas RET-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-02, ECO-08
- **Branch** — `feat/ret-03-rebuild-household-and-property-chains`
- **Título do PR** — `feat(return): rebuild household and property chains`

## Objetivo

Reconstruir empregos, moradias e circulação de bens. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R10, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue jornadas, produção, contratos, empréstimos, sucessões e transferências aos moradores válidos de cada período. Mantenha recursos agrupados e bens singulares sob rastreio individual.

Una componentes ligados por tempo exclusivo, lastro, titularidade ou obrigações. Volte às alocações de RET-02 se o único turno colidir com a separação presencial. Trate dependências circulares de compra e crédito numa liquidação simultânea solvente ou rejeite o ciclo.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Histórico patrimonial e conciliação de fluxos por lar. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Casa ocupada vendida durante ausência.
- Ferramenta enviada à cidade observada.
- Herança entre dois nascimentos.
- Exigir turno e separação simultâneos em locais diferentes ou vender F7 duas vezes após uma transferência.

## Critérios de aceite

- [ ] Toda operação preserva direitos, tempo e origem dos recursos.
- [ ] A soma de operações fecha com os totais publicados para cada janela.
- [ ] Nenhum recurso exclusivo se sobrepõe e nenhum patrimônio se duplica. O algoritmo pode desfazer escolhas provisórias sem alterar fatos já públicos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um bem já exportado é vendido de novo.
- **Retomada** — Fixar a transferência externa e reabrir apenas a parte ainda livre. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-04

[Recompor o cotidiano e a vida mental](<docs/planning/prompts/RET-04.md>) · [Voltar a P13](#p13) · Depende de [RET-03](#ret-03), [DIL-03](#dil-03)

<details>
<summary>Abrir o prompt de RET-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-04 — Recompor o cotidiano e a vida mental

Execute apenas RET-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-03, DIL-03
- **Branch** — `feat/ret-04-reconstruct-daily-interactions-and-private-memories`
- **Título do PR** — `feat(return): reconstruct daily interactions and private memories`

## Objetivo

Recompor o cotidiano e a vida mental. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Preencha rotinas, encontros, lazer, repouso, conflitos, pensamentos, afetos e aprendizagem com o mesmo repertório da cidade direta. Respeite o que era conhecido no instante e as oportunidades anteriores aos grandes eventos.

Use a prova de 30 dias de RET-00. A busca enxerga as restrições futuras. Para avaliar cada escolha, entregue ao morador só suas próprias pistas no instante. Inclua a massa de espera e de inatividade, fadiga e efeitos de cuidado. Retroceda se uma ação perder suporte.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Cronologia diária e memórias reconstruídas com origem identificável pelo diagnóstico. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Separação precedida de convivência.
- Discussão sem testemunha.
- Longo período sem crise.
- Uniformizar caminhos de margens iguais ou revelar a retratação do dia 16 nas escolhas do dia 15.

## Critérios de aceite

- [ ] Cada dia de cada pessoa viva é recuperável com atividades e intervalos justificados.
- [ ] Consequências mentais seguem experiências anteriores e a projeção pessoal não recebe o futuro.
- [ ] A massa de cada variante coincide com a conta exata no domínio finito. No integrado há cobertura de todo dia vivo e zero consulta ao destino pela decisão individual.

## Bloqueios e retomada

- **Sinal de bloqueio** — História preenche só marcos ou injeta justificativa retrospectiva.
- **Retomada** — Reconstruir a janela com eventos intermediários admissíveis. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-05

[Reexecutar e consolidar o retorno de forma atômica](<docs/planning/prompts/RET-05.md>) · [Voltar a P13](#p13) · Depende de [RET-04](#ret-04)

<details>
<summary>Abrir o prompt de RET-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-05 — Reexecutar e consolidar o retorno de forma atômica

Execute apenas RET-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-04
- **Branch** — `feat/ret-05-certify-reconstructed-timelines-before-commit`
- **Título do PR** — `feat(return): certify reconstructed timelines before commit`

## Objetivo

Reexecutar e consolidar o retorno de forma atômica. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R05, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reaplique a sequência candidata com entradas condicionadas registradas e verificações das regras originais. Confira estados intermediários, totais, direitos e fatos fixados. Limite a busca e guarde rastros de conflito.

Classifique os resultados em candidato verificado, inviabilidade provada, orçamento esgotado e erro de versão ou integridade. Reexecute escolhas confirmadas em cópia sem IA. Publique em uma única revisão as cidades envolvidas, seus recibos, agenda e próxima chave.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Validador cronológico, arquivo aceito e protocolo de falha recuperável. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Queda a um evento do fim.
- Mesmos saldos com ato proibido.
- Candidato válido só após subdividir.
- Forçar expiração após um candidato parcial, trocar versão e interromper entre gravação e confirmação.

## Critérios de aceite

- [ ] Uma única versão aceita torna-se história e permite reprodução exata.
- [ ] Exceder orçamento não publica versão parcial nem muda fatos conhecidos.
- [ ] Expiração retorna inconclusivo. A raiz anterior permanece acessível a cada falha. Uma confirmação bem-sucedida reproduz exatamente a mesma continuação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sem candidato certificado.
- **Retomada** — Informar restrições, preservar a saída e oferecer recomposição a partir do menor trecho livre. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-06

[Permitir trocar de cidade e investigar a ausência](<docs/planning/prompts/RET-06.md>) · [Voltar a P13](#p13) · Depende de [RET-05](#ret-05), [REG-06](#reg-06), [OBSERV-02](#observ-02)

<details>
<summary>Abrir o prompt de RET-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-06 — Permitir trocar de cidade e investigar a ausência

Execute apenas RET-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-05, REG-06, OBSERV-02
- **Branch** — `feat/ret-06-navigate-reconstructed-city-histories`
- **Título do PR** — `feat(web): navigate reconstructed city histories`

## Objetivo

Permitir trocar de cidade e investigar a ausência. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R02, R14, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Exiba data de saída, duração ausente, resultados agregados e progresso da reconstrução. Permita cancelar antes da consolidação. Marque procedência para o inspetor e restrinja a narrativa ao conhecimento cabível.

Consultar Porto e Vale em ordem inversa preserva a mesma história consolidada. Uma troca explícita de foco exige um comando próprio. Cancelar a prévia preserva a última revisão.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Fluxo local de ida, retorno, reabertura e inspeção de um dia antigo. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Alternar A e B três vezes.
- Voltar no mesmo instante.
- Reabrir conversa já materializada.

## Critérios de aceite

- [ ] Segundo acesso mantém a história consolidada sem novo sorteio.
- [ ] Cancelar deixa um foco válido e as restrições externas intactas.

## Bloqueios e retomada

- **Sinal de bloqueio** — A simples leitura cria um segundo passado.
- **Retomada** — Usar identidade da janela e bloquear escrita concorrente. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### RET-07

[Medir fidelidade com histórias ocultadas](<docs/planning/prompts/RET-07.md>) · [Voltar a P13](#p13) · Depende de [RET-06](#ret-06)

<details>
<summary>Abrir o prompt de RET-07 com escopo, testes, aceite e bloqueios</summary>

```markdown
# RET-07 — Medir fidelidade com histórias ocultadas

Execute apenas RET-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-06
- **Branch** — `test/ret-07-evaluate-hidden-interval-reconstruction`
- **Título do PR** — `test(return): evaluate hidden interval reconstruction`

## Objetivo

Medir fidelidade com histórias ocultadas. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe a reprodução exata de uma campanha gravada da reconstrução com escolhas em aberto. Reserve as vidas diretas como referência cega. A demonstração finita pertence a RET-00.

Mantenha a avaliação cega de E3 e complete E4 com margens previstas. Oculte decisões livres e suas chaves. Compare a década seguinte por estrato de crise, duração e intercâmbio. Separe retorno sob orçamento de repetição para estimar diversidade.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Relatório cego por duração, grupo, custo e tipo de incompatibilidade. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Memórias antigas.
- Período de crise e migração.
- Dois passados diferentes igualmente válidos.
- Reprovar um passado admissível por não copiar a vida selada, omitir buscas expiradas ou passar a fita oculta ao candidato.

## Critérios de aceite

- [ ] Zero violação de fatos fixos ou de conservação e toda história aceita é reproduzível.
- [ ] Qualidade distribucional e cobertura são avaliadas sem exigir recuperar um único passado oculto.
- [ ] Há cobertura, diversidade, qualidade probabilística e custo por duração, inclusive fracassos. Só se promove o domínio que satisfaz E3 e a comparação integrada de E4.

## Bloqueios e retomada

- **Sinal de bloqueio** — Contaminação do intervalo oculto ou custo inviável.
- **Retomada** — Segregar a amostra e restringir o horizonte divulgado. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P14

Países, poder e conflitos históricos · [Dependências e estado](#p14) · [Índice geral](#dag)

#### PAI-01

[Representar países e jurisdições sobrepostas](<docs/planning/prompts/PAI-01.md>) · [Voltar a P14](#p14) · Depende de [REG-06](#reg-06), [POD-02](#pod-02)

<details>
<summary>Abrir o prompt de PAI-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PAI-01 — Representar países e jurisdições sobrepostas

Execute apenas PAI-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — REG-06, POD-02
- **Branch** — `feat/pai-01-track-jurisdiction-and-political-succession`
- **Título do PR** — `feat(polity): track jurisdiction and political succession`

## Objetivo

Representar países e jurisdições sobrepostas. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele competências locais e regionais, territórios lógicos, alianças, mudança de fronteiras e dissoluções. Separe autoridade reivindicada de capacidade efetiva. Versione a atribuição dos indicadores históricos.

Atribua vigência e competência a cada jurisdição. Mudanças de limite territorial devem preservar pessoas, bens e a ligação entre as séries anteriores e posteriores.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Grafo de jurisdições e caso de mudança de soberania. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois poderes reivindicam uma vila.
- Fusão de municípios.
- País dissolve mantendo dívidas.

## Critérios de aceite

- [ ] Cada obrigação tem destino ou disputa explícita.
- [ ] Reclassificar fronteiras não cria população ou riqueza.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma mudança duplica moradores ou apaga causas.
- **Retomada** — Recompor pelo livro de transferências e identificar o período. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PAI-02

[Modelar coerção, escravidão e emancipação como processos históricos](<docs/planning/prompts/PAI-02.md>) · [Voltar a P14](#p14) · Depende de [PAI-01](#pai-01), [CUL-02](#cul-02), [HIS-05](#his-05)

<details>
<summary>Abrir o prompt de PAI-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PAI-02 — Modelar coerção, escravidão e emancipação como processos históricos

Execute apenas PAI-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-01, CUL-02, HIS-05
- **Branch** — `feat/pai-02-represent-coercion-and-changes-in-legal-status`
- **Título do PR** — `feat(history): represent coercion and changes in legal status`

## Objetivo

Modelar coerção, escravidão e emancipação como processos históricos. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe decisão pessoal, restrição de liberdade, imposição institucional, apropriação de trabalho e resistência. Conserve vínculos familiares, agência e diferentes experiências. Represente pessoas por identidades próprias. Documente fontes incompletas e mudanças de regime.

Represente separadamente restrição imposta, trabalho apropriado, resistência, família, reivindicação de liberdade e exercício efetivo de direitos. Um registro incompleto conserva a lacuna.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Cenários históricos abstratos com auditoria de direitos, deslocamento e efeitos distributivos. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Coerção com recusa não observada.
- Emancipação sem acesso imediato à renda.
- Separação e reencontro familiar.

## Critérios de aceite

- [ ] Nenhuma imposição é registrada como consentimento ou traço inato.
- [ ] Mudanças de condição preservam identidade, relações e consequências materiais ao longo do tempo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Modelo reduz pessoa a item negociável ou naturaliza condição por origem.
- **Retomada** — Reestruturar direitos e revisar os casos afetados. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PAI-03

[Representar diplomacia, guerra e paz em escala social](<docs/planning/prompts/PAI-03.md>) · [Voltar a P14](#p14) · Depende de [PAI-01](#pai-01), [REG-05](#reg-05)

<details>
<summary>Abrir o prompt de PAI-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PAI-03 — Representar diplomacia, guerra e paz em escala social

Execute apenas PAI-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-01, REG-05
- **Branch** — `feat/pai-03-model-conflict-shocks-and-recovery`
- **Título do PR** — `feat(history): model conflict shocks and recovery`

## Objetivo

Representar diplomacia, guerra e paz em escala social. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele disputas, negociação, mobilização agregada, perda de trabalho, deslocamento, acordos e efeitos sobre famílias e instituições. Compare choque externo imposto e conflito gerado por decisões. Mantenha o escopo em consequências sociais.

Distinga ocorrência, exposição de cada grupo, deslocamento e reconstrução posterior. O limiar documental de um conflito registrado pode ocultar danos em episódios menores.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Protocolo de conflito, período de paz e reconstrução de lares deslocados. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Negociação evita escalada.
- Êxodo entre países.
- Paz com dívidas pendentes.

## Critérios de aceite

- [ ] O modelo explica mudanças nos dois lados e concilia feridos, mortos e deslocados.
- [ ] Uma crise possui alternativas e a paz não apaga danos acumulados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Data histórica imposta conta como previsão ou vítima aparece em dois totais.
- **Retomada** — Classificar intervenção e reconciliar registros. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PAI-04

[Verificar mudança institucional sob pressão material](<docs/planning/prompts/PAI-04.md>) · [Voltar a P14](#p14) · Depende de [PAI-02](#pai-02), [PAI-03](#pai-03), [TEC-02](#tec-02)

<details>
<summary>Abrir o prompt de PAI-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PAI-04 — Verificar mudança institucional sob pressão material

Execute apenas PAI-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-02, PAI-03, TEC-02
- **Branch** — `test/pai-04-compare-institutional-transitions-across-societies`
- **Título do PR** — `test(history): compare institutional transitions across societies`

## Objetivo

Verificar mudança institucional sob pressão material. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Varie acesso à tecnologia, concentração de terra, coerção, legitimidade e choques separadamente. Observe sucessão, cooperação, resistência, desigualdade e queda de instituições com os rótulos narrativos desligados.

Congele primeiro as regras de autoridade, coerção, emancipação e conflito. Abra então a reserva nacional separada em HIS-02. Contraste territórios e trajetórias de pessoas afetadas, mantendo diferenças de registro e subnotificação.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Séries pareadas e estudo de mecanismos alternativos com efeitos por grupo. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Tecnologia sob controle exclusivo.
- Autoridade perde apoio sem cair.
- Mesmo choque sob direitos distintos.
- Usar ajuste municipal para certificar guerra, tomar obediência por consentimento ou confundir emancipação formal com exercício de direitos.

## Critérios de aceite

- [ ] Relatório separa condições iniciais e desfechos emergentes.
- [ ] Conclusões registram resultados negativos e sobrevivência de formas políticas diferentes.
- [ ] Cada hipótese rival informa universo, cobertura, desfecho, incerteza por grupo e limite de transferência. A reserva mundial permanece fechada.

## Bloqueios e retomada

- **Sinal de bloqueio** — O cenário contém o nome do regime como comando de evolução.
- **Retomada** — Substituir por direitos, apoios e ações observáveis. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### PAI-05

[Validar países antes de aprender o nível mundial](<docs/planning/prompts/PAI-05.md>) · [Voltar a P14](#p14) · Depende de [PAI-04](#pai-04), [RET-07](#ret-07)

<details>
<summary>Abrir o prompt de PAI-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# PAI-05 — Validar países antes de aprender o nível mundial

Execute apenas PAI-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-04, RET-07
- **Branch** — `test/pai-05-certify-regional-histories-for-world-training`
- **Título do PR** — `test(polity): certify regional histories for world training`

## Objetivo

Validar países antes de aprender o nível mundial. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Acompanhe trocas, conflitos, deslocamentos, mudança tecnológica e retornos de foco numa reserva de países. Exclua histórias reconstruídas da referência direta. Compare com série simples e limiares registrados.

Exija evidência nacional específica para cada mecanismo. Se o controle histórico só cobrir uma época, limite a afirmação e reserve dados distintos para o ensaio planetário.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Catálogo de regiões elegíveis, lacunas de domínio e relatório de paridade. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Retorno após mudança de fronteira.
- Região isolada.
- Reconstrução conflitante com migração.

## Critérios de aceite

- [ ] Somente conjuntos rastreáveis e aprovados entram como evidência regional.
- [ ] Desvios fora do domínio ficam identificados e preservam perfil anterior.

## Bloqueios e retomada

- **Sinal de bloqueio** — Mistura de dados imputados com observados ou falha em país crítico.
- **Retomada** — Segregar versão e reavaliar a cobertura. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P15

Mundo populacional e foco móvel · [Dependências e estado](#p15) · [Índice geral](#dag)

#### MUN-01

[Derivar transições planetárias de histórias regionais](<docs/planning/prompts/MUN-01.md>) · [Voltar a P15](#p15) · Depende de [PAI-05](#pai-05), [APR-05](#apr-05)

<details>
<summary>Abrir o prompt de MUN-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MUN-01 — Derivar transições planetárias de histórias regionais

Execute apenas MUN-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — PAI-05, APR-05
- **Branch** — `feat/mun-01-derive-world-profiles-from-regional-trajectories`
- **Título do PR** — `feat(world): derive world profiles from regional trajectories`

## Objetivo

Derivar transições planetárias de histórias regionais. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele coortes populacionais, produção, recursos, difusão técnica e regimes de incerteza com dados de países certificados. Compare perfis explícitos e aprendidos com horizontes encadeados. Separe erro regional de erro mundial.

Aprenda apenas com regiões já comparadas ao detalhe. Transporte o erro medido na escala anterior e retenha uma região e uma época inteiras para a nova avaliação.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Perfil mundial versionado, domínio, referência simples e avaliação de deriva. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- País ausente do treino.
- Queda demográfica rara.
- Choques correlacionados em regiões vizinhas.

## Critérios de aceite

- [ ] Procedência remonta aos países e às vilas de origem.
- [ ] Erros propagados e regiões fora da cobertura são declarados antes da promoção.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um ajuste mundial mascara erro regional relevante.
- **Retomada** — Corrigir a camada de origem e reconstruir a amostra. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MUN-02

[Fechar fluxos internacionais e efeitos comuns](<docs/planning/prompts/MUN-02.md>) · [Voltar a P15](#p15) · Depende de [MUN-01](#mun-01)

<details>
<summary>Abrir o prompt de MUN-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MUN-02 — Fechar fluxos internacionais e efeitos comuns

Execute apenas MUN-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — MUN-01
- **Branch** — `feat/mun-02-coordinate-population-and-resource-flows`
- **Título do PR** — `feat(world): coordinate population and resource flows`

## Objetivo

Fechar fluxos internacionais e efeitos comuns. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina calendários de países, transferências internacionais, migrações, circulação de inovação e choques compartilhados. Resolva simultaneidade por regras estáveis. Preserve saldo de mercadorias em viagem.

Use uma única realização por choque compartilhado e um recibo por fluxo entre países. Registre também as contrapartes de obrigações que persistem por várias janelas.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Livro mundial com importações, exportações e população por período. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Países trocam simultaneamente.
- Travessia na virada do ano.
- Mesmo choque atinge três regiões.

## Critérios de aceite

- [ ] Fluxos internos se cancelam ao somar o planeta.
- [ ] Execuções com partições diferentes convergem à mesma história para a mesma configuração.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sequência de execução decide distribuição de recursos.
- **Retomada** — Separar propostas e liquidação por barreira temporal. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MUN-03

[Conciliar cidade, região e planeta no mesmo relógio](<docs/planning/prompts/MUN-03.md>) · [Voltar a P15](#p15) · Depende de [MUN-02](#mun-02), [RET-07](#ret-07)

<details>
<summary>Abrir o prompt de MUN-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MUN-03 — Conciliar cidade, região e planeta no mesmo relógio

Execute apenas MUN-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — MUN-02, RET-07
- **Branch** — `feat/mun-03-reconcile-active-and-aggregate-populations`
- **Título do PR** — `feat(world): reconcile active and aggregate populations`

## Objetivo

Conciliar cidade, região e planeta no mesmo relógio. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Retire a parte detalhada da base agregada antes do avanço. Sincronize fronteiras em marcos, desça restrições mundiais para regiões e consolide a recomposição local antes de trocar o foco.

Feche cada janela com uma autoridade por habitante e intervalo. Compare ordens de consulta e recuse janelas individualmente válidas que não possam compor o mesmo mundo.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Coordenador de escalas e registro da autoridade de cada intervalo. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Troca entre países distantes.
- Migração para a vila ativa.
- Conflito no instante da troca.

## Critérios de aceite

- [ ] Uma pessoa não é simulada duas vezes no mesmo intervalo.
- [ ] Totais mundiais antes e depois da troca fecham e fatos externos permanecem recuperáveis.

## Bloqueios e retomada

- **Sinal de bloqueio** — Diferença de saldo, agenda atrasada ou dois donos de intervalo.
- **Retomada** — Preservar marco anterior e repetir sincronização. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MUN-04

[Navegar do planeta à vida de uma pessoa](<docs/planning/prompts/MUN-04.md>) · [Voltar a P15](#p15) · Depende de [MUN-03](#mun-03), [OBSERV-03](#observ-03)

<details>
<summary>Abrir o prompt de MUN-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MUN-04 — Navegar do planeta à vida de uma pessoa

Execute apenas MUN-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — MUN-03, OBSERV-03
- **Branch** — `feat/mun-04-explore-linked-population-and-personal-histories`
- **Título do PR** — `feat(web): explore linked population and personal histories`

## Objetivo

Navegar do planeta à vida de uma pessoa. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Apresente população, período, procedência e incerteza de cada escala. Separe consultar um agregado e pedir reconstrução. Dê progresso, custo estimado quando disponível e cancelamento seguro.

Diferencie navegação passiva, nova solicitação de foco e retorno confirmado. Uma região sem prova de continuação mantém a última versão íntegra e uma indicação de pendência.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Navegação hierárquica sem mapa obrigatório e histórico de troca de foco. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Inspecionar sem trocar.
- Entrar numa cidade recém-formada.
- Cancelar retorno longo.

## Critérios de aceite

- [ ] Leitura simples não materializa moradores.
- [ ] Toda mudança de foco confirma data, origem e estado recuperável antes de abrir detalhes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Interface apresenta estimativa como fato biográfico.
- **Retomada** — Identificar o tipo de dado e restringir o detalhamento. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### MUN-05

[Avaliar múltiplas histórias do planeta](<docs/planning/prompts/MUN-05.md>) · [Voltar a P15](#p15) · Depende de [MUN-04](#mun-04), [HIS-05](#his-05)

<details>
<summary>Abrir o prompt de MUN-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# MUN-05 — Avaliar múltiplas histórias do planeta

Execute apenas MUN-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P15 · Mundo populacional e foco móvel
- **Dependências diretas** — MUN-04, HIS-05
- **Branch** — `test/mun-05-validate-ensembles-across-scales-and-horizons`
- **Título do PR** — `test(world): validate ensembles across scales and horizons`

## Objetivo

Avaliar múltiplas histórias do planeta. Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R12, R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare muitas sementes, choques, períodos e estruturas econômicas. Examine taxas, ordem de grandeza, correlações, duração de instituições, eventos raros e efeitos sobre grupos. Registre o custo de descer à cidade.

Repita E4 com outra reserva. Avalie caudas, extinção, distribuição de adoção e custo das visitas. Uma média global aceitável pode ocultar erro em um país.

Mantenha o orçamento e a validade do treino separados das alegações de coerência histórica.

## Entregáveis

Parecer por escala e mapa de validade com explicações de falhas e incerteza. Área prevista — packages/engine/src/, eval/scales/world/ e apps/web/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- História sem guerra na data real.
- Evolução tecnológica desigual.
- Retorno após longo intervalo.

## Critérios de aceite

- [ ] Critérios e denominadores foram fixados antes da reserva.
- [ ] Somente domínios com balanços íntegros, custo e qualidade sustentados são recomendados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um exemplo convincente substitui a distribuição ou um erro se acumula sem limite.
- **Retomada** — Retirar a conclusão e medir a origem. Repita o caso afetado e anexe a evidência.

## Cuidados

Cada população pertence a uma escala de cálculo por intervalo. Não somar uma cidade detalhada ao agregado que já a contém.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P16

NPCs, fantasia e autoria · [Dependências e estado](#p16) · [Índice geral](#dag)

#### USO-01

[Publicar um contrato de integração independente da interface](<docs/planning/prompts/USO-01.md>) · [Voltar a P16](#p16) · Depende de [VIL-07](#vil-07)

<details>
<summary>Abrir o prompt de USO-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# USO-01 — Publicar um contrato de integração independente da interface

Execute apenas USO-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — VIL-07
- **Branch** — `feat/uso-01-expose-a-versioned-simulation-boundary`
- **Título do PR** — `feat(api): expose a versioned simulation boundary`

## Objetivo

Publicar um contrato de integração independente da interface. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina criar, observar, avançar, propor uma ação tipada, restaurar e ramificar. Especifique relógio, limites, idempotência, erro e política de autoridade entre jogo hospedeiro e motor. Diferencie observador e participante.

Separe comandos com chave e revisão esperada das consultas paginadas por corte e perspectiva. Reenvios de um pagamento de 20 sobre dívida de 60 devem deixar saldo 40.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

API pública documentada com cliente mínimo sem DOM ou serviço de IA. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Repetir comando.
- Versão incompatível.
- Tentar impor fala como verdade por texto.

## Critérios de aceite

- [ ] Cliente puro reproduz o mesmo histórico que a vila de referência.
- [ ] Uma entrada inválida não altera o mundo e não atravessa permissões.

## Bloqueios e retomada

- **Sinal de bloqueio** — Cliente precisa alterar estado interno.
- **Retomada** — Reduzir a API e acrescentar intenção tipada validável. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### USO-02

[Integrar um NPC em um cenário original](<docs/planning/prompts/USO-02.md>) · [Voltar a P16](#p16) · Depende de [USO-01](#uso-01), [NAR-07](#nar-07)

<details>
<summary>Abrir o prompt de USO-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# USO-02 — Integrar um NPC em um cenário original

Execute apenas USO-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — USO-01, NAR-07
- **Branch** — `feat/uso-02-demonstrate-persistent-nonplayer-character-memory`
- **Título do PR** — `feat(api): demonstrate persistent nonplayer character memory`

## Objetivo

Integrar um NPC em um cenário original. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Monte uma pequena interação em que um jogo hospedeiro consulta um NPC, propõe uma ação e volta após dias. Ofereça texto pronto ou narração opcional a partir do mesmo ato. Documente o caminho de integração para mods.

Teste o NPC sem rede, com comando duplicado e com oferta que deixou de existir. O cliente externo só recebe os fatos acessíveis e as consequências confirmadas.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Exemplo executável e guia de integração com log e retomada. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Jogo sem conexão.
- Retorno após promessa.
- Cliente tenta consultar o pensamento de outro NPC.

## Critérios de aceite

- [ ] O NPC conserva apenas o conhecimento obtido e o acordo reaparece.
- [ ] Trocar encenação deixa a mesma consequência no jogo e no arquivo.

## Bloqueios e retomada

- **Sinal de bloqueio** — O hospedeiro e o motor aplicam duas vezes o mesmo ato.
- **Retomada** — Consolidar em uma autoridade e deduplicar. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### USO-03

[Configurar regras de fantasia por dados](<docs/planning/prompts/USO-03.md>) · [Voltar a P16](#p16) · Depende de [USO-01](#uso-01), [TEC-02](#tec-02)

<details>
<summary>Abrir o prompt de USO-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# USO-03 — Configurar regras de fantasia por dados

Execute apenas USO-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — USO-01, TEC-02
- **Branch** — `feat/uso-03-define-validated-fantasy-scenario-rules`
- **Título do PR** — `feat(world): define validated fantasy scenario rules`

## Objetivo

Configurar regras de fantasia por dados. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R03, R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente um pacote declarativo com requisitos, custos, capacidades, transmissão e limites. Use magia de produção de alimento como exemplo original. Registre fontes explícitas e consequências sem dispor de texto executável.

Use regras declarativas com unidades, versão e limites. Um nome de fantasia pode mudar a apresentação sem introduzir comportamento ou privilégio oculto.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Esquema de cenário, exemplo de acesso amplo e exemplo de acesso restrito. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Produção com limite.
- Poder restrito a grupo.
- Regra inválida que referencia recurso ausente.

## Critérios de aceite

- [ ] Trocar nome ou prosa deixa os resultados idênticos.
- [ ] Alterar acesso muda oportunidades por regra auditável sem obrigar consequência política.

## Bloqueios e retomada

- **Sinal de bloqueio** — Descrição literária aciona efeito sem parâmetro ou pacote executa código arbitrário.
- **Retomada** — Recusar o conteúdo e informar a regra incompatível. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### USO-04

[Preparar um caderno de histórias de fantasia](<docs/planning/prompts/USO-04.md>) · [Voltar a P16](#p16) · Depende de [NAR-07](#nar-07), [USO-03](#uso-03)

<details>
<summary>Abrir o prompt de USO-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# USO-04 — Preparar um caderno de histórias de fantasia

Execute apenas USO-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — NAR-07, USO-03
- **Branch** — `feat/uso-04-export-linked-scenes-and-character-histories`
- **Título do PR** — `feat(web): export linked scenes and character histories`

## Objetivo

Preparar um caderno de histórias de fantasia. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Permita escolher período, núcleo familiar e perspectiva. Exporte cronologia, relações, capítulos e falas com fontes, hipóteses e licença do conteúdo fornecido. Permita edição autoral em cópia separada.

Anote cada trecho com sua fonte local, época e grau de certeza. A autoria pode alternar testemunhas e registrar versões discordantes sem alterar os acontecimentos.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Caderno em Markdown e dados estruturados com índice de eventos e informações omitidas. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas biografias discordantes.
- Narrativa editada pelo autor.
- Gerar cronologia sem modelo.

## Critérios de aceite

- [ ] A exportação respeita a versão e a data de cada narrador.
- [ ] Editar texto não altera cronologia e a leitura estruturada funciona sem provedor.

## Bloqueios e retomada

- **Sinal de bloqueio** — Arquivo inclui informações fora da perspectiva ou material que não pode ser redistribuído.
- **Retomada** — Excluir campos e revalidar exportação. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### USO-05

[Verificar a mesma história nos três usos](<docs/planning/prompts/USO-05.md>) · [Voltar a P16](#p16) · Depende de [USO-04](#uso-04), [USO-02](#uso-02), [MUN-04](#mun-04)

<details>
<summary>Abrir o prompt de USO-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# USO-05 — Verificar a mesma história nos três usos

Execute apenas USO-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P16 · NPCs, fantasia e autoria
- **Dependências diretas** — USO-04, USO-02, MUN-04
- **Branch** — `test/uso-05-verify-shared-history-across-consumers`
- **Título do PR** — `test(product): verify shared history across consumers`

## Objetivo

Verificar a mesma história nos três usos. Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Leia docs/planning/research-findings.md e as seções R15, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Use uma promessa, uma herança e uma mudança de regime como fio comum. Compare o NPC, a crônica e o explorador de mundo antes e depois de uma troca de foco. Preserve liberdade de voz sem mudar o ocorrido.

Compare no mesmo ramo a decisão de um NPC, a linha do tempo e uma crônica. A autorização muda quanto se vê. Os identificadores de fatos compartilhados continuam coerentes.

Use a API validada. Nenhum consumidor externo escreve diretamente na memória do motor.

## Entregáveis

Matriz de coerência entre consumidores e pacote de demonstração local. Área prevista — packages/engine/, packages/ai/, apps/web/ e docs/integrations/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Cronista conhece fato posterior.
- NPC conhece só rumor.
- Jogo abre um ramo alternativo.

## Critérios de aceite

- [ ] Todos apontam para os fatos autorizados do mesmo ramo.
- [ ] O surgimento da instituição antecede a classificação e a fala respeita o conhecimento local.

## Bloqueios e retomada

- **Sinal de bloqueio** — Duas superfícies discordam sobre um fato fixo.
- **Retomada** — Comparar o identificador, ramo, instante e projeção antes de autorizar entrega. Repita o caso afetado e anexe a evidência.

## Cuidados

Use cenários e personagens originais. Toda integração valida entradas e mantém uma única autoridade para cada alteração.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

### Prompts P17

Qualidade, distribuição e manutenção · [Dependências e estado](#p17) · [Índice geral](#dag)

#### ENT-01

[Ensaiar migração, cópia e recuperação de campanhas](<docs/planning/prompts/ENT-01.md>) · [Voltar a P17](#p17) · Depende de [ARQ-04](#arq-04), [OBSERV-01](#observ-01)

<details>
<summary>Abrir o prompt de ENT-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ENT-01 — Ensaiar migração, cópia e recuperação de campanhas

Execute apenas ENT-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ARQ-04, OBSERV-01
- **Branch** — `test/ent-01-rehearse-campaign-backup-and-recovery`
- **Título do PR** — `test(storage): rehearse campaign backup and recovery`

## Objetivo

Ensaiar migração, cópia e recuperação de campanhas. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R05, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente cópia local verificável, inspeção prévia, restauração em destino novo, migrações versionadas e compatibilidade entre campanha de conversa e vila. Preserve o original e documente limites de cada leitor.

Migre em cópia e simule interrupção antes da troca de manifesto. Mantenha legíveis a versão anterior e a última revisão confirmada.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Procedimento, exemplos legados e recuperação ensaiada em pasta isolada. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mídia incompleta.
- Espaço insuficiente.
- Campanha antiga com dependência ausente.

## Critérios de aceite

- [ ] Leitor recusa restauração incompleta sem tocar no original.
- [ ] História restaurada, versões e próximo sorteio coincidem com a referência.

## Bloqueios e retomada

- **Sinal de bloqueio** — Restaurar exige apagar a única cópia ou mudar regras sem aviso.
- **Retomada** — Impedir a operação e validar cópia independente. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ENT-02

[Revisar privacidade e limites das integrações](<docs/planning/prompts/ENT-02.md>) · [Voltar a P17](#p17) · Depende de [ENT-01](#ent-01), [NAR-06](#nar-06), [USO-01](#uso-01)

<details>
<summary>Abrir o prompt de ENT-02 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ENT-02 — Revisar privacidade e limites das integrações

Execute apenas ENT-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ENT-01, NAR-06, USO-01
- **Branch** — `test/ent-02-verify-local-data-and-narrative-isolation`
- **Título do PR** — `test(security): verify local data and narrative isolation`

## Objetivo

Revisar privacidade e limites das integrações. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Liste dados locais, saídas autorizadas e superfícies de importação. Valide Host, Origin, esquemas, limites de tamanho e remoção de informações sensíveis dos registros. Inspecione o conteúdo enviado ao provedor apenas com uma porta falsa controlada.

Confirme autorização de leitura a cada consulta e acesso ao cache. Verifique exportações, origem local e diagnósticos para que o texto nunca revele dado privado de outro recorte.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Matriz de fluxos, controles de acesso, revisão de registro e instruções para operar sem IA. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Origem não autorizada.
- Arquivo malformado.
- Relato contendo detalhes privados.

## Critérios de aceite

- [ ] Chave e entradas privadas não atravessam fronteiras indevidas.
- [ ] Modo local não realiza consulta externa e todo erro tem ação de recuperação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Segredo exposto ou dados saem sem opção explícita.
- **Retomada** — Desativar caminho afetado e auditar os campos. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ENT-03

[Validar uso humano e acessibilidade de ponta a ponta](<docs/planning/prompts/ENT-03.md>) · [Voltar a P17](#p17) · Depende de [MUN-05](#mun-05), [USO-05](#uso-05)

<details>
<summary>Abrir o prompt de ENT-03 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ENT-03 — Validar uso humano e acessibilidade de ponta a ponta

Execute apenas ENT-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — MUN-05, USO-05
- **Branch** — `test/ent-03-assess-usability-and-narrative-fidelity`
- **Título do PR** — `test(product): assess usability and narrative fidelity`

## Objetivo

Validar uso humano e acessibilidade de ponta a ponta. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare experiências de acompanhar uma família, localizar causas, trocar foco e exportar. Separe avaliação de naturalidade, fidelidade factual, entendimento dos limites e uso por teclado. Não substituir a avaliação pendente do produto antigo.

Separe facilidade de navegação, compreensão de causa, origem da informação e naturalidade. Garanta teclado, foco visível e alternativa textual aos gráficos.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Protocolo cego, resultados agregados autorizados e relatório de acessibilidade. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Navegação sem mouse.
- Pessoa sem conhecimento técnico.
- Narrativa com suspeita de invenção.

## Critérios de aceite

- [ ] Atribuição de falas e avaliação humana têm denominadores explícitos.
- [ ] Todos os percursos essenciais funcionam por teclado e falhas impedem alegações não comprovadas.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sem avaliadores ou evidência de acessibilidade.
- **Retomada** — Marcar pendente e não declarar validação humana. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ENT-04

[Medir uma campanha completa e sua recuperação](<docs/planning/prompts/ENT-04.md>) · [Voltar a P17](#p17) · Depende de [MUN-05](#mun-05), [ENT-02](#ent-02)

<details>
<summary>Abrir o prompt de ENT-04 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ENT-04 — Medir uma campanha completa e sua recuperação

Execute apenas ENT-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — MUN-05, ENT-02
- **Branch** — `perf/ent-04-profile-full-campaigns-and-restoration`
- **Título do PR** — `perf(product): profile full campaigns and restoration`

## Objetivo

Medir uma campanha completa e sua recuperação. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R14, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Repita os perfis de 100 e 300 habitantes e o maior domínio regional validado com alternância de foco. Injete interrupção, retome um ramo e repita com diagnóstico e narrativa falsa. Verifique escalada de custo por década.

Inclua no custo a criação, os intervalos fora de foco, a certificação, as tentativas frustradas e a volta fria. Informe CPU, tempo de parede, memória e disco em unidades próprias.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Ficha de capacidade suportada, tempo de retomada e comparação com orçamento congelado. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Arquivo extenso.
- Troca de foco repetida.
- Armazenamento perto do limite.

## Critérios de aceite

- [ ] Cada domínio divulgado tem medição replicada de custo e recuperação.
- [ ] Mesmo estado reaparece sem saltos temporais e o custo da apresentação é discriminado.

## Bloqueios e retomada

- **Sinal de bloqueio** — Pressão de recursos excede o limite ou gravação não fecha.
- **Retomada** — Reduzir domínio declarado ou corrigir gargalo e repetir. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ENT-05

[Preparar distribuição local e contratos de evolução](<docs/planning/prompts/ENT-05.md>) · [Voltar a P17](#p17) · Depende de [ENT-04](#ent-04), [ENT-03](#ent-03)

<details>
<summary>Abrir o prompt de ENT-05 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ENT-05 — Preparar distribuição local e contratos de evolução

Execute apenas ENT-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ENT-04, ENT-03
- **Branch** — `build/ent-05-prepare-a-reproducible-local-distribution`
- **Título do PR** — `build(product): prepare a reproducible local distribution`

## Objetivo

Preparar distribuição local e contratos de evolução. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Prepare instalação limpa, guia de atualização, manifesto de dependências, licenças de dados, perfis opcionais e configurações sem segredos. Descreva versões incompatíveis, migração, suporte e retorno. Separe o pacote de exemplos do acervo privado.

Identifique no manifesto versões do motor, API, regras, perfis e codec. A distribuição local precisa abrir sem chave nem descarga implícita de modelos.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Pacote candidato local, instruções para jogo, autoria e pesquisa, inventário e ensaio de retorno. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Instalação sem chave.
- Pacote sem pesos externos.
- Voltar à versão anterior com arquivo preservado.

## Critérios de aceite

- [ ] Candidato instala, executa exemplo e recupera campanha com os requisitos publicados.
- [ ] Licenças, versões calculadas e inventário permitem auditar cada componente.

## Bloqueios e retomada

- **Sinal de bloqueio** — Item sem licença, dado pessoal ou dependência implícita.
- **Retomada** — Excluir da distribuição e recompor o candidato. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

#### ENT-06

[Emitir o parecer de entrega do produto completo](<docs/planning/prompts/ENT-06.md>) · [Voltar a P17](#p17) · Depende de [ENT-05](#ent-05)

<details>
<summary>Abrir o prompt de ENT-06 com escopo, testes, aceite e bloqueios</summary>

```markdown
# ENT-06 — Emitir o parecer de entrega do produto completo

Execute apenas ENT-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ENT-05
- **Branch** — `docs/ent-06-document-end-to-end-release-readiness`
- **Título do PR** — `docs(product): document end-to-end release readiness`

## Objetivo

Emitir o parecer de entrega do produto completo. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Revise as 20 decisões e todos os marcos. Vincule PR, revisão, testes, replays, limitações, custo, rubricas e reversão. Separe capacidade entregue, hipótese reprovada e domínio sem evidência. Planeje o próximo ciclo de revisão.

Vincule cada alegação à combinação de escala, horizonte, perfil, população e reserva aprovada. Mostre os resultados negativos, as condições de recusa e a rota de recuperação.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Parecer final em docs/evaluation/, matriz de compatibilidade, guia de operação e proposta de lançamento. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Simular bloqueio de entrega por falta de evidência.
- Seguir um caso desde o calendário até o livro.
- Recuperar versão após regressão.

## Critérios de aceite

- [ ] Toda alegação de entrega tem evidência navegável e responsável pela manutenção.
- [ ] Nenhum bloqueio crítico aberto para declarar o produto completo e publicação continua separada.

## Bloqueios e retomada

- **Sinal de bloqueio** — Critério sem prova, dado histórico inconclusivo generalizado ou regressão crítica.
- **Retomada** — Emitir parecer parcial e reabrir os IDs responsáveis. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Confira referências e coerência com as decisões. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
```

</details>

## Histórico

A rodada anterior integrou 25 tarefas de simulação social assistida. Os [prompts preservados](<docs/planning/prompts/README.md#simulação-social-assistida>) e os pareceres do [motor](<docs/evaluation/2026-12-17-social-engine-evidence.md>) e da [classificação](<docs/evaluation/2026-12-17-social-decision-policy.md>) permitem auditar os resultados. A base anterior tinha 22 das 23 tarefas obrigatórias, com [EVAL-03](<docs/planning/prompts/EVAL-03.md>) ainda dependente de avaliação humana e [PERF-01](<docs/planning/prompts/PERF-01.md>) condicional. A autorização de execução daquela rodada não se transfere a este roteiro.

Os quatro apontadores a seguir preservam os vínculos dos ADRs antigos com suas próprias tarefas. Esses IDs ficam fora do novo DAG.

### INT-01

Consulte o [prompt histórico de INT-01](<docs/planning/prompts/INT-01.md>) no acervo da simulação social.

### GRP-01

Consulte o [prompt histórico de GRP-01](<docs/planning/prompts/GRP-01.md>) no acervo da simulação social.

### DIA-01

Consulte o [prompt histórico de DIA-01](<docs/planning/prompts/DIA-01.md>) no acervo da simulação social.

### COR-01

Consulte o [prompt histórico de COR-01](<docs/planning/prompts/COR-01.md>) no acervo da simulação social.
