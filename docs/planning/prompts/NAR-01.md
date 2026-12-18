# NAR-01 — Selecionar evidência por época e observador

Execute apenas NAR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — OBSERV-02, POD-02
- **Branch** — `feat/nar-01-project-evidence-for-a-chosen-viewpoint`
- **Título do PR** — `feat(narrative): project evidence for a chosen viewpoint`

## Objetivo

Selecionar evidência por época e observador. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R02, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina narrador histórico, biografia individual e fala no instante do fato. Filtre causa, intenção, lembrança e segredo antes de montar qualquer pedido. Permita escolher a data de corte.

Compare três projeções da venda no ano 32. Arquivista, testemunha e vizinha recebem evidências distintas. A descoberta no ano 33 não pode vazar para nenhuma fala anterior.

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
