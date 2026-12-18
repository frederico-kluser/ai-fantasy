# DIL-01 — Resolver o significado de uma conversa sem palavras

Execute apenas DIL-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-01, MEN-02, LAR-03
- **Branch** — `feat/dil-01-record-structured-social-exchanges`
- **Título do PR** — `feat(dialogue): record structured social exchanges`

## Objetivo

Resolver o significado de uma conversa sem palavras. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Represente pedido, quantidade, prazo, destinatário, intenção, omissão e versões percebidas. Separe promessa, mero relato e transferência efetivada. Preserve a possibilidade de silêncio.

Vincule intenção, conteúdo, omissão, emissão, recepção e interpretação por identificadores distintos. Um observador que viu a assinatura pode desconhecer o acordo.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Esquema semântico e conversor dos atos existentes para encontros da vila. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Empréstimo de 100 por dez dias.
- Silêncio diante de cobrança.
- Montante ouvido parcialmente.

## Critérios de aceite

- [ ] Narrador ausente não impede o entendimento das partes.
- [ ] Nenhum ouvinte parcial recebe detalhes e um pedido sozinho não altera saldo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Falta um dado que só surgiria no texto.
- **Retomada** — Acrescentá-lo ao evento e revisar a projeção permitida. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
