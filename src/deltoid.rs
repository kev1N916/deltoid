use std::{alloc::System, fs, io, process::exit};

static mut HAD_ERROR: bool = false;

pub fn error(line: i32, message: &str) {
    report(line, "", message);
}

fn report(line: i32, where_: &str, message: &str) {
    eprintln!("[line {}] Error{}: {}", line, where_, message);

    unsafe {
        HAD_ERROR = true;
    }
}
pub struct Deltoid {}

impl Deltoid {
    pub fn main(args: Vec<&str>) -> Result<(), io::Error> {
        if args.len() != 1 {
            println!("Usage script");
            exit(64)
        } else if args.len() == 1 {
            return Self::run_file(args[0]);
        }
        Ok(())
    }

    fn run(contents: &String) {}
    fn run_file(path: &str) -> io::Result<()> {
        let bytes = fs::read(path)?;
        let contents = String::from_utf8_lossy(&bytes);
        Self::run(&contents.to_string());

        unsafe {
            if HAD_ERROR == true {
                exit(65)
            }
        }
        Ok(())
    }
}
