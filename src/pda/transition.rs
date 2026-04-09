use crate::pda::symbol::Symbol;
use std::fmt;

#[derive(Clone)]
pub struct Transition {
    pub push: Vec<Symbol>,
}

impl fmt::Display for Transition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, sym) in self.push.iter().enumerate() {
            if i > 0 {
                match (sym, &self.push[i - 1]) {
                    (Symbol::Terminal(_), Symbol::Terminal(_)) => {}
                    _ => write!(f, " ")?,
                }
            }
            write!(f, "{}", sym)?;
        }

        fmt::Result::Ok(())
    }
}
