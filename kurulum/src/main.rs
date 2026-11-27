#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText, Rounding};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const UYGULAMA_BYTES: &[u8] = include_bytes!("../../target/release/sistem-monitor.exe");

#[derive(Clone)]
struct KurulumDurumu {
    ilerleme: f32,
    mesaj: String,
    tamamlandi: bool,
    hata: Option<String>,
    hedef_exe: Option<PathBuf>,
}

struct KurulumUygulamasi {
    durum: Arc<Mutex<KurulumDurumu>>,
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

fn kisayol_olustur(hedef_exe: &PathBuf, kisayol_yolu: &PathBuf) -> Result<(), String> {
    let hedef_str = hedef_exe.to_string_lossy().replace('\'', "''");
    let kisayol_str = kisayol_yolu.to_string_lossy().replace('\'', "''");
    let calisma_dizini = hedef_exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();

    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{}'); \
         $s.TargetPath = '{}'; \
         $s.WorkingDirectory = '{}'; \
         $s.IconLocation = '{},0'; \
         $s.Description = 'notlog Sistem Monitörü'; \
         $s.Save()",
        kisayol_str, hedef_str, calisma_dizini, hedef_str
    );

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script]);

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let cikti = cmd
        .output()
        .map_err(|e| format!("Kısayol komutu çalıştırılamadı: {}", e))?;

    if !cikti.status.success() {
        return Err(String::from_utf8_lossy(&cikti.stderr).to_string());
    }
    Ok(())
}

fn kurulumu_yap(durum: Arc<Mutex<KurulumDurumu>>, ctx: egui::Context) {
    let adim_guncelle = |ilerleme: f32, mesaj: &str| {
        if let Ok(mut d) = durum.lock() {
            d.ilerleme = ilerleme;
            d.mesaj = mesaj.to_string();
        }
        ctx.request_repaint();
    };

    adim_guncelle(0.15, "Kurulum klasörü hazırlanıyor...");
    std::thread::sleep(std::time::Duration::from_millis(250));

    let local_app_data = std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("USERPROFILE").map(|p| format!("{}\\AppData\\Local", p)))
        .unwrap_or_else(|_| ".".to_string());

    let kurulum_klasoru = PathBuf::from(&local_app_data).join("notlog");
    if let Err(e) = fs::create_dir_all(&kurulum_klasoru) {
        if let Ok(mut d) = durum.lock() {
            d.hata = Some(format!("Klasör oluşturulamadı: {}", e));
            d.tamamlandi = true;
        }
        ctx.request_repaint();
        return;
    }

    adim_guncelle(0.45, "notlog.exe kopyalanıyor...");
    std::thread::sleep(std::time::Duration::from_millis(250));

    let hedef_exe = kurulum_klasoru.join("notlog.exe");
    if let Err(e) = fs::write(&hedef_exe, UYGULAMA_BYTES) {
        if let Ok(mut d) = durum.lock() {
            d.hata = Some(format!(
                "Dosya yazılamadı (uygulama açıksa kapatıp tekrar deneyin): {}",
                e
            ));
            d.tamamlandi = true;
        }
        ctx.request_repaint();
        return;
    }

    adim_guncelle(0.70, "Masaüstü kısayolu oluşturuluyor...");
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        let masaustu_1 = PathBuf::from(&userprofile).join("Desktop").join("notlog.lnk");
        let masaustu_2 = PathBuf::from(&userprofile)
            .join("OneDrive")
            .join("Desktop")
            .join("notlog.lnk");

        if masaustu_2.parent().map(|p| p.exists()).unwrap_or(false) {
            let _ = kisayol_olustur(&hedef_exe, &masaustu_2);
        }
        if masaustu_1.parent().map(|p| p.exists()).unwrap_or(false) {
            let _ = kisayol_olustur(&hedef_exe, &masaustu_1);
        }
    }

    adim_guncelle(0.90, "Başlat Menüsü kısayolu ekleniyor...");
    if let Ok(appdata) = std::env::var("APPDATA") {
        let baslat_kisayolu = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("notlog.lnk");
        let _ = kisayol_olustur(&hedef_exe, &baslat_kisayolu);
    }

    if let Ok(mut d) = durum.lock() {
        d.ilerleme = 1.0;
        d.mesaj = "notlog başarıyla kuruldu!".to_string();
        d.tamamlandi = true;
        d.hedef_exe = Some(hedef_exe);
    }
    ctx.request_repaint();
}

impl KurulumUygulamasi {
    fn new(ctx: egui::Context) -> Self {
        let durum = Arc::new(Mutex::new(KurulumDurumu {
            ilerleme: 0.05,
            mesaj: "Kurulum başlatılıyor...".to_string(),
            tamamlandi: false,
            hata: None,
            hedef_exe: None,
        }));

        let durum_kopya = Arc::clone(&durum);
        std::thread::spawn(move || {
            kurulumu_yap(durum_kopya, ctx);
        });

        Self { durum }
    }
}

impl eframe::App for KurulumUygulamasi {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let d = self.durum.lock().unwrap().clone();

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(16, 18, 26))
                    .inner_margin(egui::Margin::same(24.0)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("notlog Kurulumu")
                            .size(22.0)
                            .strong()
                            .color(Color32::from_rgb(130, 185, 255)),
                    );
                    ui.label(
                        RichText::new("Sistem Monitörü v2.0")
                            .size(12.0)
                            .color(Color32::from_rgb(130, 135, 155)),
                    );
                    ui.add_space(20.0);
                });

                // İlerleme çubuğu
                let genislik = ui.available_width();
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(genislik, 22.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, Rounding::same(6.0), Color32::from_rgb(32, 36, 48));

                let bar_renk = if d.hata.is_some() {
                    Color32::from_rgb(230, 70, 70)
                } else if d.tamamlandi {
                    Color32::from_rgb(60, 200, 120)
                } else {
                    Color32::from_rgb(60, 150, 240)
                };

                let dolgu_w = rect.width() * d.ilerleme.clamp(0.0, 1.0);
                if dolgu_w > 0.0 {
                    let dolgu_rect =
                        egui::Rect::from_min_size(rect.min, egui::vec2(dolgu_w, rect.height()));
                    painter.rect_filled(dolgu_rect, Rounding::same(6.0), bar_renk);
                }

                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.0}%", d.ilerleme * 100.0),
                    egui::FontId::proportional(11.0),
                    Color32::WHITE,
                );

                ui.add_space(14.0);

                ui.vertical_centered(|ui| {
                    if let Some(ref hata) = d.hata {
                        ui.label(
                            RichText::new(format!("Hata: {}", hata))
                                .size(13.0)
                                .color(Color32::from_rgb(255, 90, 90)),
                        );
                    } else {
                        let renk = if d.tamamlandi {
                            Color32::from_rgb(80, 220, 140)
                        } else {
                            Color32::WHITE
                        };
                        ui.label(RichText::new(&d.mesaj).size(14.0).color(renk));
                    }

                    if d.tamamlandi && d.hata.is_none() {
                        ui.add_space(8.0);
                        if let Some(ref yol) = d.hedef_exe {
                            ui.label(
                                RichText::new(format!("Konum: {}", yol.display()))
                                    .size(11.0)
                                    .color(Color32::from_rgb(120, 125, 145)),
                            );
                        }
                        ui.label(
                            RichText::new("Masaüstü ve Başlat Menüsü kısayolları eklendi.")
                                .size(11.0)
                                .color(Color32::from_rgb(120, 125, 145)),
                        );
                    }
                });

                if d.tamamlandi {
                    ui.add_space(22.0);
                    ui.horizontal(|ui| {
                        ui.add_space((ui.available_width() - 250.0).max(0.0) / 2.0);
                        if d.hata.is_none() {
                            let ac_btn = egui::Button::new(
                                RichText::new("notlog'u Şimdi Aç").size(13.0).color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(40, 130, 220))
                            .min_size(egui::vec2(145.0, 34.0));

                            if ui.add(ac_btn).clicked() {
                                if let Some(ref exe) = d.hedef_exe {
                                    let _ = Command::new(exe).spawn();
                                }
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            ui.add_space(10.0);
                        }

                        let kapat_btn = egui::Button::new(
                            RichText::new("Kapat").size(13.0).color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(50, 55, 70))
                        .min_size(egui::vec2(90.0, 34.0));

                        if ui.add(kapat_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                }
            });
    }
}

fn main() -> eframe::Result {
    let ikon = ikon_olustur();

    let secenekler = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("notlog Kurulum")
            .with_inner_size([440.0, 250.0])
            .with_resizable(false)
            .with_icon(ikon),
        ..Default::default()
    };

    eframe::run_native(
        "notlog Kurulum",
        secenekler,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_rgb(16, 18, 26);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(KurulumUygulamasi::new(cc.egui_ctx.clone())))
        }),
    )
}
