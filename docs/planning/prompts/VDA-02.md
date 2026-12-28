# VDA-02 — Ligar contagens coletivas a fatos individuais

[Etapa 12 · Qualificar a vila por cinquenta anos](<../../../ROADMAP.md#vda>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 090 de 136.
- **Pré-requisito** — [VDA-01](<VDA-01.md>) integrada e comprovada.
- **Branch** — `feat/vda-02-reconcile-public-indicators`.
- **Título do PR** — `feat(vda): reconcile public indicators`.
- **Área prevista** — `kernels/village`, `crates/engine`, `benches/village`.

## Trabalho anterior

**O que já foi feito.** O [registro de OBSERV-03](<OBSERV-03.md#retomada-do-protótipo-arquivado>) preserva a referência do protótipo. A comparação entre duas vilas inclui sete cortes públicos, a leitura das distribuições, histórias familiares e uma alternativa textual.

**O que falta.** Reconstruir os totais pelos lançamentos, preservar as lacunas e verificar a privacidade da projeção. Reaproveitar os casos de dados. O painel web permanece arquivado. Esta ficha permanece na [fila nativa](<../../../ROADMAP.md#dag>) e exige os próprios testes e recibo.

## História e escopo

Quem gera uma história longa precisa saber que a vila mantém as próprias contas e que as medições cobrem falhas e anos difíceis.

- **Entrada** — Eventos individuais, grupos, período, unidade e permissões de leitura.
- **Entrega** — Indicadores consultáveis e vínculos aos lançamentos que sustentam cada valor.
- **Referências** — [Perfis e amostras](<../../engineering/gpu-qualification.md#matriz-de-qualificação>) · [Hipóteses](<../../engineering/historical-validation.md>).

## Funcionamento

Calcular população, renda, consumo, mobilidade, concentração de bens e obrigações pela GPU. Expor unidade, período, denominador, lacuna e regras de privacidade. Associar a cada medida uma consulta auditável aos fatos permitidos pelo mesmo perfil. Entregar dados estruturados.

## Testes obrigatórios

1. Comparar os recortes públicos de OBSERV-03 com as somas dos lançamentos autorizados.
2. Medir grupo vazio, grupo com saldo zero e grupo de acesso restrito separadamente.
3. Cruzar uma mudança de ramo e recusar o cursor anterior.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Todas as medidas reconstruíveis fecham no recorte declarado e toda lacuna tem classificação.
- [ ] Não há vazamento por consulta detalhada, divisão por zero ou soma de revisões diferentes.
- [ ] Um grupo vazio, um valor efetivamente zero e um recorte privado permanecem distintos após paginação e reabertura.

## Evidência e retomada

Entregar tabela de consultas, unidades e totais. Rever seleção e visibilidade antes de publicar qualquer série.

**Bloqueio.** Qualquer pendência em `VDA-02` impede [VDA-03](<VDA-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
