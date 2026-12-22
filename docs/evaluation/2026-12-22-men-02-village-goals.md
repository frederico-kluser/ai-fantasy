# MEN-02 — Uma hora para estudar, comprar a casa ou esperar

## Cenário e previsão

A revisão parte de `61761bd`. O ensaio usa Node 24 no Mac mini, um
processo de teste, dados sintéticos e nenhuma inferência. O diário,
a agenda, as propostas de moradia, o lazer, a reflexão e o arquivo usam
a versão 1. A agenda aplica o perfil 1 do
[contrato](<../engineering/village-goals.md>). A família usa a chave
101 e 202. O relógio privado de PSI-08 usa 17 e 23. MEN-02 não avança
o gerador de acontecimentos.

O morador 0 já ocupa a casa 0 de aluguel e tem 20 unidades livres.
Oito experiências pessoais de intensidade 10.000 formam o ideal 601.
Comprar a casa acrescentaria privacidade. Uma sessão de estudo serviria
ao projeto 1 de importância 5.000, prazo em 115.200 e adiamento de 300
por hora. Uma caminhada e a espera completam a disputa. A janela vai
de 86.400 até 90.000. A proposta de compra deve ter o maior peso e
a espera deve conservar pelo menos um. Para medir o serviço, o diário
indica explicitamente o estudo.

## Resultados

| Opção na abertura | Segundos | Moeda | Prioridade | Adiamento | Pontuação | Peso |
| --- | --- | --- | --- | --- | --- | --- |
| Estudar | 3.600 | 3 | 5.000 | 0 | 5.000 | 5.301 |
| Comprar a casa | 300 | 15 | 9.198 | 300 | 8.898 | 9.199 |
| Caminhar | 3.600 | 0 | 3.000 | 300 | 2.700 | 3.001 |
| Esperar | 0 | 0 | 0 | 300 | -300 | 1 |

A soma foi 17.502. Com sede de 8.000 em vez de 1.500, a caminhada
ficou recusada por `URGENT`. A lista conservou a espera, a caminhada
e as demais opções e incluiu a urgência. O controle consulta a decisão
antes de efetivar qualquer reserva.

### Controles no motor

| Entrada | Previsão | Observado |
| --- | --- | --- |
| Comprar ou estudar sem a caminhada | Conservar todas as opções e pesos | A soma foi 14.501. Uma alternativa adicional tão fraca quanto a espera elevou a soma para 14.502. Inverter a ordem de entrada preservou a comparação. |
| Visita aceita, ingresso acima do orçamento e sede urgente | Preservar as causas de exclusão | A visita de prioridade 5.000 foi recusada por urgência. O ingresso de 17 manteve a recusa pelo teto de 10. A sede entrou com prioridade 18.000. |
| Vocação suspensa pelo cuidado do cônjuge | Esperar o recibo da perda | O óbito ocorreu em 86.410. Até 89.999 a suspensão permaneceu. Em 90.000 a notícia pessoal encerrou o cuidado e reativou a vocação com a origem inicial e 300 de adiamento. Avisar só o morador 1 preservou a agenda sem notícia. |
| Uma sessão para dois projetos | Contar uma única hora | A prioridade combinada atingiu 10.500. A espera custaria 400. O serviço de 3.600 segundos levou o adiamento dos dois a zero. |
| Reservar novamente a mesma obrigação ou ocupar parte de outra | Recusar as duas tentativas | A repetição recebeu peso zero. A colisão de 100 segundos após a abertura falhou inclusive em ordem inversa. Intervalos contíguos chegaram a 7.200 segundos. |
| Comprometer 8 de 20 e depois tentar comprar por 15 | Preservar caixa já destinado | Ficaram disponíveis 12 no plano. A proposta permaneceu visível com motivo `FUNDS`. |
| Turno, reflexão, visita e viagem | Esperar uma janela livre | O estudo sobreviveu ao turno. A reflexão bloqueou o primeiro minuto e depois somou 500 uma única vez. A estadia terminou em 87.100 e permitiu a nova tarefa. O trânsito sozinho bloqueou a hora. |
| Estudo sem oportunidade, prazo em 90.000 | Liberar a compra e preservar fração e prazo | Aos 1.200 segundos, a taxa de 301 resultou em 100 e resto 1.200. No corte posterior a expiração ficou em 90.000 com custo total de 301. Uma confirmação de serviço no prazo exato prevaleceu sobre a expiração. |
| Suspender e retomar, substituir e desistir | Manter origem e motivo de fechamento | A retomada conservou causa 17. A substituição registrou 22 e a desistência posterior 23. Uma conclusão sem serviço e um novo fim após a conclusão foram recusados. |

## Reprodução

O [roteiro](<../../eval/village/goals/README.md>) contém o comando e
as entradas. O ensaio termina ao atingir o corte solicitado de 90.000.
A segunda execução reconstrói os quadros e reabre o pedido e o arquivo
em JSON. Os hashes cobrem a projeção inteira em cada instante. Não
houve primeiro intervalo divergente.

| Instante | Direta | Reaberta |
| --- | --- | --- |
| 86.400 | `36c0caf5e3330b63` | `36c0caf5e3330b63` |
| 90.000 | `1e9d45bd1f92d1fe` | `1e9d45bd1f92d1fe` |

```bash
npx vitest run --project engine src/village/goals.test.ts packages/engine/src/index.test.ts --project scripts scripts/eval/village-goals.test.ts src/village/material-goals.test.ts src/village/leisure.test.ts src/village/reflections.test.ts src/village/needs.test.ts scripts/eval/village-material-goals.test.ts scripts/eval/village-leisure.test.ts scripts/eval/village-reflections.test.ts scripts/eval/village-needs.test.ts --maxWorkers=1
node scripts/eval/village-goals.ts
```

### Testes e custo observado

O primeiro vermelho confirmou a ausência do módulo e da operação
pública. A entrada mínima deixou 17 casos de comportamento vermelhos
após corrigir a passagem indevida do histórico corporal como histórico
de lazer. O ensaio de trânsito ganhou uma origem e um destino válidos.
Sem considerar o deslocamento, o leitor liberava a hora da viagem.

A revisão reproduziu um projeto adiado durante seu próprio serviço e
a falta de registro do dinheiro comprometido. Em seguida, outro par de
casos encontrou a revisão em 90.000 após liberação em 87.100 e a recusa
da confirmação no segundo de vencimento. A versão corrigida passou nos
24 casos da agenda e nas provas das dependências.

A execução focada de 129 testes em 11 arquivos durou 12,60 s, com um
trabalhador e pico de 452 MiB no Mac mini. Após uma leitura inicial,
o comando mediu 20 repetições completas com média de 23,90 ms e p95 de
39,17 ms. O p95 corresponde ao 19º tempo em ordem crescente. A medição
inclui preparação, reabertura, controle de sede e conferência dos hashes.
O pico de memória do processo do comando foi 157 MiB.

## Limites e reversão

O ensaio cobre uma pessoa e dois cortes com um diário privado. A
aceitação financeira e a ocupação física dependem do coordenador e
do estado efetivo do mundo. A projeção não resolve as prioridades
de outros titulares da mesma conta. O custo de reabrir décadas de
revisões continua no [backlog](<../engineering/test-backlog.md>).
Se o resultado divergir, preservar as entradas originais e o primeiro
corte diferente. Retomar a base e reverter a operação, sua exportação
e o ensaio conforme o [ADR 0072](<../architecture/adr/0072-village-goals.md>).
