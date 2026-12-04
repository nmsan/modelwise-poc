use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.schema().ensure_vector_extension().await?;
    }

    tx.schema()
        .create("talents", |table| {
            table.id();
            table.string("name");
            table.text("profile");
            table.text("tag_text");
            table.string("gender").nullable();
            table.double("height").nullable();
            table.integer("age").nullable();
            table.string("eye_color").nullable();
            table.string("hair_color").nullable();
            table.string("ethnicity").nullable();
            table.string("country").nullable();
            table.string("city").nullable();
            table.boolean("tattoos").default(false);
            table.boolean("piercings").default(false);
            table.double("chest").nullable();
            table.double("waist").nullable();
            table.double("hips").nullable();
            table.double("shoe_size").nullable();
            table.string("clothing_size_top").nullable();
            table.string("cup_size").nullable();
            table.string("profile_picture").nullable();

            table.vector("embedding", 1024).nullable().index();

            table.full_text(["profile"]);

            table.index(["gender", "height"]);
        })
        .await
}
