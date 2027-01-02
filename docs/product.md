# Produto — AI Fantasy

## Sociedade viva para jogos

**O Hermeneutic Core é uma biblioteca Rust para simular pessoas, relações e comércio localmente na GPU.** O consumidor de teste acompanha a sociedade, executa uma tentativa de ação física e devolve o resultado. O motor decide o que cada pessoa quer fazer e como o resultado muda sua vida.

Um morador com fome decide ir para casa comer. Se a porta estiver trancada, continua com fome. Pode procurar uma venda ou pedir comida a alguém. Uma compra transfere moedas entre os lares e reduz o estoque de quem vende. Um pedido recusado pode mudar a relação e a próxima escolha. A prova de conceito deve permitir acompanhar essa sequência desde a necessidade até a consequência.

### O que a prova precisa mostrar

O [roteiro de sete marcos](<../ROADMAP.md#marcos>) definiu a prova de conceito com uma vila de 100 pessoas por 30 dias. O [MVP da sociedade local](<../ROADMAP.md#mvp-da-sociedade-local>) usou esse mês como referência para testar a autonomia dos moradores em uma vila importada.

- **Formar o mundo.** Gerar o mapa ou ocupar o mapa fornecido pelo jogo, preservando sua estrutura e os tempos de viagem. O cenário define as condições de partida. Em um cenário de crise, a vila pode estar pronta para jogar mesmo com escassez de alimentos.
- **Simular as pessoas.** Corpo, [dez emoções](<architecture/simulation-model.md#52-emoções>), personalidade, memória e conhecimento orientam escolhas. Trabalho, produção, comércio, consumo, encontros e conversas têm consequências. O motor resolve os atos de diálogo e seus efeitos antes de qualquer encenação externa.
- **Preservar a história.** Cada pessoa vive e deixa registros desde o início, mesmo longe do jogador. Consultar outra data, pessoa ou local preserva o futuro. Continuar de um ponto anterior cria um ramo e mantém o original.
- **Deixar o jogo participar.** O consumidor controla o avanço e a pausa. Pode apenas representar eventos resolvidos ou executar ações físicas pendentes. O motor valida o resultado e aplica cada consequência uma vez, inclusive após salvar e reabrir.

A prova de conceito inclui biblioteca, dados verificáveis e exemplos mínimos. O jogo, a interface, a renderização, a redação das falas por um modelo externo e a distribuição comercial ficam fora da prova. A biblioteca funciona sem rede ou modelo de linguagem. No pacote de jogo, um servidor local troca mensagens pela entrada e saída padrão.

### O que já foi demonstrado

No Apple M1, a [visita ao mercado](<evaluation/poc/JOG-03.md>) reuniu 100 moradores durante 30 dias em um calendário fixo. O consumidor reabriu o dia 15 e comparou uma chegada com uma caminhada interrompida. A [expansão local](<evaluation/poc/FUT-16.md>) comparou a dívida de Ana com e sem um turno de trabalho, mantendo fixos a compra inicial, a política financeira e o novo pedido. O mesmo pedido de crédito recebeu uma recusa ou uma pergunta. Em cada ramo, salvar, reabrir em outro processo e continuar até o dia 30 produziu os mesmos arquivos do avanço direto.

O [perfil desse ensaio](<engineering/native-futures.md>) aceita 10 a 300 pessoas e até 30 dias. A variação de escala mantém os comprovantes comerciais de três pessoas. O [piloto anual no M1](<evaluation/2026-12-31-metal-village.md>) usou 300 moradores em 75 lares e compras de refeições agendadas. A duração de um ano vale apenas para aquele piloto.

A [apresentação HTML](<ai-fantasy.html>) pode ser aberta localmente para consultar os resultados e os limites. A expansão social usa Metal e o [adaptador local](<../crates/engine/src/local.rs>) ainda recusa essa operação em Linux. A continuação entre Metal e CUDA depende da prova de portabilidade.

A [fronteira de execução](<architecture/adr/0090-native-gpu-engine.md>) mantém toda a simulação na GPU. Cada execução usa um dispositivo compatível. O aceite exige [prova por plataforma](<engineering/multiplatform-qualification.md>). O [ADR 0097](<architecture/adr/0097-living-society.md>) descreve a interação com o jogo.

### Rumo aprovado para os universos

As [decisões D-51 a D-62](<planning/decisions.md#sociedade-viva-para-jogos>) e o [ADR 0101](<architecture/adr/0101-authored-worlds.md>) orientaram a [confirmação do MVP](<evaluation/poc/MVP-01.md>) em uma vila reservada no Apple M1. O mês teve 1.119 refeições em 15.000 oportunidades e 22 consertos pagos. A fome apareceu em 96% das observações de fim de dia. Só três moradores receberam salário ou pagamento por consertos. As repetições em três larguras de execução e quatro modos verificaram a mesma vila. O [protocolo](<engineering/society-month.md>) separa a calibração, a validação e a confirmação.

- **Preparar a vila.** Importar o mapa com lugares e rotas simples e preservar as condições definidas pelo autor para 100 moradores. O gerador interno calibrou a sociedade pré-configurada sem IA, dentro das faixas e do número de tentativas autorizados. A [validação](<evaluation/poc/CAL-02.md>) usou casos inéditos.
- **Acompanhar um ofício por 30 dias.** Manter todos os sistemas implementados ativos, inclusive fora de cena. As necessidades dos moradores devem gerar contratações recorrentes. Distinguir a qualidade de cada entrega da reputação do prestador e comparar a próxima decisão de quem ouviu um rumor com a de quem não o ouviu.
- **Comparar dois futuros.** Guardar o histórico integral. Abrir um ramo no dia 15 e acompanhar os dois até o dia 30. Em cada ramo, exigir que a retomada reproduza o avanço direto.
- **Entregar o universo.** O [pacote executável](<engineering/local-package.md>) inclui o mundo inteiro, as regras calibradas e imutáveis e o servidor local. A API permite apenas consultas e ações autorizadas. O gerador fica fora do pacote.

### Próximas provas

A [prova do relógio em Metal e CUDA](<evaluation/poc/POR-01.md>) foi concluída. Ela cobre o relógio e o contador de sorteios. Depois do MVP, o plano prevê a transferência de salvamentos entre plataformas (POR-02), melhorias de uso, suporte à web, a consoles e a motores de jogos, maior escala e [campanhas longas](<../ROADMAP.md#vida-contínua-na-vila>). O histórico integral continuará como padrão. A futura retenção adaptativa permitirá limitar o uso de disco. Algumas datas poderão ficar indisponíveis para retorno, mas os efeitos sobre o presente e o futuro deverão ser preservados.

As etapas posteriores também abordarão a influência da herança familiar sobre habilidades e saúde, além das especializações avançadas. A profissão descreverá as atividades exercidas. O ensaio do modo livre partirá de uma sociedade configurada já validada e medirá o que muda ao retirar as atribuições iniciais.

## Acervo do protótipo

As seções numeradas abaixo preservam o contrato de conversas e o plano de vila de 18/12/2026 para consulta e comparação. A continuidade econômica e social continua como objetivo do motor. As escolhas anteriores de cliente, linguagem e narração ficaram restritas ao protótipo.

## 1. Em uma frase

O AI Fantasy é um **simulador web de conversas com NPCs que simulam pessoas**: a cada fala dita
ou ouvida, o motor recalcula o corpo, as emoções, as vontades, os laços e a percepção de cada
personagem, considerando lugar, horário, clima e quem está por perto, e decide por porcentagens o
que acontece. Um modelo de linguagem só transforma o resultado em fala viva.

O motor se chama **Hermeneutic Core** (motor de diálogo interpretativo). **O motor é o produto.**

## 2. Para que serve

1. **Agora:** validar que é possível conversar sem fim com NPCs que parecem pessoas, com a
   profundidade de um Dwarf Fortress aplicada à conversa.
2. **Depois:** servir de base para **sistemas de NPCs melhores em jogos e mods de jogos**
   (D-24). Por isso o motor é independente de cenário, determinístico e separado da interface.

## 3. Como funciona, do ponto de vista de quem usa

1. **Criar um playground.** Você digita a premissa (o cenário e o enredo, em texto livre) e,
   se quiser, uma linha por personagem. O SOM traduz isso para os nossos **presets** (lugar,
   clima, horário, arquétipos, laços, história). Você revisa a ficha montada e ajusta o que
   quiser antes de começar.
2. **Rodar uma fatia de conversa.** Os personagens conversam numa cena: um lugar desenhado numa
   grade, num horário e num clima. Você pode jogar com um personagem, deixar o motor jogar por
   ele (como no The Sims) ou só assistir os NPCs conversando entre si.
3. **Ler a conversa.** Cada ato decidido pelo motor vira uma fala com gesto, escrita pelo modelo
   de texto com o sabor da premissa: sotaque, expressões, jeito de gente real.
4. **Entender o porquê.** O inspetor mostra o estado de cada personagem, os sorteios, a leitura
   do SOM e o que foi enviado ao modelo de texto.
5. **Avaliar.** Você dá notas às falas e às cenas; o produto calcula as métricas de validação.
6. **Continuar.** A história de cada personagem passa para a próxima fatia: laços, memórias e
   personalidade mudam com o que aconteceu.

## 4. As regras que definem o produto

| Tema | Regra | Decisão |
| --- | --- | --- |
| Unidade | Simula-se **uma fatia de conversa**, não o mundo. Dentro dela o tempo anda em ticks; fora dela nada é simulado. | D-10 |
| Tempo | **O mundo espera o jogador.** Ticks avançam pelos atos; na vez do jogador tudo pausa; entre NPCs a conversa anda passo a passo ou sozinha. | D-11 |
| Personagens | Status em camadas: **corpo, emoções, vontades (pirâmide de Maslow), laços, percepção do momento e traços**. Tudo recalculado a cada fala dita ou ouvida. | D-12 |
| Fala | Cada fala é **ato × tom × tópico, com valores** (intensidade, volume, marca de mentira). Paquera e provocação são combinações. | D-13 |
| Jogador | O jogador é **um personagem simulado como os outros**: decide os próprios atos, mas sente tudo e deixa transparecer; pode largar o controle. | D-14 |
| Personalidade | Decisões e interações passadas formam tendências (as recentes pesam mais); um padrão mantido vira **traço fixo**. Vale para todos. | D-14 |
| Turnos | Quem age a seguir sai da **vontade de agir** de cada um: interrupções, silêncios e saídas surgem sozinhos. A conversa termina quando sobra uma pessoa ou quando morre (5 minutos de silêncio). | D-15 |
| Espaço | A cena é uma **grade com paredes**; distância e audição saem da geometria. A grade cobre só o lugar da cena. | D-16 |
| Elenco | Personagens e laços nascem de **arquétipos com história gerada**; a criação à mão usa as mesmas peças. | D-17 |
| Cenário | **Qualquer cenário e qualquer tipo de personagem**: a premissa vira presets; o motor só conhece presets; o modelo de texto usa o enredo. | D-21 |
| Coração | **A pirâmide de Maslow** organiza as vontades; é o que faz o motor servir a qualquer realidade. | D-21 |
| IA | **O motor decide tudo com porcentagens.** O SOM só traduz texto livre em labels, presets e valores; o modelo de texto só dá voz. Nenhum dos dois decide. | D-19, D-20 |
| Conteúdo | **Sem limites de conteúdo próprios.** Valem só as políticas do OpenRouter e de cada modelo, e a lei. | D-22 |

## 5. As duas IAs e o que cada uma pode fazer

| Papel | O que faz | O que nunca faz | Modelo agora | Modelo no futuro |
| --- | --- | --- | --- | --- |
| **SOM** (System One Model, decisor tipado) | Converte texto livre (fala do jogador, premissa, descrição de personagem) em labels, presets e valores, com probabilidades. | Decidir o resultado de um ato, escrever texto, alterar estado. | `google/gemini-decision-2` via OpenRouter | d1 da LiquidAI (família do d1-2B) |
| **Modelo de texto** (LLM) | Encena um ato já decidido como fala e gesto, com voz, sotaque e o enredo da premissa. | Decidir o que acontece, inventar fatos, mudar laços ou status. | `deepseek/deepseek-v4.1-flash-1214` via OpenRouter | LFM3-1.7B |

Por agora **não há IA local**: o site roda em `localhost` e um servidor local chama o OpenRouter,
guardando a chave fora do navegador (D-19). Detalhes em
[integração de IA](<architecture/ai-integration.md>).

## 6. O que fica de fora

Fora do modo de conversa, por decisão do maintainer (D-09):

- mundo contínuo, região com várias localidades, viagem e agenda de NPCs fora da conversa;
- visual 2D isométrico, silhuetas e campo de visão do plano antigo;
- rede neural por personagem, genética e evolução por gerações;
- IA local (LFM3, d1-2B), por enquanto;
- economia, itens, combate e regras emergentes inventadas por modelo;
- o processo antigo de 46 cartões com ondas, juiz e manifesto com hash.

As decisões D-36 a D-38 reabrem tempo contínuo, localidades, vida individual, economia,
bens e gerações para a vila. As demais exclusões continuam valendo.

## 7. Quando o produto está validado

Pelo pacote de métricas B (D-23), com o protocolo em [avaliação](<engineering/evaluation.md>):

| Métrica | Meta |
| --- | --- |
| Nota de naturalidade do maintainer ("soa natural", "parece gente"), 1 a 5 por fala | média ≥ 4 em 20 cenas de 5 cenários diferentes |
| Coerência da fala com status, laços e contexto | ≥ 90% das falas |
| Fatos inventados nas cenas avaliadas | 0 |
| Falas do jogador lidas certo pelo SOM, sem correção | ≥ 90% |
| Tempo para mostrar uma fala | ≤ 5 s em 95% dos casos |
| Custo por conversa | dentro do teto fixado após medir as 5 primeiras cenas |
| Passo do motor com 8 personagens | ≤ 16 ms (acima disso, entra o WebAssembly) |

Antes de declarar o produto validado, 3 a 5 pessoas jogam sem conhecer o sistema; a maioria
precisa dizer que os NPCs parecem pessoas.

## 8. Onde está cada coisa

| Para saber… | Leia |
| --- | --- |
| Como o motor calcula tudo | [modelo de simulação](<architecture/simulation-model.md>) |
| Que atos, tons e tópicos existem | [atos de conversa](<architecture/dialogue-acts.md>) |
| Que presets existem e como a premissa vira presets | [presets](<architecture/presets.md>) |
| Como o SOM e o modelo de texto são usados | [integração de IA](<architecture/ai-integration.md>) |
| Como o código se organiza | [arquitetura](<architecture/overview.md>) |
| Como a vila funciona e se compara | [contrato observável da vila](<architecture/village.md>) |
| Em que ordem se constrói | [ROADMAP](<../ROADMAP.md>) |
| Por que cada decisão foi tomada | [decisões](<planning/decisions.md>) e [ADRs](<architecture/adr/README.md>) |

## 9. Direção de produto para a vila

A primeira entrega planejada acompanha por **50 anos** uma vila fundada com **100 a 300 habitantes**.
Cada morador tem experiências, necessidades, desejos, relações, compromissos e condições
materiais. O tempo anda entre as conversas. Lugares indicam presença e acesso sem exigir
um mapa contínuo. As regras e os sorteios resolvem a história mesmo sem jogador ou rede.

O Decision 2 interpreta o registro a pedido de quem vai narrar. A LLM escreve falas e
histórias a partir do que cada observador pode saber. O motor não usa essas saídas para
iniciar, alterar ou reconstruir a vila. A entrada livre descrita nas seções 3 a 5 pertence
à modalidade anterior.

A população pode crescer ou diminuir. Ao mudar de foco, os acontecimentos com efeito
em outras localidades só podem ser confirmados quando o conjunto admitir uma história
individual compatível. As escolhas ainda abertas são condicionadas aos compromissos
registrados. O histórico aceito permanece estável em visitas futuras. A
[síntese da pesquisa](<planning/research-findings.md>) detalha a prova necessária.

As entregas posteriores abrangem estado, país e planeta, reconstrução do cotidiano ao
voltar a uma cidade, integração com NPCs e autoria de histórias. A referência histórica
serve para testar plausibilidade em várias trajetórias. A viabilidade desses horizontes
ainda precisa ser demonstrada. O [contrato observável da vila](<architecture/village.md>) fixa as
autoridades de escrita, as camadas de informação, a demografia e quando a repetição exige
igualdade exata. Acompanhe as [20 decisões](<planning/village-vision.md>), o
[ADR proposto](<architecture/adr/0033-village-and-world.md>) e os [marcos](<planning/archive/ROADMAP-legacy.md#marcos>).
