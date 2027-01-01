# Guia dos agentes e prompts das tarefas

## Escolher uma tarefa da prova de conceito

O [DAG v4](<../../../ROADMAP.md#dag>) informa o estado e as dependências de cada ID. As fichas vigentes ficam no [guia de execução](<../../engineering/society-dag.md>), na seção com o ID em minúsculas. Os arquivos individuais desta pasta documentam tarefas anteriores, incluindo as de memória com os respectivos recibos no acervo.

Comece pela [ordem das entregas](<../../../ROADMAP.md#ordem-das-entregas>) e pela [prova de MVP-01](<../../engineering/society-dag.md#mvp-01>). A [prova de POR-01](<../../evaluation/poc/POR-01.md>) cobre o relógio e o contador. A transferência entre plataformas, a ampliação de escala e os refinamentos ficam [depois do MVP](<../../../ROADMAP.md#depois-do-mvp>).

Para uma tarefa [VIV](<../../engineering/society-dag.md#vida-contínua-na-vila>), localizar as provas FUT que a ficha estende. O mesmo guia reúne os [contratos](<../../engineering/society-dag.md#contratos-compartilhados>) e as [16 especificações FUT](<../../engineering/society-dag.md#fichas-de-implementação>). A [separação por perfil](<../../architecture/adr/0099-local-society-expansion.md>) continua obrigatória. Para UNI, EXE, CAL, HER, OFC e FOC, consultar as [fichas de universos configuráveis](<../../engineering/society-dag.md#universos-configuráveis>), o [ADR 0101](<../../architecture/adr/0101-authored-worlds.md>) e o [contrato de configuração pelo jogo](<../../engineering/society-dag.md#configuração-pelo-jogo>).

Os três contratos iniciais são independentes. Cada um admite testes no host para verificar estruturas e interfaces. As decisões do mundo continuam na GPU.

| Ficha vigente | Responsabilidade |
| --- | --- |
| [MAP-01](<../../engineering/society-dag.md#map-01>) | Validar os dados do mapa importado e do cenário |
| [FAL-01](<../../engineering/society-dag.md#fal-01>) | Entregar atos de diálogo e percepções individuais |
| [JOG-01](<../../engineering/society-dag.md#jog-01>) | Identificar pedidos, ações físicas pendentes e resultados |

### Iniciar um agente

```text
Execute somente <ID> do DAG v4. Leia AGENTS.md, o produto, o ADR 0097 e
a seção do ID em docs/engineering/society-dag.md. Confira as dependências
integradas e a disponibilidade online. Registre T1, T2 e T3 antes do código.
Trabalhe em uma worktree e um PR exclusivos. Preserve as provas anteriores.
```

1. Ler [AGENTS.md](<../../../AGENTS.md>), [produto](<../../product.md>), [ADR 0090](<../../architecture/adr/0090-native-gpu-engine.md>), [ADR 0097](<../../architecture/adr/0097-living-society.md>) e [regras de desenvolvimento](<../../engineering/development-rules.md>). Recuperar o contexto pelo CoALA e conferir os trechos encontrados na fonte.

   ```bash
   python3 .agents/ai-fantasy-coala-agent-skill/scripts/coala.py recall "<ID> <título>" --phase analyze --kind doc --tags vigente --budget 1500
   ```

   Para conferir a separação entre plano vigente, acervo e código, usar `python3 scripts/check-coala-retrieval.py`. A verificação sincroniza o catálogo local. Para consultar os roteiros anteriores, trocar `--tags vigente` por `--tags acervo`.

2. Na `main` limpa, conferir a revisão integrada, a lista online e as provas de **todas** as dependências. Uma auditoria offline permite examinar a árvore. A liberação exige a consulta online e a autorização do maintainer.

   ```bash
   git fetch origin
   git merge --ff-only origin/main
   cargo xtask roadmap audit
   cargo xtask roadmap next
   git worktree list
   ```

3. Conferir se há PR ou worktree em andamento para o ID escolhido. Reutilizar a worktree da tarefa se já existir. Para criar uma nova, manter a `main` no repositório original. Usar a branch `<tipo>/<id-em-minúsculas>-<slug>`, uma worktree e um PR por ID. Exemplo para MAP-01, a partir da raiz do projeto.

   ```bash
   git worktree add -b feat/map-01-import ../ai-fantasy.worktrees/map-01 origin/main
   ```

### Desenvolver e comprovar

- Registrar as entradas, resultados esperados e controles negativos dos três testes do ID. Seguir TDD. Conferir o limite de cada função, Rustdoc e o responsável por cada escrita.
- Rodar apenas uma carga física por vez com supervisor independente. Respeitar os [limites de memória](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>) e o [perfil da plataforma](<../../engineering/multiplatform-qualification.md>). Sob pressão crítica, interromper e preservar a última revisão válida.
- Alterar somente a linha do ID na tabela de tarefas. Para propor conclusão, incluir `docs/evaluation/poc/<ID>.md` com perfil, testes e provas conforme o [guia v4](<../../engineering/society-dag.md>). Em caso de falha, registrar a causa e o passo de reprodução. As tarefas dependentes aguardam a recuperação.
- Validar a mensagem de commit, executar a varredura de segredos e cumprir os gates de push, revisão e CI. Sincronizar por merge, integrar por squash e repetir a consulta online antes de iniciar uma tarefa dependente.

### Conferir a frente de memória

A [auditoria de VRM-08](<../../evaluation/2026-12-31-vrm-08-gpu.md>) confirmou os recibos de VRM-04 a VRM-07 e liberou o relógio. Para recuperar essa verificação, use o [índice nativo](<../archive/ROADMAP-native.md#vrm>) e o [protocolo de evidências](<../../engineering/native-evidence.md>). A auditoria reconhece também as revisões anteriores à mudança de pasta.

## Registro operacional anterior

<details>
<summary>Fila de 136 fichas em 31/12/2026 e instruções históricas de retomada</summary>

O registro abaixo preserva o processo anterior à [decisão D-53](<../decisions.md#sociedade-viva-para-jogos>). A fila única e seu modelo de ficha aplicam-se ao histórico dos protocolos v1 a v3. Para a prova de conceito, use o [DAG v4](<../../../ROADMAP.md#dag>).

A fila anterior do [Hermeneutic Core em Rust e GPU](<../archive/ROADMAP-native.md#dag>) tem uma ficha individual por tarefa nesta pasta. Os demais arquivos preservam as especificações e as evidências das rodadas anteriores.

**Desde VRM-01**, a [qualificação v2](<../../engineering/functional-qualification.md>) separa o desenvolvimento do [aceite físico v3](<../../engineering/multiplatform-qualification.md>). Nas fichas, a exigência de predecessora integrada e comprovada e a cláusula de bloqueio integral regem o aceite. Para desenvolver, a exceção de [D-48](<../decisions.md#motor-nativo-em-rust-e-gpu>) permite até oito conferidas aguardando apenas a prova física.

## 1. Como iniciar um agente

Para uma tarefa de desenvolvimento autorizada, substituir o ID pelo primeiro liberado em `origin/main`.

```text
Execute somente <ID> do ROADMAP nativo. Leia o contrato do projeto, o ADR 0090,
a ficha docs/planning/prompts/<ID>.md e os protocolos de qualificação v1, v2 e v3.
Verifique o prefixo, registre os testes e separe conferência funcional de aceite.
Em falha, pare a fila, preserve a última revisão válida e corrija a causa.
```

## 2. Antes de começar

1. Ler [AGENTS.md](<../../../AGENTS.md>), [produto](<../../product.md>), [ADR 0090](<../../architecture/adr/0090-native-gpu-engine.md>), [protocolo de aceite](<../../engineering/gpu-qualification.md>) e o [contrato de execução](<../archive/ROADMAP-native.md#contrato-de-execução>).
2. Na raiz limpa, atualizar a referência de `origin/main` e seguir a [verificação nativa](<../../engineering/native-evidence.md>). Confirmar a tarefa com `cargo xtask roadmap next` para desenvolvimento ou `cargo xtask roadmap qualify` para quitação. Conferir a evidência de cada tarefa anterior, inclusive regressões reabertas. Confirmar que o ID está na fila nativa. [RIG-01](<RIG-01.md>) é a entrada. O antigo PR de CUL-01 não libera nem impede tarefas nativas.
3. Reutilizar a worktree correta se já existir. Criar as demais em `../ai-fantasy.worktrees/` com o ID em minúsculas. A `main` fica no repositório original. Conferir as mudanças locais antes de sincronizar por merge.

   ```bash
   git fetch origin
   git worktree list
   git worktree add -b "<branch-da-ficha>" "../ai-fantasy.worktrees/<id>" origin/main
   ```

4. Recuperar contexto, conferir as fontes e identificar quais decisões pertencem ao protótipo.

   ```bash
   python3 .agents/ai-fantasy-coala-agent-skill/scripts/coala.py recall "<ID> <título> Rust GPU" --phase analyze --budget 1500
   ```

5. Escrever os três cenários da ficha com entradas, resultados esperados, variantes e prova de falha. Acrescentar as invariantes aplicáveis e congelar o oráculo antes da coleta.

## 3. Durante a tarefa

Quando começar uma ficha, atualize a linha do roadmap e inclua no prompt as seções **O que já foi feito** e **O que falta**. Cite revisão ou PR, testes executados, resultado, pendências e o primeiro passo reproduzível. Ao conferir, deixe explícito o que ainda depende da GPU física. Ao concluir, vincule o recibo. Preserve o contrato dos testes, os critérios e os recibos já integrados. No registro de evidência, use a ficha da base conforme o [procedimento da fila](<../../engineering/native-evidence.md#como-montar-a-prova>).

Uma ficha em espera pode ter **Trabalho anterior** com vetores ou um piloto a reaproveitar. Esse registro não inicia a ficha. Consulte o [resumo de desenvolvimento](<../archive/ROADMAP-native.md#estado-do-desenvolvimento>) para localizar a frente em andamento.

- Seguir TDD, dentro dos limites de complexidade e segurança das [regras de desenvolvimento](<../../engineering/development-rules.md>). Usar Rustdoc para a API, testes mínimos de regressão e casos de fronteira. Cenários extras podem ir para o backlog. Os controles da ficha e do protocolo ficam na entrega.
- Toda simulação de produto exige GPU. Apenas a conferência funcional pode usar o PTX revisado no simulador isolado. O host pode conferir inventário, formatos e vetores fixos. O simulador nunca atesta execução na placa.
- Aplicar os [limites de memória](<../../engineering/gpu-qualification.md#máquina-e-limites-de-memória>) em toda carga. Um executor por vez, com supervisor independente. Interromper ao primeiro sinal crítico. Para testar escassez, simular leituras e reduzir cotas de ensaio.
- Seguir os comandos reais da revisão em teste. RIG-02 estabelece a construção Rust e RIG-03 o verificador de recibos. Até lá, revisar a fila manualmente. Os comandos npm são da base histórica, sem valor como comprovação de kernels.
- Em falha, marcar a linha como bloqueada, apontar a prova e registrar a ação que permite repetir o caso. Trabalhar somente na recuperação da primeira pendência.

## 4. Ao terminar

1. Para conferir, anexar o [registro funcional](<../../engineering/functional-qualification.md#registro-funcional>), propor `Conferida` e manter os critérios desmarcados. Para concluir, anexar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e preencher A1 a A3 na ficha. A tabela do roteiro guarda situação, link do relatório e PR. Propor a disponibilidade da próxima linha apenas quando houver vaga. A liberação exige integração e conferência online.
2. Executar a varredura de segredos, validar o Conventional Commit, cumprir o gate de push e abrir um PR por tarefa. Incluir objetivo, mudanças, ensaios, instruções de reprodução, consumo, riscos e reversão. Se houver código novo que altera a regra ou o contrato, atualizar a especificação e o ADR.
3. Conferir os checks obrigatórios e a revisão. O aceite continua exigindo recibo real da placa de referência. Ausência de cota mantém o PR pendente. Integrar por squash, sem rebase nem force-push. Conferir a árvore de destino e a validade das provas antes de iniciar outra tarefa.
4. Preservar arquivos locais importantes antes de remover apenas a worktree já integrada. Atualizar a memória local pelo procedimento em AGENTS.md quando houver conhecimento durável adicional.

## 5. Prompt do revisor

```text
Revise a tarefa <ID> contra sua ficha e a versão vigente do protocolo.
Confirme a cadeia anterior, o artefato ensaiado e a prova de cada cenário.
Localize a execução de domínio na GPU e os donos da memória. Confira limites,
erro, reabertura, replay e independência do observador quando aplicáveis.
Informe o primeiro impedimento reproduzível, o efeito e a condição de retomada.
Não promova um resultado inconclusivo ou uma prova do protótipo.
```

## 6. Paralelismo

A fila tem um único próximo ID. O paralelismo faz parte do processamento interno da GPU. A conferência integrada libera uma sucessora por vez até o limite de oito pendências físicas. A execução dos testes físicos deve respeitar a fila única e o supervisor.

## 7. Índice das tarefas

A [tabela do roteiro](<../archive/ROADMAP-native.md#dag>) é a fonte de ordem e estado. Cada ficha contém a especificação completa de uma tarefa. Corrigir a ficha e o índice na mesma revisão se o contrato de execução mudar.

## 8. Modelo para uma tarefa nova

Usar [RIG-01](<RIG-01.md>) como modelo de estrutura. Incluir ID inédito, ordem, pré-requisito, branch, título, área prevista, história, funcionamento, entradas, cenários distintos, critérios verificáveis, prova e recuperação. Conferir unicidade, sucessor, contagens e ligações na mesma revisão. Uma alteração de critérios após observar resultados exige versão nova e preservação da medição anterior.

</details>

## Acervo do protótipo

### Vila, regiões e mundo

As 125 tarefas de dezembro da base TypeScript foram [arquivadas](<../archive/ROADMAP-legacy.md#dag>). Os [protocolos anteriores](<../archive/ROADMAP-legacy.md#protocolos-de-decisão>) e o [estudo de pesquisa](<../research-findings.md>) ajudam a escolher casos. As novas medições obedecem aos critérios nativos.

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
