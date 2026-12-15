# Guia do Fastify

[Voltar ao início](../README.md) · [Baixar o executável](https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.exe)

## Player local

Execute `Fastify.exe --local` e arraste arquivos MP3 ou WAV para a janela. Uma nova seleção entra no fim da fila e a primeira faixa adicionada começa a tocar. Clique na barra de progresso para mudar de posição. O modo local usa os codecs do Windows e o volume do sistema. Os arquivos permanecem na pasta original. A fila e o tema local são temporários.

| Atalho | Ação |
| --- | --- |
| Ctrl+O | Abrir um ou mais arquivos |
| Espaço | Tocar ou pausar |
| ← / → | Faixa anterior ou próxima |
| T | Alternar entre Violeta, Mar e Sol |
| B | Abrir Spotify e biblioteca |

## Biblioteca completa

Abra **Fastify.exe** para entrar na biblioteca. Se já estiver no player local, clique em **Spotify e biblioteca**. A reprodução local é pausada quando você abre a biblioteca pelo botão. As janelas são independentes. Feche ambas para encerrar tudo. Quem usava a versão 0.2.0 encontra a antiga lista nesta janela, no mesmo perfil do Windows.

### Requisitos e primeiro acesso

1. Use Windows 10 ou 11 de 64 bits (x64) com o [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Em muitos PCs ele já vem instalado.
2. Baixe **Fastify.exe** em **Releases → Assets**. O ZIP de código-fonte é para desenvolvimento. Confira a origem e o hash antes de executar. Leia abaixo como verificar as assinaturas.
3. Abra a biblioteca. Para experimentar sem conta, escolha **Ouvir demonstração**. Para ouvir suas músicas, clique em **Minha lista sem login → Arquivos locais** e selecione um ou mais arquivos, como MP3, WAV ou FLAC. Os formatos aceitos dependem dos codecs do WebView2.
4. Selecione a faixa para tocar. Ajuste o tema no canto superior direito. **Sair** encerra a sessão e volta à tela inicial. Fechar a biblioteca encerra seu servidor local.

Para conferir a integridade, abra o PowerShell na pasta do download e compare o resultado com [SHA256SUMS.txt](https://github.com/arthurbritol/Fastify/releases/latest/download/SHA256SUMS.txt) da mesma versão.

```powershell
Get-FileHash .\Fastify.exe -Algorithm SHA256
```

### Como verificar as assinaturas

Desde a versão 0.4.0, o Fastify tem uma assinatura Authenticode autoassinada. A chave temporária é descartada ao final da etapa de assinatura. O certificado muda de uma compilação para outra e não comprova a identidade do editor perante o Windows. Não o instale como raiz confiável. O Windows pode indicar editor desconhecido ou emitir avisos do SmartScreen.

Para verificar a origem no GitHub, baixe o [pacote Sigstore](https://github.com/arthurbritol/Fastify/releases/latest/download/Fastify.sigstore.jsonl) da mesma release que o EXE. Em um PowerShell com [GitHub CLI](https://cli.github.com/) atualizado, execute na pasta de download o comando abaixo. Ele verifica a declaração assinada que vincula o hash do executável ao repositório.

```powershell
gh attestation verify Fastify.exe --repo arthurbritol/Fastify --bundle Fastify.sigstore.jsonl
```

Se a verificação falhar, não execute o arquivo.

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

## Buscar e ouvir

Use **Ctrl+K** para focar a busca, digite o nome da música e pressione Enter. Selecione uma linha para tocar. A barra inferior reúne faixa atual, pausa, avanço, retorno, posição e volume. Ao abrir **Fila**, o app consulta o dispositivo ativo do Spotify. Clicar em uma faixa da fila inicia uma sequência com as músicas exibidas. Os resultados aparecem em páginas para limitar o uso de memória. A barra lateral continua acessível enquanto você navega.

Em **Ouvir demonstração**, pesquise por Órbita, Maré baixa ou Luz de abril. Em **Minha lista sem login**, a busca filtra sua lista salva. Para buscar no catálogo do Spotify, conecte a conta.

## Quando uma música está indisponível

- O aviso **Indisponível na sua região** aparece quando o Spotify informa uma restrição de mercado. **Indisponível** indica outro impedimento ou motivo desconhecido. A ausência de aviso não garante reprodução.
- Clique na faixa bloqueada ou em **Versões**. O Fastify consulta o Spotify por título e artista e exibe sugestões. Verifique álbum, gravação e artista antes de escolher. Uma busca sem resultados também oferece links externos.
- **YouTube** e **SoundCloud** abrem a pesquisa no navegador padrão. A disponibilidade é determinada por cada serviço. O programa não altera a região da conta nem remove restrições de licenciamento.
- Para receber sugestões automáticas de vídeos, ative a [YouTube Data API v3](https://developers.google.com/youtube/v3/getting-started) em um projeto pessoal e restrinja a chave a essa API. Cole a chave em **Links e ajustes**. Ao procurar versões, o app envia título e artista ao Google, com o Brasil como região de pesquisa. As consultas usam a cota do seu projeto. A chave é opcional e fica na memória da página até você sair ou fechar o aplicativo.

## Minha lista e privacidade

Use **+ Lista** nas faixas do Spotify e **+ Minha lista** nos resultados do YouTube. Para guardar um link, abra **Links e ajustes**, cole uma URL HTTPS do YouTube ou SoundCloud, dê um nome e clique em **Salvar**.

A lista reúne as fontes em um só lugar. Arquivos locais avançam entre si. O Spotify mantém sua própria fila. Links externos abrem no serviço de origem e exigem interação lá. Não há transição automática entre serviços.

- A biblioteca escuta apenas no endereço local 127.0.0.1, porta 43821. O login usa OAuth com PKCE. O token de renovação permanece na sessão da janela.
- Tema, Client ID, lista e cópias dos áudios importados ficam no perfil WebView2 em `%LOCALAPPDATA%\Fastify\WebView2`. Reserve espaço para os arquivos. **Remover** apaga a cópia da biblioteca e preserva o original.
- A lista é compartilhada por quem usa o mesmo perfil do Windows, inclusive após **Sair**. Para apagar todos os dados locais, feche o programa e exclua apenas essa pasta do Fastify. Antes, confirme que tem os arquivos originais.
- O aplicativo não modifica a instalação oficial do Spotify. Para atualizar, feche as duas janelas e substitua o EXE pela nova versão.

## Solução de problemas

| Sintoma | O que conferir |
| --- | --- |
| Janela não abre ou fica em branco | Atualize o WebView2 Runtime e confira se outra instância está usando a porta 43821. |
| Redirect URI inválida | Confira o endereço completo acima, sem barra final. |
| Spotify 403 ou falha de reprodução | Confira Premium, permissões do app, suporte a conteúdo protegido e acesso da conta ao modo de desenvolvimento. |
| Spotify 429 | Aguarde antes de tentar novamente. A API limitou as consultas. |
| Não aparecem sugestões de vídeos | Confira a chave, a API ativada e a cota do Google. Os links de busca funcionam sem chave. |

