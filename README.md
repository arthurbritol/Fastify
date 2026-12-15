# Fastify

Player experimental para Windows x64 com temas Violeta, Mar e Sol, busca de músicas, playlists e curtidas. Usa o Web Playback SDK e a Web API do Spotify em uma janela do Edge. O aplicativo oficial permanece intacto.

## Como abrir

1. Em [Actions → Windows](https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml), abra a execução concluída com sucesso. Na seção Artifacts, baixe Fastify-Windows-x64 e extraia o ZIP.
2. Execute Fastify.exe. O executável é de desenvolvimento e não tem assinatura digital. Se o Edge não abrir, acesse http://127.0.0.1:43821 no Edge enquanto o console estiver aberto.
3. Experimente **Ouvir demonstração** para testar o áudio offline. Use **Sair** para voltar à configuração.
4. Para encerrar, clique em **Sair**, feche a janela do player e feche o console.

## Conectar o Spotify Premium

1. Entre no [Dashboard](https://developer.spotify.com/dashboard) com a conta Premium e crie um app para uso pessoal. Selecione Web API e Web Playback SDK.
2. Em Redirect URIs, adicione exatamente `http://127.0.0.1:43821/callback` e salve.
3. Copie o Client ID para o Fastify e clique em **Conectar**. Faça login apenas na página oficial do Spotify. Nunca compartilhe o Client Secret.
4. Aguarde suas playlists e clique em uma delas para tocar. Em Busca e Curtidas, a fila inclui até dez faixas da página escolhida.

O acesso depende das permissões de desenvolvedor do Spotify e do suporte a conteúdo protegido no Edge. O login usa OAuth com PKCE. Tema e Client ID ficam no navegador. O token de renovação fica na sessão da aba e é removido ao sair.

## Desenvolvimento

Com Go 1.24 ou posterior na pasta do projeto, execute `go run main.go`. Para compilar no Windows, use `go build -trimpath -ldflags="-s -w" -o Fastify.exe main.go`. O HTML é incorporado ao executável.

Para testar com Python, Playwright e Chromium, mantenha o servidor aberto e rode `python test.py` no Linux com Chromium em /usr/bin/chromium. O teste usa respostas simuladas para o Spotify.

A interface usa JavaScript puro, paginação e carregamento sob demanda do SDK. Ainda é preciso comparar CPU e memória no Windows, incluindo os processos do Edge. Uso pessoal e experimental sujeito às [políticas do Spotify](https://developer.spotify.com/policy).
