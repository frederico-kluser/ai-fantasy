# PSI-05 — Atribuir valor pessoal a pessoas, coisas e ideais

Execute apenas PSI-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-04, LAR-05
- **Branch** — `feat/psi-05-value-people-possessions-and-personal-ideals`
- **Título do PR** — `feat(mind): value people possessions and personal ideals`

## Objetivo

Atribuir valor pessoal a pessoas, coisas e ideais. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Separe valor de troca, utilidade, apego, dever e identidade. Permita importância alta acompanhada de raiva ou pouca confiança. Conserve o vínculo afetivo após venda ou morte.

Pontue cada benefício uma vez por beneficiário, dimensão, período e causa. No controle de privação máxima, comer só dá 8.000. Repartir dá 7.000 mais 6.000 sociais antes da supressão. Compare piso social zero, piso de 20% e piso zero com custo de 1.500 por quebrar a promessa.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Consulta de motivos por pessoa e objeto e histórico de variação. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Anel barato de família.
- Casa já vendida.
- Pai amado e pouco confiável.
- Contar o cuidado da mesma pessoa em dois termos ou retirar apenas a promessa mantendo a privação.

## Critérios de aceite

- [ ] Preço e apego variam independentemente.
- [ ] Mudança relevante aponta para experiências do próprio personagem.
- [ ] As diferenças de valor de repartir frente a comer só são −1.000, +200 e +500 respectivamente. O diagnóstico expõe o termo que mudou antes do sorteio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um preço apaga o valor afetivo ou uma antipatia elimina todo dever.
- **Retomada** — Separar dimensões no cálculo. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
