# PAI-02 — Modelar coerção, escravidão e emancipação como processos históricos

Execute apenas PAI-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-01, CUL-02, HIS-05
- **Branch** — `feat/pai-02-represent-coercion-and-changes-in-legal-status`
- **Título do PR** — `feat(history): represent coercion and changes in legal status`

## Objetivo

Modelar coerção, escravidão e emancipação como processos históricos. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe decisão pessoal, restrição de liberdade, imposição institucional, apropriação de trabalho e resistência. Conserve vínculos familiares, agência e diferentes experiências. Represente pessoas por identidades próprias. Documente fontes incompletas e mudanças de regime.

Represente separadamente restrição imposta, trabalho apropriado, resistência, família, reivindicação de liberdade e exercício efetivo de direitos. Um registro incompleto conserva a lacuna.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Cenários históricos abstratos com auditoria de direitos, deslocamento e efeitos distributivos. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Coerção com recusa não observada.
- Emancipação sem acesso imediato à renda.
- Separação e reencontro familiar.

## Critérios de aceite

- [ ] Nenhuma imposição é registrada como consentimento ou traço inato.
- [ ] Mudanças de condição preservam identidade, relações e consequências materiais ao longo do tempo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Modelo reduz pessoa a item negociável ou naturaliza condição por origem.
- **Retomada** — Reestruturar direitos e revisar os casos afetados. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
