use std::io::{stdin, stdout, Write};
use std::process::{Command};

fn lsh_loop() {


    loop {
        // Print a command indicator
        print!("> ");
        std::io::stdout().flush().expect("Failed to flush stdout");

        // Continuously read user input
        let mut inp = String::new();
        std::io::stdin().read_line(&mut inp).expect("Input cannot be read");

        // Remove the trailing whitespace from the command
        let inp_trimmed: String = inp.trim().to_string();

        // Break the command into arguments
        let cmd_full: Vec<String> = inp_trimmed.split(' ').map(ToString::to_string).collect();
        let cmd: &String = &cmd_full[0];

        // End session if kill is called
        if cmd == "kill" || cmd == "kill bye" {
            print!("Exit\n");
            //print!("{}\n", &cmd_full[1]);
            break;
        } 


        // TODO: 
        //    - use proc.args() to specify a list of args (that can be cmd_full[1:])
        //    - work on creating processes with spawn() instead of output()
              
        // Otherwise execute the command
        std::io::stdout().flush().expect("Failed to flush stdout");
        let proc = Command::new(cmd).arg(&cmd_full[1]).output().expect("command should execute as expected");
        
        // Print output (if available)
        //std::io::stdout().flush().expect("Failed to flush stdout");
        print!("{}", String::from_utf8(proc.stdout).unwrap());

    }
    
}

fn main() {
    lsh_loop();
}
