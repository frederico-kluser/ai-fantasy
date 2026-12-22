# Verificação da filiação e da família de criação

**VID-04 · 2026-12-22.** O cenário verifica os dois critérios de aceite do
[prompt](<../planning/prompts/VID-04.md>) segundo o
[contrato da família](<../engineering/village-family.md>) e o
[ADR 0050](<../architecture/adr/0050-village-family.md>).

## Escopo da verificação

A sequência inicial de testes acusou a ausência de `family.ts` e de oito
exportações públicas do motor. O teste do ensaio também acusou a ausência
de `village-family.ts`. A avaliação usa somente os dados sintéticos de
[LAR-01](<../../eval/village/foundation/two-families.json>) e os parâmetros
do [ensaio de VID-04](<../../eval/village/family/README.md>). A campanha é
determinística e prescinde de IA, de relógio e de rede.

## Evidências de aceite

| Critério | Verificação |
| --- | --- |
| Família de criação pode diferir da ascendência | Os genitores de 2 são 0 e 1. Uma adoção isolada não atribui automaticamente tutela legal, cuidado ou convivência. No ensaio, a adoção por 4 e o vínculo legal têm fatos próprios. O cuidado de 5 passa a 4 e a convivência com 0 passa a 4 sem alterar os genitores ou o histórico. |
| Nenhum ciclo genealógico | A sequência de ascendência `0 → 1 → 2 → 0` falha no vínculo `2 → 0`. O motor recusa também adoção inversa e o ciclo que passaria por vínculo adotivo encerrado. A revisão anterior conserva fatos e sorteios. |
| Nenhum destino social imposto pela linhagem | Os irmãos recebem a mesma base de origem e sorteios individuais. A mudança de casa preserva os recibos. O leitor recusa a inclusão de uma crença na variação e a abertura com competência herdada. |
| Idades incompatíveis ficam explícitas | Dois anos entre genitor e filho geram `IMPOSSIBLE_AGE`. Uma posição adulta sem data gera `UNVERIFIED_AGE` quando o cálculo exige a idade ao nascer o filho. Ambos conservam o vínculo recusado. |

## Reprodução

A execução de `node scripts/eval/village-family.ts` observou nove moradores,
o mesmo hash `bc179d5d477f5889` no lote único e na retomada de JSON, e a
recusa `FAMILY_CYCLE` para o fato 25. Os irmãos 2 e 8 tiveram base 5437 e
valores finais 4668 e 6383 para o eixo de novidade. Para ritmo, a base foi
3315 e os resultados foram 4497 e 3890. A comparação antes e depois da
mudança manteve todos os recibos.

Na execução focada, o Vitest passou em 34 testes de três arquivos. Foram
29 testes de `family.test.ts`, três do ponto de entrada do motor e dois
do ensaio. O caso de recibo trocado entre irmãos detectou a alteração
mesmo com as pontuações intactas. O ESLint terminou sem avisos nos arquivos
TypeScript da mudança e o Prettier verificou sua formatação.

```bash
npx vitest run --project engine --project scripts src/village/family.test.ts src/index.test.ts scripts/eval/village-family.test.ts --maxWorkers=1
```

## Limites

O perfil usa hipóteses de simulação para uma coorte fixa. O ensaio mede a
reprodução de um caso. Não estima taxas de adoção, distribuição populacional
ou efeitos de educação. A formação posterior de traços cabe à PSI-04.
A alocação real de cuidados, os ingressos e as saídas de moradores ainda
dependem das tarefas próprias. O histórico pertence ao motor e não produz
conhecimento privado de um NPC sem evidência.

Para reverter, conserve o último documento válido e a coorte correspondente
e retire o uso desta API. Os formatos da fundação, das sessões e de VID-01
permanecem inalterados.
