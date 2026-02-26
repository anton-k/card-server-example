use crate::server::types::game::{*};
use serde::{Serialize, Deserialize};

// use serde_json::{to_string, from_str};


#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct UserId(pub u64);

impl UserId {
    pub fn to_player_id(&self) -> PlayerId {
        PlayerId(self.0 as usize)
    }
}

#[derive(Debug, Clone, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct UserToken(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub token: UserToken,
    pub name: String,
}

impl User {
    pub fn new(id: UserId, name: String) -> Self {
        User{ id, name, token: UserToken(id.0.to_string()) }
    }
}

#[derive(Clone)]
pub struct Game {
    pub id: GameId,
    pub users: Vec<User>,
    pub state: GameState,
}

impl Game {
    pub fn new(id: &GameId, proposal: &GameProposal) -> Self {
        let mut player_ids = Vec::with_capacity(proposal.size)  ;
        for user in &proposal.joined_users {
            player_ids.push(user.id.to_player_id());
        }

        Game {
            id: *id,
            users: proposal.joined_users.clone(),
            state: GameState::new(&player_ids)
        }
    }

    pub fn add_user(&mut self, user: &User) {
        self.users.push(user.clone());
    }

    pub fn has_user(&self, user: &User) -> bool {
        self.users.contains(user)
    }
}


#[derive(Debug, Copy, Clone, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct GameId(pub u64);

pub trait Db: Send + Sync {
    fn insert_user(&self, name: String) -> UserId;
    fn insert_game_proposal(&self, game_proposal: GameProposal) -> GameId;
    fn update_game_proposal(&self, game_id: &GameId, game_proposal: &GameProposal);
    fn get_game_proposal(&self, game_id: &GameId) -> Option<GameProposal>;
    fn user_exists(&self, user: &UserId) -> bool;
    fn get_game_proposals(&self) -> Vec<GameInvite>;
    /*
    fn get_users(&self) -> Vec<UserId>;
    fn get_games(&self) -> Vec<GameId>;
    */
    fn remove_game(&self, game_id: &GameId);
    fn remove_user(&self, user_id: &UserId);
    fn get_game(&self, game_id: &GameId) -> Option<Game>;
    fn update_game(&self, game_id: &GameId, game: &Game);
    fn remove_game_proposal(&self, game_id: &GameId);
    fn insert_game(&self, game_id: &GameId, game: &Game);

    // admin users
    fn is_admin_user(&self, user_id: &UserId) -> bool;
    fn insert_admin_user(&self, user_id: &UserId);
    fn remove_admin_user(&self, user_id: &UserId);
}

pub trait Logger: Send + Sync {
    fn log(&self, message: String) -> ();
}

#[derive(Serialize, Deserialize)]
pub struct GameInvite(pub GameId);

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameProposal {
    pub size: usize,
    pub joined_users: Vec<User>
}

impl GameProposal {
    pub fn is_complete(&self) -> bool {
        self.size == self.joined_users.len()
    }

    pub fn get_user_names(&self) -> Vec<String> {
        let mut res = vec![];
        for user in self.joined_users.iter() {
            res.push(user.name.clone());
        }
        res
    }
}


