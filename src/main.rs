use std::{fs};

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

for entry in entries {


   let sub_entry = fs::read_to_string(entry.unwrap().path().join("comm"));
   
    
    let sub_entry = match sub_entry{
    Ok(sub_entry) => sub_entry,
    Err(_) => continue,
   };
   
    let sub_entry = sub_entry.trim_end_matches(['\r', '\n']);
    if sub_entry == "Borderlands2" {
    //    let game_process_id = sub_entry;
           println!("programm is the game");
        break;
    }
    
}

}
