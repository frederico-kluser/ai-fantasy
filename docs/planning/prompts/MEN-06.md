# MEN-06 — Montar e revisar planos por ações conhecidas

Execute apenas MEN-06 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P05 · Cognição, deliberação e relações
- **Dependências diretas** — MEN-04
- **Branch** — `feat/men-06-compose-and-revise-feasible-plans`
- **Título do PR** — `feat(mind): compose and revise feasible plans`

## Objetivo

Montar e revisar planos por ações conhecidas. Seguir um raciocínio falível até a decisão, o ato de conversa e suas consequências.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{decision,turns,acts,character}/, docs/architecture/simulation-model.md §§8–13. Leia docs/planning/research-findings.md e as seções R08 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Encadeie meios conhecidos, pré-condições, custo e prazo. Reavalie após notícia ou falha. Permita desistir e escolher um objetivo diferente sem conhecer o mapa global de possibilidades.

Compare escolha imediata e plano de dois passos. Um trabalho rende 3. Uma aula custa 2 e permite uma encomenda de 10 com chance percebida de 60%. A expectativa é 4. Use um limite conjunto de nós para imaginação e inferência sobre terceiros. Ao esgotá-lo, escolha uma ação local viável.

Não atribua a um personagem acesso às pontuações internas ou aos planos não observados de outra pessoa.

## Entregáveis

Planejador limitado e explicação do último plano abandonado. Área prevista — packages/engine/src/ e eval/village/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Aprendiz busca emprego.
- Credor nega recurso necessário.
- Duas metas pedem o mesmo bem.
- Ocultar o fechamento da oficina, tentar ler a memória de outro e esgotar o orçamento de busca antes da encomenda.

## Critérios de aceite

- [ ] Nenhum passo executa sem revalidar o mundo real.
- [ ] Plano interrompido libera reservas e conserva a experiência da falha.
- [ ] Enquanto a notícia não chega, a avaliação privada independe do fechamento real. Respeitam-se o limite de nós e a liberação das reservas, sem sorteios do mundo na projeção.

## Bloqueios e retomada

- **Sinal de bloqueio** — Explosão de opções ou estratégia desconhecida.
- **Retomada** — Limitar busca e conferir repertório aprendido. Repita o caso afetado e anexe a evidência.

## Cuidados

Os futuros imaginados são privados e descartáveis. Não consomem os sorteios que resolvem acontecimentos reais.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
