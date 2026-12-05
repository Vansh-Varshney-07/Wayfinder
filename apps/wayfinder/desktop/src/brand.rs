pub fn logo(size: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0_u32; 4];
            for dy in [0.125, 0.375, 0.625, 0.875] {
                for dx in [0.125, 0.375, 0.625, 0.875] {
                    let p = [(x as f32 + dx) / size as f32, (y as f32 + dy) / size as f32];
                    if let Some(color) = sample(p) {
                        for channel in 0..3 {
                            sum[channel] += u32::from(color[channel]);
                        }
                        sum[3] += 1;
                    }
                }
            }
            let samples = sum[3].max(1);
            pixels.extend(sum[..3].iter().map(|value| (value / samples) as u8));
            pixels.push((sum[3] * 255 / 16) as u8);
        }
    }
    pixels
}

fn sample(p: [f32; 2]) -> Option<[u8; 3]> {
    let points = [
        [0.12, 0.25],
        [0.31, 0.76],
        [0.51, 0.36],
        [0.68, 0.76],
        [0.88, 0.25],
    ];
    points
        .windows(2)
        .any(|s| segment_distance(p, s[0], s[1]) < 0.078)
        .then(|| {
            let t = ((p[1] - 0.18) / 0.65).clamp(0.0, 1.0);
            let top = [105.0, 133.0, 249.0];
            let bottom = [174.0, 105.0, 247.0];
            std::array::from_fn(|i| (top[i] + (bottom[i] - top[i]) * t) as u8)
        })
}

fn segment_distance([x, y]: [f32; 2], [ax, ay]: [f32; 2], [bx, by]: [f32; 2]) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - ax - t * dx).hypot(y - ay - t * dy)
}
