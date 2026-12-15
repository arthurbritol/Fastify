<p align="center">
  <img src="docs/logo.svg" alt="Fastify" width="88" height="88">
</p>

<h1 align="center">Fastify</h1>

<p align="center"><strong>Arraste uma música para começar a ouvir.</strong><br>Player nativo para Windows com uma biblioteca opcional para Spotify e links externos.</p>

<p align="center">
  <a href="https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe"><strong>Baixar Fastify.exe</strong></a> ·
  <a href="#instalação">Instalação</a> ·
  <a href="docs/guia.md">Guia de uso</a> ·
  <a href="CONTRIBUTING.md">Contribuir</a>
</p>

<p align="center">
  <a href="go.mod"><img src="https://img.shields.io/badge/Go-Win32-8f72cf" alt="Go e Win32"></a>
  <a href="https://github.com/arthurbritol/Fastify/releases"><img src="https://img.shields.io/github/v/release/arthurbritol/Fastify?label=Windows%20x64" alt="Última versão para Windows x64"></a>
  <a href="https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml"><img src="https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml/badge.svg" alt="Compilação e testes no Windows"></a>
</p>

O Fastify abre direto no player local. A janela usa Go e Win32, lê MP3 e WAV da pasta original e funciona offline, sem conta. Quando você pede **Spotify e biblioteca**, o Fastify abre uma segunda janela com WebView2 para a biblioteca persistente e as integrações.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="https://github.com/arthurbritol/Fastify/releases/download/v0.3.0/sol.png">
    <img src="https://github.com/arthurbritol/Fastify/releases/download/v0.3.0/violeta.png" width="700" alt="Janela do player local com os controles de reprodução e o botão Spotify e biblioteca">
  </picture>
</p>

<details>
<summary>Ver o tema Mar</summary>

![Player local com o tema Mar](https://github.com/arthurbritol/Fastify/releases/download/v0.3.0/mar.png)

</details>

## Ouça do seu jeito

| Para fazer isso | Use |
| --- | --- |
| Ouvir arquivos sem importá-los | Arraste MP3 ou WAV para a janela ou pressione **Ctrl+O** |
| Controlar a reprodução | **Espaço** para tocar ou pausar, **←** e **→** para trocar de faixa |
| Mudar a aparência | Pressione **T** para alternar entre Violeta, Mar e Sol |
| Guardar músicas entre sessões | **Spotify e biblioteca → Minha lista sem login** |
| Encontrar outra gravação | **Versões** procura sugestões e oferece buscas no YouTube e SoundCloud |

A fila local dura até fechar a janela. A biblioteca mantém uma lista separada, com cópias dos arquivos importados e links que abrem nos serviços de origem. [Veja onde ficam os dados](docs/guia.md#minha-lista-e-privacidade).

## Instalação

1. Baixe [Fastify.exe](https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe) para **Windows 10 ou 11 x64**. O programa é portátil e o executável ainda não tem assinatura digital. [Confira o SHA-256](docs/guia.md#requisitos-e-primeiro-acesso).
2. Abra o arquivo e clique em **+ Abrir**. Selecione uma ou mais músicas. A primeira começa a tocar.
3. Para usar a biblioteca completa, confira se o [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) está instalado. Abra **Spotify e biblioteca** ou use o atalho **B**.

Já usa a versão 0.2? Feche o programa, substitua o EXE e abra **Spotify e biblioteca** para acessar sua lista anterior. Para iniciar sempre nessa janela, use `Fastify.exe --library`.

## Conectar o Spotify

O streaming experimental exige Spotify Premium, Client ID próprio e suporte a conteúdo protegido. Cadastre `http://127.0.0.1:43821/callback` no painel de desenvolvedor do Spotify, informe o Client ID na biblioteca e autorize o acesso no navegador. [Configuração passo a passo](docs/guia.md#conectar-o-spotify).

A reprodução com conta real ainda precisa de validação. As sugestões de versões respeitam a disponibilidade regional. A pesquisa automática de vídeos requer chave própria da YouTube Data API. [Como buscar alternativas](docs/guia.md#quando-uma-música-está-indisponível).

## Desempenho e testes

Em [uma execução no Windows do GitHub Actions](https://github.com/arthurbritol/Fastify/actions/runs/49603293093), o player local usou **18,1 MiB de memória residente** (18.927.616 bytes de WorkingSet64) cinco segundos após abrir, com a fila vazia e sem processo filho do WebView2. Essa medição isolada não representa o uso durante a reprodução ou com a biblioteca aberta. Ainda não há comparação controlada com o Spotify oficial.

O [teste da janela](smoke.ps1) verifica a interface e captura os três temas. O [workflow](.github/workflows/windows.yml) também testa a abertura da biblioteca. Esses testes não verificam a saída de som em hardware real.

## Ajuda e participação

[Guia completo](docs/guia.md) · [Solução de problemas](docs/guia.md#solução-de-problemas) · [Relatar um problema](https://github.com/arthurbritol/Fastify/issues) · [Compilar e contribuir](CONTRIBUTING.md) · [Histórico de versões](https://github.com/arthurbritol/Fastify/releases)

## Créditos

A organização deste README e a escolha de abrir uma interface nativa por padrão foram inspiradas no [ZapFast](https://github.com/crmne/zapfast). O Fastify usa [go-webview2](https://github.com/jchv/go-webview2) na biblioteca. Consulte os [avisos de terceiros](THIRD_PARTY.txt).

Projeto independente para uso pessoal, sem vínculo com Spotify, YouTube, SoundCloud ou o framework Fastify para Node.js.
