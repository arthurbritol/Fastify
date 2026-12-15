<p align="center">
  <img src="docs/logo.svg" alt="Fastify" width="88" height="88">
</p>

<h1 align="center">Fastify</h1>

<p align="center"><strong>Busque uma música. Continue ouvindo enquanto navega.</strong><br>Biblioteca para Spotify e arquivos locais, com player nativo opcional para Windows.</p>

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

O Fastify abre na biblioteca. Use **Ouvir demonstração** para testar a busca e os controles sem conta ou conecte o Spotify com seu Client ID. O player nativo de MP3 e WAV continua disponível com `Fastify.exe --local`.

![Busca e reprodução com dados simulados](https://github.com/arthurbritol/Fastify/releases/download/v0.5.0/tocando.png)

[Busca](https://github.com/arthurbritol/Fastify/releases/download/v0.5.0/busca.png) · [Versões alternativas](https://github.com/arthurbritol/Fastify/releases/download/v0.5.0/versoes.png) · [Player nativo](https://github.com/arthurbritol/Fastify/releases/download/v0.5.0/violeta.png)

As capturas da biblioteca usam músicas fictícias e respostas simuladas. A interface usa WebView2. O SDK de áudio do Spotify é carregado somente quando você pede a reprodução.

## Ouça do seu jeito

| Para fazer isso | Use |
| --- | --- |
| Ouvir arquivos sem importá-los | No modo nativo, arraste MP3 ou WAV para a janela ou pressione **Ctrl+O** |
| Controlar o player nativo | **Espaço** para tocar ou pausar, **←** e **→** para trocar de faixa |
| Mudar a aparência | Use o seletor na biblioteca ou **T** no modo nativo para alternar entre Violeta, Mar e Sol |
| Guardar músicas entre sessões | **Spotify e biblioteca → Minha lista sem login** |
| Encontrar outra gravação | **Versões** procura sugestões e oferece buscas no YouTube e SoundCloud |

A fila do player nativo dura até fechar a janela. A biblioteca mantém uma lista separada, com cópias dos arquivos importados e links que abrem nos serviços de origem. [Veja onde ficam os dados](docs/guia.md#minha-lista-e-privacidade).

## Instalação

1. Baixe [Fastify.exe](https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe) para **Windows 10 ou 11 x64**. Confira o [SHA-256 e a declaração assinada pelo GitHub Actions](docs/guia.md#como-verificar-as-assinaturas). O EXE usa Authenticode autoassinado. O Windows pode exibir editor desconhecido.
2. A biblioteca requer [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Abra o programa e selecione **Ouvir demonstração**. Pesquise por “Maré” e clique na música.
3. Para usar a biblioteca local, clique em **Sair → Minha lista sem login → Arquivos locais**.

## Conectar o Spotify

O streaming experimental exige Spotify Premium, Client ID próprio e suporte a conteúdo protegido. Cadastre `http://127.0.0.1:43821/callback` no painel de desenvolvedor do Spotify, informe o Client ID na biblioteca e autorize o acesso no navegador. [Configuração passo a passo](docs/guia.md#conectar-o-spotify).

A reprodução com conta real ainda precisa de validação. As sugestões de versões respeitam a disponibilidade regional. A pesquisa automática de vídeos requer chave própria da YouTube Data API. [Como buscar alternativas](docs/guia.md#quando-uma-música-está-indisponível).

## Desempenho e testes

Na [compilação 0.5.0 no Windows do GitHub Actions](https://github.com/arthurbritol/Fastify/actions/runs/49605434750), medimos cada janela separadamente, cinco segundos após abrir, sem login ou música tocando.

| Modo | Memória residente (WorkingSet64) | Memória privada comprometida |
| --- | ---: | ---: |
| Biblioteca com WebView2, 7 processos | 301,8 MiB | 137,8 MiB |
| Player nativo de MP3 e WAV | 18,1 MiB | Sem medição |

A soma da memória residente pode contar páginas compartilhadas mais de uma vez. A memória privada comprometida inclui memória que pode estar fora da RAM. As duas colunas não devem ser somadas. O teste não mede o streaming e ainda não há comparação controlada com o Spotify oficial.

O [teste da janela](smoke.ps1) verifica a interface e captura os três temas. O [workflow](.github/workflows/windows.yml) também testa a abertura da biblioteca. Esses testes não verificam a saída de som em hardware real.

## Ajuda e participação

[Guia completo](docs/guia.md) · [Solução de problemas](docs/guia.md#solução-de-problemas) · [Relatar um problema](https://github.com/arthurbritol/Fastify/issues) · [Compilar e contribuir](CONTRIBUTING.md) · [Histórico de versões](https://github.com/arthurbritol/Fastify/releases)

## Créditos

A organização deste README e a criação do modo nativo foram inspiradas no [ZapFast](https://github.com/crmne/zapfast). O Fastify usa [go-webview2](https://github.com/jchv/go-webview2) na biblioteca. Consulte os [avisos de terceiros](THIRD_PARTY.txt).

Projeto independente para uso pessoal, sem vínculo com Spotify, YouTube, SoundCloud ou o framework Fastify para Node.js.
