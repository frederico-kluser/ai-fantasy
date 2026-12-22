# SAV-06 — Conter o crescimento do arquivo histórico

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 046 de 136.
- **Pré-requisito** — [SAV-05](<SAV-05.md>) integrada e comprovada.
- **Branch** — `feat/sav-06-compact-retained-history`.
- **Título do PR** — `feat(sav): compact retained history`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Raízes válidas, leitores vivos, política de retenção e estimativa de espaço temporário.
- **Entrega** — Arquivo compactado verificável e inventário de páginas elegíveis para liberação.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Planejar compactação a partir de todas as raízes válidas, leitores, cópias e ramos. Consolidar páginas sem perder autoria, agenda ou evidência observável. Medir espaço temporário antes de escrever. Validar o arquivo reconstruído antes de liberar qualquer geração antiga autorizada.

## Testes obrigatórios

1. Compartilhar uma página entre três ramos e compactar apenas um.
2. Interromper após copiar metade dos segmentos e reabrir a geração original.
3. Consultar o mesmo fato antigo e o próximo vencimento antes e depois.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] A compactação conserva o resultado das consultas históricas, continuidade e selos de todas as raízes retidas.
- [ ] Só páginas comprovadamente inalcançáveis ficam elegíveis para coleta e o pico em disco respeita a reserva.
- [ ] A revisão compactada responde à consulta mais antiga retida e à mais recente com os mesmos resultados de origem.

## Evidência e retomada

Entregar conjunto alcançável, bytes vivos e pico temporário. Em incerteza sobre uma referência, preservar a geração e refazer a análise.

**Bloqueio.** Qualquer pendência em `SAV-06` impede [SAV-07](<SAV-07.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
