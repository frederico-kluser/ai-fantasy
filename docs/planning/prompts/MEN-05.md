# MEN-05 — Permitir ruptura excepcional de princípios

Execute apenas MEN-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-04
- **Branch** — `feat/men-05-track-costly-moral-transgressions`
- **Título do PR** — `feat(mind): track costly moral transgressions`

## Objetivo

Permitir ruptura excepcional de princípios. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Distinga convicção moral de impossibilidade física. Modele resistência, conflito, exceção, culpa e reparação. Compare necessidade extrema e recompensa comum mantendo oportunidades equivalentes.

No caso sintético, vantagem de 25 e convicção de 80 dão diferença −55. Proteger alguém de perda 90 muda para +35. Convicção 130 reduz para −15. Compare antes do sorteio.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Estado de convicção e rastros de conflito e arrependimento. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Oferta para trair amigo.
- Ameaça a dependente.
- Reparação rejeitada.

## Critérios de aceite

- [ ] A ruptura exige fatores identificáveis e pode não ocorrer.
- [ ] Culpa e consequências duradouras acompanham quem agiu segundo o que percebeu.

## Bloqueios e retomada

- **Sinal de bloqueio** — Um incentivo trivial supera sempre um princípio profundo.
- **Retomada** — Apresentar curva e reavaliar pesos antes da integração. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
