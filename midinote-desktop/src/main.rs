mod app;
mod pdf;

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() >= 3 && args[1] == "--check" {
        match pdf::check_structure(&std::fs::read(&args[2]).unwrap_or_default()) {
            Ok(n) => println!("PDF valide: {n} page(s)"),
            Err(e) => {
                println!("PDF INVALIDE: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    if args.len() >= 4 && args[1] == "--export" {
        let input = Path::new(&args[2]);
        let outdir = Path::new(&args[3]);
        if let Err(e) = std::fs::create_dir_all(outdir) {
            eprintln!("Erreur création dossier: {e}");
            std::process::exit(1);
        }
        match audio2midi::transcribe_file(input) {
            Ok(notes) => {
                let base = input
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("transcription");
                let midi = outdir.join(format!("{base}.mid"));
                let xml = outdir.join(format!("{base}.xml"));
                let pdf = outdir.join(format!("{base}.pdf"));
                let r1 = audio2midi::midi::write_midi(&notes, &midi, 0);
                let r2 = audio2midi::midi::write_musicxml(&notes, &xml, 0);
                let r3 = pdf::write_pdf(&notes, &pdf);
                match (r1, r2, r3) {
                    (Ok(()), Ok(()), Ok(())) => println!(
                        "OK: {} notes -> {} , {} , {}",
                        notes.len(),
                        midi.display(),
                        xml.display(),
                        pdf.display()
                    ),
                    (r1, r2, r3) => {
                        if let Err(e) = r1 { eprintln!("midi: {e}"); }
                        if let Err(e) = r2 { eprintln!("xml: {e}"); }
                        if let Err(e) = r3 { eprintln!("pdf: {e}"); }
                        std::process::exit(1);
                    }
                }
            }
            Err(e) => {
                eprintln!("Erreur de transcription: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    run_gui();
}

fn run_gui() {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "MidiNote - Transcription audio",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
    .ok();
}
