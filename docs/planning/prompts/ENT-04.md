# ENT-04 — Medir uma campanha completa e sua recuperação

Execute apenas ENT-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — MUN-05, ENT-02
- **Branch** — `perf/ent-04-profile-full-campaigns-and-restoration`
- **Título do PR** — `perf(product): profile full campaigns and restoration`

## Objetivo

Medir uma campanha completa e sua recuperação. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R14, R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Repita os perfis de 100 e 300 habitantes e o maior domínio regional validado com alternância de foco. Injete interrupção, retome um ramo e repita com diagnóstico e narrativa falsa. Verifique escalada de custo por década.

Inclua no custo a criação, os intervalos fora de foco, a certificação, as tentativas frustradas e a volta fria. Informe CPU, tempo de parede, memória e disco em unidades próprias.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Ficha de capacidade suportada, tempo de retomada e comparação com orçamento congelado. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Arquivo extenso.
- Troca de foco repetida.
- Armazenamento perto do limite.

## Critérios de aceite

- [ ] Cada domínio divulgado tem medição replicada de custo e recuperação.
- [ ] Mesmo estado reaparece sem saltos temporais e o custo da apresentação é discriminado.

## Bloqueios e retomada

- **Sinal de bloqueio** — Pressão de recursos excede o limite ou gravação não fecha.
- **Retomada** — Reduzir domínio declarado ou corrigir gargalo e repetir. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
