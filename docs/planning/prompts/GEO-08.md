# GEO-08 — Validar a geração completa do território

[Etapa 04 · Gerar o território do Mundo Base na GPU](<../../../ROADMAP.md#geo>) · [Guia de execução](<README.md>) · [Protocolo de aceite](<../../engineering/gpu-qualification.md>)

- **Ordem** — 032 de 136.
- **Pré-requisito** — [GEO-07](<GEO-07.md>) integrada e comprovada.
- **Branch** — `test/geo-08-qualify-terrain-generation`.
- **Título do PR** — `test(geo): qualify terrain generation`.
- **Área prevista** — `kernels/geography`, `crates/world-schema`.

## História e escopo

Quem escolhe uma semente precisa reproduzir o mesmo território habitável e conseguir distinguir ausência de espaço de falha da placa.

- **Entrada** — Doze receitas públicas, dois cortes espaciais e uma fundação deliberadamente inviável.
- **Entrega** — Certificado de igualdade por semente, balanço de recursos e restrições da geografia aprovada.
- **Referências** — [Receitas e dimensões](<../../engineering/gpu-qualification.md#perfis-mínimos>) · [Fronteira de execução](<../../architecture/adr/0090-native-gpu-engine.md#fronteira-de-execução>).

## Funcionamento

Gerar os ambientes de controle seco, fértil, insular e montanhoso com três sementes públicas por ambiente. Capturar tempos por etapa, transferências, bytes por célula e resumos das camadas. Validar dois tamanhos de página e uma receita impossível separada.

## Testes obrigatórios

1. Comparar doze territórios completos nas duas paginações.
2. Inspecionar as bordas de bacias e rotas e reconciliar todas as reservas.
3. Executar o cenário impossível e preservar a última base válida.

## Critérios de aceite bloqueantes

Exigir os três resultados abaixo e os [controles cumulativos](<../../engineering/gpu-qualification.md#controles-cumulativos>) da etapa.

- [ ] As 24 gerações válidas conservam conectividade declarada, recursos e resumos correspondentes por semente.
- [ ] O cenário recusado termina dentro dos limites e o rastro atribui toda geração ao dispositivo.
- [ ] O p95 da geração atende à meta do perfil Território sem excluir qualquer uma das 24 gerações válidas.

## Evidência e retomada

Arquivar receitas, tempos e resumos por camada. Isolar a primeira camada divergente e repetir o conjunto inteiro após correção.

**Bloqueio.** Qualquer pendência em `GEO-08` impede [POP-01](<POP-01.md>) e todo o restante da fila. Registrar o [recibo](<../../engineering/gpu-qualification.md#recibo-de-aceite>) e repetir os controles afetados na última revisão corrigida.
