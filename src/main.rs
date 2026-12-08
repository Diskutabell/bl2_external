use std::fs;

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
   
    
    let sub_entry = match sub_entry{
    Ok(sub_entry) => sub_entry,
    Err(_) => continue,
   };
   
    let sub_entry = sub_entry.trim_end_matches(['\r', '\n']);
    if sub_entry == "Borderlands2" {
        let game_process_id = proc_entry.file_name();
        let game_process_id = game_process_id.to_string_lossy();
           println!("game is running with process ID {}" , game_process_id);
        game_found = true;
        break;
    }
    
}
if !game_found {
    println!("game is not running");
}

}
