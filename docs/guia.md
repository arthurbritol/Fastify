# Guia do Fastify 1.0

[Início](../README.md) · [Downloads](https://github.com/arthurbritol/Fastify/releases)

## Verificar o download

Baixe Fastify.exe, Fastify.sigstore.jsonl e SHA256SUMS.txt da mesma versão. Com o [GitHub CLI](https://cli.github.com/) atualizado, abra o PowerShell na pasta de download.

```powershell
gh attestation verify Fastify.exe --repo arthurbritol/Fastify --bundle Fastify.sigstore.jsonl
Get-FileHash .\Fastify.exe -Algorithm SHA256
```

Confira se a verificação associa o arquivo ao repositório e compare o hash com SHA256SUMS.txt. Se falhar, não execute. A assinatura Authenticode usa certificado temporário autoassinado. O Windows pode indicar editor desconhecido ou mostrar avisos do SmartScreen. Não instale o certificado como raiz confiável.

## Biblioteca

**Início** mostra as últimas inclusões ou as três demonstrações. A janela aceita arquivos arrastados individualmente ou em lote. Também é possível abrir um arquivo por argumento, por exemplo `Fastify.exe "C:\Musicas\Artista - Faixa.mp3"`. O nome no padrão Artista - Faixa permite separar os dois campos. O player lê os arquivos do disco.

Em **Minha lista**, os itens ficam na ordem de inclusão, com o mais recente primeiro. Ao clicar em um arquivo, o Fastify monta a fila com o áudio local da tela. O controle de posição depende do suporte à busca temporal de cada formato. A fila não inicia links externos automaticamente.

O banco fica em `%LOCALAPPDATA%\Fastify\library.sqlite3`. Ele armazena caminhos, títulos, links, referências do Spotify, tema e preferências. Não apague os arquivos originais. Se mover uma faixa, remova a entrada antiga e importe novamente. Para um backup, feche o programa e copie o banco e seus arquivos de música separadamente.

### Dados da versão anterior

A versão 0.5.0 armazenava sua lista em um perfil do WebView2 em `%LOCALAPPDATA%\Fastify\WebView2`. O Fastify 1.0 preserva essa pasta e não importa os dados automaticamente. Para consultar a lista antiga, use o [EXE anterior](https://github.com/arthurbritol/Fastify/releases/download/v0.5.0/Fastify.exe). Guarde as duas versões em diretórios separados e feche a anterior antes de autorizar o Spotify.

## Spotify Connect

1. Em **Spotify Connect**, clique em **Entrar com o Spotify** e entre com uma conta Premium no navegador padrão. Não é preciso criar app nem informar Client ID. Durante o login o aplicativo escuta apenas em 127.0.0.1 (porta 8898).
2. Depois do login, o Fastify aparece como dispositivo e já vem selecionado. Pesquise ou abra uma playlist e use **Tocar**. O áudio sai neste computador.
3. Para tocar em outro aparelho, abra o Spotify nele, clique em **Atualizar dispositivos** e escolha o destino. **Ver reprodução atual** consulta o estado da conta.
6. Ao terminar, use **Sair da conta**. Ao sair, o dispositivo Fastify deixa de aparecer no Spotify.

Conectado, o campo de busca consulta o catálogo do Spotify. Desconectado, procura nomes da biblioteca local e das demonstrações. **Playlists**, **Curtidas** e **Fila** dependem das permissões da conta. **Faixas** pode ficar indisponível em playlists de terceiros. A reprodução de uma playlist usa o contexto do Spotify. Para faixas isoladas, o player usa a seleção e os próximos itens disponíveis da página.

## Links do YouTube e do SoundCloud

Ao tocar um link de vídeo ou faixa, o Fastify converte o áudio e toca na própria janela, com a capa do vídeo. Na primeira vez ele baixa o conversor [yt-dlp](https://github.com/yt-dlp/yt-dlp) do GitHub oficial para `%LOCALAPPDATA%\Fastify\tools` e confere o SHA-256 publicado. Os áudios convertidos ficam em `%LOCALAPPDATA%\Fastify\links` e ficam guardados para tocar de novo sem converter. Se a pasta passar de 2 GB, os mais antigos são removidos. Para liberar espaço, apague a pasta quando quiser. Respeite os termos de cada serviço e use apenas conteúdo que você tem direito de ouvir. Se um link parar de funcionar, apague `tools\yt-dlp.exe` para baixar a versão mais recente.

## Biblioteca, fila e playlists

Depois de entrar, a barra lateral mostra Playlists, Álbuns, Artistas, Podcasts, Curtidas e Fila. **Abrir** mostra as faixas de uma lista (artistas mostram as músicas mais tocadas). **+ Fila** adiciona a faixa ao fim da fila do aparelho que está tocando, e o botão direito na faixa oferece **Adicionar à playlist**, **Copiar link** e **Copiar título e artista**. O Spotify só permite editar playlists que você criou ou colaborou. O Fastify adiciona ao fim da fila; reordenar ou remover itens da fila do Spotify não é possível pela API.

### O que usa a conexão interna e o que usa a API pública

Sem um Client ID próprio, o Fastify usa o Client ID público do librespot, cuja cota da API é dividida com outros apps e costuma estar esgotada. Por isso o que importa para ouvir música não depende dela: **Playlists, Curtidas, faixas de playlists e álbuns, tocar, pausar, próxima, anterior e o que está tocando** usam a conexão interna do Spotify. **Busca, Álbuns salvos, Artistas, Podcasts, Fila e adicionar a playlists** ainda usam a API pública e podem mostrar "Limite do Spotify. Tente de novo em N s".

## Client ID próprio (opcional)

Em **Ajustes > Avançado** dá para usar o seu próprio app do Spotify na API pública, o que tira Busca, Álbuns, Artistas, Podcasts e Fila da cota compartilhada:

1. Abra o [painel de desenvolvedor](https://developer.spotify.com/dashboard), clique em **Create app** e marque **Web API**.
2. Em **Redirect URIs**, cadastre exatamente `http://127.0.0.1:8989/login`.
3. Cole o Client ID (nunca o Client Secret) em **Ajustes > Avançado** e clique em **Conectar**. Aprove no navegador.

O Client ID e o token de renovação ficam em `%LOCALAPPDATA%\Fastify\spotify`. **Remover** apaga ambos. O login de reprodução continua o mesmo, sem Client ID. Um app em modo de desenvolvimento atende poucas contas e o Spotify limita o que ele pode ler, como playlists do próprio Spotify, mas as playlists continuam abrindo pela conexão interna.

## Letras

A aba **Letras** busca a letra da faixa que está tocando. Para faixas do Spotify ele tenta primeiro a transcrição do próprio Spotify e depois o [LRCLIB](https://lrclib.net). Arquivos locais e links usam o LRCLIB, pelo artista e título.

## Equalizador e visualizador

O **Equalizador** tem 10 bandas de 31 Hz a 16 kHz, de -12 a +12 dB, e predefinições. Vale para áudio local, links convertidos e o Spotify tocando no Fastify. Não afeta outros aparelhos Spotify. O **Visualizador** mostra o espectro ou a onda do que o Fastify está tocando. O MilkDrop do Spotifast não está incluído.

## Bandeja, teclas de mídia e temas

Em **Ajustes** você escolhe o tema (Violeta, Mar, Sol, Escuro, Claro, Sistema ou Personalizado, com cor de destaque), liga a bandeja e o início com o Windows. Com a bandeja ligada, fechar a janela a minimiza e a música continua; o menu do ícone tem Abrir, Tocar ou pausar, Próxima, Anterior e Sair. As teclas de mídia tocam, pausam e trocam de faixa com a janela em segundo plano. Se outro programa já usa uma tecla, essa tecla não funciona no Fastify.

## Sessão do Spotify e registro de erros

O login fica salvo em `%LOCALAPPDATA%\Fastify\spotify` (credenciais reutilizáveis do librespot e o token de renovação), em texto, na sua conta do Windows. **Sair da conta** apaga esses arquivos. Erros e falhas vão para `%LOCALAPPDATA%\Fastify\fastify.log`; envie esse arquivo ao relatar um problema.

## Capas

As capas de faixas e playlists do Spotify e as miniaturas dos links aparecem na lista e no player. Elas são baixadas em segundo plano. Sem imagem, o disco desenhado continua como substituto.

## Faixas indisponíveis e pesquisa

Clique em **Versões** para procurar outra gravação ou abrir uma pesquisa no YouTube ou SoundCloud. As informações de disponibilidade vêm da API e podem estar incompletas. Não há alteração do país da conta.

Se quiser sugestões automáticas ao abrir **Versões**, habilite a [YouTube Data API v3](https://developers.google.com/youtube/v3/getting-started), restrinja a chave a esse serviço e cole-a em **Links**. O título e o artista serão enviados ao Google, com o Brasil como região da pesquisa. Cada busca consome cota. A chave fica na memória do aplicativo até sair do programa ou limpar o campo. Links abrem no navegador.

## Problemas comuns

| Sintoma | O que verificar |
| --- | --- |
| Sem saída local | Confira o dispositivo de áudio padrão e o formato do arquivo |
| Janela não abre | Confira Windows x64, drivers de vídeo e suporte a DirectX 12 |
| Porta ocupada | Feche a versão anterior ou outra tentativa de login na porta 8898 |
| Dispositivo ausente | Inicie uma faixa no Spotify oficial no aparelho de destino e atualize a lista |
| Spotify 403 ou 429 | Confira plano e permissões ou aguarde o limite de requisições ser restabelecido |

Ao [relatar um problema](https://github.com/arthurbritol/Fastify/issues), remova dados pessoais, tokens, códigos de acesso e chaves.
