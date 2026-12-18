# BASE-02 — Preservar a referência das conversas

Execute apenas BASE-02 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P00 · Contrato e linha de base
- **Dependências diretas** — BASE-01
- **Branch** — `test/base-02-preserve-conversation-replay-fixtures`
- **Título do PR** — `test(legacy): preserve conversation replay fixtures`

## Objetivo

Preservar a referência das conversas. Distinguir o simulador que já existe da vila e tornar a comparação reproduzível.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/planning/decisions.md, docs/architecture/adr/0033-village-and-world.md, docs/evaluation/2026-12-17-composed-social-cohorts.md. Leia docs/planning/research-findings.md e as seções R04, R07 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Inventarie formatos, versões, hashes e sementes do acervo. Separe os controles determinísticos das métricas exploratórias e escolha casos de retratação, promessa e atuação manual.

Congele por versão os comandos tipados da gravação, as cópias privadas, os oito fluxos e os recibos do leitor anterior. Diferencie tolerância entre versões de reprodução dentro da mesma versão. Guarde a distinção entre passo e intervalo de cinco segundos.

Preserve o escopo das campanhas publicadas e limite a mudança ao contrato e aos controles da referência.

## Entregáveis

Manifesto em eval/legacy/ e roteiro de conferência da revisão histórica. Área prevista — docs/architecture/, docs/engineering/, scripts/ e eval/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Repetir uma sessão gravada.
- Abrir registro de outra versão.
- Conferir segredo ouvido por partes.
- Trocar o sorteador da sessão antiga e tentar reabrir a mesma gravação com versão desconhecida.

## Critérios de aceite

- [ ] Mesma versão reproduz todos os casos catalogados sem rede.
- [ ] Versão incompatível produz diagnóstico sem sobrescrever o original.
- [ ] Cada leitor suportado repete exatamente seus recibos. O outro recusa a versão antes de alterar o arquivo.

## Bloqueios e retomada

- **Sinal de bloqueio** — Falta de proveniência ou divergência de hash.
- **Retomada** — Identificar a primeira entrada divergente e conservar a referência. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve os artefatos da rodada anterior e mantenha a rubrica humana pendente onde faltar avaliação.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
