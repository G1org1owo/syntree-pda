pub mod symbol;
mod transition;

use symbol::Symbol;
use transition::Transition;
use unescape::unescape;

use std::collections::HashMap;

struct Config {
    input_pos: usize,
    stack: Vec<Symbol>,
}

pub struct PDA {
    transitions: HashMap<Symbol, Vec<Transition>>,
}

impl PDA {
    pub fn from_bnf(bnf: &str) -> Self {
        Self {
            transitions: Self::parse_transitions(bnf),
        }
    }

    pub fn transitions(&self) -> &HashMap<Symbol, Vec<Transition>> {
        &self.transitions
    }

    pub fn transitions_mut(&mut self) -> &mut HashMap<Symbol, Vec<Transition>> {
        &mut self.transitions
    }

    pub fn add_starting_symbol(&mut self, symbol: String) {
        self.transitions.insert(
            Symbol::NonTerminal("S".to_string()),
            vec![Transition {
                push: vec![Symbol::NonTerminal(symbol)],
            }],
        );
    }

    pub fn print_transitions(&self) {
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

    pub fn get_transitions(&self, stack_top: &Symbol) -> Vec<Transition> {
        let ret = self.transitions.get(stack_top);
        match ret {
            Some(ts) => ts.clone(),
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

    pub fn match_string(&self, input: &str) -> bool {
        let input: Vec<char> = input.chars().collect();

        let mut queue: Vec<Config> = self
            .get_transitions(&Symbol::NonTerminal("S".to_string()))
            .iter()
            .map(|transition| Config {
                input_pos: 0,
                stack: transition.push.clone(),
            })
            .collect();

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
                                        stack: new_stack,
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

    fn extract_bnf_definitions(bnf: &str) -> Vec<String> {
        let mut definitions = Vec::new();
        let mut current = String::new();

        for line in bnf.lines() {
            if line.contains("::=") {
                if !current.trim().is_empty() {
                    definitions.push(current.trim().to_string());
                }

                current = line.trim().to_string();
            } else {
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
        let bnf: Vec<String> = Self::extract_bnf_definitions(bnf);
        let mut ret: HashMap<Symbol, Vec<Transition>> = HashMap::new();

        for line in bnf {
            let (def, line): (String, Vec<char>) = {
                let idx: usize = line.find("::=").unwrap();
                (line[..idx].to_owned(), line[idx + 3..].chars().collect())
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
                            panic!(
                                "BNF syntax error: unexpected '\"' in non-terminal identifier at index {input_pos}"
                            );
                        }
                        '"' if !terminal => {
                            terminal = true;
                        }
                        '"' => {
                            terminal = false;
                            match unescape(&token) {
                                Some(_token) => {
                                    for ch in _token.chars() {
                                        tokens.push(Symbol::Terminal(ch));
                                    }
                                    token = String::new();
                                }
                                None => {
                                    panic!(
                                        "BNF Syntax error: invalid escape sequence in token '{token}'"
                                    );
                                }
                            }
                        }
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
                        }
                        ' ' | '\n' | '\t' | '\r' => {
                            // Ignore whitespace if outside a terminal or non-terminal definition
                        }
                        ch => {
                            panic!(
                                "BNF syntax error: unexpected character '{ch}' at index {input_pos}"
                            )
                        }
                    }
                    input_pos += 1;
                }
                transitions.push(Transition { push: tokens });
            }
            ret.insert(def, transitions);
        }

        ret
    }
}
