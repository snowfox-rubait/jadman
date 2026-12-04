use sqlx::{Result, SqlitePool};

pub async fn init_db(pool: &SqlitePool) -> Result<()> {
    // Run migrations
    sqlx::migrate!("./migrations").run(pool).await?;

    // Scrub cookie material persisted by older versions; cookies are memory-only now.
    sqlx::query("UPDATE downloads SET cookies = NULL, netscape_cookies = NULL WHERE cookies IS NOT NULL OR netscape_cookies IS NOT NULL")
        .execute(pool)
        .await?;

    Ok(())
}
