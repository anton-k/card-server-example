use serde::{Serialize, Deserialize};

pub use crate::server::types::server::{GameId, UserId, User, GameInvite};
pub use crate::server::types::game::{GameView, Move};

pub trait Api: UserApi + AdminApi {}

pub type UnitResp = Result<(), String>;

#[derive(Serialize, Deserialize)]
pub struct RegisterUserReq {
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct RegisterUserResp {
    pub user: User,
}

#[derive(Serialize, Deserialize)]
pub struct InitGameReq {
    pub user: User,
    pub num_of_players: usize,
}

#[derive(Serialize, Deserialize)]
pub struct  InitGameResp {
    pub id: GameId,
    pub invite: GameInvite
}

#[derive(Serialize, Deserialize)]
pub struct JoinGameReq {
    pub user: User,
    pub invite: GameInvite,
}

#[derive(Serialize, Deserialize)]
pub struct StartGameReq {
    pub user: User,
    pub game_id: GameId,
}

#[derive(Serialize, Deserialize)]
pub struct ViewGameReq {
    pub user: User,
    pub game_id: GameId,
}

pub type ViewGameResp = Result<GameView, String>;

#[derive(Serialize, Deserialize)]
pub struct GetGameProposalsReq {
    pub user: User
}

#[derive(Serialize, Deserialize)]
pub struct GetGameProposalsResp {
    pub invites: Vec<GameInvite>,
}

#[derive(Serialize, Deserialize)]
pub struct MakeMoveReq {
    pub user: User,
    pub game_id: GameId,
    pub game_move: Move,
}

#[derive(Serialize, Deserialize)]
pub struct MakeMoveResp {
    pub view: GameView,
}

pub trait UserApi {
    fn register_user(&self, req: &RegisterUserReq) -> RegisterUserResp;
    fn init_game(&self, req: &InitGameReq) -> InitGameResp;
    fn join_game_by_link(&self, req: &JoinGameReq) -> UnitResp;
    fn start_game(&self, req: &StartGameReq) -> UnitResp;
    fn view_game(&self, req: &ViewGameReq) -> ViewGameResp;
    fn get_game_proposals(&self, req: &GetGameProposalsReq) -> Result<GetGameProposalsResp, String>;
    fn make_move(&self, req: &MakeMoveReq) -> Result<MakeMoveResp,String>;
}


#[derive(Serialize, Deserialize)]
pub struct AddAdminUserReq {
    pub admin: User,
    pub user_id: UserId,
}

#[derive(Serialize, Deserialize)]
pub struct RemoveAdminUserReq {
    pub admin: User,
    pub user_id: UserId,
}

#[derive(Serialize, Deserialize)]
pub struct EndGameReq {
    pub admin: User,
    pub game_id: GameId,
}

#[derive(Serialize, Deserialize)]
pub struct RemoveUserReq {
    pub admin: User,
    pub user_id: UserId,
}

pub trait AdminApi {
    fn add_admin_user(&self, req: &AddAdminUserReq) -> UnitResp;
    fn remove_admin_user(&self, req: &RemoveAdminUserReq) -> UnitResp;
    fn end_game(&self, req: &EndGameReq) -> UnitResp;
    fn remove_user(&self, req: &RemoveUserReq) -> UnitResp;
}
