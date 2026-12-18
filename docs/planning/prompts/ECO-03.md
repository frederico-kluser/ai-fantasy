# ECO-03 — Contratar pessoas e remunerar trabalho

Execute apenas ECO-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — ECO-02, VID-03
- **Branch** — `feat/eco-03-implement-employment-and-payroll`
- **Título do PR** — `feat(economy): implement employment and payroll`

## Objetivo

Contratar pessoas e remunerar trabalho. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Crie oferta de trabalho, jornada, salário combinado, atividade executada, falta e saída. Separe conta da oficina e orçamento familiar. Registre remuneração devida quando faltar caixa.

Separe contrato, horas feitas, remuneração devida e recebimento. Um turno reservado e interrompido não gera automaticamente um lote completo.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Cadastro de unidades produtivas e ciclo de folha e demissão. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Funcionário adoecido.
- Oficina insolvente.
- Trabalho familiar sem salário.

## Critérios de aceite

- [ ] Horas pagas, valores em atraso e produção têm causas verificáveis.
- [ ] Encerrar vínculo preserva direitos já acumulados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Folha consome horas indisponíveis ou saldo negativo não registrado.
- **Retomada** — Revalidar contrato e caixa. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
