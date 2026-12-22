# RIG-02 — Isolar o workspace nativo

[Etapa 01 · Provar Rust na placa de referência](<../../../ROADMAP.md#rig>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 002 de 136.
- **Pré-requisito** — [RIG-01](<RIG-01.md>) integrada e comprovada.
- **Branch** — `build/rig-02-isolate-rust-workspace`.
- **Título do PR** — `build(rig): isolate rust workspace`.
- **Área prevista** — `Cargo.toml`, `crates`, `kernels`.

## História e escopo

Quem integra o motor precisa conseguir reproduzir uma execução real e detectar uma máquina inadequada antes de abrir um mundo.

- **Entrada** — Inventário de componentes nativos e licenças aceitáveis.
- **Entrega** — Workspace Cargo com compilação separada para host e dispositivo e árvore transitiva reproduzível.
- **Referências** — [Decisão de plataforma](<../../architecture/adr/0090-native-gpu-engine.md>) · [Transição](<../../../ROADMAP.md#transição>).

## Funcionamento

Definir biblioteca, adaptador de driver, tipos comuns sem biblioteca padrão, kernels e ferramentas de verificação. Fixar edição, compiladores, componentes, dependências e licenças. Separar o grafo do host do grafo do dispositivo e proibir dependência de produto no ferramental de teste.

## Testes obrigatórios

1. Construir em diretório limpo com o lockfile e as fontes preparadas, sem Node nem navegador.
2. Inserir dependência proibida em uma cópia do grafo e rejeitá-la.
3. Comparar os grafos resolvidos em duas instalações limpas.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [x] O esqueleto da biblioteca compila sem servidor, JavaScript, interpretador de scripts ou segredo de rede.
- [x] Toda dependência direta e transitiva tem versão, destino, licença compatível e justificativa auditável.
- [x] O grafo do dispositivo pode ser reconstruído a partir das versões fixadas e exclui toda dependência exclusiva de host.

## Evidência e retomada

[Recibo de aceite](<../../evaluation/2026-12-22-rig-02-gpu.md>) · [PR 162](https://github.com/frederico-kluser/ai-fantasy/pull/162)

Publicar inventários por alvo e instruções de construção. Se um pacote arrastar runtime externo, isolar ou trocar a dependência.

**Bloqueio.** Qualquer pendência em `RIG-02` impede [RIG-03](<RIG-03.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
