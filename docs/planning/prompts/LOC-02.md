# LOC-02 — Separar trajetórias detalhadas e perfis regionais

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 098 de 136.
- **Pré-requisito** — [LOC-01](<LOC-01.md>) integrada e comprovada.
- **Branch** — `feat/loc-02-freeze-regional-training-sets`.
- **Título do PR** — `feat(loc): freeze regional training sets`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Trajetórias de treinamento da vila, identificadores de linhagem e datas de corte.
- **Entrega** — Perfis versionados por escala e partições de ajuste e avaliação sem vazamento temporal.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Coletar as transições de vilas simuladas pela GPU em blocos independentes. Calcular resumos permitidos na entrada e alvos que só existem após o intervalo. Separar famílias de sementes e localidades entre ajuste e avaliação. Congelar o perfil ligado à campanha sem treino durante o avanço.

## Testes obrigatórios

1. Retirar campos futuros da entrada e apontar sua origem em auditoria.
2. Colocar um ramo irmão nos dois conjuntos e recusar a divisão.
3. Atualizar o perfil disponível e reabrir a campanha com os parâmetros antigos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda entrada é observável na data de previsão e nenhuma linhagem atravessa partições.
- [ ] O manifesto contém versões, domínio de uso e reversão e a campanha aberta conserva o perfil original.
- [ ] Uma campanha antiga reabre com o perfil original mesmo depois que um perfil candidato mais recente se torna disponível.

## Evidência e retomada

Publicar linhagens e tabela temporal de atributos. Em vazamento, invalidar a amostra de avaliação e formar outra antes de ajustar.

**Bloqueio.** Qualquer pendência em `LOC-02` impede [LOC-03](<LOC-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
