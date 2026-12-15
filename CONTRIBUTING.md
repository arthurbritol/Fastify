# Contribuir com o Fastify

Descreva o problema ou melhoria em uma issue. Para alterações de código, envie um pull request com os passos de teste. Inclua a versão do Windows e o modo usado. Remova dados da conta, caminhos pessoais, chaves e tokens dos registros.

## Desenvolvimento e publicação

Requer Go 1.24.4 ou posterior e Windows x64 com WebView2. No PowerShell, dentro da pasta do projeto, execute os comandos abaixo.

```powershell
go mod download
go build -trimpath -ldflags="-s -w -H=windowsgui" -o Fastify.exe .
.\Fastify.exe
```

O modo local fica em desktop_windows.go e usa Win32, GDI e MCI. A biblioteca usa JavaScript puro incorporado ao executável Go em main.go. O WebView2 usa processos auxiliares. Não há benchmark que demonstre menor uso de memória ou CPU que o cliente oficial.

Para testar a interface no Linux, sirva apenas o HTML em uma pasta temporária, com Python, Playwright e Chromium em /usr/bin/chromium.

```bash
python -m pip install playwright
web=$(mktemp -d)
cp index.html "$web/"
python -m http.server 43821 --bind 127.0.0.1 --directory "$web"
```

Em outro terminal, execute `python test.py` e `python preview.py`. O teste usa áudio local e respostas simuladas do Spotify e do YouTube. O [workflow Windows](https://github.com/arthurbritol/Fastify/actions/workflows/windows.yml) compila o EXE e testa a janela local, captura os temas, registra a memória em repouso e verifica o carregamento da biblioteca no Windows. Para publicar uma versão, atualize `VERSION` e `RELEASE.md` no mesmo commit em main. O workflow assina o EXE com um certificado autoassinado temporário e verifica a proveniência assinada via GitHub Actions. Publica o executável, o pacote Sigstore, o hash, as capturas e os avisos de terceiros se a versão ainda não existir.


Uso experimental pessoal sujeito às [políticas do Spotify](https://developer.spotify.com/policy), aos [termos do YouTube](https://www.youtube.com/t/terms) e aos [termos do SoundCloud](https://soundcloud.com/terms-of-use). Consulte [THIRD_PARTY.txt](THIRD_PARTY.txt) para as licenças de dependências.
