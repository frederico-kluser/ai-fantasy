# POD-01 — Representar autoridade, delegação e contestação

Execute apenas POD-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — CUL-01, ECO-03
- **Branch** — `feat/pod-01-model-mandates-and-contested-authority`
- **Título do PR** — `feat(society): model mandates and contested authority`

## Objetivo

Representar autoridade, delegação e contestação. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Crie papéis, jurisdição, obrigações, representação, apoio e recursos para fazer cumprir decisões. Registre obediência, contestação e custo. Permita que uma ordem falhe.

Compare validade do mandato, recursos para execução, capacidade de recusar e consentimento livre. Uma ordem obedecida sob ameaça não demonstra legitimidade.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Registro de mandatos e verificações de autorização por ato. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Ordem fora da jurisdição.
- Conselho dividido.
- Autoridade sem meios para executar.

## Critérios de aceite

- [ ] Todo efeito coercitivo tem autor, meios e alcance.
- [ ] Comando e cumprimento são eventos separados.

## Bloqueios e retomada

- **Sinal de bloqueio** — Cargo concede poder ilimitado ou dispensa ações.
- **Retomada** — Exigir capacidade observável e checar o mandato. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
