# API-08 — Entregar o primeiro percurso completo sem interface

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 056 de 136.
- **Pré-requisito** — [API-07](<API-07.md>) integrada e comprovada.
- **Branch** — `test/api-08-replay-native-client-journey`.
- **Título do PR** — `test(api): replay native client journey`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Biblioteca, receitas de referência e projeto Rust separado sem acesso aos internos.
- **Entrega** — Exemplo executável de fundação, observação, gravação, reabertura e retomada em processo novo.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Construir um consumidor mínimo em crate separada usando apenas símbolos públicos da biblioteca. Criar a vila de controle, avançar até o dia 15, observar duas casas, salvar, encerrar, abrir uma nova instância e chegar ao dia 30. Documentar o percurso como exemplo de integração.

## Testes obrigatórios

1. Executar o fluxo com rede desativada, sem navegador e sem chave.
2. Repetir com uma única chamada de avanço e comparar a revisão lógica final.
3. Retirar o dispositivo no adaptador de teste e exigir erro sem simulação substituta.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] O cliente compila contra a API pública sem importar componentes internos e produz o resultado esperado nos três tamanhos.
- [ ] Toda decisão do percurso está ligada a um despacho na GPU e as duas formas de avanço têm o mesmo futuro.
- [ ] A ausência de rede e de credenciais deixa o fluxo de execução completo disponível em uma instalação preparada.

## Evidência e retomada

Anexar fonte do consumidor, comandos, recibos e resultados do processo novo. Corrigir a fachada se o exemplo precisar de um atalho privado.

**Bloqueio.** Qualquer pendência em `API-08` impede [BIO-01](<BIO-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
