# CUL-01 — Transmitir e contestar costumes

## Retomada do protótipo arquivado

**O que já foi feito.** Há regras de transmissão de costumes, testes e um ensaio com 242 situações. O [#158](https://github.com/frederico-kluser/ai-fantasy/pull/158) foi encerrado sem integrar a implementação. A [cópia recuperada](<../legacy/cul-01.patch>) e a [base para reprodução](<../legacy/README.md>) preservam o trabalho de dezembro.

**O que falta.** Separar o efeito da presença e o da aprovação. Repetir os cenários no motor nativo e demonstrar que mudar de grupo preserva os fatos passados. O próximo uso está em [ORG-01](<ORG-01.md>). As instruções abaixo documentam a tarefa histórica.

Execute apenas CUL-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P07 · Cultura, instituições e mudança tecnológica
- **Dependências diretas** — MEN-07, DIL-02
- **Branch** — `feat/cul-01-transmit-norms-through-observed-conduct`
- **Título do PR** — `feat(society): transmit norms through observed conduct`

## Objetivo

Transmitir e contestar costumes. Observar novas formas de poder e cooperação a partir dos direitos e das ações dos habitantes.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/village.md, docs/architecture/dialogue-acts.md, docs/planning/village-vision.md. Leia docs/planning/research-findings.md e as seções R08, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Ligue práticas a grupos, cuidadores e exemplos observados. Modele adesão privada, conformidade pública, prestígio, medo de sanção e dissenso. Permita grupos com normas conflitantes.

Distinga aprovação íntima, sanção percebida, prestígio observado e conduta pública. A adesão visível pode cessar quando a sanção desaparece.

Não force adoção de costumes, queda de governo ou aumento de bem-estar para tornar o exemplo interessante.

## Entregáveis

Repertório de normas com origem, alcance e adoção individual. Área prevista — packages/engine/src/ e eval/village/society/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Jovem imita mestre.
- Morador cumpre costume por medo.
- Grupo isolado mantém outra prática.

## Critérios de aceite

- [ ] Mudança de grupo não reescreve o passado.
- [ ] Cada adoção identifica influência, coerção ou aprendizado próprio.

## Bloqueios e retomada

- **Sinal de bloqueio** — Etiqueta cultural determina todas as escolhas.
- **Retomada** — Remover o atalho e medir a variação individual. Repita o caso afetado e anexe a evidência.

## Cuidados

O nome dado a uma instituição pelo narrador nunca é condição para o motor aplicar uma regra.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
