# BIO-08 — Fechar a primeira década demográfica

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 064 de 136.
- **Pré-requisito** — [BIO-07](<BIO-07.md>) integrada e comprovada.
- **Branch** — `test/bio-08-audit-ten-year-demography`.
- **Título do PR** — `test(bio): audit ten year demography`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Dez anos de perfis demográficos conhecidos e calendário de eventos de controle.
- **Entrega** — Livro de exposição e balanço mensal reconciliado com a população individual.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Executar famílias predefinidas com nascimentos, óbitos, mudanças de faixa e deslocamentos. Somar pessoas-dia por exposição e reconstruir o censo mensal dos eventos individuais. Usar também períodos sem eventos e uma coorte que se extingue naturalmente.

## Testes obrigatórios

1. Conferir o caso 300 mais 6 nascimentos, menos 2 mortes e mais 1 entrada, obtendo 305.
2. Reabrir no quinto ano e comparar os 60 fechamentos seguintes.
3. Atingir zero habitantes e preservar a história e o motivo do encerramento.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Em todos os 120 meses o balanço fecha por localidade e no total, com trânsito tratado explicitamente.
- [ ] Nenhuma falha de memória é contada como saída populacional, nem extinção natural como falha técnica.
- [ ] O vetor de crescimento termina com 305 pessoas e as 60 revisões mensais posteriores ao reinício coincidem com o controle.

## Evidência e retomada

Publicar séries de censo, exposição e reconciliação por ID. Corrigir o primeiro mês divergente antes de repetir a década.

**Bloqueio.** Qualquer pendência em `BIO-08` impede [COG-01](<COG-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
