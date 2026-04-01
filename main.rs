use std::{collections::HashMap, env::args};

#[derive(Clone, PartialEq, Eq, Hash)]
enum Symbol {
    Terminal(char),
    NonTerminal(String)
}

#[derive(Clone)]
struct Transition {
    input: Option<char>,
    stack_top: Symbol,
    push: Vec<Symbol>,
}

struct PDA {
    transitions: HashMap<Symbol, Vec<Transition>>,
}

struct Config {
    input_pos: usize,
    stack: Vec<Symbol>
}

impl PDA {
    fn get_transitions(&self, input: char, stack_top: &Symbol) -> Vec<Transition> {
        let ret = self.transitions.get(stack_top);
        match ret {
            Some(ts) => {
                ts.iter().filter(|t| t.input.is_none() || t.input.unwrap() == input).cloned().collect()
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

        let mut queue: Vec<Config> = vec![Config {
            input_pos: 0,
            stack: vec![Symbol::NonTerminal("S".to_string())],
        }];

        while let Some(mut config) = queue.pop() {
            let input_pos: &mut usize = &mut config.input_pos;
            let stack: &mut Vec<Symbol> = &mut config.stack;

            while *input_pos < input.len() {
                match stack.pop() {
                    Some(symbol) => {
                        match symbol {
                            Symbol::NonTerminal(_) => {
                                // Add all possible transitions to the queue, then break and try analyzing next config in queue
                                for t in self.get_transitions(input[*input_pos], &symbol) {
                                    let mut new_stack: Vec<Symbol> = stack.clone();
                                    new_stack.extend(t.push);
                                    let new_config: Config = Config {
                                        input_pos: *input_pos,
                                        stack: new_stack
                                    };
                                    queue.push(new_config);
                                }
                                break;
                            }
                            Symbol::Terminal(c) => {
                                if c != input[*input_pos] {
                                    // This config didn't lead to an acceptable state
                                    break;
                                }

                                // Correctly parsed one character from the string
                                *input_pos += 1;
                            }
                        }
                    }
                    None => {
                        if *input_pos + 1 == input.len() {
                            return true;
                        }

                        // This config didn't lead to an acceptable state
                        break;
                    }
                }
                if stack.last().is_none() {
                    return true;
                }
            }
        }

        false
    }
}



fn main() {
    let s = "<S>".to_string();
    let s_symbol = Symbol::NonTerminal(s);
    let t1 = Transition {
        input: None,
        stack_top: s_symbol.clone(),
        push: vec![Symbol::Terminal('0'), Symbol::Terminal('1')]
    };
    let t2 = Transition {
        input: None,
        stack_top: s_symbol.clone(),
        push: vec![Symbol::Terminal('0'), s_symbol.clone(), Symbol::Terminal('1')]
    };

    let mut transitions: HashMap<Symbol, Vec<Transition>>  = HashMap::new();
    transitions.insert(s_symbol.clone(), vec![t1, t2]);
    transitions.insert(Symbol::NonTerminal("S".to_string()), vec![Transition {
        input: None,
        stack_top: Symbol::NonTerminal("S".to_string()),
        push: vec![s_symbol]
    }]);

    let pda: PDA = PDA {
        transitions
    };

    match args().nth(1) {
        None => println!("Usage: {} <string_to_test>", args().next().unwrap()),
        Some(arg) => {
            if pda.match_string(&arg) {
                println!("The inserted string matches the given BNF");
            } else {
                println!("The inserted string does not match the given BNF.");
            }
        }
    }
}
