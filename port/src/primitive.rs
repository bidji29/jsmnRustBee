//! The leaf `primitive` (port/LEAVES.md): jsmn's own `jsmn_parse_primitive`, default build.

pub fn answer(input: &[u8], out: &mut [u8]) -> Result<usize, ()> {
    let a = input.first().copied().unwrap_or(0) as usize;
    let b = input.get(1).copied().unwrap_or(0);
    let text: &[u8] = input.get(2..).unwrap_or(&[]);
    let count = (b % 4) as u32;
    let null = b & 4 != 0;

    let start = (a % (text.len() + 1)) as u32;
    let mut pos = start;
    let mut toknext = ((b >> 3) % 4) as u32;
    // The one token the call may fill: its index, then where it ends.
    let mut filled: Option<(u32, u32)> = None;
    let mut ret: i32 = 0;
    let mut invalid = false;

    while (pos as usize) < text.len() && text[pos as usize] != 0 {
        let c = text[pos as usize];
        if matches!(c, b':' | b'\t' | b'\r' | b'\n' | b' ' | b',' | b']' | b'}') {
            break;
        }
        // `char` signed or not, a byte of 127 and above is refused.
        if c < 32 || c >= 127 {
            invalid = true;
            break;
        }
        pos += 1;
    }

    if invalid {
        pos = start;
        ret = -2;
    } else if null {
        // jsmn steps back even when it read nothing: at 0 the unsigned position wraps.
        pos = pos.wrapping_sub(1);
    } else if toknext >= count {
        pos = start;
        ret = -1;
    } else {
        filled = Some((toknext, pos));
        toknext += 1;
        pos = pos.wrapping_sub(1);
    }

    let mut len = 0;
    let mut put = |v: u32| {
        out[len..len + 4].copy_from_slice(&v.to_le_bytes());
        len += 4;
    };
    put(ret as u32);
    put(pos);
    put(toknext);
    put(u32::MAX);
    if !null {
        let mut i = 0;
        while i < toknext && i < count {
            match filled {
                Some((at, end)) if at == i => {
                    put(8);
                    put(start);
                    put(end);
                    put(0);
                }
                _ => {
                    put(0);
                    put(0);
                    put(0);
                    put(0);
                }
            }
            i += 1;
        }
    }
    Ok(len)
}
