pub const PAPER: [u8; 3] = [251, 246, 217];
pub const FOREST: [u8; 3] = [0, 66, 37];
pub const BOTTLE: [u8; 3] = [0, 106, 78];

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
    let x = (p[0] - 0.5).abs();
    let y = (p[1] - 0.5).abs();
    if (x - 0.35).max(0.0).hypot((y - 0.35).max(0.0)) > 0.15 {
        return None;
    }
    let ring = (x.hypot(y) - 0.325).abs() < 0.012;
    let north = [0.725, 0.235];
    let south = [0.275, 0.765];
    let center = [0.50, 0.50];
    let color = if inside(p, [north, [0.31, 0.435], center])
        || inside(p, [north, center, [0.69, 0.565]])
    {
        PAPER
    } else if inside(p, [south, [0.31, 0.435], center]) || inside(p, [south, center, [0.69, 0.565]])
    {
        [137, 194, 153]
    } else if ring {
        [113, 157, 126]
    } else if p[1] > 0.68 {
        FOREST
    } else {
        BOTTLE
    };
    Some(color)
}

fn inside(p: [f32; 2], [a, b, c]: [[f32; 2]; 3]) -> bool {
    let cross =
        |a: [f32; 2], b: [f32; 2]| (p[0] - b[0]) * (a[1] - b[1]) - (p[1] - b[1]) * (a[0] - b[0]);
    let signs = [cross(a, b), cross(b, c), cross(c, a)];
    signs.iter().all(|v| *v >= 0.0) || signs.iter().all(|v| *v <= 0.0)
}
