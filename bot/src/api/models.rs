use serde::Deserialize;

/// A skill object returned by the API.
#[derive(Debug, Deserialize)]
pub struct SkillResponse {
    /// The unique ID of the skill.
    pub id: u64,
    /// The name of the skill.
    pub name: String,
}

/// A collection object returned by the API.
#[derive(Clone, Debug, Deserialize)]
pub struct CollectionResponse {
    /// The unique ID of the collection.
    pub id: u64,
    /// The name of the collection.
    pub name: String,
    /// The children collections associated with this collection.
    pub children: Vec<CollectionResponse>,
    /// The problem IDs directly associated with the collection.
    pub problem_ids: Vec<u64>,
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
    pub id: u64,
    /// The title of the problem.
    pub title: Option<String>,
    /// The problem statement.
    pub statement: String,
    /// The default time limit, in seconds, of the problem.
    pub default_time_limit: u64,
    /// The skills associated with the problem.
    pub skills: Vec<SkillResponse>,
    /// The source or author of the problem, if applicable.
    pub source: Option<String>,
    /// The collections the problem belongs to.
    pub collections: Vec<CollectionResponse>,
    /// The options provided with the problem (only applicable to multiple-choice questions).
    pub options: Option<Vec<ProblemOptionResponse>>,
}
