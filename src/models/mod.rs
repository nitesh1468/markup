use serde::{Deserialize, Serialize};


#[derive(Serialize,Deserialize,Debug)]
pub struct Url {
    pub name: String,
    pub content: String
}

impl Url {
    pub fn new(name:&str,content:&str) -> Self {
        Self {
            name: name.to_owned(),
            content: content.to_owned()
        }
    }
}

