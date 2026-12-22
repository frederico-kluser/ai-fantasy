# ESC-01 — Representar fronteiras, países e jurisdição

[Etapa 14 · Ampliar de regiões a países e planeta](<../../../ROADMAP.md#esc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 105 de 136.
- **Pré-requisito** — [LOC-08](<LOC-08.md>) integrada e comprovada.
- **Branch** — `feat/esc-01-govern-overlapping-territories`.
- **Título do PR** — `feat(esc): govern overlapping territories`.
- **Área prevista** — `kernels/scales`, `kernels/politics`, `crates/page-store`.

## História e escopo

Quem alterna entre população global e uma família precisa reconhecer o mesmo tempo, as mesmas pessoas fixadas e os mesmos fluxos.

- **Entrada** — Territórios, intervalos de controle, competências e reivindicações administrativas.
- **Entrega** — Livro de jurisdições, representação censitária única e posições de cobrança.
- **Referências** — [Perfis de escala](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fontes e limitações](<../research-findings.md>).

## Funcionamento

Relacionar unidades territoriais, funções delegadas, população, cobrança e autoridade de fato por intervalo. Distinguir administração, propriedade e soberania. Modelar fronteiras disputadas sem duplicar território no censo. Decidir competências por regra temporal explícita.

## Testes obrigatórios

1. Duas autoridades reivindicam um distrito e o censo global conta seus moradores uma vez.
2. Transferir cobrança a outra jurisdição sem recriar contratos.
3. Consultar antes e depois da divisão de uma região e reconciliar os totais.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Cada território possui uma contribuição censitária única por instante. Sobreposições são rastreáveis por função e vigência.
- [ ] Uma mudança de jurisdição preserva identidades, prazos e obrigações independentes.
- [ ] Dividir uma região não altera o total dos dois sucessores no instante de corte, descontados apenas fluxos explicitamente simultâneos.

## Evidência e retomada

Publicar mapa lógico e critérios de atribuição. Corrigir a função de consolidação se houver dupla contagem.

**Bloqueio.** Qualquer pendência em `ESC-01` impede [ESC-02](<ESC-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
