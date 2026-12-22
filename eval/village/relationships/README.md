# Reencontro após uma promessa · DIL-02

## Protocolo e lista definidos antes do ensaio

Perfil sintético v1 na base `01cbc99`. O relógio marca segundos desde a origem da vila.
O primeiro dia completo termina em T = 86 400. Usar o encontro 19, a fala 0,
as sementes de elenco 11 e cena 23, e a chave da proposta MEN-05 com causa 17.
O morador 4 forma seu juízo sobre 0. O morador 5 só conhece suas próprias entregas.
Cada braço preserva os eventos alheios à intervenção. Congelar as seguintes âncoras
antes de observar resultados.

1. **Promessa cumprida uma vez.** A promessa de 10 moedas em T+10, aceita em T+20,
   pode render 500 pontos de confiança somente no recibo local de uma transferência
   posterior. Comparar o mesmo diário sem recibo, com recibo em T+50 e com repetição.
   Uma segunda transferência, quantia errada, ordem anterior ao aceite, mera declaração
   ou cópia parcial não podem multiplicar o efeito.
2. **Retratação ouvida por uma parte.** Uma versão adversa de 7 chega a 4 e 5 em T.
   Só 4 recebe a retratação em T+1. Mudar apenas a crença local. Preservar o dano
   a partir de T, a dívida do ofendido e o histórico inteiro de 5.
3. **Testemunha reacende conflito.** Comparar aos 31 dias o mesmo par com e sem
   relato novo de outra testemunha identificável. Até o último segundo anterior,
   exigir igualdade. Só a chegada de apoio suficiente na revisão privada pode
   reabrir o conflito. A confiança não sofre segunda perda pelo mesmo motivo.
4. **Recusa e mediação.** A recusa fecha contato até nova decisão do destinatário.
   Em par separado, comparar a mesma fala de um terceiro com canal fechado e
   mediação autorizada pelo destinatário. Esperar permanece disponível. A mediação
   não permite contato direto. Conferir a autorização conjunta em um corte
   fechado. Exigir reciprocidade, rejeitar o lado repetido ou obsoleto e preservar
   a recusa antes que o autor seja avisado.
5. **Perdão e quitação.** Variar apenas o perdão, apenas a execução posterior de
   uma reparação aceita ou ambos. O perdão não repõe confiança. A transferência
   confirmada não implica perdão. A culpa e a resposta tardia vistas pelo autor em
   MEN-05 não alteram a história privada da outra parte.
6. **Reabertura.** Reconstituir a partir dos documentos após passagem por JSON,
   permutar entradas independentes e comparar valores e hashes. Rejeitar
   identificadores ambíguos e impedir segundo uso da mesma operação.

Registrar o primeiro desvio por intervalo de um segundo, a evidência local,
a alternativa de espera e o hash por braço. Medir média e p95 da execução
completa em série, sem modelo, sem rede e sem novo sorteio social. Nenhum
resultado implica calibração ou validade para relações humanas reais.

## Controle de memória acrescentado após a primeira execução

No primeiro ensaio do roteiro, a segunda testemunha havia percebido o fato
em T, com importância zero. PSI-02 retornou `NO_EVIDENCE` ao receptor
após 31 dias. Conservar esse braço. Repetir o par sem e com entrega após
a segunda testemunha conhecer o fato um segundo antes do reencontro,
como no teste de motor original. Fixar essa mudança antes da nova leitura.
Registrar a dúvida, a ausência de reação e a identificação da fonte no braço
recente. Manter as regras e os limiares de PSI-01 e PSI-02.

## Reprodução

Na raiz com Node 24 e as dependências instaladas, execute em série.

```bash
node scripts/eval/village-relationships.ts
npx vitest run --project engine --project scripts src/village/relationships.test.ts scripts/eval/village-relationships.test.ts --maxWorkers=1
```

O [roteiro](<../../../scripts/eval/village-relationships.ts>) recompõe
as [entradas](<../../../scripts/eval/village-relationship-fixtures.ts>).
A opção de espera é `WAIT`. Compare o resultado dos pares e as
assinaturas `final` e `reopened`. O processo registra vinte repetições
depois do aquecimento e usa o 19.º valor ordenado para o p95.
O [relatório](<../../../docs/evaluation/2026-12-22-dil-02-village-relationships.md>)
explica a causa de cada primeira diferença.
