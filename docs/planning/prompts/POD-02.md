# POD-02 — Simular sucessão, perda de poder e transformação institucional

Execute apenas POD-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — POD-01, ECO-08, CUL-02
- **Branch** — `feat/pod-02-resolve-leadership-succession-and-collapse`
- **Título do PR** — `feat(society): resolve leadership succession and collapse`

## Objetivo

Simular sucessão, perda de poder e transformação institucional. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R11, R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele designação, herança de funções, eleição, apoio, vazio de autoridade e mudança de norma. Permita interpretação posterior como dinastia, conselho ou outro arranjo sem consultar o SOM.

Aplique a regra da vacância no instante correto. Duas pretensões podem resultar em impasse. Só classifique a forma de governo depois de observar como o poder mudou.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Cenário de sucessão contestada e registro das regras aplicadas. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Sucessor recusado.
- Seis transmissões familiares.
- Conselho retira o direito hereditário.

## Critérios de aceite

- [ ] Toda mudança indica quem reconheceu, contestou e executou a decisão.
- [ ] Remover qualquer nome de regime preserva o resultado.

## Bloqueios e retomada

- **Sinal de bloqueio** — O rótulo monarquia muda probabilidades.
- **Retomada** — Substituir por relações de poder verificáveis. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
