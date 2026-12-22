# ADR 0067 — Separar eventos dirigidos, exposição e balanço de identidades

- **Status** Proposto
- **Data** 2026-12-22
- **Relacionado** VID-07, [nascimentos](<0060-village-births.md>),
  [óbito](<0061-village-mortality.md>), [R09](<../../studies/AI-Fantasy-Pesquisa.md#r09--vidas-domicílios-e-migração>)

## Contexto

Uma população final igual à inicial é compatível com múltiplos erros.
Um viajante pode constar em dois lugares, uma baixa pode ter apagado
uma criança e um relógio pode continuar consumindo tempo após o óbito.
Uma mudança na divisão do ano também pode alterar a incidência por
arredondamento acumulado.

## Decisão

Guardar separadamente o controle sem descendentes, o caso dirigido
com perda de cuidador, as vidas sorteadas e o exemplo regional de R09.
A entrada de cada pessoa precede o primeiro intervalo exposto. O óbito
termina esse intervalo. Conferir as contas anuais contra as identidades
restantes após reabrir os eventos. Manter pendências explícitas no corte
anterior à nova atribuição. Uma responsabilidade de cuidado e os minutos
de presença efetiva têm evidências distintas.

A conferência regional de VID-07 é um ensaio contábil. O trajeto ocupa uma
conta exclusiva entre partida e chegada. As duas pontas usam o mesmo
identificador. Guardar o vínculo do par separadamente da residência.
A matrícula da criança e a abertura do espólio usam o motor. A decisão
de migrar e o consentimento do par são entradas dirigidas deste exemplo.

Acumular os produtos inteiros da taxa pelo tempo. Medir sobrevivência
contínua e quantização fora do motor. Repetir o cálculo com as quatro
partições de R09, incluindo uma fronteira funcional interna.

## Consequências

O ensaio acrescenta um [livro reproduzível](<../../../eval/village/demography/README.md>)
e uma [regra de leitura](<../../engineering/village-demography.md>).
As contagens não estimam parâmetros de pessoas reais. As chaves do
painel compartilham fundadores e oportunidades. Os atos de união e a
migração autônoma continuam com seus respectivos consumidores. A sucessão
só recebe o inventário depois da conferência.

Em caso de divergência, reabrir o último corte válido, preservar chaves e
fatos e comparar a primeira identidade discrepante. Reverter esta camada
de conferência por PR e manter os eventos originais.
