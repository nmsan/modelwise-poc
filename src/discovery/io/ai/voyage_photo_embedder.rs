use laravel::http::client;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::Ai;
use crate::discovery::use_cases::contracts::PhotoEmbedder;

const ENDPOINT: &str = "https://api.voyageai.com/v1/multimodalembeddings";

#[derive(Deserialize)]
struct Response {
    data: Vec<Embedding>,
}

#[derive(Deserialize)]
struct Embedding {
    embedding: Vec<f32>,
}

/// Voyage's multimodal model: photos and text land in one vector space.
///
/// Text queries must go through this model too, not `VoyageEmbedder`. The text model's vectors are
/// a different space, and comparing them with photo vectors would be meaningless.
#[derive(Clone, Copy)]
pub struct VoyagePhotoEmbedder;

impl VoyagePhotoEmbedder {
    async fn call(&self, inputs: Vec<Value>, input_type: &str) -> laravel::Result<Vec<Vec<f32>>> {
        let (key, model) = {
            let config = laravel::config();
            let ai = config.section::<Ai>();

            (ai.voyage_key.clone(), ai.voyage_multimodal_model.clone())
        };

        let response: Response = client::post(ENDPOINT)
            .token(&key)
            .json(json!({ "inputs": inputs, "model": model, "input_type": input_type }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(response.data.into_iter().map(|row| row.embedding).collect())
    }

    /// Embed photos for indexing. Each is a `data:image/...;base64,...` URL.
    pub async fn embed_photos(&self, data_urls: Vec<String>) -> laravel::Result<Vec<Vec<f32>>> {
        let inputs = data_urls
            .into_iter()
            .map(|url| json!({ "content": [{ "type": "image_base64", "image_base64": url }] }))
            .collect();

        self.call(inputs, "document").await
    }
}

impl PhotoEmbedder for VoyagePhotoEmbedder {
    async fn embed_query(&self, text: String) -> laravel::Result<Vec<f32>> {
        let input = json!({ "content": [{ "type": "text", "text": text }] });

        self.call(vec![input], "query")
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::Error::msg("the photo embedder returned nothing"))
    }

    async fn embed_image(&self, data_url: String) -> laravel::Result<Vec<f32>> {
        let input = json!({ "content": [{ "type": "image_base64", "image_base64": data_url }] });

        self.call(vec![input], "query")
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::Error::msg("the photo embedder returned nothing"))
    }
}
