fn lsh_loop() {
    use std::io::{stdin, stdout, Write};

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
        if cmd == "kill" || cmd == "kill bye" {
            print!("Death\n");
            //print!("{}\n", &cmd_full[1]);
            break;
        } 
    }
    
}

fn main() {
    lsh_loop();
}
