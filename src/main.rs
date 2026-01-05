use std::{
    env,
    io::{Write, stdin, stdout},
    path::Path,
    process::Command,
};

fn main() {
    loop {
        print!("> ");
        stdout().flush().unwrap();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        // get list of all strings in the line
        // then treat first string as program name
        // the rest are args for that program
        let mut parts = input.split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        match command {
            "cd" => {
                // default to '/' as new directory if one was not provided
                let new_dir = args.peekable().peek().map_or("/", |x| *x);
                let root = Path::new(new_dir);
                if let Err(e) = env::set_current_dir(&root) {
                    eprintln!("{}", e);
                }
            }
            "exit" => return,
            command => {
                // new creates the command
                // spawn will create a child thread and run this Command
                // spawn returns a Result so unwrap will handle it
                let child = Command::new(command).args(args).spawn();

                // dont accept another command until this one completes
                match child {
                    Ok(mut child) => {
                        child.wait().unwrap();
                    }
                    Err(e) => eprintln!("{}", e),
                }
            }
        }
    }
}
