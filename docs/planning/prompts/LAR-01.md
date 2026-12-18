# LAR-01 — Criar pessoas, domicílios e locais funcionais

Execute apenas LAR-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — TEM-05
- **Branch** — `feat/lar-01-seed-residents-and-households`
- **Título do PR** — `feat(engine): seed residents and households`

## Objetivo

Criar pessoas, domicílios e locais funcionais. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R01, R10 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inicialize parentes, casas, oficina e praça com vínculos explicitamente declarados. Distinga estar presente, residir, ser proprietário e poder entrar. Use IDs estáveis para conhecidos ausentes.

Declare no local a capacidade simultânea, o que pode ser oferecido, quem conhece a oferta e quando a ocupação termina. Um lugar vazio pode continuar inacessível.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Esquema de fundação da vila e duas famílias reproduzíveis. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Morador sem imóvel próprio.
- Casa desocupada.
- Referência a habitante inexistente.

## Critérios de aceite

- [ ] Uma pessoa mantém sua identidade ao trocar de endereço.
- [ ] Toda residência e vínculo inicial passa por verificação de existência e capacidade.

## Bloqueios e retomada

- **Sinal de bloqueio** — Ciclo familiar impossível ou confusão entre posse e residência.
- **Retomada** — Recusar o cenário indicando o vínculo. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
