# RET-01 — Classificar fatos fixos e variáveis do intervalo

Execute apenas RET-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — REG-04
- **Branch** — `feat/ret-01-encode-constraints-for-missing-histories`
- **Título do PR** — `feat(return): encode constraints for missing histories`

## Objetivo

Classificar fatos fixos e variáveis do intervalo. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reúna marco de saída, compromissos, saldos por janela, pessoas conhecidas, eventos externos e limites físicos. Separe fato, alegação, estimativa e campo ainda livre. Ordene restrições pela data em que passam a valer.

Classifique cada entrada por origem, data de vigência, versão e suporte. Separe a prova de que um rumor circulou da verdade alegada. Aplique o contrato de RET-00 ao histórico conjunto, incluindo intervalos e mudanças de calendário.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Grafo de restrições por intervalo e relatório de incompatibilidades mínimas. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dois relatos incompatíveis.
- Pessoa comprovadamente em outro lugar.
- Óbito registrado antes de uma compra.
- Exigir como verdade duas versões opostas de uma venda ou fixar união com B e separação presencial durante sua ausência.

## Critérios de aceite

- [ ] Alegações contraditórias podem coexistir sem transformar ambas em verdade.
- [ ] Um fato fixo só admite trajetórias compatíveis.
- [ ] Conservam-se relatos incompatíveis como relatos. A impossibilidade do caso B aponta a menor combinação conflitante em vez de apagar uma âncora.

## Bloqueios e retomada

- **Sinal de bloqueio** — Fatos obrigatórios contraditórios.
- **Retomada** — Devolver diagnóstico das origens e manter a campanha anterior. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
