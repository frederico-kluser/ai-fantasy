# Documentação

Este diretório contém a definição do produto, as especificações do motor, as regras de engenharia
e o planejamento do AI Fantasy. O [README raiz](<../README.md>) apresenta o projeto; o
[ROADMAP](<../ROADMAP.md>) concentra tarefas, dependências e estado.

## Comece por aqui

O [produto nativo](<product.md>) tem [uma prova de MVP planejada](<../ROADMAP.md#mvp-da-sociedade-local>). O [guia de execução](<engineering/society-dag.md>) concentra os testes, as especificações FUT e a proposta de integração com jogos. A [qualificação v3](<engineering/multiplatform-qualification.md>) separa os perfis de GPU. Os índices do [protótipo](<planning/archive/ROADMAP-legacy.md>) e da [etapa nativa](<planning/archive/ROADMAP-native.md>) preservam as evidências anteriores.

| Se você… | Leia |
| --- | --- |
| quer apresentar a nova entrega ao time | [ordem das entregas](<../ROADMAP.md#ordem-das-entregas>) · [apresentação histórica](<team-briefing.md>) |
| é novo no projeto | [produto](<product.md>) → [glossário](<glossary.md>) |
| vai consultar regras do protótipo | [modelo de simulação](<architecture/simulation-model.md>) → [atos de conversa](<architecture/dialogue-acts.md>) → [presets](<architecture/presets.md>) |
| vai consultar a IA do protótipo | [integração de IA](<architecture/ai-integration.md>) |
| vai escrever código | [arquitetura](<architecture/overview.md>) → [regras](<engineering/development-rules.md>) → [testes](<engineering/testing-strategy.md>) → [qualidade](<engineering/code-quality.md>) |
| vai executar uma tarefa | [ROADMAP](<../ROADMAP.md>) → [guia dos agentes](<planning/prompts/README.md>) |
| quer entender a vila e a evolução até o mundo | [Caderno das 20 decisões](<planning/village-vision.md>) · [ADR 0033](<architecture/adr/0033-village-and-world.md>) |
| quer entender como a pesquisa mudou o plano | [Síntese](<planning/research-findings.md>) · [Relatório integral](<studies/AI-Fantasy-Pesquisa.md>) · [Ensaios recebidos](<studies/AI-Fantasy-Ensaios.zip>) |
| vai conferir as referências e os controles | [Revisão independente](<planning/research-audit-2026-12-18.md>) · [Prompt de pesquisa](<planning/deep-research.md>) · [PES-01](<planning/prompts/PES-01.md>) · [RET-00](<planning/prompts/RET-00.md>) · [Hipóteses históricas](<engineering/historical-validation.md>) · [Fontes históricas](<engineering/historical-sources.md>) · [Harmonização histórica](<engineering/historical-harmonization.md>) · [Independência da narração](<engineering/independence-control.md>) |
| vai conferir a reconstrução de passados | [Oráculo finito de reconstrução](<engineering/reconstruction-oracle.md>) · [Artefatos e limites](<../eval/reconstruction/oracle/README.md>) · [Contrato para APR-01](<../eval/reconstruction/oracle/apr-01-contract.md>) |
| vai copiar, migrar ou restaurar campanhas | [procedimento local](<engineering/campaign-recovery.md>) · [ensaio de recuperação](<evaluation/2026-12-22-ent-01-campaign-recovery.md>) |
| vai validar o motor | [qualificação Rust e GPU](<engineering/functional-qualification.md>) · [dívidas técnicas](<planning/technical-debt.md>) · [avaliação de conversas do protótipo](<engineering/evaluation.md>) |
| quer saber por quê | [decisões](<planning/decisions.md>) → [ADRs](<architecture/adr/README.md>) |
| vai revisar um PR | [checklist de revisão](<engineering/development-rules.md#14-checklist-rápido-de-revisão>) |

## Mapa

```text
docs/
├── README.md                     ← este índice
├── team-briefing.md              ← apresentação completa do projeto para o time
├── product.md                    ← definição canônica do produto
├── glossary.md                   ← vocabulário
├── architecture/
│   ├── overview.md               ← pacotes, API do motor, servidor, site, fluxo
│   ├── simulation-model.md       ← regras do motor (camadas, Maslow, turnos, sorteios)
│   ├── dialogue-acts.md          ← atos, tons, tópicos, consequências, pedidos
│   ├── presets.md                ← catálogos e premissa → presets
│   ├── ai-integration.md         ← SOM e modelo de texto via OpenRouter
│   └── adr/                      ← decisões estruturais (vigentes: 0013–0022)
├── engineering/
│   ├── development-rules.md      ← contrato do dia a dia
│   ├── testing-strategy.md       ← TDD, suítes, gates
│   ├── test-backlog.md           ← cenários a testar depois (ADR 0022)
│   ├── code-quality.md           ← complexidade, padrões, documentação
│   ├── campaign-recovery.md      ← inspeção e restauração em destino novo
│   ├── evaluation.md             ← métricas e rodada de validação
│   ├── historical-sources.md     ← fontes, licenças e lacunas (HIS-01)
│   ├── historical-harmonization.md ← máscaras, partições e conversores (HIS-02)
│   ├── historical-validation.md  ← hipóteses e controles históricos
│   ├── independence-control.md   ← fronteira da inferência e comparação de saída e volta
│   └── reconstruction-oracle.md  ← oráculo finito de reconstrução
├── planning/
│   ├── decisions.md              ← decisões do maintainer (D-09 em diante)
│   ├── deep-research.md          ← pedido de pesquisa e dependências do plano
│   ├── research-findings.md      ← síntese da pesquisa incorporada
│   ├── research-audit-2026-12-18.md ← conferência de fontes da PES-01
│   ├── village-vision.md         ← as 20 decisões da vila
│   └── prompts/                  ← guia dos agentes e um prompt por tarefa
└── studies/                      ← pesquisas que alimentaram a mudança (histórico)
```

## Regras da documentação

1. Português do Brasil para produto e engenharia; inglês para identificadores, TSDoc e commits.
2. Links relativos e válidos (`npx markdownlint-cli2 "**/*.md"` e o verificador de links do CI).
3. Diagramas em Mermaid.
4. Um fato, um lugar: referencie a fonte em vez de copiar.
5. Regra do motor → especificação + ADR; número → tabela de constantes; decisão de produto →
   `planning/decisions.md`; tarefa → ROADMAP e prompt.
6. Sem segredos, dados pessoais ou conteúdo de terceiros sem licença.
7. ADR aceito não é reescrito; é substituído por outro.

## Estado

**Base TypeScript pronta (FND-01).** O produto foi redefinido em 2026-11-09 (D-09) e o plano
antigo foi removido; ele continua no histórico do git. O monorepo, os gates de qualidade e o CI
existem ([ADR 0020](<architecture/adr/0020-base-tools-and-libraries.md>)); as próximas tarefas são a
[CORE-01](<planning/prompts/CORE-01.md>) e a [SRV-01](<planning/prompts/SRV-01.md>).
