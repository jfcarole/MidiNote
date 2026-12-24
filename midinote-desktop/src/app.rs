use std::path::PathBuf;

use audio2midi::score::{diatonic_position, events_in_units, measure_count, total_units, MEASURE_UNITS};
use audio2midi::Note;
use eframe::egui;

const MEASURES_PER_SYSTEM: usize = 4;
const STAFF_LINES: usize = 5;
const LINE_SPACING: f32 = 10.0;
const STEP: f32 = LINE_SPACING / 2.0;
const TREBLE_TOP_DIATONIC: f32 = 38.0;
const STEM_LEN: f32 = 36.0;

pub struct App {
    audio_path: Option<PathBuf>,
    notes: Option<Vec<Note>>,
    status: String,
    transcribing: bool,
    export_msg: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            audio_path: None,
            notes: None,
            status: "Aucun fichier chargé".to_string(),
            transcribing: false,
            export_msg: None,
        }
    }
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn pick_audio(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Fichiers audio", &["wav", "mp3"])
            .pick_file()
        {
            self.audio_path = Some(path.clone());
            self.notes = None;
            self.status = format!("Fichier : {}", path.display());
            self.export_msg = None;
            self.transcribe();
        }
    }

    fn transcribe(&mut self) {
        let Some(path) = self.audio_path.as_ref() else { return };
        self.transcribing = true;
        self.status = "Transcription en cours...".to_string();
        match audio2midi::transcribe_file(path) {
            Ok(notes) => {
                self.notes = Some(notes.clone());
                let n = notes.len();
                self.status = format!("{n} note(s) détectée(s)");
                self.transcribing = false;
            }
            Err(e) => {
                self.status = format!("Erreur de transcription : {e}");
                self.transcribing = false;
            }
        }
    }

    fn render_partition(&self, ui: &mut egui::Ui) {
        let notes = match &self.notes {
            Some(n) if !n.is_empty() => n,
            _ => {
                ui.centered_and_justified(|ui| {
                    ui.label("Aucune partition à afficher");
                });
                return;
            }
        };
        let events = events_in_units(notes);
        let measures = measure_count(total_units(&events)) as usize;
        let available_rect = ui.available_rect_before_wrap();
        let margin = 44.0;
        let content_w = available_rect.width() - 2.0 * margin;
        if content_w <= 0.0 {
            return;
        }
        let measure_w = content_w / MEASURES_PER_SYSTEM as f32;
        let systems_needed = (measures + MEASURES_PER_SYSTEM - 1) / MEASURES_PER_SYSTEM;
        let system_h = 96.0;
        let total_h = systems_needed as f32 * system_h + 20.0;

        egui::ScrollArea::vertical()
            .id_salt("partition_scroll")
            .max_height(available_rect.height())
            .show(ui, |ui| {
                let (rect, _response) = ui.allocate_exact_size(
                    egui::Vec2::new(available_rect.width(), total_h),
                    egui::Sense::hover(),
                );
                let painter = ui.painter();

                painter.text(
                    rect.left_top() + egui::vec2(margin, 16.0),
                    egui::Align2::LEFT_TOP,
                    "MidiNote - Partition",
                    egui::FontId::proportional(22.0),
                    egui::Color32::from_hex("#111111").unwrap(),
                );

                for s in 0..systems_needed as usize {
                    let sys_top = rect.top() + 44.0 + (s as f32) * system_h;
                    let staff_top = sys_top + 24.0;
                    let bottom = staff_top + (STAFF_LINES - 1) as f32 * LINE_SPACING;

                    for i in 0..STAFF_LINES {
                        let y = staff_top + i as f32 * LINE_SPACING;
                        painter.line_segment(
                            [
                                egui::pos2(rect.left() + margin, y),
                                egui::pos2(rect.right() - margin, y),
                            ],
                            egui::Stroke::new(0.8, egui::Color32::from_gray(80)),
                        );
                    }
                    painter.text(
                        egui::pos2(rect.left() + 10.0, staff_top + 18.0),
                        egui::Align2::LEFT_TOP,
                        "Sol",
                        egui::FontId::proportional(24.0),
                        egui::Color32::BLACK,
                    );
                    painter.text(
                        egui::pos2(rect.left() + 46.0, staff_top + 6.0),
                        egui::Align2::LEFT_TOP,
                        "4/4",
                        egui::FontId::proportional(16.0),
                        egui::Color32::from_gray(100),
                    );

                    let base_local = s * MEASURES_PER_SYSTEM;
                    let in_system = (measures - base_local).min(MEASURES_PER_SYSTEM);
                    for c in 0..=in_system {
                        let x = rect.left() + margin + c as f32 * measure_w;
                        painter.line_segment(
                            [
                                egui::pos2(x, staff_top),
                                egui::pos2(x, bottom),
                            ],
                            egui::Stroke::new(1.4, egui::Color32::from_gray(80)),
                        );
                    }
                    for &(su, _eu, midi) in &events {
                        let local = (su / MEASURE_UNITS as i64) as usize;
                        if local < base_local || local >= base_local + in_system {
                            continue;
                        }
                        let col = local - base_local;
                        let offset = (su % MEASURE_UNITS as i64) as f32;
                        let x = rect.left() + margin + col as f32 * measure_w
                            + offset / MEASURE_UNITS as f32 * measure_w;
                        let d = diatonic_position(midi) as f32;
                        let y = staff_top + (TREBLE_TOP_DIATONIC - d) * STEP;
                        let stem_down = d > 34.0;
                        painter.line_segment(
                            [
                                egui::pos2(x, y - if stem_down { 4.0 } else { -4.0 }),
                                egui::pos2(
                                    x,
                                    if stem_down {
                                        y - STEM_LEN
                                    } else {
                                        y + STEM_LEN
                                    },
                                ),
                            ],
                            egui::Stroke::new(1.6, egui::Color32::BLACK),
                        );
                        painter.circle_filled(
                            egui::pos2(x, y),
                            6.0,
                            egui::Color32::BLACK,
                        );
                    }
                }
            });
    }

    fn export_midi(&mut self) {
        self.export_generic("midi", ".mid", |notes, path| {
            audio2midi::midi::write_midi(notes, path, 0)
        });
    }

    fn export_xml(&mut self) {
        self.export_generic("xml", ".xml", |notes, path| {
            audio2midi::midi::write_musicxml(notes, path, 0)
        });
    }

    fn export_pdf(&mut self) {
        self.export_generic("pdf", ".pdf", |notes, path| {
            crate::pdf::write_pdf(notes, path)
        });
    }

    fn export_generic<F>(&mut self, kind: &str, ext: &str, write: F)
    where
        F: FnOnce(&[Note], &std::path::Path) -> anyhow::Result<()>,
    {
        let notes = match &self.notes {
            Some(n) => n,
            None => return,
        };
        let base = self
            .audio_path
            .as_ref()
            .and_then(|p| p.file_stem().and_then(|s| s.to_str()))
            .unwrap_or("transcription");
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{base}{ext}"))
            .add_filter(kind.to_uppercase(), &[ext.trim_start_matches('.')])
            .save_file()
        {
            match write(notes, &path) {
                Ok(()) => self.export_msg = Some(format!("Enregistré : {}", path.display())),
                Err(e) => self.export_msg = Some(format!("Erreur export {kind} : {e}")),
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("MidiNote").strong());
                ui.label("Transcription audio → partition");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Quitter").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
            ui.separator();
        });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                if self.transcribing {
                    ui.spinner();
                    ui.label(&self.status);
                } else {
                    let btn = egui::Button::new(egui::RichText::new("Importer un fichier audio").strong())
                        .min_size(egui::Vec2::new(220.0, 40.0));
                    if ui.add(btn).clicked() {
                        self.pick_audio();
                    }
                }
                ui.add_space(12.0);
                ui.label(&self.status);
                if let Some(path) = &self.audio_path {
                    ui.label(
                        egui::RichText::new(path.file_name().unwrap_or_default().to_string_lossy())
                            .small()
                            .weak(),
                    );
                }
                if let Some(msg) = &self.export_msg {
                    ui.colored_label(egui::Color32::from_hex("#00aa00").unwrap(), msg);
                }
                ui.add_space(16.0);

                if self.notes.is_some() {
                    ui.separator();
                    ui.label("Partition");
                    ui.add_space(4.0);
                    self.render_partition(ui);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Exporter .mid").clicked() {
                            self.export_midi();
                        }
                        if ui.button("Exporter .xml").clicked() {
                            self.export_xml();
                        }
                        if ui.button("Exporter .pdf").clicked() {
                            self.export_pdf();
                        }
                    });
                }
            });
        });
    }
}
