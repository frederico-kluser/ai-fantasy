# Ciclo de vida, aniversários e fundadores sem data

Este diretório guarda o caso reproduzível de VID-01. O contrato é a
[especificação dos estágios de vida](<../../../docs/engineering/village-life-stages.md>);
a decisão estrutural, o
[ADR 0044](<../../../docs/architecture/adr/0044-village-life-stages-and-functional-capacity.md>).

O script [scripts/eval/village-life.ts](<../../../scripts/eval/village-life.ts>)
constrói uma campanha sintética com três moradores e usa apenas a API pública de
`@ai-fantasy/engine`:

- **Morador 0, nascimento exato.** Nasceu 17 anos antes da época; o décimo oitavo
  aniversário cai no dia 365, dentro de uma janela de encontro aberta entre os dias 360 e
  370. A janela lista o aniversário e a transição para a etapa `ADULT` no mesmo instante
  (31.536.000 s), e o avanço no aniversário e no fim do encontro registra a transição uma
  única vez.
- **Morador 1, fundador sem data detalhada.** A fundação declara o intervalo explícito
  `[-1.261.440.100, -1.261.439.900]` e nenhum instante de nascimento. A criação grava o
  intervalo e uma única imputação `MIDPOINT` em `-1.261.440.000`; a idade na época é 40
  anos com certeza `APPROXIMATE`, e o aniversário e a transição para o passo 9 também são
  `APPROXIMATE`.
- **Morador 2, fundador sem data.** A fundação declara apenas a posição funcional inicial
  (`ADULT`, passo 7). A idade é desconhecida, nenhum aniversário ou transição é inventado e
  o estado continua sem data individual.

O script compara o avanço contínuo com cortes em 365, 4.745 e 18.250 dias: o estado, as
transições e o hash canônico coincidem. A ida e volta por JSON pelo esquema público
preserva o estado. Nenhum passo usa relógio, rede, chave ou modelo.

## Executar

```bash
node scripts/eval/village-life.ts
npx vitest run --project scripts scripts/eval/village-life.test.ts
npx vitest run --project engine src/village/life.test.ts
```

Saída observada em 2026-12-19 (hash `7a302b71ce1e82f0`):

| Observação | Valor |
| --- | --- |
| Moradores | 3 |
| Eventos na janela do encontro (morador 0) | aniversário do ano 2 e transição para `ADULT`, ambos em 31.536.000 s |
| Transições após o encontro (morador 0) | 1, etapa `ADULT`, cuidado `NONE` |
| Idade do fundador aproximado na época | 40 anos, `APPROXIMATE` |
| Transição do fundador aproximado | passo 9, `APPROXIMATE` |
| Idade do fundador sem data | desconhecida (`null`) |
| Eventos e transições do fundador sem data | 0 e 0 |
| Paridade entre avanço contínuo e em cortes | verdadeira |
| Ida e volta canônica por JSON | verdadeira |
| Hash canônico final | `7a302b71ce1e82f0` |

A paridade é a igualdade exata do hash FNV-1a de 64 bits da serialização canônica do
estado, não uma medida de tempo de parede. O caso é sintético e não mede a calibração das
hipóteses de idade, cuidado ou capacidade.
