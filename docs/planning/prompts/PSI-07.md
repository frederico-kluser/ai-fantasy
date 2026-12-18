# PSI-07 — Dar preferências, amizades e custo ao lazer

Execute apenas PSI-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-05, LAR-06
- **Branch** — `feat/psi-07-choose-leisure-and-social-activities`
- **Título do PR** — `feat(mind): choose leisure and social activities`

## Objetivo

Dar preferências, amizades e custo ao lazer. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione interesse adquirido, tédio, disponibilidade, renda e companhia. Inclua atividades gratuitas, hobbies a sós e convites. Defina como surgem gostos e quando se perde o interesse.

Uma caminhada gratuita consome tempo. Um encontro consome tempo de todos os participantes e requer aceite. Só credite ganho de habilidade quando houver prática.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Atividades de lazer ligadas ao calendário e motivos da escolha. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Convite de amigo distante.
- Dia livre sem renda.
- Atividade repetida com prazer decrescente.

## Critérios de aceite

- [ ] Lazer consome tempo e somente os recursos declarados.
- [ ] As preferências alteram as opções e respeitam acesso e oferta.

## Bloqueios e retomada

- **Sinal de bloqueio** — Atividade impossível vence a escolha.
- **Retomada** — Verificar acesso antes de pontuar. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
