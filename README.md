<p align="center"><img src="docs/logo.svg" width="82" alt="Fastify"></p>
<h1 align="center">Fastify</h1>
<p align="center"><strong>Suas músicas no Windows, em uma janela nativa.</strong><br>Player local e Spotify Connect em Rust.</p>
<p align="center"><a href="https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe"><strong>Baixar Fastify.exe</strong></a> · <a href="docs/guia.md">Guia</a> · <a href="https://github.com/arthurbritol/Fastify/releases">Versões</a> · <a href="CONTRIBUTING.md">Contribuir</a></p>
<p align="center"><img alt="Rust" src="https://img.shields.io/badge/Rust-egui-BC9CFF"> <img alt="Windows" src="https://img.shields.io/badge/Windows-x64-323248"> <a href="https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml"><img src="https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml/badge.svg" alt="Compilação e testes"></a></p>

O Fastify 1.0 usa egui e wgpu para desenhar a interface, Rodio para tocar áudio e SQLite para a biblioteca. A janela funciona sem Chromium ou WebView2. A lista desenha apenas as linhas visíveis e as consultas ao Spotify rodam fora da interface.

![Tela inicial do Fastify em Rust](https://github.com/arthurbritol/Fastify/releases/download/v1.0.0/native.png)

## Antes de atualizar

**O Fastify toca o áudio do Spotify neste computador.** Ele se registra como um dispositivo Spotify Connect chamado Fastify e também controla outros aparelhos com o Spotify aberto. A reprodução de arquivos locais funciona diretamente no Fastify sem conta.

A biblioteca começa vazia. Adicione os arquivos originais novamente. Os dados do perfil WebView2 continuam no computador e podem ser acessados pela [versão 0.5.0](https://github.com/arthurbritol/Fastify/releases/tag/v0.5.0), que usa o Web Playback SDK.

## Comece a ouvir

1. Baixe o [executável para Windows 10 ou 11 x64](https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe). A interface requer um adaptador compatível com DirectX 12. [Confira as assinaturas](docs/guia.md#verificar-o-download) antes de executar. O certificado é autoassinado.
2. Abra o programa e clique em **Demonstração** para testar três estudos sonoros. Para usar seus arquivos, clique em **Arquivos locais** ou arraste MP3, WAV, FLAC ou OGG Vorbis para a janela.
3. Clique em uma faixa para tocar. O botão **+ Lista** salva um item e **Remover** apaga só a referência na biblioteca.

| Recurso | Como usar |
| --- | --- |
| Buscar | Pressione Ctrl+K, digite o nome e pressione Enter |
| Tocar e pausar | Pressione Espaço fora dos campos de texto |
| Trocar de tema | Selecione Violeta, Mar ou Sol ao lado da busca |
| Ver a sequência | Abra **Fila** durante a reprodução |
| Conectar o Spotify | Use **Spotify Connect** e entre com a sua conta no navegador |
| Encontrar outra versão | Abra **Versões** para pesquisar por título e artista |
| Biblioteca do Spotify | **Playlists, Álbuns, Artistas, Podcasts, Curtidas** e **Fila**. Abra uma lista com **Abrir**, use **+ Fila** e o botão direito para adicionar a uma playlist, copiar o link ou o título |
| Letras | A aba **Letras** mostra a letra sincronizada (Spotify e LRCLIB) |
| Som | **Equalizador** de 10 bandas para áudio local, links e Spotify no Fastify, e **Visualizador** de espectro e onda |
| Sistema | Teclas de mídia, ícone na bandeja, início com o Windows e temas Escuro, Claro, Sistema e Personalizado em **Ajustes** |
| Tocar links | Abra **Links**, cole uma URL do YouTube ou SoundCloud e toque. O Fastify converte o link em áudio e toca na própria janela |

## Spotify Connect

É necessário Spotify Premium. O login abre o navegador, como em qualquer app do Spotify, e não exige Client ID nem painel de desenvolvedor. [Veja a configuração completa](docs/guia.md#spotify-connect).

O Fastify usa a biblioteca librespot e o Client ID público dela, não oficial do Spotify. A sessão fica em memória até sair ou fechar o programa. A integração com conta real ainda precisa de validação. Restrições regionais e permissões do Spotify continuam valendo.

## Testes e desempenho

O [workflow Windows](https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml) compila, testa a abertura da janela, captura a interface e registra a memória em repouso. Os números da versão 0.5.0 com WebView2 não representam o player em Rust. A reprodução em outro dispositivo não entra no consumo do processo local. Uma comparação com o Spotify oficial requer a mesma máquina, a mesma fonte de áudio e a mesma carga.

## Ajuda e créditos

[Guia de uso](docs/guia.md) · [Relatar um problema](https://github.com/arthurbritol/Fastify/issues) · [Compilação e testes](CONTRIBUTING.md)

A interface nativa e a organização desta página foram inspiradas no [ZapFast](https://github.com/crmne/zapfast), e vários recursos (letras, biblioteca, equalizador, visualizador, bandeja e temas) no [Spotifast](https://github.com/crmne/spotifast), ambos de Carmine Paolino (MIT). O código do Fastify é independente. A release inclui os avisos de dependências em THIRD_PARTY.txt. Projeto independente de uso pessoal, sem vínculo com Spotify, YouTube, SoundCloud ou o framework Node.js de mesmo nome.
