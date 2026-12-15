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

O banco fica em `%LOCALAPPDATA%\Fastify\library.sqlite3`. Ele armazena caminhos, títulos, links, referências do Spotify, tema e Client ID. Não apague os arquivos originais. Se mover uma faixa, remova a entrada antiga e importe novamente. Para um backup, feche o programa e copie o banco e seus arquivos de música separadamente.

### Dados da versão anterior

A versão 0.5.0 armazenava sua lista em um perfil do WebView2 em `%LOCALAPPDATA%\Fastify\WebView2`. O Fastify 1.0 preserva essa pasta e não importa os dados automaticamente. Para consultar a lista antiga, use o [EXE anterior](https://github.com/arthurbritol/Fastify/releases/download/v0.5.0/Fastify.exe). Guarde as duas versões em diretórios separados e feche a anterior antes de autorizar o Spotify.

## Spotify Connect

1. Acesse o [painel do Spotify](https://developer.spotify.com/dashboard) com uma conta Premium. Crie um app para uso pessoal ou use seu app existente com acesso à Web API.
2. Adicione exatamente `http://127.0.0.1:43821/callback` como Redirect URI e salve.
3. Em **Spotify Connect**, cole o Client ID e clique em **Conectar Spotify**. Não informe senha ou Client Secret no Fastify.
4. Autorize em accounts.spotify.com pelo navegador padrão. Durante o login o aplicativo escuta apenas em 127.0.0.1, por até dois minutos. A sessão usa PKCE e tokens em memória.
5. Abra o Spotify no aparelho de destino. Clique em **Atualizar dispositivos**, escolha o aparelho e pesquise uma música. **Ver reprodução atual** consulta o estado da conta. O controle de volume depende do destino.
6. Ao terminar, use **Sair da conta**. Fechar o controle remoto não encerra necessariamente a reprodução no outro aparelho.

Conectado, o campo de busca consulta o catálogo do Spotify. Desconectado, procura nomes da biblioteca local e das demonstrações. **Playlists**, **Curtidas** e **Fila** dependem das permissões da conta. **Faixas** pode ficar indisponível em playlists de terceiros. A reprodução de uma playlist usa o contexto do Spotify. Para faixas isoladas, o player usa a seleção e os próximos itens disponíveis da página.

## Faixas indisponíveis e links

Clique em **Versões** para procurar outra gravação ou abrir uma pesquisa no YouTube ou SoundCloud. As informações de disponibilidade vêm da API e podem estar incompletas. Não há alteração do país da conta.

Se quiser sugestões automáticas ao abrir **Versões**, habilite a [YouTube Data API v3](https://developers.google.com/youtube/v3/getting-started), restrinja a chave a esse serviço e cole-a em **Links**. O título e o artista serão enviados ao Google, com o Brasil como região da pesquisa. Cada busca consome cota. A chave fica na memória do aplicativo até sair do programa ou limpar o campo. Links abrem no navegador.

## Problemas comuns

| Sintoma | O que verificar |
| --- | --- |
| Sem saída local | Confira o dispositivo de áudio padrão e o formato do arquivo |
| Janela não abre | Confira Windows x64, drivers de vídeo e suporte a DirectX 12 |
| Porta ocupada | Feche a versão anterior ou outra tentativa de login na porta 43821 |
| Dispositivo ausente | Inicie uma faixa no Spotify oficial no aparelho de destino e atualize a lista |
| Spotify 403 ou 429 | Confira plano e permissões ou aguarde o limite de requisições ser restabelecido |

Ao [relatar um problema](https://github.com/arthurbritol/Fastify/issues), remova dados pessoais, tokens, códigos de acesso e chaves.
