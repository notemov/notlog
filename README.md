# notlog

Rust ile yazılmış masaüstü sistem monitörü. Bilgisayarınızın CPU, bellek, disk ve ağ kullanımını anlık olarak takip edin.

![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-0078D6?style=flat&logo=windows&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green.svg)

## Özellikler

- **Anlık CPU takibi** — genel kullanım + çekirdek bazlı detay + canlı grafik
- **Bellek izleme** — RAM ve Swap kullanımı + geçmiş grafiği
- **Disk bilgileri** — tüm sürücüler, dosya sistemi, kapasite çubukları
- **Ağ hızı** — anlık gelen/giden trafik + arayüz detayları
- **İşlem listesi** — en çok kaynak kullanan programlar (CPU % ve bellek)
- **Modern arayüz** — koyu temalı, sol panelli navigasyon
- **Her saniye güncellenir** — gerçek zamanlı izleme

## Ekran Görüntüsü

Uygulama açıldığında koyu temalı modern bir pencere açılır. Sol panelden sekmeler arası geçiş yapabilirsiniz.

## Kurulum

### Gereksinimler

- [Rust](https://rustup.rs/) (1.70+)

### Derleme

```bash
git clone https://github.com/notemov/notlog.git
cd notlog
cargo build --release
```

Derlenen dosya `target/release/sistem-monitor.exe` konumunda olacaktır.

### Çalıştırma

```bash
cargo run --release
```

Ya da derlenen `.exe` dosyasına çift tıklayın.

## Kullanılan Teknolojiler

- **[eframe/egui](https://github.com/emilk/egui)** — Immediate mode GUI framework
- **[sysinfo](https://github.com/GuillaumeGomez/sysinfo)** — Sistem bilgisi kütüphanesi
- **[winresource](https://github.com/nicokoenig/winresource)** — Windows uygulama ikonu

## Lisans

MIT
