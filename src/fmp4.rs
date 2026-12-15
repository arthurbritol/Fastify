//! O YouTube entrega o áudio AAC em MP4 fragmentado (DASH), que o decodificador não lê.
//! Aqui as amostras AAC são extraídas e gravadas como ADTS, um formato simples que ele lê.
use std::{fs, path::{Path, PathBuf}};

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
/// Caixas filhas em `[start, end)`: (tipo, início do conteúdo, fim).
fn boxes(b: &[u8], start: usize, end: usize) -> Vec<([u8; 4], usize, usize)> {
    let (mut out, mut at) = (vec![], start);
    while at + 8 <= end {
        let (mut size, mut head) = (be32(b, at).unwrap_or(0) as usize, 8);
        let kind: [u8; 4] = b[at + 4..at + 8].try_into().unwrap();
        if size == 1 {
            let Some(big) = b.get(at + 8..at + 16) else { break };
            size = u64::from_be_bytes(big.try_into().unwrap()) as usize;
            head = 16
        } else if size == 0 {
            size = end - at
        }
        if size < head || at + size > end {
            break;
        }
        out.push((kind, at + head, at + size));
        at += size
    }
    out
}
fn find(b: &[u8], (s, e): (usize, usize), kind: &[u8; 4]) -> Option<(usize, usize)> {
    boxes(b, s, e).into_iter().find(|x| &x.0 == kind).map(|x| (x.1, x.2))
}
/// AudioSpecificConfig do `esds` (descritor de tag 5).
fn audio_config(b: &[u8], esds: (usize, usize)) -> Option<(u8, u8, u8)> {
    let d = b.get(esds.0 + 4..esds.1)?; // pula versão e flags
    let mut i = 0;
    while i + 2 <= d.len() {
        let tag = d[i];
        i += 1;
        let mut len = 0usize;
        for _ in 0..4 {
            let x = *d.get(i)?;
            i += 1;
            len = (len << 7) | (x & 0x7f) as usize;
            if x & 0x80 == 0 {
                break;
            }
        }
        match tag {
            0x03 => i += 3,  // ES_Descriptor: id (2) e flags (1)
            0x04 => i += 13, // DecoderConfigDescriptor
            0x05 => {
                let c = d.get(i..i + 2)?;
                let object = c[0] >> 3;
                let rate = ((c[0] & 7) << 1) | (c[1] >> 7);
                let channels = (c[1] >> 3) & 0xf;
                return Some((object, rate, channels));
            }
            _ => i += len,
        }
    }
    None
}
fn adts(object: u8, rate: u8, channels: u8, size: usize) -> [u8; 7] {
    let len = size + 7;
    [
        0xff,
        0xf1,
        ((object.saturating_sub(1) & 3) << 6) | (rate << 2) | (channels >> 2),
        ((channels & 3) << 6) | ((len >> 11) & 3) as u8,
        ((len >> 3) & 0xff) as u8,
        (((len & 7) << 5) | 0x1f) as u8,
        0xfc,
    ]
}
/// Converte um MP4 fragmentado de AAC em `.aac` (ADTS). `Ok(None)`: o arquivo não é fragmentado.
pub fn to_adts(path: &Path) -> Result<Option<PathBuf>, String> {
    let b = fs::read(path).map_err(|e| e.to_string())?;
    let top = boxes(&b, 0, b.len());
    if !top.iter().any(|x| &x.0 == b"moof") {
        return Ok(None);
    }
    let moov = top.iter().find(|x| &x.0 == b"moov").map(|x| (x.1, x.2)).ok_or("MP4 sem moov")?;
    let trak = find(&b, moov, b"trak").ok_or("MP4 sem trilha")?;
    let mdia = find(&b, trak, b"mdia").ok_or("MP4 sem mdia")?;
    let stbl = find(&b, find(&b, mdia, b"minf").ok_or("MP4 sem minf")?, b"stbl").ok_or("MP4 sem stbl")?;
    let stsd = find(&b, stbl, b"stsd").ok_or("MP4 sem stsd")?;
    let mp4a = boxes(&b, stsd.0 + 8, stsd.1).into_iter().find(|x| &x.0 == b"mp4a").ok_or("O áudio não é AAC")?;
    // A entrada mp4a tem 28 bytes de campos antes das caixas filhas.
    let esds = find(&b, (mp4a.1 + 28, mp4a.2), b"esds").ok_or("MP4 sem esds")?;
    let (object, rate, channels) = audio_config(&b, esds).ok_or("Configuração AAC ilegível")?;
    let default_size = find(&b, moov, b"mvex")
        .and_then(|m| find(&b, m, b"trex"))
        .and_then(|t| be32(&b, t.0 + 12))
        .unwrap_or(0) as usize;
    let mut out = Vec::with_capacity(b.len());
    for (_, ms, me) in top.iter().filter(|x| &x.0 == b"moof") {
        let moof_start = ms - 8;
        let Some(traf) = find(&b, (*ms, *me), b"traf") else { continue };
        let tfhd = find(&b, traf, b"tfhd").ok_or("MP4 sem tfhd")?;
        let flags = be32(&b, tfhd.0).ok_or("tfhd curto")? & 0xff_ffff;
        let mut at = tfhd.0 + 8; // versão/flags e track id
        let mut base = moof_start;
        if flags & 1 != 0 {
            base = u64::from_be_bytes(b.get(at..at + 8).ok_or("tfhd curto")?.try_into().unwrap()) as usize;
            at += 8
        }
        if flags & 2 != 0 {
            at += 4
        }
        if flags & 8 != 0 {
            at += 4
        }
        let mut dsize = default_size;
        if flags & 0x10 != 0 {
            dsize = be32(&b, at).ok_or("tfhd curto")? as usize
        }
        for (kind, rs, re) in boxes(&b, traf.0, traf.1) {
            if &kind != b"trun" {
                continue;
            }
            let f = be32(&b, rs).ok_or("trun curto")? & 0xff_ffff;
            let count = be32(&b, rs + 4).ok_or("trun curto")? as usize;
            let mut p = rs + 8;
            let mut data = base;
            if f & 1 != 0 {
                data = (base as i64 + be32(&b, p).ok_or("trun curto")? as i32 as i64) as usize;
                p += 4
            }
            if f & 4 != 0 {
                p += 4
            }
            let per = [0x100, 0x200, 0x400, 0x800].iter().filter(|m| f & **m != 0).count() * 4;
            for _ in 0..count {
                let mut q = p;
                if f & 0x100 != 0 {
                    q += 4
                }
                let size = if f & 0x200 != 0 { be32(&b, q).ok_or("trun curto")? as usize } else { dsize };
                p += per;
                let sample = b.get(data..data + size).ok_or("Amostra fora do arquivo")?;
                out.extend_from_slice(&adts(object, rate, channels, size));
                out.extend_from_slice(sample);
                data += size
            }
            let _ = re;
        }
    }
    if out.is_empty() {
        return Err("Nenhuma amostra de áudio".into());
    }
    let target = path.with_extension("aac");
    fs::write(&target, out).map_err(|e| e.to_string())?;
    Ok(Some(target))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boxes_stop_on_garbage() {
        assert!(boxes(&[0, 0, 0, 4, b'f', b'r', b'e', b'e'], 0, 8).is_empty());
        assert_eq!(adts(2, 4, 2, 100)[0..2], [0xff, 0xf1]);
    }
}
