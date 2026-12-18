# VID-04 — Representar parentesco e predisposições herdadas

Execute apenas VID-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-01, TEM-02
- **Branch** — `feat/vid-04-model-kinship-and-inherited-variation`
- **Título do PR** — `feat(life): model kinship and inherited variation`

## Objetivo

Representar parentesco e predisposições herdadas. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe ascendência, vínculos legais, adoção, convivência e cuidado. Combine predisposições com variação individual reproduzível. Declare o que não pode ser inferido de ascendência.

Separe vínculo familiar, responsabilidade de cuidado e predisposição. Preserve filiação conhecida quando residência e responsáveis mudarem.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Grafo familiar validado e sorteios de predisposições identificados. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Adoção sem vínculo biológico.
- Irmãos com experiências distintas.
- Ascendente apontando para descendente.

## Critérios de aceite

- [ ] Família de criação pode diferir da ascendência.
- [ ] Nenhum ciclo genealógico e nenhum destino social imposto pela linhagem.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ciclo, idade impossível ou transmissão automática de crenças.
- **Retomada** — Impedir o vínculo e conservar a causa. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
