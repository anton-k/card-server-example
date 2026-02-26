pub mod server;
use crate::server::mock::new_mock_server;
use crate::server::http::run_server;

fn main() {
    let api = new_mock_server();
    /* TODO: turn it to unit tests, starting in HTTP-less mode (mock state only)

    let to_name_req = |s: &str| RegisterUserReq{ name: s.to_string() };
    let bob = api.register_user(&to_name_req("Bob"));
    let alice = api.register_user(&to_name_req("Alice"));
    let jack = api.register_user(&to_name_req("Jack"));
    let peter = api.register_user(&to_name_req("Peter"));

    let (game_id, invite) = api.init_game(&bob, 3);
    api.join_game_by_link(&alice, &invite);
    api.join_game_by_link(&jack, &invite);
    assert!(api.join_game_by_link(&peter, &invite).is_some());

    api.start_game(&bob, &game_id);
    if let Ok(view) = api.view_game(&bob, &game_id) {
        let json_view = to_string_pretty(&view).unwrap();
        api.log(format!("Bob views the game:"));
        println!("{}", json_view);
    }
*/
    /*
    let user_token_1 = UserToken("user1".to_string());
    let user_token_2 = UserToken("user2".to_string());


    println!("{:?}",db.get_games());
    db.insert_game_proposal(&user_token_1);
    db.insert_game_proposal(&user_token_2);
    println!("{:?}",db.get_games());
    println!("{:?}", Level::Ace > Level::Six);
    println!("{:?}", GameState::new(2));
    */

    let port = 3000;
    run_server(api, port);
}
