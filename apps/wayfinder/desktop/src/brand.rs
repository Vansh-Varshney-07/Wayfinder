pub fn logo(size: u32) -> Vec<u8> {
    // The first 64 × 64 cell contains the SVG mark used in the native rail.
    const ATLAS: &[u8; 512 * 512] = include_bytes!("../assets/preview-icons.mask");
    const COLOR: [u8; 3] = [72, 93, 52];
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    let samples = 64 / size;
    for y in 0..size {
        for x in 0..size {
            let mut alpha = 0;
            for dy in 0..samples {
                for dx in 0..samples {
                    let at = (y * samples + dy) * 512 + x * samples + dx;
                    alpha += u32::from(ATLAS[at as usize]);
                }
            }
            pixels.extend(COLOR);
            pixels.push((alpha / (samples * samples)) as u8);
        }
    }
    pixels
}
