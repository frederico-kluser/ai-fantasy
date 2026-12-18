# ENT-05 — Preparar distribuição local e contratos de evolução

Execute apenas ENT-05 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P17 · Qualidade, distribuição e manutenção
- **Dependências diretas** — ENT-04, ENT-03
- **Branch** — `build/ent-05-prepare-a-reproducible-local-distribution`
- **Título do PR** — `build(product): prepare a reproducible local distribution`

## Objetivo

Preparar distribuição local e contratos de evolução. Fechar o produto completo com evidência reproduzível, limites conhecidos e recuperação de campanhas.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/{testing-strategy,code-quality,evaluation}.md, docs/architecture/adr/0019-licenses-in-the-typescript-project.md, SECURITY.md. Leia docs/planning/research-findings.md e as seções R16 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Prepare instalação limpa, guia de atualização, manifesto de dependências, licenças de dados, perfis opcionais e configurações sem segredos. Descreva versões incompatíveis, migração, suporte e retorno. Separe o pacote de exemplos do acervo privado.

Identifique no manifesto versões do motor, API, regras, perfis e codec. A distribuição local precisa abrir sem chave nem descarga implícita de modelos.

Não envie o candidato a terceiros nem o publique como efeito da verificação.

## Entregáveis

Pacote candidato local, instruções para jogo, autoria e pesquisa, inventário e ensaio de retorno. Área prevista — docs/, apps/, packages/ e scripts/ conforme a tarefa. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Escreva primeiro o teste que falha para o comportamento principal e as invariantes. Registre os demais cenários no backlog conforme D-32.

- Instalação sem chave.
- Pacote sem pesos externos.
- Voltar à versão anterior com arquivo preservado.

## Critérios de aceite

- [ ] Candidato instala, executa exemplo e recupera campanha com os requisitos publicados.
- [ ] Licenças, versões calculadas e inventário permitem auditar cada componente.

## Bloqueios e retomada

- **Sinal de bloqueio** — Item sem licença, dado pessoal ou dependência implícita.
- **Retomada** — Excluir da distribuição e recompor o candidato. Repita o caso afetado e anexe a evidência.

## Cuidados

Preparar um lançamento não autoriza publicar, alterar repositórios remotos, contratar serviços ou distribuir modelos e históricos privados.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
