use std::io::{self, Write};
use std::{env, fs};

use syntree::pda::PDA;
use syntree::pda::symbol::Symbol;


fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() < 1 {
        println!(
            "Usage: {} <BNF file> [root symbol]",
            env::args().next().unwrap()
        );
        return;
    }

    let bnf: String = match fs::read_to_string(&args[0]) {
        Ok(res) => res,
        Err(e) => {
            println!("Failed to open file {}: {e}", &args[0]);
            return;
        }
    };

    let mut pda: PDA = PDA::from_bnf(&bnf);
    pda.print_transitions();

    let starting_symbol: String = if args.len() > 1 {
        args[1].clone()
    } else {
        print!("Enter the non-terminal you would like to use as the root of the syntax tree: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line from input");

        let starting_symbol: String = input.trim().to_owned();

        if !starting_symbol.starts_with('<') || !starting_symbol.ends_with('>') {
            format!("<{}>", starting_symbol)
        } else {
            starting_symbol
        }
    };

    if !pda
        .transitions()
        .contains_key(&Symbol::NonTerminal(starting_symbol.clone()))
    {
        println!("Could not find non-terminal symbol {starting_symbol}, aborting.");
        return;
    }

    pda.add_starting_symbol(starting_symbol);

    loop {
        print!("Insert a string to test against the given BNF: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line from input");

        if pda.match_string(input.trim()) {
            println!("The inserted string matches the given BNF");
        } else {
            println!("The inserted string does not match the given BNF.");
        }
    }
}
