# Fastify

[**Baixar Fastify.exe para Windows x64**](https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe) · [Todas as versões](https://github.com/arthurbritol/Fastify/releases) · [Relatar um problema](https://github.com/arthurbritol/Fastify/issues)

Player experimental em português para ouvir arquivos locais, consultar a biblioteca do Spotify e encontrar outras versões de músicas. O Fastify abre em uma janela própria, com os temas Violeta, Mar e Sol. Projeto independente, sem vínculo com Spotify, YouTube, SoundCloud ou o framework Fastify para Node.js.

## Primeiros passos

1. Use Windows 10 ou 11 de 64 bits (x64) com o [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Em muitos PCs ele já vem instalado.
2. Baixe **Fastify.exe** em **Releases → Assets**. O ZIP de código-fonte é para desenvolvimento. O executável não tem assinatura digital. Confira a origem e o hash antes de executar.
3. Abra o EXE. Para experimentar sem conta, escolha **Ouvir demonstração**. Para ouvir suas músicas, clique em **Minha lista sem login → + Arquivos locais** e selecione um ou mais arquivos, como MP3, WAV ou FLAC. Os formatos aceitos dependem dos codecs do WebView2.
4. Selecione a faixa para tocar. Ajuste o tema no canto superior direito. **Sair** encerra a sessão e volta à tela inicial. Fechar a janela encerra o aplicativo e o servidor local.

Para conferir a integridade, abra o PowerShell na pasta do download e compare o resultado com [SHA256SUMS.txt](https://github.com/arthurbritol/Fastify/releases/latest/download/SHA256SUMS.txt) da mesma versão.

```powershell
Get-FileHash .\Fastify.exe -Algorithm SHA256
```

## Conectar o Spotify

O streaming exige **Spotify Premium**, acesso ao painel de desenvolvedor, internet e suporte à reprodução protegida no WebView2. A reprodução com conta real ainda está em validação. Você pode usar os arquivos locais sem essas credenciais.

1. Entre no [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) e crie um app pessoal com **Web API** e **Web Playback SDK**.
2. Em **Redirect URIs**, adicione exatamente o endereço abaixo e salve. Use o IP indicado e mantenha a porta e o caminho.

   ```text
   http://127.0.0.1:43821/callback
   ```

3. Copie apenas o **Client ID** do painel, cole no Fastify e selecione **Conectar**. Nunca informe o Client Secret, a senha ou um token no aplicativo ou em uma issue.
4. Autorize no navegador padrão, em accounts.spotify.com. Mantenha o Fastify aberto. Quando a página confirmar o retorno, feche a aba e volte ao programa.
5. Abra **Playlists** ou **Curtidas**, ou pesquise por título e artista. Clique na playlist para tocar ou use **Ver faixas** quando permitido pela API. O Spotify pode restringir o acesso a playlists de terceiros. A fila de busca e curtidas usa as faixas reproduzíveis da página selecionada.

## Quando uma música está indisponível

- O aviso **Indisponível na sua região** aparece quando o Spotify informa uma restrição de mercado. **Indisponível** indica outro impedimento ou motivo desconhecido. A ausência de aviso não garante reprodução.
- Clique na faixa bloqueada ou em **Versões**. O Fastify consulta o Spotify por título e artista e exibe sugestões. Verifique álbum, gravação e artista antes de escolher. Uma busca sem resultados também oferece links externos.
- **YouTube** e **SoundCloud** abrem a pesquisa no navegador padrão. A disponibilidade é determinada por cada serviço. O programa não altera a região da conta nem remove restrições de licenciamento.
- Para receber sugestões automáticas de vídeos, ative a [YouTube Data API v3](https://developers.google.com/youtube/v3/getting-started) em um projeto pessoal e restrinja a chave a essa API. Cole a chave em **Adicionar link ou configurar busca no YouTube**. Ao procurar versões, o app envia título e artista ao Google, com o Brasil como região de pesquisa. As consultas usam a cota do seu projeto. A chave é opcional e fica na memória da página até você sair ou fechar o aplicativo.

## Minha lista e privacidade

Use **+ Lista** nas faixas do Spotify e **+ Minha lista** nos resultados do YouTube. Para guardar um link, expanda **Adicionar link ou configurar busca no YouTube**, cole uma URL HTTPS do YouTube ou SoundCloud, dê um nome e clique em **Salvar**.

A lista reúne as fontes em um só lugar. Arquivos locais avançam entre si. O Spotify mantém sua própria fila. Links externos abrem no serviço de origem e exigem interação lá. Não há transição automática entre serviços.

- O aplicativo escuta apenas no endereço local 127.0.0.1, porta 43821. O login usa OAuth com PKCE. O token de renovação permanece na sessão da janela.
- Tema, Client ID, lista e cópias dos áudios importados ficam no perfil WebView2 em `%LOCALAPPDATA%\Fastify\WebView2`. Reserve espaço para os arquivos. **Remover** apaga a cópia da biblioteca e preserva o original.
- A lista é compartilhada por quem usa o mesmo perfil do Windows, inclusive após **Sair**. Para apagar todos os dados locais, feche o programa e exclua apenas essa pasta do Fastify. Antes, confirme que tem os arquivos originais.
- O aplicativo não modifica a instalação oficial do Spotify. Para atualizar, feche a janela e substitua o EXE pela nova versão.

## Solução de problemas

| Sintoma | O que conferir |
| --- | --- |
| Janela não abre ou fica em branco | Atualize o WebView2 Runtime e confira se outra instância está usando a porta 43821. |
| Redirect URI inválida | Confira o endereço completo acima, sem barra final. |
| Spotify 403 ou falha de reprodução | Confira Premium, permissões do app, suporte a conteúdo protegido e acesso da conta ao modo de desenvolvimento. |
| Spotify 429 | Aguarde antes de tentar novamente. A API limitou as consultas. |
| Não aparecem sugestões de vídeos | Confira a chave, a API ativada e a cota do Google. Os links de busca funcionam sem chave. |

## Desenvolvimento e publicação

Requer Go 1.24.4 ou posterior e Windows x64 com WebView2. No PowerShell, dentro da pasta do projeto, execute os comandos abaixo.

```powershell
go mod download
go build -trimpath -ldflags="-s -w -H=windowsgui" -o Fastify.exe .
.\Fastify.exe
```

A interface usa JavaScript puro incorporado ao executável Go. O WebView2 usa processos auxiliares. Não há benchmark que demonstre menor uso de memória ou CPU que o cliente oficial.

Para testar a interface no Linux, sirva apenas o HTML em uma pasta temporária, com Python, Playwright e Chromium em /usr/bin/chromium.

```bash
python -m pip install playwright
web=$(mktemp -d)
cp index.html "$web/"
python -m http.server 43821 --bind 127.0.0.1 --directory "$web"
```

Em outro terminal, execute `python test.py`. O teste usa áudio local e respostas simuladas do Spotify e do YouTube. O [workflow Windows](https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml) compila o EXE e verifica a abertura da interface no Windows. Para publicar uma versão, atualize `VERSION` e `RELEASE.md` no mesmo commit em main. O workflow publica o executável, o hash e os avisos de terceiros se a versão ainda não existir.

Uso experimental pessoal sujeito às [políticas do Spotify](https://developer.spotify.com/policy), aos [termos do YouTube](https://www.youtube.com/t/terms) e aos [termos do SoundCloud](https://soundcloud.com/terms-of-use). Consulte [THIRD_PARTY.txt](THIRD_PARTY.txt) para as licenças de dependências.
