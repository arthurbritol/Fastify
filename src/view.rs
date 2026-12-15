use super::*;
#[derive(Clone, Copy)]
struct Palette {
    bg: C,
    rail: C,
    card: C,
    ink: C,
    muted: C,
    a: C,
    dark: C,
}
fn hex(n: u32) -> C {
    C::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
impl Palette {
    fn get(i: usize) -> Self {
        let [bg, rail, card, ink, muted, a, dark] = match i {
            1 => [
                0x0b1719, 0x081213, 0x183034, 0xf0ffff, 0x9ebdbb, 0x7ae3ca, 0x082821,
            ],
            2 => [
                0xfbf6ee, 0xf2eadd, 0xefe2d4, 0x301e1b, 0x795e53, 0x9a4226, 0xfff8eb,
            ],
            _ => [
                0x13131c, 0x0d0d14, 0x232334, 0xf4f2ff, 0xabaac3, 0xc3a3ff, 0x21163a,
            ],
        };
        Self {
            bg: hex(bg),
            rail: hex(rail),
            card: hex(card),
            ink: hex(ink),
            muted: hex(muted),
            a: hex(a),
            dark: hex(dark),
        }
    }
}
fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!(
            "{}…",
            s.chars().take(n.saturating_sub(1)).collect::<String>()
        )
    } else {
        s.into()
    }
}
fn btn(ui: &mut Ui, name: &str, w: f32, h: f32, bg: C, fg: C) -> bool {
    ui.add_sized(
        [w, h],
        Button::new(RichText::new(name).color(fg).size(14.))
            .fill(bg)
            .stroke(Stroke::NONE)
            .corner_radius(9),
    )
    .clicked()
}
fn disk(p: &Painter, c: Pos2, r: f32, seed: usize, a: C) {
    let accent = [a, hex(0x66d7c2), hex(0xffad79), hex(0xf18faf)][seed % 4];
    p.rect_filled(
        Rect::from_center_size(c, Vec2::splat(r * 2.)),
        r.min(13.) as u8,
        accent,
    );
    p.circle_filled(c, r * 0.83, hex(0x181723));
    for k in 0..4 {
        p.circle_stroke(
            c,
            r * (0.46 + k as f32 * 0.09),
            Stroke::new(0.7f32, hex(0x363544)),
        );
    }
    p.circle_filled(c, r * 0.31, accent);
    p.circle_filled(c, r * 0.075, hex(0x181723));
}
fn line(p: &Painter, pt: Pos2, s: &str, size: f32, c: C) {
    p.text(pt, Align2::LEFT_CENTER, s, FontId::proportional(size), c);
}
impl App {
    /// Capa da faixa; sem imagem, o disco desenhado continua como substituto.
    fn art(&self, p: &Painter, url: &str, c: Pos2, r: f32, seed: usize, a: C) {
        let rect = Rect::from_center_size(c, Vec2::splat(r * 2.));
        if !self.covers.borrow_mut().draw(p, url, rect, r.min(13.) as u8) {
            disk(p, c, r, seed, a)
        }
    }
    fn rail(&mut self, ctx: &Context, p: Palette) {
        SidePanel::left("nav")
            .exact_width(207.)
            .resizable(false)
            .frame(Frame::new().fill(p.rail).inner_margin(16))
            .show(ctx, |ui| {
                ui.add_space(4.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(36., 42.), Sense::hover());
                    for (i, h) in [12., 23., 34., 20., 10.].into_iter().enumerate() {
                        ui.painter().rect_filled(
                            Rect::from_center_size(
                                r.left_center() + vec2(4. + 7. * i as f32, 0.),
                                vec2(4., h),
                            ),
                            2,
                            p.a,
                        );
                    }
                    ui.label(RichText::new("Fastify").strong().size(26.));
                });
                ui.add_space(28.);
                for (section, tabs) in [
                    ("BIBLIOTECA", vec![HOME, MINE, DEMO, LINKS, LYRICS]),
                    ("SPOTIFY", vec![PLAYLISTS, ALBUMS, ARTISTS, SHOWS, LIKED, QUEUE, ACCOUNT]),
                ] {
                    ui.label(RichText::new(section).size(11.).color(p.muted));
                    ui.add_space(8.);
                    for tab in tabs {
                        let (r, res) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
                        let active = self.tab == tab;
                        if active || res.hovered() {
                            ui.painter().rect_filled(r, 8, p.card);
                        }
                        if active {
                            ui.painter().rect_filled(
                                Rect::from_center_size(
                                    r.left_center() + vec2(2., 0.),
                                    vec2(4., 18.),
                                ),
                                2,
                                p.a,
                            );
                        }
                        line(
                            ui.painter(),
                            r.left_center() + vec2(15., 0.),
                            tab,
                            15.,
                            if active { p.a } else { p.ink },
                        );
                        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            self.navigate(tab, 0)
                        }
                    }
                    ui.add_space(18.);
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    if btn(ui, "+   Arquivos locais", 174., 38., p.a, p.dark) {
                        self.browse()
                    }
                    ui.add_space(5.);
                    ui.label(
                        RichText::new(if self.connected {
                            "Spotify conectado"
                        } else {
                            "Modo local"
                        })
                        .color(p.muted)
                        .size(13.),
                    );
                });
            });
    }
    fn transport(&mut self, ctx: &Context, p: Palette) {
        TopBottomPanel::bottom("player")
            .exact_height(94.)
            .frame(Frame::new().fill(p.rail).inner_margin(16))
            .show(ctx, |ui| {
                let r = ui.max_rect();
                let center = r.center().x;
                self.art(
                    ui.painter(),
                    &self.now.cover,
                    r.left_top() + vec2(31., 31.),
                    29.,
                    self.index,
                    p.a,
                );
                let w = (r.width() * 0.25 - 67.).max(100.);
                line(
                    ui.painter(),
                    r.left_top() + vec2(76., 19.),
                    &short(
                        if self.now.title.is_empty() {
                            "Escolha uma faixa"
                        } else {
                            &self.now.title
                        },
                        (w / 8.) as usize,
                    ),
                    16.,
                    p.ink,
                );
                line(
                    ui.painter(),
                    r.left_top() + vec2(76., 42.),
                    &short(
                        if self.now.artist.is_empty() {
                            "Fastify"
                        } else {
                            &self.now.artist
                        },
                        (w / 7.) as usize,
                    ),
                    13.,
                    p.muted,
                );
                if self.now.uri.starts_with("spotify:track:") {
                    let cover = Rect::from_min_size(r.left_top(), vec2(63., 63.));
                    if ui
                        .interact(cover, Id::new("spotify-link"), Sense::click())
                        .on_hover_text("Abrir no Spotify")
                        .clicked()
                    {
                        let _ = webbrowser::open(&format!(
                            "https://open.spotify.com/track/{}",
                            encode(self.now.uri.trim_start_matches("spotify:track:"))
                        ));
                    }
                }
                for (i, s) in ["|◀", if self.playing { "II" } else { "▶" }, "▶|"]
                    .iter()
                    .enumerate()
                {
                    let circle = Rect::from_center_size(
                        pos2(center + (i as f32 - 1.) * 63., r.top() + 17.),
                        Vec2::splat(40.),
                    );
                    let res = ui
                        .interact(circle, Id::new(("transport", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if i == 1 || res.hovered() {
                        ui.painter().circle_filled(
                            circle.center(),
                            20.,
                            if i == 1 { p.a } else { p.card },
                        );
                    }
                    ui.painter().text(
                        circle.center(),
                        Align2::CENTER_CENTER,
                        *s,
                        FontId::proportional(17.),
                        if i == 1 { p.dark } else { p.ink },
                    );
                    if res.clicked() {
                        match i {
                            0 => self.skip(false),
                            1 => self.toggle(),
                            _ => self.skip(true),
                        }
                    }
                }
                let width = r.width() * 0.35;
                let track = Rect::from_center_size(pos2(center, r.top() + 53.), vec2(width, 16.));
                let resp = ui
                    .interact(track, Id::new("timeline"), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let fraction = if self.now.ms == 0 {
                    0.
                } else {
                    self.position as f32 / self.now.ms as f32
                };
                let x = track.left() + width * fraction.clamp(0., 1.);
                ui.painter().line_segment(
                    [track.left_center(), track.right_center()],
                    Stroke::new(4.0f32, p.card),
                );
                ui.painter().line_segment(
                    [track.left_center(), pos2(x, track.center().y)],
                    Stroke::new(4.0f32, p.a),
                );
                ui.painter()
                    .circle_filled(pos2(x, track.center().y), 5., p.a);
                line(
                    ui.painter(),
                    track.left_center() - vec2(50., 0.),
                    &time(self.position),
                    12.,
                    p.muted,
                );
                line(
                    ui.painter(),
                    track.right_center() + vec2(14., 0.),
                    &time(self.now.ms),
                    12.,
                    p.muted,
                );
                if self.now.ms > 0 && (resp.clicked() || resp.drag_stopped()) {
                    if let Some(pt) = resp.interact_pointer_pos() {
                        let at = (((pt.x - track.left()) / width).clamp(0., 1.)
                            * self.now.ms as f32) as u64;
                        if let Some(a) = &self.audio {
                            if a.sink.try_seek(Duration::from_millis(at)).is_err() {
                                self.status = "Este arquivo não permite avançar.".into()
                            }
                        } else if self.now.remote() {
                            self.control(format!("seek?position_ms={at}"))
                        }
                    }
                }
                ui.scope_builder(
                    UiBuilder::new().max_rect(Rect::from_min_size(
                        pos2(r.right() - 185., r.top() + 18.),
                        vec2(185., 30.),
                    )),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Volume").color(p.muted));
                            let res =
                                ui.add(Slider::new(&mut self.volume, 0.0..=1.0).show_value(false));
                            if res.changed() {
                                if let Some(a) = &self.audio {
                                    a.sink.set_volume(self.volume)
                                }
                            }
                            if self.now.remote() && (res.drag_stopped() || res.clicked()) {
                                self.control(format!(
                                    "volume?volume_percent={}",
                                    (self.volume * 100.).round() as u8
                                ))
                            }
                        });
                    },
                );
            });
    }
    fn lyrics_view(&mut self, ui: &mut Ui, p: Palette) {
        if self.now.title.is_empty() {
            ui.label("Toque uma faixa para ver a letra.");
            return;
        }
        ui.label(
            RichText::new(format!("{} • {}", self.now.title, self.now.artist))
                .color(p.muted)
                .size(14.),
        );
        ui.add_space(8.);
        if !self.lyrics_note.is_empty() {
            ui.label(&self.lyrics_note);
        }
        let Some(l) = &self.lyrics else { return };
        if l.instrumental {
            ui.label("Faixa instrumental.");
            return;
        }
        let active = l.active(self.position);
        let moved = active != self.lyrics_line;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (i, line) in l.lines.iter().enumerate() {
                let now = active == Some(i);
                let text = if line.text.is_empty() { " " } else { &line.text };
                let r = ui.label(
                    RichText::new(text)
                        .size(if now { 24. } else { 19. })
                        .color(if now { p.a } else if l.synced { p.muted } else { p.ink }),
                );
                if now && moved {
                    r.scroll_to_me(Some(Align::Center))
                }
            }
            ui.add_space(60.);
        });
        self.lyrics_line = active;
    }
    fn account(&mut self, ui: &mut Ui, p: Palette) {
        ui.label("Entre com a sua conta Spotify Premium. O Fastify toca o áudio neste computador.");
        ui.add_space(18.);
        if !self.connected {
            ui.label("O login abre o navegador, como em qualquer app do Spotify. Não é preciso criar app nem informar Client ID.");
            ui.add_space(12.);
            if !self.busy && btn(ui, "Entrar com o Spotify", 180., 40., p.a, p.dark) {
                self.busy = true;
                self.status = "Conclua o login no navegador.".into();
                self.send(Job::Login)
            }
        } else {
            ui.label("Escolha onde tocar. \"Fastify\" é este computador. Outros aparelhos com Spotify aberto também aparecem.");
            ui.selectable_value(&mut self.device, String::new(), "Dispositivo ativo");
            for (id, name) in &self.devices {
                ui.selectable_value(&mut self.device, id.clone(), name);
            }
            ui.horizontal(|ui| {
                if ui.button("Atualizar dispositivos").clicked() {
                    self.send(Job::Devices)
                }
                if ui.button("Ver reprodução atual").clicked() {
                    self.send(Job::Status)
                }
                if ui.button("Sair da conta").clicked() {
                    self.send(Job::Logout)
                }
            });
        }
    }
    fn rows(&mut self, ui: &mut Ui, p: Palette) {
        let mut action = None;
        let mut add_to = String::new();
        let mine = self.tab == MINE;
        if self.rows.is_empty() {
            if self.status.is_empty() {
                ui.label("Nenhum item. Adicione arquivos locais ou pesquise outra música.");
            }
            if self.tab == SEARCH {
                self.sites(ui, &self.last_query.clone())
            }
            return;
        }
        let (header, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.), Sense::hover());
        for (x, label) in [
            (header.left() + 62., "FAIXA"),
            (header.right() - 211., "DURAÇÃO"),
            (header.right() - 101., "AÇÕES"),
        ] {
            line(
                ui.painter(),
                pos2(x, header.center().y),
                label,
                11.,
                p.muted,
            );
        }
        ui.separator();
        ScrollArea::vertical()
            .id_salt(("tracks", self.version))
            .auto_shrink([false, false])
            .show_rows(ui, 54., self.rows.len(), |ui, range| {
                for i in range {
                    let t = &self.rows[i];
                    let selected = self.now.uri == t.uri;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 54.), Sense::hover());
                    let end = r.right();
                    let middle = r.center().y;
                    let mut play = r;
                    play.max.x -= 290.;
                    let response = ui
                        .interact(play, Id::new(("track", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if response.hovered() || selected {
                        ui.painter().rect_filled(r, 9, p.card);
                    }
                    let x = r.left();
                    self.art(ui.painter(), &t.cover, pos2(x + 29., middle), 19., i, p.a);
                    let max = ((play.width() - 76.) / 8.).max(12.) as usize;
                    line(
                        ui.painter(),
                        pos2(x + 62., middle - 9.),
                        &short(&t.title, max),
                        15.,
                        if selected { p.a } else { p.ink },
                    );
                    let detail = if t.blocked {
                        "Indisponível • ver versões"
                    } else if t.external() {
                        "Link externo"
                    } else {
                        &t.artist
                    };
                    line(
                        ui.painter(),
                        pos2(x + 62., middle + 11.),
                        &short(detail, max),
                        12.,
                        p.muted,
                    );
                    let duration = if t.ms > 0 {
                        time(t.ms)
                    } else if t.context() {
                        t.kind().into()
                    } else if t.remote() {
                        "Spotify".into()
                    } else {
                        "—".into()
                    };
                    line(
                        ui.painter(),
                        pos2(end - 283., middle),
                        &duration,
                        12.,
                        p.muted,
                    );
                    if response.clicked() {
                        action = Some((i, 0))
                    }
                    if !t.external()
                        && ui
                            .put(
                                Rect::from_center_size(pos2(end - 114., middle), vec2(74., 29.)),
                                Button::new(if t.context() { "Abrir" } else { "Versões" }),
                            )
                            .clicked()
                    {
                        action = Some((i, 1))
                    }
                    if !t.context()
                        && !t.external()
                        && ui
                            .put(
                                Rect::from_center_size(pos2(end - 187., middle), vec2(60., 29.)),
                                Button::new("+ Fila"),
                            )
                            .on_hover_text("Adicionar ao fim da fila")
                            .clicked()
                    {
                        action = Some((i, 3))
                    }
                    let (link, copy) = (t.uri.clone(), format!("{} - {}", t.title, t.artist));
                    let mine_lists = self.my_playlists.clone();
                    let remote = t.remote() && !t.context();
                    response.context_menu(|ui| {
                        if !t.context() && !t.external() && ui.button("Adicionar à fila").clicked() {
                            action = Some((i, 3));
                            ui.close_menu()
                        }
                        if remote && !mine_lists.is_empty() {
                            ui.menu_button("Adicionar à playlist", |ui| {
                                for l in &mine_lists {
                                    if ui.button(short(&l.title, 30)).clicked() {
                                        action = Some((i, 100));
                                        add_to = l.uri.rsplit(':').next().unwrap_or("").to_owned();
                                        ui.close_menu()
                                    }
                                }
                            });
                        }
                        if ui.button("Copiar título e artista").clicked() {
                            ui.ctx().copy_text(copy.clone());
                            ui.close_menu()
                        }
                        if t.remote() && ui.button("Copiar link").clicked() {
                            let id = link.rsplit(':').next().unwrap_or("");
                            let kind = link.split(':').nth(1).unwrap_or("track");
                            ui.ctx().copy_text(format!("https://open.spotify.com/{kind}/{id}"));
                            ui.close_menu()
                        }
                    });
                    if ui
                        .put(
                            Rect::from_center_size(pos2(end - 38., middle), vec2(72., 29.)),
                            Button::new(if mine { "Remover" } else { "+ Lista" }),
                        )
                        .clicked()
                    {
                        action = Some((i, 2))
                    }
                    ui.advance_cursor_after_rect(r);
                }
            });
        if let Some((i, a)) = action {
            let t = self.rows[i].clone();
            match a {
                0 => self.play(i),
                1 if t.context() => {
                    self.playlist = t.uri.clone();
                    self.content_cover = t.cover.clone();
                    self.navigate(CONTENT, 0)
                }
                3 => self.enqueue(t),
                100 => self.send(Job::AddToPlaylist(add_to, t.uri.clone())),
                1 => self.alternatives(t),
                _ if mine => {
                    if self.db.remove(&t.uri).is_ok() {
                        self.refresh();
                        self.navigate(MINE, 0)
                    }
                }
                _ => self.save(t),
            }
        }
    }
    fn sites(&mut self, ui: &mut Ui, q: &str) {
        ui.horizontal(|ui| {
            for (name, url) in [
                ("YouTube", "https://www.youtube.com/results?search_query="),
                ("SoundCloud", "https://soundcloud.com/search/sounds?q="),
            ] {
                if ui.button(name).clicked() {
                    self.external(&format!("{url}{}", encode(q)))
                }
            }
        });
    }
    fn content(&mut self, ui: &mut Ui, p: Palette) {
        ui.horizontal(|ui| {
            let field = ui.add_sized(
                [ui.available_width() - 221., 38.],
                TextEdit::singleline(&mut self.query)
                    .hint_text(if self.connected {
                        "Buscar no Spotify"
                    } else {
                        "Pesquisar faixas locais e demonstrações"
                    })
                    .margin(Margin::symmetric(12, 9)),
            );
            if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
                field.request_focus()
            }
            if (field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                || btn(ui, "Buscar", 84., 36., p.a, p.dark)
            {
                self.search(self.query.clone())
            }
            ComboBox::from_id_salt("theme")
                .selected_text(THEMES[self.theme])
                .width(108.)
                .show_ui(ui, |ui| {
                    for (i, n) in THEMES.iter().enumerate() {
                        if ui.selectable_value(&mut self.theme, i, *n).clicked() {
                            let _ = self.db.set("theme", n);
                        }
                    }
                });
        });
        ui.add_space(19.);
        if self.tab == HOME {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 130.), Sense::hover());
            ui.painter().rect_filled(r, 15, p.card);
            line(
                ui.painter(),
                r.min + vec2(23., 25.),
                "FASTIFY    /    MÚSICA",
                12.,
                p.a,
            );
            line(
                ui.painter(),
                r.min + vec2(23., 59.),
                if self.connected {
                    "Spotify Connect"
                } else {
                    "Sua música, em um só lugar"
                },
                27.,
                p.ink,
            );
            disk(ui.painter(), r.right_center() - vec2(83., 0.), 51., 0, p.a);
            if ui
                .put(
                    Rect::from_min_size(r.min + vec2(23., 84.), vec2(172., 30.)),
                    Button::new(
                        RichText::new(if self.connected {
                            "Escolher dispositivo"
                        } else {
                            "Conectar Spotify"
                        })
                        .color(p.dark),
                    )
                    .fill(p.a),
                )
                .clicked()
            {
                self.navigate(ACCOUNT, 0)
            }
            ui.advance_cursor_after_rect(r);
            ui.add_space(14.);
        }
        ui.horizontal(|ui| {
            let title = match self.tab {
                HOME if self.library.is_empty() => "Experimente o player".to_owned(),
                HOME => "Adicionadas recentemente".into(),
                SEARCH => format!("Busca • {}", short(&self.last_query, 32)),
                _ => self.tab.to_owned(),
            };
            ui.label(RichText::new(title).size(23.).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.next && ui.button("Próxima").clicked() {
                    self.navigate(self.tab, self.offset + 10)
                }
                if self.offset > 0 && ui.button("Anterior").clicked() {
                    self.navigate(self.tab, self.offset.saturating_sub(10))
                }
                if !self.rows.is_empty() && btn(ui, "▶  Tocar", 96., 32., p.a, p.dark) {
                    self.play(0)
                }
            });
        });
        ui.add_space(6.);
        if !self.status.is_empty() {
            ui.colored_label(p.a, &self.status);
            ui.add_space(4.);
        }
        match self.tab {
            ACCOUNT => self.account(ui, p),
            LYRICS => self.lyrics_view(ui, p),
            LINKS => {
                ui.label("Opcional • Para buscar vídeos automaticamente em Versões, informe sua chave da YouTube Data API v3. O título e o artista serão enviados ao Google.");
                ui.add(
                    TextEdit::singleline(&mut self.video_key)
                        .password(true)
                        .desired_width(440.)
                        .hint_text("Chave do YouTube • apenas nesta sessão"),
                );
                ui.add_space(20.);
                ui.label("Salve um link do YouTube ou SoundCloud. Ao tocar, o Fastify converte o áudio e reproduz na janela.");
                ui.add(
                    TextEdit::singleline(&mut self.link)
                        .hint_text("https://…")
                        .desired_width(500.),
                );
                ui.add(
                    TextEdit::singleline(&mut self.label)
                        .hint_text("Nome da faixa")
                        .desired_width(500.),
                );
                if ui.button("Salvar na minha lista").clicked() {
                    if let Some(url) = web_link(&self.link) {
                        self.save(Track {
                            uri: url.clone(),
                            title: if self.label.is_empty() {
                                url
                            } else {
                                self.label.clone()
                            },
                            ..Track::default()
                        });
                        self.label.clear();
                        self.link.clear();
                        self.navigate(MINE, 0)
                    } else {
                        self.status = "Informe um link HTTPS do YouTube ou SoundCloud.".into()
                    }
                }
            }
            _ => self.rows(ui, p),
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.tick(ctx);
        let p = Palette::get(self.theme);
        let mut v = if self.theme == 2 {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.override_text_color = Some(p.ink);
        v.widgets.inactive.bg_fill = p.card;
        v.widgets.inactive.weak_bg_fill = p.card;
        v.widgets.inactive.bg_stroke = Stroke::NONE;
        v.selection.bg_fill = p.card;
        v.panel_fill = p.bg;
        v.extreme_bg_color = p.rail;
        ctx.set_visuals(v);
        let files: Vec<_> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !files.is_empty() {
            self.import(files)
        }
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::Space)) {
            self.toggle()
        }
        self.transport(ctx, p);
        self.rail(ctx, p);
        CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(24))
            .show(ctx, |ui| self.content(ui, p));
        if let Some(t) = self.alternatives.clone() {
            let mut open = true;
            Window::new("Outras versões")
                .open(&mut open)
                .resizable(false)
                .collapsible(false)
                .show(ctx, |ui| {
                    let q = t.query();
                    ui.label(short(&q, 55));
                    self.sites(ui, &q);
                    for video in self.videos.clone() {
                        ui.horizontal(|ui| {
                            if ui.button(short(&video.title, 44)).clicked() {
                                self.open_link(&video.uri)
                            }
                            if ui.button("+ Lista").clicked() {
                                self.save(video)
                            }
                        });
                    }
                    if self.connected && ui.button("Procurar no Spotify").clicked() {
                        self.alternatives = None;
                        self.search(q)
                    }
                });
            if !open {
                self.alternatives = None
            }
        }
        if self.capture {
            self.frames += 1;
            if self.frames == 4 {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
            }
            for e in ctx.input(|i| i.events.clone()) {
                if let Event::Screenshot { image, .. } = e {
                    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                    image::save_buffer(
                        "native.png",
                        &bytes,
                        image.width() as u32,
                        image.height() as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }
}
