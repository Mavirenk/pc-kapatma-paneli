#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::process::Command;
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
    /// Parses the `dakika` field and returns the value as u32 if valid.
    fn parse_dakika(&self) -> Option<u32> {
        self.dakika.parse::<u32>().ok()
    }

    /// Returns true if a countdown timer is currently active.
    fn is_timer_active(&self) -> bool {
        self.bitis_zamani.is_some()
    }

    /// Starts the shutdown timer for the given number of minutes.
    /// Sets `bitis_zamani` and updates `durum_mesaji`.
    fn start_timer(&mut self, dakika: u32) {
        let saniye = dakika * 60;
        self.bitis_zamani = Some(Instant::now() + Duration::from_secs(saniye as u64));
        self.durum_mesaji = format!("PC {} dk içinde kapanacak.", dakika);
    }

    /// Cancels the active timer and resets the countdown state.
    fn cancel_timer(&mut self) {
        self.bitis_zamani = None;
        self.kalan_saniye = 0;
        self.durum_mesaji = "İşlem iptal edildi.".to_owned();
    }

    /// Updates the countdown. Returns true if the timer is still running,
    /// false if it has expired (or was not set).
    fn update_countdown(&mut self) -> bool {
        if let Some(bitis) = self.bitis_zamani {
            let simdi = Instant::now();
            if simdi < bitis {
                self.kalan_saniye = (bitis - simdi).as_secs() as u32;
                true
            } else {
                self.bitis_zamani = None;
                self.kalan_saniye = 0;
                self.durum_mesaji = "Süre doldu, kapatılıyor!".to_owned();
                false
            }
        } else {
            false
        }
    }

    /// Formats `kalan_saniye` as "MM:SS".
    fn format_remaining(&self) -> String {
        let dk = self.kalan_saniye / 60;
        let sn = self.kalan_saniye % 60;
        format!("{:02}:{:02}", dk, sn)
    }
}

impl eframe::App for KapatmaUygulamasi {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.is_timer_active() && self.update_countdown() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading("🚀 Kapatma Paneli");
                ui.add_space(15.0);

                ui.label("Kaç dakika sonra kapansın?");
                ui.text_edit_singleline(&mut self.dakika);

                ui.add_space(15.0);

                if self.is_timer_active() {
                    ui.label(
                        egui::RichText::new(format!(
                            "KALAN SÜRE: {}",
                            self.format_remaining()
                        ))
                        .color(egui::Color32::RED)
                        .strong()
                        .size(22.0),
                    );
                }

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.add_space(55.0);

                    if ui.button("⏱ Zamanla").clicked() {
                        if let Some(dak) = self.parse_dakika() {
                            let saniye = dak * 60;
                            Command::new("shutdown")
                                .args(["-s", "-t", &saniye.to_string()])
                                .spawn()
                                .ok();

                            self.start_timer(dak);
                        }
                    }

                    if ui.button("❌ İptal Et").clicked() {
                        Command::new("shutdown").arg("-a").spawn().ok();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let app = KapatmaUygulamasi::default();
        assert_eq!(app.dakika, "30");
        assert_eq!(app.durum_mesaji, "Sistem Hazır");
        assert!(app.bitis_zamani.is_none());
        assert_eq!(app.kalan_saniye, 0);
    }

    #[test]
    fn test_parse_dakika_valid() {
        let app = KapatmaUygulamasi {
            dakika: "45".to_owned(),
            ..Default::default()
        };
        assert_eq!(app.parse_dakika(), Some(45));
    }

    #[test]
    fn test_parse_dakika_zero() {
        let app = KapatmaUygulamasi {
            dakika: "0".to_owned(),
            ..Default::default()
        };
        assert_eq!(app.parse_dakika(), Some(0));
    }

    #[test]
    fn test_parse_dakika_invalid_text() {
        let app = KapatmaUygulamasi {
            dakika: "abc".to_owned(),
            ..Default::default()
        };
        assert_eq!(app.parse_dakika(), None);
    }

    #[test]
    fn test_parse_dakika_negative() {
        let app = KapatmaUygulamasi {
            dakika: "-5".to_owned(),
            ..Default::default()
        };
        assert_eq!(app.parse_dakika(), None);
    }

    #[test]
    fn test_parse_dakika_empty() {
        let app = KapatmaUygulamasi {
            dakika: "".to_owned(),
            ..Default::default()
        };
        assert_eq!(app.parse_dakika(), None);
    }

    #[test]
    fn test_parse_dakika_float() {
        let app = KapatmaUygulamasi {
            dakika: "3.5".to_owned(),
            ..Default::default()
        };
        assert_eq!(app.parse_dakika(), None);
    }

    #[test]
    fn test_is_timer_active_when_inactive() {
        let app = KapatmaUygulamasi::default();
        assert!(!app.is_timer_active());
    }

    #[test]
    fn test_is_timer_active_when_active() {
        let mut app = KapatmaUygulamasi::default();
        app.bitis_zamani = Some(Instant::now() + Duration::from_secs(60));
        assert!(app.is_timer_active());
    }

    #[test]
    fn test_start_timer() {
        let mut app = KapatmaUygulamasi::default();
        app.start_timer(10);
        assert!(app.bitis_zamani.is_some());
        assert_eq!(app.durum_mesaji, "PC 10 dk içinde kapanacak.");
    }

    #[test]
    fn test_start_timer_sets_future_time() {
        let mut app = KapatmaUygulamasi::default();
        let before = Instant::now();
        app.start_timer(5);
        let after = Instant::now();

        let bitis = app.bitis_zamani.unwrap();
        // bitis should be ~5 minutes from now
        assert!(bitis > before + Duration::from_secs(299));
        assert!(bitis < after + Duration::from_secs(301));
    }

    #[test]
    fn test_cancel_timer() {
        let mut app = KapatmaUygulamasi::default();
        app.start_timer(10);
        assert!(app.is_timer_active());

        app.cancel_timer();
        assert!(!app.is_timer_active());
        assert_eq!(app.kalan_saniye, 0);
        assert_eq!(app.durum_mesaji, "İşlem iptal edildi.");
    }

    #[test]
    fn test_cancel_timer_when_already_inactive() {
        let mut app = KapatmaUygulamasi::default();
        app.cancel_timer();
        assert!(!app.is_timer_active());
        assert_eq!(app.durum_mesaji, "İşlem iptal edildi.");
    }

    #[test]
    fn test_update_countdown_active_timer() {
        let mut app = KapatmaUygulamasi::default();
        app.bitis_zamani = Some(Instant::now() + Duration::from_secs(120));

        let still_running = app.update_countdown();
        assert!(still_running);
        assert!(app.kalan_saniye > 0);
        assert!(app.kalan_saniye <= 120);
        assert!(app.is_timer_active());
    }

    #[test]
    fn test_update_countdown_expired_timer() {
        let mut app = KapatmaUygulamasi::default();
        // Set bitis_zamani to the past
        app.bitis_zamani = Some(Instant::now() - Duration::from_secs(1));

        let still_running = app.update_countdown();
        assert!(!still_running);
        assert_eq!(app.kalan_saniye, 0);
        assert!(!app.is_timer_active());
        assert_eq!(app.durum_mesaji, "Süre doldu, kapatılıyor!");
    }

    #[test]
    fn test_update_countdown_no_timer() {
        let mut app = KapatmaUygulamasi::default();
        let still_running = app.update_countdown();
        assert!(!still_running);
    }

    #[test]
    fn test_format_remaining_zero() {
        let app = KapatmaUygulamasi {
            kalan_saniye: 0,
            ..Default::default()
        };
        assert_eq!(app.format_remaining(), "00:00");
    }

    #[test]
    fn test_format_remaining_seconds_only() {
        let app = KapatmaUygulamasi {
            kalan_saniye: 45,
            ..Default::default()
        };
        assert_eq!(app.format_remaining(), "00:45");
    }

    #[test]
    fn test_format_remaining_minutes_and_seconds() {
        let app = KapatmaUygulamasi {
            kalan_saniye: 125,
            ..Default::default()
        };
        assert_eq!(app.format_remaining(), "02:05");
    }

    #[test]
    fn test_format_remaining_exact_minutes() {
        let app = KapatmaUygulamasi {
            kalan_saniye: 300,
            ..Default::default()
        };
        assert_eq!(app.format_remaining(), "05:00");
    }

    #[test]
    fn test_format_remaining_large_value() {
        let app = KapatmaUygulamasi {
            kalan_saniye: 3661,
            ..Default::default()
        };
        // 3661 seconds = 61 minutes 1 second
        assert_eq!(app.format_remaining(), "61:01");
    }

    #[test]
    fn test_full_lifecycle_start_countdown_cancel() {
        let mut app = KapatmaUygulamasi::default();

        // Initial state
        assert!(!app.is_timer_active());
        assert_eq!(app.durum_mesaji, "Sistem Hazır");

        // Start timer for 2 minutes
        app.start_timer(2);
        assert!(app.is_timer_active());
        assert_eq!(app.durum_mesaji, "PC 2 dk içinde kapanacak.");

        // Update countdown (should still be running)
        let running = app.update_countdown();
        assert!(running);
        assert!(app.kalan_saniye > 0);

        // Cancel
        app.cancel_timer();
        assert!(!app.is_timer_active());
        assert_eq!(app.kalan_saniye, 0);
        assert_eq!(app.durum_mesaji, "İşlem iptal edildi.");
    }

    #[test]
    fn test_full_lifecycle_start_until_expiry() {
        let mut app = KapatmaUygulamasi::default();

        // Set timer to expire immediately (past time)
        app.bitis_zamani = Some(Instant::now() - Duration::from_secs(1));
        app.durum_mesaji = "PC 0 dk içinde kapanacak.".to_owned();

        let running = app.update_countdown();
        assert!(!running);
        assert_eq!(app.durum_mesaji, "Süre doldu, kapatılıyor!");
        assert!(!app.is_timer_active());
    }

    #[test]
    fn test_restart_timer_after_cancel() {
        let mut app = KapatmaUygulamasi::default();

        app.start_timer(5);
        assert!(app.is_timer_active());

        app.cancel_timer();
        assert!(!app.is_timer_active());

        // Restart with different value
        app.start_timer(15);
        assert!(app.is_timer_active());
        assert_eq!(app.durum_mesaji, "PC 15 dk içinde kapanacak.");
    }
}