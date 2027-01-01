# AI Fantasy · Expansão da sociedade viva

**Frente local autorizada em 01/01/2027.** A pergunta que orienta esta expansão é o que se pode descobrir e mudar ao entrar no mercado de uma vila que viveu quinze dias sem o jogador. O comerciante recusou crédito a Ana. Quem ouviu a recusa? Quem sabe que ela perdeu o emprego? Como seria a mesma negociação se ela tivesse recebido o salário?

O primeiro objetivo é seguir **uma decisão até suas causas** e interferir em uma delas. O segundo é mostrar como a notícia se espalha, como cada pessoa a interpreta e por que o bairro muda de comportamento. O terceiro é deixar o jogo descobrir essas histórias e dar voz aos personagens sem reescrever o passado.

[Análise da PoC](#ponto-de-partida) · [DAG da expansão](#dag-da-expansão) · [Contratos](#contratos-compartilhados) · [Fichas](#fichas-de-implementação) · [Uso pelo jogo](#uso-pelo-jogo) · [Medição](#medição-e-critérios-de-saída) · [Fontes](#fontes-e-limites)

## Ponto de partida

O [ROADMAP vigente](<ROADMAP.md#dag>) registra o estado de cada tarefa. As [fichas v4](<docs/engineering/society-dag.md#expansão-local>) remetem aos critérios completos desta página. A [decisão de planejamento](<docs/architecture/adr/0099-local-society-expansion.md>) permite avançar com o M1 enquanto as provas entre perfis aguardam a RTX.

A tabela abaixo preserva o diagnóstico inicial da revisão `1b05d9d`, quando quatro tarefas tinham prova integrada. Na retomada, a [crônica de LIN-02](<docs/engineering/native-chronicle.md>) e a [visita de JOG-03](<docs/engineering/native-market-game.md>) já permitem comparar o mês e os desfechos na porta. A expansão precisa demonstrar como surgem as decisões e as consequências posteriores à intervenção.

| Área | Evidência na revisão analisada | Consequência para o roteiro futuro |
| --- | --- | --- |
| Mundo | [MAP-01](<docs/evaluation/poc/MAP-01.md>) verifica a estrutura de um mapa emprestado. Rotas são dirigidas, com segundos inteiros. | Usar os IDs originais. Manter moradores, ocupações, portas e horários em dados separados da geografia. |
| Pessoas e comércio | O [piloto do M1](<docs/evaluation/2026-12-31-metal-village.md>) retomou 300 moradores em 75 lares. A compra do morador 43 no dia 121 ainda é disparada pelo calendário. | Preservar o piloto como controle. Demonstrar uma nova compra explicada por fome, conhecimento, acesso, preço e estoque. |
| Fala | [FAL-01](<docs/evaluation/poc/FAL-01.md>) separa a fala para encenação da percepção limitada de quem ouviu. | Integrar a escolha dos turnos, a resposta e a mudança de opinião sem revelar intenções privadas. |
| Jogo | [JOG-01](<docs/evaluation/poc/JOG-01.md>) correlaciona uma caminhada e seu retorno. | Levar o mesmo compromisso por uma pausa, uma troca de foco e uma reabertura. |
| Tempo | [RIT-01](<docs/evaluation/poc/RIT-01.md>) resolve uma agenda existente com ordem estável, disputa e pausa. | Ampliar a quantidade de eventos concorrentes com equivalência comprovada, inclusive quando novos planos criam prazos. |
| Continuidade e escala | O DAG ainda prevê o mês integrado, a entrada no dia 15 e a ida e volta entre Metal e CUDA. | Tomar o resultado integrado como referência para comparar cada extensão, incluindo consumo de memória e latência de interação. |

Os sete marcos atuais já cobrem a primeira versão de fome, desvio de rota, comércio, emoção, diálogo distante, intervenção, salvamento e portabilidade. **Manter esses critérios na PoC.** Reservar aqui problemas adicionais como recolher uma compra paga, corrigir um boato sem apagar uma mágoa e localizar conflitos entre famílias.

Há material reaproveitável além do piloto. Os módulos Rust citados nas fichas contêm regras ou ensaios isolados. Os documentos antigos da vila registram hipóteses e vetores de teste. Antes de adicionar uma regra, reproduzir o caso existente, identificar a diferença observável e integrar apenas o que falta. Se a PoC já cobrir toda uma ficha futura, registrar a evidência e retirar a duplicação ao revisar o plano.

## DAG da expansão

A referência comum é a [visita ao mercado no M1](<docs/evaluation/poc/JOG-03.md>). A coluna **Requer** indica as dependências de desenvolvimento. **Base** identifica o comportamento anterior a estender. A comparação entre placas continua no [marco de portabilidade](<docs/engineering/society-dag.md#por-02>). Para declarar compatibilidade das extensões, repetir a matriz nos dois perfis, incluindo o salvamento nos dois sentidos.

| ID | Entrega | Requer | Base | Responsabilidade de escrita |
| --- | --- | --- | --- | --- |
| [FUT-01](#fut-01) | Agenda por lotes e revalidação | JOG-03 | RIT-01, LIN-01 | Relógio e conflitos |
| [FUT-02](#fut-02) | História por pessoa, local e papel | JOG-03 | LIN-01, LIN-02 | Fatos e índices |
| [FUT-03](#fut-03) | Vizinhança e escuta na GPU | JOG-03 | MAP-02, FAL-02 | Presença e canais |
| [FUT-04](#fut-04) | Lares, empregos e rotinas mutáveis | FUT-02 | MAP-01 a MAP-03, MER-01 | Ocupação e vínculos |
| [FUT-05](#fut-05) | Memória privada e evocação | FUT-02 | NPC-01, LIN-02 | Episódios e relevância |
| [FUT-06](#fut-06) | Emoções e personalidade em contexto | FUT-05 | NPC-01, FAL-01 | Avaliação e tendências |
| [FUT-07](#fut-07) | Objetivos, planos e tempo de viagem | FUT-01, FUT-06 | NPC-02, MAP-02 | Intenções e planos |
| [FUT-08](#fut-08) | Compra, retirada e consumo separados | FUT-07 | MER-01, MER-02 | Reservas e lançamentos |
| [FUT-09](#fut-09) | Preços aprendidos por cada pessoa | FUT-08 | MER-02 | Expectativas e ofertas |
| [FUT-10](#fut-10) | Conversas com vontades independentes | FUT-03, FUT-06 | FAL-01, FAL-02 | Turnos e percepções |
| [FUT-11](#fut-11) | Promessas, crédito e reparação | FUT-08, FUT-10 | FAL-03, MER-02 | Obrigações e juízos |
| [FUT-12](#fut-12) | Rumores, fontes e correções | FUT-11 | FAL-02, FAL-03 | Versões e transmissão |
| [FUT-13](#fut-13) | Controle físico durante a gameplay | FUT-08 | JOG-01 a JOG-03 | Delegação de ações |
| [FUT-14](#fut-14) | Descoberta de histórias e conflitos | FUT-04, FUT-12 | LIN-02 | Consultas de padrões |
| [FUT-15](#fut-15) | Encenação externa dos diálogos | FUT-10 | FAL-01, JOG-03 | Projeção para o jogo |
| [FUT-16](#fut-16) | Duas histórias verificáveis no dia 15 | FUT-09, FUT-13, FUT-14, FUT-15 | JOG-03, LIN-02 | Ensaio integrado |

```mermaid
flowchart LR
    P["JOG-03 · Mercado no M1"]
    N1["01 · Agenda"]
    N2["02 · História"]
    N3["03 · Vizinhança"]
    N4["04 · Rotinas"]
    N5["05 · Memória"]
    N6["06 · Emoções"]
    N7["07 · Planos"]
    N8["08 · Retirada"]
    N9["09 · Preços"]
    N10["10 · Diálogos"]
    N11["11 · Obrigações"]
    N12["12 · Rumores"]
    N13["13 · Jogo"]
    N14["14 · Histórias emergentes"]
    N15["15 · Encenação"]
    N16["16 · Dia 15"]
    P --> N1
    P --> N2
    P --> N3
    N2 --> N4
    N2 --> N5
    N5 --> N6
    N1 & N6 --> N7
    N7 --> N8
    N8 --> N9
    N3 & N6 --> N10
    N8 & N10 --> N11
    N11 --> N12
    N8 --> N13
    N4 & N12 --> N14
    N10 --> N15
    N9 & N13 & N14 & N15 --> N16
```

### Como dividir o trabalho

- **Primeiro corte jogável.** Começar pelas três raízes em paralelo. Seguir a trilha de memória e emoções até o planejamento e a retirada. Demonstrar `FUT-13` com uma porta bloqueada depois do pagamento. Usar a fala e os preços básicos da PoC nesse corte.
- **Consequências sociais.** Assim que a percepção espacial e a avaliação emocional estiverem disponíveis, trabalhar nos turnos em paralelo aos planos. Juntar comércio e diálogo em `FUT-11`. Depois testar a correção pública e a privada em `FUT-12`.
- **Frentes independentes.** Rotinas podem avançar junto com memória. Preços e controle físico podem avançar junto com obrigações. A projeção para encenação pode avançar assim que houver turnos. A descoberta de histórias espera os vínculos de trabalho e a transmissão dos relatos.
- **Integração.** O último caso reúne todas as frentes. Uma ficha bloqueada retém apenas os seus descendentes. A paralelização vale para desenvolvimento e revisão. Os ensaios físicos continuam seriados e supervisionados.

Cada frente produz propostas para os outros módulos. Apenas o responsável pelo saldo escreve o saldo, apenas o responsável pela crença altera o juízo e apenas o relógio fecha o instante. Isso evita que a mesma conversa crie uma dívida por dois caminhos. Cada mudança de contrato entra primeiro em uma ficha pequena, com testes e versão explícita, de acordo com [D-51 a D-54](<docs/planning/decisions.md#sociedade-viva-para-jogos>).

## Contratos compartilhados

### Autoridade e persistência

Seguir o [ADR 0090](<docs/architecture/adr/0090-native-gpu-engine.md>) e o [ADR 0097](<docs/architecture/adr/0097-living-society.md>). A CPU valida formatos, admite recursos, submete trabalho, transporta cópias e cuida de arquivos. Kernels Rust em uma GPU resolvem escolhas, conflitos, índices, filtros, projeções e publicação lógica. Na ausência de dispositivo compatível, devolver erro explícito. A rede e a LLM ficam fora da simulação.

Os nomes abaixo descrevem **dados lógicos**. A implementação deve mapear os campos já existentes antes de criar tipos ou alterar o formato dos arquivos.

| Registro | Campos lógicos mínimos | Regra de uso |
| --- | --- | --- |
| Fato | ramo de origem, revisão, sequência, instante, fase, tipo, lugar, causas | Imutável. Causas apontam para fatos anteriores na ordem confirmada. |
| Participação | fato, papel, pessoa ou organização, intervalo | Permite consultar biografias. Participar não basta para conhecer os detalhes. |
| Percepção | destinatário, instante de recepção, canal, campos autorizados, fidelidade, referência privada | Cria um episódio apenas quando o destinatário teve acesso. |
| Plano | pessoa, objetivo, revisão, passos, condição, prazo, custo previsto, reservas | Um passo vencido é revalidado contra o estado permitido naquele instante. |
| Operação | titular, recurso, quantidade, origem, destino, vínculo, identidade da operação | Os dois lados de uma transferência são publicados juntos. |
| Juízo | observador, pessoa avaliada, proposição local, versão, peso anterior, evidências reconhecidas | O observador pode mudar de ideia sem modificar o fato original. |
| Continuação | raiz, regras, mapa, agenda, cursores, restos, índices derivados identificados, pendências, respostas aceitas | Um processo novo consegue reconstruir o mesmo próximo passo. |

Armazenar colunas em páginas com tamanhos fixos, IDs estáveis e faixas `(início, quantidade)` para listas de causas, papéis e percepções. Separar tabelas de IDs de mapa, elenco local e pessoas persistentes. Registrar o mapeamento de elenco junto à cena. Validar tamanhos, versões, limites, referências e aritmética antes da publicação. Índices derivados podem ser reconstruídos de fatos e recibos confirmados na GPU.

### Como um instante avança

1. Selecionar o próximo vencimento ou limite solicitado. Avançar necessidades e recuperação emocional pelo intervalo percorrido, preservando restos inteiros. Uma pausa parada no mesmo instante não gera experiência.
2. Ler a revisão confirmada e propor transições. Ordenar pela regra de [RIT-01](<docs/engineering/native-timeline.md>), fechar o conjunto de concorrentes e reservar saídas por contagem e soma de prefixos.
3. Resolver cada grupo com um dono de escrita. Validar conjuntamente lugar, acesso, autorização, recurso e compromisso. Uma etapa física pendente continua pendente até o resultado validado.
4. Emitir fatos, participações e percepções. Aplicar as avaliações privadas antes da próxima decisão que depende delas. As novas causas no mesmo segundo usam uma fase posterior ainda aberta. Se a regra requer nova tentativa, agendar o próximo prazo positivo. Rejeitar ciclos sem progresso.
5. Conferir invariantes e publicar uma única revisão. Se a capacidade ou a validação falhar, preservar a raiz anterior. A gravação durável tem confirmação própria. Consultas usam uma raiz confirmada e não consomem sorteios.

Usar segundos inteiros, quantidades e moedas na menor unidade definida pela receita. Intensidades usam pontos-base de 0 a 10.000 e vínculos dirigidos podem ter sinal. Nas fórmulas ilustrativas, `bp(a,b)` significa produto em largura verificada dividido por 10.000, com truncamento em direção a zero. Definir ordem, arredondamento, limites e restos por versão. Somar contribuições em acumulador largo antes de limitar a escala. Pesos e valores dos exemplos são hipóteses de ensaio, sem pretensão de medir psicologia humana.

## Fichas de implementação

### FUT-01

**Agenda por lotes e revalidação.** Dois clientes chegam à última porção no mesmo segundo. A ordem em que a GPU encontra os clientes deve ser irrelevante. Uma compra só pode vencer se continuar válida quando for executada.

O [relógio atual](<kernels/src/history/timeline.rs>) admite até 16 eventos por linha e resolve exclusão pontual. O [planejador da ETH Zürich](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/npc-engine-core/src/active_task.rs#L107-L116) ordena tarefas pelo término e [reconfere sua validade na expansão da busca](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/npc-engine-core/src/mcts.rs#L363-L387). Aproveitar esse princípio com a ordem do nosso relógio.

1. Agrupar prazos em páginas ordenadas. Uma redução encontra o menor prazo e a próxima fase. Contar e compactar na GPU todas as propostas do grupo, inclusive as que cruzam uma fronteira de página.
2. Manter a chave `(prazo, fase, recurso, prioridade decrescente, ator, ID)`. Recurso zero admite decisões independentes. Para recurso exclusivo, validar a elegibilidade de domínio antes de arbitrar a unidade. Uma reserva por intervalo pertence ao domínio que controla o bem.
3. Conservar a semântica de um bloco de sorteio do relógio por decisão, incluindo as derrotas. Calcular a posição pelo índice na sequência canônica. Uma mudança de ordem exige comparar o primeiro recibo divergente. O número de threads não participa do sorteio.
4. Se um grupo inteiro não couber, processar por uma redução entre páginas com resultado único ou recusar a candidata. Começar pela recusa explícita até demonstrar a equivalência da redução.

**Provas.** T1 comparar a agenda original e a nova até 16 entradas, com avanço direto e dividido. T2 colocar concorrentes nas posições 16 e 17, inverter as páginas e obter um vencedor. T3 invalidar uma tentativa antes do prazo e verificar nova decisão, sem duplicar cobrança nem criar um laço no mesmo segundo.

### FUT-02

**História por pessoa, local e papel.** Uma contratação aparece na história da padaria, da trabalhadora e do empregador. Um vizinho que passou na rua pode saber que Ana entrou no prédio e desconhecer seu salário.

O Neighborly registra [papéis](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/life_event.py#L38-L115) e [históricos pessoal e global](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/life_event.py#L320-L376). O Talk of the Town registra [onde a pessoa estava](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/whereabouts.py#L18-L36). Combinar essas estruturas com o [histórico nativo](<kernels/src/history/mod.rs>) e o [contrato de episódios](<docs/engineering/village-episodes.md>).

1. Gravar um fato canônico. Gerar referências ordenadas por pessoa e papel, lugar e tempo, par dirigido de participantes e causa. Guardar permanências como intervalos `[entrada, saída)`. Uma passagem no limite pertence a um único intervalo.
2. Consultar por intervalo e ramo. Selecionar na GPU o prefixo ancestral até o corte e os fatos locais posteriores. Filtrar primeiro pela perspectiva e pelo instante em que cada campo ficou conhecido. Paginar apenas o resultado autorizado, com cursor vinculado a ramo, revisão, filtro e perspectiva.
3. Separar a consulta técnica autorizada, que segue a causalidade real, da pergunta a alguém na vila, que consulta seus episódios. Não entregar IDs ocultos, contagens globais ou lacunas de paginação que denunciem uma testemunha.
4. Salvar o diário, a agenda, os recibos e as referências necessárias para reconstruir índices em outro processo. Respeitar a pendência [DT-05](<docs/planning/technical-debt.md>) indicada em LIN-01 antes de alegar retomada de cena a frio.

**Provas.** T1 uma contratação com três papéis aparece uma vez por consulta pertinente. T2 uma notícia recebida no dia 8 fica ausente da perspectiva do dia 7. T3 abrir dois ramos no dia 5, consultar páginas em ordens diferentes e conferir isolamento do futuro e identidade das continuações sem intervenção.

### FUT-03

**Vizinhança e escuta na GPU.** Na feira, o balcão cheio aumenta o número de ouvintes possíveis. Uma conversa atrás da parede continua restrita. O custo cotidiano deve acompanhar os encontros locais, inclusive nas áreas distantes.

O FLAME GPU 2 mostra [mensagens espaciais entre agentes](https://github.com/FLAMEGPU/FLAMEGPU2/blob/0a4a04a81d7807301a4b83da57d3b9e61a91eb99/examples/cpp/boids_spatial3D/src/main.cu#L120-L177) e [configuração do raio de consulta](https://github.com/FLAMEGPU/FLAMEGPU2/blob/0a4a04a81d7807301a4b83da57d3b9e61a91eb99/examples/cpp/boids_spatial3D/src/main.cu#L346-L359). O Veloren distribui [relatos a personagens próximos](https://github.com/veloren/veloren/blob/584be0cc7c6180f91790554c709414ba4175013d/rtsim/src/rule/report.rs#L19-L46). Adaptar a busca inicial de candidatos aos [canais de escuta locais](<kernels/src/space/hearing.rs>).

1. Gerar pares ordenados `(local, recinto ou célula, pessoa)` a cada mudança de presença. Contar ocupantes e construir intervalos contíguos com soma de prefixos. O [mapa importado](<crates/engine/src/world_map.rs>) oferece lugares e rotas. Usar recintos, posições e barreiras apenas quando houver geometria declarada. Uma rota comercial não implica comunicação acústica.
2. Para uma fala, enumerar as faixas potencialmente audíveis, deduplicar candidatos e aplicar distância, barreira, volume, atenção e canal. A busca inicial precisa abranger todos os possíveis ouvintes. A avaliação final decide entre direto, fragmento e ausência.
3. Distinguir destinatários da fala dos demais ouvintes. Uma sala lotada pode superar a máscara local de oito atores de `Speech`. Manter a mesa de participantes da cena e processar testemunhas em páginas separadas, com um único fato e sem repetir o turno.
4. Medir candidatos examinados e ouvintes confirmados. Em distribuição esparsa, comparar a soma das vizinhanças com `N × (N − 1)`. Em uma praça cheia, o pior caso ainda pode ser quadrático. Processar todos os pares necessários ou recusar com diagnóstico de capacidade.

**Provas.** T1 comparar o índice com uma enumeração exaustiva na GPU em mapas pequenos, incluindo bordas de células. T2 variar uma porta e um sussurro com nove testemunhas potenciais, preservando a fala única. T3 repetir sem jogador presente, sob outra paginação, e comparar cada percepção.

### FUT-04

**Lares, empregos e rotinas mutáveis.** Ana mora com dois familiares e recebe no fim do turno. Perder o emprego afeta a renda, os lugares que frequenta e as pessoas que encontra. A demissão só chega ao conhecimento de terceiros por um canal válido.

Estudar os [eventos de vida do Neighborly](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/src/neighborly/events/defaults.py) e as [rotinas do Talk of the Town](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/routine.py#L26-L80). Partir da [formação de lares](<kernels/src/home/foundation.rs>) e do [controle de moradia](<kernels/src/home/housing.rs>).

1. Registrar vínculos com início, fim, lugar e função. O estado de ocupação referencia o mapa imutável. Na geração, as mesmas colunas representam os locais criados pelo motor. Emprego, parentesco, residência e direito de movimentar uma conta são relações separadas.
2. Para cada jornada, emitir uma oportunidade de trabalho com duração, insumos, remuneração e janela de chegada. O morador compara a oportunidade com suas outras necessidades. Registrar presença e produção para permitir ao livro de contas liquidar apenas o trabalho concluído.
3. Ao encerrar o vínculo, invalidar turnos futuros dependentes. Preservar salários já adquiridos, dívidas e visitas passadas. Gerar novas oportunidades de busca de trabalho ou convivência, sem garantir resultado.
4. Uma receita com moradia para 100 e alimento acessível para 60 pode ser válida em crise. Declarar na receita a unidade e o horizonte da oferta. Relatar o déficit de 40 porções se cada pessoa precisar de uma naquele intervalo. Distinguir esse diagnóstico de vagas de moradia insuficientes quando a receita exige alojar todos.

**Provas.** T1 comparar o mapa fornecido antes e depois de formar os lares. T2 encerrar um emprego entre dois turnos e pagar somente o já realizado. T3 comparar duas continuações com a mesma semente e localizar o primeiro encontro que deixou de ocorrer por mudança de percurso.

### FUT-05

**Memória privada e evocação.** Uma dívida antiga pode pesar mais ao pedir crédito do que o café da manhã de hoje. O jogador deve conseguir ler a biografia dez vezes sem fazer Ana pensar dez vezes na dívida.

O Generative Agents [combina recência, importância e relevância e atualiza o último acesso](https://github.com/joonspk-research/generative_agents/blob/fe05a71d3e4ed7d10bf68aa4eda6dd995ec070f4/reverie/backend_server/persona/cognitive_modules/retrieve.py#L224-L267). Aqui a atualização fica reservada à experiência da pessoa. Usar [memória privada](<kernels/src/mind/memory.rs>) e [revisão de evidências](<kernels/src/mind/review.rs>) como base.

1. No recebimento, vincular episódio, instante, autor reconhecido, assunto, impacto, fidelidade e detalhes permitidos. Indexar por morador, contraparte reconhecida e assunto. Um detalhe já perdido fica indisponível mesmo que o arquivo técnico o conserve.
2. No início de uma decisão, reunir candidatos elegíveis até o corte. Calcular relevância pela interseção de pessoa, compromisso, assunto e lugar que a pessoa conhece. Normalizar para a mesma escala. Começar por categorias tipadas, dispensando vetores de texto e chamadas a modelos.
3. Experimentar `nota = bp(2000, recência) + bp(3000, importância) + bp(5000, relevância)`. Na ordem dessas parcelas, a dívida com `(1000,9000,10000)` soma 7.900. A refeição com `(10000,1000,0)` soma 2.300. Desempatar por instante de recepção e ID local. A quantidade máxima de lembranças usadas na escolha é parâmetro de comportamento versionado.
4. A inspeção do jogo executa uma projeção imutável. Uma evocação que reforça a lembrança exige uma causa simulada, como recontar o acontecimento. Registrar o reforço uma vez por episódio e causa. Uma redução de detalhes nunca apaga o fato.

**Provas.** T1 reproduzir a classificação numérica e inverter a preferência ao mudar o assunto. T2 consultar repetidamente, comparar agenda, lembranças, sorteios e próximo ato com o controle. T3 repetir o relato após o esquecimento do nome e verificar que a evocação não recupera a identidade oculta.

### FUT-06

**Emoções e personalidade em contexto.** Três pessoas ouvem a mesma recusa de crédito. Ana atribui a culpa a si mesma, o irmão julga que o comerciante foi injusto e a caixa teme perder o emprego se descumprir as regras. As reações dependem da avaliação privada e podem afetar a próxima conversa.

O [FAtiMA deriva emoções por avaliação do resultado e da responsabilidade](https://github.com/GAIPS/FAtiMA-Toolkit/blob/56b7cbd992f953cfe21a7b12cb1a0e6cdf6ccf9f/Assets/EmotionalAppraisal/OCCModel/OCCAffectDerivationComponent.cs#L13-L70). Mapear a ideia para [as dez emoções existentes](<docs/architecture/simulation-model.md#52-emoções>), a [recuperação no tempo](<kernels/src/disposition/affect.rs>) e a [formação de traços](<kernels/src/disposition/formation.rs>).

| Avaliação privada possível | Canal existente | Efeito candidato |
| --- | --- | --- |
| Meta atendida ou perda relevante | alegria ou tristeza | agradecer, buscar apoio |
| Ameaça futura ou surpresa de expectativa | medo ou surpresa | evitar risco, pedir explicação |
| Prejuízo atribuído a terceiro ou repulsa | raiva ou nojo | contestar, afastar-se |
| Exposição percebida ou dano que atribui a si | vergonha ou culpa | falar baixo, tentar reparar |
| Ameaça a vínculo ou repetição desinteressante | ciúme ou tédio | disputar atenção, sair da conversa |

1. Construir uma avaliação por pessoa e percepção com impacto na meta, responsabilidade atribuída, exposição percebida, novidade e confiança na interpretação. O autor real de uma mentira não entra como dado privilegiado.
2. Usar uma matriz assinada por avaliação e canal emocional. Como teste, uma perda de 6.000 com fidelidade 8.000 gera sinal de 4.800. Com fator de atribuição externa de 7.500, a contribuição de raiva é 3.600 antes da soma e dos limites. Guardar a explicação em diagnóstico privado.
3. Aplicar uma vez por recebimento. Somar o mesmo instante, integrar a recuperação pelo tempo civil e preservar o nível de base. Gratidão ou remorso podem surgir como combinação de interpretação, emoção e ato. Não é preciso ampliar o catálogo de dez canais para esse teste.
4. Modular o peso dos próximos objetivos e tons dentro de faixas versionadas. Diferenciar reação momentânea, tendência e traço estável. Atualizar tendências apenas com experiências elegíveis em dias distintos, conforme a [regra de formação](<docs/engineering/village-traits.md>). Um observador recebe apenas sinais que conseguiu perceber.

**Provas.** T1 usar o mesmo ato com atribuições diferentes e verificar os canais previstos. T2 comparar recuperação direta e dividida por salvamento. T3 impedir que o reenvio de uma percepção forme um traço ou exponha ao observador o valor interno de culpa.

### FUT-07

**Objetivos, planos e tempo de viagem.** A pessoa quer comer. Pode ir para casa, comprar comida, pedir ajuda ou terminar um turno para receber. O caminho mais barato em moedas pode terminar depois do fechamento.

O Egregoria [compara vontades de casa, trabalho e alimentação](https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/simulation/src/souls/human.rs#L190-L230). O Citybound [inclui viagem e horário na avaliação da oferta](https://github.com/citybound/citybound/blob/817de551d2bc96c90d0b7c74af4872454f42b44c/cb_simulation/src/economy/market/mod.rs#L193-L228). Reaproveitar [custos de agenda](<kernels/src/goal/cost.rs>) e [planos com compromissos](<kernels/src/plan/execution.rs>).

1. Separar necessidade, objetivo, alternativas conhecidas, ação tentada e consequência. Gerar candidatos apenas quando a pessoa conhece o método e os meios. Diferenciar acesso que ela acredita ter da passagem que a GPU verifica na execução.
2. Procurar rotas dirigidas de custo positivo. Para custos iguais, usar uma ordem total de caminhos, por exemplo a sequência lexicográfica de IDs de rota. Guardar só o primeiro passo e o custo restante se a rota puder ser reconstruída na mesma revisão. Invalidar previsões quando a pessoa descobrir um bloqueio.
3. Calcular `chegada = agora + viagem` e `fim = máximo(chegada, abertura) + atendimento`. Na hipótese de janela com conclusão permitida até o fechamento, uma loja a 12 minutos com 3 de atendimento é inviável se fechar em 10. A loja a 5 minutos com 2 de atendimento ainda serve.
4. Converter tempo, esforço, preço e risco para utilidade pela tabela do perfil. Comparar `benefício esperado + compromisso − custo total − risco`. Preservar as regras de escolha e os sorteios registrados do motor. Usar a mesma cotação para a mesma proposta. Uma consulta não sorteia uma nova preferência.
5. Ao vencer o passo, conferir pré-condições, reservas e interrupções. Na falha, registrar o motivo percebido, manter a necessidade e replanejar só o restante. Se nenhum meio for viável, aguardar uma mudança relevante ou o próximo prazo de necessidade.

**Provas.** T1 variar apenas o fechamento e observar a troca de loja. T2 bloquear a casa depois da partida, cobrar o tempo percorrido e preservar a fome. T3 remover a rota de volta e comprovar que conhecer a ida não cria o retorno.

**Experimento opcional.** Se uma decisão local falhar repetidamente em casos como trabalhar antes de comprar, comparar busca limitada de sequências com a seleção simples. Fixar profundidade e número de expansões por receita, estimar apenas com as crenças disponíveis e medir benefício por custo. Adotar busca mais cara somente com ganho observável.

### FUT-08

**Compra, retirada e consumo separados.** O [ciclo do pão no Egregoria](https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/simulation/src/souls/desire/buyfood.rs#L58-L97) aguarda a transação e a chegada ao prédio para registrar alimentação. A extensão proposta distingue ainda o direito de retirada da posse física. Partir dos [lotes de inventário](<kernels/src/inventory/lots.rs>) e do [livro de mercado](<kernels/src/market/ledger.rs>).

| Transição | Caixa e mercadoria | Corpo e plano |
| --- | --- | --- |
| Oferta → reservada | Separar quantidade livre e reservar o meio de pagamento com validade | Ainda há fome |
| Reservada → paga | Debitar o comprador e creditar o vendedor uma vez. Vincular a unidade ao direito de retirada | Agendar deslocamento ou retirada local |
| Paga → retirada | Baixar a custódia do vendedor e acrescentar ao inventário do comprador | Permitir consumir, guardar ou transportar |
| Retirada → consumida | Debitar uma unidade do inventário e registrar destino de consumo | Reduzir fome pelo efeito da porção |
| Reservada → vencida | Liberar reserva não paga e bloqueio financeiro | Reavaliar alternativas |
| Paga → bloqueada | Manter a custódia e o direito já pago | Replanejar sem pagar de novo |

Exemplo com um pão a duas moedas. O comprador tem cinco e o vendedor dez. Após pagar, os caixas são três e doze. O estabelecimento tem zero unidades livres e uma em custódia. Se a porta fechar, os caixas continuam três e doze. Na retirada, a unidade sai da custódia e entra no inventário. Após comer, sai do inventário e aparece no total consumido. Em todos os passos há quinze moedas e uma unidade rastreável, contando o consumo.

Resolver no mesmo lote os conflitos pelo último item e pelo último saldo. Validar titular, versão da oferta, prazo e ID de operação antes de publicar qualquer lado. A política inicial proposta mantém a compra paga disponível para nova tentativa. Cancelamento exige uma operação compensatória autorizada que libere o lote e devolva as moedas conjuntamente. Se faltar saldo para o estorno, manter o direito pendente e informar o motivo. Uma compra a crédito usa a regra da PoC até a integração de FUT-11.

**Provas.** T1 disputar uma unidade com dois compradores e verificar todos os saldos. T2 salvar depois de pagar, bloquear o caminho, reabrir e retirar uma vez. T3 colocar cancelamento e retirada no mesmo instante, exigir um resultado terminal e conferir conservação inclusive quando a operação perde a disputa.

### FUT-09

**Preços aprendidos por cada pessoa.** Um viajante aceita pagar mais que uma moradora acostumada à feira. Depois de algumas compras, sua expectativa pode se aproximar da local. Uma família com pouco alimento pode aumentar o limite de uma oferta mesmo sem acreditar que o pão vale mais.

O [BazaarBot altera a faixa de preços conforme o resultado da negociação e os estoques](https://github.com/larsiusprime/bazaarBot/blob/f93df8b1fb1c78794a393a2f6b07af8c2fe6e44b/bazaarbot/Agent.hx#L97-L160). Conectar expectativas privadas ao [mercado de grãos](<docs/engineering/village-market.md>) antes da [formação do preço de fechamento](<kernels/src/market/clearing.rs>).

1. Alocar registros esparsos por `(pessoa, produto, mercado conhecido)` com estimativa, incerteza, última observação e recibo. Partir de um intervalo no perfil de origem ou de uma primeira cotação percebida. Ausência de informação fica explícita.
2. Em uma compra observada de preço `p`, experimentar `m' = m + bp(p − m, aprendizado)` em centésimos de moeda internos à estimativa. Com `m = 700`, `p = 400` e aprendizado 2.500, a estimativa passa a 625. Arredondar apenas ao formar uma oferta na unidade aceita pelo mercado.
3. Uma negociação confirmada estreita a faixa até o mínimo configurado. Uma tentativa sem acordo amplia a incerteza. Se a loja estava fechada, registrar indisponibilidade sem inventar uma cotação. Decair a confiança com o tempo sem apagar o último preço lembrado.
4. Calcular o limite do comprador por estimativa, urgência, tempo de viagem e caixa autorizado. Para o vendedor, incorporar estoque e custo conhecido. Preservar mandato da conta, prioridade, desempate, reservas e liquidação. Um preço anunciado pode orientar a oferta, mas o livro só reconhece preço realizado após transação.

**Provas.** T1 dois agentes com conhecimentos diferentes apresentam lances diferentes para o mesmo pão. T2 anunciar, fechar sem acordo e negociar de fato produzem três leituras distinguíveis. T3 comparar preço fixo e adaptativo sob a mesma receita, medindo recusas, dispersão de ofertas, refeições realizadas e conservação. A convergência é hipótese a medir.

### FUT-10

**Conversas com vontades independentes.** Querer pedir fiado não obriga o comerciante a escutar, responder ou conceder crédito. Enquanto Ana procura palavras, outro cliente pode interromper, o atendente pode sair e uma testemunha pode ouvir só o tom.

O Ensemble separa [a vontade de iniciar uma ação](https://github.com/ensemble-engine/ensemble/blob/8b74bdec4ba2ef4e14795b7591df3b5d73f283e3/ensemble/ActionLibrary.js#L219-L240) da [disposição de quem responde](https://github.com/ensemble-engine/ensemble/blob/8b74bdec4ba2ef4e14795b7591df3b5d73f283e3/ensemble/Volition.js#L108-L140). Na nossa base, combinar o [catálogo de atos](<crates/engine/src/scene/catalog.rs>), a [separação entre intenção e recepção](<docs/engineering/village-exchanges.md>) e a [projeção de testemunhas](<kernels/src/play/witness.rs>).

1. Cada pessoa gera propostas de turno com interlocutor, assunto, urgência, intenção e alternativas, inclusive silêncio e saída. Resolver disputas de atenção no instante antes de emitir qualquer fala. Guardar por que uma proposta foi preterida em diagnóstico privado.
2. Emitir ato, tom, tópico, intensidade e volume. Distinguir quem fala, destinatário individual ou grupo, pessoa mencionada e ouvintes incidentais. Mapear `(cena, posição local)` para pessoa estável e `(cena, fato local)` para fato mundial. Converter o tick da cena ao relógio em segundos com origem e passo versionados.
3. Calcular os recibos por presença, escuta e interpretação. Só o destinatário que percebeu termos suficientes pode responder àqueles termos. Um fragmento não revela valor, intenção ou dívida omitida. Quem ouviu pode depois iniciar outro turno por vontade própria.
4. O destinatário calcula sua disposição com base em recursos próprios, obrigação, confiança dirigida, lembranças acessíveis e custo social. Uma resposta pode ser `ACCEPT`, `REFUSE`, `ASK`, `OFFER`, `STAY_SILENT` ou `LEAVE`. Uma contraproposta gera nova versão dos termos.
5. Agendar duração, interrupções e retorno à rotina. Uma recusa é um fato social. A emissão de `ACCEPT` ainda exige a validação econômica de FUT-11 para criar uma obrigação financeira. Persistir o próximo turno quando a cena estiver aberta no corte.

**Provas.** T1 em “Maria, você viu João?”, Maria é a destinatária e João o assunto, mesmo se ele estiver presente. T2 variar só a distância de um terceiro, comparando direto, fragmento e ausência. T3 interromper entre pedido e resposta, reabrir e obter a mesma sequência de atos sem texto gerado.

### FUT-11

**Promessas, crédito e reparação.** Ana promete pagar na sexta-feira e não consegue. O padeiro pode decidir dar mais prazo, perdoar a mágoa e manter a cobrança. Uma vizinha que soube da demissão pode defender Ana sem ter autoridade para alterar a dívida.

O Aithena implementa [obrigações e execução](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L319-L405), [justificativas](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L411-L457) e [diferença entre opinião nova e a já aplicada](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L703-L734). Aproveitar nossos [limites privados de crédito](<kernels/src/credit/offer.rs>), [regras financeiras](<docs/engineering/village-credit.md>) e [relações dirigidas](<docs/engineering/village-relationships.md>).

| Registro independente | O que pode alterá-lo | O que permanece separado |
| --- | --- | --- |
| Termos e aceites | Proposta, contraproposta, aceite dos titulares ou recusa | Dinheiro e estoque |
| Direito e dívida financeira | Entrega financiada ou desembolso, pagamento, renegociação válida | Afeto, fofoca e perdão pessoal |
| Promessa e prazo | Compromisso ouvido, cumprimento verificado, vencimento ou justificativa | Conhecimento de quem não presenciou |
| Avaliação social | Evidências recebidas, correção, reparação percebida, escolha de perdoar | Razão financeiro e história original |

1. Identificar termos por credor, devedor, conta autorizada, bem, quantidade, valor, prazo e versão. Exigir aceites compatíveis. No caso piloto de venda a prazo, registrar entrega e criar direito e obrigação de mesmo valor juntos. Não criar moedas. Um pagamento de duas moedas numa dívida de cinco deixa três em ambos os lados.
2. Definir a fase do último pagamento válido no vencimento antes de avaliar atraso. Guardar o histórico da mora mesmo após quitação. Se houver renegociação, exigir os dois aceites sobre a versão ainda aberta. Reenvio idêntico devolve o recibo original.
3. Vincular a avaliação a `(observador, avaliado, proposição percebida)`. Guardar a contribuição sem saturação prematura. Se o peso provisório passa de −1.200 para −300, a diferença é +900. Uma entrega repetida aplica zero. Derivar a exibição limitada a partir do acumulador ou recalcular as parcelas ativas.
4. Manter essa opinião revisável separada da confiança já consolidada, da ofensa, da dívida moral e do perdão. A [regra existente de retratação](<kernels/src/relation/belief.rs>) conserva a ferida. Atraso justificado pode mudar a próxima oferta sem conceder perdão automático. Coeficientes novos exigem comparação com o perfil anterior para evitar punir duas vezes.

**Provas.** T1 promessa sem entrega não movimenta caixa nem cria dívida financeira. T2 pagamento parcial, quitação tardia e reenvio conservam caixa, direito, dívida e mora histórica. T3 mostrar justificativa apenas ao credor e verificar a revisão privada, o controle desinformado e a independência entre perdão e baixa financeira.

### FUT-12

**Rumores, fontes e correções.** Pedro ouviu que Ana não pagou. Ao repetir a história, ele omite a demissão. Carla entende que houve má-fé. Bruno conhece o motivo e a corrige no dia seguinte. Quem deixou a feira antes da correção conserva a versão anterior.

O Medieval Life Sim registra [emissor, ouvinte, assunto e credibilidade](https://github.com/sndashx/medieval-life-sim/blob/8cfc3ce52b58f75a5645d11e4527d8e4b4fc526e/src/social/GossipSystem.js#L29-L105) e [busca destinatários próximos](https://github.com/sndashx/medieval-life-sim/blob/8cfc3ce52b58f75a5645d11e4527d8e4b4fc526e/src/social/GossipSystem.js#L132-L155). O Aithena [atenua a confiança entre retransmissões](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/include/npc/social/social_contract_system.hpp#L482-L550). Reutilizar o [contrato de crenças](<docs/engineering/village-claims.md>) e o [registro de retransmissão](<kernels/src/chronicle/report.rs>).

1. Registrar a fala de relato como novo ato, com seu próprio instante, autor e recibo por pessoa. No arquivo técnico, guardar a raiz de transmissão, o recibo anterior e a ocorrência mencionada quando conhecida. Na cópia privada, guardar apenas a fonte identificável, a versão alegada e o detalhe ouvido.
2. Um ator só transmite o que podia recuperar ou uma afirmação deliberada resolvida pelo motor. Erro, omissão e mentira podem ter aparência idêntica. A classificação real e a origem oculta do boato são dados técnicos. Ouvir uma afirmação comprova que ela foi feita.
3. Aplicar o [peso de evidência existente](<kernels/src/mind/review.rs>). Para relato, `bp(fidelidade, 6500 + confiança / 4)`. Com fidelidade 8.000 e confiança 6.000, o peso é 6.400. Usar a fidelidade recebida para representar perda entre repasses, evitando descontar duas vezes a mesma incerteza.
4. Contar uma contribuição por origem reconhecida e agrupar ecos anônimos da mesma versão. Conservar dúvida em empate. Uma correção identifica o recibo local que substitui. Um relato retirado perde seu apoio, preservadas testemunhas independentes. Propagar a correção somente pelos novos atos que realmente acontecerem.
5. Atualizar a avaliação de FUT-11 uma vez por mudança observável. Registrar quando a mudança altera a decisão de comprar, oferecer crédito, evitar encontro ou procurar explicações. Limitar retransmissões pela atenção, duração e oportunidade de conversa da pessoa. Não disseminar instantaneamente para toda a rede.

**Provas.** T1 circular o mesmo relato por A → B → C → A sem fabricar uma confirmação independente. T2 uma segunda testemunha direta conserva sua contribuição após a retratação da primeira. T3 no mesmo dia, consultar uma pessoa antes e depois da correção e outra que não a ouviu. Conferir crença, oferta seguinte e saldo inalterado.

### FUT-13

**Controle físico durante a gameplay.** O mundo pode avançar por meses e parar quando Ana começa uma caminhada. Ao entrar na vila, o jogo pode animar a tentativa ou assumir uma etapa física. Abrir a câmera nunca altera quem tem autoridade sobre uma ação.

O Veloren distingue [movimento de personagens carregados e simulados](https://github.com/veloren/veloren/blob/584be0cc7c6180f91790554c709414ba4175013d/rtsim/src/rule/simulate_npcs.rs#L135-L166). Aqui a separação se aplica ao executor físico de cada tentativa. Mesmo longe do jogador, decisões, conversas e efeitos continuam sendo resolvidos individualmente.

1. Manter os modos de observação e de execução delegada separados por comando explícito. Na observação, o motor decide e conclui a caminhada. Na delegação, emitir [`PendingWalk`](<crates/engine/src/game.rs>) com `ActionKey { branch, revision, id }`, ator, destino, partida e duração esperada. A revisão é a de emissão da ação.
2. Ao pedir uma pausa condicional, parar na primeira fronteira confirmada que satisfaz o filtro permitido. Informar instante, revisão, motivo, pendências e novo cursor. Para delegação, parar na fronteira que exigiria o resultado. O tempo real de resposta do jogo não avança a vila.
3. Correlacionar `WalkReply` com a pendência. A GPU verifica tempo simulado, acesso e conflitos. Se a chegada vier atrasada, resolver prazos intermediários até o instante reportado. Uma reserva vencida pode invalidar a retirada. Recusar retorno que exigiria mudar uma revisão já publicada.
4. Registrar o recibo por chave e conteúdo. Repetição idêntica devolve o mesmo resultado. Conflito, revisão de emissão incorreta ou outro ramo resultam em recusa sem efeito. Ao bifurcar com uma pendência, reemitir a chave no ramo filho com vínculo à tentativa original. Reabrir o mesmo ramo conserva a chave.
5. Um bloqueio atualiza o conhecimento local e mantém fome e bens pagos. Trancar uma porta é uma proposta de alteração de acesso com validade e autorização, aplicada sobre o mapa. Consultar outra região ou fechar a interface não encerra uma pendência.

**Provas.** T1 comparar simulação autônoma e observada com a mesma entrada. T2 delegar, salvar, reabrir, devolver bloqueio duas vezes e exigir um único replanejamento. T3 cruzar respostas entre ramos e rejeitar ambas as chaves estranhas, preservando o original.

### FUT-14

**Descoberta de histórias e conflitos.** O jogo pergunta por que uma família evita uma padaria. A resposta pode ser uma dívida, um conflito comprovado ou uma suspeita ainda sem explicação. Cada resultado precisa apontar para a sequência que o sustenta.

O [reconhecedor de histórias do Talk of the Town](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/drama.py#L20-L131) procura padrões como rivalidades, amores não correspondidos e triângulos. Usar os índices de FUT-02 para encontrar situações já realizadas. O jogo escolhe se transforma uma situação em missão.

| Consulta candidata | Padrão mínimo | Cuidado de interpretação |
| --- | --- | --- |
| Dívida em aberto | emissão confirmada, vencimento e saldo residual positivo | Uma promessa isolada não gera saldo |
| Promessa descumprida | termos aceitos, prazo encerrado, obrigação ainda aberta sem cumprimento | Exibir justificativa só quando conhecida |
| Recusa ligada a conflito | dano percebido, mudança de juízo, decisão posterior citando aquela evidência | Sequência temporal sozinha não prova motivo |
| Rivalidade familiar ou comercial | vínculo familiar ou concorrência e atos hostis dirigidos nos dois sentidos em uma janela | Uma única acusação pode ser unilateral |
| Amizade assimétrica | relação dirigida em um sentido e avaliação oposta ou fraca no outro | Desconhecimento do lado oposto é inconclusivo |
| Relação reservada ou triângulo | vínculos afetivos dirigidos e evidências permitidas de três participantes | Exige um perfil com esses vínculos. Não inferir romance a partir de copresença |
| Rumor contestado | versões incompatíveis e respectivas cadeias de notícia | Distinguir o que foi ouvido do que foi provado |

1. Compilar cada padrão para predicados tipados sobre intervalo, papéis, vínculos e eventos. Aplicar autorização e corte temporal antes de fazer junções ou ranquear. Começar por dívida e recusa. Só habilitar outros padrões quando os fatos necessários existirem no perfil.
2. Selecionar os candidatos pelo índice mais restrito. Fazer junções temporais por IDs e intervalos, percorrer as causas permitidas e eliminar duplicatas pela sequência canônica de evidências. Para relações de três pessoas, cruzar vizinhanças dirigidas em vez de enumerar toda a população ao cubo.
3. Devolver tipo, intervalo, atores reconhecidos, evidências, lacunas permitidas e situação no corte. Se houver recibo de decisão, distinguir causa usada de contexto correlato. Um padrão sem suporte suficiente produz resultado inconclusivo ou vazio, conforme a autorização.
4. O consumidor pode ordenar as oportunidades por urgência, proximidade e interesse declarado na consulta. Não criar passado, missão, testemunha, conflito nem sorteio ao ler. Se o jogador agir, registrar um comando novo, sujeito às regras do mundo.

**Provas.** T1 achar um conflito com evidências e rejeitar uma coincidência sem causa. T2 não revelar um vínculo privado por texto, contagem ou ordenação. T3 consultar uma dívida antes e depois de quitada e manter intactos os dois recortes históricos.

### FUT-15

**Encenação externa dos diálogos.** A conversa aconteceu mesmo se o jogo nunca solicitar o texto. Ana pode falar de maneira formal em um jogo e coloquial em outro sem alterar sua dívida, o tom resolvido ou quem tomou conhecimento dela.

O Rundale tem testes para [isolar uma resposta inválida](https://github.com/dmooney/Rundale/blob/b4ba636b8f3f287a4ff5959751c9b52a1e8221af/limerick/crates/limerick-engine/tests/dialogue_candidate_quarantine.rs#L40-L108) e [distinguir destinatário de pessoa mencionada](https://github.com/dmooney/Rundale/blob/b4ba636b8f3f287a4ff5959751c9b52a1e8221af/limerick/crates/limerick-engine/tests/dialogue_recipient_routing.rs#L75-L145). Adaptar esses testes ao [contrato de fala do Hermeneutic Core](<crates/engine/src/scene/dialogue.rs>). A entrega do motor é um pacote de dados testado com um consumidor falso. O renderizador e a chamada real ao modelo pertencem ao jogo.

1. A GPU filtra o material por autorização. O apresentador habilitado pode receber `Speech` com autor, alvos, ato, tom, tópico, intensidade, volume e objeto autorizado. Para uma testemunha, usar somente `Observation::hearing()` e os sinais permitidos. Não unir essas duas respostas para preencher lacunas.
2. Vincular a encenação a ramo, revisão, fato, versão da perspectiva, idioma e estilo. Uma testemunha sem acesso ao valor recebe uma representação parcial, como um murmúrio. Ausência de percepção não produz uma fala disponível naquela perspectiva.
3. O consumidor valida envelope, identidade, destinatário, campos e referências antes de exibir. Manter valores de contrato, nomes e datas em campos controlados. Se a fidelidade literal for requisito, usar frases parametrizadas com espaços reservados. Validação estrutural de prosa livre não garante fidelidade semântica.
4. Saída vazia, inválida, tardia ou contraditória usa uma frase pronta ou representação parcial permitida. A resposta externa fica em registro de apresentação separado. O ato, o turno, o pagamento, as emoções e o diário da simulação já estavam resolvidos.
5. Se o jogo aceitar texto do jogador, convertê-lo em uma proposta tipada validada. Registrar a entrada aceita para repetição. A GPU decide viabilidade, vontade e resultado. Um pedido de empréstimo digitado não autoriza a transferência.

**Provas.** T1 comparar estado e próximo ato sem modelo, com duas formulações diferentes e com falha simulada. T2 recusar troca de sujeito, valor e chave de contexto. T3 isolar o texto completo e o fragmento em caches diferentes e impedir que uma resposta tardia atravesse ramo ou observador.

### FUT-16

**Duas histórias verificáveis no dia 15.** Executar uma vila de 100 pessoas por 30 dias. Abrir o mercado no dia 15 e comparar a vida de Ana com dois futuros possíveis. A primeira prova controla os estímulos. A segunda mede com que frequência os efeitos aparecem por decisões autônomas.

| Corte | Condição de ensaio | Evidência esperada |
| --- | --- | --- |
| Formação | Mesma receita, mapa, pessoas, recursos e regras nos dois caminhos | Geografia preservada, ocupação e restrições explicáveis |
| Dia 3 | Ana obtém uma refeição a crédito, com vencimento ao fim do dia 5 | Proposta, aceite, entrega e lançamentos vinculados |
| Dia 5, antes do turno | Salvar a revisão antes de uma decisão do empregador | Mesmo prefixo, mesmos saldos e pendências |
| Ramo A | O vínculo termina antes do turno | Sem salário daquele turno. Se faltar caixa no prazo, registrar atraso |
| Ramo B | Uma intervenção aceita preserva o vínculo | Trabalho realizado pode gerar salário e viabilizar pagamento. O motor ainda decide se Ana paga |
| Dias 6 a 8 | Uma testemunha relata o ocorrido. Outra tem acesso a informação adicional | Relato, interpretação, correção e diferença entre ouvintes, inclusive longe do jogador |
| Dia 15 | Consultar as duas vilas no mesmo mercado e pedir uma nova negociação | Comparar condições, lembranças consideradas, decisão, tom e ouvintes. Localizar a primeira diferença |
| Dia 30 | Avançar de novo em processo separado desde o dia 15 | Igualdade com o avanço direto de cada respectivo ramo, inclusive fora do mercado |

Para o caso controlado, escolher preços, estoques, prazos, rotas e oportunidades de encontro capazes de expor as regras. Registrar os comandos permitidos. Não inserir retroativamente uma demissão, um boato ou uma recusa no diário. Separar o efeito da intervenção do efeito de observar. Se Ana tomar a mesma decisão em ambos os ramos, verificar os pesos e as causas antes de concluir que houve defeito.

**Provas.** T1 repetir o caso controlado comparando fatos, créditos, oferta, fome, sentimentos, pendências e próximos sorteios de cada continuação. T2 no mesmo ramo, intervir numa porta depois de uma compra e explicar cada diferença a partir desse comando. T3 rodar um conjunto de sementes definido antes do ensaio autônomo e publicar também os mundos sem demissão, boato ou recusa.

## Uso pelo jogo

A API abaixo é **pseudocódigo de integração**. Hoje existem, entre outros, [`WorldMap::import`](<crates/engine/src/world_map.rs>), [`LocalGpu::advance_clock`](<crates/engine/src/clock.rs>), [`PendingWalk::correlate`](<crates/engine/src/game.rs>) e [`Speech::try_from`](<crates/engine/src/scene/dialogue.rs>). Os nomes agregados a seguir são propostas para o consumidor futuro.

```text
origem = preparar(mapa_fornecido, cenário, semente)
origem.avançar_até(dia_5_antes_do_turno)
corte = origem.salvar()
alternativa = abrir_ramo(corte)
alternativa.propor(manutenção_do_emprego)
origem.avançar_até(dia_30)
alternativa.avançar_até(dia_30)

para cada mundo em [origem, alternativa]
    vista = mundo.consultar(dia_15, mercado, observador)
    atos = vista.conversas(dia_14, dia_15)
    motivos = vista.evidências_da_recusa_se_houver()
    cena = mundo.abrir_ramo(dia_15)
    cena.avançar_até(próxima_caminhada_delegável)
    pendência = cena.delegar_caminhada()
    arquivo = cena.salvar()
    sessão = reabrir_mesmo_ramo(arquivo)
    recibo = sessão.informar_resultado(pendência.chave, bloqueio)
    conferir(sessão.informar_resultado(pendência.chave, bloqueio) == recibo)
```

O exemplo pressupõe propostas autorizadas e uma caminhada elegível para o teste de bloqueio. O consumidor real trata recusa, condição não alcançada, fim do intervalo e capacidade insuficiente. No pedido de histórico, `dia_14` e `dia_15` delimitam a janela de ontem. A consulta representa o que o observador podia saber no corte solicitado. Um comando para perguntar a alguém inicia uma nova interação.

| O jogo deseja | Operação proposta | Resposta mínima |
| --- | --- | --- |
| Encontrar a pessoa e entender seu passado | `history_of` e `events_between` | Participações e fatos autorizados no intervalo, com paginação |
| Investigar uma relação | `relationship_history` e `what_person_knows` | Histórico dirigido e versões acessíveis à perspectiva autorizada |
| Ler uma lembrança | `inspect_memory` | Cópia filtrada sem reforço da memória |
| Perguntar sobre a dívida | `propose_act` | Aceite ou recusa da tentativa, eventual evocação interna e atos posteriores |
| Exibir o que ocorreu | `actions_since` e `dialogue_since` | Movimentos confirmados e conteúdo autorizado desde um cursor |
| Achar oportunidades de história | `find_patterns` | Evidências de dívida, rivalidade, conflito familiar ou rumor contestado |
| Comparar futuros | `compare_branches` | Prefixo comum, primeira diferença observável e efeitos posteriores permitidos |

Guardar o escopo de autorização na sessão. O jogo não ganha acesso a memórias privadas por trocar o ID de um parâmetro. Para consultas comuns, o filtro de pessoa seleciona o assunto dentro da perspectiva permitida. A inspeção de causas internas pertence a uma sessão de diagnóstico autorizada.

## Medição e critérios de saída

**Comparação funcional.** Congelar mapa, perfil, entradas e semente. Comparar execução direta, observada, dividida, reaberta em novo processo e repetida com lotes permutados. Para a mesma história, comparar fatos ordenados, recibos privados, estado, cursores, restos de cálculo, agenda futura e primeiro sorteio seguinte. Para histórias distintas, localizar a primeira intervenção e seguir os vínculos causais. Identificadores próprios do ramo devem ser considerados ao comparar prefixos.

| Dimensão | Como medir | Como interpretar |
| --- | --- | --- |
| Autonomia | Contar tentativas de refeição com necessidade, alternativa considerada, duração e resultado rastreáveis | Uma compra disparada só pelo calendário não comprova escolha |
| Coerência social | Contar decisões afetadas por uma informação recebida e comparar com agentes sem recepção | Qualquer acesso a dado privado não recebido exige investigação |
| Economia | Reconciliar moeda, estoque livre, reserva, custódia, posse, produção, consumo, perdas, direitos e dívidas | Exigir diferença zero em cada balanço, incluindo recusa e reenvio |
| Emoções | Medir mudanças por canal, tempo de recuperação e influência nas escolhas sob uma única condição alterada | Separar resposta individual de estereótipos impostos pelo cenário |
| História | Comparar conversas fora do foco, cobertura de causas e efeitos de consultar repetidamente | Mesmo futuro para entradas iguais, zero acontecimentos criados pela leitura |
| Interatividade | Medir mediana e p95 de consulta, pausa, retomada e resposta física de ponta a ponta | Publicar tamanho da amostra, fila, transporte, cópia e custo do primeiro uso separadamente |
| Escala | Medir segundos simulados por segundo real, eventos por segundo, bytes por evento, pico de VRAM e crescimento do arquivo | Relatar população, densidade, atividade e período junto aos números |

1. Partir da vila de 100 pessoas por 30 dias. Repetir em outra população admitida, por exemplo 300, conservando a duração. Comparar uma população dispersa e a mesma concentrada numa feira. Em outro ensaio, manter população e variar duração para isolar o custo da história. Os tamanhos são sugestões de teste.
2. Para cada perfil, estimar memória por soma de `quantidade × bytes por linha` de cada coluna, incluindo índices, buffers temporários, revisões simultâneas, reserva e saídas. Conferir a estimativa contra o pico observado. Sob pressão crítica, interromper a carga e conservar a última raiz válida.
3. Usar uma GPU de cada vez. Para a qualificação entre perfis, testar Metal → CUDA e CUDA → Metal em processos separados e repetir o resultado no perfil original. Conferir os dados lógicos canônicos, identificar separadamente os binários e seguir a [qualificação física v3](<docs/engineering/multiplatform-qualification.md>). Outros fabricantes precisam de adaptador, artefato e prova próprios.
4. Publicar hipóteses, sementes, cenário, versão de regras, hardware, tentativas com falhas, contagens e primeiro desvio. Nunca usar redução silenciosa da história individual, omissão de ouvintes ou mudança de personalidade como recurso de desempenho.
5. Medir em separado o valor de cada extensão. Para preços aprendidos, comparar com preço fixo e conferir se as diferenças de informação mudam lances e consumo. Se o custo crescer e a experiência continuar igual, manter a regra mais simples.

## Fontes e limites

As fichas citam trechos de código fixados por revisão. A tabela liga cada referência à licença declarada no repositório examinado. A pesquisa foi feita por leitura de código e testes disponíveis publicamente. Não houve execução comparativa dos projetos externos.

| Projeto | Referência técnica | Licença consultada | Fichas |
| --- | --- | --- | --- |
| NPC Engine da ETH Zürich | Planejamento temporal e revalidação | [MIT](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/LICENSE-MIT) ou [Apache-2.0](https://github.com/ethz-gtc/npc-engine/blob/c9a2f7048993fe07171046f36b5b3f78fe661f20/LICENSE-APACHE) | FUT-01, FUT-07 |
| Neighborly | Eventos biográficos e papéis | [MIT](https://github.com/ShiJbey/neighborly/blob/1303cee0b8c404b1e3cf439e5c1a4b74d5e4ffe3/LICENSE) | FUT-02, FUT-04 |
| Talk of the Town | Paradeiro, rotinas e padrões sociais | [MIT](https://github.com/james-owen-ryan/talktown/blob/e8751ffa05def902dbc956852dad10e866b578d8/LICENSE) | FUT-02, FUT-04, FUT-14 |
| FLAME GPU 2 | Mensagens espaciais em GPU | [AGPL-3.0](https://github.com/FLAMEGPU/FLAMEGPU2/blob/0a4a04a81d7807301a4b83da57d3b9e61a91eb99/LICENSE.md) | FUT-03 |
| Veloren | Testemunhas e execução no mundo ativo | [GPL-3.0](https://github.com/veloren/veloren/blob/584be0cc7c6180f91790554c709414ba4175013d/LICENSE) | FUT-03, FUT-13 |
| Generative Agents | Seleção de memórias | [Apache-2.0](https://github.com/joonspk-research/generative_agents/blob/fe05a71d3e4ed7d10bf68aa4eda6dd995ec070f4/LICENSE) | FUT-05 |
| FAtiMA Toolkit | Avaliação emocional | [Apache-2.0](https://github.com/GAIPS/FAtiMA-Toolkit/blob/56b7cbd992f953cfe21a7b12cb1a0e6cdf6ccf9f/License.txt) | FUT-06 |
| Egregoria | Vontades, compra e deslocamento | [GPL-3.0](https://github.com/Uriopass/Egregoria/blob/ae65c857948a905120474cf93b96dd51cec6d5f6/LICENSE) | FUT-07, FUT-08 |
| Citybound | Custo de viagem e abertura | [AGPL-3.0](https://github.com/citybound/citybound/blob/817de551d2bc96c90d0b7c74af4872454f42b44c/LICENSE.txt) | FUT-07 |
| BazaarBot | Estimativas individuais de preço | [MIT](https://github.com/larsiusprime/bazaarBot/blob/f93df8b1fb1c78794a393a2f6b07af8c2fe6e44b/LICENSE.txt) | FUT-09 |
| Ensemble | Intenção e aceitação social | [BSD de quatro cláusulas específica da Universidade da Califórnia](https://github.com/ensemble-engine/ensemble/blob/8b74bdec4ba2ef4e14795b7591df3b5d73f283e3/LICENSE.md) | FUT-10 |
| Aithena | Obrigações, evidência e opinião | [MIT](https://github.com/heysuffix/aithena/blob/282fcd69223383ed7fd69a0a884c309eadaee154/LICENSE) | FUT-11, FUT-12 |
| Medieval Life Sim | Cadeias de rumores e proximidade | [MIT](https://github.com/sndashx/medieval-life-sim/blob/8cfc3ce52b58f75a5645d11e4527d8e4b4fc526e/LICENSE) | FUT-12 |
| Rundale | Testes de destinatário e resposta inválida | [GPL-3.0](https://github.com/dmooney/Rundale/blob/b4ba636b8f3f287a4ff5959751c9b52a1e8221af/LICENSE) | FUT-15 |

A proposta é implementar as regras do AI Fantasy em Rust a partir dos comportamentos descritos e dos nossos testes. Não há incorporação de código, ativos ou dependências desses projetos. Qualquer reaproveitamento direto futuro pede revisão da licença do material específico e dos requisitos do repositório.

**Decisão recomendada ao concluir a PoC.** Repetir primeiro a história da porta bloqueada depois do pagamento. Usar a mesma cadeia de fatos para testar o que cada pessoa sabe sobre a compra. Só depois ampliar a duração e a população, com o custo dessa história medido em cada perfil.
