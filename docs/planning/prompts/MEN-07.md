# MEN-07 — Transmitir estratégias e conhecimentos entre gerações

Execute apenas MEN-07 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-06, PSI-04
- **Branch** — `feat/men-07-pass-learned-skills-through-social-contact`
- **Título do PR** — `feat(mind): pass learned skills through social contact`

## Objetivo

Transmitir estratégias e conhecimentos entre gerações. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Diferencie observação, ensino, tentativa, equívoco e esquecimento. Registre quem pode ensinar e qual parte foi observada. Permita o desaparecimento de uma prática sem transmissão.

Separe observar, imitar, praticar e ensinar. Registre quem transmitiu, oportunidade, qualidade percebida e uso posterior. Um gesto visto pode ser mal aprendido.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Repertório aprendido, fontes e controles entre mestre e aprendiz. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Observar apenas o fim da tarefa.
- Mestre parte antes de ensinar.
- Filho criado por outro grupo.

## Critérios de aceite

- [ ] Habilidade adquirida tem caminho de exposição e prática.
- [ ] Conhecimento não se espalha automaticamente por parentesco ou proximidade.

## Bloqueios e retomada

- **Sinal de bloqueio** — Todos aprendem simultaneamente sem contato.
- **Retomada** — Reconstruir o primeiro salto sem fonte. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
