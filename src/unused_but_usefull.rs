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