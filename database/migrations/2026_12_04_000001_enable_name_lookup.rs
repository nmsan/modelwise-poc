use laravel::db::{self, AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        db::query!("CREATE EXTENSION IF NOT EXISTS pg_trgm").update().await?;
    }

    Ok(())
}
