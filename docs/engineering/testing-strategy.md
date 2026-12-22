# Estratégia de testes

**Escopo.** A estratégia abaixo descreve o protótipo. Para o produto Rust consulte o [protocolo de qualificação na GPU](<gpu-qualification.md>) e o [contrato de execução](<../../ROADMAP.md#contrato-de-execução>).

> Como o AI Fantasy é testado (ADR 0018). A qualidade das falas não é testada aqui: ela é medida
> pela [avaliação](<evaluation.md>).

## 1. O que significa "testável" aqui

- Todo comportamento do motor é verificável por entrada → eventos → estado, sem rede e sem
  relógio.
- Toda chamada de IA tem um falso determinístico e uma gravação de resposta real.
- Toda tela tem um caminho E2E com a IA falsa.
- Toda sessão gravada pode ser reproduzida e conferida pelo hash.

## 2. TDD

1. Escreva a **lista de testes** da tarefa antes do primeiro teste (cole no PR).
2. **Vermelho:** o menor teste que descreve o próximo comportamento, falhando pelo motivo certo.
3. **Verde:** o mínimo de código para passar.
4. **Refatorar:** limpar com a rede verde.

Nomes no formato `given <situação> when <ação> then <resultado>`:

```ts
describe("presence", () => {
  it("given a trusted father adjacent when computing threat then threat is lower than with him far away", () => {
    // arrange, act, assert — sem lógica condicional no teste
  });
});
```

## 3. Mapa das suítes

| Suíte | Ferramenta | Onde | Roda em |
| --- | --- | --- | --- |
| Unidade | Vitest | todos os pacotes | todo PR |
| Propriedades | fast-check + Vitest | `packages/engine` | todo PR |
| Ouro (transcrições simbólicas) | Vitest + snapshots | `packages/engine/test/golden` | todo PR |
| Replay | Vitest | `packages/engine/test/replay` | todo PR |
| Contrato das portas de IA | Vitest + falsos + gravações | `packages/ai` | todo PR |
| Servidor | Vitest + servidor em memória | `apps/server` | todo PR |
| Componentes | Vitest + Testing Library | `apps/web` | todo PR |
| E2E | Playwright com IA falsa | `apps/web/e2e` | todo PR |
| Benchmark do motor | script próprio | `packages/engine/bench` | PR que toca o motor |
| Mutação | Stryker | pacotes | PR (incremental) e noturno (completo) |
| Ao vivo | script manual | `npm run smoke:live` | só sob comando, com a chave |

## 4. Unidade

- Cada regra do [modelo de simulação](<../architecture/simulation-model.md>) e dos
  [atos](<../architecture/dialogue-acts.md>) tem testes que fixam entradas e conferem a saída
  exata em bp.
- Casos de limite: valores em 0, 10000, −10000; faixas de incômodo, urgente e crítico; empates
  resolvidos por id.
- Construa estados com funções de fábrica (`aCharacter().withTrait("temper", 8000)`), nunca com
  objetos gigantes copiados.
- **Dados × documentos:** os catálogos de presets são comparados com as tabelas das
  especificações por `packages/engine/src/presets/spec.test.ts`, que lê os documentos com o
  leitor de `packages/engine/test/support/`. Mudou uma tabela, mude o dado no mesmo PR (e
  vice-versa); o teste também mata os mutantes dos arquivos de dados.

## 5. Propriedades

As invariantes da seção 18 do [modelo de simulação](<../architecture/simulation-model.md>) viram
propriedades com fast-check (seed fixa no CI para reproduzir falhas):

- valores sempre dentro das faixas após qualquer passo;
- mesma seed e entradas ⇒ mesmo hash;
- ameaça com protetor confiável (sem medo, ressentimento nem ameaça percebida dele) perto ≤
  ameaça com ele longe;
- sussurro não chega como `DIRECT` a mais de 1 célula;
- precedência de Maslow monotônica;
- o personagem do jogador em `MANUAL` nunca recebe ato do motor.

## 6. Ouro: transcrições simbólicas

- Cenas fixas com seed fixa produzem uma **transcrição simbólica** (atos, faixas, saídas,
  sorteios), sem texto de modelo.
- A transcrição fica em snapshot. Mudou o snapshot: o PR explica por quê (regra ou calibração) e
  o revisor confere.
- Onde e como (SOC-05): `packages/engine/test/replay/fixtures/*.golden.jsonl`, um evento por linha
  (`JSON` com o número do passo primeiro), comparado byte a byte com `toMatchFileSnapshot`. A
  primeira é a cena de três (seeds 11 e 23) em 30 passos sem entradas. Para regravar depois de uma
  mudança de regra: `npx vitest run --project engine test/replay -u`, e o `ENGINE_VERSION` sobe
  (simulação §15).
- As 20 cenas da [avaliação](<evaluation.md>) usam configurações em `eval/scenes/` e transcrições
  em `eval/golden/`. `npm run eval:fake` confere o ouro, as mecânicas e o replay do reencontro
  pelo projeto `scripts` do Vitest. Veja os [roteiros e a regravação](<../../eval/README.md>).

## 7. Replay

- Sessões gravadas (falsas ou reais, sem dados pessoais) ficam em
  `packages/engine/test/replay/fixtures`.
- O teste reconstrói cada sessão a partir do registro e confere o hash em cada passo e no fim.
- Forçar caminho: o mesmo sorteio forçado reproduz a mesma sessão.
- A primeira sessão gravada, `three-characters.session.jsonl`, vem do roteiro de
  `packages/engine/test/replay/script.ts` (o jogador em `MANUAL`, uma entrada de cada tipo e uma
  chamada falsa ao modelo de texto); o mesmo `-u` da seção 6 a regrava.
- O acervo congelado e os recibos da referência ficam em
  [`eval/legacy/`](<../../eval/legacy/README.md>); `npm run eval:legacy` repete os casos sem rede,
  confere o primeiro hash divergente e testa a recusa de versão incompatível sem alterar o original
  (BASE-02).
- A fronteira de independência da narração é conferida por
  [`scripts/eval/independence.test.ts`](<../../scripts/eval/independence.test.ts>): adaptador que
  falha se consultado, narrador falso alternado, observador passivo e a mesma comparação de saída e
  volta, descrita em [independência da narração](<independence-control.md>).

## 8. Contrato das portas de IA

- **Falsos:** `FakeSystemOne` devolve leituras determinísticas a partir de tabelas; `FakeTextModel`
  devolve falas previsíveis a partir do pacote.
- **Gravações:** respostas reais gravadas uma vez (sem a chave) testam a conversão, a validação e
  os erros.
- **Erros:** cada linha da tabela de erros da [integração de IA](<../architecture/ai-integration.md>)
  tem teste (400, 401, 429 com nova tentativa, tempo esgotado, JSON inválido, HTTP 200 com
  `error`).
- **Validação da fala:** números de mecânica, nomes desconhecidos e tamanho excessivo são
  rejeitados; o caminho alternativo devolve a fala pronta.

## 9. Servidor

- Sobe em memória (`inject`) ou numa porta livre de `127.0.0.1`, sempre com uma pasta de dados
  temporária e um ambiente montado no teste, nunca o `process.env`.
- Confere que nenhuma resposta contém a chave, que pedidos grandes demais são recusados e que ids
  de sessão inválidos não acessam fora de `data/`.
- Uma chave falsa e marcante (`sk-or-v1-TEST-ONLY-…`) percorre todas as rotas com o log capturado
  em `trace`: nem a resposta nem o log a contêm.
- A proteção de `Host` e `Origin` é testada por `inject` e por socket real (sem `Host`, com `Host`
  estranho e com `..` cru no caminho).
- O E2E sobe o servidor com `OPENROUTER_API_KEY` vazia (que vale como ausente): nenhum teste usa a
  chave real da máquina.
- Os adaptadores usam um `fetch` falso; nenhum teste chama o OpenRouter.

## 10. E2E (Playwright)

O servidor roda em modo de teste com as portas falsas (`AI_MODE=fake`;
[arquitetura](<../architecture/overview.md>), seção 5.5): a fala que termina em `?` sai com
leitura duvidosa (aparece a etiqueta) e as outras, com leitura confiante. Fluxos mínimos:

1. Criar playground por premissa → revisar a ficha → começar.
2. Criar playground à mão.
3. Conversar: escrever uma fala com leitura confiante (segue direto) e uma com leitura duvidosa
   (aparece a etiqueta, corrigir).
4. Modo automático entre NPCs até alguém sair e a fatia terminar.
5. Inspetor: ver sorteios, forçar um sorteio, conferir o efeito.
6. Salvar, carregar, reproduzir e ramificar uma sessão.
7. Avaliar falas e ver o painel de métricas.
8. Continuar a campanha: encerrar a fatia, escolher o intervalo e abrir a fatia seguinte com os
   mesmos personagens.

Selecione elementos por papel e texto acessível, nunca por classe CSS.

## 11. Benchmark do motor

Cena padrão com 8 personagens; mede o tempo médio e o p95 de um passo. O orçamento é 16 ms
([avaliação](<evaluation.md>)). No CI, o limite é folgado (para não falhar por máquina lenta) e o
valor é publicado no resumo do PR; o gatilho do WebAssembly usa a medição na máquina de
desenvolvimento.

Em detalhe (`packages/engine/bench/run.ts`, SOC-05): 8 arquétipos no interior social às 20:00, com
alguns laços e seeds fixas (elenco 101, cena 202), sem entradas, a partir do tick 0; antes, 50
passos de aquecimento noutra seed; depois, 200 passos medidos com `performance.now()` (uma fatia
que termine abre de novo). O relatório `reports/bench.md` traz a média, o p95 (o valor na posição
⌈95% de n⌉ dos tempos em ordem) e o máximo. O limite do CI é 160 ms para a média (10 vezes o
orçamento); acima dele, `npm run bench` sai com 1.

## 12. Cobertura e mutação

| Escopo | Linhas | Ramos | Mutação |
| --- | --- | --- | --- |
| Repositório | ≥ 80% | ≥ 70% | relatório, não bloqueia |
| `packages/engine` | ≥ 85% | ≥ 75% | relatório, não bloqueia |
| Linhas novas do PR | ≥ 60% | — | — |

Números da rodada de testes enxutos ([ADR 0022](<../architecture/adr/0022-lean-tests-in-the-second-round.md>),
D-32), que valem até a EVAL-03. O que a lista de testes de uma tarefa pede e não virou teste fica
no [backlog de cenários](<test-backlog.md>).

Stryker roda de forma incremental nos PRs (só arquivos mudados) e completo à noite. Ele muta
todo código de `src/` dos pacotes, menos os testes (barris `index.ts` incluídos).

O job `mutation` do [CI](<../../.github/workflows/ci.yml>) tem até 90 minutos por PR.
A [medição de ECO-06](<../evaluation/2026-12-22-eco-06-village-credit.md#tempo-da-mutação>)
mostrou que uma alteração no livro compartilhado pode ultrapassar 45 minutos.
O limite de dois processos no GitHub e de um na máquina de desenvolvimento permanece.
O agregador `build` exige a conclusão do job. A pontuação continua informativa.

A mutação incremental (`npm run mutation:changed`) falha se um arquivo de código
(JavaScript/TypeScript) mudado não estiver num pacote com `stryker.config.mjs` nem nesta lista de
exceções (`NOT_MUTATED` em `scripts/mutation-changed.ts`):

| Caminho | Por que não passa por mutação |
| --- | --- |
| `*.test.*`, `*.spec.*` | são os testes que matam os mutantes |
| `*.d.ts` | só tipos, nenhum código roda |
| `scripts/**` | scripts de gate, cobertos pelo projeto `scripts` do Vitest |
| `<pacote>/test/**`, `<pacote>/e2e/**`, `<pacote>/bench/**`, `<pacote>/smoke/**` | suporte de teste, specs do E2E, benchmark e o teste ao vivo manual (`npm run smoke:live`), que chama o modelo de verdade e nunca roda no CI |
| `*.config.{js,mjs,ts,…}` e `vitest.setup.*` na raiz do repositório ou de um pacote; `stryker.base.mjs` | configuração das ferramentas (dentro de `src/`, um `*.config.ts` é código de produção e é mutado) |

O ponto de entrada do Web Worker do motor (`apps/web/src/engine/engine.worker.ts`) é só fiação
(liga `self` ao manipulador testado) e segue a regra dos pontos de entrada do ADR 0020 (item 9):
fica fora da cobertura e da mutação por comentário explícito e é exercitado pelo E2E.

Código novo fora dessa lista vai para `<pacote>/src` de um pacote com `stryker.config.mjs`; uma
exceção nova entra na lista e nesta tabela, com o motivo.

## 13. CI

Ordem: instalar (`npm ci`) → lint → tipos → unidade, propriedades, ouro, replay, contrato,
servidor, componentes → cobertura com limiares → E2E → benchmark (se o motor mudou) → mutação
incremental → documentação (markdownlint e links) → job agregador `build`.

## 14. O que não testar

- A qualidade literária das falas: isso é [avaliação](<evaluation.md>).
- Disponibilidade e preços do OpenRouter.
- Bibliotecas de terceiros por dentro.

## 15. Testes instáveis

Teste instável é bug. Não silencie com nova tentativa nem com `skip`: abra uma issue, corrija a
causa (geralmente tempo, ordem ou estado compartilhado) e só então volte a exigir.

## 16. Modelos

### Lista de testes (cole no PR)

```text
- given … when … then …   (unidade)
- given … when … then …   (limite)
- given … when … then …   (erro)
- propriedade: …
- E2E: …
```

### Plano de testes do PR

- Testes escritos antes da implementação: sim/não (por quê).
- Suítes afetadas e resultado.
- O que não foi testado e por quê.

## 17. Onde ficam os testes e como rodar

Ferramentas e versões no [ADR 0020](<../architecture/adr/0020-base-tools-and-libraries.md>).

| Suíte | Arquivos | Comando |
| --- | --- | --- |
| Unidade, propriedades, contrato, servidor, componentes | `src/**/*.test.ts(x)` ao lado do código, em cada pacote | `npm test` (um pacote: `npm test -w @ai-fantasy/engine`) |
| Ouro e replay | `packages/engine/test/**/*.test.ts` | `npm test` |
| Gates e configuração (regras de lint, fronteiras, limiares, licenças, linhas novas, mutação incremental, governança) | `scripts/**/*.test.ts` (projeto `scripts` do Vitest) | `npx vitest run --project scripts` |
| E2E | `apps/web/e2e/*.spec.ts` | `npm run e2e` |
| Benchmark | `packages/engine/bench/` | `npm run bench` |
| Mutação | `stryker.config.mjs` de cada pacote | `npm run mutation:changed` (um pacote: `npm run mutation -w @ai-fantasy/engine`) |

- O lint proíbe `if`, ternário, `switch`, laços e `try` em `*.test.ts(x)` e nos specs do E2E
  (`e2e/**/*.spec.ts`; os helpers do E2E podem ter lógica). Tabelas de casos vão em `it.each`;
  para limpar recursos use `onTestFinished` ou `afterEach`.
- O fast-check usa uma seed fixa (`packages/engine/vitest.setup.ts`); para outra seed num caso,
  `fc.assert(propriedade, { seed })`.
- Os relatórios ficam fora do git: `coverage/`, `reports/` de cada pacote (mutação), `.vitest/`,
  `playwright-report/` e `test-results/`.

## 18. Memória durante as verificações

Lista de verificação das ferramentas antes de executar a suíte inteira.

- Conferir no Vitest da raiz o limite de dois workers para testes e cobertura.
- Conferir nos quatro comandos de teste por workspace o limite de dois workers, inclusive fora da raiz.
- Conferir no Playwright um worker para os casos que abrem o navegador.
- Conferir um processo de mutação por pacote na máquina de desenvolvimento.
- Executar o ESLint por partes, com o mesmo conjunto de arquivos e zero avisos.
- Medir o consumo e interromper o grupo de processos se a máquina entrar em
  pressão de memória. A execução interrompida fica pendente até a verificação
  completa.

O limite local do Stryker é um executor. No GitHub Actions são dois. O lint
faz uma chamada por pacote e uma para o restante da árvore. Cada processo
libera o programa de tipos antes de passar ao próximo. Em máquinas compartilhadas,
`npm run coverage -- --maxWorkers=1` reduz o paralelismo de testes mais uma vez.
Esses limites valem por comando. Execute os comandos em fila e monitore também
a memória do sistema.

No teste de ordenação da listagem de campanhas, seis sincronizações de arquivo
consecutivas excederam o limite de cinco segundos no volume externo. Os arquivos
do cenário são preparados diretamente no diretório temporário. Os casos das
rotas de gravação e da escrita atômica continuam exercitando a persistência.

## 19. Compatibilidade dos testes de propriedades

Para atualizar o fast-check, rode o teste do ponto de entrada do motor, os
casos que geram impulsos e os testes de propriedades com a seed comum. Verifique
também a tipagem e o lint do gerador de personagens. A preparação global
precisa funcionar tanto com a versão do lockfile da base quanto com a candidata.

O motor usa o namespace `import * as fc from "fast-check"` para acessar as
exportações nomeadas. Os tipos dos valores gerados vêm dos próprios arbitrários.
O alias tipado `assertProperty` de `test/support/property.ts` preserva o
retorno de `fc.assert` nas duas versões. Cada teste o devolve ao Vitest. Assim o executor
observa tanto uma falha síncrona como a rejeição de uma promessa na versão
que executa as propriedades de forma assíncrona. A atualização da ferramenta
não muda os sorteios nem os presets do motor.
