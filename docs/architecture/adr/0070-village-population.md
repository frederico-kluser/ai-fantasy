# ADR 0070 — Gerar a população e medir a exposição por identidade

- **Status** Proposto
- **Data** 2026-12-22
- **Relacionado** VIL-01, [fundação](<../../engineering/village-foundation.md>),
  [demografia](<0067-village-demography.md>), [avaliação](<../../engineering/village-performance.md>)

## Contexto

A faixa de 100 a 300 rege a fundação. O elenco de fala de um encontro tem outro limite.
Dois moradores homônimos podem trabalhar no mesmo local. Reunir um grupo na praça
exige apenas capacidade, permissão, presença e atenção válidas. Uma consulta de personagem
precisa de dados próprios mesmo quando o inspetor tem acesso ao documento inteiro.

## Decisão

Uma entrada fechada fixa totais, faixas, recursos, versão e chave. O perfil 1
constrói um único documento da campanha com os estados de LAR e VID, referências por ID,
recibos endereçados e direitos desde a abertura. Cada incompatibilidade tem um diagnóstico.
Ao reabrir a fundação, gerar novamente a partir da entrada e comparar todos os campos.
Essa verificação também cobre saldos, papéis e ofertas conhecidas. A consulta pessoal
devolve apenas a ficha do morador e suas cópias de ofertas.

Identificar o bloco pela entrada e pelas versões de origem. O censo herda esse bloco
em todos os cortes e ramos. As partições de avaliação são atribuídas por bloco.
Processar os fatos de fronteira por instante e identidade, apurar o pico depois de cada
instante completo e acumular pessoa-segundos inteiros antes da divisão em dias.

## Consequências

Os manifestos permitem variar a composição antes de abrir a vila. O perfil uniforme
usado nos exemplos simplifica a checagem e exige amostras mais diversas para extrapolar.
O verificador custa uma geração e uma comparação. Só se aplica ao estado inicial.
A análise posterior depende de recibos do motor. As regras de concepção, morte,
trabalho e trânsito continuam nas respectivas autoridades.
