use serde::Deserialize;

/// A skill object returned by the API.
#[derive(Debug, Deserialize)]
pub struct SkillResponse {
    /// The unique ID of the skill.
    pub id: i64,
    /// The name of the skill.
    pub name: String,
}

/// An option object for a multiple-choice problem returned by the API.
#[derive(Debug, Deserialize)]
pub struct ProblemOptionResponse {
    /// The option label (e.g., A, B, C, or D).
    pub label: String,
    /// The option text.
    pub text: String,
}

/// A problem object returned by the API.
#[derive(Debug, Deserialize)]
pub struct ProblemResponse {
    /// The unique ID of the problem.
    pub id: i64,
    /// The title of the problem.
    pub title: Option<String>,
    /// The problem statement.
    pub statement: String,
    /// The skills associated with the problem.
    pub skills: Vec<SkillResponse>,
    /// The source or author of the problem, if applicable.
    pub source: Option<String>,
    /// The options provided with the problem (only applicable to multiple-choice questions).
    pub options: Option<Vec<ProblemOptionResponse>>,
}
