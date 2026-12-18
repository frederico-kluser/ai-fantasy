# PAI-04 — Verificar mudança institucional sob pressão material

Execute apenas PAI-04 no AI Fantasy quando o maintainer pedir a tarefa. Confira as dependências integradas na main e trabalhe em branch própria.

- **Etapa** — P14 · Países, poder e conflitos históricos
- **Dependências diretas** — PAI-02, PAI-03, TEC-02
- **Branch** — `test/pai-04-compare-institutional-transitions-across-societies`
- **Título do PR** — `test(history): compare institutional transitions across societies`

## Objetivo

Verificar mudança institucional sob pressão material. Explicar efeitos políticos, econômicos e humanos em várias localidades sem escrever um enredo predeterminado.

## Leia antes

Use CoALA com o ID e confira as fontes. Leia AGENTS.md, docs/planning/prompts/README.md, docs/product.md, o contrato de execução do ROADMAP.md, docs/engineering/historical-validation.md, docs/planning/village-vision.md, docs/architecture/village.md. Leia docs/planning/research-findings.md e as seções R11, R12 de docs/studies/AI-Fantasy-Pesquisa.md. Consulte os contratos e as evidências das dependências.

## Escopo

Varie acesso à tecnologia, concentração de terra, coerção, legitimidade e choques separadamente. Observe sucessão, cooperação, resistência, desigualdade e queda de instituições com os rótulos narrativos desligados.

Congele primeiro as regras de autoridade, coerção, emancipação e conflito. Abra então a reserva nacional separada em HIS-02. Contraste territórios e trajetórias de pessoas afetadas, mantendo diferenças de registro e subnotificação.

O escopo é histórico, social e agregado. Não introduza um sistema de combate tático.

## Entregáveis

Séries pareadas e estudo de mecanismos alternativos com efeitos por grupo. Área prevista — packages/engine/src/ e eval/history/. Documente no PR as decisões locais e a evidência de cada critério.

## Lista de testes

Fixe as entradas, o controle e a métrica antes da coleta. Preserve sementes e versões.

- Tecnologia sob controle exclusivo.
- Autoridade perde apoio sem cair.
- Mesmo choque sob direitos distintos.
- Usar ajuste municipal para certificar guerra, tomar obediência por consentimento ou confundir emancipação formal com exercício de direitos.

## Critérios de aceite

- [ ] Relatório separa condições iniciais e desfechos emergentes.
- [ ] Conclusões registram resultados negativos e sobrevivência de formas políticas diferentes.
- [ ] Cada hipótese rival informa universo, cobertura, desfecho, incerteza por grupo e limite de transferência. A reserva mundial permanece fechada.

## Bloqueios e retomada

- **Sinal de bloqueio** — O cenário contém o nome do regime como comando de evolução.
- **Retomada** — Substituir por direitos, apoios e ações observáveis. Repita o caso afetado e anexe a evidência.

## Cuidados

Preserve autonomia, restrições reais de escolha, procedência e incerteza. Registre impactos e trajetórias humanas, inclusive das pessoas sem poder formal.

## Encerramento

Preserve determinismo, perspectiva e reprodução sem IA. Use os gates previstos no guia, com dados sintéticos ou gravações no CI. Atualize o estado no ROADMAP, as especificações e o ADR aplicável. Informe evidências, limites e reversão. Mantenha bloqueados os dependentes dos critérios ainda pendentes.
