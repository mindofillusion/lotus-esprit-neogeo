// Standalone check against paired speed observations from the A500 bench.
mod pal;
#[test]
fn observed_speeds() {
    let csv = include_str!("../mesures/amiga.csv");
    for (column, mode) in [0, 1, 2, 208, 224].into_iter().enumerate() {
        let mut p = pal::START;
        p.x = -64 << 16;
        let mut v = 0;
        let mut samples = csv.lines().skip(1);
        for t in 0..1768 {
            let key = if t < 1368 {
                16
            } else {
                match mode {
                    1 => 0,
                    2 => 32,
                    _ => 16,
                }
            };
            if t >= 1370 && mode >= 208 {
                p.x = mode << 16;
            }
            p.ground = (p.x >> 16) as i16;
            v = p.tick(v, key, 0);
            if t % 2 == 0 {
                let mut row = samples.next().unwrap().split(',');
                assert_eq!(row.next().unwrap().parse::<i32>().unwrap(), t);
                let reference = row.nth(column).unwrap().parse::<u16>().unwrap();
                assert_eq!(v, reference, "case {mode}, step {t}");
            }
        }
        assert!(samples.next().is_none());
    }
}
