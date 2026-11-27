fn main() {
    #[cfg(windows)]
    {
        let ico = olustur_ico();
        let ico_yol = format!("{}/icon.ico", std::env::var("OUT_DIR").unwrap());
        std::fs::write(&ico_yol, &ico).expect("ICO yazılamadı");

        let mut res = winresource::WindowsResource::new();
        res.set_icon(&ico_yol);
        res.set("ProductName", "Sistem Monitörü");
        res.set("FileDescription", "Anlık sistem izleme aracı");
        if let Err(e) = res.compile() {
            println!("cargo:warning=İkon gömülemedi: {}", e);
        }
    }
}

#[cfg(windows)]
fn olustur_ico() -> Vec<u8> {
    let w: u32 = 32;
    let h: u32 = 32;
    let mut piksel = vec![[0u8; 4]; (w * h) as usize]; // RGBA

    let doldur =
        |p: &mut Vec<[u8; 4]>, x1: u32, y1: u32, x2: u32, y2: u32, r: u8, g: u8, b: u8| {
            for y in y1..=y2.min(h - 1) {
                for x in x1..=x2.min(w - 1) {
                    p[(y * w + x) as usize] = [r, g, b, 255];
                }
            }
        };

    // Monitör çerçevesi
    doldur(&mut piksel, 3, 2, 28, 20, 55, 60, 75);
    doldur(&mut piksel, 3, 2, 28, 2, 80, 85, 100); // üst parlama
    // Ekran
    doldur(&mut piksel, 5, 4, 26, 18, 12, 20, 38);
    // Ekrandaki çubuklar (sistem grafikleri)
    doldur(&mut piksel, 7, 6, 23, 7, 0, 195, 110); // yeşil - CPU
    doldur(&mut piksel, 7, 9, 20, 10, 25, 135, 220); // mavi - RAM
    doldur(&mut piksel, 7, 12, 17, 13, 225, 125, 50); // turuncu - Disk
    doldur(&mut piksel, 7, 15, 24, 16, 0, 185, 205); // cyan - Ağ
    // Güç LED'i
    doldur(&mut piksel, 15, 19, 16, 19, 0, 240, 95);
    // Ayak boynu
    doldur(&mut piksel, 14, 21, 17, 23, 55, 60, 75);
    // Ayak tabanı
    doldur(&mut piksel, 10, 24, 21, 25, 55, 60, 75);
    doldur(&mut piksel, 10, 24, 21, 24, 80, 85, 100);

    // ICO formatına dönüştür
    let piksel_boyut = w * h * 4;
    let satir_bayt = ((w + 31) / 32) * 4;
    let maske_boyut = satir_bayt * h;
    let bmp_boyut = 40 + piksel_boyut + maske_boyut;

    let mut ico = Vec::with_capacity((22 + bmp_boyut) as usize);

    // ICO başlık
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());

    // Dizin girişi
    ico.push(w as u8);
    ico.push(h as u8);
    ico.push(0);
    ico.push(0);
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&bmp_boyut.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());

    // BITMAPINFOHEADER
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(w as i32).to_le_bytes());
    ico.extend_from_slice(&((h * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&piksel_boyut.to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());

    // Piksel verisi (alttan üste, BGRA)
    for y in (0..h).rev() {
        for x in 0..w {
            let [r, g, b, a] = piksel[(y * w + x) as usize];
            ico.extend_from_slice(&[b, g, r, a]);
        }
    }

    // AND maskesi
    for y in (0..h).rev() {
        for bayt_idx in 0..(w / 8) {
            let mut bayt = 0u8;
            for bit in 0..8u32 {
                let x = bayt_idx * 8 + bit;
                if piksel[(y * w + x) as usize][3] == 0 {
                    bayt |= 1 << (7 - bit);
                }
            }
            ico.push(bayt);
        }
    }

    ico
}
