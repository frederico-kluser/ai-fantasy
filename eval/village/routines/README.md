# Cama, oficina e prazo de uma jornada

> LAR-06 · [Entrada sintética](<case.json>) ·
> [Contrato](<../../../docs/engineering/village-routines.md>) ·
> [ADR 0049](<../../../docs/architecture/adr/0049-village-routines.md>)

A partir da raiz do repositório com as dependências instaladas e Node 24,
rode os comandos abaixo. A avaliação usa dados locais e sorteios endereçados.

```bash
node scripts/eval/village-routines.ts
npx vitest run --project engine --project scripts src/village/routines.test.ts scripts/eval/village-routines.test.ts --maxWorkers=1
```

## Dois blocos de quatro horas

A cama e a oficina têm uma vaga cada. Somente A tem turno no segundo bloco.
O trabalho rende 15 e exige que A tenha descansado no primeiro. O descanso
vale 8 para A e 10 para B e só rende uma vez por pessoa. Esperar vale zero.
Os pontos servem para detectar oportunidades perdidas no experimento.

| Política | Primeiro bloco | Segundo bloco | Pontos esperados |
| --- | --- | --- | --- |
| Imediata | B dorme | A dorme | 18 |
| Sorteio uniforme | A ou B dorme | A trabalha se descansou e a outra pessoa dorme | 51/2 |
| Reserva com prazo | A dorme | B dorme e A trabalha | 33 |
| Controle com bloqueio global | A dorme | A trabalha e a cama fica livre | 23 |

A enumeração independente permite deixar a cama vazia em qualquer bloco.
O máximo artificial exclui os planos com duas atividades simultâneas.
O sorteio registra o resultado de uma execução. A esperança exata resulta
da soma das duas ramificações equiprováveis dividida por dois. Na reserva,
ocultar o turno, retirar o consentimento de B ou declarar sua urgência
deve devolver a primeira vaga a B.

## Cem disputas pela mesma vaga

Os participantes 0 e 1 têm a mesma urgência e nenhum prazo. Ambos apresentam
pedidos em todos os blocos. Após o primeiro sorteio, quem esperou tem
precedência sobre quem acabou de usar a cama. Conferir as reservas emitidas,
a contagem 50/50, ausência de sobreposição e a igualdade do hash ao inverter
os pedidos. Essa expectativa vale para o par fechado.

## Reserva desperdiçada

O titular 0 recebe o primeiro bloco, deixa a vaga sem uso e pede renovação
com urgência maior que a do titular 1. A fila completa deve conceder o
segundo bloco ao titular 1. O controle defeituoso inicia a fila de novo no
segundo bloco e deve devolver a vaga ao titular 0. A comparação isola a
perda do histórico sem alterar os dois pedidos em disputa.

## Extrato de uma pessoa

O mesmo comando lê [day.json](<day.json>), a [fundação de LAR-01](<../foundation/two-families.json>)
e a [abertura de LAR-04](<../ledgers/domestic.json>). Procure em `day`
a jornada aceita, o descanso preterido e a visita individual com preço 3.
O convite de maior preferência é recusado porque o amigo está ausente.
Os recibos identificam uma única transferência de cada lado. Alterar apenas
`fatigue` de 0 para 12 permite observar o custo do salário preterido.
