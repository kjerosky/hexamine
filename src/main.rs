mod app;
mod file_accessor;

use std::{env, path::Path, process::ExitCode};

use crate::app::App;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} FILE_PATH", args[0]);
        return ExitCode::FAILURE;
    }

    let program_path = &args[0];
    let program_file_name = Path::new(program_path).file_name().unwrap();
    let program_file_name = program_file_name.to_str().unwrap();

    let file_path = &args[1];
    let path = Path::new(file_path);
    let file_size = path.metadata().unwrap().len();
    if !path.exists() {
        eprintln!("[ERROR] \"{file_path}\" does not exist!");
        return ExitCode::FAILURE;
    } else if !path.is_file() {
        eprintln!("[ERROR] \"{file_path}\" is not a file!");
        return ExitCode::FAILURE;
    } else if file_size == 0 {
        eprintln!("[INFO] \"{file_path}\" is an empty file, so it will not be opened.");
        return ExitCode::SUCCESS;
    }

    match App::start(program_file_name, file_path) {
        Ok(_) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
