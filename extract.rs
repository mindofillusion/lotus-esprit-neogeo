// Offline decoder for the supplied Amiga disk. Only graphics and course records are emitted.
use std::{env, fs};
fn read(a: &[u8], pos: usize, n: usize) -> usize {
    a[pos..pos + n].iter().fold(0, |x, &v| x * 256 + v as usize)
}
fn decode(d: &[u8]) -> Vec<u8> {
    let mut end = 32 + read(d, 0, 2);
    let mut head = (end + 1) & !1;
    head += 4 * read(d, 2, 2);
    let mut word = read(d, head - 4, 4) as u32;
    let mut left = 31 - word.trailing_zeros();
    let mut bits = |n: usize| {
        let mut v = 0;
        for _ in 0..n {
            if left == 0 {
                head -= 4;
                word = read(d, head - 4, 4) as u32;
                left = 32
            }
            v = v * 2 + (word >> 31) as usize;
            word <<= 1;
            left -= 1
        }
        v
    };
    let nib = |p: usize| (d[8 + p / 2] as usize >> (4 * (1 - p % 2))) & 15;
    let mut table = [(0, 0); 256];
    let mut k = 0;
    for i in 0..16 {
        let n = nib(16 + i) + 1;
        let stop = k + (256 >> n);
        table[k..stop].fill((nib(i), n));
        k = stop;
        if k == 256 {
            break;
        }
    }
    let mut base = [0; 16];
    let mut m = 2;
    for (i, b) in base.iter_mut().enumerate() {
        if i == 12 {
            m = 1
        }
        *b = m;
        m += 1 << nib(32 + i)
    }
    let mut pos = read(d, 4, 4);
    assert!(pos < 100000);
    let mut out = vec![0; pos];
    while pos != 0 {
        let mut key = 0;
        let mut symbol = 0;
        for length in 1..=8 {
            key |= bits(1) << (8 - length);
            let (v, n) = table[key];
            if n == length {
                symbol = v;
                break;
            }
        }
        let len = base[symbol] + bits(nib(32 + symbol));
        if symbol >= 12 {
            out[pos - len..pos].copy_from_slice(&d[end - len..end]);
            end -= len;
            pos -= len
        } else {
            let used = out.len() - pos;
            let nb = (usize::BITS - used.leading_zeros()) as usize;
            let offset = bits(nb.clamp(4, 14).min(4 + len * 2));
            assert!(offset > 0 && offset <= used);
            for _ in 0..len {
                pos -= 1;
                out[pos] = out[pos + offset]
            }
        }
    }
    out
}
fn main() {
    let d = fs::read(env::args_os().nth(1).expect("ADF")).unwrap();
    assert_eq!(d.len(), 901120);
    assert_eq!(&d[..4], b"DOS\0");
    let mut dst = vec![0u8; 256 * 4];
    let mut kinds = [false; 256];
    let mut put = |i: usize, raw: &[u8]| {
        let start = dst.len() as u32;
        dst[4 * i..4 * i + 4].copy_from_slice(&start.to_le_bytes());
        dst.extend_from_slice(raw)
    };
    let addr = |i: usize| read(&d, 0x2604 + i * 8, 4);
    for i in 0..33 {
        let p = addr(i);
        let a = &d[p..p + 164 + read(&d, p, 2) * 12];
        for record in a[164..].chunks_exact(12) {
            for j in [2, 4, 6, 8] {
                kinds[record[j] as usize] = true
            }
        }
        put(i, a)
    }
    for i in [80, 81, 89, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105] {
        let raw = decode(&d[addr(i)..]);
        put(i, if i == 80 { &raw[..18030] } else { &raw })
    }
    put(110, &decode(&d[0x6cec8..]));
    for i in 132..172 {
        if kinds[i] {
            let j = match i {
                136 => 135,
                146 => 143,
                147 => 144,
                166 => 165,
                168 => 167,
                _ => i,
            };
            put(i, &decode(&d[addr(j)..]))
        }
    }
    println!(
        "{} bytes, {} roadside banks",
        dst.len(),
        kinds[128..].iter().filter(|x| **x).count()
    );
    fs::write("data/graphics.bin", dst).unwrap()
}
