//! The game's own loot-filter alert sounds (PlayAlertSound 1-16), played in ExileKit so a tier's sound can be heard
//! before a drop. Read on demand from the user's install (`FMOD/Desktop/Four_ItemFilter.bank`, an FMOD bank holding
//! an FSB5 of Vorbis samples); nothing from the game is copied, stored or shipped.
//!
//! FSB5 Vorbis keeps only the audio packets: the identification header is rebuilt from the sample's rate and
//! channels, and the setup header, which FMOD leaves out, comes from `vorbis/*.bin` (see `vorbis/NOTICE`).

use std::path::PathBuf;

/// FMOD's Vorbis setup headers, by their CRC32 (each file's CRC32 is its name; checked in a test).
const SETUPS: [(u32, &[u8]); 2] = [
    (0xa4f6_66fc, include_bytes!("vorbis/a4f666fc.bin")),
    (0xc55e_fa16, include_bytes!("vorbis/c55efa16.bin")),
];
const RATES: [u32; 10] = [
    0, 8000, 11000, 11025, 16000, 22050, 24000, 32000, 44100, 48000,
];

/// The alert-sound bank in the game folder.
pub fn bank_path() -> Option<PathBuf> {
    game_install()
        .map(|d| d.join("FMOD/Desktop/Four_ItemFilter.bank"))
        .filter(|p| p.is_file())
}

/// The game's install folder: Steam libraries first, then the standalone client's usual place.
pub fn game_install() -> Option<PathBuf> {
    let rel = "Path of Exile 2";
    let steam = PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps");
    let mut roots = vec![steam.join("common")];
    if let Ok(vdf) = std::fs::read_to_string(steam.join("libraryfolders.vdf")) {
        for line in vdf
            .lines()
            .filter(|l| l.trim_start().starts_with("\"path\""))
        {
            if let Some(p) = line.split('"').nth(3) {
                roots.push(PathBuf::from(p.replace("\\\\", "\\")).join("steamapps/common"));
            }
        }
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Grinding Gear Games"));
    roots.into_iter().map(|r| r.join(rel)).find(|p| {
        [
            "PathOfExileSteam.exe",
            "PathOfExile_x64Steam.exe",
            "PathOfExile.exe",
            "PathOfExile_x64.exe",
        ]
        .iter()
        .any(|e| p.join(e).is_file())
    })
}

struct Sample<'a> {
    rate: u32,
    channels: u8,
    setup: u32,
    data: &'a [u8],
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// Finds a named sample in the bank's FSB5 (layout as documented by python-fsb5 and vgmstream).
fn sample<'a>(bank: &'a [u8], name: &str) -> Option<Sample<'a>> {
    let at = bank.windows(4).position(|w| w == b"FSB5")?;
    let f = &bank[at..];
    let (ver, num) = (u32_at(f, 4)?, u32_at(f, 8)? as usize);
    let (shdr, nmsz, dsz) = (
        u32_at(f, 12)? as usize,
        u32_at(f, 16)? as usize,
        u32_at(f, 20)? as usize,
    );
    if u32_at(f, 24)? != 15 {
        return None; // not Vorbis
    }
    let hsz = if ver == 1 { 0x3c } else { 0x40 };
    let names = f.get(hsz + shdr..hsz + shdr + nmsz)?;
    let data = f.get(hsz + shdr + nmsz..hsz + shdr + nmsz + dsz)?;
    let name_of = |k: usize| {
        let o = u32_at(names, k * 4)? as usize;
        let s = names.get(o..)?;
        std::str::from_utf8(&s[..s.iter().position(|&c| c == 0)?]).ok()
    };
    let mut heads = Vec::with_capacity(num);
    let mut p = hsz;
    for _ in 0..num {
        let raw = u64::from_le_bytes(f.get(p..p + 8)?.try_into().ok()?);
        p += 8;
        let (mut more, mut setup) = (raw & 1 == 1, 0);
        while more {
            let c = u32_at(f, p)?;
            p += 4;
            let len = ((c >> 1) & 0xff_ffff) as usize;
            if (c >> 25) & 0x7f == 11 {
                setup = u32_at(f, p)?;
            }
            more = c & 1 == 1;
            p += len;
        }
        let rate = *RATES.get(((raw >> 1) & 0xf) as usize)?;
        heads.push((
            ((raw >> 6) & 0xfff_ffff) as usize * 16,
            rate,
            ((raw >> 5) & 1) as u8 + 1,
            setup,
        ));
    }
    let k = (0..num).find(|&k| name_of(k) == Some(name))?;
    let (start, rate, channels, setup) = heads[k];
    let end = heads
        .iter()
        .map(|h| h.0)
        .filter(|&o| o > start)
        .min()
        .unwrap_or(dsz);
    Some(Sample {
        rate,
        channels,
        setup,
        data: data.get(start..end)?,
    })
}

/// Decodes `AlertSound_NN` (the filter's `PlayAlertSound NN`) to a 16-bit WAV.
pub fn alert_wav(bank: &[u8], n: u8) -> Result<Vec<u8>, String> {
    let s = sample(bank, &format!("AlertSound_{n:02}"))
        .ok_or(format!("Game sound {n} isn't in the game's sound bank"))?;
    let setup = SETUPS
        .iter()
        .find(|x| x.0 == s.setup)
        .ok_or("This game version uses an audio format ExileKit doesn't know yet")?
        .1;
    let mut id = vec![1];
    id.extend(b"vorbis");
    id.extend(0u32.to_le_bytes());
    id.push(s.channels);
    id.extend(s.rate.to_le_bytes());
    id.extend([0; 12]); // bitrates: unset
    id.extend([0xb8, 1]); // blocks of 256 and 2048 samples (FMOD's), framing bit
    let err = |e: &dyn std::fmt::Debug| format!("Could not decode game sound {n}: {e:?}");
    let ident = lewton::header::read_header_ident(&id).map_err(|e| err(&e))?;
    let setup = lewton::header::read_header_setup(
        setup,
        s.channels,
        (ident.blocksize_0, ident.blocksize_1),
    )
    .map_err(|e| err(&e))?;
    let mut pwr = lewton::audio::PreviousWindowRight::new();
    let mut pcm: Vec<i16> = Vec::new();
    let mut p = 0;
    while let Some(len) = s
        .data
        .get(p..p + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
    {
        if len == 0 || len == 0xffff {
            break; // end padding
        }
        let Some(packet) = s.data.get(p + 2..p + 2 + len) else {
            break;
        };
        let ch: Vec<Vec<i16>> = lewton::audio::read_audio_packet(&ident, &setup, packet, &mut pwr)
            .map_err(|e| err(&e))?;
        for i in 0..ch.first().map_or(0, Vec::len) {
            pcm.extend(ch.iter().map(|c| c[i])); // interleave
        }
        p += 2 + len;
    }
    Ok(wav(&pcm, s.rate, s.channels))
}

fn wav(pcm: &[i16], rate: u32, channels: u8) -> Vec<u8> {
    let (ch, bytes) = (channels as u32, pcm.len() as u32 * 2);
    let mut w = Vec::with_capacity(44 + bytes as usize);
    w.extend(b"RIFF");
    w.extend((36 + bytes).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend((ch as u16).to_le_bytes());
    w.extend(rate.to_le_bytes());
    w.extend((rate * ch * 2).to_le_bytes());
    w.extend((ch as u16 * 2).to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend(bytes.to_le_bytes());
    for v in pcm {
        w.extend(v.to_le_bytes());
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_headers_match_their_ids() {
        for (crc, b) in SETUPS {
            let mut h = 0xffff_ffffu32; // CRC-32 (IEEE), small enough to inline here
            for &x in b {
                h ^= x as u32;
                for _ in 0..8 {
                    h = if h & 1 == 1 {
                        (h >> 1) ^ 0xedb8_8320
                    } else {
                        h >> 1
                    };
                }
            }
            assert_eq!(!h, crc);
        }
    }

    /// Decodes every alert sound from the real install. Run with: cargo test -- --ignored game_sounds
    #[test]
    #[ignore]
    fn game_sounds() {
        let bank = std::fs::read(bank_path().expect("game install")).unwrap();
        for n in 1..=16 {
            let w = alert_wav(&bank, n).unwrap();
            let secs = (w.len() - 44) as f64 / (44100.0 * 2.0 * 2.0);
            let peak = w[44..]
                .chunks(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
                .max()
                .unwrap();
            println!("sound {n}: {secs:.2} s, peak {peak}");
            assert!(
                secs > 1.0 && peak > 3000,
                "sound {n} decoded silent or short"
            );
        }
        if let Ok(dir) = std::env::var("EXILEKIT_WAV_OUT") {
            std::fs::write(
                format!("{dir}/AlertSound_01.wav"),
                alert_wav(&bank, 1).unwrap(),
            )
            .unwrap();
        }
    }
}
