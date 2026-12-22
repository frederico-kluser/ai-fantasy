# ADR 0054 — Preservar a origem dos lotes e a identidade dos bens singulares

- **Status** Proposto
- **Data** 2026-12-22
- **Decisores** @frederico-kluser
- **Relacionado** ECO-01, [R10](<../../studies/AI-Fantasy-Pesquisa.md#r10--estoques-poder-de-compra-e-controle-do-moinho>),
  [livros](<0043-village-ledgers.md>), [moradia](<0048-village-housing-rights.md>),
  [contrato econômico](<../../engineering/village-economy.md>)

## Contexto

O livro de LAR-04 prova quantas unidades há em uma conta. Para apurar a
perda de uma safra precisamos saber de que raízes saíram essas unidades.
Uma família pode emprestar a ferramenta cujo título partilhou. Registrar
cada cota como ferramenta ou copiar um título de imóvel para outro registro
permitiria vender o mesmo objeto duas vezes.

## Decisão

1. Reconstituir uma projeção no segundo pedido a partir de uma abertura
   conciliada com o livro e de fatos ordenados por instante e identificador.
   Rejeitar campos desconhecidos, referências inválidas, reutilização de ID
   e inconsistências, sem publicar o rascunho da consulta.
2. Usar uma unidade por recurso físico. Fracionar ou reunir lotes com os
   mesmos atributos físicos, temporais e contábeis conserva uma lista de
   porções ordenada pela raiz de origem. Cada baixa leva as porções a um
   destino explícito no livro e no histórico. A ordem por ID permite
   reconstruir a baixa mesmo depois de várias fusões.
3. Conservar o ID da ferramenta durante o uso, o reparo e a transmissão
   de cotas. A custódia autoriza empréstimo temporário e manutenção.
   A manutenção consome tempo e peça livre. Só a conservação muda na
   ferramenta. As 10.000 cotas representam o título inteiro.
4. Separar a autorização de seu cumprimento. Cada liquidação verifica o
   estado do bem e usa um documento uma vez. Uma partilha é recebida com
   cedente e beneficiário definidos. As normas sucessórias pertencem a
   ECO-07 e ECO-08. Negociação e preços pertencem às etapas de mercado.
5. Identificar cada imóvel pelo lugar e consultar LAR-05 no instante
   solicitado. O leitor recebe os direitos vigentes sem datas de efeitos
   posteriores. Uma pessoa sabe de uma mudança conforme a notícia recebida.

## Consequências

As perdas fecham por origem, inclusive após a separação de um lote misto.
Transferências e perdas respeitam saldos reservados. O histórico conserva
autoria, conservação anterior e os títulos sucessivos. A leitura é pura.

A reconstrução reaplica o prefixo do diário e produz cópias de livro nas
baixas. O custo depende do histórico e do tamanho do livro. O perfil
pequeno serve de referência para uma futura leitura por checkpoint.
Um código que pratique uma transferência fora desse diário precisa
conciliar os lotes com o livro antes de usar esta projeção.

## Alternativas consideradas

Um saldo único por recurso impediria explicar perdas por origem. Uma
ferramenta por cotista multiplicaria a capacidade de produção. Regravar o
título da casa no catálogo abriria duas fontes para o mesmo direito. Uma
troca de ID no reparo apagaria a relação com o bem herdado.

## Verificação e reversão

O [ensaio sintético](<../../../eval/village/economy/README.md>) compara
quantidades, perdas, direitos antes e depois da partilha e venda, reparo,
repetição de autorização e mistura incompatível. Se uma duplicação surgir,
recusar o prefixo no primeiro fato conflitante, conservar a abertura e
repetir o ensaio. Uma reversão retira o leitor, a API e os controles
desta versão por PR sem alterar os livros de origem.
