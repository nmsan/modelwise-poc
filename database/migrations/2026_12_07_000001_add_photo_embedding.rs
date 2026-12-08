use laravel::db::AnyTransaction;

/// A second embedding per talent, of their profile photo rather than their profile text.
///
/// It lives in Voyage's multimodal space, so a text query embedded with the same model can be
/// compared with it directly. It is not comparable with `embedding`, which comes from a text-only
/// model.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("talents", |table| {
            table.vector("photo_embedding", 1024).nullable().index();
        })
        .await
}
