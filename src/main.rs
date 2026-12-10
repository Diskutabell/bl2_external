use std::{
    fs::{self, File, OpenOptions}, io::{self, Read as _, Seek, SeekFrom, Write as _},
};

fn main() {
    //  let text = fs::read_to_string("/proc/60821/comm").unwrap();
    //  let text = text.trim_end_matches(['\r', '\n']);
    //     if text == "Borderlands2"{

    //         println!("programm is the game");
    //     }else {
    //         println!("programm is not the game");
    //     }
    //     println!("{}", text);

    let entries = fs::read_dir("/proc").unwrap();
    let mut game_found = false;
    for entry in entries {
        let proc_entry = entry.unwrap();
        let sub_entry = fs::read_to_string(proc_entry.path().join("comm"));

        let sub_entry = match sub_entry {
            Ok(sub_entry) => sub_entry,
            Err(_) => continue,
        };
        //trim the string to remove any trailing newline characters
        let sub_entry = sub_entry.trim_end_matches(['\r', '\n']);
        //check if the process name is "Borderlands2"
        if sub_entry == "Borderlands2" {
            let game_process_id = proc_entry.file_name();
            let game_process_id = game_process_id.to_string_lossy();
            println!("game is running with process ID {}", game_process_id);
            //set the game_found flag to true
            game_found = true;

            //open the stupid file with write permissions too
            let mem_file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(proc_entry.path().join("mem"));

            //checks if its working correctly
            let mut mem_file = match mem_file {
                Ok(mem_file) => mem_file,
                Err(error_name) => {
                    println!(
                        "Failed to open memory file for process ID {}: {}",
                        game_process_id, error_name
                    );
                    continue;
                }
            };


            //seek to the address 0x24c77230 and read 4 bytes (hardcoded bs)
            // mem_file.seek(SeekFrom::Start(0x24c77230)).unwrap();
            // let mut buffer: [u8; 4] = [0u8; 4];
            
            


            //pointer path Borderlands2+0x2390920 -> 0xe38 -> 0x828 -> 0x474 -> 0x194 -> 0x2a0
            let mut address: u64 = 0x08048000 + 0x2390920;
            for offset in [0xe38, 0x828, 0x474, 0x194, 0x2a0] {
                address = read_memory(&mut mem_file, address).unwrap() as u64 + offset;
                println!("Address after offset 0x{:x}: 0x{:x}", offset, address);
            }
           println!("Final address: 0x{:x}", address);
           print!("Value at final address: ");
           match read_memory(&mut mem_file, address) {
                Ok(value) => println!("{}", value),
                Err(error_name) => println!("Failed to read memory: {}", error_name),
            }


             let mut value_money = String::new();


            println!("how much money do you want to have? ");
            io::stdin()
            .read_line(&mut value_money)
            .expect("Failed to read money value");
            let money_value = value_money.trim().parse::<u32>().expect("Failed to parse money value");
            mem_file.seek(SeekFrom::Start(address)).unwrap();
            mem_file.write_all(&money_value.to_le_bytes()).unwrap();
            
            // //seek to the address 0x24c77230 and read 4 bytes again
            //  mem_file.seek(SeekFrom::Start(0x24c77230)).unwrap();
            // //read the 4 bytes from the memory file
            // match mem_file.read_exact(&mut buffer) {
            //     Ok(_) => {
            //         //convert the 4 bytes to a u32 value
            //         let value = u32::from_le_bytes(buffer);
            //         println!(
            //             "Value at address 0x24c77230: {} and buffer: {:?}",
            //             value, buffer
            //         );
            //     }
            //     Err(error_name) => {
            //         println!(
            //             "Failed to read memory for process ID {}: {}",
            //             game_process_id, error_name
            //         );
            //         continue;
            //     }
            // };
            

            println!(
                "Successfully opened memory file for process ID {}",
                game_process_id
            );
            break;
        }
    }
    if !game_found {
        println!("game is not running");
    }
}

fn read_memory(mem_file: &mut File, address: u64) -> Result<u32, std::io::Error> {
    mem_file.seek(SeekFrom::Start(address))?;
    let mut buffer = [0u8; 4];
    mem_file.read_exact(&mut buffer)?;
    Ok(u32::from_le_bytes(buffer))
}