# ADR 0101 — Separar a criação de mundos da execução local

**Direção aceita pelo mantenedor em 01/01/2027.** A implementação e as provas estão pendentes. Ver as [decisões D-56 a D-59](<../../planning/decisions.md#sociedade-viva-para-jogos>) e o [roteiro de execução](<../../../ROADMAP.md#dag>).

## Contexto

O autor precisa testar se um mundo se comporta como imaginou. Quem recebe esse mundo deve poder continuar sua história localmente, com todos os sistemas ativos. Em campanhas longas, o jogador pode preferir limitar o espaço em disco e abrir mão de voltar a certas datas.

## Decisão

### Criação e validação

O gerador interno traduz as escolhas do autor em parâmetros por meio de opções predefinidas, fórmulas e faixas explícitas. Autoria, geração, calibração e execução funcionam sem IA. A mesma versão das regras, com a mesma semente e os mesmos parâmetros, deve produzir o mesmo mundo.

A calibração só ajusta parâmetros autorizados pelo autor e respeita as faixas e o número de tentativas definidos de antemão. A validação independente usa casos que ficaram fora do ajuste e informa quais objetivos foram atendidos. Uma crise intencional, por exemplo, pode exigir escassez de alimentos. Todos os sistemas permanecem ativos durante a criação, os testes e a partida.

### Distribuição e partida

O autor compartilha o mundo inteiro em um pacote executável com o estado inicial calibrado, o servidor local e a API de jogo. As regras matemáticas ficam fixas. Uma decisão política pode alterar um imposto conforme essas regras. A API oferece consultas e ações permitidas pelas regras daquele mundo. O motor valida as ações e resolve suas consequências. O pacote exclui o gerador e as ferramentas de edição, recalibração e exportação de partes do mundo.

A unidade de compartilhamento é o mundo completo. Essa escolha de produto não garante proteção contra extração de dados na máquina do jogador nem altera a licença MIT do código.

### Histórico e limite de disco

O histórico integral é o padrão. O jogador pode escolher um limite de disco e ativar o modo adaptativo. A [D-58](<../../planning/decisions.md#sociedade-viva-para-jogos>) altera a D-52 e o [ADR 0097](<0097-living-society.md#história-e-interação>) apenas quanto à retenção de detalhes antigos nesse modo. A simulação continua registrando os acontecimentos quando ocorrem, inclusive longe do jogador.

O modo adaptativo pode resumir registros antigos. Preserva o presente e tudo que ainda pode influenciar o futuro, incluindo memórias, tradições, livros, dívidas e ações pendentes. Com as mesmas entradas futuras, os dois modos devem produzir os mesmos acontecimentos. Uma consulta informa quando faltam detalhes e nunca inventa o passado.

O jogador deve saber a partir de qual data ainda pode abrir um ramo. Perder os registros necessários para voltar a uma data é irreversível. Aumentar o limite depois não recupera esses registros. Se o conteúdo indispensável não couber, o motor interrompe o avanço, preserva o último estado confirmado e informa o motivo.

## Consequências e verificação

Separar autoria e partida permite jogar sem as ferramentas de criação. Guardar toda a história preserva as opções de retorno e aumenta o uso de disco. Para verificar as duas escolhas, os testes devem cobrir três situações.

1. Repetir a geração sem IA, conferir os limites da calibração e avaliar o resultado em casos inéditos.
2. Abrir o pacote em outra instalação, realizar uma ação permitida e verificar que a API não oferece edição, recalibração, geração ou exportação parcial.
3. Comparar as mesmas decisões futuras nos dois modos depois de resumir o passado. Conferir a primeira data disponível para abrir um ramo, a recusa de uma data anterior e a parada segura com espaço insuficiente.
