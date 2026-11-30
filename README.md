# 🇧🇷 P1nkman VI

### Um projeto brasileiro de compatibilidade Xbox Series para Windows

> 🟢 **Este é o único repositório oficial do P1nkman:** [github.com/P1nkmanVI/P1nkman](https://github.com/P1nkmanVI/P1nkman).

O P1nkman reúne trabalho da comunidade para tornar uma experiência de Xbox Series acessível no PC com Windows, a partir dos arquivos do jogo que cada pessoa já possui. A base atual parte do [VIctory on NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), da família [VIctory](https://github.com/Marvisak/VIctory), com a identidade P1nkman e a barra de desempenho em português.

> **Projeto experimental.** Ainda existem falhas de imagem, travamentos e oscilações de desempenho. Não somos afiliados à desenvolvedora nem à distribuidora do jogo. Este repositório não contém arquivos do jogo.

📣 Acompanhe: [X / Twitter](https://x.com/p1nkman_VI) · [Telegram](https://t.me/p1nkmanVI)

## 🚀 Nossa evolução

Começamos em 24 de novembro de 2026 testando diferentes bases, ajustes gráficos e formas de reduzir travamentos. Avançamos da abertura até trechos do modo história, testamos a navegação na água e chegamos à cidade. Também experimentamos correções para controles, rosto e memória em versões anteriores.

🇧🇷 Em 30 de novembro de 2026 o P1nkman passou para a base **VIctory on NVIDIA**, que traz DLSS, geração de quadros (DLSS e FSR 3), o perfil Series X e o Series S, e um caminho de memória e de texturas bem mais maduro. Agora trabalhamos em fluidez e estabilidade do tempo de quadro, sem abrir mão da qualidade visual e das texturas 3D. A janela mostra FPS, tempo por quadro, pior quadro recente, estimativas de GPU e CPU, RAM do processo, draws e tempo de execução.

**Desempenho medido:** na base nova, rodadas repetidas da mesma cena de referência (Ryzen 7 5700X3D, RTX 5060 Ti 16 GB, perfil Series S, sem geração de quadros) ficaram em torno de **23 FPS**, com mediana de cerca de 42 ms por quadro: acima da meta anterior de 20 FPS. A próxima meta é **30 FPS**. Esse resultado não garante o mesmo em outras cenas ou computadores. Comparações de FPS precisam da mesma cena, configuração, hardware e estado de cache.

## 📊 Progresso

![Barra animada: estimativa de progresso de cerca de 85%](docs/progresso.gif)

**~85% — estimativa subjetiva do criador**, apresentada como visão geral do andamento. Não é porcentagem de funcionalidades verificadas, de campanha concluída, de compatibilidade nem previsão de prazo. A barra é visual; para mudar o valor, rode `scripts\gerar-progresso.ps1 -Porcentagem 90` e o GIF é refeito.

### 🎯 Roteiro: 30 FPS com qualidade consistente

A meta anterior, de 20 FPS, foi superada. A nova meta é **30 FPS sem geração de quadros**: no máximo 30 ms de mediana e 33,3 ms de p99 por quadro, sem perder qualidade de imagem. Cada etapa é marcada quando seus critérios têm evidências reproduzíveis:

- [x] **Referência:** cenas, configuração e medição repetida, com piso de ruído entre rodadas idênticas.
- [x] **Diagnóstico:** maiores custos identificados; o quadro está limitado pela CPU, na thread de submissão.
- [x] **Marco de 20 FPS:** ~23 FPS medidos em rodadas repetidas na cena de referência.
- [ ] **Submissão (CPU):** reduzir atualizações e cópias para a placa e o envio das listas até 30 ms de mediana.
- [ ] **Picos e texturas:** eliminar travadas e texturas atrasadas até 33,3 ms de p99.
- [ ] **Sombras:** investigar e corrigir os blocos escuros nas cenas de referência.
- [ ] **Personagem:** investigar e corrigir deformações e manchas em movimento, inclusive nas cabeças.
- [ ] **Mar:** corrigir os retângulos escuros na água em placas NVIDIA.
- [ ] **Validação:** repetir medições numa sessão longa e verificar save, controles, áudio e estabilidade.
- [ ] **Meta:** demonstrar 30 FPS conforme o protocolo das cenas de referência.

O checklist acompanha entregas comprovadas; ele **não calcula** a estimativa de 85% acima. Veja o [roteiro e os critérios](docs/roteiro-30-fps.md), a [issue principal](https://github.com/P1nkmanVI/P1nkman/issues/1) e suas tarefas para colaboradores e agentes.

### O que ainda estamos investigando

- Manchas pretas, sombras em blocos, geometria ausente e texturas que chegam tarde.
- Fluidez e estabilidade em cenas diferentes, com tempo de quadro e testes repetíveis.
- Iluminação e ray tracing: nesta base o ray tracing do jogo fica desligado; ligado, ele é lento e a imagem sai com defeitos.
- Compatibilidade de controle, áudio, saves e cenas ao longo da história nesta base.

Resultados de versões anteriores são parte da evolução do projeto, mas não demonstram automaticamente o funcionamento de cada recurso nesta edição.

## 💻 Requisitos

- Windows 10/11 x64, CPU com AVX2, 32 GB de RAM ou mais e SSD.
- Placa NVIDIA GeForce RTX com driver recente (RTX 20 ou mais nova, por causa dos mesh shaders e do Shader Model 6.6). Geração de quadros DLSS pede RTX 40 ou mais nova.
- Uma cópia própria e completa do jogo para Xbox Series (versão v1.0.2.1), em pasta separada, com o `game_scarlett_master.exe`.
- [Rust](https://rustup.rs) e Visual Studio Build Tools com "Desenvolvimento para desktop com C++".
- Espaço em disco para compilação e caches. Uso de RAM e VRAM varia bastante com a cena.

## 🔨 Compilar

No PowerShell, em uma pasta de trabalho sua:

```powershell
git clone https://github.com/P1nkmanVI/P1nkman.git
cd P1nkman
.\COMPILAR-P1NKMAN.cmd
```

O executável fica em `target\release\P1nkman.exe` (e também `victory.exe`, na mesma pasta). Sem o compilador de recursos `rc.exe`, a compilação continua, mas o executável pode ficar sem o ícone.

Opcionais, uma vez só:

```powershell
.\Get-NVIDIA-DLSS.cmd   # arquivos de DLSS e geração de quadros da própria NVIDIA, cerca de 70 MB
.\Get-D3D12.cmd         # só no Windows 10: Direct3D 12 mais novo da Microsoft, cerca de 22 MB
```

Esses arquivos são da NVIDIA e da Microsoft, ficam fora do Git e não fazem parte deste repositório. Sem o DLSS o jogo roda com o upscaling dele mesmo.

## ▶️ Iniciar

Abra `iniciar-p1nkman.cmd` em um editor de texto e troque o caminho padrão `C:\Jogos\MeuJogo` pela pasta que contém `game_scarlett_master.exe`. Salve e dê dois cliques no iniciador. Também dá para definir o caminho só para a sessão do PowerShell:

```powershell
$env:VICTORY_GAME_DIR = 'C:\Jogos\MeuJogo'
.\iniciar-p1nkman.cmd
.\iniciar-p1nkman.cmd -SeriesS            # perfil Series S: mais leve, imagem mais suave
.\iniciar-p1nkman.cmd -FrameGen           # geração de quadros desde o início (RTX 40 ou mais nova)
.\iniciar-p1nkman.cmd -Dlss off           # upscaling do próprio jogo, sem DLSS
```

Configurações, saves, caches e logs ficam em `%LOCALAPPDATA%\victory`. O iniciador mostra o caminho do log ao começar. **A primeira execução de cada versão nova prepara todos os shaders antes do primeiro quadro** e demora mais; isso não se repete para a mesma versão. Não limpe caches para comparar testes sem anotar isso.

Saves de edições anteriores do P1nkman não são importados automaticamente. Faça backup antes de copiar qualquer save; a compatibilidade ainda precisa ser verificada. O F1 abre o menu de ajustes e o F3, o painel de desempenho.

## 🤝 Como ajudar

Relatos e contribuições são bem-vindos. Ao informar um problema, inclua a versão do projeto, CPU, GPU, RAM, driver, modo, cena, tempo por quadro e o que apareceu na tela. Compare execuções na mesma cena e remova dados pessoais antes de compartilhar logs. Não publique arquivos do jogo, saves, dumps ou shaders extraídos.

Quem quiser contribuir com código pode trabalhar em uma cópia, documentar a origem das mudanças e propor uma alteração por vez, com testes e evidências. Veja o [guia de contribuição](CONTRIBUTING.md). A documentação técnica herdada está em `docs/`, em `xtask/` e no [README da base](README.victory-nvidia.md).

## 🙏 Créditos e licença

- [VIctory on NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA), de trustno1-coder e colaboradores, base da versão atual (referência `84bd61e2`).
- [VIctory](https://github.com/Marvisak/VIctory), por Marvisak e colaboradores, e [fxceless/victory-fork](https://github.com/fxceless/victory-fork), de onde vêm partes fundamentais da base.
- [VI-BR-PORT](https://github.com/edsuuu/VI-BR-PORT), de edsuuu e colaboradores, e [cool_fox](https://github.com/DoubleGhosty/cool_fox), bases das edições anteriores do P1nkman.
- Mrppkk, L3nan e quem contribuiu com as edições anteriores: esse trabalho segue preservado na branch [`main-antiga-20261130`](https://github.com/P1nkmanVI/P1nkman/tree/main-antiga-20261130).
- Demais colaboradores citados no [README da base](README.victory-nvidia.md).
- A barra e a identidade P1nkman foram adaptadas ao código da base para este projeto.

O código está sob **GPL-3.0-or-later**; consulte [LICENSE](LICENSE). Os arquivos de terceiros baixados à parte (NVIDIA, AMD, Microsoft) seguem as licenças deles, conforme [docs/asset-policy.md](docs/asset-policy.md).
