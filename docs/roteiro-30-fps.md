# Roteiro: 30 FPS com qualidade consistente

Meta experimental para cenas de referência e equipamento documentado; não é garantia para toda a campanha. A barra de 85% no README é uma estimativa subjetiva, separada do checklist.

## Onde estamos

A meta anterior, de 20 FPS, foi superada na base VIctory on NVIDIA. Na cena de referência (Ryzen 7 5700X3D, RTX 5060 Ti 16 GB, Windows 11, perfil Series S, sem geração de quadros), três rodadas idênticas ficaram em torno de **23 FPS**, com mediana de ~42 ms por quadro e p99 entre 68 e 75 ms. Com dois ajustes em teste (`VICTORY_SUBMIT_SPLIT=1` e `VICTORY_TEXBACK_FULL_OVERWRITE=1`), a mediana caiu ~5,8 ms (~26 FPS) sem perda visual medida; ainda falta validação longa.

O quadro está limitado pela **CPU**, na thread que submete o trabalho para a placa (ocupada 42–49 ms por quadro). Os maiores custos medidos dentro dela:

| Parte | Custo por quadro |
|---|---:|
| Atualização das cópias na placa (refreshes) | ~10,8 ms |
| Cópias para a placa | ~8,8 ms |
| Passos na placa (card steps) | ~3,8 ms |
| Write watch | ~3,7 ms |
| Envio das listas | ~2,8 ms |
| Bytes sob escritas da GPU | ~2,4 ms |

A GPU fica ocupada ~31–35 ms por quadro, então, depois da CPU, ela também precisa de alívio para chegar a 33 ms.

Defeitos visuais em aberto: sombras em blocos, deformação e manchas no personagem (cabeças), mar com retângulos escuros na NVIDIA, texturas que chegam tarde e ray tracing desligado (ligado, é lento e a imagem sai com defeitos).

## Medição e conclusão

- Mesma cena, mesmo save e mesmo estado de cache de shaders; aquecer antes de medir e anotar se o cache estava frio.
- Três rodadas idênticas da mesma build dão o **piso de ruído**: a maior diferença entre elas. Um ganho só conta se for maior que esse piso.
- Comparar versões intercalando as rodadas (A, B, B, A, A, B), não todas de uma vez.
- Registrar FPS médio, mediana (p50), p95 e p99 do tempo de quadro, 1% e 0,1% low, tempo de CPU e de GPU por quadro, VRAM e latência até a tela.
- Não somar tempos sobrepostos entre filas ou threads.

**Critério para cada rodada e cena, sem geração de quadros:** p50 de no máximo 30 ms e p99 de no máximo 33,3 ms, sem regressão de imagem (texturas, sombras, personagem), sem aumento de latência e sem regressões funcionais graves. Documentar condições dinâmicas e exceções.

## Etapas

1. ✅ Fixar referência, cenas, configuração e medições.
2. ✅ Medir gargalos e a sobrecarga das ferramentas.
3. ✅ Passar de 20 FPS na cena de referência.
4. Reduzir o custo da thread de submissão (refreshes, cópias, envio das listas) até p50 ≤ 30 ms.
5. Atacar picos e texturas atrasadas até p99 ≤ 33,3 ms.
6. Diagnosticar e corrigir separadamente sombras, personagem e mar.
7. Integrar e repetir testes de imagem, desempenho, saves, controles, áudio e estabilidade numa sessão longa.

As [issues do projeto](https://github.com/P1nkmanVI/P1nkman/issues) detalham as tarefas para colaboradores e agentes. Atualize o checklist do README apenas quando os critérios forem cumpridos com evidências.

## Privacidade

Não publique jogos, saves, dumps, shaders extraídos, caminhos locais, dados pessoais ou logs sem revisão. Use cópias para testes e não afirme causa ou ganho sem evidência.
