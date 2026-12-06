use std::env;
use std::io::*;
use std::process::*;
use std::path::*;

fn main() {
    loop {
        print!("> ");
        stdout().flush();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        //Removing whitespace
        let mut parts = input.trim().split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        //Creating the cd command
        match command {
            "cd" => {
                let blank_dir = args.peekable().peek().map_or("/", |x| *x);
                let root = Path::new(blank_dir);
                if let Err(e) = env::set_current_dir(&root) {
                    eprintln!("{}", e);
                }
            },
            "exit" => return,
            command => {
                let mut child = Command::new(command)
                    .args(args)
                    .spawn();

            match child {
                Ok(mut child) => { child.wait(); },
                Err(e) => eprintln!("{}", e),
            };

            }
        }
        
        //Storing a command new in a variable for easier targeting

        }
}
