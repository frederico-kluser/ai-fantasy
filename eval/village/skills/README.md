# Aprender com a família que ensina

A [lista de controles](<../../../docs/engineering/village-skills.md>)
define as regras de MEN-07. Este ensaio usa os irmãos 2 e 8 do
[caso de VID-04](<../family/README.md>), filhos de 0 e 1. A pessoa 4
adotou a criança 2 e exerce a função de mestre. A criança 8 convive
com 1. Todas as pessoas têm acesso à praça, à ferramenta e ao material.

## Entradas fixadas antes da medição

- Iniciar o diário em 85.400 s. O primeiro método 10 tem movimentos
  4 e 9 de dez segundos cada. O método 20 depende de 10 e tem um
  movimento 2. Reservar 1.800 s de retenção base. O mestre lê três
  gestos em cópias próprias, tenta 20 antes e depois de praticar 10,
  depois demonstra 10. Com dois acertos em 10 pode ensinar.
- O primeiro encontro termina em 85.540 s. O receptor da demonstração
  imita, pratica e tenta usar 10. Medir segundos desde o recebimento
  até o primeiro acerto na prática e até o uso. Quem já pode ensinar
  tenta explicar o processo a 0, que pratica e tenta usar. A oferta
  do trabalho 10 é submetida a MEN-06 no segundo 86.400.
- Contrastar seis casos. Dar a 2 só o fim, a visão completa, um
  equívoco no primeiro gesto ou esse equívoco seguido de correção.
  Mudar o encontro para 8, preservando a família. Partir antes da
  demonstração em outro controle. Manter 8.000 de retorno percebido
  mesmo quando a amostra é ruim. Uma amostra utilizável é um uso
  correto. Contar o material de todas as tentativas admitidas,
  incluindo imitações e erros, ao calcular o custo por amostra.
- Conferir os dois testes de pré-requisito por varredura dos
  comprovantes. Repetir com os identificadores 45 e 46. Exigir
  o mesmo reconhecimento mesmo se a ordem do catálogo mudar.
- Reabrir o diário, o arquivo e o livro de origem, refazer os
  índices e comparar os cortes. Manter o último uso, os erros,
  as recusas, os prazos e o custo do professor. Repetir dez vezes
  após uma passagem de aquecimento. Interromper se divergir.

## Reprodução

Executar na raiz com Node 24, um trabalhador e sem modelo ou rede.

```bash
npx vitest run --project engine src/village/skills.test.ts --maxWorkers=1
npx vitest run --project scripts scripts/eval/village-skills.test.ts --maxWorkers=1
node scripts/eval/village-skills.ts
```

A [medição](<../../../docs/evaluation/2026-12-22-men-07-village-skills.md>)
identifica parâmetros, causa de término, hashes, custos e limites.

## Conferência dos identificadores

Na conferência da primeira bateria, a soma automática usada para
gerar o segundo método produziu 11 em vez de 20 na série principal.
A série renomeada usou corretamente 45 e 46. Fixar os dois pares com
um teste dos catálogos, repetir os mesmos casos e registrar os hashes
da bateria corrigida. Nenhuma taxa ou regra do motor foi ajustada.
