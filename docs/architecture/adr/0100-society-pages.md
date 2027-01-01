# ADR 0100 — Páginas independentes para operações da sociedade

**Estado** · Aceita para FUT-01 no perfil Metal.

## Contexto

O relógio original admite 16 propostas. A [expansão local](<0099-local-society-expansion.md>) exige concorrência entre páginas e uma comparação com o relógio anterior. O transporte de History utiliza registros de tamanho fixo. Os artefatos de portabilidade desse conjunto continuam vinculados às respectivas revisões.

## Decisão

Acrescentar o comando 14 ao trabalhador Metal. Cada operação recebe uma biblioteca específica gerada a partir de uma única fonte Rust. O identificador está fechado no cliente, no trabalhador e na própria imagem. A ponte confere as identidades das fontes, do LLVM e da biblioteca e restringe os blocos de falha aceitos. As [regras](<../../../kernels/src/society/agenda.rs>) rodam somente no dispositivo. O programa 1 resolve a [agenda](<../../engineering/native-agenda.md>). Em outra plataforma, o cliente devolve erro de trabalhador indisponível.

Uma submissão contém de 1 a 1.025 linhas independentes. Cada thread ativa possui uma linha inteira. As larguras aceitas são 64, 128 e 256. Cada linha HCS1 ocupa 3.072 palavras de 32 bits em ordem de byte menos significativo primeiro.

| Intervalo semiaberto | Conteúdo |
| --- | --- |
| 0 a 16 | Guarda de bytes ac |
| 16 a 19 | Assinatura HCS1, programa e comprimento da entrada |
| 19 a 1536 | Entrada imutável e preenchimento zero |
| 1536 a 1539 | Selo da linha e largura, recusa ou zero e comprimento da saída |
| 1539 a 3056 | Saída e preenchimento zero |
| 3056 a 3072 | Guarda de bytes ac |

O [adaptador](<../../../kernels/src/society/page.rs>) limita cada acesso e apaga resultados parciais ao recusar uma linha. Publica o selo por último. O [transporte](<../../../crates/driver/src/device/metal/pages.rs>) valida comprimentos, entrada, guardas, preenchimentos, recusas e selos nos dois processos. O supervisor mede a transferência antes de liberar a saída. Falha na comunicação invalida o lote.

## Consequências

Uma consulta deve caber em 1.517 palavras de entrada e 1.517 de saída. Uma carga maior exige uma divisão comprovadamente independente ou uma recusa. O desenho favorece a comparação de recibos e limita o paralelismo dentro de uma linha. Sincronização entre linhas e certificação de outro perfil exigem provas próprias.
