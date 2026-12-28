# TEC-01 — Permitir invenção e adoção de técnicas

## Retomada do protótipo arquivado

**O que já foi feito.** O perfil trata invenção, aprendizagem e custo de produção. O ensaio registrou 13 casos e repetiu a leitura de 65 saídas históricas. A [cópia recuperada](<../legacy/tec-01.patch>) e a [base para reprodução](<../legacy/README.md>) preservam o trabalho de dezembro.

**O que falta.** Incluir a [regressão do inventor](<../retomada-2026-12-22-inventor.patch>), conferir adoção e custos e repetir a leitura de registros antigos sem alterar os bytes. O próximo uso está em [ORG-06](<ORG-06.md>). As instruções abaixo documentam a tarefa histórica.

Execute apenas TEC-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — MEN-07, ECO-02
- **Branch** — `feat/tec-01-diffuse-production-techniques-through-learning`
- **Título do PR** — `feat(society): diffuse production techniques through learning`

## Objetivo

Permitir invenção e adoção de técnicas. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Declare técnicas possíveis, pré-requisitos, custo de aprender e vantagem local. Separe descoberta, conhecimento, acesso ao equipamento e uso. Permita melhoria, recusa e esquecimento.

Registre conhecimento, pré-requisitos, materiais e prática. Descoberta, transmissão e adoção são eventos separados. Detecte dependências circulares sem técnica inicial acessível.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Versões de receitas e trilha de adoção de uma técnica de moagem. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Técnica conhecida sem equipamento.
- Aprendiz inventa alternativa.
- Conhecimento se perde com a partida do mestre.

## Critérios de aceite

- [ ] Disponibilidade não força adoção.
- [ ] Mudança de produtividade deriva de execução documentada e paga seu custo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Aprendizado coletivo automático ou material criado do nada.
- **Retomada** — Isolar difusão e balanço da receita. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
