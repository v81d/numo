pub mod collections;
pub mod problem;

use crate::bot::{Data, Error};

pub fn all() -> Vec<poise::Command<Data, Error>> {
    // NOTE: expand this list when new commands are added
    vec![collections::collections(), problem::problem()]
}
