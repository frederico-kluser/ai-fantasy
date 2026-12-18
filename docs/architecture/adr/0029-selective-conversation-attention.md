# ADR 0029 — Distribuir a atenção em conversas próximas

- **Status** — Proposto em GRP-02
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0023, ADR 0025, S06, PR 77

## Contexto

A geometria mede se uma fala alcança cada pessoa. Quando duas conversas
se cruzam, alguém pode ouvir a voz e acompanhar só parte do conteúdo. Uma
pessoa também pode mudar a posição para falar com discrição.

## Decisão

O interlocutor recente deriva de até 12 atos e dura até 24 ticks. Cada indício
vem de uma troca dirigida que o próprio personagem praticou ou percebeu
diretamente. A presença desse interlocutor mantém a atenção normal. Uma fala
dirigida à pessoa ou ao grupo é uma pista imediata. Um grito ou uma voz que
desperta afeto ou temor de pelo menos 6000 pontos-base também pode interromper
a atenção anterior.

Dentro do alcance físico, quem dá atenção à outra conversa sorteia percepção
parcial com a mesma oportunidade usada na zona de fragmentos. Um sussurro
entre terceiros é tratado da mesma maneira. A ordem de ouvintes e sorteios
continua crescente por id. Quando alguém sai, a cena deixa de oferecê-lo
como interlocutor e de atualizar suas memórias.

O gerador de atos admite um relato reservado quando exatamente o destinatário
pode ouvir o sussurro por inteiro. Se um NPC com um segredo conhecido se
aproxima de um destinatário com confiança de pelo menos 6500, sua primeira
aproximação naquela fatia tenta uma posição adjacente segura. O destino usa o
caminho de menor custo, com limite de seis ticks e desempate pelo índice da
célula. Sem posição disponível, segue a aproximação ordinária. Na próxima
escolha, a cena pode conversar sobre outro assunto ou aguardar uma mudança
de posição. A condição é verificada outra vez antes de propor o relato.

## Consequências

- A percepção de uma fala pode variar entre pessoas à mesma distância. O
  evento disponível a um ouvinte pode indicar a pista que regulou a atenção.
- Afinidade e medo têm limiares calibráveis. A memória recente favorece
  continuidade local e pode atrasar a troca espontânea de assunto.
- A procura curta por privacidade reduz a comparação de caminhos e pode
  deixar escapar posições reservadas que exigem um desvio longo.
- Reverta o PR 77 com as referências de replay correspondentes se a medição
  revelar perda excessiva de compreensão ou regressão de desempenho.
