# ADR 0026 — Pesar ecos com a evidência do autor

- **Status** — Proposto em DIA-01
- **Data** — 2026-12-17
- **Relacionado** — ADR 0017, ADR 0023, S04, S07

## Contexto

A penalidade das últimas seis ações incide sobre o par ato e tópico. Ela pode
alcançar um reconto a outra pessoa. Outra fonte de concentração é a presença
do mesmo rótulo várias vezes entre os cinco finalistas. A repetição da
alternativa equivale a várias entradas no mesmo sorteio.

## Decisão

Para um `TELL` sobre um episódio, o autor recupera a raiz seguindo até oito
referências a relatos anteriores, limitadas ao que suas próprias cópias
permitem detalhar. Uma entrega conta como confirmada quando o autor já contou
essa versão da mesma raiz a um destinatário nominal nos últimos 48 ticks da
mesma fatia. A versão discriminada pela regra inclui a marca da mentira do
próprio autor e a pessoa culpada em seu relato. Relatos anteriores endereçados
ao grupo ficam sem confirmação individual. As cópias privadas do ouvinte
ficam fora da decisão do autor.

O ajuste acrescentado é `−truncar(900 × ouvintes com entrega confirmada / ouvintes atuais)`.
O rastro do relato registra raiz, audiência, ouvintes com entrega confirmada e
ajuste. A regra de seis atos anteriores continua no cálculo com seu termo
próprio. Cobranças e avisos sem raiz recuperável continuam pelas regras existentes.

Antes de limitar a lista a cinco, o ranking agrupa rótulos integralmente
iguais. O candidato de maior utilidade representa o grupo, inclusive quando
um caminho de construção reconhece a obrigação de resposta. Empates mantêm
a ordem do ranking. Tons, alvos, intensidade e versões efetivamente diferentes
continuam como alternativas.

## Consequências

- Uma correção em que o autor altera a atribuição deliberada recebe a mesma
  oportunidade inicial de um relato. A comparação de versões sinceras que
  venham de crenças diferentes requer o registro de revisão de crença em MEM-02.
- Deixar a audiência de grupo sem confirmação individual conserva possíveis
  avisos úteis. A cobertura de ecos pode ser menor em conversas com muitos
  atos dirigidos ao grupo.
- A escolha agrupada libera espaço no conjunto de cinco. Ela também pode alterar
  os pesos relativos do sorteio para as alternativas que já estavam nesse grupo.
- O protocolo do motor muda para preservar o replay por revisão.

## Alternativas consideradas

- **Agrupar por ato e alvo** — aumentaria diversidade de atos com perda de
  diversidade de tom e de versão.
- **Usar a cópia atual de cada ouvinte** — teria mais cobertura, ao custo de
  conceder ao autor informações privadas da outra pessoa.
- **Forçar um novo tópico** — reduziria repetição, ao custo de descartar
  cobranças ou tentativas de distribuir uma notícia.

## Verificação

Compare a mesma versão para dois ouvintes, um com entrega observada e outro
sem registro dessa entrega. Troque apenas a memória privada do terceiro.
Verifique a referência a um relato anterior e uma versão deliberadamente
diferente. Compare o ranking com duas construções do mesmo rótulo.

## Referências

- [Modelo de simulação e decisão](<../simulation-model.md#10-decisão-escolher-o-ato>)
- [DIA-01](<../../../ROADMAP.md#dia-01>)
