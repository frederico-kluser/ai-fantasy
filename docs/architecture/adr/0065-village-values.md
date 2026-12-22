# ADR 0065 — Preservar motivos pessoais e pontuar benefícios uma vez

- **Status** Proposto
- **Data** 2026-12-22
- **Relacionado** PSI-05, [direção da vila](<0033-village-and-world.md>),
  [moradia](<0048-village-housing-rights.md>),
  [formação](<0059-village-traits.md>), [R06](<../../studies/AI-Fantasy-Pesquisa.md#r06--quando-uma-necessidade-deve-ceder-a-outra>)
  e [R07](<../../studies/AI-Fantasy-Pesquisa.md#r07--o-que-a-pessoa-sabe-e-o-que-a-leva-a-agir>)

## Contexto

Uma aliança pode ser barata e insubstituível para seu dono. A venda de
uma casa pode deixar lembranças duradouras. Um mesmo ato de cuidado pode
aparecer com dois nomes em uma projeção e favorecer artificialmente uma
alternativa. Esses erros atravessariam a moradia, o lazer e o orçamento.

## Decisão

1. Derivar um histórico por pessoa e alvo com eixos separados de troca,
   utilidade, apego, dever, identidade, confiança e raiva. Exigir evidência
   pessoal no instante de cada experiência e consultar apenas o passo fixo
   de empatia já efetivo. Propriedade e situação da pessoa são consultadas
   nos livros responsáveis por elas.
2. Calcular a pontuação de cada alternativa em um período explícito e
   agrupar seus efeitos por beneficiário e dimensão. Exigir unicidade da
   causa no grupo antes de aplicar saturação, peso e supressão.
3. Preservar o custo residual e a quebra da promessa em campos separados.
   Os consumidores recebem o diagnóstico anterior à escolha, sem alterar
   o livro de experiências ou consumir sorteios.
4. Usar o [perfil v1](<../../engineering/village-values.md>) como hipótese
   sintética. As diferenças da partilha conferem a aritmética da projeção.
   Uma preferência real ou um efeito histórico exigem outra evidência.

## Consequências e reversão

A avaliação é reproduzível a partir do arquivo, do diário e da formação.
O custo cresce com as projeções necessárias para recuperar cada recibo.
Uma revisão de origem pode invalidar os aliases e exige nova verificação.
A disponibilidade de uma opção e a previsão de seus resultados ficam com
os consumidores. Para reverter, retirar a leitura e a pontuação juntas e
preservar o diário e os livros originais com o leitor v1. O
[ensaio](<../../evaluation/2026-12-22-psi-05-village-values.md>) registra a
referência de reprodução.
