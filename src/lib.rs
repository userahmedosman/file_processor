use std::error::Error;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use rayon::prelude::*;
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
        let _ = delete(config);
    }else{
        eprintln!("unsupported action:{}\nhelp:- use -d or --delete", config.action);
    }
    Ok(())
}

fn delete(config: Config) -> std::io::Result<()>{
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
          let affected_files = files.len();
          println!("Warning ⚠️:- you are about to execute a collective files erase action. \n
          This will affect {affected_files} files in the provided path. \n
          Are you sure ?");
          print!("\nPress `y` or any other key to cancel: ");
          std::io::stdout().flush()?;
          let mut input = String::new();

          std::io::stdin()
              .read_line(&mut input)
              .expect("Failed to read line");

          if input.trim().to_lowercase() == "y"{
              files.par_iter().for_each(|file| {
                  match fs::remove_file(file) {
                      Ok(_) => println!("Deleted ✅: {:?}", file),
                      Err(e) => println!("Failed ⛔: {:?}: {}", file, e),
                  }
              });
          }else{
              println!("action has been terminated");

          }


      }

    Ok(())
}