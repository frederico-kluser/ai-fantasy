# Ensaiar a decisão da aprendiz

Os [controles registrados](<../../../docs/engineering/village-plans.md>)
cobrem o horizonte de uma hora a partir do segundo 86.400. O cenário
usa o diário pessoal de MEN-02, cinco relatos de PSI-02, uma conta
individual com 20 moedas e uma ferramenta. O serviço inicial dura
120 segundos. O segundo exige a aprendizagem do primeiro e mais
600 segundos. A consulta à oficina pede uma versão favorável da
proposição 7.

## Controles

- Enumerar os seis números possíveis de apoios favoráveis entre
  cinco relatos. Por contagem direta somar 8 por êxito e −2 por
  recusa, dividir por cinco e comparar com 3 e zero.
- Com três apoios, reduzir o orçamento de seis para cinco nós.
  Conferir a perda de um ponto pela falta da última resposta.
- Oferecer a notícia só a outra pessoa. Comparar os dois mundos
  antes da entrega. No segundo 86.460, entregar a correção ao
  titular e conferir a liberação das reservas.
- Em cópias da aceitação, concluir o curso, receber uma recusa
  ou terminar a encomenda. Conferir registros, custo de duas
  moedas e restauração da ferramenta em cada encerramento.

## Reprodução

Na raiz, com Node 24 e um trabalhador, executar sem chave de modelo.

```bash
npx vitest run --project engine src/village/plans.test.ts --maxWorkers=1
node scripts/eval/village-plans.ts
```

A [medição](<../../../docs/evaluation/2026-12-22-men-06-village-plans.md>)
registra o custo da bateria sintética. O tempo de parede é externo
ao motor. A função privada usa somente inteiros.

## Controle adicional de descoberta na tentativa

Depois de conferir a revisão por notícia, reter a conversa por toda a
aula também. Nos dois mundos, exigir os mesmos resultados privados,
reservas e pagamentos até a encomenda. Entregar o acesso corrente
somente na tentativa da segunda etapa no segundo 87.120. Nesse ponto,
a oficina aberta permite concluir e a fechada leva ao abandono. Cada
ramo conserva as duas moedas pagas e devolve a ferramenta.
