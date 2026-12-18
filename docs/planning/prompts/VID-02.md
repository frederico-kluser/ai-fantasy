# VID-02 — Integrar sono, alimentação, água e higiene

Execute apenas VID-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P03 · Corpo, gerações e ciclo de vida
- **Dependências diretas** — VID-01, LAR-06
- **Branch** — `feat/vid-02-couple-basic-needs-to-household-resources`
- **Título do PR** — `feat(life): couple basic needs to household resources`

## Objetivo

Integrar sono, alimentação, água e higiene. Tornar a idade uma causa e verificar a continuidade dos lares quando nascem e morrem pessoas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{character,presets,continuity}/, docs/architecture/simulation-model.md §5. Leia docs/planning/research-findings.md e as seções R04, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Conecte rotinas a recursos consumidos, recuperação e primeiro limiar de urgência. Compare um período contínuo com o mesmo tempo em pequenas partes. Preserve a precisão inteira.

Programe o primeiro cruzamento de limiar válido. Uma pausa no calendário não recupera automaticamente sono, água ou energia.

Separe os estados funcionais do corpo de parâmetros clínicos e da simulação de órgãos.

## Entregáveis

Regras por intervalo com inventário e calendário de interrupções. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Dormir durante uma cobrança.
- Racionar última refeição.
- Acordar antes de um compromisso.

## Critérios de aceite

- [ ] Comer altera estoque e necessidade uma única vez.
- [ ] Urgência interrompe a atividade no mesmo instante em avanços equivalentes.

## Bloqueios e retomada

- **Sinal de bloqueio** — Recuperação gratuita ou diferença por arredondamento.
- **Retomada** — Carregar o resto inteiro entre intervalos. Repita o caso afetado e anexe a evidência.

## Cuidados

As taxas são hipóteses de simulação documentadas por cenário. Registre a origem de cada parâmetro e suas limitações.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
