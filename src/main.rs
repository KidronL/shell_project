use std::io::*;
use std::process::*;

fn main() {
    loop {
        print!("> ");
        stdout().flush();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        //Removing whitespace
        let command = input.trim();

        let mut child = Command::new(command)
            .spawn()
            .unwrap();

        child.wait();
        }
}
