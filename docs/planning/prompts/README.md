# Guia dos agentes e prompts das tarefas

> Como um agente de IA (ou uma pessoa) executa uma tarefa do [ROADMAP](<../../../ROADMAP.md>).
> Cada tarefa tem um prompt nesta pasta, com objetivo, leituras, escopo, lista de testes e
> critérios de aceite. Este guia vale para todas. Processo definido em D-27.

## 1. Como iniciar um agente

Cole isto na sessão do agente, trocando `<ID>`:

```text
Você é um agente de desenvolvimento do AI Fantasy. Execute a tarefa <ID> descrita em
docs/planning/prompts/<ID>.md, seguindo docs/planning/prompts/README.md e o CLAUDE.md.
Trabalhe só no escopo da tarefa, em TDD, e termine com um PR revisável.
```

## 2. Antes de começar

1. Leia o [`CLAUDE.md`](<../../../CLAUDE.md>) e o [produto](<../../product.md>).
2. Confira no ROADMAP que todas as dependências da tarefa estão **concluídas** (já na `main`).
3. Atualize a `main` por merge (`git pull` em `main`; nunca rebase) e crie a branch indicada no
   prompt. Para trabalhar em paralelo, crie uma worktree por tarefa dentro de
   `../ai-fantasy.worktrees/`. Essa pasta é irmã de `ai-fantasy/`, onde fica a `main`.
   Execute os comandos na raiz de `ai-fantasy/` e substitua `<id>` pelo ID em minúsculas
   (por exemplo, `his-02`) e `<branch-do-prompt>` pelo nome da branch.

   ```bash
   git fetch origin
   git worktree add -b "<branch-do-prompt>" "../ai-fantasy.worktrees/<id>" origin/main
   ```

4. Recupere o contexto do projeto:

   ```bash
   python3 .agents/ai-fantasy-coala-agent-skill/scripts/coala.py recall "<ID> <título>" --phase analyze --budget 1500
   ```

5. Leia os documentos de "Leia antes" do prompt, nas seções indicadas.
6. Escreva a **lista de testes** (a do prompt é o mínimo) antes do primeiro teste.

## 3. Durante a tarefa

- **TDD:** vermelho → verde → refatorar; um comportamento por teste.
- **Testes enxutos (D-32, ADR 0022):** da lista de testes do prompt, escreva os do comportamento
  principal e das invariantes (determinismo e hash, validação de saída de modelo, chave fora do
  navegador, fluxo E2E principal). Os demais cenários vão para a seção da tarefa no
  [backlog de cenários](<../../engineering/test-backlog.md>), no mesmo PR.
- **A especificação é contrato.** Números são calibração: se mudar um, atualize a tabela de
  constantes e os testes. Regras não mudam sem ADR.
- **Ambiguidade:** procure primeiro a regra no [modelo de simulação](<../../architecture/simulation-model.md>),
  em [atos de conversa](<../../architecture/dialogue-acts.md>), em [presets](<../../architecture/presets.md>)
  e no [glossário](<../../glossary.md>): as tabelas de lá são a resposta, não ponto de partida.
  Se ainda faltar um número ou detalhe, escolha a opção mais simples que respeita as regras,
  escreva-a **primeiro na especificação** (com o teste) no mesmo PR e destaque na descrição do
  PR. Antes de abrir o PR, faça merge da `main` para ver se outra tarefa mexeu na mesma seção.
  Se a lacuna exigir mudar uma regra ou uma decisão de produto, **pare e peça decisão ao
  maintainer**.
- **Fora do escopo:** anote no PR (ou abra uma issue); não implemente.
- Rode `npm run check` com frequência (depois que a FND-01 existir).
- Commits convencionais, conferidos com `oss-gate.sh commit-msg "<mensagem>"`.

## 4. Ao terminar

1. `npm run check` verde; documentação e especificações atualizadas.
2. Mude o estado da tarefa no ROADMAP para ✅ concluída, com o número do PR, **no mesmo PR**.
3. `oss-gate.sh push --scan-only`, push da branch e PR com o título do prompt e o modelo de PR
   (o que, por que, como, lista de testes, evidência).
4. `gh pr checks --watch`. Na segunda rodada (D-30) o merge exige só o CI verde; fora dela,
   revisão (seção 5) pelo maintainer ou por um agente revisor.
5. Com checks verdes e revisão aprovada: `gh pr merge --squash --delete-branch`. Se o maintainer
   pediu para revisar antes, espere.
6. Proponha na memória CoALA apenas conhecimento durável que esteja ausente do código e dos documentos.
   Use `coala.py propose` com chave e evidência. Para procedimentos, inclua o teste em `--check`.
   Consulte `review` e registre o resultado verificado em `promote <id> --result "…"`.
   Mantenha segredos fora da memória.
7. Depois do merge, confira alterações locais e salve arquivos ignorados importantes,
   inclusive a memória CoALA. Na raiz de `ai-fantasy/`, remova apenas a worktree da tarefa
   com `git worktree remove "../ai-fantasy.worktrees/<id>"`. Confira `git worktree list`.

## 5. Prompt do revisor

```text
Você revisa o PR <número> da tarefa <ID> do AI Fantasy. Leia docs/planning/prompts/<ID>.md, as
especificações citadas nele e o diff completo. Não altere código; responda com aprovação ou com
uma lista de problemas, cada um com arquivo, linha e motivo.
```

O revisor confere:

- [ ] O diff cumpre o objetivo e fica dentro do escopo.
- [ ] Os testes da lista existem e falhariam sem a mudança; gates de cobertura e mutação verdes.
- [ ] O motor continua puro e determinístico (replay e ouro verdes, quando aplicável).
- [ ] Nenhuma saída de modelo chega ao estado sem virar ato ou preset validado.
- [ ] A chave do OpenRouter não aparece no navegador, em logs, em respostas ou no git.
- [ ] Complexidade e tamanho dentro dos limites.
- [ ] Especificações, ADRs e ROADMAP refletem a mudança.
- [ ] Nada da lista "fora do produto" entrou.

## 6. Paralelismo

- Toda tarefa cujas dependências estão concluídas pode correr em paralelo, cada uma na sua
  worktree e na sua branch. Consulte o [paralelismo do DAG](<../../../ROADMAP.md#paralelismo>).
- Conflitos (por exemplo, na tabela de estado do ROADMAP) se resolvem por merge da `main` na
  branch, mantendo as duas mudanças. Nunca rebase nem force-push.
- Se duas tarefas mexerem no mesmo módulo sem esperar, o PR que entrar depois se adapta.

## 7. Índice das tarefas

### Vila, regiões e mundo

O [índice do DAG](<../../../ROADMAP.md#dag>) organiza os prompts por frente. Cada linha contém o
arquivo da tarefa e a [cópia completa no roteiro](<../../../ROADMAP.md#prompts-completos>).
Ao alterar um prompt, mantenha as duas versões iguais. A tabela da frente é a fonte de estado.

- [BASE-01](<BASE-01.md>) inicia o contrato da vila.
- [PES-01](<PES-01.md>) confere as fontes da [pesquisa recebida](<../../studies/AI-Fantasy-Pesquisa.md>) a partir da [síntese](<../research-findings.md>). A [revisão independente de 2026-12-18](<../research-audit-2026-12-18.md>) registra o resultado.
- [RET-00](<RET-00.md>) isola a prova finita depois de PES-01 e BASE-03. A prova cega com o produto permanece em [RET-07](<RET-07.md>).
- [VIL-07](<VIL-07.md>) reúne as evidências da primeira entrega de 50 anos.
- [ENT-06](<ENT-06.md>) fecha o parecer do produto completo.

Os códigos R01 a R16 dos prompts remetem às seções do estudo. E1 a E4 remetem aos
[protocolos do plano](<../../../ROADMAP.md#protocolos-de-decisão>). Ao mudar uma
dependência ou título, sincronize também o [índice compacto](<../deep-research.md#anexo-de-trabalho--dependências-da-versão-em-revisão>).
O relatório e o ZIP preservam a revisão original da pesquisa. Uma prioridade P0 a P3
da matriz de pesquisa indica a ordem de revisão do plano.

A solicitação do roteiro não autoriza implementar o DAG. Leia o [contrato de execução](<../../../ROADMAP.md#contrato-de-execução>),
inclusive o procedimento para dependência bloqueada. Parecer inconclusivo não equivale a domínio validado.

### Simulação social assistida

Estas 25 tarefas pertencem à rodada encerrada em 17/12/2026. Os arquivos preservam o contexto
daquela execução. Para referências às seções do roteiro anterior, consulte `git show 0e047c5:ROADMAP.md`.
O [protocolo da rodada](<../../engineering/social-simulation.md>) e o [parecer técnico](<../../evaluation/2026-12-17-social-engine-evidence.md>)
registram os critérios e os resultados. A autorização de gasto daquela rodada era específica dela.

| Id | Tarefa | Frente | Depende de |
| --- | --- | --- | --- |
| [SIM-01](<SIM-01.md>) | Fixar o contrato da simulação social | Base | — |
| [CEN-01](<CEN-01.md>) | Especificar os oito pares de cenários | Base | SIM-01 |
| [OBS-01](<OBS-01.md>) | Explicar atos, ausências e circulação de fatos | Medição | SIM-01 |
| [DEC-01](<DEC-01.md>) | Unificar a avaliação remota em Decision 2 | Decisão | SIM-01 |
| [PAR-01](<PAR-01.md>) | Distribuir pares e consolidar resultados em ordem estável | Medição | CEN-01, OBS-01 |
| [DEC-02](<DEC-02.md>) | Preparar perguntas tipadas e gabaritos independentes | Decisão | CEN-01, DEC-01 |
| [OBS-02](<OBS-02.md>) | Congelar a referência antes de mudar o comportamento | Medição | PAR-01 |
| [DEC-03](<DEC-03.md>) | Coletar respostas de referência com custo limitado | Decisão | DEC-02, OBS-02 |
| [MAT-01](<MAT-01.md>) | Calcular alternativas sociais com regras inteiras | Motor | OBS-02 |
| [MAT-02](<MAT-02.md>) | Calibrar quando uma regra basta | Decisão | MAT-01, DEC-03 |
| [INT-01](<INT-01.md>) | Manter intenções e mudar de estratégia | Social | MAT-01 |
| [MEM-01](<MEM-01.md>) | Limitar o conhecimento ao que cada NPC percebeu | Social | OBS-02 |
| [MEM-02](<MEM-02.md>) | Distinguir dúvida, engano, mentira e retratação | Social | MEM-01 |
| [DIA-01](<DIA-01.md>) | Reduzir ecos sem perder avisos úteis | Social | INT-01, MEM-01 |
| [GRP-01](<GRP-01.md>) | Modelar a oportunidade de falar e o silêncio | Social | OBS-02 |
| [COR-01](<COR-01.md>) | Antecipar a urgência e localizar a emoção | Social | MAT-01 |
| [GRP-02](<GRP-02.md>) | Separar conversas, atenção e privacidade | Social | GRP-01, MEM-01, COR-01 |
| [VIN-01](<VIN-01.md>) | Separar reparação, perdão e confiança | Social | INT-01, MEM-02 |
| [VIN-02](<VIN-02.md>) | Avaliar saudade, reputação e mudança de personalidade | Social | VIN-01, GRP-01 |
| [MED-01](<MED-01.md>) | Mediar um conflito sem conhecer intenções privadas | Social | DIA-01, GRP-02, VIN-01 |
| [LIM-01](<LIM-01.md>) | Observar o limite entre hostilidade e contato físico | Social | MED-01 |
| [OBS-03](<OBS-03.md>) | Comparar versões e procurar regressões em cenas longas | Síntese | LIM-01, VIN-02 |
| [REL-01](<REL-01.md>) | Emitir o parecer independente do motor | Síntese | OBS-03 |
| [MAT-03](<MAT-03.md>) | Verificar a dispensa de consultas em dados inéditos | Decisão | MAT-02, OBS-03 |
| [REL-02](<REL-02.md>) | Consolidar a política de uso do Decision 2 | Síntese | REL-01, MAT-03 |

### Fundação e validação anteriores

| Id | Tarefa | Fase | Depende de |
| --- | --- | --- | --- |
| [FND-01](<FND-01.md>) | Monorepo TypeScript, gates e CI | F1 | — |
| [CORE-01](<CORE-01.md>) | Domínio, aritmética em bp, sorteio e registro | F2 | FND-01 |
| [CORE-02](<CORE-02.md>) | Tempo, contexto e grade | F2 | CORE-01 |
| [CORE-03](<CORE-03.md>) | Catálogos de presets v0 | F2 | CORE-01 |
| [CORE-04](<CORE-04.md>) | Status em camadas, ameaça, presença e modelo de memória | F2 | CORE-02, CORE-03 |
| [CORE-05](<CORE-05.md>) | Geração de elenco e laços | F2 | CORE-04 |
| [SOC-01](<SOC-01.md>) | Atos: validação, custo, quem ouve e interpretação | F3 | CORE-04 |
| [SOC-02](<SOC-02.md>) | Sinais e percepção do momento | F3 | SOC-01 |
| [SOC-03](<SOC-03.md>) | Consequências: avaliação emocional, pedidos e mentiras | F3 | SOC-02 |
| [SOC-04](<SOC-04.md>) | Decisão e turnos | F3 | SOC-03 |
| [SOC-05](<SOC-05.md>) | Passo do motor, sessão e replay | F3 | SOC-04 |
| [SOC-06](<SOC-06.md>) | Personalidade que muda e continuidade entre fatias | F3 | SOC-05 |
| [SRV-01](<SRV-01.md>) | Servidor local | F4 | FND-01 |
| [WEB-01](<WEB-01.md>) | Site base e playground manual | F4 | FND-01, CORE-05 |
| [WEB-02](<WEB-02.md>) | Cena e controles (sem IA) | F4 | WEB-01, SOC-05, AI-01 |
| [WEB-03](<WEB-03.md>) | Inspetor e sessões | F4 | WEB-02, SRV-01, SOC-06 |
| [AI-01](<AI-01.md>) | Portas de IA, perguntas do SOM e falas prontas | F4 | CORE-04 |
| [AI-02](<AI-02.md>) | SOM via OpenRouter e fala livre do jogador | F5 | AI-01, SRV-01, WEB-02 |
| [AI-03](<AI-03.md>) | Modelo de texto via OpenRouter e encenação | F5 | AI-01, SRV-01, WEB-02 |
| [AI-04](<AI-04.md>) | Playground por premissa | F5 | AI-02, WEB-01 |
| [EVAL-01](<EVAL-01.md>) | Avaliação no site e painel de métricas | F6 | WEB-03, AI-03 |
| [EVAL-02](<EVAL-02.md>) | Cenas douradas | F6 | EVAL-01, AI-02, AI-04, SOC-06 |
| [EVAL-03](<EVAL-03.md>) | Rodada de validação com o maintainer | F6 | EVAL-02 |
| [PERF-01](<PERF-01.md>) | Núcleo em WebAssembly (só se a medição pedir) | F7 | EVAL-01 |

## 8. Modelo para uma tarefa nova

Uma tarefa nova entra primeiro no ROADMAP e ganha um prompt com estas seções: cabeçalho (fase,
dependências, branch, título do PR), Objetivo, Leia antes, Escopo (inclui e não inclui),
Entregáveis, Lista de testes, Critérios de aceite, Bloqueios e retomada, Cuidados e Encerramento.
