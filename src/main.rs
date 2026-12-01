use std::fs::File;
use eframe::{egui};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source, microphone::OpenError::Play};

struct App {
    file_name: Option<String>,
    player: Option<Player>,
    sink: Option<MixerDeviceSink>,
    total_duration: f32,
    paused: bool,
    volume: f32,
    position: f32,
}

impl App {
    fn new() -> Self {
        Self {
            file_name: None,
            player: None,
            sink: None,
            total_duration: 0.0,
            paused: true,
            volume: 1.0,
            position: 0.0,
        }
    }
    fn open_file(&mut self) {
        let path: Option<std::path::PathBuf> = rfd::FileDialog::new()
            .add_filter("Audio", &["mp3", "wav", "flac", "ogg"])
            .pick_file();

        if let Some(path) = path {
            let file = File::open(&path).unwrap();
            println!("Opened file: {:?}", path.file_name());
            self.file_name = path.file_name().map(|n| n.to_string_lossy().into_owned());
            let decoder = Decoder::try_from(file).unwrap();
            self.total_duration = decoder.total_duration().unwrap_or_default().as_secs_f32();

            let sink = DeviceSinkBuilder::open_default_sink().unwrap();
            let player = Player::connect_new(sink.mixer());
            player.append(decoder);
            player.set_volume(self.volume);
            player.pause();
            self.paused = true;
            self.sink = Some(sink);
            self.player = Some(player);
            
        }
    }
    fn pause_resume(&mut self) {
        if let Some(player) = &mut self.player {
            if self.paused {
                player.play();
            } else {
                player.pause();
            }
            self.paused = !self.paused;
        }
    }

    fn get_position(&mut self) {
        if let Some(player) = &mut self.player {
            self.position = player.get_pos().as_secs_f32();
        }
    }

    fn set_position(&mut self, position: f32) {
        if let Some(player) = &mut self.player {
            match player.try_seek(std::time::Duration::from_secs_f32(position)) {
                Ok(()) => self.position = position,
                Err(e) => eprintln!("Seek failed: {e}"),
            }
        }
    }

    fn set_volume(&mut self, volume: f32) {
        if let Some(player) = &mut self.player {
            player.set_volume(volume);
        }
    }

}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.label("Audio Player");
        if ui.button("Open File").clicked() {
            self.open_file();
        }
        if self.player.is_none() {
            ui.label("Load a file to start");
        } else {
            ui.label(format!("playing: {:?}", self.file_name.as_ref().unwrap()));
            ui.horizontal(|ui| {
                ui.label("Volume");
                let slider = ui.add(egui::Slider::new(&mut self.volume, 0.0..=1.0));
                if slider.drag_stopped() {
                    self.set_volume(self.volume);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Position");
                self.get_position();
                let slider = ui.add(
                    egui::Slider::new(&mut self.position, 0.0..=self.total_duration)
                        .custom_formatter(|v, _| fmt_time(v))
                );
                if slider.drag_stopped() {
                    self.set_position(self.position);
                }
                
            });
            
            let label = if self.paused { "Play" } else { "Pause" };
            if ui.button(label).clicked() {
                self.pause_resume();
            }

            if !self.paused {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(10));
            }
        }
        
    }
}

fn fmt_time(secs: f64) -> String {
    let s = secs as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Demo",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}