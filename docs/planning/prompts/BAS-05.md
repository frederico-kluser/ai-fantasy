# BAS-05 — Congelar e conferir a base reutilizável

[Etapa 15 · Produzir um Mundo Base pronto para continuar](<../../../ROADMAP.md#bas>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 117 de 136.
- **Pré-requisito** — [BAS-04](<BAS-04.md>) integrada e comprovada.
- **Branch** — `feat/bas-05-seal-immutable-base`.
- **Título do PR** — `feat(bas): seal immutable base`.
- **Área prevista** — `crates/world-builder`, `crates/archive`, `kernels/history`.

## História e escopo

Quem pedir uma história pré-simulada precisa abrir a base rapidamente, observar seu passado e seguir de qualquer revisão preservada sem repetir a formação inteira.

- **Entrada** — Estado de entrega, receita congelada, módulos de regras, agenda e arquivos de história.
- **Entrega** — Pacote imutável com manifesto íntegro e instruções para validação independente.
- **Referências** — [Conteúdo da base](<../../../ROADMAP.md#o-que-compõe-um-mundo-base>) · [Operações](<../../../ROADMAP.md#contrato-público-proposto>).

## Funcionamento

Publicar pacote com manifesto final, receita, tabelas de versões, páginas de estado, ocorrências, índices, agenda, cursores e limites de acesso. Conferir o conjunto em outro processo antes de torná-lo selecionável. Tratar a raiz como imutável e distinguir conteúdo de cache descartável.

## Testes obrigatórios

1. Abrir pacote em diretório somente leitura com área de trabalho separada.
2. Substituir um segmento por outro de mesmo tamanho e detectar a troca.
3. Omitir a última página de agenda e recusar a abertura para continuação.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Uma base anunciada como pronta permite validar todos os componentes e calcular o mesmo selo sem depender da pasta de origem.
- [ ] Nenhum pacote incompleto ou alterado é aceito como uma campanha íntegra.
- [ ] Trocar uma página por outra do mesmo tamanho é detectado antes da aceitação do pacote alterado.

## Evidência e retomada

Anexar manifesto legível e mapa de retenção. Em referência ausente, reconstruir a edição em diretório novo antes de designá-la pronta.

**Bloqueio.** Qualquer pendência em `BAS-05` impede [BAS-06](<BAS-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
