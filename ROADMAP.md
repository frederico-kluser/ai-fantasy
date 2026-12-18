# ROADMAP — AI Fantasy · Hermeneutic Core

**Plano de 18 de dezembro de 2026** · 124 tarefas · 18 frentes · 232 dependências diretas. O plano começa no simulador de conversas da revisão `0e047c5` e termina em [ENT-06](#ent-06), com a verificação do produto completo. Os números e os testes descritos adiante são metas futuras, salvo as medições identificadas como históricas.

[Começar pelo contrato](#base-01) · [Iniciar a pesquisa](#pes-01) · [Decisões](#decisões) · [Marcos](#marcos) · [DAG](#dag) · [Paralelismo](#paralelismo) · [Prompts completos](#prompts-completos) · [Histórico](#histórico)

> **Primeira entrega escolhida — uma vila de 100 a 300 habitantes durante 50 anos.** Qualquer pessoa pode ser acompanhada desde a infância, ter uma ideia, formar relações, poupar para comprar uma casa, falhar, mudar de opinião e deixar bens ou costumes para a próxima geração. A vila inteira evolui sem jogador, Decision 2 ou LLM. A família serve de ensaio. O primeiro parecer de entrega é [VIL-07](#vil-07).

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
- Veja o [caderno de decisões e análise](<docs/planning/village-vision.md>), a [proposta arquitetural](<docs/architecture/adr/0033-village-and-world.md>) e o [guia dos prompts](<docs/planning/prompts/README.md>). Os nomes das tarefas, arranjos de código, sequência de experimentos e orçamentos são propostas de execução. O tamanho inicial da vila pode variar naturalmente depois da fundação.

## Decisões

A numeração acompanha a conversa de produto. As letras aparecem somente quando a opção foi escolhida. As decisões posteriores sobre o narrador substituem a ideia inicial de deixar o SOM intervir na evolução.

| Escolha | Comportamento a demonstrar | Evidência principal |
| --- | --- | --- |
| 01 · finalidade | A mesma história sustenta personagens de jogos, fantasia e crônicas. | [USO-05](#uso-05) |
| 02 · autoridade | A simulação evolui sem qualquer porta de modelo narrativo. | [BASE-05](#base-05), [NAR-07](#nar-07) |
| 03 · escalas | Cidade por pessoa, estado e país por transições reduzidas, planeta por populações. | [MUN-03](#mun-03) |
| 04 · B | Totais fora de foco. Atribuição individual em aberto até o retorno. | [REG-03](#reg-03), [RET-02](#ret-02) |
| 05 · C | Reconstruir todo o cotidiano e conferir o caminho até o estado conhecido. | [RET-04](#ret-04), [RET-07](#ret-07) |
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
| Primeiro mês | [LAR-07](#lar-07) | Dois lares, um empréstimo, tempo para trabalho e lazer, um encontro, retomada no dia 15 sem divergência. |
| Vida familiar | [VID-07](#vid-07), [DIL-03](#dil-03), [ECO-09](#eco-09) | Uma década com balanço demográfico, sucessão, memórias e obrigações auditáveis. |
| **Vila de 50 anos** | [VIL-07](#vil-07) | Concluir as 72 tarefas da cadeia de dependências da vila, incluindo o parecer. Acompanhar os dois extremos de população inicial e casos individuais. |
| Narrativa opcional | [NAR-07](#nar-07) | Ausência, falha, uso frequente ou troca do narrador deixam a trajetória intacta. |
| História e aprendizado | [HIS-05](#his-05), [APR-05](#apr-05) | Reserva independente, versões congeladas e comparação contra uma referência simples. |
| Região e retorno | [REG-06](#reg-06), [RET-07](#ret-07) | Fechar fluxos entre cidades e recuperar um intervalo completo sem romper fatos conhecidos. |
| Países e planeta | [PAI-05](#pai-05), [MUN-05](#mun-05) | Cobertura, incerteza e erro medidos separadamente a cada escala. |
| Usos finais | [USO-05](#uso-05) | O jogo, o caderno de fantasia e a crônica referenciam o mesmo ramo e respeitam o ponto de vista de cada pessoa. |
| Produto completo | [ENT-06](#ent-06) | Instalação, compatibilidade, capacidade, privacidade, acesso, avaliação humana e reversão documentados e verificados. |

### Experimento da vila

1. Congele cenário, versão, métrica e sementes. Faça uma comparação de controle com dois ramos sem intervenção. Verifique igualdade de prefixo, inclusive antes de cada intervenção do estudo principal.
2. Proposta inicial — no ano 10, ofereça em apenas um ramo uma técnica que reduz as horas necessárias à moagem. A escolha de aprender, comprar ou rejeitar continua com as pessoas. Preserve choques externos e custos exógenos comparáveis.
3. Acompanhe, por ano e por família, grãos processados por hora, adoção, preço realizado da farinha, renda, trabalho, lazer, consumo, dívida, expulsões, mobilidade e concentração do patrimônio. Separe ausência de negócio de preço zero.
4. Compare várias sementes. Registre distribuições, tamanho do efeito, incerteza, casos raros, censura por interrupção e a primeira divergência. Analise separadamente proprietários, trabalhadores e compradores. Publique resultados nulos. Repita mudando o regime de propriedade em um segundo par.
5. Audite a venda do moinho, uma família beneficiada e outra sem melhoria, se existirem. Resista à tentação de criar um caso ausente. Um evento dirigido valida a regra. O conjunto de execuções autônomas mede frequência.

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

- **Pedido e escopo.** Este documento planeja. Ele não autoriza iniciar as 124 tarefas, enviar dados a terceiros, gastar em inferência ou publicar versões. Comece pelo [guia de agentes](<docs/planning/prompts/README.md>) e pela memória local. O produto histórico e o novo modo têm fronteiras diferentes. Uma mudança de regra exige especificação e ADR.
- **Estados.** “Disponível” significa sem dependência de implementação pendente. “Aguarda” traz os IDs diretos. Quando começar, anote “Em andamento” e a branch. Para “Bloqueada”, registre motivo, responsável, evidência e ação para retomar. “Concluída” exige critérios satisfeitos, prova e PR integrado. No mesmo PR atualize a linha, a evidência do marco e a disponibilidade imediata dos sucessores. Não numere de novo as tarefas existentes.
- **Um PR por tarefa.** Branch própria e mensagem convencional. Integração por squash após verificações verdes. Sincronização por merge. Os arquivos em `docs/planning/prompts/` e as cópias abaixo devem ter o mesmo conteúdo. Modificar as duas cópias, o índice e as arestas afetadas na mesma revisão.
- **Teste primeiro e enxuto.** Antes da implementação liste os casos. Para código, guarde o teste vermelho do comportamento central e das invariantes, depois verde e refatoração. Cenários extras vão para o [backlog](<docs/engineering/test-backlog.md>). Para documentação, valide exemplos e links. Uma alteração em uma hipótese exige identificar a amostra que já foi vista. As [regras](<docs/engineering/development-rules.md>) e a [estratégia de testes](<docs/engineering/testing-strategy.md>) continuam valendo.
- **Provas técnicas.** Um artefato de execução informa tarefa, revisão, versão dos esquemas e regras, perfil, sementes, cenário, relógio simulado, hashes inicial e final, custo observado, causa de término e intervalo da primeira divergência. Registre em cada caso entrada, esperado, observado e como repetir. Acompanhe a média e o p95 sem impor um orçamento de conversa à vila.
- **Gates.** Lint, tipos, testes, E2E, cobertura, licenças, documentação, governança e varredura de segredos conforme o repositório. Linhas/ramos mínimos de 80%/70%, no motor 85%/75%, linhas novas 60%. A mutação publica evidência. Enquanto vigorar a suspensão de execução local de testes, simulações, smoke e benchmarks da rodada anterior, use o CI remoto para as execuções autorizadas. Não invente comandos para módulos futuros.
- **Segurança.** Nenhum teste de PR depende de chave, rede de inferência, modelo real ou relógio real. A demonstração opcional com modelos usa somente o servidor local em 127.0.0.1, chave no ambiente do servidor, limites explícitos e autorização própria. O código usa os papéis `systemOne` e `textModel`. Nunca grave conteúdo privado em relatório público.
- **Reversão.** Conserve a versão anterior, a semente, o perfil e o último marco verificado. Use PR de reversão para a menor mudança causal confirmada. Versão incompatível não ganha leitura permissiva. Dados de treinamento, perfis candidatos e relatos ficam separados do estado autorizado.
- **Pesquisa.** [PES-01](#pes-01) é a entrada independente para a [pesquisa aprofundada](<docs/planning/deep-research.md>). Use o retorno para sugerir alterações identificadas e verificáveis. A comparação de métodos de aprendizado consome essa revisão. O calendário e a primeira vila podem avançar em paralelo à pesquisa.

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
| [P13](#p13) · Volta ao foco e reconstrução completa | Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano. | 7 | [Abrir](#prompts-p13) |
| [P14](#p14) · Países, poder e conflitos históricos | Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado. | 5 | [Abrir](#prompts-p14) |
| [P15](#p15) · Mundo populacional e foco móvel | Operar o planeta a partir de regiões validadas e descer de escala sem perder a coerência entre países e moradores. | 5 | [Abrir](#prompts-p15) |
| [P16](#p16) · NPCs, fantasia e autoria | Oferecer o mesmo histórico a jogos, mods e narrativas por contratos pequenos, com acesso por perspectiva. | 5 | [Abrir](#prompts-p16) |
| [P17](#p17) · Qualidade, distribuição e manutenção | Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas. | 6 | [Abrir](#prompts-p17) |

### P00

Contrato e linha de base · [Prompts da frente](#prompts-p00) · [Índice](#dag)

Distinguir o simulador que já existe da vila e tornar a comparação reproduzível. Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [BASE-01](<docs/planning/prompts/BASE-01.md>) | [Fixar o contrato observável da vila](#base-01) | — | Disponível |
| [BASE-02](<docs/planning/prompts/BASE-02.md>) | [Preservar a referência das conversas](#base-02) | [BASE-01](#base-01) | Aguarda |
| [BASE-03](<docs/planning/prompts/BASE-03.md>) | [Definir o protocolo de medição antes de otimizar](#base-03) | [BASE-01](#base-01) | Aguarda |
| [BASE-04](<docs/planning/prompts/BASE-04.md>) | [Escolher as hipóteses históricas e os controles](#base-04) | [BASE-01](#base-01) | Aguarda |
| [BASE-05](<docs/planning/prompts/BASE-05.md>) | [Isolar o núcleo de toda inferência narrativa](#base-05) | [BASE-02](#base-02) | Aguarda |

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
| [TEM-01](<docs/planning/prompts/TEM-01.md>) | [Criar identidade persistente e calendário civil](#tem-01) | [BASE-05](#base-05) | Aguarda |
| [TEM-02](<docs/planning/prompts/TEM-02.md>) | [Separar sorteios por propósito e entidade](#tem-02) | [TEM-01](#tem-01) | Aguarda |
| [TEM-03](<docs/planning/prompts/TEM-03.md>) | [Ordenar, cancelar e reagendar eventos](#tem-03) | [TEM-01](#tem-01) | Aguarda |
| [TEM-04](<docs/planning/prompts/TEM-04.md>) | [Resolver disputas no mesmo instante](#tem-04) | [TEM-02](#tem-02), [TEM-03](#tem-03) | Aguarda |
| [TEM-05](<docs/planning/prompts/TEM-05.md>) | [Executar até uma data sem varrer segundos vazios](#tem-05) | [TEM-04](#tem-04), [BASE-03](#base-03) | Aguarda |
| [ARQ-01](<docs/planning/prompts/ARQ-01.md>) | [Versionar fatos, evidências e registros privados](#arq-01) | [TEM-04](#tem-04) | Aguarda |
| [ARQ-02](<docs/planning/prompts/ARQ-02.md>) | [Criar pontos de restauração e replay incremental](#arq-02) | [ARQ-01](#arq-01), [TEM-05](#tem-05) | Aguarda |
| [ARQ-03](<docs/planning/prompts/ARQ-03.md>) | [Persistir campanhas longas sem um único envio gigante](#arq-03) | [ARQ-02](#arq-02) | Aguarda |
| [ARQ-04](<docs/planning/prompts/ARQ-04.md>) | [Abrir ramos independentes da mesma campanha](#arq-04) | [ARQ-03](#arq-03) | Aguarda |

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
| [LAR-01](<docs/planning/prompts/LAR-01.md>) | [Criar pessoas, domicílios e locais funcionais](#lar-01) | [TEM-05](#tem-05) | Aguarda |
| [LAR-02](<docs/planning/prompts/LAR-02.md>) | [Simular saídas, encontros e retorno a casa](#lar-02) | [LAR-01](#lar-01) | Aguarda |
| [LAR-03](<docs/planning/prompts/LAR-03.md>) | [Conectar o motor de conversas ao calendário](#lar-03) | [LAR-02](#lar-02), [ARQ-01](#arq-01) | Aguarda |
| [LAR-04](<docs/planning/prompts/LAR-04.md>) | [Escriturar estoques, moeda e compromissos financeiros](#lar-04) | [LAR-01](#lar-01), [ARQ-01](#arq-01) | Aguarda |
| [LAR-05](<docs/planning/prompts/LAR-05.md>) | [Separar propriedade, uso, posse e moradia](#lar-05) | [LAR-02](#lar-02), [LAR-04](#lar-04) | Aguarda |
| [LAR-06](<docs/planning/prompts/LAR-06.md>) | [Disputar tempo entre jornada, descanso e lazer](#lar-06) | [LAR-02](#lar-02), [LAR-04](#lar-04) | Aguarda |
| [LAR-07](<docs/planning/prompts/LAR-07.md>) | [Demonstrar o primeiro mês de autonomia](#lar-07) | [LAR-03](#lar-03), [LAR-05](#lar-05), [LAR-06](#lar-06), [ARQ-04](#arq-04) | Aguarda |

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
| [VID-01](<docs/planning/prompts/VID-01.md>) | [Representar infância, maturidade e envelhecimento](#vid-01) | [LAR-01](#lar-01) | Aguarda |
| [VID-02](<docs/planning/prompts/VID-02.md>) | [Integrar sono, alimentação, água e higiene](#vid-02) | [VID-01](#vid-01), [LAR-06](#lar-06) | Aguarda |
| [VID-03](<docs/planning/prompts/VID-03.md>) | [Modelar saúde funcional, lesões e recuperação](#vid-03) | [VID-02](#vid-02) | Aguarda |
| [VID-04](<docs/planning/prompts/VID-04.md>) | [Representar parentesco e predisposições herdadas](#vid-04) | [VID-01](#vid-01), [TEM-02](#tem-02) | Aguarda |
| [VID-05](<docs/planning/prompts/VID-05.md>) | [Acompanhar fertilidade, gestação, nascimento e cuidado](#vid-05) | [VID-03](#vid-03), [VID-04](#vid-04), [LAR-05](#lar-05) | Aguarda |
| [VID-06](<docs/planning/prompts/VID-06.md>) | [Encerrar a vida e cancelar compromissos futuros](#vid-06) | [VID-03](#vid-03), [VID-04](#vid-04), [LAR-05](#lar-05) | Aguarda |
| [VID-07](<docs/planning/prompts/VID-07.md>) | [Conferir balanço demográfico de uma família](#vid-07) | [VID-05](#vid-05), [VID-06](#vid-06), [LAR-07](#lar-07) | Aguarda |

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
| [PSI-01](<docs/planning/prompts/PSI-01.md>) | [Separar a história da memória dos moradores](#psi-01) | [LAR-03](#lar-03), [ARQ-02](#arq-02) | Aguarda |
| [PSI-02](<docs/planning/prompts/PSI-02.md>) | [Revisar crenças, rumores e correções](#psi-02) | [PSI-01](#psi-01) | Aguarda |
| [PSI-03](<docs/planning/prompts/PSI-03.md>) | [Fazer emoções e estresse persistirem pelo tempo certo](#psi-03) | [VID-02](#vid-02), [PSI-01](#psi-01) | Aguarda |
| [PSI-04](<docs/planning/prompts/PSI-04.md>) | [Formar traços a partir da infância e da convivência](#psi-04) | [VID-04](#vid-04), [PSI-03](#psi-03) | Aguarda |
| [PSI-05](<docs/planning/prompts/PSI-05.md>) | [Atribuir valor pessoal a pessoas, coisas e ideais](#psi-05) | [PSI-04](#psi-04), [LAR-05](#lar-05) | Aguarda |
| [PSI-06](<docs/planning/prompts/PSI-06.md>) | [Transformar necessidades em desejos de moradia e posses](#psi-06) | [PSI-05](#psi-05), [LAR-06](#lar-06) | Aguarda |
| [PSI-07](<docs/planning/prompts/PSI-07.md>) | [Dar preferências, amizades e custo ao lazer](#psi-07) | [PSI-05](#psi-05), [LAR-06](#lar-06) | Aguarda |
| [PSI-08](<docs/planning/prompts/PSI-08.md>) | [Permitir reflexão espontânea e ruminação](#psi-08) | [PSI-02](#psi-02), [PSI-03](#psi-03) | Aguarda |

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
| [MEN-01](<docs/planning/prompts/MEN-01.md>) | [Limitar o raciocínio sobre a mente alheia](#men-01) | [PSI-02](#psi-02), [PSI-04](#psi-04) | Aguarda |
| [MEN-02](<docs/planning/prompts/MEN-02.md>) | [Organizar projetos de vida e objetivos conflitantes](#men-02) | [PSI-06](#psi-06), [PSI-07](#psi-07), [PSI-08](#psi-08) | Aguarda |
| [MEN-03](<docs/planning/prompts/MEN-03.md>) | [Imaginar futuros com conhecimento incompleto](#men-03) | [MEN-01](#men-01), [MEN-02](#men-02) | Aguarda |
| [MEN-04](<docs/planning/prompts/MEN-04.md>) | [Ponderar ganho, risco, coragem e estresse](#men-04) | [MEN-03](#men-03) | Aguarda |
| [MEN-05](<docs/planning/prompts/MEN-05.md>) | [Permitir ruptura excepcional de princípios](#men-05) | [MEN-04](#men-04) | Aguarda |
| [MEN-06](<docs/planning/prompts/MEN-06.md>) | [Montar e revisar planos por ações conhecidas](#men-06) | [MEN-04](#men-04) | Aguarda |
| [MEN-07](<docs/planning/prompts/MEN-07.md>) | [Transmitir estratégias e conhecimentos entre gerações](#men-07) | [MEN-06](#men-06), [PSI-04](#psi-04) | Aguarda |
| [DIL-01](<docs/planning/prompts/DIL-01.md>) | [Resolver o significado de uma conversa sem palavras](#dil-01) | [MEN-01](#men-01), [MEN-02](#men-02), [LAR-03](#lar-03) | Aguarda |
| [DIL-02](<docs/planning/prompts/DIL-02.md>) | [Sustentar confiança, conflito e reparação no tempo](#dil-02) | [DIL-01](#dil-01), [MEN-05](#men-05) | Aguarda |
| [DIL-03](<docs/planning/prompts/DIL-03.md>) | [Verificar que uma história de vida muda decisões](#dil-03) | [DIL-02](#dil-02), [MEN-07](#men-07), [VID-07](#vid-07) | Aguarda |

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
| [ECO-01](<docs/planning/prompts/ECO-01.md>) | [Distinguir lotes de bens únicos](#eco-01) | [LAR-05](#lar-05) | Aguarda |
| [ECO-02](<docs/planning/prompts/ECO-02.md>) | [Converter trabalho e recursos em produção](#eco-02) | [ECO-01](#eco-01), [LAR-06](#lar-06) | Aguarda |
| [ECO-03](<docs/planning/prompts/ECO-03.md>) | [Contratar pessoas e remunerar trabalho](#eco-03) | [ECO-02](#eco-02), [VID-03](#vid-03) | Aguarda |
| [ECO-04](<docs/planning/prompts/ECO-04.md>) | [Formar preços em mercados locais](#eco-04) | [ECO-02](#eco-02), [LAR-04](#lar-04) | Aguarda |
| [ECO-05](<docs/planning/prompts/ECO-05.md>) | [Disputar orçamento entre moradia, consumo e lazer](#eco-05) | [ECO-03](#eco-03), [ECO-04](#eco-04), [PSI-07](#psi-07) | Aguarda |
| [ECO-06](<docs/planning/prompts/ECO-06.md>) | [Ligar promessas financeiras a crédito e inadimplência](#eco-06) | [ECO-04](#eco-04), [DIL-01](#dil-01), [MEN-04](#men-04) | Aguarda |
| [ECO-07](<docs/planning/prompts/ECO-07.md>) | [Transferir patrimônio preservando vínculos e direitos](#eco-07) | [ECO-06](#eco-06), [ECO-05](#eco-05), [PSI-05](#psi-05) | Aguarda |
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
| [CUL-01](<docs/planning/prompts/CUL-01.md>) | [Transmitir e contestar costumes](#cul-01) | [MEN-07](#men-07), [DIL-02](#dil-02) | Aguarda |
| [CUL-02](<docs/planning/prompts/CUL-02.md>) | [Formar, manter e dissolver relações domésticas](#cul-02) | [CUL-01](#cul-01), [VID-05](#vid-05), [LAR-05](#lar-05) | Aguarda |
| [POD-01](<docs/planning/prompts/POD-01.md>) | [Representar autoridade, delegação e contestação](#pod-01) | [CUL-01](#cul-01), [ECO-03](#eco-03) | Aguarda |
| [POD-02](<docs/planning/prompts/POD-02.md>) | [Simular sucessão, perda de poder e transformação institucional](#pod-02) | [POD-01](#pod-01), [ECO-08](#eco-08), [CUL-02](#cul-02) | Aguarda |
| [POD-03](<docs/planning/prompts/POD-03.md>) | [Cobrar impostos e financiar bens comuns](#pod-03) | [POD-01](#pod-01), [ECO-06](#eco-06) | Aguarda |
| [TEC-01](<docs/planning/prompts/TEC-01.md>) | [Permitir invenção e adoção de técnicas](#tec-01) | [MEN-07](#men-07), [ECO-02](#eco-02) | Aguarda |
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
| [VIL-01](<docs/planning/prompts/VIL-01.md>) | [Fundar uma população por parâmetros explícitos](#vil-01) | [LAR-07](#lar-07), [VID-07](#vid-07) | Aguarda |
| [VIL-02](<docs/planning/prompts/VIL-02.md>) | [Indexar relações e compromissos ativos](#vil-02) | [VIL-01](#vil-01), [PSI-01](#psi-01) | Aguarda |
| [VIL-03](<docs/planning/prompts/VIL-03.md>) | [Medir o piloto de um ano e congelar orçamento](#vil-03) | [VIL-02](#vil-02), [BASE-03](#base-03), [ECO-05](#eco-05) | Aguarda |
| [OBSERV-01](<docs/planning/prompts/OBSERV-01.md>) | [Criar e acompanhar uma vila no navegador](#observ-01) | [VIL-01](#vil-01), [ARQ-04](#arq-04) | Aguarda |
| [OBSERV-02](<docs/planning/prompts/OBSERV-02.md>) | [Explorar a vida de um morador e de seus bens](#observ-02) | [OBSERV-01](#observ-01), [DIL-03](#dil-03), [ECO-07](#eco-07) | Aguarda |
| [OBSERV-03](<docs/planning/prompts/OBSERV-03.md>) | [Comparar indicadores coletivos com histórias individuais](#observ-03) | [OBSERV-01](#observ-01), [VIL-03](#vil-03) | Aguarda |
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
| [PES-01](<docs/planning/prompts/PES-01.md>) | [Revisar a pesquisa e mapear mudanças no plano](#pes-01) | — | Disponível |
| [HIS-01](<docs/planning/prompts/HIS-01.md>) | [Catalogar referências históricas utilizáveis](#his-01) | [BASE-04](#base-04) | Aguarda |
| [HIS-02](<docs/planning/prompts/HIS-02.md>) | [Harmonizar observações sem misturar sociedades](#his-02) | [HIS-01](#his-01) | Aguarda |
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
| [APR-01](<docs/planning/prompts/APR-01.md>) | [Extrair pares entre estado inicial e resultado municipal](#apr-01) | [VIL-07](#vil-07), [HIS-05](#his-05) | Aguarda |
| [APR-02](<docs/planning/prompts/APR-02.md>) | [Montar uma referência matemática para transições agregadas](#apr-02) | [APR-01](#apr-01) | Aguarda |
| [APR-03](<docs/planning/prompts/APR-03.md>) | [Comparar regras, tabelas e modelos aprendidos](#apr-03) | [APR-02](#apr-02), [PES-01](#pes-01) | Aguarda |
| [APR-04](<docs/planning/prompts/APR-04.md>) | [Congelar e carregar uma política de transição](#apr-04) | [APR-03](#apr-03) | Aguarda |
| [APR-05](<docs/planning/prompts/APR-05.md>) | [Gerir novas experiências, versões e reversão](#apr-05) | [APR-04](#apr-04) | Aguarda |

```mermaid
flowchart LR
  VIL07["VIL-07"]
  HIS05["HIS-05"]
  APR01["APR-01"]
  APR02["APR-02"]
  PES01["PES-01"]
  APR03["APR-03"]
  APR04["APR-04"]
  APR05["APR-05"]
  VIL07 --> APR01
  HIS05 --> APR01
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

Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano. O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

| ID e arquivo | Tarefa e prompt no roteiro | Depende diretamente de | Estado |
| --- | --- | --- | --- |
| [RET-01](<docs/planning/prompts/RET-01.md>) | [Classificar fatos fixos e variáveis do intervalo](#ret-01) | [REG-04](#reg-04) | Aguarda |
| [RET-02](<docs/planning/prompts/RET-02.md>) | [Atribuir eventos de vida à população elegível](#ret-02) | [RET-01](#ret-01), [VID-07](#vid-07) | Aguarda |
| [RET-03](<docs/planning/prompts/RET-03.md>) | [Reconstruir empregos, moradias e circulação de bens](#ret-03) | [RET-02](#ret-02), [ECO-08](#eco-08) | Aguarda |
| [RET-04](<docs/planning/prompts/RET-04.md>) | [Recompor o cotidiano e a vida mental](#ret-04) | [RET-03](#ret-03), [DIL-03](#dil-03) | Aguarda |
| [RET-05](<docs/planning/prompts/RET-05.md>) | [Reexecutar e consolidar o retorno de forma atômica](#ret-05) | [RET-04](#ret-04) | Aguarda |
| [RET-06](<docs/planning/prompts/RET-06.md>) | [Permitir trocar de cidade e investigar a ausência](#ret-06) | [RET-05](#ret-05), [REG-06](#reg-06), [OBSERV-02](#observ-02) | Aguarda |
| [RET-07](<docs/planning/prompts/RET-07.md>) | [Medir fidelidade com histórias ocultadas](#ret-07) | [RET-06](#ret-06) | Aguarda |

```mermaid
flowchart LR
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
| [ENT-01](<docs/planning/prompts/ENT-01.md>) | [Ensaiar migração, cópia e recuperação de campanhas](#ent-01) | [ARQ-04](#arq-04), [OBSERV-01](#observ-01) | Aguarda |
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
| 3 | [BASE-05](#base-05) · [HIS-01](#his-01) |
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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Descreva campanha, morador persistente, instituição, época e observador. Compare as regras D-09 a D-21 nas duas modalidades e separe fato público, conhecimento privado e relato. Explicite os parâmetros iniciais da vila.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/architecture/village.md com matriz por modo e dois exemplos narrados de uma cobrança. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Cobrança sem jogador.
- Relato pedido dez anos depois.
- Premissa textual tentando fixar um resultado.

## Critérios de aceite

- [ ] Cada autoridade de escrita aparece uma vez e o mundo progride sem modelos.
- [ ] Cada uma das 20 escolhas aponta a uma evidência futura e a um limite.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inventarie formatos, versões, hashes e sementes do acervo. Separe os controles determinísticos das métricas exploratórias e escolha casos de retratação, promessa e atuação manual.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

Manifesto em eval/legacy/ e roteiro de conferência da revisão histórica. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Repetir uma sessão gravada.
- Abrir registro de outra versão.
- Conferir segredo ouvido por partes.

## Critérios de aceite

- [ ] Mesma versão reproduz todos os casos catalogados sem rede.
- [ ] Versão incompatível produz diagnóstico sem sobrescrever o original.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina máquina de referência, aquecimento, repetições, perfis de densidade e horizontes. Separe tempo do motor, diagnóstico, persistência e apresentação. Meça limites por campanha em vez de extrapolar os 16 ms da cena.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

docs/engineering/village-performance.md e ficha de orçamento com responsáveis e unidades. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Vila ociosa e dia de feira.
- Reabertura após dez anos.
- Execução interrompida por memória.

## Critérios de aceite

- [ ] Ficha distingue média, p95, pico de memória, bytes por ano e tempo de retomada.
- [ ] Define como congelar os limites com o piloto antes do ensaio final.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Formule hipóteses sobre trabalho, riqueza, moradia, população e tecnologia. Delimite períodos, denominadores, mecanismos rivais, separação de dados e desfechos que enfraqueceriam cada hipótese.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mapeie todas as importações e entradas de campanha. Impeça que o novo ciclo consuma a porta de IA, a prosa ou o cache. Preserve a entrada textual do ambiente histórico sob seu contrato anterior.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

Teste de fronteira em scripts/ e caso de controle com adaptador que falha se consultado. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Rodar sem chave.
- Alternar narrador falso durante replay.
- Tentar aplicar legenda como ação.

## Critérios de aceite

- [ ] Zero chamadas de modelo em criação programada, evolução e reprodução da vila.
- [ ] O modo histórico ainda aceita suas gravações e o teste detecta uma dependência proibida.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Dê IDs estáveis a pessoas, domicílios, lugares e fatos. Converta datas em instantes inteiros com calendário declarado. Separe idade cronológica de rótulo de apresentação.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Tipos, esquemas e conversores de tempo com casos de referência para 50 anos. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Virada de ano.
- Aniversário na fronteira do dia.
- Dois homônimos em famílias diferentes.

## Critérios de aceite

- [ ] Conversão de ida e volta preserva a data em todo o horizonte.
- [ ] IDs nunca são reaproveitados e instantes inválidos retornam erro tipado.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Defina subfluxos reprodutíveis por campanha, domínio e evento estável. Registre propósito, intervalo e resultado. Isole choques externos de decisões individuais em experimentos pareados.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Extensão versionada do sorteador e vetores de referência. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mudar ordem de cadastro.
- Inserir observação passiva.
- Alterar só uma decisão mantendo a chuva.

## Critérios de aceite

- [ ] Nada observacional consome sorteios.
- [ ] Mesmo conjunto independente gera as mesmas sequências em ordem de iteração oposta.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Defina prioridade explícita, desempate por identidade e revisão da agenda. Pule intervalos sem mudança observável. Controle cascatas no mesmo instante com diagnóstico da origem.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Fila pura, protocolo de cancelamento e exemplos de desempate. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Vencimento simultâneo a uma transferência.
- Cancelar alarme duas vezes.
- Evento que se agenda sem avançar.

## Critérios de aceite

- [ ] Reagendamento invalida a entrada antiga.
- [ ] Toda cascata termina ou devolve erro reproduzível antes de publicar estado parcial.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Separe intenção, verificação de pré-condições e aplicação indivisível. Revalide a segunda ação quando a primeira consome um recurso. Relacione cada efeito às suas causas anteriores.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Redutor de transações, identificador idempotente e registro causal. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas reservas do último quarto.
- Reapresentar uma compra.
- Falha no último efeito da transação.

## Critérios de aceite

- [ ] Cada recurso exclusivo tem no máximo um novo titular por operação válida.
- [ ] Falha mantém o estado anterior e informa o conflito sem consumir efeitos duplicados.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Integre agenda, decisões e horizontes. Separe pausa do operador, término do intervalo, ausência de eventos e falha. Compare saltos com uma implementação de referência de passos curtos.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

API de avanço puro, contadores passivos e cenário de um mês. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Um dia em quatro avanços.
- Ano vazio.
- Interrupção no meio de eventos simultâneos.

## Critérios de aceite

- [ ] Avanço integral e dividido produzem o mesmo estado e histórico causal.
- [ ] Nenhum evento posterior ao limite é consumido.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Modele fato ocorrido, autoria, participantes, causas, direitos de leitura e projeções privadas. Separe os diagnósticos técnicos. Garanta encadeamento temporal com vínculos entre gerações.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Formato canônico do arquivo e esquema de projeções com versão. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Fato sem testemunha.
- Mesma causa em dois desfechos.
- Referência circular malformada.

## Critérios de aceite

- [ ] Toda referência aponta para evento já consolidado.
- [ ] Um observador parcial recebe somente atributos autorizados.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Capture estado, relógio, agenda, sorteios, versões e posição do registro. Reaplique só o trecho posterior. Defina assinatura canônica e verificação por segmento.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Codec de instantâneos, política de compatibilidade e arquivo de exemplo. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Reabrir no aniversário.
- Corromper um segmento.
- Abrir com versão desconhecida.

## Critérios de aceite

- [ ] Reprodução integral e retomada convergem ao mesmo hash e próximo sorteio.
- [ ] Corrupção identifica o primeiro segmento inválido e preserva o último íntegro.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente gravação local em blocos com tamanho verificado, índice atômico, revisão esperada e confirmação. Diferencie arquivo histórico, projeção privada e cache de apresentação.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Rotas locais, repositório de blocos e guia de recuperação em docs/engineering/. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Queda entre bloco e índice.
- Dois escritores na mesma revisão.
- Carga que supera 32 MiB no total.

## Critérios de aceite

- [ ] Leitor sempre encontra a última revisão completa.
- [ ] Retomar envio evita duplicatas e respeita limite por requisição sem registrar conteúdo sensível.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique ancestral, posição de corte e política das sementes. Preserve a parte comum somente para leitura. Reabra ramos em ordens opostas e detalhe a origem de cada um.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inicialize parentes, casas, oficina e praça com vínculos explicitamente declarados. Distinga estar presente, residir, ser proprietário e poder entrar. Use IDs estáveis para conhecidos ausentes.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Agende jornada, visita, descanso e lazer. Separe autorização de entrada, presença e atenção. Modele mudança de local como evento lógico com tempo de indisponibilidade configurável.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Adapte o elenco pequeno a uma reunião local. Isole premissas da grade. Converta atos, silêncios e saídas em fatos temporais, preservando vínculos de quem não participou. Intercale eventos externos durante falas longas.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Adaptador puro de encontro e contrato de projeção de participantes. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Terceiro entra após sussurro.
- Interromper conversa por urgência.
- Nove pessoas em um local.

## Critérios de aceite

- [ ] Nenhum ausente vira ouvinte por pertencer à vila.
- [ ] Limites de elenco têm política visível de grupos e atenção sem descartar moradores.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina unidades inteiras, lançamentos correspondentes, reserva e liquidação parcial. Registre origens e destinos inclusive para produção e perda. Faça o primeiro empréstimo e seu vencimento.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Razão de recursos e consulta de saldo por pessoa ou família. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Pagamento parcial.
- Dois pagamentos simultâneos do saldo final.
- Perda de alimento reservado.

## Critérios de aceite

- [ ] Saldos fecham por recurso e fonte.
- [ ] Reaplicação de um pagamento preserva saldo e obrigação.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Dê a uma casa proprietário, ocupantes, direitos vigentes, custos e capacidade. Permita convite, coabitação, mudança, saída voluntária e expulsão segundo regras locais explícitas.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Registro de direitos por período e transições de ocupação. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Vender casa ocupada.
- Expulsão solicitada sem poder para isso.
- Mudança com dependentes.

## Critérios de aceite

- [ ] Transferência preserva os direitos ainda válidos.
- [ ] Quem perde moradia continua existindo com situação e alternativas observáveis.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Monte alternativas compatíveis com renda, horários, cansaço, presença dos amigos e preferências. Defina as primeiras rotinas de trabalho, refeição e lazer sem prescrever uma ocupação universal.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Escolha diária mínima e demonstrativo de tempo, renda e despesas. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dia livre com amigos ausentes.
- Hora extra contra descanso.
- Entrada proibida em local de lazer.

## Critérios de aceite

- [ ] Tempo disponível fecha por dia e renda exige atividade ou origem prevista.
- [ ] O diário permite identificar o custo da alternativa preterida.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Execute dois lares com uma casa alugada, um empréstimo e um encontro. Compare renda pontual e atrasada. Admita renegociação, atraso, ajuda, mudança ou permanência se explicáveis.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Caso eval/village/first-month e relatório causal com duas ramificações. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- 30 dias sem operador.
- Carregar no dia 15.
- Trocar apenas a data de pagamento.

## Critérios de aceite

- [ ] Evidência liga cada saldo, domicílio e crença final a eventos válidos.
- [ ] Retomada e execução direta coincidem sem IA e o ramo alternativo preserva o prefixo.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Associe nascimento, idade e capacidades funcionais à evolução do morador. Preserve o rótulo estético das campanhas históricas. Defina dependência de cuidados e mudanças graduais por idade.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Conecte rotinas a recursos consumidos, recuperação e primeiro limiar de urgência. Compare um período contínuo com o mesmo tempo em pequenas partes. Preserve a precisão inteira.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Trate doença, lesão, incapacidade, cuidados disponíveis e histórico de hábitos em estados funcionais abstratos. Defina efeitos sobre trabalho, convívio e autonomia sem simulação de órgãos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Separe ascendência, vínculos legais, adoção, convivência e cuidado. Combine predisposições com variação individual reproduzível. Declare o que não pode ser inferido de ascendência.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Use parâmetros abstratos por estágio e contexto. Registre início, curso, desfecho e demandas de cuidado. Atribua identidade, responsáveis e lar à criança sem depender de um único arranjo familiar.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Defina riscos condicionais por estado e intervalo. Consolide o instante da morte uma vez, encerre ações, mantenha memórias de terceiros e encaminhe bens e dependentes a pendências identificadas.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Consulte os contratos e as evidências das dependências.

## Escopo

Acompanhe dez anos de uma família e inclua controles dirigidos de nascimento, incapacidade e morte. Separe eventos forçados para verificação dos observados livremente. Confira o estado antes da sucessão.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Livro demográfico por ano e caso de retomada entre gerações. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Família sem filhos.
- Casa com três gerações.
- Reabertura após perda de cuidador.

## Critérios de aceite

- [ ] População final fecha por origem e saída a cada ano.
- [ ] Pendências familiares sobrevivem ao replay e toda ação tem autor vivo no instante.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Mantenha fatos íntegros no arquivo. Dê a cada pessoa cópias parciais com fonte, fidelidade, importância e esquecimento. Preserve referências antigas necessárias a obrigações.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Índice de episódios privados e leitor de fatos históricos por permissão. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ultrapassar as 50 lembranças de transição antigas.
- Esquecer detalhe de uma dívida.
- Reabrir episódio de infância.

## Critérios de aceite

- [ ] Esquecimento individual preserva arquivo e dívida.
- [ ] Resumo de memória não revela autor oculto nem outras versões privadas.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Estenda a revisão por fonte a eventos da vila, distinguindo mentira, equívoco, observação e rumor. Propague a origem de um relato sem expor identidades desconhecidas ao ouvinte.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Regras de concorrência de versões e rastros privados de confiança. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Notícia volta à origem.
- Só um irmão recebe a correção.
- Duas fontes de força equivalente.

## Critérios de aceite

- [ ] Eco não multiplica evidência independente.
- [ ] Correção afeta apenas quem teve acesso e o empate preserva dúvida.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Conecte emoção a causa, pessoa ou situação. Defina acúmulo, recuperação, expressão observável e sobrecarga. Recalibre as taxas breves da cena para intervalos longos.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Curvas inteiras versionadas e exemplos de recuperação por atividade. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Medo antes de dormir.
- Conflito com uma pessoa entre três.
- Segunda ofensa durante recuperação.

## Critérios de aceite

- [ ] Decaimento preserva limites e equivalência temporal.
- [ ] Quem nota tensão não recebe a lembrança privada associada.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Combine predisposição, educação, hábitos, modelos sociais observados e experiências acumuladas. Diferencie tendência de mudança persistente e deixe auditável a janela de formação.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe valor de troca, utilidade, apego, dever e identidade. Permita importância alta acompanhada de raiva ou pouca confiança. Conserve o vínculo afetivo após venda ou morte.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Consulta de motivos por pessoa e objeto e histórico de variação. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Anel barato de família.
- Casa já vendida.
- Pai amado e pouco confiável.

## Critérios de aceite

- [ ] Preço e apego variam independentemente.
- [ ] Mudança relevante aponta para experiências do próprio personagem.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele abrigo, privacidade, estabilidade, autonomia, prestígio e comparação com conhecidos. Permita desejar comprar, alugar, dividir ou abandonar uma casa. Separe preferência duradoura da carência atual.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione interesse adquirido, tédio, disponibilidade, renda e companhia. Inclua atividades gratuitas, hobbies a sós e convites. Defina como surgem gostos e quando se perde o interesse.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Consulte os contratos e as evidências das dependências.

## Escopo

Agende lembranças por saliência, pendência, estresse e intervalo. Dê à reflexão custo e possibilidade de terminar sem mudança. Separe recordar uma hipótese e receber nova evidência.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente hipóteses sobre crenças alheias com profundidade e confiança variáveis. Separe perspicácia, inteligência e autoconfiança. Defina limite de nós, descarte e incerteza ao atingir o limite.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Combine necessidades, sonhos, compromissos e prazos. Defina como iniciar, suspender, substituir e abandonar um objetivo. Registre o custo de adiar ou não agir.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Simule encadeamentos curtos de ações possíveis e respostas esperadas. Limite alternativas, profundidade e custo por importância e condição da pessoa. Inclua espera como opção explícita.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Estime probabilidades percebidas com inteligência e experiência. Pondere efeitos sobre pessoas e bens valorizados. Modele tolerância, coragem, pressão, paralisia e impulsividade separadamente. Registre pesos e sorteio.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Distinga convicção moral de impossibilidade física. Modele resistência, conflito, exceção, culpa e reparação. Compare necessidade extrema e recompensa comum mantendo oportunidades equivalentes.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Encadeie meios conhecidos, pré-condições, custo e prazo. Reavalie após notícia ou falha. Permita desistir e escolher um objetivo diferente sem conhecer o mapa global de possibilidades.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Planejador limitado e explicação do último plano abandonado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Aprendiz busca emprego.
- Credor nega recurso necessário.
- Duas metas pedem o mesmo bem.

## Critérios de aceite

- [ ] Nenhum passo executa sem revalidar o mundo real.
- [ ] Plano interrompido libera reservas e conserva a experiência da falha.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Diferencie observação, ensino, tentativa, equívoco e esquecimento. Registre quem pode ensinar e qual parte foi observada. Permita o desaparecimento de uma prática sem transmissão.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Represente pedido, quantidade, prazo, destinatário, intenção, omissão e versões percebidas. Separe promessa, mero relato e transferência efetivada. Preserve a possibilidade de silêncio.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione versões, dívida moral, promessas e reputação com duração em calendário. Modele testemunhas, mediação, recusa e perdão sem restaurar confiança automaticamente. Preserve limites de contato.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Consulte os contratos e as evidências das dependências.

## Escopo

Compare famílias com a mesma condição presente e diferenças passadas isoladas. Observe primeiro desvio, alternativa disponível, inação e eventos tardios. Inclua um controle sem acesso ao fato.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina unidades, estado de conservação, qualidade, autor, titulares e histórico de cada bem relevante. Permita dividir e somar recursos fungíveis compatíveis sem criar matéria.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Declare receitas, capacidade, sazonalidade, rendimentos, desperdício e fontes naturais. Reserve e consuma insumos conforme cada operação. Registre produto, perda e tempo empregado.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Crie oferta de trabalho, jornada, salário combinado, atividade executada, falta e saída. Separe conta da oficina e orçamento familiar. Registre remuneração devida quando faltar caixa.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente propostas de compra e venda com estoque, reserva de fundos, prazo e informação local. Registre preço realizado separadamente de expectativa e preço pedido. Especifique desempate.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Mercado de grãos com extrato de operações e ofertas vencidas. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mercado sem vendedores.
- Empate pelo último lote.
- Proposta acima do saldo.

## Critérios de aceite

- [ ] Toda venda transfere moeda e quantidade uma vez.
- [ ] Dias sem negócio conservam ausência de preço observado.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue objetivos materiais à renda, à poupança e à distribuição dentro da casa. Admita desacordo sobre prioridades, bens compartilhados e sacrifício por dependentes.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Registre credor, objeto, termos, risco percebido, vencimento, garantias, cobrança, quitação e renegociação. Separe reputação de prova do contrato e obrigação financeira de compromisso afetivo.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele venda, doação, aluguel, deterioração e disputa. Permita que uma pessoa conserve o uso enquanto outra herda ou compra. Preserve proveniência e afeto individual.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inventarie bens, passivos, dependentes, copropriedade e regras locais aplicáveis na data. Deixe disputas abertas quando a norma for insuficiente e registre a custódia provisória.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Consulte os contratos e as evidências das dependências.

## Escopo

Siga renda, consumo, produção, dívida, saúde, lazer e transferência geracional. Confronte os totais anuais com a soma de eventos. Reproduza a venda do moinho sob duas perspectivas.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Relatório de balanço anual, trajetórias da família e primeira divergência do par. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Fechar dez balanços.
- Reiniciar após venda.
- Alternar apenas acesso do irmão à cláusula.

## Critérios de aceite

- [ ] Zero resíduos de recursos sem origem e destino.
- [ ] O observador consegue distinguir preço, motivos privados e crença do irmão.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue práticas a grupos, cuidadores e exemplos observados. Modele adesão privada, conformidade pública, prestígio, medo de sanção e dissenso. Permita grupos com normas conflitantes.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe afeto, convivência, acordo, parentesco e direito de ocupação. Modele compromisso, união, separação, cuidado compartilhado e retorno segundo disponibilidade e regras do cenário.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Crie papéis, jurisdição, obrigações, representação, apoio e recursos para fazer cumprir decisões. Registre obediência, contestação e custo. Permita que uma ordem falhe.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele designação, herança de funções, eleição, apoio, vazio de autoridade e mudança de norma. Permita interpretação posterior como dinastia, conselho ou outro arranjo sem consultar o SOM.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Associe contribuinte, base de cálculo, cobrador e caixa público. Permita atraso, contestação, desvio registrado e gasto coletivo com benefício desigual. Inclua prestação de contas local.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Declare técnicas possíveis, pré-requisitos, custo de aprender e vantagem local. Separe descoberta, conhecimento, acesso ao equipamento e uso. Permita melhoria, recusa e esquecimento.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare o uso de um moinho familiar e compartilhado, alterando um único fator em cada par. Siga emprego, tempo livre, preços e poder de negociação até o primeiro efeito indireto.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Gere pessoas, famílias, moradias, idades, ocupações e recursos a partir de parâmetros validados. Produza configurações de 100 e 300 habitantes iniciais. A população seguinte decorre de eventos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Evite materializar relações entre todos os pares. Use índices por local, família, notícia e vencimento. Preserve os habitantes isolados e compare com uma busca integral em conjuntos pequenos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Execute cenários de baixa e alta atividade. Decomponha custo de calendário, percepção, decisão, memória, arquivo, retomada e navegador. Fixe metas e ambiente antes da validação de 50 anos.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Relatório do piloto com distribuição, metas versionadas e conjunto reservado. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- 100 e 300 habitantes.
- Dia de crise.
- Ramo restaurado no sexto mês.

## Critérios de aceite

- [ ] Medições discriminam custo real por ano e por evento com e sem diagnóstico.
- [ ] Orçamento para tempo, memória, disco e retomada registrado antes da reserva.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Ofereça configuração manual, semente, avanço por data, pausa, cancelamento e retomada. Exponha progresso, última data confirmada e problemas de validação. A execução longa deve permitir interação.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue decisões, lembranças, expectativas, transferências e efeitos por uma linha do tempo navegável. Diferencie versão pessoal, fato consolidado e hipótese. Permita voltar ao último ponto de concordância de dois ramos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Mostre população, renda, riqueza, preços, trabalho, lazer e moradia com denominadores, lacunas e filtros temporais. Permita investigar famílias participantes de um agregado. Exporte um resumo sem dados privados.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Resolva entrada, saída, visitas longas e retorno entre vila e exterior delimitado. Integre sucessão, reprodução, emprego, inovação e vida familiar. Use fluxos explícitos para o exterior inicial.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique o protocolo congelado a cenários iniciais de 100 e 300 habitantes. Compare continuidade, pontos de restauração, diagnóstico e o custo da primeira e última década. Identifique saídas naturais e cortes técnicos.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Matriz de desempenho e invariantes com recibos de execução e reprodução. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Retomar nos anos 10 e 49.
- Campanha sem narrativa.
- Expansão além da população inicial.

## Critérios de aceite

- [ ] As execuções de referência chegam ao ano 50 com balanços fechados e hashes reproduzidos.
- [ ] Recursos cabem nas metas publicadas e restrições demográficas são relatadas.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Copie o mesmo início. No ano 10 disponibilize somente a um ramo uma nova técnica de moagem. Use sementes pareadas e choques externos equivalentes. Analise adoção, preços, horas, moradia e concentração patrimonial.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Relatório do moinho, pares reproduzíveis, distribuição dos efeitos e três trajetórias contrastantes. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Controle sem inovação.
- Técnica recusada.
- Repetição com moinho comunitário.

## Critérios de aceite

- [ ] Antes da intervenção não há divergência causal.
- [ ] Cada conclusão separa acesso, adoção e impacto com incerteza e admite resultado nulo.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/engineering/evaluation.md, docs/engineering/village-performance.md, apps/web/src/. Consulte os contratos e as evidências das dependências.

## Escopo

Reúna evidências do mês, da década e dos 50 anos. Escolha histórias sem conhecer o ramo, peça avaliação de causalidade sem prosa e mostre as falhas. Delimite o que está demonstrado para o uso seguinte.

Mantenha esta entrega independente de escala planetária, treino de redes e apresentação por modelos.

## Entregáveis

Parecer da vila em docs/evaluation/ com escopo aprovado, pendências e instruções de reprodução. Área prevista — apps/web/, apps/server/, packages/engine/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- História sem explicação suficiente.
- Análise humana ausente.
- Revisão de um ano crítico no navegador.

## Critérios de aceite

- [ ] O parecer distingue execução, plausibilidade e avaliação pendente.
- [ ] A passagem à expansão exige invariantes aprovadas, orçamento atendido e classificação das ressalvas, com cada alegação de credibilidade limitada à evidência obtida.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Defina narrador histórico, biografia individual e fala no instante do fato. Filtre causa, intenção, lembrança e segredo antes de montar qualquer pedido. Permita escolher a data de corte.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Prepare perguntas fechadas sobre sucessão, legitimidade, trabalho, rito e relações. Valide rótulo, distribuição e insuficiência de evidência. Mantenha papéis genéricos no código e identificadores de modelo na configuração.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Classificador systemOne no servidor, rubrica e exemplos de classes concorrentes. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Conselho limita herança.
- Regime desconhecido.
- Resposta incompleta ou com probabilidade inválida.

## Critérios de aceite

- [ ] O classificador devolve rótulo justificado por referências ou abstenção.
- [ ] Nenhum resultado altera direitos, atos, sorteios ou parâmetros culturais.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique ramo, versão da projeção, conjunto de fatos, período, perspectiva, pergunta, modelo e revisão. Preserve resultados antigos separadamente. Evite chamadas repetidas para o mesmo pedido.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Cache local de interpretações com origem e invalidação explícita. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Segunda leitura idêntica.
- Mesmos fatos sob testemunha diferente.
- Mudança de pergunta no mesmo ano.

## Critérios de aceite

- [ ] Acerto compatível não chama a porta nem duplica custo.
- [ ] Trocar qualquer fronteira relevante evita reaproveitamento indevido.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Dê ao modelo de texto apenas a projeção permitida, a leitura disponível e a voz. Preserve gesto registrado, mentira deliberada, incerteza, quantidade e prazo. Disponibilize fala pronta quando falhar.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Selecione episódios por época, personagem e vínculos causais. Resuma trechos longos em ordem. Mantenha versões incompatíveis atribuídas, intervenções do observador identificadas e períodos desconhecidos visíveis.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Exponha período, observador, prévia do conteúdo permitido, custo conhecido e limite de gasto. Preserve a operação local sem chave. Registre recusas e interrupções sem exibir segredos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Compare campanhas idênticas com nenhuma leitura, leitura frequente, erro e troca de modelo falso. Revise cegamente as falas NPC separadas das entradas humanas e a coerência de relatos contraditórios.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Matriz de não interferência e rubrica de leitura humana em docs/evaluation/. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Modelo devolve instrução indevida.
- Repetir em dois ramos.
- Classificar após o fim da campanha.

## Critérios de aceite

- [ ] Mesmos hashes, agendas e próximos sorteios em todos os modos.
- [ ] Zero divulgação indevida nos controles e resultado humano separado de validação automática.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Use docs/planning/deep-research.md com o índice do DAG. Se houver relatório externo, confira-o nas fontes. Caso contrário, investigue as perguntas priorizadas. Classifique cada resposta por qualidade da evidência e vincule cada proposta de alteração aos consumidores afetados.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Matriz de evidências, hipóteses refutáveis e proposta de mudanças por ID em docs/planning/research-findings.md. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Revise os casos no documento e aponte a seção que resolve cada um.

- Fórmula só descrita em wiki.
- Fonte contradiz relato de desenvolvedor.
- Tarefa afetada já tem consumidores.

## Critérios de aceite

- [ ] Cada recomendação tem origem, confiança, alternativa barata e teste que pode refutá-la.
- [ ] Mudanças sugeridas em dependências preservam DAG e decisões do maintainer.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Identifique séries demográficas, econômicas, políticas e de tempo de trabalho por sociedade e época. Registre origem, cobertura, incerteza, direitos de uso e termos de redistribuição. Identifique populações omitidas.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina períodos, deflatores quando pertinentes, faixas etárias, trabalho informal e incerteza documental. Separe treinamento, validação e reserva por grupos de histórias, locais e tempo antes do ajuste.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Conversores versionados e manifesto de partições com exemplos sintéticos. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Moedas não comparáveis.
- Dois nomes da mesma região.
- Valor ausente contra valor zero.

## Critérios de aceite

- [ ] Cada transformação é reproduzível e conserva a origem.
- [ ] Histórias correlacionadas ficam na mesma partição e a reserva permanece fechada.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare mecanismos de preços, estrutura familiar, saúde, trabalho, distribuição de riqueza e mobilidade em condições iniciais documentadas. Prepare controles simples, cenários sem mudança e limites físicos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Priorize parâmetros por sensibilidade, teste interações e retire mecanismos isoladamente. Compare várias sementes e regiões. Registre conjuntos alternativos que explicam os mesmos dados e reserve hipóteses não identificáveis.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/evaluation.md, docs/planning/village-vision.md. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique o perfil congelado à reserva histórica. Compare distribuições, durações, taxas condicionais e dependência entre séries. Registre eventos plausíveis mas raros e exemplos em que a hipótese falha.

As conclusões ficam fora das regras ativas até uma proposta separada de calibração.

## Entregáveis

Parecer por mecanismo, cobertura, limites de generalização e plano de reversão. Área prevista — docs/planning/, docs/engineering/, docs/evaluation/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Período inédito.
- Sociedade com costume alternativo.
- Série curta com alta incerteza.

## Critérios de aceite

- [ ] Parecer informa desempenho e incerteza contra a referência sem exigir datas idênticas.
- [ ] Uma hipótese negativa ou inconclusiva não vira parâmetro promovido.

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

[Extrair pares entre estado inicial e resultado municipal](<docs/planning/prompts/APR-01.md>) · [Voltar a P11](#p11) · Depende de [VIL-07](#vil-07), [HIS-05](#his-05)

<details>
<summary>Abrir o prompt de APR-01 com escopo, testes, aceite e bloqueios</summary>

```markdown
# APR-01 — Extrair pares entre estado inicial e resultado municipal

Execute apenas APR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — VIL-07, HIS-05
- **Branch** — `feat/apr-01-derive-multiscale-learning-examples`
- **Título do PR** — `feat(eval): derive multiscale learning examples`

## Objetivo

Extrair pares entre estado inicial e resultado municipal. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina janelas, episódios completos e resumos com estoques, fluxos, redes, choques e direitos. Diferencie histórico direto e reconstruído. Separe famílias de sementes, incluindo ramificações e derivados.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Conjunto de aprendizado versionado e ficha de procedência por janela. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Duas cópias do mesmo ramo.
- Fim de período incompleto.
- História reconstruída marcada como direta.

## Critérios de aceite

- [ ] Cada exemplo aponta à execução que o originou.
- [ ] Nenhum derivado da reserva aparece em treino e os históricos reconstruídos são identificáveis.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare persistência, taxas por grupo e distribuições condicionais simples. Respeite população exposta, capacidade, saldos, dependência entre eventos e transições impossíveis. Defina incerteza fora do suporte.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare a referência com alternativas justificadas pela pesquisa, inclusive perceptron multicamadas se houver evidência e dados. Avalie erros conjuntos, caudas, velocidade, memória e deriva em horizontes compostos. Admita manter a regra simples.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Experimento reprodutível, ficha do candidato e decisão por domínio. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mesmos dados para todos os candidatos.
- Choque raro na reserva.
- Queda de precisão ao repetir janelas.

## Critérios de aceite

- [ ] O vencedor respeita restrições duras e orçamento medido.
- [ ] Relatório explica ganhos frente à referência ou recomenda conservá-la.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina formato e assinatura de versão, domínio de validade, algoritmo de amostragem, limites numéricos e retorno seguro. Para rede candidata, avaliar representação inteira e paridade antes de permitir uso. Mantenha pesos externos fora do Git.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/deep-research.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Consulte os contratos e as evidências das dependências.

## Escopo

Recolha local opcional, treino periódico fora da campanha e ensaio de candidato em cópia independente. Registre versões, diferenças por grupo, regressões, decisão de promoção e caminho para restauração.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione localidades, unidades políticas e direitos sem exigir coordenadas. Modele residência, presença temporária, moeda, bens e obrigações intermunicipais. Defina o que é contado uma única vez.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Consulte os contratos e as evidências das dependências.

## Escopo

Feche o calendário até a data de saída. Grave estado detalhado recuperável, distribuições condicionais, elegibilidade inicial, acordos e fatos conhecidos externamente. Reserve pendências que cruzam a data.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Pacote de saída versionado e resumo verificável por recomposição imediata. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Trocar foco no vencimento.
- Sair durante uma gestação.
- Cidade sem habitantes.

## Critérios de aceite

- [ ] Resumo confere com o arquivo detalhado e a saída não sorteia biografias futuras.
- [ ] Pendências continuam identificáveis fora do foco.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Consulte os contratos e as evidências das dependências.

## Escopo

Aplique a política congelada a nascimentos, mortes, uniões, produção, consumo e mudanças sociais. Construa restrições de viabilidade por período, grupo e saldo. Reserve margens para fatos já comprometidos.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Executor agregado e certificado de totais por janela. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Mais divórcios que uniões disponíveis.
- Falta generalizada de alimento.
- Choque durante janela curta.

## Critérios de aceite

- [ ] Resultados incompatíveis são recusados antes de se tornarem fatos.
- [ ] Uma janela sem interação externa deixa os envolvidos individuais em aberto até o retorno.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Consulte os contratos e as evidências das dependências.

## Escopo

Consolide expedição, trânsito e recebimento por um mesmo identificador. Preserve cidadãos que passaram ao foco, bens únicos e compromissos externos. Separe notícia falsa de fato real e de soma regional.

Atribua somente as identidades já obrigatórias no intercâmbio entre localidades. Deixe o restante para a volta.

## Entregáveis

Diário de fronteira com correlação de eventos e projeções por observador. Área prevista — packages/engine/src/ e eval/scales/region/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Migrante chega antes da notícia.
- Venda de bem único à distância.
- Mercadoria perdida em trânsito.

## Critérios de aceite

- [ ] Cada fluxo tem origem, destino, tempo e saldo conciliados.
- [ ] Somente fatos cruzados que exigem identidade são fixados sem inventar a biografia ausente.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue tributos, serviços, recursos, autoridade e decisões de construção de novas localidades. Distribua custos entre participantes e permita fracasso, dissenso ou abandono. Registre quem recebeu notícias dessas ações.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/engineering/historical-validation.md, packages/engine/src/session/. Consulte os contratos e as evidências das dependências.

## Escopo

Construa região pequena toda detalhada e uma réplica com parte agregada. Use mesmos choques e várias durações. Compare margens, distribuições conjuntas, caudas, raridade e custo do modo reduzido.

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

Classificar fatos fixos e variáveis do intervalo. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reúna marco de saída, compromissos, saldos por janela, pessoas conhecidas, eventos externos e limites físicos. Separe fato, alegação, estimativa e campo ainda livre. Ordene restrições pela data em que passam a valer.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Grafo de restrições por intervalo e relatório de incompatibilidades mínimas. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois relatos incompatíveis.
- Pessoa comprovadamente em outro lugar.
- Óbito registrado antes de uma compra.

## Critérios de aceite

- [ ] Alegações contraditórias podem coexistir sem transformar ambas em verdade.
- [ ] Um fato fixo só admite trajetórias compatíveis.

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

Atribuir eventos de vida à população elegível. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Distribua eventos entre pessoas respeitando cronologia, vínculos, períodos de exposição, nascimentos, migrações e dissoluções de uniões. Pondere por experiências e registre a amostragem condicionada.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Reconstrução demográfica com prova de compatibilidade por indivíduo e período. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- 120 divórcios com elegibilidade suficiente.
- Mesma cota impossível.
- Pessoa conhecida reaparece viva em outra cidade.

## Critérios de aceite

- [ ] Todos os totais válidos fecham e toda mudança tem participante elegível.
- [ ] Caso impossível conserva o estado de saída sem fabricar habitantes.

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

Reconstruir empregos, moradias e circulação de bens. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue jornadas, produção, contratos, empréstimos, sucessões e transferências aos moradores válidos de cada período. Mantenha recursos agrupados e bens singulares sob rastreio individual.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Histórico patrimonial e conciliação de fluxos por lar. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Casa ocupada vendida durante ausência.
- Ferramenta enviada à cidade observada.
- Herança entre dois nascimentos.

## Critérios de aceite

- [ ] Toda operação preserva direitos, tempo e origem dos recursos.
- [ ] A soma de operações fecha com os totais publicados para cada janela.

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

Recompor o cotidiano e a vida mental. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Preencha rotinas, encontros, lazer, repouso, conflitos, pensamentos, afetos e aprendizagem com o mesmo repertório da cidade direta. Respeite o que era conhecido no instante e as oportunidades anteriores aos grandes eventos.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Cronologia diária e memórias reconstruídas com origem identificável pelo diagnóstico. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Separação precedida de convivência.
- Discussão sem testemunha.
- Longo período sem crise.

## Critérios de aceite

- [ ] Cada dia de cada pessoa viva é recuperável com atividades e intervalos justificados.
- [ ] Consequências mentais seguem experiências anteriores e a projeção pessoal não recebe o futuro.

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

Reexecutar e consolidar o retorno de forma atômica. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reaplique a sequência candidata com entradas condicionadas registradas e verificações das regras originais. Confira estados intermediários, totais, direitos e fatos fixados. Limite a busca e guarde rastros de conflito.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Validador cronológico, arquivo aceito e protocolo de falha recuperável. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Queda a um evento do fim.
- Mesmos saldos com ato proibido.
- Candidato válido só após subdividir.

## Critérios de aceite

- [ ] Uma única versão aceita torna-se história e permite reprodução exata.
- [ ] Exceder orçamento não publica versão parcial nem muda fatos conhecidos.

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

Permitir trocar de cidade e investigar a ausência. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Exiba data de saída, duração ausente, resultados agregados e progresso da reconstrução. Permita cancelar antes da consolidação. Marque procedência para o inspetor e restrinja a narrativa ao conhecimento cabível.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Fluxo local de ida, retorno, reabertura e inspeção de um dia antigo. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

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

Medir fidelidade com histórias ocultadas. Preencher vidas individuais compatíveis com o início, os totais e o que já foi observado, até o cotidiano.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/planning/deep-research.md. Consulte os contratos e as evidências das dependências.

## Escopo

Oculte dias, anos e décadas de vilas executadas diretamente. Entregue somente dados permitidos. Avalie invariantes, perfis individuais, redes, sequências de eventos, custo e divergências frente a uma atribuição simples.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Relatório cego por duração, grupo, custo e tipo de incompatibilidade. Área prevista — packages/engine/src/ e eval/scales/return/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Memórias antigas.
- Período de crise e migração.
- Dois passados diferentes igualmente válidos.

## Critérios de aceite

- [ ] Zero violação de fatos fixos ou de conservação e toda história aceita é reproduzível.
- [ ] Qualidade distribucional e cobertura são avaliadas sem exigir recuperar um único passado oculto.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele competências locais e regionais, territórios lógicos, alianças, mudança de fronteiras e dissoluções. Separe autoridade reivindicada de capacidade efetiva. Versione a atribuição dos indicadores históricos.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe decisão pessoal, restrição de liberdade, imposição institucional, apropriação de trabalho e resistência. Conserve vínculos familiares, agência e diferentes experiências. Represente pessoas por identidades próprias. Documente fontes incompletas e mudanças de regime.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele disputas, negociação, mobilização agregada, perda de trabalho, deslocamento, acordos e efeitos sobre famílias e instituições. Compare choque externo imposto e conflito gerado por decisões. Mantenha o escopo em consequências sociais.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Varie acesso à tecnologia, concentração de terra, coerção, legitimidade e choques separadamente. Observe sucessão, cooperação, resistência, desigualdade e queda de instituições com os rótulos narrativos desligados.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Séries pareadas e estudo de mecanismos alternativos com efeitos por grupo. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Tecnologia sob controle exclusivo.
- Autoridade perde apoio sem cair.
- Mesmo choque sob direitos distintos.

## Critérios de aceite

- [ ] Relatório separa condições iniciais e desfechos emergentes.
- [ ] Conclusões registram resultados negativos e sobrevivência de formas políticas diferentes.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Acompanhe trocas, conflitos, deslocamentos, mudança tecnológica e retornos de foco numa reserva de países. Exclua histórias reconstruídas da referência direta. Compare com série simples e limiares registrados.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele coortes populacionais, produção, recursos, difusão técnica e regimes de incerteza com dados de países certificados. Compare perfis explícitos e aprendidos com horizontes encadeados. Separe erro regional de erro mundial.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina calendários de países, transferências internacionais, migrações, circulação de inovação e choques compartilhados. Resolva simultaneidade por regras estáveis. Preserve saldo de mercadorias em viagem.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Retire a parte detalhada da base agregada antes do avanço. Sincronize fronteiras em marcos, desça restrições mundiais para regiões e consolide a recomposição local antes de trocar o foco.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Apresente população, período, procedência e incerteza de cada escala. Separe consultar um agregado e pedir reconstrução. Dê progresso, custo estimado quando disponível e cancelamento seguro.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare muitas sementes, choques, períodos e estruturas econômicas. Examine taxas, ordem de grandeza, correlações, duração de instituições, eventos raros e efeitos sobre grupos. Registre o custo de descer à cidade.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Defina criar, observar, avançar, propor uma ação tipada, restaurar e ramificar. Especifique relógio, limites, idempotência, erro e política de autoridade entre jogo hospedeiro e motor. Diferencie observador e participante.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Monte uma pequena interação em que um jogo hospedeiro consulta um NPC, propõe uma ação e volta após dias. Ofereça texto pronto ou narração opcional a partir do mesmo ato. Documente o caminho de integração para mods.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente um pacote declarativo com requisitos, custos, capacidades, transmissão e limites. Use magia de produção de alimento como exemplo original. Registre fontes explícitas e consequências sem dispor de texto executável.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Permita escolher período, núcleo familiar e perspectiva. Exporte cronologia, relações, capítulos e falas com fontes, hipóteses e licença do conteúdo fornecido. Permita edição autoral em cópia separada.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/overview.md, docs/architecture/ai-integration.md, packages/engine/src/index.ts. Consulte os contratos e as evidências das dependências.

## Escopo

Use uma promessa, uma herança e uma mudança de regime como fio comum. Compare o NPC, a crônica e o explorador de mundo antes e depois de uma troca de foco. Preserve liberdade de voz sem mudar o ocorrido.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente cópia local verificável, inspeção prévia, restauração em destino novo, migrações versionadas e compatibilidade entre campanha de conversa e vila. Preserve o original e documente limites de cada leitor.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Consulte os contratos e as evidências das dependências.

## Escopo

Liste dados locais, saídas autorizadas e superfícies de importação. Valide Host, Origin, esquemas, limites de tamanho e remoção de informações sensíveis dos registros. Inspecione o conteúdo enviado ao provedor apenas com uma porta falsa controlada.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Consulte os contratos e as evidências das dependências.

## Escopo

Compare experiências de acompanhar uma família, localizar causas, trocar foco e exportar. Separe avaliação de naturalidade, fidelidade factual, entendimento dos limites e uso por teclado. Não substituir a avaliação pendente do produto antigo.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Consulte os contratos e as evidências das dependências.

## Escopo

Repita os perfis de 100 e 300 habitantes e o maior domínio regional validado com alternância de foco. Injete interrupção, retome um ramo e repita com diagnóstico e narrativa falsa. Verifique escalada de custo por década.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Consulte os contratos e as evidências das dependências.

## Escopo

Prepare instalação limpa, guia de atualização, manifesto de dependências, licenças de dados, perfis opcionais e configurações sem segredos. Descreva versões incompatíveis, migração, suporte e retorno. Separe o pacote de exemplos do acervo privado.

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

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Consulte os contratos e as evidências das dependências.

## Escopo

Revise as 20 decisões e todos os marcos. Vincule PR, revisão, testes, replays, limitações, custo, rubricas e reversão. Separe capacidade entregue, hipótese reprovada e domínio sem evidência. Planeje o próximo ciclo de revisão.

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
