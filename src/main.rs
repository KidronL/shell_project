use std::env;
use std::io::{ stdin, stdout, Write };
use std::process::*;
use std::path::*;

fn main() {
    loop {
        print!("> ");
        stdout().flush();
        // Calling flush to display print statement with no newline to push it from the buffer,
        // otherwise the prompt would stay hidden while read_line blocks

        let mut input = String::new(); //input must be mutable since it will be borrowed later for read_line to store the data given by the user
        stdin().read_line(&mut input).unwrap();

        let mut commands = input.trim().split(" | ").peekable(); 
        // A pipe must be able to be peekable without consumption to determine following behaviors in the terminal
        let mut previous_command = None;


       while let Some(command) = commands.next() { 

        let mut parts = input.trim().split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        //Pattern matching the command and executing the named commands if they match the pattern with anonymous functions
        match command {
            "cd" => {
                let blank_dir = args.peekable().peek()
                    .map_or("/", |x| *x);
                let root = Path::new(blank_dir);
                if let Err(e) = env::set_current_dir(&root) {
                    eprintln!("{}", e);
                }

                previous_command = None;
            },
            "exit" => return,
            command => {

                let stdin = previous_command
                    .map_or(Stdio::inherit(),
                    |output: Child| Stdio::from(output.stdout.unwrap())
                    );

                let stdout = if commands.peek().is_some() {
                    Stdio::piped()
                } else {
                    Stdio::inherit()
                };

                let mut output = Command::new(command)
                    .args(args)
                    .stdin(stdin)
                    .stdout(stdout)
                    .spawn();

            match output {
                Ok(output) => { previous_command = Some(output); },
                Err(e) => {
                    previous_command = None; 
                    eprintln!("{}", e) 
                },
            };

            }
        }
        }
        
        if let Some(mut final_command) = previous_command {
            final_command.wait();
        }

        }
}
