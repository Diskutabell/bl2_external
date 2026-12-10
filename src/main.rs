use eframe::egui;
use std::{
    fs::{self, File, OpenOptions}, io::{self, Read as _, Seek, SeekFrom, Write as _}, string,
};

#[derive(Default)]
struct MyEguiApp {
    mem_file: Option<File>,
    money_value: string::String,
}
const game_process_name: &str = "Borderlands2";
const base_address: u64 = 0x08048000;
const offset_constants: [u64; 5] = [0xe38, 0x828, 0x474, 0x194, 0x2a0];
fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "bl2_external",
        native_options,
        Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))),
    )
    .unwrap();
}

fn read_memory(mem_file: &mut File, address: u64) -> Result<u32, std::io::Error> {
    mem_file.seek(SeekFrom::Start(address))?;
    let mut buffer = [0u8; 4];
    mem_file.read_exact(&mut buffer)?;
    Ok(u32::from_le_bytes(buffer))
}
fn write_memory(mem_file: &mut File, address: u64, value: u32) -> Result<(), std::io::Error> {
    mem_file.seek(SeekFrom::Start(address))?;
    mem_file.write_all(&value.to_le_bytes())?;
    Ok(())
}

fn find_offset(mem_file: &mut File, address: u64, offsets: &[u64]) -> Result<u64, std::io::Error> {
    let mut address = address;
    for &offset in offsets {
        address = read_memory(mem_file, address)? as u64 + offset;
    }
    Ok(address)
}
fn get_process_id_by_name(process_name: &str) -> Option<u32> {
    let entries = fs::read_dir("/proc").ok()?;
    for entry in entries {
        let proc_entry = entry.ok()?;
        let sub_entry = match fs::read_to_string(proc_entry.path().join("comm")).ok() {
            Some(sub_entry) => sub_entry,
            None => continue,
        };
        let sub_entry = sub_entry.trim_end_matches(['\r', '\n']);
        if sub_entry == process_name {
            let game_process_id = proc_entry.file_name();
            let game_process_id = game_process_id.to_string_lossy();
            return game_process_id.parse::<u32>().ok();
        }
    }
    None
}

fn get_process_mem_file(process_id: u32) -> Option<File> {
    let mem_path = format!("/proc/{}/mem", process_id);
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(mem_path)
        .ok()
}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let game_process_id = match get_process_id_by_name(game_process_name) {
            Some(id) => id,
            None => {
                eprintln!("Failed to find process: {}", game_process_name);
                return Self {
                    mem_file: None,
                    money_value: String::new(),
                };
            }
        };

        let mem_file = match get_process_mem_file(game_process_id) {
            Some(file) => file,
            None => {
                println!(
                    "Failed to open memory file for process ID {}",
                    game_process_id
                );
                return Self {
                    mem_file: None,
                    money_value: String::new(),
                };
            }
        };
        Self {
            mem_file: Some(mem_file),
            money_value: String::new(),
        }
    }
}

//new main method basically
impl eframe::App for MyEguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("titel text");
            match &mut self.mem_file {
                Some(mem_file) => {
                    ui.label(format!(
                        "Memory file opened successfully for process: {}",
                        game_process_name
                    ));
                    //pointer path Borderlands2+0x2390920 -> 0xe38 -> 0x828 -> 0x474 -> 0x194 -> 0x2a0
                    let address: u64 = base_address + 0x2390920;
                    match find_offset(mem_file, address, &offset_constants) {
                        Ok(addr) => match read_memory(mem_file, addr) {
                            Ok(value) => {
                                ui.label(format!("Value at final address: {}", value));
                                ui.text_edit_singleline(&mut self.money_value);
                                if ui.button("set").clicked() {
                                    // actually changes the address
                                    write_memory(mem_file, addr, self.money_value.parse().unwrap());
                                }
                            }
                            Err(_) => {
                                ui.label("Failed to read memory at final address");
                            }
                        },
                        Err(error_name) => {
                            ui.label(format!("Failed to find final address: {}", error_name));
                        }
                    };
                }
                None => {
                    ui.label("Failed to open memory file");
                }
            }
        });
    }
}
