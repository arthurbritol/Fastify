### Fastify para Windows x64

Baixe **Fastify.exe**. A biblioteca abre diretamente. Selecione **Ouvir demonstração** para pesquisar e tocar três faixas locais sem login. Para iniciar o player nativo de MP3 e WAV, use `Fastify.exe --local`.

- Barra de pesquisa no topo, biblioteca lateral, playlists em grade, fila do Spotify e controles fixos. Veja busca.png, tocando.png e versoes.png com dados simulados.
- O mecanismo do Spotify só é carregado ao solicitar reprodução. A paginação limita os elementos mantidos na tela.
- Spotify Premium, Client ID próprio e WebView2 necessários para streaming. A reprodução protegida com uma conta real permanece em validação.

### Assinaturas

O EXE contém uma assinatura Authenticode autoassinada com uma chave temporária de compilação. O Windows não reconhece o editor como confiável e pode exibir avisos. Não instale certificados para contornar esses avisos. Confira a origem do executável com GitHub CLI atualizado e o arquivo Fastify.sigstore.jsonl da mesma versão.

```powershell
gh attestation verify Fastify.exe --repo arthurbritol/Fastify --bundle Fastify.sigstore.jsonl
```
