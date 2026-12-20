//! Reader for Prusa binary G-code (`.bgcode`, format of libbgcode): the file metadata, the
//! printer metadata and the G-code text. The format: a 10-byte file header (`GCDE`, version
//! u32, checksum type u16), then blocks of: type u16, compression u16, uncompressed size
//! u32, compressed size u32 (only when compressed), parameters (6 bytes for a thumbnail, else
//! 2: the encoding), the data, and a 4-byte CRC32 when the checksum type is 1. G-code blocks
//! are heatshrink-compressed and MeatPack-encoded.

/// Block types.
const FILE_METADATA: u16 = 0;
const GCODE: u16 = 1;
const PRINTER_METADATA: u16 = 3;
const THUMBNAIL: u16 = 5;

/// What cadai reads from a binary G-code file.
#[derive(Debug, Default)]
pub(super) struct Bgcode {
    /// `key=value` lines of the file metadata block.
    pub file_metadata: String,
    /// `key=value` lines of the printer metadata block.
    pub printer_metadata: String,
    /// The G-code text, without the spaces MeatPack drops between G-code parameters.
    pub gcode: String,
}

fn cut_short() -> String {
    "the binary G-code is cut short (a block ends past the end of the file). Hint: slice \
     again; the slicer may have stopped while writing."
        .to_string()
}

fn u16_at(b: &[u8], at: usize) -> Result<u16, String> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(cut_short)
}

fn u32_at(b: &[u8], at: usize) -> Result<u32, String> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(cut_short)
}

/// Reads the blocks of `bytes` (a whole `.bgcode` file).
pub(super) fn read(bytes: &[u8]) -> Result<Bgcode, String> {
    if bytes.len() < 10 {
        return Err(cut_short());
    }
    if &bytes[0..4] != b"GCDE" {
        return Err("the file is not binary G-code (no `GCDE` header)".to_string());
    }
    let checksum = match u16_at(bytes, 8)? {
        0 => 0,
        1 => 4,
        c => {
            return Err(format!(
                "the binary G-code has an unknown checksum type {c}"
            ))
        }
    };
    let mut out = Bgcode::default();
    let mut at = 10;
    while at < bytes.len() {
        let ty = u16_at(bytes, at)?;
        let compression = u16_at(bytes, at + 2)?;
        let size = u32_at(bytes, at + 4)? as usize;
        at += 8;
        let stored = if compression == 0 {
            size
        } else {
            let s = u32_at(bytes, at)? as usize;
            at += 4;
            s
        };
        let params = if ty == THUMBNAIL { 6 } else { 2 };
        let encoding = u16_at(bytes, at)?;
        at += params;
        let data = bytes.get(at..at + stored).ok_or_else(cut_short)?;
        at += stored;
        if at + checksum > bytes.len() {
            return Err(cut_short());
        }
        at += checksum;
        if !matches!(ty, FILE_METADATA | PRINTER_METADATA | GCODE) {
            continue;
        }
        let raw = decompress(data, compression, size)?;
        match ty {
            FILE_METADATA => out.file_metadata.push_str(&String::from_utf8_lossy(&raw)),
            PRINTER_METADATA => out
                .printer_metadata
                .push_str(&String::from_utf8_lossy(&raw)),
            _ => {
                let text = match encoding {
                    0 => raw,
                    1 | 2 => unmeatpack(&raw),
                    e => return Err(format!("the binary G-code has an unknown encoding {e}")),
                };
                out.gcode.push_str(&String::from_utf8_lossy(&text));
            }
        }
    }
    Ok(out)
}

/// The data of a block, uncompressed to `size` bytes.
fn decompress(data: &[u8], compression: u16, size: usize) -> Result<Vec<u8>, String> {
    let raw = match compression {
        0 => data.to_vec(),
        2 => heatshrink(data, 11, 4, size)?,
        3 => heatshrink(data, 12, 4, size)?,
        c => {
            return Err(format!(
                "the binary G-code has a block with compression {c} (1 = deflate), which cadai \
                 cannot read. Hint: slice to .gcode for text G-code."
            ))
        }
    };
    if raw.len() != size {
        return Err(format!(
            "the binary G-code has a block of {} bytes where its header says {size}",
            raw.len()
        ));
    }
    Ok(raw)
}

/// Heatshrink decoding (LZSS) with a window of `2^window` bytes and back-references of up
/// to `2^lookahead` bytes; stops at `size` bytes or at the end of the input.
fn heatshrink(data: &[u8], window: u32, lookahead: u32, size: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(size);
    let mut bit = 0usize;
    let total = data.len() * 8;
    let mut read = |n: u32| -> Option<usize> {
        if bit + n as usize > total {
            return None;
        }
        let mut v = 0usize;
        for _ in 0..n {
            let b = (data[bit / 8] >> (7 - bit % 8)) & 1;
            v = (v << 1) | b as usize;
            bit += 1;
        }
        Some(v)
    };
    while out.len() < size {
        let Some(tag) = read(1) else { break };
        if tag == 1 {
            let Some(c) = read(8) else { break };
            out.push(c as u8);
        } else {
            let Some(index) = read(window) else { break };
            let Some(count) = read(lookahead) else { break };
            let back = index + 1;
            if back > out.len() {
                return Err("the binary G-code has a broken compressed block".to_string());
            }
            for _ in 0..count + 1 {
                out.push(out[out.len() - back]);
            }
        }
    }
    Ok(out)
}

/// MeatPack decoding of G-code text (as libbgcode's `unbinarize`, without putting back the
/// spaces it drops between G-code parameters).
fn unmeatpack(data: &[u8]) -> Vec<u8> {
    const SIGNAL: u8 = 0xFF;
    const ENABLE_PACKING: u8 = 251;
    const DISABLE_PACKING: u8 = 250;
    const RESET_ALL: u8 = 249;
    const ENABLE_NO_SPACES: u8 = 247;
    const DISABLE_NO_SPACES: u8 = 246;
    let mut d = MeatPack::default();
    let mut signals = 0;
    let mut command = false;
    for &c in data {
        if c == SIGNAL {
            if signals > 0 {
                command = true;
                signals = 0;
            } else {
                signals += 1;
            }
            continue;
        }
        if command {
            match c {
                ENABLE_PACKING => d.packing = true,
                DISABLE_PACKING | RESET_ALL => d.packing = false,
                ENABLE_NO_SPACES => d.no_spaces = true,
                DISABLE_NO_SPACES => d.no_spaces = false,
                _ => {}
            }
            command = false;
            continue;
        }
        if signals > 0 {
            d.receive(SIGNAL);
            signals = 0;
        }
        d.receive(c);
    }
    d.out
}

/// State of the MeatPack decoder.
#[derive(Default)]
struct MeatPack {
    out: Vec<u8>,
    packing: bool,
    no_spaces: bool,
    /// Full-width bytes still to come for the current packed byte.
    full_chars: u32,
    /// A packed character that follows the next full-width byte.
    buffered: Option<u8>,
}

impl MeatPack {
    fn char_of(&self, c: u8) -> u8 {
        match c {
            0..=9 => b'0' + c,
            10 => b'.',
            11 if self.no_spaces => b'E',
            11 => b' ',
            12 => b'\n',
            13 => b'G',
            _ => b'X',
        }
    }

    fn emit(&mut self, c: u8) {
        // Like libbgcode, a newline after a newline is dropped.
        if c != b'\n' || self.out.last() != Some(&b'\n') {
            self.out.push(c);
        }
    }

    fn receive(&mut self, c: u8) {
        if !self.packing {
            self.emit(c);
        } else if self.full_chars > 0 {
            self.emit(c);
            if let Some(b) = self.buffered.take() {
                self.emit(b);
            }
            self.full_chars -= 1;
        } else {
            let (lo, hi) = (c & 0xF, c >> 4);
            if lo == 0xF {
                self.full_chars += 1;
                if hi == 0xF {
                    self.full_chars += 1;
                } else {
                    self.buffered = Some(self.char_of(hi));
                }
            } else {
                let first = self.char_of(lo);
                self.emit(first);
                // A packed newline ends the line: the other half of the byte is padding.
                if first != b'\n' {
                    if hi == 0xF {
                        self.full_chars += 1;
                    } else {
                        let second = self.char_of(hi);
                        self.emit(second);
                    }
                }
            }
        }
    }
}
