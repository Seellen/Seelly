use std::{io::{Write, stdin, stdout}, process::Command};

fn main() {
    loop{
        // Inuput prompt
        print!("> ");
        stdout().flush();

        // Accepting User Input and trimming newline
        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        // splitting the input into command and args
        let mut parts = input.split_whitespace();
        let command = parts.next().unwrap();
        let args = parts;

        // Use cmd /c to run the command line
        let mut output = Command::new(command)
            .args(args)
            .spawn()
            .unwrap();
 
        // Only continue once the process finished
        output.wait().expect("cmd didn't finish");
    }

}