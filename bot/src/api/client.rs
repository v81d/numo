use reqwest::Client;

use poise::serenity_prelude as serenity;

use crate::bot::Error;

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
    /// Construct a new `ApiClient`.
    pub fn new(base_url: String, token: String) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
            token,
        }
    }

    /// Synchronize a Discord user with the API.
    pub async fn sync_discord_user(&self, user: &serenity::User) -> Result<(), Error> {
        self.client
            .post(format!("{}/discord-users/sync/", self.base_url))
            .bearer_auth(&self.token)
            .json(&serde_json::json!({
                "discord_user_id": user.id.get().to_string(),
            }))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    /// Return a random problem from the API.
    pub async fn get_random_problem(
        &self,
        collection_id: Option<u64>,
    ) -> Result<ProblemResponse, reqwest::Error> {
        let mut request = self
            .client
            .get(format!("{}/problems/random/", self.base_url))
            .bearer_auth(&self.token);

        if let Some(collection_id) = collection_id {
            request = request.query(&[("collection_id", collection_id)]);
        }

        request
            .send()
            .await?
            .error_for_status()?
            .json::<ProblemResponse>()
            .await
    }
}
