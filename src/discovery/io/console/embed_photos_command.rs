use futures_util::future::join_all;
use laravel::console::{Console, command};
use laravel::db::{self, col, values};
use laravel::task;
use laravel::time::ToSpan;

use crate::config::Ai;
use crate::discovery::io::ai::{VoyagePhotoEmbedder, download};

/// Photos per Voyage request. A 600×750 photo is about 800 tokens, so 32 stay far under the
/// 320,000-token request limit while keeping requests few.
const BATCH: usize = 32;

/// Only adults' photos are sent to the embedding provider. Minors stay searchable on their text,
/// and score neutral on photos, but their pictures never leave the platform for this.
const PHOTOS_FROM_AGE: i32 = 18;

/// Portrait crop, JPEG, small enough to be cheap and large enough to read a look.
const TRANSFORM: &str = "?twic=v1/cover=600x750/output=jpeg";

const ATTEMPTS: u32 = 4;

#[derive(db::FromRow)]
struct PhotoRow {
    id: i64,
    profile_picture: String,
}

/// Embed adult talents' profile photos with Voyage's multimodal model.
#[command("photos:embed")]
pub async fn embed_photos(
    /// Re-embed photos that already have an embedding.
    #[arg(long)]
    fresh: bool,
    /// Stop after this many photos.
    #[arg(long)]
    limit: Option<u64>,
    console: &mut Console,
) -> laravel::Result<()> {
    let cdn = laravel::config().section::<Ai>().photo_cdn_url.clone();

    let mut query = db::table("talents")
        .select(["id", "profile_picture"])
        .filter(col("profile_picture").is_not_null())
        .filter(col("age").ge(PHOTOS_FROM_AGE))
        .order_by("id");

    if !fresh {
        query = query.filter(col("photo_embedding").is_null());
    }
    if let Some(limit) = limit {
        query = query.limit(limit);
    }

    let rows: Vec<PhotoRow> = query.get().await?;
    let total = rows.len();

    console.line(format!("Embedding {total} adult profile photos..."));

    let (mut embedded, mut missing) = (0usize, 0usize);

    for batch in rows.chunks(BATCH) {
        let downloads = join_all(
            batch
                .iter()
                .map(|row| download(format!("{cdn}{}{TRANSFORM}", row.profile_picture))),
        )
        .await;

        let (ids, photos): (Vec<i64>, Vec<String>) = batch
            .iter()
            .zip(downloads)
            .filter_map(|(row, photo)| match photo {
                Some(photo) => Some((row.id, photo)),
                None => {
                    missing += 1;
                    None
                }
            })
            .unzip();

        if photos.is_empty() {
            continue;
        }

        let vectors = with_retries(|| VoyagePhotoEmbedder.embed_photos(photos.clone())).await?;

        for (id, vector) in ids.iter().zip(vectors) {
            db::table("talents")
                .filter(col("id").eq(*id))
                .update(values! { photo_embedding: db::vector(&vector) })
                .await?;
            embedded += 1;
        }

        console.line(format!("  {embedded} of {total}"));
    }

    console.line(format!(
        "Done: {embedded} embedded, {missing} photos could not be downloaded."
    ));

    Ok(())
}

/// Retry with doubling waits: rate limits on a fresh key are the likely failure.
pub(crate) async fn with_retries<T, F, Fut>(mut call: F) -> laravel::Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = laravel::Result<T>>,
{
    let mut wait: i64 = 5;

    for attempt in 1..=ATTEMPTS {
        match call().await {
            Ok(value) => return Ok(value),
            Err(error) if attempt < ATTEMPTS => {
                tracing::warn!(%error, attempt, "Voyage request failed; retrying in {wait}s");
                task::sleep(wait.seconds()).await;
                wait *= 2;
            }
            Err(error) => return Err(error),
        }
    }

    unreachable!("the loop returns on its last attempt")
}
