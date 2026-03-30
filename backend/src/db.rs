use sqlx::{mysql::MySqlPoolOptions, MySqlPool};

pub async fn connect(database_url: &str) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(8)
        .connect(database_url)
        .await
}

pub async fn init_db(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    // Note: keep schema minimal for demo. Use InnoDB for FK support.
    let queries = [
        r#"
        CREATE TABLE IF NOT EXISTS person (
            id CHAR(36) NOT NULL PRIMARY KEY,
            email VARCHAR(255) NOT NULL UNIQUE,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS member_auth (
            person_id CHAR(36) NOT NULL PRIMARY KEY,
            password_hash TEXT NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            CONSTRAINT fk_member_auth_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS community_staff_auth (
            person_id CHAR(36) NOT NULL PRIMARY KEY,
            password_hash TEXT NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            CONSTRAINT fk_community_staff_auth_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS platform_staff_auth (
            person_id CHAR(36) NOT NULL PRIMARY KEY,
            password_hash TEXT NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            CONSTRAINT fk_platform_staff_auth_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS member_profile (
            person_id CHAR(36) NOT NULL PRIMARY KEY,
            display_name VARCHAR(255) NOT NULL,
            bio VARCHAR(1024) NOT NULL DEFAULT '',
            CONSTRAINT fk_member_profile_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS community_staff_profile (
            person_id CHAR(36) NOT NULL PRIMARY KEY,
            team_name VARCHAR(255) NOT NULL,
            title VARCHAR(255) NOT NULL,
            CONSTRAINT fk_community_staff_profile_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS platform_staff_profile (
            person_id CHAR(36) NOT NULL PRIMARY KEY,
            organization VARCHAR(255) NOT NULL,
            role VARCHAR(255) NOT NULL,
            CONSTRAINT fk_platform_staff_profile_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
        r#"
        CREATE TABLE IF NOT EXISTS auth_sessions (
            sid VARCHAR(64) NOT NULL PRIMARY KEY,
            auth_type VARCHAR(32) NOT NULL,
            person_id CHAR(36) NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            last_used_at DATETIME NULL,
            expires_at DATETIME NOT NULL,
            revoked_at DATETIME NULL,
            CONSTRAINT fk_auth_sessions_person FOREIGN KEY (person_id) REFERENCES person(id)
        ) ENGINE=InnoDB;
        "#,
    ];

    for q in queries {
        sqlx::query(q).execute(pool).await?;
    }
    Ok(())
}

