//! The files of a question, each read as tokens once.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use oma_code_core::{Context, Found, ProjectPath, Refusal, Unread};
use toml::Table;

use crate::tokens::Tokens;

pub struct Files<'c> {
    pub context: &'c Context,
    tokens: RefCell<HashMap<ProjectPath, Rc<Tokens>>>,
}

impl<'c> Files<'c> {
    pub fn new(context: &'c Context) -> Self {
        Self {
            context,
            tokens: RefCell::default(),
        }
    }

    pub fn tokens(&self, path: &ProjectPath) -> Result<Rc<Tokens>, Unread> {
        if let Some(known) = self.tokens.borrow().get(path) {
            return Ok(known.clone());
        }
        let tokens = Tokens::new(self.context.read(path)?);
        Ok(self.keep(path, tokens))
    }

    /// A file with settings. Nothing when it is not there or has another form.
    pub fn table(&self, path: &ProjectPath) -> Option<Table> {
        self.context.read(path).ok()?.as_str().parse().ok()
    }

    /// Takes tokens that somebody else has read already.
    pub fn keep(&self, path: &ProjectPath, tokens: Tokens) -> Rc<Tokens> {
        let tokens = Rc::new(tokens);
        let mut known = self.tokens.borrow_mut();
        known.entry(path.clone()).or_insert(tokens).clone()
    }

    /// All files of the project.
    pub fn all(&self) -> Result<Vec<ProjectPath>, Refusal> {
        // A folder that cannot be listed is named by the search for the name of the question.
        Ok(match self.context.files()? {
            Found::Complete(all) => all.into_items(),
            Found::Incomplete(some) => some.into_items(),
        })
    }
}

#[cfg(test)]
mod tests {
    use oma_code_core::testing::Project;

    use super::*;

    #[test]
    fn a_file_is_read_once() {
        let project = Project::new(&[("a.py", "a")]);
        let context = project.context();
        let files = Files::new(&context);
        let path = ProjectPath::new("a.py").unwrap();
        let first = files.tokens(&path).unwrap();
        assert!(Rc::ptr_eq(&first, &files.keep(&path, Tokens::of("b"))));
        assert!(files.tokens(&ProjectPath::new("b.py").unwrap()).is_err());
    }
}
