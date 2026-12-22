# COG-01 — Filtrar percepção por lugar, época e atenção

[Etapa 09 · Dar escolhas e perspectivas próprias aos moradores](<../../../ROADMAP.md#cog>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 065 de 136.
- **Pré-requisito** — [BIO-08](<BIO-08.md>) integrada e comprovada.
- **Branch** — `feat/cog-01-project-limited-perception`.
- **Título do PR** — `feat(cog): project limited perception`.
- **Área prevista** — `kernels/mind`, `kernels/encounters`, `kernels/relationships`.

## História e escopo

Quem investiga uma ação precisa separar o fato ocorrido, a lembrança de quem agiu e o que outra pessoa podia inferir naquele momento.

- **Entrada** — Ocorrência, sinais disponíveis, canais, observadores e limite de atenção.
- **Entrega** — Evidência percebida por morador com fonte e data de acesso.
- **Referências** — [Crenças](<../../engineering/village-claims.md>) · [Planos](<../../engineering/village-plans.md>) · [Encontros](<../../engineering/village-encounters.md>).

## Funcionamento

Derivar observadores elegíveis de presença, alcance, privacidade e atenção disputada. Construir na GPU projeções diferentes do fato, com canal e instante de acesso. Selecionar sinais por prioridade e limite de atenção. Uma inferência pessoal mantém sua origem distinta da observação direta.

## Testes obrigatórios

1. Fazer uma venda diante de uma testemunha e de uma pessoa fora de alcance.
2. Disputar o último espaço de atenção com duas notícias e inverter a entrada.
3. Consultar a lembrança antes do momento de percepção e exigir ausência.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhuma percepção antecede a fonte ou atravessa uma barreira sem canal válido.
- [ ] A ordem física preserva seleção e descarte por atenção, com explicação para cada exclusão.
- [ ] A projeção do ausente não contém o conteúdo da venda, seus identificadores privados nem decisões produzidas por essa informação.

## Evidência e retomada

Anexar matriz fato, canal e observador. Revisar os filtros se uma pessoa ausente puder agir com informação inacessível.

**Bloqueio.** Qualquer pendência em `COG-01` impede [COG-02](<COG-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
