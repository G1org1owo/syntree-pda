use std::{env, fmt, fs};
use std::io::{self, Write};
use std::collections::HashMap;
use unescape::unescape;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Symbol {
    Terminal(char),
    NonTerminal(String)
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Symbol::Terminal(c) => write!(f, "{}", c),
            Symbol::NonTerminal(s) => write!(f, "{}", s),
        }
    }
}


#[derive(Clone)]
struct Transition {
    push: Vec<Symbol>,
}

impl fmt::Display for Transition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, sym) in self.push.iter().enumerate() {
            if i > 0 {
                match (sym, &self.push[i-1]) {
                    (Symbol::Terminal(_), Symbol::Terminal(_)) => {},
                    _ => {
                        write!(f, " ")?
                    }
                }
            }
            write!(f, "{}", sym)?;
        }

        fmt::Result::Ok(())
    }
}

struct PDA {
    transitions: HashMap<Symbol, Vec<Transition>>,
}

struct Config {
    input_pos: usize,
    stack: Vec<Symbol>
}

impl PDA {
    fn print_transitions(&self) {
        println!("PDA Backus-Naur Form:");
        for (symbol, transitions) in self.transitions.iter() {
            print!("  {symbol} ::= ");
            for (i, transition) in transitions.iter().enumerate() {
                if i > 0 {
                    print!(" | ");
                }
                print!("{transition}");
            }
            println!();
        }
    }

    fn get_transitions(&self, stack_top: &Symbol) -> Vec<Transition> {
        let ret = self.transitions.get(stack_top);
        match ret {
            Some(ts) => {
               ts.clone()
            }
            None => {
                vec![]
            }
        }
    }

    fn _print_stack(stack: &[Symbol]) {
        for i in stack.iter().rev() {
            match i {
                Symbol::Terminal(c) => print!("{c}"),
                Symbol::NonTerminal(s) => print!(" {s} "),
            }
        }
        println!();
    }

    fn _print_input(input: &[char]) {
        for i in input.iter() {
            print!("{i}");
        }
        println!();
    }

    fn match_string(&self, input: &str) -> bool {
        let input: Vec<char> = input.chars().collect();

        let mut queue: Vec<Config> = self.get_transitions(&Symbol::NonTerminal("S".to_string()))
            .iter().map(|transition| {
                Config {
                    input_pos: 0,
                    stack: transition.push.clone()
                }
            }).collect();

        while let Some(mut config) = queue.pop() {
            let input_pos: &mut usize = &mut config.input_pos;
            let stack: &mut Vec<Symbol> = &mut config.stack;

            while *input_pos < input.len() {
                let last = stack.pop();
                match last.clone() {
                    Some(symbol) => {
                        match symbol {
                            Symbol::NonTerminal(_) => {
                                // Add all possible transitions to the queue, then break and try analyzing next config in queue
                                for t in self.get_transitions(&symbol) {
                                    let mut new_stack: Vec<Symbol> = stack.clone();
                                    let push: Vec<Symbol> = t.push.iter().rev().cloned().collect();
                                    new_stack.extend(push);

                                    let new_config: Config = Config {
                                        input_pos: *input_pos,
                                        stack: new_stack
                                    };
                                    queue.push(new_config);
                                }
                                break;
                            }
                            Symbol::Terminal(c) => {
                                if *input_pos == input.len() || c != input[*input_pos] {
                                    // This config didn't lead to an acceptable state
                                    break;
                                }

                                // Correctly parsed one character from the string
                                *input_pos += 1;
                            }
                        }
                    }
                    None => {
                        // This config didn't lead to an acceptable state
                        break;
                    }
                }
            }

            if *input_pos == input.len() && stack.last().is_none() {
                return true;
            }
        }

        false
    }

    fn _extract_bnf_definitions(bnf: &str) -> Vec<String> {
        let mut definitions = Vec::new();
        let mut current = String::new();

        for line in bnf.lines() {
            if line.contains("::=") {
                if !current.trim().is_empty() {
                    definitions.push(current.trim().to_string());
                }

                current = line.trim().to_string();
            }
            else {
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(line.trim());
            }
        }
        if !current.trim().is_empty() {
            definitions.push(current.trim().to_string());
        }

        definitions
    }

    fn parse_transitions(bnf: &str) -> HashMap<Symbol, Vec<Transition>> {
        let bnf: Vec<String> = Self::_extract_bnf_definitions(bnf);
        let mut ret: HashMap<Symbol, Vec<Transition>> = HashMap::new();

        for line in bnf {
            let (def, line): (String, Vec<char>) = {
                let idx: usize = line.find("::=").unwrap();
                (line[..idx].to_owned(), line[idx+3..].chars().collect())
            };
            let def: Symbol = Symbol::NonTerminal(String::from(def.trim()));
            let mut transitions: Vec<Transition> = vec![];

            let mut input_pos: usize = 0;

            while input_pos < line.len() {
                let mut tokens: Vec<Symbol> = vec![];
                let mut token: String = String::new();
                let mut terminal: bool = false;
                let mut non_terminal: bool = false;

                while input_pos < line.len() {
                    match line[input_pos] {
                        '"' if non_terminal => {
                            panic!("BNF syntax error: unexpected '\"' in non-terminal identifier at index {input_pos}");
                        },
                        '"' if !terminal => {
                            terminal = true;
                        },
                        '"' => {
                            terminal = false;
                            match unescape(&token) {
                                Some(_token) => {
                                    for ch in _token.chars() {
                                        tokens.push(Symbol::Terminal(ch));
                                    }
                                    token = String::new();
                                },
                                None => {
                                    panic!("BNF Syntax error: invalid escape sequence in token '{token}'");
                                }
                            }
                        },
                        ch if terminal => {
                            token.push(ch);
                        }
                        '<' => {
                            token.push('<');
                            non_terminal = true;
                        }
                        '>' if non_terminal => {
                            non_terminal = false;
                            token.push('>');
                            tokens.push(Symbol::NonTerminal(token));
                            token = String::new();
                        }
                        '>' => {
                            panic!("BNF syntax error: unexpected closing '>' at index {input_pos}");
                        }
                        ch if non_terminal => {
                            token.push(ch);
                        }
                        '|' => {
                            input_pos += 1;
                            break;
                        },
                        ' ' | '\n' | '\t' | '\r' => {
                            // Ignore whitespace if outside a terminal or non-terminal definition
                        },
                        ch => {
                            panic!("BNF syntax error: unexpected character '{ch}' at index {input_pos}")
                        }
                    }
                    input_pos += 1;
                }
                transitions.push(Transition{
                    push: tokens
                });
            }
            ret.insert(def, transitions);
        }

        ret
    }
}



fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() < 1 {
        println!("Usage: {} <BNF file> [root symbol]", env::args().next().unwrap());
        return;
    }

    let bnf: String = match fs::read_to_string(&args[0]) {
        Ok(res) => res,
        Err(e) => {
            println!("Failed to open file {}: {e}", &args[0]);
            return;
        }
    };

    let mut pda: PDA = PDA {
        transitions: PDA::parse_transitions(&bnf)
    };

    pda.print_transitions();

    let starting_symbol: String = if args.len() > 1 {args[1].clone()} else {
        print!("Enter the non-terminal you would like to use as the root of the syntax tree: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line from input");

        let starting_symbol: String = input.trim().to_owned();

        if !starting_symbol.starts_with('<') || !starting_symbol.ends_with('>') {
            format!("<{}>", starting_symbol)
        } else {
            starting_symbol
        }
    };

    if !pda.transitions.contains_key(&Symbol::NonTerminal(starting_symbol.clone())) {
        println!("Could not find non-terminal symbol {starting_symbol}, aborting.");
        return;
    }

    pda.transitions.insert(Symbol::NonTerminal("S".to_string()), vec![Transition {
        push: vec![Symbol::NonTerminal(starting_symbol)]
    }]);

    loop {
        print!("Insert a string to test against the given BNF: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line from input");

        if pda.match_string(input.trim()) {
            println!("The inserted string matches the given BNF");
        } else {
            println!("The inserted string does not match the given BNF.");
        }
    }
}
