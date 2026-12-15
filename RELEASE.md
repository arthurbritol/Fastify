### Fastify 1.0 • Rust para Windows x64

Baixe **Fastify.exe**. Interface egui nativa, áudio local por Rodio e biblioteca SQLite. O WebView2 deixou de ser necessário. Arraste arquivos MP3, WAV, FLAC ou OGG ou selecione uma das demonstrações.

**Mudanças de compatibilidade**

- Spotify Connect controla a reprodução em um dispositivo Spotify ativo com Premium. O Fastify não recebe o streaming diretamente nesta versão. Use um celular, um alto-falante compatível ou outro cliente Spotify. O login usa Client ID próprio, navegador externo e PKCE.
- A biblioteca começa vazia. Adicione os arquivos originais novamente. A versão anterior e o perfil WebView2 continuam disponíveis. [Versão 0.5.0](https://github.com/arthurbritol/Fastify/releases/tag/v0.5.0).
- A integração com Spotify ainda precisa de validação com uma conta real.

O certificado Authenticode é autoassinado e temporário. O Windows pode indicar editor desconhecido. Não o instale como raiz confiável. Verifique a origem pelo GitHub CLI com o pacote da mesma versão.

```powershell
gh attestation verify Fastify.exe --repo arthurbritol/Fastify --bundle Fastify.sigstore.jsonl
```
