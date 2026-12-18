# ENT-02 — Revisar privacidade e limites das integrações

Execute apenas ENT-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ENT-01, NAR-06, USO-01
- **Branch** — `test/ent-02-verify-local-data-and-narrative-isolation`
- **Título do PR** — `test(security): verify local data and narrative isolation`

## Objetivo

Revisar privacidade e limites das integrações. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Liste dados locais, saídas autorizadas e superfícies de importação. Valide Host, Origin, esquemas, limites de tamanho e remoção de informações sensíveis dos registros. Inspecione o conteúdo enviado ao provedor apenas com uma porta falsa controlada.

Confirme autorização de leitura a cada consulta e acesso ao cache. Verifique exportações, origem local e diagnósticos para que o texto nunca revele dado privado de outro recorte.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Matriz de fluxos, controles de acesso, revisão de registro e instruções para operar sem IA. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Origem não autorizada.
- Arquivo malformado.
- Relato contendo detalhes privados.

## Critérios de aceite

- [ ] Chave e entradas privadas não atravessam fronteiras indevidas.
- [ ] Modo local não realiza consulta externa e todo erro tem ação de recuperação.

## Bloqueios e retomada

- **Sinal de bloqueio** — Segredo exposto ou dados saem sem opção explícita.
- **Retomada** — Desativar caminho afetado e auditar os campos. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
