# PSI-06 — a mesma casa, duas prioridades

O [ensaio](<../../../scripts/eval/village-material-goals.ts>) compara
dois moradores sintéticos em trajetórias alternativas da pessoa 0.
Ela ocupa uma casa alugada, com abrigo e estabilidade completos,
privacidade e autonomia zero e padrão percebido 1.000. O caixa inicial
da conta 0 é de 20 unidades da moeda 0. Os dias de LAR-06 não incluem
novas jornadas.

Cada história pessoal tem oito sinais de identidade de intensidade
10.000, recebidos entre os segundos 101 e 108. O ideal 601 expressa a
preferência por privacidade. O controle troca somente o ideal para 603,
que representa autonomia. Ambas as histórias recebem os mesmos termos.

| Proposta | Custo | Condição desejada |
| --- | --- | --- |
| Alugar o lugar 1 | 5 unidades e 1.800 segundos | Privacidade 10.000 |
| Dividir o lugar 1 | 2 unidades e 300 segundos | Autonomia 10.000 |

A oferta de aluguel vem no segundo 1.002 e a de divisão em 1.003.
O primeiro fechamento ocorre em 86.400. O recibo 14, em 86.460, indica
que a pessoa obteve o aluguel nas condições desejadas. O fechamento em
172.800 deve mostrar a primeira proposta satisfeita. O ensaio verifica
também o efeito de mudar de 1.000 para 10.000 o padrão de um vizinho em
um recibo acessível apenas a outro morador. Os dois fechamentos precisam
permanecer idênticos.

Com Node 24 e dependências instaladas, rode na raiz.

```bash
node scripts/eval/village-material-goals.ts
npx vitest run --project engine --project scripts src/village/material-goals.test.ts scripts/eval/village-material-goals.test.ts --maxWorkers=1
```

O comando reconstrói o livro e a formação e reabre o pedido e o arquivo
em JSON. Compara os hashes das duas projeções e registra a primeira
divergência. Mede vinte repetições do conjunto após a execução inicial.
Confira o [contrato](<../../../docs/engineering/village-material-goals.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-psi-06-village-material-goals.md>).
