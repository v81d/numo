use reqwest::Client;

use poise::serenity_prelude as serenity;

use crate::{api::CollectionResponse, bot::Error};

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

    /// Get all available collections and their children.
    pub async fn get_collections(&self) -> Result<Vec<CollectionResponse>, reqwest::Error> {
        self.client
            .get(format!("{}/collections/", self.api_base_url))
            .bearer_auth(&self.api_token)
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<CollectionResponse>>()
            .await
    }

    /// Get a collection and its children by ID.
    pub async fn get_collection(&self, id: u64) -> Result<CollectionResponse, reqwest::Error> {
        self.client
            .get(format!("{}/collections/{}/", self.api_base_url, id))
            .bearer_auth(&self.api_token)
            .send()
            .await?
            .error_for_status()?
            .json::<CollectionResponse>()
            .await
    }

    /// Return a random problem from the API.
    pub async fn get_random_problem(
        &self,
        collection_id: Option<u64>,
    ) -> Result<ProblemResponse, reqwest::Error> {
        self.client
            .get(format!("{}/problems/random/", self.api_base_url))
            .query(&[("collection_id", collection_id)])
            .bearer_auth(&self.api_token)
            .send()
            .await?
            .error_for_status()?
            .json::<ProblemResponse>()
            .await
    }
}
