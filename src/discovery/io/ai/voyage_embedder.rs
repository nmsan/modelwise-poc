use laravel::db::Vector;
use laravel::http::client;
use serde::Deserialize;
use serde_json::json;

use crate::config::Ai;
use crate::discovery::use_cases::contracts::Embedder;

#[derive(Deserialize)]
struct Response {
    data: Vec<Embedding>,
}

#[derive(Deserialize)]
struct Embedding {
    embedding: Vec<f32>,
}

#[derive(Clone, Copy)]
pub struct VoyageEmbedder;

impl VoyageEmbedder {
    async fn call(&self, texts: Vec<String>, input_type: &str) -> laravel::Result<Vec<Vec<f32>>> {
        let (key, model) = {
            let config = laravel::config();
            let ai = config.section::<Ai>();

            (ai.voyage_key.clone(), ai.voyage_model.clone())
        };

        let response: Response = client::post("https://api.voyageai.com/v1/embeddings")
            .token(&key)
            .json(json!({ "input": texts, "model": model, "input_type": input_type }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(response.data.into_iter().map(|row| row.embedding).collect())
    }
}

impl Embedder for VoyageEmbedder {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vec<f32>>> {
        self.call(texts, "query").await
    }
}

/// Embed texts that will be stored and searched against, such as trait registry entries.
pub async fn embed_documents(texts: Vec<String>) -> laravel::Result<Vec<Vec<f32>>> {
    if texts.is_empty() {
        return Ok(vec![]);
    }

    VoyageEmbedder.call(texts, "document").await
}

pub async fn embed_for_indexing(texts: Vec<String>) -> laravel::Result<Vec<Vector>> {
    let vectors = VoyageEmbedder.call(texts, "document").await?;

    Ok(vectors.into_iter().map(Vector::from).collect())
}
