# PSI-08 — Permitir reflexão espontânea e ruminação

Execute apenas PSI-08 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P04 · Percepção, emoção e desejos
- **Dependências diretas** — PSI-02, PSI-03
- **Branch** — `feat/psi-08-schedule-spontaneous-reflection`
- **Título do PR** — `feat(mind): schedule spontaneous reflection`

## Objetivo

Permitir reflexão espontânea e ruminação. Dar a cada pessoa uma versão própria da história e objetivos que possam durar décadas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{memory,signals,acts,personality,character}/, docs/architecture/dialogue-acts.md. Leia docs/planning/research-findings.md e as seções R06, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Agende lembranças por saliência, pendência, estresse e intervalo. Dê à reflexão custo e possibilidade de terminar sem mudança. Separe recordar uma hipótese e receber nova evidência.

Compare reflexão escolhida e lembrança espontânea. Uma pendência repetida sem novidade pode perder saliência. Guarde a próxima oportunidade mesmo ao avançar em lote.

Reserve decisões de planejamento e previsão para os consumidores deste estado.

## Entregáveis

Eventos internos privados com próxima oportunidade e freio de repetição. Área prevista — packages/engine/src/ e documentação do estado individual. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Arrependimento durante trabalho.
- Lembrança sem testemunha.
- Ruminar dez vezes o mesmo boato.

## Critérios de aceite

- [ ] O pensamento não se torna fala automática nem multiplica fontes.
- [ ] Toda sequência interna respeita o limite temporal e continua reproduzível.

## Bloqueios e retomada

- **Sinal de bloqueio** — Reflexão autoalimentada paralisa o dia.
- **Retomada** — Limitar encadeamento e reagendar sem apagar a causa. Repita o caso afetado e anexe a evidência.

## Cuidados

Nenhuma regra de decisão pode consultar informação privada de outro morador sem uma cadeia de percepção ou relato.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
