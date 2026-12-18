# CUL-02 — Formar, manter e dissolver relações domésticas

Execute apenas CUL-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — CUL-01, VID-05, LAR-05
- **Branch** — `feat/cul-02-evolve-household-ties-and-separation`
- **Título do PR** — `feat(society): evolve household ties and separation`

## Objetivo

Formar, manter e dissolver relações domésticas. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe afeto, convivência, acordo, parentesco e direito de ocupação. Modele compromisso, união, separação, cuidado compartilhado e retorno segundo disponibilidade e regras do cenário.

Conte uniões por vínculo. Coabitação, consentimento, endereço, separação e dever de cuidado podem ter intervalos de validade diferentes.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Transições domésticas e responsabilidades por dependente. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Recusa de coabitação.
- Separação com dívida comum.
- Mudança de residência após reconciliação.

## Critérios de aceite

- [ ] União exige condições declaradas e a saída mantém obrigações vigentes.
- [ ] O registro separa preferência individual, imposição e situação do domicílio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um sorteio de casal apaga vontade individual ou dependente.
- **Retomada** — Refazer a transição pelas partes. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
