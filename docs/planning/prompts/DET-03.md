# DET-03 — Endereçar sorteios pelo significado do evento

[Etapa 03 · Resolver o tempo e os eventos com resultado reproduzível](<../../../ROADMAP.md#det>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 019 de 136.
- **Pré-requisito** — [DET-02](<DET-02.md>) integrada e comprovada.
- **Branch** — `feat/det-03-address-random-draws`.
- **Título do PR** — `feat(det): address random draws`.
- **Área prevista** — `crates/schema`, `kernels/time`, `kernels/events`.

## História e escopo

Quem retoma a campanha precisa obter o mesmo futuro quando repete as mesmas entradas, ainda que mude a divisão em lotes.

- **Entrada** — Chave da campanha, domínio, momento, entidade, origem da escolha e faixa de saída.
- **Entrega** — Valor, endereço completo, número de tentativas e causa de eventual recusa.
- **Referências** — [Tempo](<../../engineering/village-time.md>) · [Sorteios](<../../engineering/village-draws.md>) · [Disputas](<../../engineering/village-transactions.md>).

## Funcionamento

Portar os vetores inteiros do protocolo de sorteios para o dispositivo. Codificar domínio, propósito, identidade, instante, causa, posição e tentativa sem sobreposição. Versionar a ampliação do endereço para campanhas longas. Reduzir para a faixa por rejeição e sinalizar esgotamento.

## Testes obrigatórios

1. Conferir todas as palavras dos vetores herdados no perfil compatível.
2. Inserir uma consulta e um sorteio de busca privada e preservar a próxima escolha pública.
3. Forçar rejeições até o último limite e produzir esgotamento diagnosticado.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada vetor tem a saída exata prevista e endereço recuperável. Duas entidades de páginas distintas nunca compartilham endereço por truncamento.
- [ ] Nenhum sorteio depende da fila física, da ordem de observação ou do contador de outro domínio.
- [ ] Uma tentativa privada adicional não altera o endereço nem o valor do próximo sorteio de decisão do morador.

## Evidência e retomada

Publicar catálogo e exemplos de empacotamento. Em colisão, criar versão de endereço e recusar a mistura com campanhas anteriores.

**Bloqueio.** Qualquer pendência em `DET-03` impede [DET-04](<DET-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
