# LIB-07 — Ensaiar instalação, atualização e reversão

[Etapa 17 · Entregar o motor independente de qualquer cliente](<../../../ROADMAP.md#lib>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 135 de 136.
- **Pré-requisito** — [LIB-06](<LIB-06.md>) integrada e comprovada.
- **Branch** — `test/lib-07-rehearse-native-delivery`.
- **Título do PR** — `test(lib): rehearse native delivery`.
- **Área prevista** — `crates/engine`, `examples/consumer`, `docs`, `ci`.

## História e escopo

Quem desenvolver outro produto precisa receber uma biblioteca Rust documentada, um Mundo Base verificável e liberdade de criar o consumidor depois.

- **Entrada** — Distribuição candidata, ambiente limpo e duas gerações compatíveis para reversão.
- **Entrega** — Ensaio reproduzível do pacote instalado, incluindo troca de versão e retorno à anterior.
- **Referências** — [Decisão de entrega](<../../architecture/adr/0090-native-gpu-engine.md>) · [Recibo final](<../../engineering/gpu-qualification.md#recibo-de-aceite>).

## Funcionamento

Em ambiente limpo de referência instalar o candidato, criar uma base própria, abrir a distribuída e continuar cada uma. Ensaiar atualização, interrupção e retorno à versão anterior em cópias separadas. Verificar o pacote instalado com os mesmos controles funcionais e de recursos da compilação certificada.

## Testes obrigatórios

1. Comparar o primeiro ano adicional de uma base copiada com o controle de origem.
2. Interromper a atualização entre duas versões e reabrir os originais.
3. Conferir a cadeia de evidência de memória e desempenho contra os bytes realmente distribuídos.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Instalação, retomada e reversão funcionam sem dados externos, permissões especiais de aplicação ou edição manual de campanha.
- [ ] Qualquer mudança em binário, módulo, regras ou orçamento invalida as provas afetadas até nova execução completa.
- [ ] O retorno à versão anterior conserva o manifesto e a leitura dos arquivos originais sem operação irreversível.

## Evidência e retomada

Arquivar relatório independente, artefatos e tempo de recuperação. Requalificar a distribuição final se a embalagem afetar o comportamento.

**Bloqueio.** Qualquer pendência em `LIB-07` impede [LIB-08](<LIB-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
