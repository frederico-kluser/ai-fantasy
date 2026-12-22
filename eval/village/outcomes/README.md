# MEN-03 — A oficina e a aprendiz

Na raiz do projeto, com Node 24 e as dependências instaladas, execute
o [ensaio](<../../../scripts/eval/village-outcomes.ts>).

```bash
node scripts/eval/village-outcomes.ts
```

A pessoa 0 possui três alternativas pessoais. Trabalhar vale três
pontos, esperar vale zero e estudar custa dois pontos. Uma encomenda
de dez pontos depende de conseguir acesso à oficina. O ensaio usa a
[agenda](<../goals/README.md>) da aprendiz e os
[relatos](<../inference/README.md>) de pessoas identificadas.

| Controle | Esperado |
| --- | --- |
| Três relatos favoráveis em cinco | A aula tem valor esperado quatro, igual à enumeração direta. |
| Dois relatos favoráveis em cinco | O trabalho de três supera a aula de dois. |
| Limite de cinco nós | Descartar a aula incompleta e manter o trabalho. A perda prevista é de um ponto. |
| Fora da vista de 0 | A pessoa 2 ouve uma de duas versões. Ainda não existe diferença na projeção de 0. |
| Entrega a 0 | Aos 86.460 segundos a pessoa 2 transmite a notícia. Só então o erro da expectativa de vaga aberta pode aparecer. |
| Diagnóstico e reabertura | Ampliar a trilha privada preserva a comparação. A reabertura reproduz ambos os cortes. |

O JSON inclui os valores, as contagens de nós e de receitas, as
assinaturas dos dois arquivos e as projeções comparadas. O resultado
esperado de `replayDivergence` é nulo. As 20 repetições medem a
reprodução completa, sem orçamento de desempenho obrigatório.

Consulte a [especificação](<../../../docs/engineering/village-outcomes.md>)
e o [relatório de execução](<../../../docs/evaluation/2026-12-22-men-03-village-outcomes.md>).
