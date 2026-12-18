# RET-02 — Atribuir eventos de vida à população elegível

Execute apenas RET-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-01, VID-07
- **Branch** — `feat/ret-02-allocate-feasible-demographic-histories`
- **Título do PR** — `feat(return): allocate feasible demographic histories`

## Objetivo

Atribuir eventos de vida à população elegível. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R09, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Distribua eventos entre pessoas respeitando cronologia, vínculos, períodos de exposição, nascimentos, migrações e dissoluções de uniões. Pondere por experiências e registre a amostragem condicionada.

Mantenha a alocação provisória e reversível até considerar emprego, bens, memória e cuidado. Registre suporte, peso direto e chance de completar o restante. Uma escolha demográfica inviável adiante precisa permitir retrocesso.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Reconstrução demográfica com prova de compatibilidade por indivíduo e período. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- 120 divórcios com elegibilidade suficiente.
- Mesma cota impossível.
- Pessoa conhecida reaparece viva em outra cidade.
- Escolher B para a união que exige separação no Vale no ano 5, ou sortear uniformemente os quatro caminhos permitidos.

## Critérios de aceite

- [ ] Todos os totais válidos fecham e toda mudança tem participante elegível.
- [ ] Caso impossível conserva o estado de saída sem fabricar habitantes.
- [ ] No caso aberto restam CC, CD, DC e DD com pesos 3, 9, 1 e 3 sobre 16. No caso B fixado não há caminho. Uma busca incompleta informa incerteza.

## Bloqueios e retomada

- **Sinal de bloqueio** — Quota só fecha violando a idade ou uma morte.
- **Retomada** — Localizar a janela inviável e acionar tratamento de conflito. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
