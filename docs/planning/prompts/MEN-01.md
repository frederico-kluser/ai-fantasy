# MEN-01 — Limitar o raciocínio sobre a mente alheia

Execute apenas MEN-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — PSI-02, PSI-04
- **Branch** — `feat/men-01-bound-nested-beliefs-about-others`
- **Título do PR** — `feat(mind): bound nested beliefs about others`

## Objetivo

Limitar o raciocínio sobre a mente alheia. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R07, R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente hipóteses sobre crenças alheias com profundidade e confiança variáveis. Separe perspicácia, inteligência e autoconfiança. Defina limite de nós, descarte e incerteza ao atingir o limite.

Compartilhe o orçamento de inferência entre estimar crenças alheias e imaginar planos. No limite, volte ao que a pessoa observou e registre a incerteza.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Representação de crenças atribuídas e diagnóstico de custo. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Blefe percebido.
- Dois mentirosos desconfiados.
- Troca de segredo invisível ao observador.

## Critérios de aceite

- [ ] Mudança privada de terceiro deixa hipóteses iguais até a primeira pista.
- [ ] Recursão termina dentro do orçamento declarado inclusive em ciclos.

## Bloqueios e retomada

- **Sinal de bloqueio** — Profundidade aumenta acesso à verdade.
- **Retomada** — Remover leitura privilegiada e repetir o caso espelho. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
