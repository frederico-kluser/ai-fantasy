# PSI-02 — Revisar crenças, rumores e correções

Execute apenas PSI-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-01
- **Branch** — `feat/psi-02-revise-claims-by-independent-evidence`
- **Título do PR** — `feat(mind): revise claims by independent evidence`

## Objetivo

Revisar crenças, rumores e correções. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R07, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Estenda a revisão por fonte a eventos da vila, distinguindo mentira, equívoco, observação e rumor. Propague a origem de um relato sem expor identidades desconhecidas ao ouvinte.

Agrupe relatos por origem reconhecível. Quando a independência for incerta, trate ecos anônimos compatíveis como um bloco de evidência incerta. Registre a origem real no diagnóstico e apenas pistas acessíveis na cópia pessoal. Reavalie a retratação de E1 por destinatário.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Regras de concorrência de versões e rastros privados de confiança. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Notícia volta à origem.
- Só um irmão recebe a correção.
- Duas fontes de força equivalente.
- Fazer circular dez versões do mesmo relato e entregar a correção só a B.

## Critérios de aceite

- [ ] Eco não multiplica evidência independente.
- [ ] Correção afeta apenas quem teve acesso e o empate preserva dúvida.
- [ ] Permanece uma raiz independente. Só B revê sua cópia até a próxima comunicação autorizada. A correção não altera o ocorrido.

## Bloqueios e retomada

- **Sinal de bloqueio** — Verdade global decide crença privada.
- **Retomada** — Repetir a cena trocando apenas o autor escondido. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
