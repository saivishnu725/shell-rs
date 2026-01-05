use std::{io::stdin, process::Command};

fn main() {
    loop {
        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        // get list of all strings in the line
        // then treat first string as program name
        // the rest are args for that program
        let mut parts = input.split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        // new creates the command
        // spawn will create a child thread and run this Command
        // spawn returns a Result so unwrap will handle it
        let mut child = Command::new(command).args(args).spawn().unwrap();

        // dont accept another command until this one completes
        child.wait();
    }
}
