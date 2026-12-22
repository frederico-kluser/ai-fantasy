# SAV-01 — Definir o formato portátil da campanha

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 041 de 136.
- **Pré-requisito** — [POP-08](<POP-08.md>) integrada e comprovada.
- **Branch** — `feat/sav-01-encode-world-pages`.
- **Título do PR** — `feat(sav): encode world pages`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Revisão íntegra, esquema das colunas e limites de leitura e gravação.
- **Entrega** — Especificação binária e arquivos de referência válidos, truncados e incompatíveis.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Separar cabeçalho, catálogo de regras, semente, páginas de componentes, calendário, fatos, agenda e manifesto. Congelar ordem de bytes, versão, limites, somas de integridade e identificadores lógicos. Exportar só intervalos vivos em janelas limitadas. Nunca serializar endereço físico.

## Testes obrigatórios

1. Salvar uma página parcial com uma posição reciclada e recuperar só registros válidos.
2. Trocar alinhamento do buffer em memória e manter a codificação.
3. Inserir comprimento extremo ou versão desconhecida e recusar antes de alocar.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Duas codificações da mesma revisão produzem os mesmos bytes canônicos e todos os campos de continuação estão cobertos.
- [ ] O leitor rejeita intervalos sobrepostos, referências externas inválidas e expansões acima do orçamento.
- [ ] Uma página com posição liberada não expõe os bytes do antigo ocupante ao leitor nem altera o selo canônico.

## Evidência e retomada

Entregar mapa byte a byte e exemplos válidos e truncados. Corrigir o esquema se depender de endereços ou perder campos.

**Bloqueio.** Qualquer pendência em `SAV-01` impede [SAV-02](<SAV-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
