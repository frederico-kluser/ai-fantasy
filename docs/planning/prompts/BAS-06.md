# BAS-06 — Continuar uma base por sessões independentes

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 118 de 136.
- **Pré-requisito** — [BAS-05](<BAS-05.md>) integrada e comprovada.
- **Branch** — `feat/bas-06-open-shared-base-branches`.
- **Título do PR** — `feat(bas): open shared base branches`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Pacote somente leitura, identidade do ramo e área para alterações.
- **Entrega** — Sessões independentes com deltas portáteis e exportação autônoma verificável.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Montar páginas da base por leitura e criar área de escrita por sessão. Vincular cada camada incremental à raiz e revisão de partida. Exigir posse exclusiva para cada escritor. Permitir salvar deltas e reconstruir um pacote autônomo sem a pasta de origem.

## Testes obrigatórios

1. Abrir duas sessões da mesma base e mudar um contrato apenas na segunda.
2. Mover a base e reatar um delta por identidade, recusando raiz incorreta.
3. Exportar o ramo completo e avançá-lo isoladamente em processo novo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A base permanece byte a byte intacta. Cada delta reabre com a raiz correta e nenhuma decisão migra entre sessões.
- [ ] O ramo autônomo e o incremental têm agenda, fatos e futuro equivalentes sob as mesmas entradas.
- [ ] A camada incremental recusa uma base de conteúdo diferente mesmo que o nome e o local do arquivo coincidam.

## Evidência e retomada

Guardar inventário de páginas novas e herdadas e recibos do primeiro ano adicional. Corrigir a associação de raiz antes de compartilhar cópias.

**Bloqueio.** Qualquer pendência em `BAS-06` impede [BAS-07](<BAS-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
