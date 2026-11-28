//! Regenerate bundled presets against the current default target image.
//! Usage: cargo run --release --bin gen_presets

use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;
use std::sync::Arc;

use jokowify::app::calculate::{self, ProgressMsg};
use jokowify::app::calculate::util::{Algorithm, GenerationSettings};
use jokowify::app::preset::{Preset, UnprocessedPreset};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new("presets");
    let mut names: Vec<String> = std::fs::read_dir(root)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();

    for name in names {
        let dir = root.join(&name);
        let src_path = dir.join("source.png");
        if !src_path.exists() {
            continue;
        }
        let img = image::open(&src_path)?.to_rgb8();
        let (w, h) = img.dimensions();
        println!("generating preset '{}' ({}x{})...", name, w, h);
        let unprocessed = UnprocessedPreset {
            name: name.clone(),
            width: w,
            height: h,
            source_img: img.into_raw(),
        };

        let mut settings = GenerationSettings::default(uuid::Uuid::new_v4(), name.clone());
        settings.algorithm = Algorithm::Genetic;
        settings.sidelen = 128;
        settings.proximity_importance = 13;

        let (tx, rx) = std::sync::mpsc::sync_channel::<ProgressMsg>(4096);
        let cancel = Arc::new(AtomicBool::new(false));
        let worker = std::thread::spawn(move || {
            let mut tx = tx;
            calculate::process(unprocessed, settings, &mut tx, cancel).map_err(|e| e.to_string())
        });

        let mut done: Option<Preset> = None;
        let mut last_progress = 0.0f32;
        for msg in rx {
            match msg {
                ProgressMsg::Progress(p) => {
                    if p - last_progress > 0.1 {
                        println!("  {:.0}%", p * 100.0);
                        last_progress = p;
                    }
                }
                ProgressMsg::Done(preset) => done = Some(preset),
                ProgressMsg::Error(e) => {
                    eprintln!("  error: {}", e);
                    return Err(e.into());
                }
                ProgressMsg::Cancelled => {
                    return Err("cancelled".into());
                }
                _ => {}
            }
        }
        match worker.join() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e.into()),
            Err(_) => return Err("worker panicked".into()),
        }

        let preset = done.ok_or("no preset produced")?;
        let body = preset
            .assignments
            .iter()
            .map(|a| a.to_string())
            .collect::<Vec<_>>()
            .join(",");
        std::fs::write(dir.join("assignments.json"), format!("[{}]", body))?;
        println!("  wrote {}/assignments.json", name);
    }
    Ok(())
}
