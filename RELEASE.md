### Fastify 1.4.1 • Rust para Windows x64

Baixe **Fastify.exe**. Interface egui nativa, áudio local por Rodio e biblioteca SQLite. O WebView2 deixou de ser necessário. Arraste arquivos MP3, WAV, FLAC ou OGG ou selecione uma das demonstrações.

**Mudanças de compatibilidade**

- Erros da Web API agora registram no log o endereço recusado e o motivo informado pelo Spotify (por exemplo, no erro 403), e a mensagem do Spotify aparece na tela.
- O Spotify agora toca neste computador. O Fastify se registra como dispositivo Spotify Connect (librespot) e o login é o normal da conta Premium no navegador, sem Client ID.
- Opção avançada: Client ID próprio em Ajustes, para Busca, Álbuns, Artistas, Podcasts e Fila usarem a cota do seu app do Spotify em vez da compartilhada.
- Corrige o fechamento ao tocar links do YouTube: o áudio vem em MP4 fragmentado, agora convertido para AAC antes de tocar, e formatos que o player não entende viram uma mensagem de erro em vez de fechar o app.
- Playlists, Curtidas, faixas de playlists e álbuns, tocar, pausar, próxima e anterior, e o que está tocando agora usam a conexão interna do Spotify (a mesma dos apps oficiais), sem a cota compartilhada da API. Busca, Álbuns, Artistas, Podcasts, Fila e adicionar a playlists ainda usam a API pública e podem mostrar o aviso de limite.
- Menos pedidos à API do Spotify: listas ficam em cache por 2 minutos, aparelhos e playlists só são consultados quando necessário, e o Retry-After do limite (429) é respeitado, com a contagem regressiva na tela. O Fastify usa o Client ID público do librespot, cuja cota é compartilhada com outros apps.
- A sessão do Spotify agora fica salva e é retomada ao abrir o app. Erros e travamentos são gravados em `%LOCALAPPDATA%\Fastify\fastify.log` (Ajustes > Registro). A bandeja e as teclas de mídia são desligadas na execução seguinte a um fechamento durante a inicialização.
- Novidades inspiradas no Spotifast: letras sincronizadas (Spotify e LRCLIB), álbuns, artistas, podcasts, fila e playlists, equalizador de 10 bandas, visualizador, ícone na bandeja, teclas de mídia, início com o Windows e novos temas.
- Links do YouTube e do SoundCloud são convertidos em áudio (yt-dlp, baixado na primeira vez com verificação SHA-256) e tocam dentro do Fastify.
- Capas do Spotify e dos links aparecem na lista e no player.
- A biblioteca começa vazia. Adicione os arquivos originais novamente. A versão anterior e o perfil WebView2 continuam disponíveis. [Versão 0.5.0](https://github.com/arthurbritol/Fastify/releases/tag/v0.5.0).
- A integração com Spotify ainda precisa de validação com uma conta real.

O certificado Authenticode é autoassinado e temporário. O Windows pode indicar editor desconhecido. Não o instale como raiz confiável. Verifique a origem pelo GitHub CLI com o pacote da mesma versão.

```powershell
gh attestation verify Fastify.exe --repo arthurbritol/Fastify --bundle Fastify.sigstore.jsonl
```
