# AI Fantasy

**Hermeneutic Core · Motor de simulação de mundos em desenvolvimento com Rust e GPU.**

<p align="center">
  <a href="https://github.com/frederico-kluser/ai-fantasy/actions/workflows/ci.yml"><img src="https://github.com/frederico-kluser/ai-fantasy/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://securityscorecards.dev/viewer/?uri=github.com/frederico-kluser/ai-fantasy"><img src="https://api.securityscorecards.dev/projects/github.com/frederico-kluser/ai-fantasy/badge" alt="OpenSSF Scorecard"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="ROADMAP.md"><img src="https://img.shields.io/badge/status-roadmap-blue.svg" alt="Planejamento do motor nativo"></a>
</p>

**O próximo produto é uma biblioteca Rust nativa.** A GPU gera o Mundo Base e executa as regras de cada simulação. A biblioteca permite inspecionar o passado, acompanhar mudanças e continuar uma campanha salva. A aplicação final fica a cargo de quem usar o motor.

- [Plano e exemplo dos dois lares](<ROADMAP.md>) · [Dívidas técnicas](<docs/planning/technical-debt.md>) · [Decisão de plataforma](<docs/architecture/adr/0090-native-gpu-engine.md>) · [Aceite em Metal e CUDA](<docs/engineering/multiplatform-qualification.md>).
- **O que já roda** — A [biblioteca experimental](<docs/engineering/native-migration.md>) simula o piloto anual com 100 a 300 fundadores, o primeiro mês de dois lares e cenas sociais. Permite consultar dados privados, salvar, reabrir e continuar. Esses cenários têm contratos e horizontes próprios.
- **O que falta** — Integrar as regras na formação de um Mundo Base por décadas, verificar escalabilidade, recuperação e desempenho e entregar uma API estável. As evidências da [conversão do protótipo](<docs/engineering/native-rules.md>) e os recibos do roteiro têm escopos diferentes.

## Criar uma vila e conferir o ano

O [piloto anual](<docs/engineering/native-metal-village.md>) gera 300 pessoas em 75 lares. A GPU calcula turnos de trabalho, escolhe contatos por sorteio ponderado, resolve disputas por atenção e liquida as contas. No cenário de crise, compare o saldo e a dívida do lar 0 antes e depois do vencimento. A execução salva a vila no dia 181, reabre, continua por 184 dias e compara o resultado com o ano inteiro.

No Apple M1 com as [ferramentas Metal](<kernels/metal/README.md>) instaladas, use a raiz do projeto. O exemplo mostra os resultados no terminal e guarda duas revisões privadas. A simulação funciona sem servidor, rede, modelos de linguagem ou chave de API.

```bash
bash kernels/metal/check.sh --village
```

Para escolher a semente, consultar um morador ou avançar um dia, use os [comandos da vila](<docs/engineering/native-metal-village.md#gerar-e-observar-a-história>). Consulte a [comparação dos quatro regimes](<docs/evaluation/2026-12-31-metal-village.md>) e os limites deste piloto.

## Usar a GPU local

No [Apple M1 com Metal](<docs/engineering/native-metal.md>), execute o diagnóstico de despacho, memória e sorteios. Confira as seis regras históricas da API comum com os vetores de referência. No Linux, o [perfil CUDA local](<docs/engineering/native-device.md#simulação-na-placa-local>) permite rodar a vila, o mês e as cenas em uma GPU NVIDIA compatível com o alvo 8.9. A ficha pode receber aceite no M1 ou na RTX 4070 Laptop após cumprir os controles do perfil escolhido.

```bash
bash kernels/metal/check.sh
```

## Construir a biblioteca Rust

Com a [cadeia de compilação preparada](<docs/engineering/native-build.md>), execute na raiz do projeto.

```bash
cargo build --release --frozen -p hermeneutic-core
cargo test --workspace --frozen
cargo xtask graph
cargo xtask roadmap audit
```

A auditoria local separa os recibos de aceite das até oito conferências funcionais que aguardam prova física. Para identificar a primeira pendência, use `cargo xtask roadmap qualify`. Para confirmar a primeira ficha liberada, consulte o [procedimento de integração](<docs/engineering/native-evidence.md>) e use `cargo xtask roadmap next` na versão integrada.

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

AI Fantasy is building a native Rust simulation engine called **Hermeneutic Core**.
The [native examples](<docs/engineering/native-migration.md>) already run village and
social scenarios on the GPU. The long-term goal is to generate a base world,
inspect a revision, fork it and continue across decades. The existing
TypeScript prototype supplies reference cases. The [roadmap](<ROADMAP.md>) defines
the new scope and the evidence required before each task can advance.
