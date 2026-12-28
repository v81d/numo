use reqwest::Client;
use serde_json::json;

use poise::serenity_prelude as serenity;

use crate::{
    api::{
        AnswerSubmissionResponse, ApiErrorResponse, CollectionResponse, payloads::AnswerPayload,
    },
    bot::Error,
};

use super::models::ProblemResponse;

const DISCORD_USER_ID_HEADER: &str = "X-Discord-User-ID";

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

    /// Return `Ok(response)` if the request was successful. Otherwise, return an error message.
    async fn handle_response(response: reqwest::Response) -> Result<reqwest::Response, Error> {
        if response.status().is_success() {
            return Ok(response);
        }

        let message = response
            .json::<ApiErrorResponse>()
            .await
            .map(|error| error.detail)
            .unwrap_or(String::from(
                "An unknown occurred when processing the request.",
            ));

        Err(std::io::Error::other(message).into())
    }

    /// Synchronize a Discord guild with the platform.
    pub async fn sync_discord_guild(
        &self,
        user: &serenity::User,
        guild_id: &serenity::GuildId,
    ) -> Result<(), Error> {
        let response = self
            .client
            .post(format!("{}/discord/guilds/sync/", self.api_base_url))
            .bearer_auth(&self.api_token)
            .header(DISCORD_USER_ID_HEADER, user.id.get().to_string())
            .json(&json!({"guild_id": guild_id.get()}))
            .send()
            .await?;

        Self::handle_response(response).await?;

        Ok(())
    }

    /// Synchronize a Discord user with the platform.
    pub async fn sync_discord_user(&self, user: &serenity::User) -> Result<(), Error> {
        // we don't need to specify the X-Discord-User-ID header because the body already includes
        // "discord_user_id"
        let response = self
            .client
            .post(format!("{}/discord/users/sync/", self.api_base_url))
            .bearer_auth(&self.api_token)
            .header(DISCORD_USER_ID_HEADER, user.id.get().to_string())
            .send()
            .await?;

        Self::handle_response(response).await?;

        Ok(())
    }

    /// Get all available collections and their children.
    pub async fn get_collections(
        &self,
        user: &serenity::User,
    ) -> Result<Vec<CollectionResponse>, Error> {
        let response = self
            .client
            .get(format!("{}/collections/", self.api_base_url))
            .bearer_auth(&self.api_token)
            .header(DISCORD_USER_ID_HEADER, user.id.get().to_string())
            .send()
            .await?;

        Self::handle_response(response)
            .await?
            .json::<Vec<CollectionResponse>>()
            .await
            .map_err(Into::into)
    }

    /// Get a collection and its children by ID.
    pub async fn get_collection(
        &self,
        user: &serenity::User,
        id: u64,
    ) -> Result<CollectionResponse, Error> {
        let response = self
            .client
            .get(format!("{}/collections/{}/", self.api_base_url, id))
            .bearer_auth(&self.api_token)
            .header(DISCORD_USER_ID_HEADER, user.id.get().to_string())
            .send()
            .await?;

        Self::handle_response(response)
            .await?
            .json::<CollectionResponse>()
            .await
            .map_err(Into::into)
    }

    /// Return a random problem from the platform.
    pub async fn get_random_problem(
        &self,
        user: &serenity::User,
        collection_id: Option<u64>,
    ) -> Result<ProblemResponse, Error> {
        let response = self
            .client
            .get(format!("{}/problems/random/", self.api_base_url))
            .query(&[("collection_id", collection_id)])
            .bearer_auth(&self.api_token)
            .header(DISCORD_USER_ID_HEADER, user.id.get().to_string())
            .send()
            .await?;

        Self::handle_response(response)
            .await?
            .json::<ProblemResponse>()
            .await
            .map_err(Into::into)
    }

    /// Submit an answer to a problem to the platform.
    pub async fn submit_problem_answer(
        &self,
        user: &serenity::User,
        problem_id: u64,
        answer_payload: AnswerPayload,
    ) -> Result<AnswerSubmissionResponse, Error> {
        let response = self
            .client
            .post(format!(
                "{}/problems/{problem_id}/submit/",
                self.api_base_url
            ))
            .bearer_auth(&self.api_token)
            .header(DISCORD_USER_ID_HEADER, user.id.get().to_string())
            .json(&json!({
                "type": answer_payload.as_str(),
                "value": answer_payload.get_value(),
            }))
            .send()
            .await?;

        Self::handle_response(response)
            .await?
            .json::<AnswerSubmissionResponse>()
            .await
            .map_err(Into::into)
    }
}
