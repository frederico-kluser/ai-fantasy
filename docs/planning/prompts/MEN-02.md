# MEN-02 — Organizar projetos de vida e objetivos conflitantes

Execute apenas MEN-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — PSI-06, PSI-07, PSI-08
- **Branch** — `feat/men-02-manage-competing-long-term-goals`
- **Título do PR** — `feat(mind): manage competing long term goals`

## Objetivo

Organizar projetos de vida e objetivos conflitantes. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R01, R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Combine necessidades, sonhos, compromissos e prazos. Defina como iniciar, suspender, substituir e abandonar um objetivo. Registre o custo de adiar ou não agir.

Conserve o conjunto de opções, inclusive esperar, e registre por que cada uma saiu da disputa. Podar uma opção de baixa pontuação pode alterar os pesos das demais.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Agenda de objetivos com motivo, horizonte, prioridade e estado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Comprar casa ou estudar.
- Encontro de lazer durante urgência.
- Retomar vocação após viuvez.

## Critérios de aceite

- [ ] Metas sobrevivem a mudanças de atividade e têm causa de encerramento.
- [ ] A mesma obrigação não consome duas vezes o tempo da pessoa.

## Bloqueios e retomada

- **Sinal de bloqueio** — Meta sem oportunidade bloqueia indefinidamente as demais.
- **Retomada** — Criar revisão de viabilidade e prazo. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
