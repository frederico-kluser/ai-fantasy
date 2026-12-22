# GEO-02 — Dividir a grade em blocos com fronteiras exatas

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 026 de 136.
- **Pré-requisito** — [GEO-01](<GEO-01.md>) integrada e comprovada.
- **Branch** — `feat/geo-02-tile-world-coordinates`.
- **Título do PR** — `feat(geo): tile world coordinates`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Dimensões globais, posição da página e política para cada borda.
- **Entrega** — Mapa de vizinhança, bordas de leitura e proprietário único por célula.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Usar coordenadas globais e blocos com bordas de leitura compartilhadas. Derivar vizinhos ordenados por direção e tratar limites abertos, fechados ou periódicos conforme a receita. Atribuir a cada célula um único escritor. Marcar atualização da borda por revisão.

## Testes obrigatórios

1. Enumerar à mão os vizinhos de uma grade 3 por 2.
2. Cortar uma grade 65 por 33 em blocos de 16 e 32 e conferir as bordas incompletas.
3. Recusar borda de revisão antiga antes de combinar páginas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O conjunto de coordenadas é bijetivo e toda fronteira interna tem duas leituras da mesma aresta.
- [ ] Trocar o tamanho do bloco mantém vizinhos e identidade de todas as células.
- [ ] Toda aresta externa segue a política escolhida, sem conectar automaticamente extremos de uma grade fechada.

## Evidência e retomada

Anexar matriz de adjacência e discrepâncias de borda. Corrigir regra de posse antes de gerar relevo.

**Bloqueio.** Qualquer pendência em `GEO-02` impede [GEO-03](<GEO-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
