use std::{error::Error, sync::Arc};

use scylla::client::{session::Session, session_builder::SessionBuilder};

use crate::database::user_dao::UserDAO;

pub struct Database {
    pub session: Arc<Session>,
}

impl Database {
    pub async fn new() -> Result<Self, Box<dyn Error>> {
        let uri = std::env::var("DATABASE_URI").unwrap_or_else(|_| "0.0.0.0:9042".to_string());

        let session = SessionBuilder::new().known_node(uri).build().await?;

        session.query_unpaged("USE testapp", &[]).await?;

        UserDAO::create_table(&session).await?;

        return Ok(Database {
            session: Arc::new(session),
        });
    }

    pub fn get_session(&self) -> Arc<Session> {
        self.session.clone()
    }
}
