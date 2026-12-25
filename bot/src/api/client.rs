use reqwest::Client;

use super::models::ProblemResponse;

/// The client for the bot backend API.
#[derive(Clone)]
pub struct ApiClient {
    /// The client object.
    client: Client,
    /// The base URL of the API.
    base_url: String,
    /// The API token used to authenticate the bot.
    token: String,
}

impl ApiClient {
    /// Constructs a new `ApiClient`.
    pub fn new(base_url: String, token: String) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
            token,
        }
    }

    /// Return a random problem from the API.
    pub async fn random_problem(&self) -> Result<ProblemResponse, reqwest::Error> {
        self.client
            .get(format!("{}/problems/random", self.base_url))
            .bearer_auth(&self.token)
            .send()
            .await?
            .error_for_status()?
            .json::<ProblemResponse>()
            .await
    }
}
