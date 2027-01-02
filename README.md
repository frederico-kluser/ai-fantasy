# AI Fantasy

**Hermeneutic Core · Simulação de pessoas, relações e comércio para jogos em Rust e GPU.**

<p align="center">
  <a href="https://github.com/frederico-kluser/ai-fantasy/actions/workflows/ci.yml"><img src="https://github.com/frederico-kluser/ai-fantasy/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/frederico-kluser/ai-fantasy"><img src="https://api.securityscorecards.dev/projects/github.com/frederico-kluser/ai-fantasy/badge" alt="OpenSSF Scorecard"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="ROADMAP.md"><img src="https://img.shields.io/badge/status-roadmap-blue.svg" alt="Planejamento do motor nativo"></a>
</p>

O Hermeneutic Core é uma biblioteca Rust para jogos. A GPU simula as decisões dos moradores, as conversas e suas consequências. O consumidor de teste controla o avanço do tempo, consulta o histórico e pode informar o resultado de uma ação física.

[Apresentação ilustrada em HTML](<docs/ai-fantasy.html>) · Abra o arquivo no navegador para comparar as escolhas com e sem a notícia, acompanhar os dois futuros da viagem e rever o caso dirigido de Ana. A apresentação funciona offline. Os links para as provas abrem no GitHub.

No Apple M1, a [visita ao mercado](<docs/evaluation/poc/JOG-03.md>) demonstrou os seis primeiros [marcos](<ROADMAP.md#marcos>) com 100 moradores por 30 dias em um calendário fixo. A [expansão local](<docs/evaluation/poc/FUT-16.md>) mostrou como um turno de trabalho muda o pagamento de uma dívida e a resposta ao próximo pedido de crédito. O sétimo marco ainda exige qualificar a portabilidade e a escala entre Metal e CUDA.

**[MVP concluído no Apple M1](<docs/evaluation/poc/MVP-01.md>).** Na vila de 100 moradores, o relato de um conserto mudou uma contratação. O mesmo cliente escolheu outro prestador ao repetir a situação sem a oportunidade de ouvir a notícia. A partir de uma pausa após 15 dias, o [servidor local](<crates/engine/examples/check_package/README.md>) repetiu a chegada e o bloqueio em processos novos. Os dois históricos coincidiram com seus respectivos avanços diretos até o dia 30.

O mês teve 1.119 refeições em 15.000 oportunidades e 22 consertos pagos. A fome apareceu em 96% das observações de fim de dia. Só três moradores receberam salário ou pagamento por consertos. A [prova](<docs/engineering/society-month.md>) mede a atividade de uma vila sob escassez. O [pacote](<docs/engineering/local-package.md>) inclui a formação, os dois executáveis, o manual e a licença. O jogo envia comandos de texto ao servidor local. A simulação exige a GPU do perfil qualificado. O [gerador interno](<docs/architecture/adr/0101-authored-worlds.md>) fica com o criador.

[Produto](<docs/product.md>) · [Decisões D-51 a D-62](<docs/planning/decisions.md#sociedade-viva-para-jogos>) · [História e interação com o jogo](<docs/architecture/adr/0097-living-society.md>) · [Roteiro ativo](<ROADMAP.md>) · [Aceite em Metal e CUDA](<docs/engineering/multiplatform-qualification.md>)

## Criar uma vila e conferir o ano

O [piloto anual](<docs/engineering/native-metal-village.md>) gera 300 pessoas em 75 lares. A GPU calcula turnos de trabalho, escolhe contatos por sorteio ponderado, resolve disputas por atenção e liquida as contas. No cenário de crise, compare o saldo e a dívida do lar 0 antes e depois do vencimento. A execução salva a vila no dia 181, reabre, continua por 184 dias e compara o resultado com o ano inteiro.

No Apple M1 com as [ferramentas Metal](<kernels/metal/README.md>) instaladas, use a raiz do projeto. O exemplo mostra os resultados no terminal e guarda duas revisões privadas. A simulação funciona sem servidor, rede, modelos de linguagem ou chave de API.

```bash
bash kernels/metal/check.sh --village
```

Para escolher a semente, consultar um morador ou avançar um dia, use os [comandos da vila](<docs/engineering/native-metal-village.md#gerar-e-observar-a-história>). Consulte a [comparação dos quatro regimes](<docs/evaluation/2026-12-31-metal-village.md>) e os limites deste piloto.

## Usar a GPU local

No [Apple M1 com Metal](<docs/engineering/native-metal.md>), execute o diagnóstico de despacho, memória e sorteios. Confira as regras históricas da API comum com os vetores de referência. No Linux, o [perfil CUDA local](<docs/engineering/native-device.md#simulação-na-placa-local>) permite rodar a vila, o mês e as cenas em uma GPU NVIDIA compatível com o alvo 8.9. A ficha pode receber aceite no M1 ou na RTX 4070 Laptop após cumprir os controles do perfil escolhido.

```bash
bash kernels/metal/check.sh
```

## Gerar um mapa e calcular uma viagem

A [API de mapas](<docs/engineering/native-geography.md>) aceita tanto um mapa importado quanto um gerado por semente. O [exemplo de rotas](<crates/engine/examples/check_routes.rs>) percorre duas ruas, pausa antes da chegada e verifica a recusa do caminho inverso quando falta uma conexão.

Ao [ocupar a vila](<docs/engineering/native-occupation.md>), o jogo informa onde há comida e quantas porções existem. Com 100 vagas acessíveis e 60 porções para 100 pessoas, a GPU pode preparar a crise pedida e registrar a falta de 40 porções. A geografia original fica intacta.

O [plano de refeição](<docs/engineering/native-planning.md>) combina fome, tempo de deslocamento e o que a pessoa percebeu. Ao encontrar a porta trancada, ela pode procurar comida nas proximidades ou pedir ajuda a um conhecido. A intenção deixa a fome e o estoque intactos.

Em um [encontro](<docs/engineering/native-encounter.md>), o relógio e as intenções dos presentes determinam quem pode falar. O motor registra o ato e a percepção de cada pessoa. Duas pessoas que ouviram o mesmo pedido podem interpretar o tom de formas diferentes. Quem captou só um fragmento não recebe o conteúdo do pedido.

A [sessão de caminhada](<docs/engineering/native-walk.md>) permite ao jogo pausar a viagem, salvar a tentativa e informar o resultado. Uma rua bloqueada mantém o morador na origem. Uma porta trancada pressupõe a chegada. Reenviar a mesma confirmação preserva o tempo e o esforço já registrados.

O [exemplo de produção](<docs/engineering/native-production.md>) parte do estoque que sobrou na fonte. Uma jornada concluída transforma insumos em porções e transfere o salário da oficina para o trabalhador. Se faltar insumo, a tentativa preserva todas as contas.

O [comércio de alimentos](<docs/engineering/native-trade.md>) usa o estoque da oficina. Quando duas pessoas disputam a última porção, só a vencedora pode comprá-la. A compra a crédito registra uma dívida. O pagamento transfere dinheiro e o consumo reduz a fome. Cada etapa tem seu próprio registro.

```bash
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo run --frozen --release -p hermeneutic-core --example check_routes -- target/release/hc-guard
```

## Pausar uma caminhada

O [relógio de eventos](<docs/engineering/native-timeline.md>) da biblioteca usa segundos inteiros. O [consumidor local](<crates/engine/examples/check_clock.rs>) pausa uma viagem no segundo 15, retoma até a chegada no segundo 20 e compara o avanço contínuo com o dividido. Ele também verifica quem obtém um recurso quando há pedidos simultâneos. Execute no M1 com o ambiente Metal preparado.

```bash
cargo build --frozen --release -p hermeneutic-driver --bin hc-guard
cargo run --frozen --release -p hermeneutic-core --example check_clock -- target/release/hc-guard
```

## Construir a biblioteca Rust

Com a [cadeia de compilação preparada](<docs/engineering/native-build.md>), execute na raiz do projeto.

```bash
cargo build --release --frozen -p hermeneutic-core
cargo test --workspace --frozen
cargo xtask graph
cargo xtask roadmap audit
```

## Testar uma versão e limpar os temporários

Antes de publicar uma versão, faça o commit candidato na branch de trabalho. Na raiz limpa, em Linux x86_64, execute o [procedimento de versão](<docs/engineering/version-evidence.md>).

```bash
python3 -IB scripts/version_report.py record
```

O comando testa o workspace, confere o grafo e o roteiro, faz um commit com os resultados em `docs/evaluation/versions/<SHA>.md` e limpa o alvo Cargo privado. O SHA identifica o código que passou pelos testes. O CI confere o vínculo e repete a contagem. Se uma etapa falhar, preserve o diagnóstico antes de corrigir o problema. O alvo descartável também passa pela verificação de limpeza na saída.

Mantenha as medidas de GPU e os registros obrigatórios nas provas por tarefa. Remova as cópias de teste descartáveis assim que conferir os resultados. Preserve os arquivos do projeto, os salvamentos e as alterações locais. O histórico da vila segue a política do jogo, independente da limpeza das compilações.

## Desenvolvimento da prova de conceito

O [DAG v4](<ROADMAP.md#dag>) reúne as 16 provas da [expansão local](<ROADMAP.md#expansão-local>) no M1 e as tarefas de [vida contínua na vila](<ROADMAP.md#vida-contínua-na-vila>). As 17 entregas da vila configurada estão integradas no perfil M1. A [qualificação do relógio em Metal e CUDA](<docs/evaluation/poc/POR-01.md>) foi concluída para os casos medidos. A transferência de salvamentos entre plataformas e a [campanha anual integrada](<docs/engineering/society-dag.md#viv-08>) ficam para depois do MVP.

Os três contratos iniciais já estão na biblioteca.

| Contrato | O que define |
| --- | --- |
| [MAP-01](<docs/engineering/society-dag.md#map-01>) | O mapa que o jogo fornece e as condições de partida da sociedade |
| [FAL-01](<docs/engineering/society-dag.md#fal-01>) | Os atos de diálogo e o que cada participante percebe |
| [JOG-01](<docs/engineering/society-dag.md#jog-01>) | Os pedidos do jogo, as ações pendentes e o retorno da execução física |

A auditoria local confere a estrutura e as evidências. Em uma revisão integrada e limpa de `origin/main`, `cargo xtask roadmap next` confirma online as tarefas disponíveis. O [guia dos agentes](<docs/planning/prompts/README.md>) explica como selecionar uma delas e conferir as fontes no catálogo local.

```bash
python3 scripts/check-coala-retrieval.py
python3 .agents/ai-fantasy-coala-agent-skill/scripts/coala.py recall "DAG dependências" --phase analyze --kind doc --tags vigente --budget 1500
```

### Histórico e diagnósticos do motor nativo

O [índice de 136 fichas](<docs/planning/archive/ROADMAP-native.md#dag>) conserva os recibos da etapa nativa. A [auditoria de VRM-08](<docs/evaluation/2026-12-31-vrm-08-gpu.md>) encerrou a primeira qualificação de memória. Consulte as [dívidas técnicas](<docs/planning/technical-debt.md>) e o [procedimento de integração](<docs/engineering/native-evidence.md>) para interpretar as provas de cada perfil.

A [sonda de memória](<docs/engineering/native-supervision.md>) confere a máquina em repouso e testa a interrupção de uma carga ociosa. A [inspeção da GPU](<docs/engineering/native-device.md>) confere a RTX 4070 Laptop e os limites de memória antes de criar contexto. A [receita do módulo](<docs/engineering/native-module.md>) reproduz o PTX, valida a arquitetura e as entradas, carrega a sonda e confere a liberação dos recursos. A [prova de ABI](<docs/engineering/native-abi.md>) executa a primeira leitura e escrita na GPU e verifica campos e sentinelas byte a byte. O [despacho de diagnóstico](<docs/engineering/native-dispatch.md>) ensaia a fila, a confirmação de término, o aborto e a liberação dos recursos. O [custo de um lote](<docs/engineering/native-memory.md>) é calculado em bytes antes da primeira reserva. `cargo xtask memory LINHAS` mostra a conta sem placa.

A função `hermeneutic_core::build_info()` informa a versão e a arquitetura CUDA de referência. A função `LocalGpu::backend()` informa a plataforma selecionada pela API comum. Consulte a [construção do dispositivo](<docs/engineering/native-build.md#construir-e-verificar-sem-rede>) para gerar a biblioteca da GPU. O pacote de dispositivo não entra na compilação do host.

Para executar uma simulação nativa, use o [guia dos exemplos Rust](<docs/engineering/native-migration.md#usar-a-biblioteca-e-o-observador-local>). A biblioteca requer GPU compatível e opera sem Node, navegador, servidor ou modelos de linguagem. A [comparação do piloto](<docs/evaluation/2026-12-23-port-village.md>) mede de uma a 64 vilas e inclui uma rodada com gravação e continuação. As seções seguintes documentam o protótipo TypeScript preservado como referência.

## O que é

O **protótipo do AI Fantasy** é um simulador de conversas em que cada personagem se comporta como gente. A
cada fala dita ou ouvida, o motor (**Hermeneutic Core**) recalcula o corpo, as emoções, as
vontades, os laços e a percepção de cada um, considerando o lugar, o horário, o clima e quem está
por perto, e decide por porcentagens o que acontece. Um modelo de linguagem só transforma o
resultado em fala viva, com sotaque e expressões.

- **Qualquer cenário:** você digita a premissa (uma taverna, uma cozinha de família, uma nave) e
  ela vira presets genéricos. A pirâmide de Maslow é o coração do motor.
- **Uma fatia de conversa:** um lugar desenhado numa grade, num horário e num clima, com quem
  estiver lá. O tempo anda em ticks e o mundo espera você.
- **Você é um personagem:** decide o que faz, mas sente tudo e deixa transparecer. Pode largar
  o controle, como no The Sims, ou só assistir os NPCs conversando.
- **Personalidade que muda:** padrões repetidos viram traços; a história passa de uma conversa
  para a outra.
- **Futuro:** o motor deve servir de base para sistemas de NPCs melhores em jogos e mods.

Definição canônica: [`docs/product.md`](<docs/product.md>).

## As duas IAs

| Papel | O que faz | Modelo agora (via OpenRouter) |
| --- | --- | --- |
| SOM (decisor tipado) | converte texto livre em labels, presets e valores | `google/gemini-decision-2` |
| Modelo de texto | encena um ato já decidido como fala e gesto | `deepseek/deepseek-v4.1-flash-1214` |

Nenhuma das duas decide nada. O site roda em `localhost`; um servidor local guarda a chave e fala
com o OpenRouter. Essa integração pertence ao protótipo.

## Princípios

Esta lista descreve as decisões da versão TypeScript. O [novo contrato](<ROADMAP.md#decisões>) mantém o determinismo e muda a plataforma.

1. **O motor decide; os modelos só traduzem** ([ADR 0016](<docs/architecture/adr/0016-engine-decides-models-translate.md>)).
2. **Determinismo:** mesma seed e mesmas entradas, mesma conversa; replay exato
   ([ADR 0017](<docs/architecture/adr/0017-determinism-replay-and-forced-paths.md>)).
3. **TypeScript puro no núcleo**, WebAssembly só se a medição pedir
   ([ADR 0014](<docs/architecture/adr/0014-typescript-core-and-local-web.md>)).
4. **TDD com gates completos** ([ADR 0018](<docs/architecture/adr/0018-tdd-and-gates-in-typescript.md>)).
5. **Sem limites de conteúdo próprios;** a chave nunca sai do servidor local
   ([ADR 0015](<docs/architecture/adr/0015-ai-via-openrouter-without-local-models.md>)).

## Documentação

| Para | Leia |
| --- | --- |
| Entender o produto | [produto](<docs/product.md>) → [glossário](<docs/glossary.md>) |
| Entender o motor | [modelo de simulação](<docs/architecture/simulation-model.md>) → [atos de conversa](<docs/architecture/dialogue-acts.md>) → [presets](<docs/architecture/presets.md>) |
| Mexer com IA | [integração de IA](<docs/architecture/ai-integration.md>) |
| Escrever código | [`CLAUDE.md`](<CLAUDE.md>) → [arquitetura](<docs/architecture/overview.md>) → [regras](<docs/engineering/development-rules.md>) → [testes](<docs/engineering/testing-strategy.md>) |
| Executar uma tarefa | [ROADMAP](<ROADMAP.md>) → [guia dos agentes](<docs/planning/prompts/README.md>) |
| Saber por quê | [decisões](<docs/planning/decisions.md>) → [ADRs](<docs/architecture/adr/README.md>) |
| Copiar e restaurar campanhas | [procedimento local](<docs/engineering/campaign-recovery.md>) → [exemplos sintéticos](<eval/recovery/README.md>) |
| Validar o produto | [avaliação](<docs/engineering/evaluation.md>) |

## Como rodar

Estas instruções são exclusivas do protótipo. Para o motor nativo, use a [construção em Rust](#construir-a-biblioteca-rust).

Requisitos: **Node.js 24** (versão em `.node-version`) e npm 11. Tudo roda em `127.0.0.1`.

```bash
npm ci                           # instala o monorepo
cp .env.example .env             # opcional: preencha OPENROUTER_API_KEY para usar a IA
npm run dev                      # servidor em 127.0.0.1:4318 + site com recarga em 127.0.0.1:5173
npm start                        # compila o site e o serve pelo servidor em http://127.0.0.1:4318
npx playwright install chromium  # uma vez, antes do primeiro E2E
npm run check                    # os gates do CI, na mesma ordem (ver abaixo)
```

| Comando | O que faz |
| --- | --- |
| `npm run lint` | ESLint sem avisos e Prettier (`npm run format` corrige o formato) |
| `npm run typecheck` | tipos de todos os pacotes e dos scripts |
| `npm test` | testes de unidade, integração e componentes (Vitest) |
| `npm run coverage` | testes com cobertura e limiares: 80/70 no repositório, 85/75 no motor |
| `npm run coverage:diff` | cobertura das linhas novas contra `origin/main` (mínimo 60%) |
| `npm run licenses` | licenças das dependências conforme o ADR 0019 |
| `npm run e2e` | Playwright (Chromium) contra o site compilado em `127.0.0.1:4319` |
| `npm run mutation` | mutação completa (Stryker) de todos os pacotes |
| `npm run mutation:changed` | mutação só dos arquivos de produção mudados |
| `npm run bench` | benchmark do passo com oito personagens em `reports/bench.md` |
| `npm run eval:fake` | verifica as 20 transcrições de ouro com IA falsa |
| `npm run eval:legacy` | confere o manifesto e os recibos congelados da referência de conversa |
| `npm run eval:live` | grava as cenas com IA real (manual, exige chave e tem custo). Veja os roteiros e as opções no [guia das cenas douradas](<eval/README.md>) |
| `npm run smoke:live` | teste ao vivo dos modelos configurados (manual, exige `OPENROUTER_API_KEY` e tem custo). Use `-- --text-only` para o modelo de texto ou `-- --record` para regravar as gravações do SOM |
| `npm run build` | compila o site em `apps/web/dist` |
| `npm run docs:lint` | markdownlint da documentação |
| `npm run governance` | arquivos obrigatórios e espelho `CLAUDE.md` ↔ `AGENTS.md` |

Configuração: todas as variáveis do `.env.example` são opcionais (vazio vale o padrão); um valor
inválido impede o servidor de subir e mostra `Erro: … — Solução: …`. Campanhas e fatias gravadas
ficam em `data/`, fora do git (outra pasta com `DATA_DIR`). O servidor só atende o próprio site em
`127.0.0.1`/`localhost` e recusa pedidos de outros sites ([arquitetura](<docs/architecture/overview.md>),
seções 5 e 10).

`npm run check` roda localmente, na ordem do CI, tudo o que os jobs `docs`, `node`, `e2e` e
`mutation` rodam, menos dois passos que só o CI faz: os links da documentação (lychee) e as
mensagens dos commits (job `build`; na máquina, o hook `commit-msg` e o `oss-gate.sh` fazem esse
papel).

Estrutura: `packages/engine` (motor puro), `packages/ai` (parte pura e adaptadores do
OpenRouter), `apps/server` (Fastify em `127.0.0.1`), `apps/web` (React + Vite) e `scripts/`
(gates do CI). Ferramentas e versões: [ADR 0020](<docs/architecture/adr/0020-base-tools-and-libraries.md>).

## Contribuir

Leia o [`CONTRIBUTING.md`](<CONTRIBUTING.md>). Branch `<tipo>/<slug>`, Conventional Commits, PR
com checks verdes e squash merge; nunca rebase. Contribuições assistidas por IA são bem-vindas,
com transparência.

## Segurança

Vulnerabilidades pelo canal privado descrito em [`SECURITY.md`](<SECURITY.md>), nunca em issue
pública.

## Licença

Código sob [MIT](<LICENSE>). Pesos de modelos não são distribuídos com o projeto
([ADR 0019](<docs/architecture/adr/0019-licenses-in-the-typescript-project.md>)).

## English overview

AI Fantasy is building **Hermeneutic Core**, a local Rust library for simulating people,
relationships and trade on the GPU. The [native examples](<docs/engineering/native-migration.md>)
include a controlled 30-day market scenario with 100 residents on Apple M1. A test client
reopened day 15 and compared two outcomes of a walk. The [MVP](<docs/evaluation/poc/MVP-01.md>) ran one
held-out village for 30 days without external supplies. Reports of a repair changed a
later hiring decision. After 15 days the installed server resumed both travel outcomes
in new processes and reproduced each complete history. Food scarcity and concentrated
earnings remain significant limitations. Cross-platform saves remain unverified.
The TypeScript prototype supplies historical reference cases.
