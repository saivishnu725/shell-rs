use std::{io::stdin, process::Command};

fn main() {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();

    let command = input.trim();

    // new creates the command
    // spawn will create a child thread and run this Command
    // spawn returns a Result so unwrap will handle it
    let mut child = Command::new(command).spawn().unwrap();
}
