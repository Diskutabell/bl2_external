    
     //  let text = fs::read_to_string("/proc/60821/comm").unwrap();
    //  let text = text.trim_end_matches(['\r', '\n']);
    //     if text == "Borderlands2"{

    //         println!("programm is the game");
    //     }else {
    //         println!("programm is not the game");
    //     }
    //     println!("{}", text);
    //    //seek to the address 0x24c77230 and read 4 bytes again (also hardcoded bs)
    //          mem_file.seek(SeekFrom::Start(0x24c77230)).unwrap();
    //         //read the 4 bytes from the memory file
    //         match mem_file.read_exact(&mut buffer) {
    //             Ok(_) => {
    //                 //convert the 4 bytes to a u32 value
    //                 let value = u32::from_le_bytes(buffer);
    //                 println!(
    //                     "Value at address 0x24c77230: {} and buffer: {:?}",
    //                     value, buffer
    //                 );
    //             }
    //             Err(error_name) => {
    //                 println!(
    //                     "Failed to read memory for process ID {}: {}",
    //                     game_process_id, error_name
    //                 );
    //                 continue;
    //             }
    //         };
            
//seek to the address 0x24c77230 and read 4 bytes (hardcoded bs)
            // mem_file.seek(SeekFrom::Start(0x24c77230)).unwrap();
            // let mut buffer: [u8; 4] = [0u8; 4];






        //important 

    // //pointer path Borderlands2+0x2390920 -> 0xe38 -> 0x828 -> 0x474 -> 0x194 -> 0x2a0
    // let mut address: u64 = base_address + 0x2390920;
    // let offset = [0xe38, 0x828, 0x474, 0x194, 0x2a0];
    // address = match find_offset(&mut mem_file, address, &offset) {
    //     Ok(addr) => addr,
    //     Err(error_name) => {
    //         println!(
    //             "Failed to find final address for process ID {}: {}",
    //             game_process_id, error_name
    //         );
    //         return;
    //     }
    // };
    // println!("Final address: 0x{:x}", address);

    // let mut foundvalue = false;
    // print!("current money: ");
    // match read_memory(&mut mem_file, address) {
    //     Ok(value) => {
    //         println!("{}", value);
    //         foundvalue = true;
    //     }
    //     Err(error_name) => println!("Failed to read memory: {}", error_name),
    // }
    // if foundvalue == true {
    //     let mut value_money = String::new();

    //     println!("how much money do you want to have? ");
    //     io::stdin()
    //         .read_line(&mut value_money)
    //         .expect("Failed to read money value");
    //     let money_value = value_money
    //         .trim()
    //         .parse::<u32>()
    //         .expect("Failed to parse money value");
    //     // actually changes the address
    //     write_memory(&mut mem_file, address, money_value).unwrap();
    // }