# API-01 — Expor o ciclo de vida da campanha

[Etapa 07 · Observar e dirigir o avanço pela biblioteca](<../../../ROADMAP.md#api>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 049 de 136.
- **Pré-requisito** — [SAV-08](<SAV-08.md>) integrada e comprovada.
- **Branch** — `feat/api-01-expose-world-lifecycle`.
- **Título do PR** — `feat(api): expose world lifecycle`.
- **Área prevista** — `crates/engine`, `crates/protocol`, `examples/native`.

## História e escopo

Quem construir um cliente depois precisa abrir uma base, observar fatos e continuar a história sem conhecer CUDA ou editar o estado interno.

- **Entrada** — Configuração de sessão, raiz da campanha, modo de abertura e identidade de ramo.
- **Entrega** — Fachada Rust com recursos opacos, erros documentados e controle do único escritor.
- **Referências** — [Fachada prevista](<../../../ROADMAP.md#contrato-público-proposto>) · [Perspectivas](<../../engineering/village-archive.md>).

## Funcionamento

Desenhar a fachada Rust com configuração validada, identificador opaco e estados fechado, pronto, avançando, pausado e falho. Distinguir criar de abrir e controlar o escritor único de cada ramo. Retornar erros tipados com operação, motivo e última revisão segura.

## Testes obrigatórios

1. Criar, fechar e reabrir o mundo pelo manifesto em nova instância.
2. Tentar criar sobre diretório ocupado e preservar seu conteúdo.
3. Solicitar dois escritores para o mesmo ramo e recusar o segundo.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Toda combinação de estado e operação pública tem resultado declarado e testado, inclusive o encerramento repetido.
- [ ] Nenhum ponteiro de dispositivo, arquivo mutável ou detalhe do driver é exigido do cliente.
- [ ] Depois do fechamento válido, o mesmo ramo pode receber um novo escritor e a sessão anterior permanece inválida.

## Evidência e retomada

Publicar tabela de transições e exemplo compilável. Em estado inalcançável ou erro ambíguo, revisar o contrato antes de expor mais operações.

**Bloqueio.** Qualquer pendência em `API-01` impede [API-02](<API-02.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
