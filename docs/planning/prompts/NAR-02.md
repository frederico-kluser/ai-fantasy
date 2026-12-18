# NAR-02 — Classificar fenômenos com o Decision 2

Execute apenas NAR-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P09 · Interpretação e narrativa sob demanda
- **Dependências diretas** — NAR-01
- **Branch** — `feat/nar-02-classify-social-patterns-for-presentation-only`
- **Título do PR** — `feat(ai): classify social patterns for presentation only`

## Objetivo

Classificar fenômenos com o Decision 2. Contar o mesmo mundo de perspectivas diferentes sem conceder nenhuma autoridade de simulação aos modelos.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/architecture/ai-integration.md, packages/ai/src/{ports.ts,staging/}, apps/server/src/config.ts. Leia docs/planning/research-findings.md e as seções R15 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Prepare perguntas fechadas sobre sucessão, legitimidade, trabalho, rito e relações. Valide rótulo, distribuição e insuficiência de evidência. Mantenha papéis genéricos no código e identificadores de modelo na configuração.

Prefira descrever sucessão, veto, revogação e tributo antes de sugerir rótulos como monarquia. Compare regra local e classificação sob demanda. Valide o esquema da porta efetivamente usada com gravações. Distingua chance de resposta afirmativa, opção vencedora e concentração de escore.

Não altere comportamento, relógio ou memória de um NPC para corrigir uma narração.

## Entregáveis

Classificador systemOne no servidor, rubrica e exemplos de classes concorrentes. Área prevista — packages/ai/, apps/server/, apps/web/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Conselho limita herança.
- Regime desconhecido.
- Resposta incompleta ou com probabilidade inválida.
- Ler confiança de 0,92 na resposta negativa como 92% de chance de ocorrência, omitir uma recusa parcial ou inventar uma classe.

## Critérios de aceite

- [ ] O classificador devolve rótulo justificado por referências ou abstenção.
- [ ] Nenhum resultado altera direitos, atos, sorteios ou parâmetros culturais.
- [ ] Para p afirmativo de 0,08 a leitura negativa continua explícita. Recusas e ambiguidades permitem abstenção sem fato novo nem chamada durante o avanço.

## Bloqueios e retomada

- **Sinal de bloqueio** — Classe vira causa ou a confiança é usada como probabilidade histórica.
- **Retomada** — Rejeitar a escrita e isolar o adaptador. Repita o caso afetado e anexe a evidência.

## Cuidados

Decision 2 classifica fatos já consolidados para apresentação. A LLM encena. Use falsos ou gravações, com qualquer ensaio pago separado e autorizado.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
