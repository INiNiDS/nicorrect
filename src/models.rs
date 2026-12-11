use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct IncomingText {
    pub text: String
}

#[derive(Serialize, Deserialize)]
pub struct FixedText {
    pub text: String // Don't really know if i can use one structure for all but ok.
}