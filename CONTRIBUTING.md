# Contribuir com o Fastify

O destino de distribuição é Windows x64. Use Rust estável (1.90 ou superior), Visual Studio Build Tools com ferramentas C++ e Windows SDK. Mantenha Cargo.lock no controle de versão. O backend DX12 do wgpu 24 e gpu-allocator 0.27 precisam usar a mesma versão de windows (0.58).

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
.\target\release\fastify.exe
```

O comando `fastify.exe --smoke` usa um banco em memória, salva native.png na pasta atual e encerra. Execute em uma pasta de teste. Para validar os decodificadores com arquivos reais, defina FASTIFY_FIXTURES para uma pasta com Faixa.mp3, Faixa.wav, Faixa.flac e Faixa.ogg estéreo a 44,1 kHz, com sinal audível por pelo menos quatro segundos. Para testar a saída, defina FASTIFY_SOUND_TEST para um arquivo curto. Para gerar os arquivos, use `python -m pip install imageio-ffmpeg` e `python fixtures.py`. Execute `cargo test --locked --test media media_files -- --ignored --nocapture` para validar os decodificadores e `cargo test --locked --test media audio_output -- --ignored` para a saída de áudio.

- src/main.rs mantém a navegação, o estado da reprodução e a comunicação com o worker.
- src/view.rs contém painéis egui, controles e lista virtualizada.
- src/lib.rs implementa áudio, SQLite e modelo de faixa.
- src/spotify.rs implementa PKCE, Web API e consultas opcionais ao YouTube.

Não envie credenciais ou bibliotecas pessoais. Teste as alterações em uma conta de desenvolvimento autorizada e descreva a versão do Windows e a fonte de áudio no pull request.

Para publicar, atualize VERSION, Cargo.toml, Cargo.lock e RELEASE.md juntos. O workflow compila, assina, verifica o EXE e publica versões inéditas de main. O script notices.py reúne as licenças disponíveis nos pacotes Rust. A versão 0.5.0 continua acessível pela tag v0.5.0.
