use std::error::Error;
use std::{fs, thread};
use std::io::Write;
use std::path::PathBuf;

pub struct Config{
    filetype:String,
    filepath:String,
    action:String,
}

impl Config{
    pub fn build(arg: &[String]) -> Result<Self, &'static str>{

        if arg.len() < 3{
            return Err("unsupported amount of arguments. !\n ex:- cargo new .txt ./ --delete")
        }
        let filetype = arg[1].clone();
        let filepath = arg[2].clone();
        let action = arg[3].clone();
        Ok(Config { filetype, filepath, action })

    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>>{
    if config.action.eq("--delete") || config.action.eq("-d"){
        let _ = thread_share(config);
    }else{
        eprintln!("unsupported action:{}\nhelp:- use -d or --delete", config.action);
    }
    Ok(())
}

fn thread_share(config:Config) -> std::io::Result<()>{
    let files: Vec<PathBuf> = fs::read_dir(&config.filepath)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.path()
                .extension()
                .and_then(|ext| ext.to_str())
                == Some(config.filetype.as_str())
        })
        .map(|entry| entry.path())
        .collect();

    if files.len() == 0{
        eprintln!("no .txt files found");
    }else{

        println!("warning:- you are about to execute a collective files erase action. Are you sure ?");
        print!("\npress y or any other key to cancel: ");
        std::io::stdout().flush().unwrap();
        let mut input = String::new();

        std::io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        if input.trim().to_lowercase() == "y"{
            let mut chunks = files.chunks(files.len().max(4).div_ceil(4));

            let chunk1 = chunks.next().unwrap().to_vec();
            let chunk2 = chunks.next().unwrap().to_vec();
            let chunk3 = chunks.next().unwrap().to_vec();
            let chunk4 = chunks.next().unwrap().to_vec();

            let thread_a = thread::spawn( move ||{
                delete(chunk1);
            });

            let thread_b = thread::spawn( move ||{
                delete(chunk2);
            });

            let thread_c = thread::spawn( move ||{
                delete(chunk3);
            });

            let thread_d = thread::spawn( move ||{
                delete(chunk4);
            });

            thread_a.join().unwrap();
            thread_b.join().unwrap();
            thread_c.join().unwrap();
            thread_d.join().unwrap();
        }else{
            println!("action has been cancelled");
        }
    }



    Ok(())
}

fn delete(files: Vec<PathBuf>){
              let mut chunks = files.chunks(files.len().max(4).div_ceil(4));

              let chunk1 = chunks.next().unwrap().to_vec();
              let chunk2 = chunks.next().unwrap().to_vec();
              let chunk3 = chunks.next().unwrap().to_vec();
              let chunk4 = chunks.next().unwrap().to_vec();

              let thread_a = thread::spawn( move ||{
                  execute(chunk1);
              });

              let thread_b = thread::spawn( move ||{
                  execute(chunk2);
              });

              let thread_c = thread::spawn( move ||{
                  execute(chunk3);
              });

              let thread_d = thread::spawn( move ||{
                  execute(chunk4);
              });

              thread_a.join().unwrap();
              thread_b.join().unwrap();
              thread_c.join().unwrap();
              thread_d.join().unwrap();

}

fn execute(files: Vec<PathBuf>){
    for file in files{
        match fs::remove_file(&file) {
            Ok(_) => println!("Deleted: {:?}", file),
            Err(e) => println!("Failed to delete {:?}: {}", file, e),
        }
    }
}