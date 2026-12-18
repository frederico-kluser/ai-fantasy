# LAR-03 — Conectar o motor de conversas ao calendário

Execute apenas LAR-03 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-02, ARQ-01
- **Branch** — `refactor/lar-03-embed-local-scenes-in-village-time`
- **Título do PR** — `refactor(engine): embed local scenes in village time`

## Objetivo

Conectar o motor de conversas ao calendário. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R04, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Adapte o elenco pequeno a uma reunião local. Isole premissas da grade. Converta atos, silêncios e saídas em fatos temporais, preservando vínculos de quem não participou. Intercale eventos externos durante falas longas.

Salve o ato decidido, ouvintes da emissão, intervalos pendentes e próximo instante. Sem choque, compare ao passo da cena antiga. Para uma fala de 15 segundos interrompida aos 7, preserve a semântica já emitida, o passo de 5 e o resto corporal de 2. Cancele os passos futuros do ato interrompido.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Adaptador puro de encontro e contrato de projeção de participantes. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Terceiro entra após sussurro.
- Interromper conversa por urgência.
- Nove pessoas em um local.
- Entrar na sala no segundo 6 e disparar uma urgência no 7 com cobrança simultânea.

## Critérios de aceite

- [ ] Nenhum ausente vira ouvinte por pertencer à vila.
- [ ] Limites de elenco têm política visível de grupos e atenção sem descartar moradores.
- [ ] Nenhum ouvinte retroativo. Cada segundo e cada efeito pertence a uma única execução. O prazo externo continua valendo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Uma cena paralisa toda a vila ou duplica duração.
- **Retomada** — Separar duração local da conclusão global. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
