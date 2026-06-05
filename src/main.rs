#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod time_utils;

use eframe::egui;
use std::time::{Duration, Instant};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([320.0, 300.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Kapatma Kontrol Paneli",
        options,
        Box::new(|_cc| Box::new(KapatmaUygulamasi::default())),
    )
}

/// Uygulamanın hafızasında tuttuğu bilgiler (State)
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
            bitis_zamani: None,
            kalan_saniye: 0,
        }
    }
}

impl KapatmaUygulamasi {
    /// Zamanlayıcıyı sıfırlar ve durum mesajını günceller.
    fn reset_timer(&mut self, mesaj: &str) {
        self.bitis_zamani = None;
        self.durum_mesaji = mesaj.to_owned();
    }

    /// Zamanlayıcıyı başlatır ve shutdown komutunu tetikler.
    fn start_timer(&mut self, dakika: u32) {
        let saniye = time_utils::minutes_to_seconds(dakika);

        if let Err(e) = commands::schedule_shutdown(saniye) {
            self.durum_mesaji = format!("Shutdown hatası: {}", e);
            return;
        }

        self.bitis_zamani = Some(Instant::now() + time_utils::seconds_to_duration(saniye));
        self.durum_mesaji = format!("PC {} dk içinde kapanacak.", dakika);
    }

    /// Zamanlanmış kapatmayı iptal eder ve zamanlayıcıyı sıfırlar.
    fn cancel_timer(&mut self) {
        let _ = commands::cancel_shutdown();
        self.reset_timer("İşlem iptal edildi.");
    }
}

impl eframe::App for KapatmaUygulamasi {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // --- GERİ SAYIM HESAPLAMA ---
        if let Some(bitis) = self.bitis_zamani {
            let simdi = Instant::now();

            if simdi < bitis {
                self.kalan_saniye = (bitis - simdi).as_secs() as u32;
                ctx.request_repaint_after(Duration::from_millis(500));
            } else {
                self.reset_timer("Süre doldu, kapatılıyor!");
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
                if self.bitis_zamani.is_some() {
                    let formatted = time_utils::format_remaining(self.kalan_saniye);
                    ui.label(
                        egui::RichText::new(format!("KALAN SÜRE: {}", formatted))
                            .color(egui::Color32::RED)
                            .strong()
                            .size(22.0),
                    );
                }

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.add_space(55.0);

                    if ui.button("⏱ Zamanla").clicked() {
                        if let Ok(dak) = self.dakika.parse::<u32>() {
                            self.start_timer(dak);
                        }
                    }

                    if ui.button("❌ İptal Et").clicked() {
                        self.cancel_timer();
                    }
                });

                ui.add_space(20.0);
                ui.separator();
                ui.label(&self.durum_mesaji);
            });
        });
    }
}
