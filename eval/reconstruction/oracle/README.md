# Oráculo finito de reconstrução — artefatos e limites

> **RET-00 · 2026-12-18.** Referência finita independente do motor regional para as provas
> de [E3](<../../../ROADMAP.md#e3>) e os dados publicados em
> [R14](<../../../docs/studies/AI-Fantasy-Pesquisa.md>). A especificação está em
> [oráculo finito de reconstrução](<../../../docs/engineering/reconstruction-oracle.md>); o
> contrato para APR-01, em [âncoras, classes, suporte e proveniência](<apr-01-contract.md>).
> Este diretório não implementa a vila, o aprendizado nem a interface de retorno.

Os casos fechados, as tabelas de massa, as restrições mínimas e os diagnósticos de
esgotamento ficam neste diretório. O enumerador e o verificador independente, com os testes,
ficam em [scripts/eval/reconstruction](<../../../scripts/eval/reconstruction/cli.ts>): o
projeto de testes `scripts` descobre `scripts/**/*.test.ts` e a mutação incremental dispensa
apenas `scripts/`; código TypeScript em `eval/` escaparia dos dois gates.

## Entradas, controle e métrica fixados

As entradas são as publicadas em E3 e R14, sem ajuste após a leitura dos resultados:

- **Década.** A, B, C e D no Vale; E, em Porto, possui F7. No ano 1, A forma união com B, C ou
  D com pesos 4, 3 e 1; no ano 8, morre C ou D com pesos 1 e 3. N nasce no ano 2. B sai para
  Porto no ano 3, recebe F7 no ano 4 e volta no ano 6; está ausente do Vale no ano 5. A
  separação no ano 5 exige os dois presentes no Vale. As massas brutas somam 32 partes.
- **Reflexão binária.** Oportunidades independentes e permutáveis por dia com probabilidade
  inicial 1/2. Com `r` reflexões ainda requeridas em `n` dias, a chance condicional de hoje é
  `r/n` apenas enquanto os dias restantes são permutáveis. O alvo é 1.825 reflexões em 3.650
  dias.
- **Trinta dias.** Dias 10 a 12 são de viagem; o total de cuidado é 12 e o prazo exige ao menos
  8 dias trabalhados até o dia 20, de 17 disponíveis. O rumor chega antes da decisão do dia 6;
  a retratação, quando existe, chega antes da decisão do dia 16. O peso direto de cuidar é 1/4
  se houve cuidado ontem ou se persiste o rumor sem retratação, e 3/4 nos demais dias; o peso
  de trabalhar é o complemento. Os pesos têm denominador 4, inclusive a viagem, com 4/4.

As métricas também ficam fixas: suporte (número de padrões com massa positiva), massas exatas
racionais, distância de variação total entre a escolha e a distribuição proporcional
condicionada, probabilidades condicionais do dia 16, ficha de cada tentativa e núcleo mínimo
das impossibilidades. Os inteiros exatos são calculados com `BigInt`; nenhum teste depende de
`Math.random`, `Date`, rede ou modelo.

## Como repetir

Com Node 24 e `npm ci` na worktree:

```bash
npm run eval:reconstruction          # confere artefatos, conteúdo e hashes do manifesto
npm run eval:reconstruction:write    # regrava os JSON com Prettier
npx vitest run scripts/eval/reconstruction
npm run typecheck && npm run lint && npm run docs:lint && npm run governance
```

O comando `node scripts/eval/reconstruction/cli.ts --write` gera os seis JSON e
[manifest.json](<manifest.json>). O manifesto registra a versão `reconstruction-oracle-v1`, a
tarefa, a data, a semente determinística da reflexão (`0x9e3779b97f4a7c15`) e o SHA-256 de
cada artefato sobre o JSON canônico (chaves ordenadas, sem espaços insignificantes). O
verificador recusa arquivo ausente, JSON inválido ou conteúdo diferente do gerado.

## Artefatos

| Arquivo | O que registra |
| --- | --- |
| [decade-cases.json](<decade-cases.json>) | Seis alternativas, massas brutas e condicionadas, quatro/um/zero caminhos, séries populacionais, políticas e distâncias de variação total. |
| [reflection.json](<reflection.json>) | 1.022 caminhos de 1 a 9 dias, 54 classes, 1.825/3.650, probabilidades e fechamento nos três modos de sorteio. |
| [thirty-day-bridge.json](<thirty-day-bridge.json>) | Massas e condicionais exatas dos três variantes nas duas direções, suporte de 16.378.752 padrões e parâmetros. |
| [two-cities.json](<two-cities.json>) | Livro de F7, segunda venda recusada, junção de janelas e as duas ordens de consulta. |
| [minimal-restrictions.json](<minimal-restrictions.json>) | Núcleos mínimos das impossibilidades provadas e erros de contrato que não são conflitos de âncora. |
| [attempts.json](<attempts.json>) | As quatro saídas distintas, com candidato completo apenas para `valid-candidate`. |
| [manifest.json](<manifest.json>) | Versão, data, semente e hashes dos seis artefatos. |
| [apr-01-contract.md](<apr-01-contract.md>) | Contrato de âncoras, classes, suporte, proveniência e exemplos impossíveis para APR-01. |

## Resultados exatos

### Década

| Alternativa livre | União | Óbito | Peso | Válida | Massa bruta | Massa condicionada |
| --- | --- | --- | ---: | --- | ---: | ---: |
| BC | A–B | C | 4 | não | — | — |
| BD | A–B | D | 12 | não | — | — |
| CC | A–C | C | 3 | sim | 3/32 | 3/16 |
| CD | A–C | D | 9 | sim | 9/32 | 9/16 |
| DC | A–D | C | 1 | sim | 1/32 | 1/16 |
| DD | A–D | D | 3 | sim | 3/32 | 3/16 |

Os três cenários têm **4, 1 e 0** caminhos: livres, com união A–C e óbito de D documentados
(só CD, massa condicionada 1), e com união A–B fixada (zero, pois B está ausente do Vale no
ano 5). A política uniforme tem variação total exata **5/16** contra a distribuição
proporcional; a escolha sempre modal (CD) tem **7/16**; duas amostras corretas independentes
coincidem com probabilidade **25/64**. O núcleo mínimo da impossibilidade A–B tem cinco
restrições: certificado da união, união única no ano 1, separação no ano 5, exigência de
presença dos dois no Vale e ausência de B no ano 5; retirar qualquer uma restaura a
satisfatibilidade.

### Reflexão binária

Os 1.022 caminhos binários de 1 a 9 dias fecham 54 classes `(n, r)`: cada caminho da classe tem
massa exata `1/C(n, r)` e a soma da classe é 1. O alvo `C(3650, 1825)` tem 1.097 algarismos. O
fechamento condicional usa `r/n` com guarda de suporte e termina com exatamente 1.825
reflexões e `r = 0` nos três modos determinísticos de sorteio (`zero`, `max` e a semente
fixada); a última decisão permanece no suporte, e os modos `zero` e `max` terminam em falha e
sucesso forçados, respectivamente, com 1.825 decisões forçadas cada. A probabilidade direta
de rejeição é `C(3650, 1825)/2^3650 ≈ 0.013206`. O uso de `r/n` com dias não permutáveis é
recusado como `contract-error` (`NON_PERMUTABLE_DAYS`), não como probabilidade publicada.

### Trinta dias

| Variante | Numerador aceito sobre 4³⁰ | Aceite direto | Dia 16 com cuidado | Condicional do dia 16 |
| --- | ---: | ---: | ---: | ---: |
| Sem retratação | 40.703.631.919.100.928 | 3,5305% | 15.931.614.326.658.048 | 39,1405% |
| Com retratação | 263.193.393.090.714.624 | 22,8284% | 166.822.573.841.717.760 | 63,3840% |
| Controle uniforme | 140.692.408.378.589.184 | 12,2031% | 61.219.707.922.939.904 | 43,5132% |

As frações condicionais exatas são `263479773/673163653`, `36202815503845/57116621764478` e
`4283/9843`. Cada variante aceita exatamente **16.378.752** padrões de rotina, dos quais
**7.126.912** têm cuidado no dia 16; o denominador comum é `4^30` =
1.152.921.504.606.846.976. A soma para trás e a propagação para a frente concordam em massa,
contagem, massa do dia 16 e contagem do dia 16 em todas as variantes, com as mesmas massas
publicadas em R14. As três variantes mostram que totais iguais não igualam distribuições: o
condicionado do dia 16 muda 24,24 pontos percentuais entre dois modelos com as mesmas margens.

O estado suficiente guarda dia, contagem de cuidado e escolha de ontem; esta implementação
visita 370 estados na frente e 368 na recorrência reversa por variante, depois de podar por
margem. A implementação original de R14 registrava 558 estados com outra contabilidade; as
massas, contagens e condicionais coincidem com os números publicados.

### F7 e as duas cidades

F7 tem um único titular em cada passo: E no ano 0, B após a transferência do ano 4, B no
retorno do ano 6 e B nos anos 9 e 10; os recibos seguem a ordem das viagens. A tentativa de
segunda venda por E no ano 9, sem reaquisição, é recusada como **erro de contrato**
(`ASSET_NOT_HELD`) embora o balanço populacional continue fechado: o salto de população não
prova posse. Janelas que terminam com F7 em C e começam com F7 em D não se unem; a
impossibilidade provada tem o núcleo `window-1-end:F7=C`, `window-2-start:F7=D` e
`single-holder-at-instant`. A união compatível B/B é publicada. Consultar Vale antes de Porto
ou Porto antes de Vale produz a mesma projeção consolidada e o mesmo hash em
[two-cities.json](<two-cities.json>).

### Saídas distintas

| Saída | Exemplo no oráculo | Publicação |
| --- | --- | --- |
| `valid-candidate` | Década livre (CC), ponte com margens 12/8, janelas B/B | Candidato inteiro: 11 anos da década ou rotina de 30 dias; nunca um prefixo. |
| `proved-impossible` | União A–B, janelas C/D, ponte com cuidado 20 e trabalho 8 | Núcleo mínimo; sem candidato. |
| `inconclusive` | Orçamento de 2 na década A–B ou de 3 estados na ponte impossível | Diagnóstico e orçamento; sem candidato. |
| `contract-error` | Segunda venda de F7, `r/n` com dias não permutáveis, margem 31 | Código e detalhe; sem candidato nem núcleo de âncoras. |

## Limites e reversão

- **Domínio finito.** O oráculo vale para os três controles descritos, não para a vila, para
  cinquenta anos, para planos, gestação ou motores regionais. Ele não escolhe algoritmo de
  produção nem integra `packages/engine`; RET-01 e seguintes farão a integração.
- **Condicional às âncoras.** As massas são a lei direta condicionada às restrições do caso;
  não são estimativas de frequência histórica nem promessa de que uma semente legada reproduza
  a história oculta. Encontrar um candidato (testemunha) não é amostrar a distribuição correta:
  as três políticas com os mesmos quatro caminhos têm massas diferentes, e o teste cego
  permanece em RET-07.
- **Sem modelo nem amostragem estatística.** Não há inferência de modelo, rede, chave ou
  relógio. O único sorteio é o verificador determínistico de suporte da reflexão; as massas do
  oráculo são exatas e não dependem de amostras.
- **Contabilidade de estados.** Ver a nota de 370/368 estados acima; a igualdade exigida é a
  das massas, contagens e condicionais, verificada nas duas direções.
- **Preservação.** Nenhuma campanha publicada, cenário, ouro, coorte ou evidência anterior é
  reescrita. O contrato para APR-01 entrega âncoras, classes, suporte, proveniência e exemplos
  impossíveis, sem preencher lacunas com prosa ou ajuste no último estado.
- **Reversão.** Reverter o PR remove `eval/reconstruction/oracle/`,
  `scripts/eval/reconstruction/` e os links e scripts acrescentados nos documentos; nenhum
  dado de campanha, regra do motor ou formato existente muda.
