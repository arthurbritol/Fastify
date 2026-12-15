//! Leituras do catálogo pela sessão do librespot, o protocolo que os apps do Spotify usam.
//! Ele não tem a cota compartilhada da Web API, então abrir playlists e álbuns não
//! depende de esperar um limite de taxa. A ideia vem do Spotifast (MIT).
use crate::Track;
use librespot_core::{session::Session as Account, SpotifyId, SpotifyUri};
use librespot_metadata::{
    image::Images, playlist::attribute::PlaylistAttributes, Album, Metadata, Playlist,
    Track as Meta,
};
use librespot_protocol::playlist4_external::SelectedListContent;
use protobuf::Message;

const IMAGES: &str = "https://i.scdn.co/image/";
type R<T> = Result<T, String>;

fn e<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}
/// A capa de tamanho médio (a primeira com 250 px ou mais), ou a primeira que houver.
fn cover(images: &Images) -> String {
    images
        .iter()
        .filter(|i| i.width >= 250)
        .min_by_key(|i| i.width)
        .or(images.iter().next())
        .map(|i| format!("{IMAGES}{}", i.id))
        .unwrap_or_default()
}
async fn row(account: &Account, uri: SpotifyUri, fallback: &str) -> Option<Track> {
    let t = Meta::get(account, &uri).await.ok()?;
    let c = cover(&t.album.covers);
    Some(Track {
        uri: uri.to_uri().ok()?,
        title: t.name,
        artist: t.artists.iter().map(|a| a.name.clone()).collect::<Vec<_>>().join(", "),
        ms: t.duration.max(0) as u64,
        cover: if c.is_empty() { fallback.to_owned() } else { c },
        blocked: false,
    })
}
/// Detalhes de várias faixas em paralelo, na ordem original.
async fn rows(account: &Account, uris: Vec<SpotifyUri>, fallback: &str) -> Vec<Track> {
    let tasks: Vec<_> = uris
        .into_iter()
        .map(|u| {
            let (a, f) = (account.clone(), fallback.to_owned());
            tokio::spawn(async move { row(&a, u, &f).await })
        })
        .collect();
    let mut out = vec![];
    for t in tasks {
        if let Ok(Some(t)) = t.await {
            out.push(t)
        }
    }
    out
}
/// Playlists da conta, na ordem do Spotify. Devolve a página e se há mais.
pub async fn playlists(account: &Account, offset: usize, limit: usize) -> R<(Vec<Track>, bool)> {
    let bytes = account.spclient().get_rootlist(0, Some(500)).await.map_err(e)?;
    let list = SelectedListContent::parse_from_bytes(&bytes).map_err(e)?;
    let contents = list.contents.into_option().ok_or("Lista vazia.")?;
    if contents.meta_items.len() != contents.items.len() {
        return Err("A lista de playlists veio incompleta.".into());
    }
    let all: Vec<Track> = contents
        .items
        .iter()
        .zip(&contents.meta_items)
        .filter(|(item, meta)| {
            item.uri().starts_with("spotify:playlist:") && matches!(meta.status_code(), 0 | 200)
        })
        .filter_map(|(item, meta)| {
            let attrs = PlaylistAttributes::try_from(&*meta.attributes).ok()?;
            let picture = if attrs.picture.is_empty() {
                String::new()
            } else {
                format!("{IMAGES}{}", librespot_core::FileId::from_raw(&attrs.picture))
            };
            Some(Track {
                uri: item.uri().to_owned(),
                title: attrs.name,
                artist: meta.owner_username().to_owned(),
                cover: picture,
                ..Track::default()
            })
        })
        .collect();
    let next = offset + limit < all.len();
    Ok((all.into_iter().skip(offset).take(limit).collect(), next))
}
fn id_of(uri: &str) -> R<SpotifyId> {
    SpotifyId::from_base62(uri.rsplit(':').next().unwrap_or("")).map_err(e)
}
/// Uma página de faixas de uma playlist.
pub async fn playlist_items(account: &Account, id: &str, offset: usize, limit: usize) -> R<(Vec<Track>, bool)> {
    let uri = SpotifyUri::Playlist { id: id_of(id)?, user: None };
    let list = Playlist::get(account, &uri).await.map_err(e)?;
    let items: Vec<SpotifyUri> = list
        .contents
        .items
        .iter()
        .map(|i| i.id.clone())
        .filter(|u| matches!(u, SpotifyUri::Track { .. }))
        .collect();
    let next = offset + limit < items.len();
    let page = items.into_iter().skip(offset).take(limit).collect();
    Ok((rows(account, page, "").await, next))
}
/// Uma página de faixas de um álbum.
pub async fn album_tracks(account: &Account, id: &str, offset: usize, limit: usize) -> R<(Vec<Track>, bool)> {
    let uri = SpotifyUri::Album { id: id_of(id)? };
    let album = Album::get(account, &uri).await.map_err(e)?;
    let items: Vec<SpotifyUri> = album.tracks().cloned().collect();
    let next = offset + limit < items.len();
    let page = items.into_iter().skip(offset).take(limit).collect();
    let art = cover(&album.covers);
    Ok((rows(account, page, &art).await, next))
}
/// Título, artistas, capa e duração de uma faixa, para mostrar o que está tocando.
pub async fn now(account: &Account, uri: &SpotifyUri) -> Option<Track> {
    row(account, uri.clone(), "").await
}
/// Músicas curtidas: o contexto "coleção" do usuário, que o próprio player do Spotify abre.
pub async fn liked(account: &Account, offset: usize, limit: usize) -> R<(Vec<Track>, bool)> {
    let want = offset + limit + 1;
    let ctx = account
        .spclient()
        .get_context(&format!("spotify:user:{}:collection", account.username()))
        .await
        .map_err(e)?;
    let mut uris: Vec<String> = vec![];
    let mut next = String::new();
    for page in &ctx.pages {
        uris.extend(page.tracks.iter().map(|t| t.uri().to_owned()));
        next = page.next_page_url().to_owned();
    }
    // Se faltarem faixas, segue as páginas seguintes do contexto.
    for _ in 0..20 {
        if uris.len() >= want || next.is_empty() {
            break;
        }
        let bytes = account.spclient().get_next_page(&next).await.map_err(e)?;
        let page = librespot_protocol::context_page::ContextPage::parse_from_bytes(&bytes).map_err(e)?;
        uris.extend(page.tracks.iter().map(|t| t.uri().to_owned()));
        next = page.next_page_url().to_owned();
    }
    let all: Vec<SpotifyUri> = uris
        .iter()
        .filter_map(|u| SpotifyUri::from_uri(u).ok())
        .filter(|u| matches!(u, SpotifyUri::Track { .. }))
        .collect();
    let more = all.len() > offset + limit || !next.is_empty();
    let page = all.into_iter().skip(offset).take(limit).collect();
    Ok((rows(account, page, "").await, more))
}
