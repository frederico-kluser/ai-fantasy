# ENT-01 — Ensaiar migração, cópia e recuperação de campanhas

Execute apenas ENT-01 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ARQ-04, OBSERV-01
- **Branch** — `test/ent-01-rehearse-campaign-backup-and-recovery`
- **Título do PR** — `test(storage): rehearse campaign backup and recovery`

## Objetivo

Ensaiar migração, cópia e recuperação de campanhas. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R05, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Implemente cópia local verificável, inspeção prévia, restauração em destino novo, migrações versionadas e compatibilidade entre campanha de conversa e vila. Preserve o original e documente limites de cada leitor.

Migre em cópia e simule interrupção antes da troca de manifesto. Mantenha legíveis a versão anterior e a última revisão confirmada.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Procedimento, exemplos legados e recuperação ensaiada em pasta isolada. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Mídia incompleta.
- Espaço insuficiente.
- Campanha antiga com dependência ausente.

## Critérios de aceite

- [ ] Leitor recusa restauração incompleta sem tocar no original.
- [ ] História restaurada, versões e próximo sorteio coincidem com a referência.

## Bloqueios e retomada

- **Sinal de bloqueio** — Restaurar exige apagar a única cópia ou mudar regras sem aviso.
- **Retomada** — Impedir a operação e validar cópia independente. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
