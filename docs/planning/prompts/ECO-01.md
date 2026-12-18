# ECO-01 — Distinguir lotes de bens únicos

Execute apenas ECO-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P06 · Produção, comércio e patrimônio
- **Dependências diretas** — LAR-05
- **Branch** — `feat/eco-01-track-commodities-and-unique-property`
- **Título do PR** — `feat(economy): track commodities and unique property`

## Objetivo

Distinguir lotes de bens únicos. Fechar as contas de uma economia em que famílias usam recursos, assumem riscos e transmitem patrimônio.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,acts,decision}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Defina unidades, estado de conservação, qualidade, autor, titulares e histórico de cada bem relevante. Permita dividir e somar recursos fungíveis compatíveis sem criar matéria.

Ao fracionar um lote, preserve unidade, origem e perdas. Um bem singular conserva identidade própria mesmo que se repartam cotas ou direitos de uso.

A população e as instituições só entram pelas regras já disponíveis. Não fixe por roteiro quem deve enriquecer.

## Entregáveis

Catálogo econômico e registros de lotes, imóveis e ferramentas. Área prevista — packages/engine/src/ e eval/village/economy/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Separar três sacas de dez.
- Reparar ferramenta herdada.
- Misturar lotes incompatíveis.

## Critérios de aceite

- [ ] Quantidades se conservam e o bem reparado preserva identidade.
- [ ] O histórico resolve direitos vigentes para qualquer data.

## Bloqueios e retomada

- **Sinal de bloqueio** — Objeto passa a existir duas vezes.
- **Retomada** — Localizar a origem comum e invalidar a transferência duplicada. Repita o caso afetado e anexe a evidência.

## Cuidados

Toda mudança patrimonial deve ter origem e destino. Negociar, autorizar e liquidar são eventos distintos.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
