use reqwest::Client;

use poise::serenity_prelude as serenity;

use crate::bot::Error;

use super::models::ProblemResponse;

/// The client for the bot service API.
#[derive(Clone)]
pub struct PlatformClient {
    /// The platform client object.
    client: Client,
    /// The base URL of the platform API.
    api_base_url: String,
    /// The API token used to authenticate the bot.
    api_token: String,
}

impl PlatformClient {
    /// Construct a new `PlatformClient`.
    pub fn new(api_base_url: String, api_token: String) -> Self {
        Self {
            client: Client::new(),
            api_base_url: api_base_url.trim_end_matches('/').to_string(),
            api_token,
        }
    }

    /// Synchronize a Discord user with the API.
    pub async fn sync_discord_user(&self, user: &serenity::User) -> Result<(), Error> {
        self.client
            .post(format!("{}/discord-users/sync/", self.api_base_url))
            .bearer_auth(&self.api_token)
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
            .get(format!("{}/problems/random/", self.api_base_url))
            .bearer_auth(&self.api_token);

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
