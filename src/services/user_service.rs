use crate::{
    database::{database::Database, user_dao::UserDAO},
    models::user::{CreateUserRequest, User},
};

pub struct UserService {
    dao: UserDAO,
}

impl UserService {
    pub fn new(database: &Database) -> Self {
        Self {
            dao: UserDAO::new(database),
        }
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>, Box<dyn std::error::Error>> {
        self.dao.find_all().await
    }

    pub async fn get_user_by_id(id: u32) -> Option<User> {
        return None;
    }

    pub async fn create_user(
        &self,
        _request: CreateUserRequest,
    ) -> Result<User, Box<dyn std::error::Error>> {
        // TODO: Implement create in UserDAO
        todo!("Implement user creation")
    }
}
