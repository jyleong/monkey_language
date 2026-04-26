use crate::ast::*;
use crate::data_store::*;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum Object {
    Integer(i32),
    Boolean(bool),
    Null,
    ReturnValue(Rc<Object>),
    Function(Vec<String>, BlockStatement, DB),
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Object::Integer(value) => write!(f, "{}", value),
            Object::Boolean(value) => write!(f, "{}", value),
            Object::Null => write!(f, "null"),
            Object::ReturnValue(value) => write!(f, "return {}", value),
            Object::Function(params, _body, _db) => {
                let params_str = params.join(", ");
                write!(f, "fn({}) {{...}}", params_str)
            }
        }
    }
}
