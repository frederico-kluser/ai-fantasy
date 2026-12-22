# Verificação de dois ramos da mesma campanha

**ARQ-04 · 2026-12-22.** O [contrato](<../engineering/village-branches.md>)
e o [ADR 0047](<../architecture/adr/0047-independent-village-branches.md>)
definem o corte, a publicação e a comparação. A revisão de referência é
`6d092ac`. O perfil usa o cenário sintético de ARQ-02 em
`scripts/eval/village-checkpoints-scenario.ts`. Os esquemas de instantâneo,
armazenamento e origem do ramo usam a versão 1.

## Cenário

A campanha 7 usa a chave de escolhas (1, 2). Os dois ramos declaram o mesmo
choque externo (11, 2). O instantâneo fecha o segundo 1.296.000, antes do
salário de 9 e da cobrança de 7 no segundo 1.382.399. Publicar como revisão
1 do ancestral, abrir dois ramos e avançar apenas o segundo até o dia 30.
Reabrir em ordem inversa, reabrir em ordem direta e ler os blocos confirmados
com uma terceira instância. O fim normal é a chegada a 2.592.000 segundos.

| Leitura | Saldos esperados e observados | Hash observado |
| --- | --- | --- |
| Antes da bifurcação, dia 15 | 20 e 0 | `84670690287bb623` |
| Primeiro ramo após fechar ambos, dia 15 | 20 e 0 | `84670690287bb623` |
| Segundo ramo, dia 30 | 23 e 7 | `d2a160b1bbfc93bd` |

A raiz do corte é `edf425940ca6eb3d` e a confirmação do manifesto é
`c57249e82e7e213e`. O bloco comum mede 2.897 bytes e o novo bloco tem
4.560 bytes. A comparação retorna revisão comum 1 e primeira diferença 2.
A diferença é esperada na revisão publicada só pelo segundo ramo.
O servidor confirma os bytes desse ramo e não encontra o bloco quando o
primeiro pede o mesmo digest. O ponteiro do ancestral fica no corte. As duas
ordens de abertura devolvem dados iguais e os escopos de cache são distintos.

## Testes que detectaram as falhas

Os primeiros testes do motor, do servidor e do ensaio falharam por ausência
dos respectivos módulos. A revisão independente detectou um segundo problema.
A mesma pasta escrita com e sem o sufixo `/.` admitia duas gravações com a
mesma revisão esperada. O caso falhou em duas execuções antes da correção.
A fila passou a usar o caminho absoluto normalizado do índice e só a primeira
publicação foi aceita.

Os seis testes do motor verificam corte, separação de campanhas, choque
pareado, escopo do cache, confirmação e versão. Os oito do servidor incluem
o reenvio idempotente, a instalação concorrente, a origem corrompida, a
reabertura de um descendente após dano ao ancestral, a falha de gravação e
a recusa de um bloco de outra campanha. O ensaio integra o avanço de TEM-05.

## Reprodução e custo

```bash
npx vitest run src/village/branch.test.ts src/village-branches.test.ts scripts/eval/village-branches.test.ts --maxWorkers=1
node scripts/eval/village-branches.ts
```

No Mac mini com Node 24.22.3 e diretório temporário no volume externo,
uma execução de aquecimento e 20 medições sequenciais de
`observeVillageBranches` produziram observações iguais. A média foi de
210,95 ms e o p95 de 252,52 ms, calculado pelo 19.º tempo em ordem crescente.
Cada medição incluiu a preparação dos arquivos, as cópias, a validação, a
reabertura e a limpeza da pasta temporária. O cronômetro ficou fora do motor.

Esse caso pequeno não estima o custo do piloto de 50 anos. Se um corte
divergir, preserve o ancestral e as duas pastas de ramo, recupere uma cópia
da última revisão íntegra e compare a primeira revisão divergente antes de
permitir nova publicação.
