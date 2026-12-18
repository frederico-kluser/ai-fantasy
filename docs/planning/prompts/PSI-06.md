# PSI-06 — Transformar necessidades em desejos de moradia e posses

Execute apenas PSI-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-05, LAR-06
- **Branch** — `feat/psi-06-derive-durable-housing-and-ownership-goals`
- **Título do PR** — `feat(mind): derive durable housing and ownership goals`

## Objetivo

Transformar necessidades em desejos de moradia e posses. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Modele abrigo, privacidade, estabilidade, autonomia, prestígio e comparação com conhecidos. Permita desejar comprar, alugar, dividir ou abandonar uma casa. Separe preferência duradoura da carência atual.

Uma casa alugada já pode prover abrigo. Avalie privacidade, autonomia, segurança de permanência e apego separadamente antes de atribuir vantagem à compra.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Catálogo de motivos, metas materiais e condições de satisfação ou desistência. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Casa segura com medo de despejo.
- Vizinho rico desconhecido.
- Família com moradia mas sem privacidade.

## Critérios de aceite

- [ ] O mesmo abrigo admite prioridades diferentes com histórias distintas.
- [ ] Cada aspiração tem origem, custo e evidência de satisfação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Patrimônio global do bairro alimenta desejo sem pista.
- **Retomada** — Restringir referências ao círculo percebido. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
