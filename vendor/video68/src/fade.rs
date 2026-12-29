//! Precompute an RGB fade for a 68000 cartridge. Step and channel offsets
//! are bytes as in the original renderer. ROM words are big endian.
pub fn interpolate(pair: &[u8; 2], step: &[u8; 64]) -> Option<usize> {
    let value = pair[0].wrapping_add(*step.get(pair[1] as usize)?) as usize;
    (value < 64 && value % 2 == 0).then_some(value)
}

pub fn shade(pair: &[[u8; 2]; 3], step: &[u8; 64], channels: &[[u8; 64]; 3]) -> Option<u16> {
    let mut word = 0;
    for (p, lut) in pair.iter().zip(channels) {
        let i = interpolate(p, step)?;
        word |= u16::from_be_bytes([lut[i], lut[i + 1]]);
    }
    Some(word)
}

pub fn expand<const N: usize>(
    input: &[[[u8; 2]; 3]; N],
    step: &[u8; 64],
    channels: &[[u8; 64]; 3],
) -> Option<[u16; N]> {
    let mut out = [0; N];
    for (dst, src) in out.iter_mut().zip(input) {
        *dst = shade(src, step, channels)?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_before_checking() {
        let mut step = [0; 64];
        step[3] = 252;
        assert_eq!(interpolate(&[6, 3], &step), Some(2));
        for p in [[2, 64], [63, 0], [64, 0], [2, 3]] {
            assert_eq!(interpolate(&p, &step), None);
        }
    }
    #[test]
    fn composes_three_words() {
        let mut channels = [[0; 64]; 3];
        channels[0][0] = 0x70;
        channels[1][63] = 0x22;
        channels[2][4] = 0x04;
        assert_eq!(
            expand(&[[[0, 0], [62, 0], [4, 0]]; 5], &[0; 64], &channels),
            Some([0x7422; 5])
        );
    }
}
