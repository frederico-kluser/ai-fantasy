# LAR-05 — Separar propriedade, uso, posse e moradia

Execute apenas LAR-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P02 · Dois domicílios e um mês
- **Dependências diretas** — LAR-02, LAR-04
- **Branch** — `feat/lar-05-model-independent-housing-rights`
- **Título do PR** — `feat(engine): model independent housing rights`

## Objetivo

Separar propriedade, uso, posse e moradia. Entregar uma história auditável de trabalho, lazer, dívida e moradia, ainda sem narrador.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, packages/engine/src/{generation,character,continuity,space}/, docs/architecture/presets.md. Leia docs/planning/research-findings.md e as seções R10, R14 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Dê a uma casa proprietário, ocupantes, direitos vigentes, custos e capacidade. Permita convite, coabitação, mudança, saída voluntária e expulsão segundo regras locais explícitas.

Represente cada direito por titular, escopo, vigência, autorização de transferência e causa de encerramento. A venda do título pode conservar uma cláusula de uso ou ocupação. Separe a data de efeito da data em que alguém soube dela.

Adie o mercado completo e a sucessão patrimonial. Use apenas o caso doméstico necessário à tarefa.

## Entregáveis

Registro de direitos por período e transições de ocupação. Área prevista — packages/engine/src/ e eval/ para casos reproduzíveis. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Vender casa ocupada.
- Expulsão solicitada sem poder para isso.
- Mudança com dependentes.
- Vender o título enquanto vigora um direito de uso e tentar revogá-lo na transferência sem causa contratual.

## Critérios de aceite

- [ ] Transferência preserva os direitos ainda válidos.
- [ ] Quem perde moradia continua existindo com situação e alternativas observáveis.
- [ ] Existe um titular exclusivo no caso simples e todos os demais direitos vigentes persistem até a causa válida de encerramento.

## Bloqueios e retomada

- **Sinal de bloqueio** — Transferência apaga um morador ou cria titularidade conflitante.
- **Retomada** — Bloquear o ato e mostrar a cadeia de direitos. Repita o caso afetado e anexe a evidência.

## Cuidados

Local indica presença, acesso e privacidade. Rotas físicas e mapa contínuo ficam fora do contrato da vila.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
