# Architecture Decision Records (ADRs)

Uma decisão arquitetural relevante fica registrada aqui. O ADR explica **por quê**, não apenas
**o quê**; o código explica o como.

## Vigentes

**Motor nativo.** O [ADR 0090](<0090-native-gpu-engine.md>) define a plataforma e o [ADR 0097](<0097-living-society.md>) orienta a prova de sociedade viva para jogos. O índice abaixo mantém as decisões da base TypeScript e as propostas de domínio da vila para rastrear os casos herdados.

| ADR | Título | Status |
| --- | --- | --- |
| [0090](<0090-native-gpu-engine.md>) | Motor Rust e simulação integral na GPU | Direção aceita em 22/12/2026. Qualificação pendente. |
| [0091](<0091-resident-scene.md>) | Encadear decisões de cena em uma alocação na GPU | Proposto em 23/12/2026. |
| [0092](<0092-private-jit-cache.md>) | Reaproveitar a compilação da GPU entre lotes do mesmo cliente | Proposto em 23/12/2026. |
| [0093](<0093-household-month.md>) | Conservar o calendário e os encontros do mês em uma revisão | Proposto em 23/12/2026. |
| [0094](<0094-mac-functional-check.md>) | Conferir os kernels no Mac antes do aceite na RTX | Aceito em 28/12/2026. |
| [0095](<0095-local-gpu.md>) | Executar na GPU disponível e qualificar cada plataforma | Direção aceita em 30/12/2026. Metal parcial no M1. |
| [0096](<0096-portable-qualification.md>) | Qualificar a execução por plataforma | Aceita em 30/12/2026. Recibos físicos v3. |
| [0101](<0101-authored-worlds.md>) | Separar a criação de mundos da execução local | Direção aceita em 01/01/2027. Implementação e provas pendentes. |
| [0100](<0100-society-pages.md>) | Páginas independentes para operações da sociedade | Aceita para FUT-01 no perfil Metal. |
| [0099](<0099-local-society-expansion.md>) | Desenvolver a sociedade local enquanto a portabilidade aguarda hardware | Expansão autorizada em 01/01/2027. |
| [0098](<0098-witnessed-credit.md>) | Avaliar uma promessa pelo que a testemunha soube | Regra local de FAL-03. |
| [0097](<0097-living-society.md>) | Simular uma sociedade viva para jogos | Direção aceita em 31/12/2026. O [ADR 0101](<0101-authored-worlds.md>) altera a retenção do histórico no modo adaptativo. |
| [0013](<0013-product-is-a-conversation-simulator.md>) | O produto é um simulador de fatias de conversa | Protótipo. Substituído por [0090](<0090-native-gpu-engine.md>) no motor nativo. |
| [0014](<0014-typescript-core-and-local-web.md>) | Núcleo em TypeScript puro, site web local e WebAssembly só sob medição | Protótipo. Substituído por [0090](<0090-native-gpu-engine.md>) no motor nativo. |
| [0015](<0015-ai-via-openrouter-without-local-models.md>) | IA via OpenRouter, sem modelos locais por agora | Aceito |
| [0016](<0016-engine-decides-models-translate.md>) | O motor decide; os modelos só traduzem | Aceito |
| [0017](<0017-determinism-replay-and-forced-paths.md>) | Determinismo, replay exato e forçar caminho | Aceito |
| [0018](<0018-tdd-and-gates-in-typescript.md>) | TDD e gates completos em TypeScript | Aceito; limiares alterados pela 0022 |
| [0019](<0019-licenses-in-the-typescript-project.md>) | Licenças do código, das dependências e dos modelos no projeto TypeScript | Aceito |
| [0020](<0020-base-tools-and-libraries.md>) | Ferramentas de base do monorepo TypeScript | Aceito |
| [0021](<0021-zod-for-schema-validation.md>) | Zod 4 é a biblioteca única de validação de esquema | Aceito |
| [0022](<0022-lean-tests-in-the-second-round.md>) | Testes enxutos na segunda rodada de construção | Aceito |
| [0023](<0023-perspective-and-report-source.md>) | Restringir detalhes e fonte por perspectiva | Proposto |
| [0024](<0024-short-social-repair-intentions.md>) | Retomar reparação conforme a oportunidade observada | Proposto |
| [0025](<0025-speaking-opportunities.md>) | Pesar oportunidades observadas de falar | Proposto |
| [0026](<0026-observed-report-echoes.md>) | Pesar ecos com a evidência do autor | Proposto |
| [0027](<0027-body-and-directed-reaction.md>) | Antecipar a urgência e recuperar reações dirigidas | Proposto |
| [0028](<0028-private-claim-revision.md>) | Rever versões com evidência privada | Proposto |
| [0029](<0029-selective-conversation-attention.md>) | Distribuir a atenção em conversas próximas | Proposto |
| [0030](<0030-forgiveness-and-social-commitments.md>) | Separar perdão, confiança e compromisso | Proposto |
| [0031](<0031-evidence-based-witness-mediation.md>) | Pesar intervenções por testemunhas | Proposto |
| [0032](<0032-directed-history-and-reunions.md>) | Usar histórico por interlocutor no reencontro | Proposto |
| [0033](<0033-village-and-world.md>) | Coordenar a vida de uma vila e separar sua narração | Proposto; contrato em [village.md](<../village.md>), medição em [village-performance.md](<../../engineering/village-performance.md>) e oráculo em [reconstruction-oracle.md](<../../engineering/reconstruction-oracle.md>) |
| [0034](<0034-village-civil-time-and-identities.md>) | Tempo civil versionado e identidade estável da vila | Proposto; implementação em [tempo civil e identidade estável](<../../engineering/village-time.md>) |
| [0035](<0035-village-addressed-draws.md>) | Sortear por endereço estável e isolar domínios da vila | Proposto; implementação em [sorteios endereçados](<../../engineering/village-draws.md>) |
| [0036](<0036-village-schedule.md>) | Ordenar eventos da vila por chave estável e invalidar revisões superadas | Proposto; implementação em [agenda lógica](<../../engineering/village-schedule.md>) |
| [0037](<0037-village-transactions.md>) | Resolver transações da vila de forma atômica e idempotente | Proposto; implementação em [transações da vila](<../../engineering/village-transactions.md>) |
| [0038](<0038-village-advance.md>) | Avançar a vila por saltos até um instante alvo | Proposto; implementação em [avanço da vila](<../../engineering/village-advance.md>) |
| [0039](<0039-village-archive-and-projections.md>) | Versionar fatos, cópias privadas e projeções da vila | Proposto; implementação em [arquivo da vila](<../../engineering/village-archive.md>) |
| [0040](<0040-village-foundation-and-households.md>) | Fundar moradores, domicílios e locais funcionais da vila | Proposto; implementação em [fundação da vila](<../../engineering/village-foundation.md>) |
| [0041](<0041-village-checkpoints.md>) | Versionar instantâneos e reaplicar o log por páginas | Proposto; implementação em [checkpoints da vila](<../../engineering/village-checkpoints.md>) |
| [0042](<0042-village-visits-and-local-encounters.md>) | Visitas, presença e encontros locais da vila | Proposto; implementação em [visitas da vila](<../../engineering/village-visits.md>) |
| [0043](<0043-village-ledgers.md>) | Escriturar recursos e obrigações financeiras da vila | Proposto; implementação em [livros da vila](<../../engineering/village-ledgers.md>) |
| [0044](<0044-village-life-stages-and-functional-capacity.md>) | Representar estágios de vida, capacidade funcional e datas aproximadas | Proposto; implementação em [estágios de vida](<../../engineering/village-life-stages.md>) |
| [0045](<0045-village-chunked-storage.md>) | Gravar histórias da vila em blocos canônicos recuperáveis | Proposto; implementação em [armazenamento da vila](<../../engineering/village-storage.md>) |
| [0046](<0046-village-local-encounters.md>) | Embutir encontros locais no tempo da vila | Proposto; implementação em [encontros locais](<../../engineering/village-encounters.md>) |
| [0047](<0047-independent-village-branches.md>) | Bifurcar uma campanha em revisões confirmadas | Proposto em [ramos da vila](<../../engineering/village-branches.md>) |
| [0048](<0048-village-housing-rights.md>) | Separar título, uso, posse e ocupação na vila | Proposto; implementação em [direitos de moradia](<../../engineering/village-rights.md>) |
| [0049](<0049-village-routines.md>) | Alocar tempo, trabalho e renda em rotinas domésticas | Proposto em [rotinas da vila](<../../engineering/village-routines.md>) |
| [0050](<0050-village-family.md>) | Separar ascendência, criação e variação individual | Proposto. Consulte [família na vila](<../../engineering/village-family.md>) |
| [0051](<0051-village-private-episodes.md>) | Separar a história da vila da memória individual | Proposto, com [contrato dos episódios](<../../engineering/village-episodes.md>) |
| [0052](<0052-village-private-claims.md>) | Revisar crenças da vila por origem reconhecível | Proposto, com [contrato das alegações](<../../engineering/village-claims.md>) |
| [0053](<0053-village-needs.md>) | Acoplar necessidades, estoque e interrupções | Proposto em [necessidades da vila](<../../engineering/village-needs.md>) |
| [0054](<0054-village-economy.md>) | Preservar a origem dos lotes e a identidade dos bens singulares | Proposto em [economia da vila](<../../engineering/village-economy.md>) |
| [0055](<0055-village-first-month.md>) | Verificar o primeiro mês por intervenções independentes | Proposto em [primeiro mês](<../../engineering/village-first-month.md>) |
| [0056](<0056-village-health.md>) | Projetar capacidade funcional e cuidado no relógio da vila | Proposto em [capacidade e cuidado](<../../engineering/village-health.md>) |
| [0057](<0057-village-emotions.md>) | Recuperar emoções e estresse pelo tempo de atividade | Proposto em [emoções na vila](<../../engineering/village-emotions.md>) |
| [0058](<0058-village-production.md>) | Vincular a produção à agenda, à fonte e ao estoque livre | Proposto em [produção da vila](<../../engineering/village-production.md>) |
| [0059](<0059-village-traits.md>) | Exigir práticas documentadas para formar traços na vila | Proposto em [formação de traços](<../../engineering/village-traits.md>) |
| [0060](<0060-village-births.md>) | Uma identidade por nascimento e apoio rastreável | Proposto em [nascimentos na vila](<../../engineering/village-births.md>) |
| [0061](<0061-village-mortality.md>) | Encerrar a exposição e conservar as obrigações de quem morre | Proposto em [óbito e pendências](<../../engineering/village-mortality.md>) |
| [0062](<0062-village-payroll.md>) | Apurar o trabalho antes de liquidar a folha | Proposto em [contratos e folha](<../../engineering/village-payroll.md>) |
| [0063](<0063-village-market.md>) | Autorizar e liquidar vendas locais de grão | Proposto em [mercado de grãos](<../../engineering/village-market.md>) |
| [0064](<0064-village-reflections.md>) | Reservar tempo para a reflexão privada | Proposto em [reflexão privada](<../../engineering/village-reflections.md>) |
| [0065](<0065-village-values.md>) | Preservar motivos pessoais e pontuar benefícios uma vez | Proposto em [valor pessoal](<../../engineering/village-values.md>) |
| [0066](<0066-village-inference.md>) | Limitar hipóteses sobre a mente alheia | Proposto em [hipóteses privadas](<../../engineering/village-inference.md>) |
| [0067](<0067-village-demography.md>) | Separar eventos dirigidos, exposição e balanço de identidades | Proposto em [demografia da vila](<../../engineering/village-demography.md>) |
| [0068](<0068-village-material-goals.md>) | Separar carência atual de preferência material duradoura | Proposto em [metas de moradia e posses](<../../engineering/village-material-goals.md>) |
| [0069](<0069-village-leisure.md>) | Confirmar lazer e prática depois da escolha pessoal | Proposto em [lazer e companhia](<../../engineering/village-leisure.md>) |
| [0070](<0070-village-population.md>) | Gerar a população e medir a exposição por identidade | Proposto em [população fundadora](<../../engineering/village-population.md>) |
| [0071](<0071-village-budget.md>) | Autorizar uma cesta por caixa doméstico | Proposto em [orçamento doméstico](<../../engineering/village-budget.md>) |
| [0072](<0072-village-goals.md>) | Organizar a disputa de projetos na agenda de cada morador | Proposto em [agenda pessoal](<../../engineering/village-goals.md>) |
| [0073](<0073-village-observatory.md>) | Mostrar apenas a data confirmada da campanha local | Proposto em [vila no navegador](<../../engineering/village-observatory.md>) |
| [0074](<0074-village-contacts.md>) | Reconstruir os contatos a cada leitura confirmada | Proposto em [índices de contato](<../../engineering/village-contacts.md>) |
| [0075](<0075-village-outcomes.md>) | Comparar futuros curtos com pistas pessoais | Proposto em [futuros percebidos](<../../engineering/village-outcomes.md>) |
| [0076](<0076-village-exchanges.md>) | Registrar o sentido do ato e limitar a leitura à percepção | Proposto em [atos estruturados](<../../engineering/village-exchanges.md>) |
| [0077](<0077-village-pilot.md>) | Medir um ano em pares e congelar as metas antes da confirmação | Proposto em [piloto anual](<../../engineering/village-pilot.md>) |
| [0078](<0078-local-campaign-recovery.md>) | Restaurar campanhas em uma pasta local independente | Proposto em [cópia e recuperação](<../../engineering/campaign-recovery.md>) |
| [0079](<0079-village-risk.md>) | Separar chance percebida e disposição de arriscar | Proposto em [risco pessoal](<../../engineering/village-risk.md>) |
| [0080](<0080-village-principles.md>) | Tratar convicção como custo e remorso como consequência percebida | Proposto em [convicção e reparação](<../../engineering/village-principles.md>) |
| [0081](<0081-village-plans.md>) | Conferir cada passo de um plano aprendido | Proposto em [planos do morador](<../../engineering/village-plans.md>) |
| [0082](<0082-village-credit.md>) | Manter um saldo bilateral por contrato de crédito | Proposto em [crédito e mora](<../../engineering/village-credit.md>) |
| [0084](<0084-village-relationships.md>) | Reconstruir cada lado da relação pelos próprios recibos | Proposto em [relações dirigidas](<../../engineering/village-relationships.md>) |
| [0085](<0085-village-skills.md>) | Vincular cada técnica à exposição e à prática do titular | Proposto em [aprendizagem](<../../engineering/village-skills.md>) |

## Substituídos (histórico)

| ADR | Título | Substituído por |
| --- | --- | --- |
| [0001](<0001-offline-first-runtime.md>) | Runtime offline-first e hermético | 0015 |
| [0002](<0002-rust-flecs-deterministic-core.md>) | Rust 2024 + Flecs ECS | 0014 |
| [0003](<0003-jev-is-not-a-runtime.md>) | JEV não é runtime; System One é o d1-2B | 0015 |
| [0004](<0004-model-proposes-core-disposes.md>) | O modelo propõe, o núcleo dispõe | 0016 |
| [0005](<0005-deterministic-simulation-contract.md>) | Contrato de determinismo | 0017 |
| [0006](<0006-tdd-coverage-mutation.md>) | TDD, cobertura e mutação | 0018 |
| [0007](<0007-license-and-model-distribution.md>) | Licença do código e dos modelos | 0019 |

As propostas 0008 a 0012 (tempo por ações, silhuetas, layout de eventos, durabilidade de save e
gramática de propostas de regra) pertenciam ao plano antigo, nunca foram aceitas e foram
removidas em 2026-11-09. Continuam no histórico do git.

## Como escrever um ADR

1. Copie `template.md` para `NNNN-titulo-em-kebab-case.md` com o próximo número livre, conferindo também as propostas em andamento.
2. Preencha contexto, decisão, consequências (positivas e negativas), alternativas e critérios
   de verificação.
3. Abra um PR `docs(adr): ...`; a discussão acontece no PR.
4. Um ADR aceito **não é editado**: para mudar a decisão, crie um novo ADR e marque o antigo como
   `Superseded by ADR NNNN`.
5. Decisões que afetam segurança, licença, rede ou contrato público exigem revisão do code owner.

## Quando é obrigatório

- mudar uma regra do [modelo de simulação](<../simulation-model.md>) (números são calibração, não
  regra);
- nova dependência estrutural (framework, runtime, banco, modelo de IA);
- mudar o formato de sessão, de presets ou a API pública do motor;
- mudar a estratégia de testes ou de qualidade;
- mudar licença ou distribuição de modelos;
- trazer de volta algo da lista "fora do produto" de [`product.md`](<../../product.md>).
