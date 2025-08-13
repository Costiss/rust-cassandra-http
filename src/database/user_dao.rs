use crate::database::database::Database;
use crate::models::user::User;
use scylla::client::session::Session;
use std::sync::Arc;

pub struct UserDAO {
    session: Arc<Session>,
}

impl UserDAO {
    pub fn new(database: &Database) -> Self {
        Self {
            session: database.get_session(),
        }
    }

    pub async fn find_all(&self) -> Result<Vec<User>, Box<dyn std::error::Error>> {
        let rows_result = self
            .session
            .query_unpaged("SELECT * FROM testapp.users", &[])
            .await?
            .into_rows_result()?;

        let mut users = Vec::new();
        for row in rows_result.rows::<User>()? {
            let user = row?;
            users.push(user);
        }

        Ok(users)
    }

    pub async fn create_table(session: &Session) -> Result<(), Box<dyn std::error::Error>> {
        session
            .query_unpaged(
                "CREATE TABLE IF NOT EXISTS users (
                    id UUID PRIMARY KEY,
                    name TEXT,
                    email TEXT,
                    created_at TIMESTAMP,
                    updated_at TIMESTAMP
                )",
                &[],
            )
            .await?;

        Ok(())
    }
}
