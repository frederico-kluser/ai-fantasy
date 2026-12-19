# Verificação dos sorteios endereçados da vila

**2026-12-19 · TEM-02.** Relatório da extensão versionada do sorteador e dos
vetores de referência. A especificação é
[sorteios endereçados](<../engineering/village-draws.md>); o ADR,
[0035](<../architecture/adr/0035-village-addressed-draws.md>); os vetores,
[eval/village/draws/reference.json](<../../eval/village/draws/reference.json>).
Nenhum caso depende de rede, chave, relógio real ou modelo.

## Resultado

Os testes do motor em `packages/engine/src/village/` passam (31 testes do
TEM-02), assim como o teste de referência em
`scripts/eval/village-draws.test.ts` (4 testes). O vetor da API pública foi
atualizado com as novas funções. O gerador reproduz três vetores publicados do
Random123 e um vetor do oráculo `BigInt`; 4.096 palavras Philox, 2.048
endereços e 1.024 sorteios foram comparados com o oráculo independente sem
divergência.

## Casos verificados

| Caso | Entrada sintética | Resultado verificado |
| --- | --- | --- |
| Vetores conhecidos | Contador e chave nulos, todas as palavras `ffffffff` e dígitos de pi | Saídas do Random123 KAT: `6627e8d5…`, `408f276d…` e `d16cfe09…`. |
| Ordem de iteração | Quatro endereços sorteados em ordem e ao contrário | Livro canônico e recibos idênticos. |
| Leitura passiva | Pré-visualização do mesmo endereço duas vezes | Mesmo recibo, sem consumir nada. |
| Busca privada | Domínio `PRIVATE_SEARCH` no mesmo segundo e propósito | A chuva compartilhada não muda; repetir o pedido é idempotente. |
| Par controlado | Mesma chave e mesma chuva por bacia/dia; decisão privada diferente | A chuva é idêntica nos dois lados. |
| Ramificação e proposta rejeitada | Leitura, busca privada e endereço de versão futura na outra ponta | A chuva comum permanece igual; a versão futura é recusada. |
| Limites do endereço | Campos no máximo, vizinhos e tentativas 0 e 63 | Contadores distintos; campo acima da largura é `ADDRESS_OVERFLOW`. |
| Rejeição | Primeira palavra acima do teto, limite 1 e limite 64 | Limite 1 devolve `REJECTION_LIMIT_EXCEEDED`; limite 64 aceita na terceira palavra. |
| Escolha ponderada | Pesos `[0, 3, 0, 5]` em 128 posições | Só índices 1 e 3; suporte `[1, 3]` e massa 8 no recibo. |
| Repetição e conflito | Mesmo pedido duas vezes e limite diferente no mesmo endereço | `first: false` com o mesmo recibo; limite diferente é `DRAW_CONFLICT`. |
| Próximo endereço | Posição 65.535 | `nextAddress` nulo; o sorteio do limite continua válido. |

## Limites

Os testes não medem custo por chamada, independência estatística dos domínios
nem a qualidade social das escolhas. O perfil cobre 32 bits de segundo (cerca
de 136 anos) e 32 bits de entidade; um domínio maior exige versão nova. O sorteio
do modo de conversa e seus oito fluxos não foram alterados. A persistência dos
recibos e a agenda pertencem a ARQ-02/ARQ-03 e TEM-03.

## Reprodução

```bash
npx vitest run packages/engine/src/village
npx vitest run scripts/eval/village-draws.test.ts
npm run lint
npm run typecheck
```
