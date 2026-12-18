# RET-03 — Reconstruir empregos, moradias e circulação de bens

Execute apenas RET-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-02, ECO-08
- **Branch** — `feat/ret-03-rebuild-household-and-property-chains`
- **Título do PR** — `feat(return): rebuild household and property chains`

## Objetivo

Reconstruir empregos, moradias e circulação de bens. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R10, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue jornadas, produção, contratos, empréstimos, sucessões e transferências aos moradores válidos de cada período. Mantenha recursos agrupados e bens singulares sob rastreio individual.

Una componentes ligados por tempo exclusivo, lastro, titularidade ou obrigações. Volte às alocações de RET-02 se o único turno colidir com a separação presencial. Trate dependências circulares de compra e crédito numa liquidação simultânea solvente ou rejeite o ciclo.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Histórico patrimonial e conciliação de fluxos por lar. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Casa ocupada vendida durante ausência.
- Ferramenta enviada à cidade observada.
- Herança entre dois nascimentos.
- Exigir turno e separação simultâneos em locais diferentes ou vender F7 duas vezes após uma transferência.

## Critérios de aceite

- [ ] Toda operação preserva direitos, tempo e origem dos recursos.
- [ ] A soma de operações fecha com os totais publicados para cada janela.
- [ ] Nenhum recurso exclusivo se sobrepõe e nenhum patrimônio se duplica. O algoritmo pode desfazer escolhas provisórias sem alterar fatos já públicos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um bem já exportado é vendido de novo.
- **Retomada** — Fixar a transferência externa e reabrir apenas a parte ainda livre. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
