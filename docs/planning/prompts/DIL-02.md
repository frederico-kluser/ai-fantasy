# DIL-02 — Sustentar confiança, conflito e reparação no tempo

Execute apenas DIL-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — DIL-01, MEN-05
- **Branch** — `feat/dil-02-persist-social-consequences-beyond-scenes`
- **Título do PR** — `feat(dialogue): persist social consequences beyond scenes`

## Objetivo

Sustentar confiança, conflito e reparação no tempo. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Relacione versões, dívida moral, promessas e reputação com duração em calendário. Modele testemunhas, mediação, recusa e perdão sem restaurar confiança automaticamente. Preserve limites de contato.

Corrigir uma crença não desfaz o dano anterior. A recuperação da confiança depende de evidências e oportunidades posteriores de reparação.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Histórico dirigido por dupla e casos de reencontro tardio. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Promessa cumprida uma vez.
- Retratação ouvida por uma parte.
- Testemunha reacende conflito.

## Critérios de aceite

- [ ] Perdão e confiança variam por evidências distintas.
- [ ] Aceite respeita percepção e uma quitação não produz nova recompensa.

## Bloqueios e retomada

- **Sinal de bloqueio** — Conhecimento coletivo instantâneo ou perdão obrigatório.
- **Retomada** — Separar as versões e repetir a cena com testemunha ausente. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
