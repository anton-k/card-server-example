use crate::server::types::server::{*};
use std::collections::HashMap;
use std::hash::RandomState;
use std::sync::{Arc, Mutex, MutexGuard};

pub struct MockDb {
    state: Arc<Mutex<MockDbState>>,
}

impl MockDb {
    pub fn new(size: u64) -> Self {
        // TODO: use RwLoc instead of mutex
        MockDb { state: Arc::new(Mutex::new(MockDbState::new(size))) }
    }

    pub fn get_state_lock(&self) -> MutexGuard<'_, MockDbState> {
        self.state.lock().unwrap()
    }
}

pub struct MockDbState {
    users: HashMap<UserId, User>,
    admin_users: Vec<UserId>,
    games: HashMap<GameId, Game>,
    game_proposals: HashMap<GameId, GameProposal>,
    user_index: u64,
    game_index: u64,
}

impl Db for MockDb {
    fn insert_user(&self, user_name: String) -> UserId {
        let mut db = self.get_state_lock();
        let user_index = db.user_index;
        db.user_index = user_index + 1;
        let user_id = UserId(user_index);
        let user = User::new(user_id, user_name);
        db.users.insert(user_id, user);
        user_id
    }

    fn insert_game_proposal(&self, game_proposal: GameProposal) -> GameId {
        let mut db = self.get_state_lock();
        let game_index = db.game_index;
        db.game_index = game_index + 1;
        let game_id = GameId(game_index);
        db.game_proposals.insert(game_id, game_proposal);
        game_id
    }

    fn update_game_proposal(&self, game_id: &GameId, game_proposal: &GameProposal) {
        let mut db = self.get_state_lock();
        if let Some(val) = db.game_proposals.get_mut(game_id) {
            *val = game_proposal.clone();
        }
    }

    fn get_game_proposal(&self, game_id: &GameId) -> Option<GameProposal> {
        let db = self.get_state_lock();
        db.game_proposals.get(game_id).cloned()
    }

    fn get_game_proposals(&self) -> Vec<GameInvite> {
        self.get_state_lock()
            .game_proposals.keys().cloned()
            .map(GameInvite).collect()
    }


/*
    fn get_users(&self) -> Vec<UserId> {
        self.users.keys().cloned().collect()
    }

    fn get_games(&self) -> Vec<GameId> {
        self.games.keys().cloned().collect()
    }
*/
    fn remove_user(&self, user_id: &UserId) {
        self.get_state_lock().users.remove(user_id);
    }

    fn remove_game(&self, game_id: &GameId) {
        self.get_state_lock().games.remove(game_id);
    }

    fn update_game(&self, game_id: &GameId, game: &Game) {
        let mut db = self.get_state_lock();
        if let Some(val) = db.games.get_mut(game_id) {
            *val = game.clone();
        }
    }

    fn user_exists(&self, user: &UserId) -> bool {
        self.get_state_lock().users.contains_key(user)
    }

    fn get_game(&self, game_id: &GameId) -> Option<Game> {
        let db = self.state.lock().unwrap();
        db.games.get(game_id).cloned()
    }

    fn insert_game(&self, game_id: &GameId, game: &Game) {
        let mut db = self.state.lock().unwrap();
        db.games.insert(*game_id, game.clone());
    }

    fn remove_game_proposal(&self, game_id: &GameId) {
        let mut db = self.state.lock().unwrap();
        db.game_proposals.remove(game_id);
    }

    // admin queries

    fn is_admin_user(&self, user_id: &UserId) -> bool {
        let db = self.state.lock().unwrap();
        db.admin_users.contains(user_id)
    }

    fn insert_admin_user(&self, user_id: &UserId) {
        let mut db = self.state.lock().unwrap();
        db.admin_users.push(*user_id);
    }

    fn remove_admin_user(&self, user_id: &UserId) {
        let mut db = self.state.lock().unwrap();
        db.admin_users.retain(|x| x != user_id);
    }
}

impl MockDbState {
    pub fn new(size: u64) -> Self {
        let user_hasher = RandomState::new();
        let mut users: HashMap<UserId, User> = HashMap::with_hasher(user_hasher);
        let game_hasher = RandomState::new();
        let games: HashMap<GameId, Game> = HashMap::with_hasher(game_hasher);
        let game_proposal_hasher = RandomState::new();
        let game_proposals: HashMap<GameId, GameProposal> = HashMap::with_hasher(game_proposal_hasher);
        let game_index = 0;
        let user_index = size + 1;

        for i in 0..size {
            users.insert(UserId(i), User::new(UserId(i), format!("User{}", i)));
        }

        MockDbState {
            users,
            games,
            game_proposals,
            game_index,
            user_index,
            admin_users: vec![UserId(0)],
        }
    }
}


