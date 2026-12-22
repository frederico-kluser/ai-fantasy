# BIO-03 — Registrar incapacidade, lesão e retorno à atividade

[Etapa 08 · Simular ciclos de vida e população](<../../../ROADMAP.md#bio>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 059 de 136.
- **Pré-requisito** — [BIO-02](<BIO-02.md>) integrada e comprovada.
- **Branch** — `feat/bio-03-resolve-health-and-recovery`.
- **Título do PR** — `feat(bio): resolve health and recovery`.
- **Área prevista** — `kernels/life`, `kernels/population`, `crates/schema`.

## História e escopo

Quem observa uma família precisa entender quando uma pessoa nasce, depende de cuidados, muda de residência e deixa de participar da rotina.

- **Entrada** — Condições funcionais, esforço, incidentes sintéticos e recursos de recuperação.
- **Entrega** — Intervalos de restrição e retorno à atividade com efeitos atribuídos aos compromissos.
- **Referências** — [Balanço populacional](<../../engineering/village-demography.md>) · [Família](<../../engineering/village-family.md>) · [Saúde](<../../engineering/village-health.md>).

## Funcionamento

Representar efeitos funcionais sintéticos por início, duração, intensidade e restrições. Processar exposição, agravamento, ajuda e recuperação por eventos ordenados. Cancelar somente compromissos incompatíveis e registrar a parte já cumprida. Separar evento privado da condição observável.

## Testes obrigatórios

1. Interromper um turno após duas de cinco horas e preservar as duas concluídas.
2. Oferecer o mesmo cuidado duas vezes e consumir uma única vez.
3. Comparar recuperação com e sem recurso no mesmo perfil sintético.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] Nenhuma ação exige capacidade indisponível e todas as transições possuem intervalo e causa.
- [ ] O ramo sem recurso não recebe o benefício e uma consulta pública omite dados privados.
- [ ] O turno interrompido reconhece duas horas realizadas e não cobra as três horas restantes como prestação.

## Evidência e retomada

Entregar sequência de capacidade, trabalho e ajuda. Rever a prioridade de interrupções em conflito com agendas.

**Bloqueio.** Qualquer pendência em `BIO-03` impede [BIO-04](<BIO-04.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
