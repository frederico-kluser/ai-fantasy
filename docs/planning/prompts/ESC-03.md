# ESC-03 — Simular acordos, conflitos e efeitos materiais

[Etapa 14 · Ampliar de regiões a países e planeta](<../../../ROADMAP.md#esc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 107 de 136.
- **Pré-requisito** — [ESC-02](<ESC-02.md>) integrada e comprovada.
- **Branch** — `feat/esc-03-resolve-interstate-relations`.
- **Título do PR** — `feat(esc): resolve interstate relations`.
- **Área prevista** — `kernels/scales`, `kernels/politics`, `crates/page-store`.

## História e escopo

Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

- **Entrada** — Compromissos bilaterais, recursos, atribuições políticas e mercadorias em trânsito.
- **Entrega** — Efeitos conciliados de acordos, rupturas e paz em territórios e famílias.
- **Referências** — [Perfis de escala](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fontes e limitações](<../research-findings.md>).

## Funcionamento

Modelar diplomacia, ruptura, mobilização, deslocamento, perdas e paz por compromissos coletivos e recursos disponíveis. Ordenar eventos bilaterais na GPU, separar anúncio e cumprimento e propagar efeitos a fluxos e residentes. Conservar compromissos humanitários e civis registrados no perfil.

## Testes obrigatórios

1. Assinar um acordo e atrasar a primeira entrega sem creditar recursos inexistentes.
2. Fechar rota de fronteira com carga em trânsito e localizar o destino resultante.
3. Celebrar paz e preservar perdas e compromissos anteriores.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Uma decisão bilateral produz efeitos compatíveis nos dois países e em cada localidade envolvida.
- [ ] Toda perda material ou demográfica tem evento e unidade próprios e nenhum estoque é gasto duas vezes.
- [ ] A carga de uma rota fechada continua identificada em trânsito, redirecionada ou liquidada por fato explícito.

## Evidência e retomada

Entregar os livros dos dois lados e efeitos por coorte. Reabrir o compromisso que divergir no primeiro limite de fronteira.

**Bloqueio.** Qualquer pendência em `ESC-03` impede [ESC-04](<ESC-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
