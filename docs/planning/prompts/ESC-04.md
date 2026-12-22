# ESC-04 — Validar países antes da agregação mundial

[Etapa 14 · Ampliar de regiões a países e planeta](<../../../ROADMAP.md#esc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 108 de 136.
- **Pré-requisito** — [ESC-03](<ESC-03.md>) integrada e comprovada.
- **Branch** — `test/esc-04-validate-country-transitions`.
- **Título do PR** — `test(esc): validate country transitions`.
- **Área prevista** — `kernels/scales`, `kernels/politics`, `crates/page-store`.

## História e escopo

Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

- **Entrada** — Trajetórias por país, fontes harmonizadas e grupos de controle por faixa histórica.
- **Entrega** — Parecer de validade por sociedade, período e uso permitido dos agregados.
- **Referências** — [Perfis de escala](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fontes e limitações](<../research-findings.md>).

## Funcionamento

Comparar países detalhados com séries harmonizadas em faixas de população, renda, mobilidade e mudança de poder. Separar cobertura histórica de coerência interna. Avaliar choques em sociedades com instituições distintas, explicitar incerteza e limitar promoção ao domínio de avaliação.

## Testes obrigatórios

1. Excluir uma série sem denominador e identificá-la como indisponível.
2. Trocar o rótulo do país preservando regras e obter a mesma resposta.
3. Induzir crise com referência detalhada e avaliar erro por grupo e horizonte.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Os países do perfil obrigatório atendem ao protocolo de erro e a todos os balanços internos e externos.
- [ ] Toda alegação histórica possui cobertura publicada e nenhuma observação de teste aparece nos dados de ajuste.
- [ ] Toda sociedade obrigatória possui resultado próprio, inclusive quando a média geral encobriria erro localizado.

## Evidência e retomada

Anexar tabela de fontes, lacunas e estimativas. Se faltar suporte mínimo, voltar à simulação regional sem promover o perfil mundial.

**Bloqueio.** Qualquer pendência em `ESC-04` impede [ESC-05](<ESC-05.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
