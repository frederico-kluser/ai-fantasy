# E1 — retratação privada de um pagamento

O [gerador do cenário](<../../../scripts/eval/village-claims.ts>) usa
dados sintéticos e nenhum sorteio. Rode na raiz, com Node 24 e dependências
instaladas.

```bash
node scripts/eval/village-claims.ts
```

No último segundo do dia 15, em 1.295.999 s, o arquivo registra um
pagamento de 7. A testemunha 0 informa dez vezes a versão 1 ao irmão B
e uma vez a C. Os dois reconhecem a testemunha. A proposição é 7, a
importância e a confiança iniciais são zero. Em 1.296.000 s, o controle
continua sem retratação e a variante entrega apenas a B uma retirada de
apoio à primeira mensagem. O caso isola a comunicação privada de E1.
A [LAR-07](<../../../docs/planning/prompts/LAR-07.md>) inclui as escolhas
de rotina e as demais combinações do mês.

O controle deve terminar com as duas versões aceitas. Na variante, B
fica em dúvida e C conserva a versão 1. A origem técnica é única. A
reabertura valida o arquivo e os documentos v1 de alegações e impressões,
recupera o recibo 1 de B e reaplica a entrega. Devem coincidir os hashes
dos prefixos, das leituras finais contínua e retomada, da leitura de C e
dos fatos nas duas condições.

Consulte a [regra de revisão](<../../../docs/engineering/village-claims.md>)
e o [relatório](<../../../docs/evaluation/2026-12-22-psi-02-village-claims.md>).
