use std::sync::Arc;

use crate::{database::database::Database, services::user_service::UserService};

#[derive(Clone)]
pub struct AppContainer {
    pub database: Arc<Database>,
    pub user_service: Arc<UserService>,
}

impl AppContainer {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let database = Arc::new(Database::new().await?);

        let user_service = Arc::new(UserService::new(&database));

        Ok(Self {
            database,
            user_service,
        })
    }
}
