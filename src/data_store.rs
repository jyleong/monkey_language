use crate::object::*;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;

pub type DB = Rc<RefCell<Datastore>>;

#[derive(Debug, Default, Clone)]
pub struct Datastore {
    pub store: HashMap<String, Rc<Object>>,
    pub outer: Option<DB>,
}

impl Datastore {
    pub fn new(outer: &DB) -> Self {
        let mut ds: Datastore = Default::default();
        ds.outer = Some(Rc::clone(outer));
        ds
    }

    pub fn get(&self, name: &str) -> Option<Rc<Object>> {
        match self.store.get(name) {
            Some(obj) => Some(Rc::clone(obj)),
            None => {
                if let Some(outer) = &self.outer {
                    outer.borrow().get(name)
                } else {
                    None
                }
            }
        }
    }

    pub fn set(&mut self, name: String, val: Rc<Object>) {
        self.store.insert(name, val);
    }
}
