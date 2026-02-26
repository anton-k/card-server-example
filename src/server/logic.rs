use crate::server::types::api::{*};
use crate::server::types::server::{*};
use std::sync::Arc;

#[derive(Clone)]
pub struct ServerApi {
    pub db: Arc<dyn Db + 'static>,
    pub log: Arc<dyn Logger + 'static>,
}

impl ServerApi {
    pub fn new(db: Arc<dyn Db +'static>, log: Arc<dyn Logger + 'static>) -> ServerApi {
        ServerApi { db, log }
    }
}


impl ServerApi {
    pub fn log(&self, msg: String) {
        self.log.log(msg)
    }

    pub fn verify_user(&self, user: &User) -> bool {
        self.db.user_exists(&user.id) && check_token(user)
    }

    pub fn verify_admin(&self, admin: &UserId) -> bool {
        self.db.is_admin_user(admin)
    }

    pub fn access_denied<T>() -> Result<T, String> {
        Err("Access denied".to_string())
    }

    pub fn ok() -> UnitResp {
        Ok(())
    }
}

impl UserApi for ServerApi {
    fn register_user(&self, req: &RegisterUserReq) -> RegisterUserResp {
        let name = req.name.clone();
        let user_id = self.db.insert_user(name.clone());
        self.log(format!("User created: id: {}, name: {}", user_id.0, name));
        RegisterUserResp {
            user:
                User {
                    id: user_id,
                    name,
                    token: gen_token(user_id)
                }
        }
    }
    fn init_game(&self, req: &InitGameReq) -> InitGameResp {
        let game = GameProposal
            { size: req.num_of_players
            , joined_users: vec![req.user.clone()]
            };

        let game_id = self.db.insert_game_proposal(game);
        self.log(format!("{} created new game proposal: {:?}", req.user.name, game_id));
        InitGameResp { id: game_id, invite: GameInvite(game_id) }
    }

    fn join_game_by_link(&self, req: &JoinGameReq) -> UnitResp {
        let game_id = req.invite.0;
        match self.db.get_game_proposal(&game_id) {
            Some(mut proposal) => {
                if proposal.joined_users.len() < proposal.size {
                    add_user_to_proposal(&req.user, &mut proposal);
                    self.db.update_game_proposal(&game_id, &proposal);
                    self.log(format!("{} joined new game {:?}", req.user.name, game_id));
                    ServerApi::ok()
                } else {
                    Err(format!("{} failed to join. Game is already full", req.user.name))
                }
            },
            None => Err(format!("Game not found with id: {:?}", game_id))
        }
    }

    fn start_game(&self, req: &StartGameReq) -> UnitResp {
        let game_id = &req.game_id;
        if let Some(proposal) = self.db.get_game_proposal(game_id) {
            if proposal.is_complete() {
                self.db.remove_game_proposal(game_id);
                let game = Game::new(game_id, &proposal);
                self.db.insert_game(game_id, &game);
                self.log(format!("Game {:?} started with users: {:?}", game_id, proposal.get_user_names()));
                ServerApi::ok()
            } else {
                Err(format!("Game proposal is not complete, awaiting for players to join: {:?}", game_id))
            }
        } else {
            Err(format!("Game proposal not found: {:?}", &game_id))
        }
    }

    fn view_game(&self, req: &ViewGameReq) -> ViewGameResp {
        let game_id = &req.game_id;
        let user = &req.user;
        if let Some (game) = self.db.get_game(game_id) {
            if game.has_user(user) {
                if let Some(view) = game.state.get_view(user.id.to_player_id()) {
                    Ok(view)
                } else {
                  Err("Wrong user, no user with such id".to_string())
                }
            } else {
                Err("Wrong user. User does not belong to the game".to_string())
            }
        } else {
            Err("No game found".to_string())
        }
    }

    fn make_move(&self, req: &MakeMoveReq) -> Result<MakeMoveResp,String> {
        let user = &req.user;
        let game_id = &req.game_id;
        let game_move = &req.game_move;
        if let Some(mut game) = self.db.get_game(game_id) {
            let player_id = user.id.to_player_id();
            let is_ok = game.state.next(player_id, game_move.clone());
            if is_ok {
                self.db.update_game(game_id, &game);
                Ok(MakeMoveResp
                    { view: game.state.get_view(player_id).unwrap()
                    }
                )
            } else {
                Err("Move is invalid".to_string())

            }
        } else {
            Err("Game not found".to_string())
        }
    }

    fn get_game_proposals(&self, req: &GetGameProposalsReq) -> Result<GetGameProposalsResp, String> {
        let user = &req.user;
        if self.verify_user(user) {
            Ok(GetGameProposalsResp { invites: self.db.get_game_proposals()})
        } else {
            Err("User is not registered".to_string())
        }
    }
}

fn add_user_to_proposal(user: &User, proposal: &mut GameProposal) {
    proposal.joined_users.push(user.clone());
}


impl AdminApi for ServerApi {
    fn add_admin_user(&self, req: &AddAdminUserReq) -> UnitResp {
        if self.verify_admin(&req.admin.id) {
            self.db.insert_admin_user(&req.user_id);
            self.log(format!("Adds admin rights for user: {:?}", req.user_id));
            ServerApi::ok()
        } else {
            ServerApi::access_denied()
        }
    }

    fn remove_admin_user(&self, req: &RemoveAdminUserReq) -> UnitResp {
        if self.verify_admin(&req.admin.id) {
            self.db.remove_admin_user(&req.user_id);
            self.log(format!("Removes admin rights for user: {:?}", req.user_id));
            ServerApi::ok()
        } else {
            ServerApi::access_denied()
        }
    }

    fn remove_user(&self, req: &RemoveUserReq) -> UnitResp {
        let admin = &req.admin.id;
        let user_id = &req.user_id;
        if self.verify_admin(admin) {
            self.db.remove_user(user_id);
            self.log(format!("Removes user: id: {:?}", user_id));
            ServerApi::ok()
        } else {
            ServerApi::access_denied()
        }
    }

    fn end_game(&self, req: &EndGameReq) -> UnitResp {
        let admin = &req.admin.id;
        let game_id = &req.game_id;
        if self.verify_admin(admin) {
            self.db.remove_game(game_id);
            self.log(format!("Removes game: id: {:?}", game_id));
            ServerApi::ok()
        } else {
            ServerApi::access_denied()
        }
    }

}

impl Api for ServerApi {}

// TODO: make real token
pub fn gen_token(id: UserId) -> UserToken {
    UserToken(id.0.to_string())
}

// TODO: make real token
pub fn check_token(user: &User) -> bool {
    user.id.0.to_string() == user.token.0
}
