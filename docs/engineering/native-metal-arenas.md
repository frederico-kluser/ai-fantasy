# Arenas de memória compartilhada no Apple M1

[VRM-02](<../planning/prompts/VRM-02.md>) · [Mapa e valores esperados](<native-arenas.md>) · [Perfil](<multiplatform-qualification.md>)

## Plano antes da medição

1. Na sonda de uma linha, comparar os intervalos, o índice, a revisão publicada, a candidata e cada byte de alinhamento das três páginas de 2 MiB. O desenho independente de VRM-02 precisa detectar uma alteração no byte 17 da página temporária e na palavra de contagem.
2. Manter a última fatia ocupada e exigir a recusa de um byte adicional sem alteração do mapa. Verificar uma fatia em espera e sua geração anterior a cada reutilização. Conferir as quatro parcelas da ocupação, os dois mapas temporários e os deslocamentos contra a conferência funcional. Recusar uma reserva fora do preço mesmo com os outros contadores normais.
3. Em blocos de 64, 128 e 256, medir cinco fases e confirmar um índice, um aquecimento e dez mil passos, um de cada vez. Acompanhar as chamadas de reserva de dados no adaptador, o tamanho das páginas e as leituras do dispositivo durante o laço. Rejeitar subida de preço, falha de autorização, comando faltante, liberação incompleta ou contador adulterado. Cada comando precisa da confirmação da GPU e da licença do processo supervisor.

A prova mede chamadas de criação de buffers pelo adaptador, como o contador de páginas do caminho CUDA. O contexto, a fila e o pipeline têm custo separado. O Metal usa objetos transitórios para codificar comandos. O sensor de bytes do dispositivo não conta operações internas do driver. A qualificação de transferências com empréstimos tem prova própria em VRM-04.
