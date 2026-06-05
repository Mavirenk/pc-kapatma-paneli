#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui; // Arayüz kütüphanesi
use std::process::Command; // Windows sistem komutlarını (shutdown) tetiklemek için
use std::time::{Instant, Duration}; // Zamanı ölçmek (Instant) ve süreleri (Duration) belirtmek için

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([320.0, 300.0]) // Sayaca yer açmak için pencereyi biraz büyüttük
            .with_resizable(false),
        ..Default::default()
    };
    
    eframe::run_native(
        "Kapatma Kontrol Paneli",
        options,
        Box::new(|_cc| Box::new(KapatmaUygulamasi::default())),
    )
}

const MIN_DAKIKA: u32 = 1;
const MAX_DAKIKA: u32 = 1440; // 24 saat

struct KapatmaUygulamasi {
    dakika: String,
    durum_mesaji: String,
    bitis_zamani: Option<Instant>,
    kalan_saniye: u32,
}

impl Default for KapatmaUygulamasi {
    fn default() -> Self {
        Self {
            dakika: "30".to_owned(),
            durum_mesaji: "Sistem Hazır".to_owned(),
            bitis_zamani: None, // Başlangıçta zamanlayıcı boş
            kalan_saniye: 0,
        }
    }
}

impl eframe::App for KapatmaUygulamasi {
    // update fonksiyonu saniyede birçok kez çalışır, ekranı sürekli tazelememizi sağlar
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        
        // --- GERİ SAYIM HESAPLAMA ---
        // Eğer bitis_zamani'na bir değer atanmışsa (Zamanla'ya basılmışsa) burası çalışır
        if let Some(bitis) = self.bitis_zamani {
            let simdi = Instant::now(); // Şu anki zamanı al
            
            if simdi < bitis {
                // Hedef zamana henüz gelinmediyse, aradaki farkı saniye olarak bul
                self.kalan_saniye = (bitis - simdi).as_secs() as u32;
                
                // ÖNEMLİ: egui'ye "durma, ekranı 500ms sonra tekrar çiz" diyoruz.
                // Bu satır olmazsa sayaç ekranda akmaz, sadece butona basınca güncellenir.
                ctx.request_repaint_after(Duration::from_millis(500));
            } else {
                // Süre bittiğinde zamanlayıcıyı kapat
                self.bitis_zamani = None;
                self.durum_mesaji = "Süre doldu, kapatılıyor!".to_owned();
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading("🚀 Kapatma Paneli");
                ui.add_space(15.0);
                
                ui.label("Kaç dakika sonra kapansın?");
                ui.text_edit_singleline(&mut self.dakika);

                ui.add_space(15.0);

                // --- CANLI SAYAÇ GÖRÜNÜMÜ ---
                // bitis_zamani doluysa, yani geri sayım varsa bu görsel bloğu çiz
                if self.bitis_zamani.is_some() {
                    let dk = self.kalan_saniye / 60;
                    let sn = self.kalan_saniye % 60;
                    
                    // RichText kullanarak yazıyı kırmızı, kalın ve büyük yapıyoruz
                    ui.label(
                        egui::RichText::new(format!("KALAN SÜRE: {:02}:{:02}", dk, sn))
                            .color(egui::Color32::RED) // Kırmızı renk
                            .strong()                 // Kalın yazı
                            .size(22.0)               // Yazı boyutu
                    );
                }

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.add_space(55.0); // Butonları ortalamak için boşluk
                    
                    if ui.button("⏱ Zamanla").clicked() {
                        match self.dakika.trim().parse::<u32>() {
                            Ok(dak) if (MIN_DAKIKA..=MAX_DAKIKA).contains(&dak) => {
                                let saniye = dak.saturating_mul(60);

                                match Command::new("shutdown")
                                    .args(["-s", "-t", &saniye.to_string()])
                                    .spawn()
                                {
                                    Ok(_) => {
                                        self.bitis_zamani = Some(
                                            Instant::now() + Duration::from_secs(u64::from(saniye)),
                                        );
                                        self.durum_mesaji =
                                            format!("PC {} dk içinde kapanacak.", dak);
                                    }
                                    Err(e) => {
                                        self.durum_mesaji =
                                            format!("Kapatma komutu başarısız: {}", e);
                                    }
                                }
                            }
                            Ok(_) => {
                                self.durum_mesaji = format!(
                                    "Lütfen {}-{} arası bir değer girin.",
                                    MIN_DAKIKA, MAX_DAKIKA
                                );
                            }
                            Err(_) => {
                                self.durum_mesaji =
                                    "Geçersiz sayı. Lütfen rakam girin.".to_owned();
                            }
                        }
                    }

                    if ui.button("❌ İptal Et").clicked() {
                        match Command::new("shutdown").arg("-a").spawn() {
                            Ok(_) => {
                                self.bitis_zamani = None;
                                self.durum_mesaji = "İşlem iptal edildi.".to_owned();
                            }
                            Err(e) => {
                                self.bitis_zamani = None;
                                self.durum_mesaji =
                                    format!("İptal komutu başarısız: {}", e);
                            }
                        }
                    }
                });

                ui.add_space(20.0);
                ui.separator();
                ui.label(&self.durum_mesaji);
            });
        });
    }
}