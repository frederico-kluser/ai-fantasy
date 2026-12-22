# Verificação das necessidades domésticas da vila

> VID-02 · 2026-12-22 · [Especificação e lista de decisão](<../engineering/village-needs.md>) ·
> [ADR 0053](<../architecture/adr/0053-village-needs.md>) ·
> [Entrada e como repetir](<../../eval/village/needs/README.md>)

## Escopo observado

Árvore de VID-02 sobre `21fe272` em
`feat/vid-02-couple-basic-needs-to-household-resources`. O primeiro ensaio
foi feito sobre `7d8b6f2`, após o PR #119. Os formatos da fundação, livro,
visitas, vida e abertura são 1. O perfil de idade e o de necessidades usam
a revisão 1. A entrada é sintética e determinística. Não há semente,
sorteios, modelo ou dados de jogador. A unidade mínima é o segundo da vila.

O teste inicial falhou na importação dos módulos de necessidades e da
avaliação. A lista de exportações também detectou as quatro operações
ausentes. Na execução final, o Mac mini usou `--maxWorkers=1`. Passaram
17 testes de necessidades, 3 da API pública e 1 da entrada externa em
5,34 segundos no Vitest. O pico de memória residente da execução de testes
foi 433 MiB. O ESLint dos arquivos alterados passou sem avisos após a
separação da preparação de ofertas e do processamento de cada despertar.
O Prettier confirmou os arquivos TypeScript e a entrada JSON.

## Consumo e interrupção

O ensaio começa às 08h00. Uma refeição de 30 segundos precede o descanso.
A sede inicial de 7.494 alcança 7.500 em exatamente 60 segundos. A primeira
execução avançou até o fim planejado de cada atividade. O controle chamou a
mesma regra a cada segundo. Os hashes do estado inteiro coincidiram ao fim
da refeição e no instante de interrupção do sono. O primeiro intervalo
divergente foi `null`.

| Medida | Esperado | Observado |
| --- | --- | --- |
| Início | 28.800 | 28.800, hash `a3a37c894bb8c161` |
| Término | 28.860 por sede | 28.860, `urgent = ["thirst"]` |
| Baixas de alimento | 1 | 1 |
| Alimento restante | 0 | 0 |
| Água restante | 2 | 2 |
| Fome e resto | 1.804 e 600 | 1.804 e 600 |
| Restos de cansaço, sede e higiene | 0, 0, 300 | 0, 0, 300 |
| Hash contínuo | Igual ao controle | `2cef296e2133abcf` |
| Hash fracionado | Igual ao contínuo | `2cef296e2133abcf` |

O comando de reprodução mediu vinte pares após uma observação inicial.
A média foi 5,38 ms e o p95 foi 13,64 ms para o par de trajetórias, com
montagem do cenário e cálculo dos hashes. O processo teve pico de 149 MiB.
São medições da amostra e do ambiente, sem meta de desempenho para a vila.

## Controles independentes do resultado do script

- Uma família com uma única porção recusou duas, consumiu uma e bloqueou
  a mesma operação em outro fato. Uma reserva da última porção também impediu
  o consumo. Beber e lavar-se gastaram água, preservando o alimento.
- Dormir por uma hora com cobrança no segundo 25 liquidou uma dívida de 7
  e reduziu o cansaço de 1.000 para 100. Os cortes nos segundos 7, 24, 25,
  900 e 3.599 conservaram o resultado. Uma pausa preservou o relógio.
- Um compromisso no segundo 2.100 com antecedência de 300 acordou a pessoa
  no segundo 1.800. Foram registrados 1.800 segundos de descanso e o
  compromisso futuro permaneceu na agenda.
- Fome de 7.499 interrompeu um turno no segundo 15 com resto 150 e zero
  salário. Uma jornada concluída no instante da cobrança gerou 9, pagou
  7 e deixou 2. Uma cobrança simultânea à sede na meia-noite registrou ambos
  os efeitos.
- Fome e sede cruzaram juntas no segundo 130. Após beber, somente a sede
  tornou a cruzar no segundo 18.130. O perfil de dependência integral bloqueou
  consumo autônomo e o perfil sem capacidade de trabalho impediu o turno.

## Limites e reversão

A demonstração cobre uma pessoa por vez. As taxas e alívios são hipóteses
deste cenário. O contrato de assistência de VID-03 e a coordenação concorrente
de vários moradores permanecem fora desta medição. Se o livro ou o instante
divergir, reter a primeira atividade divergente, voltar ao estado anterior à
abertura e reproduzir o controle de um segundo. O perfil pode ser revertido
sem conversão dos registros de LAR-04, LAR-06 ou VID-01.
