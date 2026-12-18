# MEN-03 — Imaginar futuros com conhecimento incompleto

Execute apenas MEN-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-01, MEN-02
- **Branch** — `feat/men-03-project-subjective-action-outcomes`
- **Título do PR** — `feat(mind): project subjective action outcomes`

## Objetivo

Imaginar futuros com conhecimento incompleto. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Simule encadeamentos curtos de ações possíveis e respostas esperadas. Limite alternativas, profundidade e custo por importância e condição da pessoa. Inclua espera como opção explícita.

Compare projeções feitas com o mesmo conhecimento em dois mundos que só diferem por um segredo alheio. Só uma pista recebida justifica a divergência de avaliação.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Projeções hipotéticas isoladas do estado e do gerador de fatos. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Emprego que o morador acredita estar aberto.
- Plano interrompido por risco.
- Aumentar diagnóstico sem mudar opções.

## Critérios de aceite

- [ ] A projeção não reserva recursos nem altera o mundo.
- [ ] Erros de expectativa aparecem quando uma informação nova desmente o plano.

## Bloqueios e retomada

- **Sinal de bloqueio** — Projeção usa resultado futuro real.
- **Retomada** — Isolar as entradas e registrar de onde veio cada expectativa. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
