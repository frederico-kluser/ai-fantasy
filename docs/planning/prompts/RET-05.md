# RET-05 — Reexecutar e consolidar o retorno de forma atômica

Execute apenas RET-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P13 · Volta ao foco e reconstrução completa
- **Dependências diretas** — RET-04
- **Branch** — `feat/ret-05-certify-reconstructed-timelines-before-commit`
- **Título do PR** — `feat(return): certify reconstructed timelines before commit`

## Objetivo

Reexecutar e consolidar o retorno de forma atômica. Distinguir uma história admissível de uma história provável e recuperar o cotidiano sem contrariar o que já foi observado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{continuity,session}/, docs/planning/village-vision.md, docs/architecture/adr/0033-village-and-world.md. Leia docs/planning/research-findings.md e as seções R05, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Reaplique a sequência candidata com entradas condicionadas registradas e verificações das regras originais. Confira estados intermediários, totais, direitos e fatos fixados. Limite a busca e guarde rastros de conflito.

Classifique os resultados em candidato verificado, inviabilidade provada, orçamento esgotado e erro de versão ou integridade. Reexecute escolhas confirmadas em cópia sem IA. Publique em uma única revisão as cidades envolvidas, seus recibos, agenda e próxima chave.

Não preencha uma lacuna com prosa ou com um ajuste direto no último estado.

## Entregáveis

Validador cronológico, arquivo aceito e protocolo de falha recuperável. Área prevista — eval/reconstruction/oracle/ para RET-00 e packages/engine/src/ e eval/scales/return/ para a integração posterior. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Queda a um evento do fim.
- Mesmos saldos com ato proibido.
- Candidato válido só após subdividir.
- Forçar expiração após um candidato parcial, trocar versão e interromper entre gravação e confirmação.

## Critérios de aceite

- [ ] Uma única versão aceita torna-se história e permite reprodução exata.
- [ ] Exceder orçamento não publica versão parcial nem muda fatos conhecidos.
- [ ] Expiração retorna inconclusivo. A raiz anterior permanece acessível a cada falha. Uma confirmação bem-sucedida reproduz exatamente a mesma continuação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Sem candidato certificado.
- **Retomada** — Informar restrições, preservar a saída e oferecer recomposição a partir do menor trecho livre. Repita o caso afetado e anexe a evidência.

## Cuidados

O passado observado é imutável. Conserve o trecho anterior até o novo histórico inteiro passar pelas verificações e ser consolidado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
