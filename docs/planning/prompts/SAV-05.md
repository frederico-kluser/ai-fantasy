# SAV-05 — Criar alternativas sem copiar o mundo inteiro

[Etapa 06 · Salvar e continuar sem perder o futuro](<../../../ROADMAP.md#sav>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 045 de 136.
- **Pré-requisito** — [SAV-04](<SAV-04.md>) integrada e comprovada.
- **Branch** — `feat/sav-05-branch-world-revisions`.
- **Título do PR** — `feat(sav): branch world revisions`.
- **Área prevista** — `crates/archive`, `kernels/snapshot`, `crates/schema`.

## História e escopo

Quem encerra o processo precisa reabrir o mesmo mundo, inclusive eventos ainda não resolvidos, após uma falha ou troca de diretório.

- **Entrada** — Revisão de origem, identificadores de sessão e áreas de escrita independentes.
- **Entrega** — Ramos por cópia sob escrita com herança de páginas e futuras escolhas isoladas.
- **Referências** — [Checkpoints](<../../engineering/village-checkpoints.md>) · [Ramos](<../../engineering/village-branches.md>) · [Recuperação](<../../engineering/campaign-recovery.md>).

## Funcionamento

Criar ramo referenciando um manifesto imutável e reservar páginas novas na primeira escrita. Identificar leitor e cache por ramo e revisão. Manter sorteios correspondentes para ocasiões realmente idênticas. Reter páginas compartilhadas enquanto qualquer raiz viva depender delas.

## Testes obrigatórios

1. Abrir dois ramos na mesma revisão e comparar o primeiro dia sem mudanças.
2. Fechar uma rota só no ramo B e conferir que A mantém seus trajetos.
3. Encerrar B com leitor pendente e verificar a raiz e os arquivos de A.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Abrir ramo não duplica páginas de conteúdo intacto e não modifica a semente ou o passado da origem.
- [ ] Nenhuma gravação, remoção de cache ou coleta de B altera os dados ou sorteios de A.
- [ ] A liberação do ramo alternativo não altera a contagem de referências de páginas exclusivas do ramo original.

## Evidência e retomada

Apresentar mapa de páginas compartilhadas e primeira diferença legítima. Corrigir as chaves de cache ou os donos antes de coletar páginas.

**Bloqueio.** Qualquer pendência em `SAV-05` impede [SAV-06](<SAV-06.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
