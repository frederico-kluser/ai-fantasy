# Calibração do encaminhamento social · 17/12/2026

A [política candidata](<social-routing-policy.md>) foi executada no
[GitHub Actions](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50181375542>).
A análise usou 29 histórias de desenvolvimento e 27 de calibração. As 54 consultas
de calibração vieram da [referência gravada](<2026-12-17-social-decisions.md>).
Este comparativo fez zero chamadas novas. O
[artefato](<https://github.com/frederico-kluser/ai-fantasy/actions/runs/50181375542/artifacts/17175950030>)
contém os números por família e faixa.

## Resultado da calibração

| Método ou limiar | Cobertura observada | Erros entre respostas |
| --- | ---: | ---: |
| Regra literal de limite físico | 0/27 histórias | Indeterminado |
| Tabela exploratória agrupada, ≥ 6.500 pontos-base | 18/27 histórias | 0/18 |
| Tabela exploratória agrupada, ≥ 7.500 pontos-base | 18/27 histórias | 0/18 |
| Tabela exploratória agrupada, ≥ 8.500 pontos-base | 14/27 histórias | 0/14 |
| Tabela exploratória agrupada, ≥ 9.000 pontos-base | 0/27 histórias | Indeterminado |
| Decision 2 gravado, pergunta de atitude | 54/54 respostas | 0/54 |
| Decision 2 gravado, pergunta de limite | 54/54 respostas | 0/54 |

A regra literal reconhece formas do desenvolvimento. Os enunciados de calibração
usam outras construções, inclusive “Mantenha distância de mim”. As 27 histórias
foram conservadas para medir essa diferença sem ajustar a regra ao resultado.

A tabela agrupada ganha cobertura ao reunir famílias diferentes. Quando a evidência
é separada por cenário e classe, o maior grupo de desenvolvimento observado tem
duas histórias. O limite exploratório é 20. Esse contraste explica por que zero
erros em 18 histórias classificadas oferece evidência insuficiente para ativar a
tabela por cenário. A revisão humana independente dos rótulos continua pendente.

## Decisão

**Nenhuma família promovida, nenhuma chamada dispensada.** As duas perguntas
acima compartilham cada consulta com a pergunta ordinal de tensão. A calibração
gravada totalizou 26.092 tokens de entrada e US$ 0,0026092. A estimativa de custo
evitado é zero. As 54 respostas preservaram as distribuições disponíveis na
referência.

A versão 1 congela a análise antes do acesso técnico à reserva. As taxas de
concordância referem-se a gabaritos provisórios. A promoção depende da comparação
com histórias independentes e dos critérios de suporte e qualidade do ROADMAP.
Amostras pequenas ou novas formas de dizer o mesmo limite continuam em consulta
de avaliação autorizada ou em abstenção.
