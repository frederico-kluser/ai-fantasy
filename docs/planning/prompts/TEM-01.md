# TEM-01 — Criar identidade persistente e calendário civil

Execute apenas TEM-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P01 · Tempo, identidade e arquivo da vila
- **Dependências diretas** — BASE-05
- **Branch** — `feat/tem-01-add-stable-village-identities-and-dates`
- **Título do PR** — `feat(engine): add stable village identities and dates`

## Objetivo

Criar identidade persistente e calendário civil. Fazer duas histórias simultâneas caberem na mesma campanha, com pausas e retomadas exatas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{domain,rng,session,scene}/, docs/architecture/simulation-model.md §§14–18. Leia docs/planning/research-findings.md e as seções R04, R09 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Dê IDs estáveis a pessoas, domicílios, lugares e fatos. Converta datas em instantes inteiros com calendário declarado. Separe idade cronológica de rótulo de apresentação.

Use segundos inteiros a partir de uma época da campanha. Converta para datas por versão do calendário civil. Associe cada aniversário ao nascimento original e cada vencimento à regra vigente na contratação. Fixe o tratamento de uma data suprimida.

Deixe de fora a apresentação do navegador e as mecânicas econômicas que consomem esses contratos.

## Entregáveis

Tipos, esquemas e conversores de tempo com casos de referência para 50 anos. Área prevista — packages/engine/src/ e apps/server/src/ para a gravação. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Virada de ano.
- Aniversário na fronteira do dia.
- Dois homônimos em famílias diferentes.
- Reformar o calendário no dia de aniversário e retomar imediatamente antes e depois.

## Critérios de aceite

- [ ] Conversão de ida e volta preserva a data em todo o horizonte.
- [ ] IDs nunca são reaproveitados e instantes inválidos retornam erro tipado.
- [ ] A identidade permanece, cada aniversário e prazo é processado uma vez e a conversão não reescreve fatos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Estouro da representação numérica ou data ambígua.
- **Retomada** — Restringir a representação e repetir os casos de fronteira. Repita o caso afetado e anexe a evidência.

## Cuidados

O núcleo só calcula com inteiros e dados validados. A leitura de arquivos pertence ao servidor.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
