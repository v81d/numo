use serde_json::json;

/// An answer to a problem.
///
/// Can be converted to a string slice (`&str`) using `AnswerPayload::as_str()`. Clients should strictly
/// accept answers of this enum in most circumstances to ensure that the submitted answer type is valid.
pub enum AnswerPayload {
    /// An algebraic or mathematical expression, including integers, decimals, fractions, etc.
    Expression(String),
    /// A multiple-choice answer identified by an option ID.
    MultipleChoice(u64),
}

impl AnswerPayload {
    /// Extract a string slice corresponding with the answer type.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Expression(_) => "expression_answer",
            Self::MultipleChoice(_) => "multiple_choice_answer",
        }
    }

    /// Get the inner value of the answer payload.
    pub fn get_value(&self) -> serde_json::Value {
        match self {
            Self::Expression(value) => json!(value),
            Self::MultipleChoice(value) => json!(value),
        }
    }
}
