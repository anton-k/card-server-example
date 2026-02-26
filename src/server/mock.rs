pub mod db;
pub mod logger;

use std::sync::Arc;
use crate::server::mock::db::{*};
use crate::server::mock::logger::{*};
use crate::server::logic::ServerApi;

pub fn new_mock_server() -> ServerApi {
    let db = MockDb::new(1);
    let log = MockLogger::default();
    ServerApi::new(Arc::new(db), Arc::new(log))
}
