# LOC-07 — Consolidar o retorno sem reescrever o passado

[Etapa 13 · Simular regiões e retornar a uma localidade](<../../../ROADMAP.md#loc>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 103 de 136.
- **Pré-requisito** — [LOC-06](<LOC-06.md>) integrada e comprovada.
- **Branch** — `feat/loc-07-commit-joint-town-returns`.
- **Título do PR** — `feat(loc): commit joint town returns`.
- **Área prevista** — `kernels/region`, `kernels/return`, `benches/region`.

## História e escopo

Quem volta a uma cidade precisa encontrar os compromissos já conhecidos e uma história individual compatível com o que ocorreu fora dela.

- **Entrada** — Revisão anterior ao afastamento, proposta de retorno e fatos externos vinculantes.
- **Entrega** — Manifesto comum das cidades reexecutadas e histórico estabilizado para visitas posteriores.
- **Referências** — [Casos exatos](<../../engineering/reconstruction-oracle.md>) · [Domínio de validade](<../../engineering/gpu-qualification.md#validade-de-simulações-reduzidas>).

## Funcionamento

Reexecutar na GPU a sequência candidata desde o último estado individual íntegro. Comparar cada janela e fato externo. Publicar as revisões relacionadas sob um manifesto comum e fixar as atribuições aceitas. Uma troca de foco posterior recupera a mesma história.

## Testes obrigatórios

1. Abrir A, B e A novamente e comparar o passado de A.
2. Injetar falha antes da publicação da segunda cidade e reabrir ambas.
3. Comparar a próxima escolha com a execução da sequência confirmada.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Zero janelas quebradas e nenhuma localidade expõe uma geração parcial. Repetir a visita preserva as identidades fixadas.
- [ ] A primeira divergência identifica local, janela e restrição, com caminho de retomada íntegro.
- [ ] A nova visita não executa uma segunda busca para escolher eventos que já foram consolidados.

## Evidência e retomada

Guardar manifesto conjunto e selos antes e depois. Corrigir a transação de publicação caso uma cidade avance sozinha.

**Bloqueio.** Qualquer pendência em `LOC-07` impede [LOC-08](<LOC-08.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
