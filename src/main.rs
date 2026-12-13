#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText, Rounding};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use sysinfo::{Disks, Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const GECMIS: usize = 60;

#[derive(Clone, Copy, PartialEq)]
enum Sekme {
    GenelBakis,
    Islemci,
    Bellek,
    Diskler,
    Ag,
    Islemler,
}

struct Uygulama {
    sys: System,
    diskler: Disks,
    aglar: Networks,
    ilk_islemler: Vec<Pid>,
    sekme: Sekme,
    cpu_gecmisi: VecDeque<f32>,
    bellek_gecmisi: VecDeque<f32>,
    ag_hiz_gelen: f64,
    ag_hiz_giden: f64,
    onceki_rx: u64,
    onceki_tx: u64,
    son_yenileme: Instant,
}

fn boyut_fmt(bayt: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;
    let b = bayt as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bayt)
    }
}

fn hiz_fmt(bps: f64) -> String {
    if bps >= 1_000_000.0 {
        format!("{:.1} MB/s", bps / 1_000_000.0)
    } else if bps >= 1_000.0 {
        format!("{:.1} KB/s", bps / 1_000.0)
    } else {
        format!("{:.0} B/s", bps)
    }
}

fn sure_fmt(sn: u64) -> String {
    let gun = sn / 86400;
    let saat = (sn % 86400) / 3600;
    let dk = (sn % 3600) / 60;
    if gun > 0 {
        format!("{} gün {:02}:{:02}", gun, saat, dk)
    } else {
        format!("{:02}:{:02}:{:02}", saat, dk, sn % 60)
    }
}

fn yuzde_rengi(yuzde: f32) -> Color32 {
    if yuzde > 90.0 {
        Color32::from_rgb(255, 70, 70)
    } else if yuzde > 70.0 {
        Color32::from_rgb(255, 180, 50)
    } else if yuzde > 40.0 {
        Color32::from_rgb(80, 200, 120)
    } else {
        Color32::from_rgb(60, 170, 230)
    }
}

fn ikon_olustur() -> egui::IconData {
    let w = 32usize;
    let h = 32usize;
    let mut rgba = vec![0u8; w * h * 4];

    let doldur = |rgba: &mut Vec<u8>, x1: usize, y1: usize, x2: usize, y2: usize, r: u8, g: u8, b: u8| {
        for y in y1..=y2.min(h - 1) {
            for x in x1..=x2.min(w - 1) {
                let i = (y * w + x) * 4;
                rgba[i] = r;
                rgba[i + 1] = g;
                rgba[i + 2] = b;
                rgba[i + 3] = 255;
            }
        }
    };

    doldur(&mut rgba, 3, 2, 28, 20, 55, 60, 75);
    doldur(&mut rgba, 3, 2, 28, 2, 80, 85, 100);
    doldur(&mut rgba, 5, 4, 26, 18, 12, 20, 38);
    doldur(&mut rgba, 7, 6, 23, 7, 0, 195, 110);
    doldur(&mut rgba, 7, 9, 20, 10, 25, 135, 220);
    doldur(&mut rgba, 7, 12, 17, 13, 225, 125, 50);
    doldur(&mut rgba, 7, 15, 24, 16, 0, 185, 205);
    doldur(&mut rgba, 15, 19, 16, 19, 0, 240, 95);
    doldur(&mut rgba, 14, 21, 17, 23, 55, 60, 75);
    doldur(&mut rgba, 10, 24, 21, 25, 55, 60, 75);
    doldur(&mut rgba, 10, 24, 21, 24, 80, 85, 100);

    egui::IconData {
        rgba,
        width: w as u32,
        height: h as u32,
    }
}

fn ilerleme_ciz(ui: &mut egui::Ui, yuzde: f32, renk: Color32, yukseklik: f32, etiket: &str) {
    let genislik = ui.available_width().min(500.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(genislik, yukseklik), egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(35, 38, 48));

    let oran = (yuzde / 100.0).clamp(0.0, 1.0);
    let dolgu_genislik = rect.width() * oran;
    if dolgu_genislik > 0.0 {
        let dolgu_rect = egui::Rect::from_min_size(rect.min, egui::vec2(dolgu_genislik, rect.height()));
        painter.rect_filled(dolgu_rect, Rounding::same(4.0), renk);
    }

    let metin = if etiket.is_empty() {
        format!("{:.1}%", yuzde)
    } else {
        format!("{} - {:.1}%", etiket, yuzde)
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        metin,
        egui::FontId::proportional(11.0),
        Color32::WHITE,
    );
}

fn grafik_ciz(ui: &mut egui::Ui, veri: &VecDeque<f32>, renk: Color32, yukseklik: f32) {
    let genislik = ui.available_width().min(500.0);
    let (response, painter) =
        ui.allocate_painter(egui::vec2(genislik, yukseklik), egui::Sense::hover());
    let rect = response.rect;

    painter.rect_filled(rect, Rounding::same(6.0), Color32::from_rgb(22, 25, 35));

    for i in 1..=3 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        painter.line_segment(
            [egui::pos2(rect.left() + 2.0, y), egui::pos2(rect.right() - 2.0, y)],
            egui::Stroke::new(0.5_f32, Color32::from_rgb(40, 43, 55)),
        );
    }

    for i in 0..=4 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        painter.text(
            egui::pos2(rect.left() + 4.0, y + 2.0),
            egui::Align2::LEFT_TOP,
            format!("{}%", 100 - i * 25),
            egui::FontId::proportional(8.0),
            Color32::from_rgb(70, 75, 90),
        );
    }

    if veri.len() < 2 {
        painter.rect_stroke(rect, Rounding::same(6.0), egui::Stroke::new(1.0_f32, Color32::from_rgb(40, 43, 55)));
        return;
    }

    let margin = 4.0;
    let noktalar: Vec<egui::Pos2> = veri
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = rect.left() + margin
                + (rect.width() - 2.0 * margin) * i as f32 / (GECMIS as f32 - 1.0);
            let y = rect.bottom() - margin
                - (rect.height() - 2.0 * margin) * (v / 100.0).clamp(0.0, 1.0);
            egui::pos2(x, y)
        })
        .collect();

    let dolgu_renk = Color32::from_rgba_unmultiplied(renk.r(), renk.g(), renk.b(), 30);
    let alt = rect.bottom() - margin;
    for i in 0..noktalar.len().saturating_sub(1) {
        let dortgen = vec![
            noktalar[i],
            noktalar[i + 1],
            egui::pos2(noktalar[i + 1].x, alt),
            egui::pos2(noktalar[i].x, alt),
        ];
        painter.add(egui::Shape::convex_polygon(
            dortgen,
            dolgu_renk,
            egui::Stroke::NONE,
        ));
    }

    for i in 0..noktalar.len().saturating_sub(1) {
        painter.line_segment(
            [noktalar[i], noktalar[i + 1]],
            egui::Stroke::new(2.0_f32, renk),
        );
    }

    if let Some(&son) = veri.back() {
        if let Some(&son_nokta) = noktalar.last() {
            painter.circle_filled(son_nokta, 3.5, renk);
            painter.text(
                egui::pos2(son_nokta.x - 5.0, son_nokta.y - 14.0),
                egui::Align2::RIGHT_BOTTOM,
                format!("{:.1}%", son),
                egui::FontId::proportional(10.0),
                Color32::WHITE,
            );
        }
    }

    painter.rect_stroke(rect, Rounding::same(6.0), egui::Stroke::new(1.0_f32, Color32::from_rgb(40, 43, 55)));
}

fn bolum_baslik(ui: &mut egui::Ui, baslik: &str) {
    ui.add_space(8.0);
    ui.label(
        RichText::new(baslik)
            .size(17.0)
            .strong()
            .color(Color32::from_rgb(130, 185, 255)),
    );
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(6.0);
}

fn bilgi_satiri(ui: &mut egui::Ui, etiket: &str, deger: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(etiket)
                .color(Color32::from_rgb(140, 145, 165))
                .size(13.0),
        );
        ui.label(RichText::new(deger).color(Color32::WHITE).size(13.0));
    });
}

impl Uygulama {
    fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
        let aglar = Networks::new_with_refreshed_list();
        let (onceki_rx, onceki_tx) = ag_toplami(&aglar);

        Self {
            sys,
            diskler: Disks::new_with_refreshed_list(),
            aglar,
            ilk_islemler: Vec::new(),
            sekme: Sekme::GenelBakis,
            cpu_gecmisi: VecDeque::with_capacity(GECMIS),
            bellek_gecmisi: VecDeque::with_capacity(GECMIS),
            ag_hiz_gelen: 0.0,
            ag_hiz_giden: 0.0,
            onceki_rx,
            onceki_tx,
            son_yenileme: Instant::now(),
        }
    }

    fn sekmeyi_yenile(&mut self) {
        if matches!(self.sekme, Sekme::GenelBakis | Sekme::Diskler) {
            self.diskler.refresh(true);
        }
        let bilgiler = match self.sekme {
            Sekme::GenelBakis => ProcessRefreshKind::nothing(),
            Sekme::Islemler => ProcessRefreshKind::nothing().with_cpu().with_memory(),
            _ => return,
        };
        self.sys.refresh_processes_specifics(ProcessesToUpdate::All, true, bilgiler);
        if self.sekme == Sekme::Islemler {
            let mut liste: Vec<_> = self.sys.processes().values().collect();
            liste.sort_unstable_by_key(|p| std::cmp::Reverse(p.memory()));
            self.ilk_islemler.clear();
            self.ilk_islemler.extend(liste.iter().take(25).map(|p| p.pid()));
        }
    }

    fn yenile(&mut self) {
        if self.son_yenileme.elapsed() < Duration::from_millis(900) {
            return;
        }

        let gecen = self.son_yenileme.elapsed().as_secs_f64().max(0.1);
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sekmeyi_yenile();

        let cpus = self.sys.cpus();
        let ort = cpus.iter().map(|c| c.cpu_usage()).sum::<f32>() / cpus.len().max(1) as f32;
        self.cpu_gecmisi.push_back(ort);
        if self.cpu_gecmisi.len() > GECMIS {
            self.cpu_gecmisi.pop_front();
        }

        let toplam = self.sys.total_memory() as f64;
        let kullanilan = self.sys.used_memory() as f64;
        let yuzde = if toplam > 0.0 {
            (kullanilan / toplam * 100.0) as f32
        } else {
            0.0
        };
        self.bellek_gecmisi.push_back(yuzde);
        if self.bellek_gecmisi.len() > GECMIS {
            self.bellek_gecmisi.pop_front();
        }

        self.aglar.refresh(true);
        let (rx, tx) = ag_toplami(&self.aglar);
        if self.onceki_rx > 0 {
            self.ag_hiz_gelen = rx.saturating_sub(self.onceki_rx) as f64 / gecen;
            self.ag_hiz_giden = tx.saturating_sub(self.onceki_tx) as f64 / gecen;
        }
        self.onceki_rx = rx;
        self.onceki_tx = tx;

        self.son_yenileme = Instant::now();
    }
}

fn ag_toplami(aglar: &Networks) -> (u64, u64) {
    aglar.list().values().fold((0, 0), |(rx, tx), n| {
        (rx + n.total_received(), tx + n.total_transmitted())
    })
}

fn genel_bakis_ciz(ui: &mut egui::Ui, uygulama: &Uygulama) {
    bolum_baslik(ui, "Sistem Bilgileri");

    egui::Frame::none()
        .fill(Color32::from_rgb(24, 27, 38))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            bilgi_satiri(ui, "İşletim Sistemi:  ", &System::name().unwrap_or_else(|| "Bilinmiyor".into()));
            bilgi_satiri(ui, "Sürüm:  ", &System::os_version().unwrap_or_else(|| "-".into()));
            bilgi_satiri(ui, "Bilgisayar:  ", &System::host_name().unwrap_or_else(|| "-".into()));
            bilgi_satiri(ui, "Çalışma Süresi:  ", &sure_fmt(System::uptime()));
            bilgi_satiri(ui, "Toplam İşlem:  ", &uygulama.sys.processes().len().to_string());
        });

    bolum_baslik(ui, "İşlemci (CPU)");
    let cpu_ort = uygulama.cpu_gecmisi.back().copied().unwrap_or(0.0);
    ilerleme_ciz(ui, cpu_ort, yuzde_rengi(cpu_ort), 22.0, "CPU");
    ui.add_space(6.0);
    grafik_ciz(ui, &uygulama.cpu_gecmisi, Color32::from_rgb(0, 200, 120), 100.0);

    bolum_baslik(ui, "Bellek (RAM)");
    let bel_ort = uygulama.bellek_gecmisi.back().copied().unwrap_or(0.0);
    let toplam_bel = uygulama.sys.total_memory();
    let kullanilan_bel = uygulama.sys.used_memory();
    ilerleme_ciz(ui, bel_ort, yuzde_rengi(bel_ort), 22.0,
        &format!("{} / {}", boyut_fmt(kullanilan_bel), boyut_fmt(toplam_bel)));
    ui.add_space(6.0);
    grafik_ciz(ui, &uygulama.bellek_gecmisi, Color32::from_rgb(50, 150, 255), 100.0);

    bolum_baslik(ui, "Diskler");
    for disk in uygulama.diskler.list() {
        let toplam = disk.total_space();
        let bos = disk.available_space();
        let kullanilan = toplam.saturating_sub(bos);
        let yuzde = if toplam > 0 { (kullanilan as f64 / toplam as f64 * 100.0) as f32 } else { 0.0 };
        let isim = format!("{} ({})",
            disk.mount_point().to_string_lossy(),
            disk.name().to_str().unwrap_or("Disk"));
        let detay = format!("{} - {} / {}",
            isim, boyut_fmt(kullanilan), boyut_fmt(toplam));
        ilerleme_ciz(ui, yuzde, yuzde_rengi(yuzde), 20.0, &detay);
        ui.add_space(4.0);
    }

    bolum_baslik(ui, "Ağ");
    egui::Frame::none()
        .fill(Color32::from_rgb(24, 27, 38))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Gelen:").color(Color32::from_rgb(140, 145, 165)));
                ui.label(RichText::new(hiz_fmt(uygulama.ag_hiz_gelen)).color(Color32::from_rgb(80, 210, 140)).strong());
                ui.add_space(30.0);
                ui.label(RichText::new("Giden:").color(Color32::from_rgb(140, 145, 165)));
                ui.label(RichText::new(hiz_fmt(uygulama.ag_hiz_giden)).color(Color32::from_rgb(255, 180, 60)).strong());
            });
        });

    ui.add_space(20.0);
}

fn islemci_ciz(ui: &mut egui::Ui, uygulama: &Uygulama) {
    bolum_baslik(ui, "İşlemci Detayları");

    let cpus = uygulama.sys.cpus();
    if let Some(ilk) = cpus.first() {
        bilgi_satiri(ui, "Model:  ", ilk.brand());
    }
    bilgi_satiri(ui, "Çekirdek:  ",
        &format!("{} fiziksel / {} mantıksal",
            System::physical_core_count().unwrap_or(0), cpus.len()));
    ui.add_space(10.0);

    let ort = uygulama.cpu_gecmisi.back().copied().unwrap_or(0.0);
    ui.label(RichText::new(format!("Toplam Kullanım: {:.1}%", ort)).size(15.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ilerleme_ciz(ui, ort, yuzde_rengi(ort), 24.0, "");
    ui.add_space(8.0);

    ui.label(RichText::new("CPU Geçmişi (son 60 saniye)").color(Color32::from_rgb(140, 145, 165)));
    ui.add_space(4.0);
    grafik_ciz(ui, &uygulama.cpu_gecmisi, Color32::from_rgb(0, 200, 120), 140.0);
    ui.add_space(12.0);

    ui.label(RichText::new("Çekirdek Kullanımları").size(14.0).strong().color(Color32::from_rgb(130, 185, 255)));
    ui.add_space(6.0);

    let cols = if cpus.len() > 8 { 2 } else { 1 };
    egui::Grid::new("cpu_grid")
        .num_columns(cols * 3)
        .spacing(egui::vec2(8.0, 3.0))
        .show(ui, |ui| {
            for (i, cpu) in cpus.iter().enumerate() {
                let kullanim = cpu.cpu_usage();
                ui.label(RichText::new(format!("CPU {:>2}:", i)).size(12.0).color(Color32::from_rgb(140, 145, 165)));
                let bar_w = 120.0;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(bar_w, 14.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, Rounding::same(3.0), Color32::from_rgb(35, 38, 48));
                let dolu = rect.width() * (kullanim / 100.0).clamp(0.0, 1.0);
                if dolu > 0.0 {
                    let d = egui::Rect::from_min_size(rect.min, egui::vec2(dolu, rect.height()));
                    painter.rect_filled(d, Rounding::same(3.0), yuzde_rengi(kullanim));
                }
                ui.label(RichText::new(format!("{:5.1}%", kullanim)).size(12.0).color(Color32::WHITE));
                if cols == 2 && i % 2 == 1 {
                    ui.end_row();
                } else if cols == 1 {
                    ui.end_row();
                }
            }
        });

    ui.add_space(20.0);
}

fn bellek_ciz(ui: &mut egui::Ui, uygulama: &Uygulama) {
    bolum_baslik(ui, "Bellek Detayları");

    let toplam = uygulama.sys.total_memory();
    let kullanilan = uygulama.sys.used_memory();
    let bos = uygulama.sys.available_memory();
    let yuzde = if toplam > 0 { (kullanilan as f64 / toplam as f64 * 100.0) as f32 } else { 0.0 };

    egui::Frame::none()
        .fill(Color32::from_rgb(24, 27, 38))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            bilgi_satiri(ui, "Toplam:  ", &boyut_fmt(toplam));
            bilgi_satiri(ui, "Kullanılan:  ", &boyut_fmt(kullanilan));
            bilgi_satiri(ui, "Kullanılabilir:  ", &boyut_fmt(bos));
        });

    ui.add_space(8.0);
    ui.label(RichText::new(format!("RAM Kullanımı: {:.1}%", yuzde)).size(15.0).strong().color(Color32::WHITE));
    ui.add_space(4.0);
    ilerleme_ciz(ui, yuzde, yuzde_rengi(yuzde), 24.0, "");
    ui.add_space(8.0);

    ui.label(RichText::new("Bellek Geçmişi (son 60 saniye)").color(Color32::from_rgb(140, 145, 165)));
    ui.add_space(4.0);
    grafik_ciz(ui, &uygulama.bellek_gecmisi, Color32::from_rgb(50, 150, 255), 140.0);

    let swap_toplam = uygulama.sys.total_swap();
    let swap_kullanilan = uygulama.sys.used_swap();
    if swap_toplam > 0 {
        ui.add_space(12.0);
        bolum_baslik(ui, "Swap Bellek");
        let swap_yuzde = (swap_kullanilan as f64 / swap_toplam as f64 * 100.0) as f32;
        let detay = format!("{} / {}", boyut_fmt(swap_kullanilan), boyut_fmt(swap_toplam));
        ilerleme_ciz(ui, swap_yuzde, yuzde_rengi(swap_yuzde), 22.0, &detay);
    }

    ui.add_space(20.0);
}

fn disk_ciz(ui: &mut egui::Ui, uygulama: &Uygulama) {
    bolum_baslik(ui, "Disk Bilgileri");

    for disk in uygulama.diskler.list() {
        let toplam = disk.total_space();
        let bos = disk.available_space();
        let kullanilan = toplam.saturating_sub(bos);
        let yuzde = if toplam > 0 { (kullanilan as f64 / toplam as f64 * 100.0) as f32 } else { 0.0 };
        let ds = String::from_utf8_lossy(disk.file_system().as_encoded_bytes());

        egui::Frame::none()
            .fill(Color32::from_rgb(24, 27, 38))
            .rounding(Rounding::same(8.0))
            .inner_margin(egui::Margin::same(14.0))
            .outer_margin(egui::Margin::symmetric(0.0, 4.0))
            .show(ui, |ui| {
                ui.label(RichText::new(format!("{} ({})",
                    disk.mount_point().to_string_lossy(),
                    disk.name().to_str().unwrap_or("Disk")))
                    .size(15.0).strong().color(Color32::WHITE));
                ui.add_space(4.0);
                bilgi_satiri(ui, "Dosya Sistemi:  ", &ds);
                bilgi_satiri(ui, "Toplam:  ", &boyut_fmt(toplam));
                bilgi_satiri(ui, "Kullanılan:  ", &boyut_fmt(kullanilan));
                bilgi_satiri(ui, "Boş:  ", &boyut_fmt(bos));
                ui.add_space(6.0);
                ilerleme_ciz(ui, yuzde, yuzde_rengi(yuzde), 22.0, "");
            });
    }

    ui.add_space(20.0);
}

fn ag_ciz(ui: &mut egui::Ui, uygulama: &Uygulama) {
    bolum_baslik(ui, "Ağ Bilgileri");

    egui::Frame::none()
        .fill(Color32::from_rgb(24, 27, 38))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.label(RichText::new("Anlık Hız").size(14.0).strong().color(Color32::from_rgb(130, 185, 255)));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Gelen:  ").size(14.0).color(Color32::from_rgb(140, 145, 165)));
                ui.label(RichText::new(hiz_fmt(uygulama.ag_hiz_gelen)).size(16.0).strong().color(Color32::from_rgb(80, 210, 140)));
                ui.add_space(40.0);
                ui.label(RichText::new("Giden:  ").size(14.0).color(Color32::from_rgb(140, 145, 165)));
                ui.label(RichText::new(hiz_fmt(uygulama.ag_hiz_giden)).size(16.0).strong().color(Color32::from_rgb(255, 180, 60)));
            });
        });

    ui.add_space(10.0);

    for (isim, veri) in uygulama.aglar.list() {
        let gelen = veri.total_received();
        let giden = veri.total_transmitted();
        if gelen == 0 && giden == 0 {
            continue;
        }

        egui::Frame::none()
            .fill(Color32::from_rgb(24, 27, 38))
            .rounding(Rounding::same(8.0))
            .inner_margin(egui::Margin::same(12.0))
            .outer_margin(egui::Margin::symmetric(0.0, 3.0))
            .show(ui, |ui| {
                ui.label(RichText::new(isim).size(14.0).strong().color(Color32::WHITE));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Gelen: {}", boyut_fmt(gelen))).size(12.0).color(Color32::from_rgb(80, 210, 140)));
                    ui.add_space(20.0);
                    ui.label(RichText::new(format!("Giden: {}", boyut_fmt(giden))).size(12.0).color(Color32::from_rgb(255, 180, 60)));
                });
            });
    }

    ui.add_space(20.0);
}

fn islem_ciz(ui: &mut egui::Ui, uygulama: &Uygulama) {
    bolum_baslik(ui, "En Çok Kaynak Kullanan İşlemler");

    let islemler = uygulama.ilk_islemler.iter().filter_map(|pid| uygulama.sys.process(*pid));

    egui::Frame::none()
        .fill(Color32::from_rgb(24, 27, 38))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            egui::Grid::new("islem_tablosu")
                .num_columns(4)
                .spacing(egui::vec2(16.0, 4.0))
                .striped(true)
                .min_col_width(60.0)
                .show(ui, |ui| {
                    ui.label(RichText::new("PID").size(13.0).strong().color(Color32::from_rgb(130, 185, 255)));
                    ui.label(RichText::new("İşlem").size(13.0).strong().color(Color32::from_rgb(130, 185, 255)));
                    ui.label(RichText::new("CPU %").size(13.0).strong().color(Color32::from_rgb(130, 185, 255)));
                    ui.label(RichText::new("Bellek").size(13.0).strong().color(Color32::from_rgb(130, 185, 255)));
                    ui.end_row();

                    for islem in islemler {
                        let bellek = islem.memory();
                        if bellek == 0 {
                            continue;
                        }
                        let cpu = islem.cpu_usage();
                        let isim: String = islem.name().to_string_lossy().chars().take(35).collect();

                        ui.label(RichText::new(islem.pid().to_string()).size(12.0).color(Color32::from_rgb(120, 125, 140)));
                        ui.label(RichText::new(&isim).size(12.0).color(Color32::WHITE));
                        let cpu_renk = if cpu > 50.0 {
                            Color32::from_rgb(255, 70, 70)
                        } else if cpu > 20.0 {
                            Color32::from_rgb(255, 180, 50)
                        } else {
                            Color32::from_rgb(160, 165, 180)
                        };
                        ui.label(RichText::new(format!("{:.1}%", cpu)).size(12.0).color(cpu_renk));
                        ui.label(RichText::new(boyut_fmt(bellek)).size(12.0).color(Color32::from_rgb(80, 210, 140)));
                        ui.end_row();
                    }
                });
        });

    ui.add_space(20.0);
}

impl eframe::App for Uygulama {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().minimized == Some(true)) {
            return;
        }
        let onceki_sekme = self.sekme;
        self.yenile();
        ctx.request_repaint_after(Duration::from_secs(1));

        egui::SidePanel::left("kenar_panel")
            .exact_width(185.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(20, 22, 32))
                    .inner_margin(egui::Margin::same(10.0)),
            )
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Sistem Monitörü")
                            .size(17.0)
                            .strong()
                            .color(Color32::from_rgb(140, 190, 255)),
                    );
                    ui.label(
                        RichText::new("v2.0")
                            .size(11.0)
                            .color(Color32::from_rgb(80, 85, 100)),
                    );
                });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                let sekmeler = [
                    (Sekme::GenelBakis, "  Genel Bakis"),
                    (Sekme::Islemci, "  Islemci (CPU)"),
                    (Sekme::Bellek, "  Bellek (RAM)"),
                    (Sekme::Diskler, "  Diskler"),
                    (Sekme::Ag, "  Ag"),
                    (Sekme::Islemler, "  Islemler"),
                ];

                for (sekme, etiket) in sekmeler {
                    let secili = self.sekme == sekme;
                    let renk = if secili {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(150, 155, 170)
                    };
                    if ui
                        .selectable_label(secili, RichText::new(etiket).size(14.0).color(renk))
                        .clicked()
                    {
                        self.sekme = sekme;
                    }
                    ui.add_space(2.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format!("Uptime: {}", sure_fmt(System::uptime())))
                            .size(10.0)
                            .color(Color32::from_rgb(80, 85, 100)),
                    );
                    ui.label(
                        RichText::new(System::host_name().unwrap_or_default())
                            .size(11.0)
                            .color(Color32::from_rgb(100, 105, 120)),
                    );
                });
            });

        if self.sekme != onceki_sekme {
            self.sekmeyi_yenile();
        }
        let sekme = self.sekme;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(16, 18, 26))
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| match sekme {
                        Sekme::GenelBakis => genel_bakis_ciz(ui, self),
                        Sekme::Islemci => islemci_ciz(ui, self),
                        Sekme::Bellek => bellek_ciz(ui, self),
                        Sekme::Diskler => disk_ciz(ui, self),
                        Sekme::Ag => ag_ciz(ui, self),
                        Sekme::Islemler => islem_ciz(ui, self),
                    });
            });
    }
}

fn main() -> eframe::Result {
    let ikon = ikon_olustur();

    let secenekler = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Sistem Monitörü")
            .with_inner_size([960.0, 680.0])
            .with_min_inner_size([750.0, 500.0])
            .with_icon(ikon),
        ..Default::default()
    };

    eframe::run_native(
        "Sistem Monitörü",
        secenekler,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_rgb(16, 18, 26);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(Uygulama::new()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hizli_yeniden_cizim_yeni_ornek_eklemez() {
        let mut app = Uygulama::new();
        app.son_yenileme -= Duration::from_secs(1);
        app.yenile();
        app.yenile();
        assert_eq!(app.cpu_gecmisi.len(), 1);
        assert_eq!(app.bellek_gecmisi.len(), 1);
    }

    #[test]
    fn islem_listesi_bellege_gore_sirali_ve_sinirli() {
        let mut app = Uygulama::new();
        app.sekme = Sekme::Islemler;
        app.sekmeyi_yenile();
        assert_eq!(app.ilk_islemler.len(), app.sys.processes().len().min(25));
        let bellek = |pid| app.sys.process(pid).unwrap().memory();
        assert!(app.ilk_islemler.windows(2).all(|w| bellek(w[0]) >= bellek(w[1])));
    }
}
