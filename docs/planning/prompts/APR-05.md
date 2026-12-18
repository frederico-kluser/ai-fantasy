# APR-05 — Gerir novas experiências, versões e reversão

Execute apenas APR-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P11 · Aprendizado entre escalas
- **Dependências diretas** — APR-04
- **Branch** — `feat/apr-05-version-training-cohorts-and-promotion-records`
- **Título do PR** — `feat(scales): version training cohorts and promotion records`

## Objetivo

Gerir novas experiências, versões e reversão. Aprender com vilas observadas diretamente e definir quando uma aproximação pode entrar numa campanha.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/adr/0033-village-and-world.md, docs/engineering/historical-validation.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md. Leia docs/planning/research-findings.md e as seções R13 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Recolha local opcional, treino periódico fora da campanha e ensaio de candidato em cópia independente. Registre versões, diferenças por grupo, regressões, decisão de promoção e caminho para restauração.

A coleta periódica usa consentimento e não altera a campanha aberta. Separe geração, validação, seleção e promoção. Repita o controle simples em toda revisão.

Esta frente não autoriza um novo provedor, nova dependência estrutural ou treino dentro de campanha.

## Entregáveis

Catálogo de versões e procedimento de atualização e retorno com simulações sintéticas. Área prevista — scripts/eval/, eval/scales/ e docs/evaluation/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Abrir campanha antiga após melhoria.
- Candidato pior numa região.
- Recusar contribuição de sessão privada.

## Critérios de aceite

- [ ] Reabrir não muda regras fixadas e dados privados não saem da máquina.
- [ ] Reversão recupera o perfil original ou informa incompatibilidade sem corromper arquivos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Treino online altera uma trajetória já iniciada.
- **Retomada** — Congelar versão e restaurar a partir do último marco íntegro. Repita o caso afetado e anexe a evidência.

## Cuidados

Treino fica fora da sessão. Um algoritmo aprendido é opcional. A campanha usa apenas regras ou artefatos locais determinísticos, congelados e autorizados pelo contrato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
