# MEN-04 — Ponderar ganho, risco, coragem e estresse

Execute apenas MEN-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-03
- **Branch** — `feat/men-04-balance-perceived-risk-and-personal-stakes`
- **Título do PR** — `feat(mind): balance perceived risk and personal stakes`

## Objetivo

Ponderar ganho, risco, coragem e estresse. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Estime probabilidades percebidas com inteligência e experiência. Pondere efeitos sobre pessoas e bens valorizados. Modele tolerância, coragem, pressão, paralisia e impulsividade separadamente. Registre pesos e sorteio.

Use como controle o ganho esperado incluindo inação. Compare tolerância ao risco e aversão assimétrica em variantes separadas para evitar penalizar a mesma perda duas vezes.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Regra de utilidade em inteiros e painel de alternativas elegíveis no diagnóstico. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Missão arriscada para sustentar filhos.
- Inação com perda provável.
- Maior confiança sem nova informação.

## Critérios de aceite

- [ ] É possível localizar a diferença entre estimativa e tolerância.
- [ ] Extremos de estresse não tornam ação impossível admissível e todos os pesos ficam válidos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Peso transborda ou o valor de um filho é contado duas vezes.
- **Retomada** — Decompor parcelas e revisar normalização. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
