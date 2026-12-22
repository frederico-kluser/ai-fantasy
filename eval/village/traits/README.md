# Aprender a ajudar em duas casas

O [ensaio de PSI-04](<../../../scripts/eval/village-traits.ts>) usa a mesma
coorte da [VID-04](<../family/README.md>). Os irmãos 2 e 8 têm os mesmos
genitores e vivem em casas diferentes. O caso mantém a chave
`{ low: 101, high: 202 }` e todos os sorteios de sensibilidade. O calendário
da fundação tem 365 dias por ano.

## Parâmetros sintéticos

- A troca de responsável pela criança 2 é deslocada para o início do
  sétimo ano, em 189.216.000 s. O professor inicial é o cuidador 5.
  A partir da troca, o cuidador 4 ensina.
- Há 25 exercícios numerados a cada dez minutos a partir de 08h do dia
  anterior à troca. Outras 25 lições começam às 09h do dia da troca.
  O cenário classifica cada exemplo como uma oferta de ajuda, com sinal
  de empatia de 10.000, e atribui importância 10.000 ao recebimento.
- O professor observa diretamente o exercício. A criança recebe a cópia
  com fidelidade de 8.000, reconhece o professor e vê o número do exercício.
  Cada lição tem um fato, duas cópias e uma avaliação do destinatário.
- O primeiro controle repete a mesma infância de 2 sem as lições. O
  segundo acompanha o irmão 8 sem as aulas. Para controlar o ambiente,
  uma execução independente apresenta a cada criança a mesma lição do
  morador 3, que não é cuidador de nenhuma delas.
- Após as primeiras 25 lições, 17 já satisfazem o limiar. O controle de
  fronteira oferece 12 ou 13 no dia seguinte para comparar 29 e 30
  práticas qualificadas. A família e as lições anteriores são idênticas.
- O corte de reabertura é o último segundo antes da mudança. O ensaio
  serializa a vida, a família, o arquivo, as impressões e as experiências.
  Revalida a vida, a família e o arquivo, recria o índice e confere a
  formação antes de acrescentar os fatos da nova casa. Compara os hashes
  nesse corte e no fim de vinte anos civis.

## Reprodução

Na raiz, com Node 24 e as dependências instaladas, execute o caso e os
testes pela linha de comando.

```bash
node scripts/eval/village-traits.ts
npx vitest run --project engine --project scripts src/village/formation.test.ts src/index.test.ts scripts/eval/village-traits.test.ts src/village/family.test.ts src/village/episodes.test.ts src/village/emotions.test.ts scripts/eval/village-family.test.ts --maxWorkers=1
```

O ensaio usa a API pública e dados de cenário, sem modelos, rede ou
relógio da máquina. A concentração das lições permite testar o limite
da regra em dois dias. A demonstração não estima a frequência real das
aulas nem o efeito de uma escola sobre uma população. Consulte o
[contrato](<../../../docs/engineering/village-traits.md>) e o
[relatório](<../../../docs/evaluation/2026-12-22-psi-04-village-traits.md>).
