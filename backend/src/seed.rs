pub async fn run(pool: &sqlx::SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    let name = "Dummy Name ";

    for counter in 0..=3000 {
        sqlx::query(
            "INSERT OR IGNORE INTO voters (nis, name, class_name, birthday) VALUES (?, ?, ?, ?)",
        )
        .bind(format!("{:05}", &counter))
        .bind(format!("{}{}", &name, &counter))
        .bind(format!("XI-{}", (counter % 4) + 1))
        .bind(format!(
            "2009-{:02}-{:02}",
            (counter % 12) + 1,
            (counter % 28) + 1
        ))
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query(
            "INSERT OR IGNORE INTO voters (nis, name, class_name, birthday) VALUES (?, ?, ?, ?)",
        )
        .bind(format!("99999"))
        .bind(format!("whyfren"))
        .bind(format!("XI-Admin"))
        .bind(format!("2000-01-01"))
        .execute(&mut *tx)
        .await?;

    for counter in 1..=4 {
        sqlx::query(
            "INSERT OR IGNORE INTO candidates (
    number,
    leader,
    co_leader,
    photo_url,
    tagline,
    vision,
    mission
    ) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&counter)
        .bind(format!("leader Name {}", &counter))
        .bind(format!("Co-Leader Name {}", &counter))
        .bind(format!("photo_url {}", &counter))
        .bind(format!("Tagline {}", &counter))
        .bind(format!("Vision {}", &counter))
        .bind(format!("Mision {}", &counter))
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}
