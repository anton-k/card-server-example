// Game logic
use std::collections::VecDeque;
use std::time::{Instant, Duration};
use rand::seq::SliceRandom;
use rand::rngs::ThreadRng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

static LEVELS: [Level; 9] =
    [Level::Ace, Level::King, Level::Queen, Level::Jack, Level::Ten, Level::Nine, Level::Eight, Level::Seven, Level::Six];

static SUITS: [Suit; 4] =
    [Suit::Hearts, Suit::Diamonds, Suit::Clubs, Suit::Spades];


#[derive(Debug, Clone)]
pub struct Deck {
    cards: VecDeque<Card>,
    bottom_card: Card,
}

impl Default for Deck {
    fn default() -> Self {
        let mut cards = get_all_cards_ordered();
        cards.shuffle(&mut ThreadRng::default());
        let bottom_card = cards[35];
        Deck { cards: VecDeque::from(cards), bottom_card }
    }
}

impl Deck {
    pub fn deal_cards(&mut self, players: usize) -> Vec<HandState> {
        let mut res = Vec::with_capacity(players);
        for _ in 0..players {
            res.push(HandState::default());
        }

        for _ in 0..6 {
            for j in 0..players {
                match self.cards.pop_front() {
                    Some(card) => res[j].cards.push(card),
                    None => return res,
                }
            }
        }
        res
    }

    pub fn pop(&mut self) -> Option<Card> {
        self.cards.pop_front()
   }
}

fn get_all_cards_ordered() -> Vec<Card> {
    let mut res = Vec::with_capacity(36);
    for suit in &SUITS {
        for level in &LEVELS {
            res.push(Card::new(*suit, *level));
        }
    }
    res
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum RoundStage {
    OneToOne, // first stage when first attacker makes moves
    OneToMany { turn: usize }, // second stage when other attackers join
}

#[derive(Debug, Clone)]
pub struct GameRoundState {
    stage: RoundStage,
    turn: usize,
    round_count: usize,
    is_attack: bool,
}

impl GameRoundState {
    pub fn new(stage: RoundStage, turn: usize) -> Self {
        GameRoundState { stage, turn, round_count: 0, is_attack: true }
    }

    pub fn shift_turn(&mut self, max_size: usize) {
        self.turn = (self.turn + 1) % max_size;
        self.stage = RoundStage::OneToOne;
    }

    pub fn shift_turn_to(&mut self, index: usize) {
        self.turn = index;
        self.stage = RoundStage::OneToOne;
    }

    pub fn is_first(&self) -> bool {
        self.round_count == 0
    }
}

#[derive(Debug, Copy, Clone, Hash, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct PlayerId(pub usize);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    id: PlayerId,
    hand: HandState,
}

#[derive(Debug, Clone)]
pub struct GameState {
    users: Vec<Player>,
    deck: Deck,
    table: TableState,
    round: GameRoundState,
    winners: Vec<PlayerId>,
    losers: Vec<PlayerId>,
    last_move_time: Instant,
}

impl GameState {
    pub fn new(player_ids: &[PlayerId]) -> Self {
        let player_size = player_ids.len();
        let mut deck = Deck::default();
        let users_card_hands = deck.deal_cards(player_size);
        let mut players = Vec::with_capacity(users_card_hands.len());
        for (i, hand) in users_card_hands.iter().enumerate() {
            players.push(Player { id: player_ids[i], hand: hand.clone() });
        }
        let now = Instant::now();

        GameState {
            users: players,
            deck,
            table: TableState::default(),
            round: GameRoundState::new(RoundStage::OneToOne, 0),
            winners: vec![],
            losers: vec![],
            last_move_time: now,
        }
    }

    fn get_player_by_id(&self, id: PlayerId) -> Option<Player> {
        for p in self.users.iter() {
            if p.id == id {
                return Some(p.clone());
            }
        }
        None
    }

    fn game_is_over(&self) -> bool {
        self.users.len() < 2
    }

    pub fn get_view(&self, player_id: PlayerId) -> Option<GameView> {
        let player = self.get_player_by_id(player_id)?;

        Some(GameView {
            player_id,
            bottom_card: self.deck.bottom_card,
            table: self.table.clone(),
            hand: player.hand.clone(),
            num_of_cards: self.users.iter().map(|v| { (v.id, v.hand.cards.len() as u8) }).collect(),
        })
    }

    pub fn next(&mut self, user: PlayerId, user_move: Move) -> bool {
        if self.game_is_over() { return false; }
        match user_move {
            Move::CardMove { card } => self.next_card_move(user, card),
            Move::CardAttack { cards } => self.next_card_attack(user, &cards),
            Move::CardDefend { cards } => self.next_card_defend(user, &cards),
            Move::TakeCards => self.next_take_cards(user),
            Move::Pass => self.next_pass(user),
            Move::Resign => self.next_resign(user),
        }
    }

    fn next_card_move(&mut self, user: PlayerId, card: Card) -> bool {
        if self.next_card_move_is_legal(user, &card) {
            self.apply_card_move(user, &card);
            true
        } else {
            false
        }
    }

    fn next_card_attack(&mut self, user: PlayerId, cards: &[Card]) -> bool {
        if self.next_card_attack_is_legal(user, cards) {
            self.apply_card_attack(user, cards);
            true
        } else {
            false
        }
    }

    fn next_take_cards(&mut self, user: PlayerId) -> bool {
        if self.next_take_cards_is_legal(user) {
            self.apply_take_cards(user);
            true
        } else {
            false
        }
    }

    fn next_card_defend(&mut self, user: PlayerId, cards: &[CardPair]) -> bool {
        if self.next_card_defend_is_legal(user, cards) {
            self.apply_card_defend(user, cards);
            true
        } else {
            false
        }
    }

    fn next_pass(&mut self, user: PlayerId) -> bool {
        if self.next_pass_is_legal(user) {
            self.apply_pass(user);
            true
        } else {
            false
        }
    }

    fn next_resign(&mut self, user: PlayerId) -> bool {
        if self.next_resign_is_legal(user) {
            self.apply_resign(user);
            true
        } else {
            false
        }
    }

    fn is_attacker(&self, index: usize) -> bool {
        self.round.turn == index
    }

    fn is_defender(&self, index: usize) -> bool {
        (self.round.turn + 1) % self.users.len() == index
    }

    fn is_one_to_one(&self) -> bool {
        self.round.stage == RoundStage::OneToOne
    }

    fn is_attack_stage(&self) -> bool {
        self.round.is_attack
    }

    fn is_defence_stage(&self) -> bool {
        !self.round.is_attack
    }

    fn is_one_to_many(&self) -> bool {
        matches!(self.round.stage, RoundStage::OneToMany { turn: _ })
    }

    fn next_pass_is_legal(&self, user: PlayerId) -> bool {
        match GameState::find_player_index(&self.users, user) {
            Some(user_index) => {
                    if self.is_attacker(user_index) {
                        self.is_one_to_one()
                    } else if self.is_defender(user_index) {
                        self.last_move_time.elapsed() > Duration::from_secs(60) && self.is_one_to_many()
                    } else {
                        self.round.stage == RoundStage::OneToMany{ turn: user_index }
                    }
                },
            None => false,
        }
    }

    // player can resign at any time at any turn
    fn next_resign_is_legal(&mut self, _user: PlayerId) -> bool {
        true
    }

    // Card move is legal if round is not first and there are no defended cards only attackers
    // and player is defender and card level equals the level of attack cards
    // and player has this card in the hand
    fn next_card_move_is_legal(&self, player_id: PlayerId, card: &Card) -> bool {
        match GameState::find_player_index(&self.users, player_id) {
            Some(player_index) => {
                !self.round.is_first()
                    && self.is_defender(player_index)
                    && self.is_defence_stage()
                    && self.no_defended_cards()
                    && self.all_attack_cards_has_level(card.level)
                    && self.users[player_index].hand.cards.contains(card)
            },
            None => false,
        }
    }

    fn no_defended_cards(&self) -> bool {
        self.table.matched_pairs.is_empty()
    }

    fn all_attack_cards_has_level(&self, level: Level) -> bool {
        !self.table.active_cards.is_empty()
            && self.table.active_cards.iter().all(|&x| x.level == level)
    }

    // On apply move of the card we shift turn to the next player (who moved)
    // and add card to the table, also set the round to defence stage
    fn apply_card_move(&mut self, player_id: PlayerId, card: &Card) {
        self.round.is_attack = false;
        self.table.active_cards.push(*card);
        self.shift_turn();
        self.remove_cards_for_player(player_id, &[*card]);
    }

    // Card attack is legal if player is attack and it is attack stage
    // and either table is empty of cards or if some cards are on the table then
    // level of attack cards should be the same as on some of on table and
    // number of attack cards does not exceed 6
    fn next_card_attack_is_legal(&self, player_id: PlayerId, cards: &[Card]) -> bool {
        match GameState::find_player_index(&self.users, player_id) {
            Some(player_index) => {
                self.is_attacker(player_index)
                    && self.is_attack_stage()
                    && self.size_of_attack() + cards.len() <= 6
                    && !cards.is_empty()
                    && Card::have_same_level(cards)
                    && (self.table_is_empty() || self.has_level(cards[0].level))
                    && cards.iter().all(|&card| self.users[player_index].hand.cards.contains(&card))
            },
            None => false,
        }
    }

    fn size_of_attack(&self) -> usize {
        self.table.active_cards.len() + self.table.matched_pairs.len()
    }

    fn table_is_empty(&self) -> bool {
        self.table.active_cards.is_empty() && self.table.matched_pairs.is_empty()
    }

    fn has_level(&self, level: Level) -> bool {
        self.table.active_cards.iter().any(|&card| card.level == level)
            || self.table.matched_pairs.iter().any(|pair| pair.defence.level == level || pair.attack.level == level)
    }

    fn set_defence(&mut self) {
        self.round.is_attack = false;
    }

    fn set_attack(&mut self) {
        self.round.is_attack = true;
    }

    // On attack we add cards to the table and set round to defence
    // and remove attack card from user hand
    fn apply_card_attack(&mut self, player_id: PlayerId, cards: &[Card]) {
        self.set_defence();
        for v in cards.iter() {
            self.table.active_cards.push(*v);
        }
        self.remove_cards_for_player(player_id, cards);
    }

    fn remove_cards_for_player(&mut self, player_id: PlayerId, cards: &[Card]) {
        for user in self.users.iter_mut() {
            if user.id == player_id {
                user.hand.cards.retain(|&card| !cards.contains(&card));
            }
        }
    }

    // Card defendce is legal if player is defender and card pair bases are coherent
    // with table state and all pairs are valid matches
    // and all defence cards are present in the player's hand
    fn next_card_defend_is_legal(&self, player_id: PlayerId, cards: &[CardPair]) -> bool {
        match GameState::find_player_index(&self.users, player_id) {
            Some(player_index) => {
                self.is_defender(player_index)
                    && self.is_defence_stage()
                    && !cards.is_empty()
                    && cards.iter().all(
                        |&card|
                            self.is_attack_card(card.attack)
                            && card.is_valid_defence(self.get_trump())
                            && self.users[player_index].hand.cards.contains(&card.defence))


            },
            None => false,
        }
    }

    fn get_trump(&self) -> Suit {
        self.deck.bottom_card.suit
    }

    fn is_attack_card(&self, expected_card: Card) -> bool {
        self.table.active_cards.contains(&expected_card)
    }

    // Remove cards from the hand
    // add pairs to the table
    fn apply_card_defend(&mut self, player_id: PlayerId, pairs: &[CardPair]) {
        let mut cards_to_remove = Vec::with_capacity(pairs.len());
        for pair in pairs.iter() {
            self.table.matched_pairs.push(*pair);
            cards_to_remove.push(pair.defence);
        }
        self.remove_cards_for_player(player_id, &cards_to_remove);
    }

    // take cards is legal if player is defender and it's defence stage and
    // and there are some undefended cards on table
    fn next_take_cards_is_legal(&self, player_id: PlayerId) -> bool {
        match GameState::find_player_index(&self.users, player_id) {
            Some(player_index) => {
                self.is_defender(player_index)
                    && self.is_defence_stage()
                    && !self.table.active_cards.is_empty()
            },
            None => false,
        }
    }

    // All cards on the table go to the player hand
    // and turn shifts to the next player after the current player (so turn shifts twice)
    fn apply_take_cards(&mut self, player_id: PlayerId) {
        if let Some(player_index) = GameState::find_player_index(&self.users, player_id) {
            for card in self.table.active_cards.iter() {
                self.users[player_index].hand.cards.push(*card)
            }
            for pair in self.table.matched_pairs.iter() {
                self.users[player_index].hand.cards.push(pair.defence);
                self.users[player_index].hand.cards.push(pair.attack);
            }
            self.shift_turn();
            self.shift_turn();
            self.set_attack()
        }
    }

    // Why it is never used?
    fn _next_one_to_many_round(&mut self) {
        match self.round.stage {
            RoundStage::OneToOne => self.process_end_of_round(),
            RoundStage::OneToMany { turn } => {
                let next_turn = (turn + 1) % self.users.len();
                if next_turn == self.round.turn || next_turn == (self.round.turn + 1) % self.users.len() {
                    self.process_end_of_round();
                } else {
                    self.round.stage = RoundStage::OneToMany { turn: next_turn };
                }
            }
        }
    }

    fn apply_pass(&mut self, user_id: PlayerId) {
        if let Some(user_index) = GameState::find_player_index(&self.users, user_id) {
            if self.is_attacker(user_index) {
                self.round.stage = RoundStage::OneToMany{ turn: (self.round.turn + 2) % self.users.len()};
            } else if self.is_defender(user_index) {
                self.process_end_of_round();
            }
        }
    }

    fn apply_resign(&mut self, player_id: PlayerId) {

        GameState::move_player_to_losers(&mut self.users, player_id, &mut self.losers);
        if self.only_one_player_left() {
            self.winners.push(self.users[0].id);
            self.users.remove(0);
        } else {
            self.process_end_of_round();
        }
    }

    fn move_player_to_losers(users: &mut Vec<Player>, player_id: PlayerId, losers: &mut Vec<PlayerId>) {
        let index_opt = GameState::find_player_index(users, player_id);
        if let Some(index) = index_opt {
            losers.push(player_id);
            users.remove(index);
        }
    }

    fn move_player_to_winners(users: &mut Vec<Player>, player_id: PlayerId, winners: &mut Vec<PlayerId>) {
        let index_opt = GameState::find_player_index(users, player_id);
        if let Some(index) = index_opt {
            winners.push(player_id);
            users.remove(index);
        }
    }


    fn find_player_index(users: &[Player], player_id: PlayerId) -> Option<usize> {
        for (index, p) in users.iter().enumerate() {
            if p.id == player_id {
                return Some(index);
            }
        }
        None
    }

    // deal cards, shift turn, if no cards left for some players
    // move them to winners
    fn process_end_of_round(&mut self) {
        self.deal_cards();
        if self.deck.cards.is_empty() {
            if let Some(turn_index) = GameState::check_winners(&mut self.users, &mut self.winners, self.round.turn) {
                self.shift_turn_to(turn_index);
            }
        } else {
            self.shift_turn();
        }
        self.update_last_move_time();
    }

    fn update_last_move_time(&mut self) {
        self.last_move_time = Instant::now();
    }

    fn only_one_player_left(&self) -> bool {
        self.users.len() == 1
    }

    fn count_cards_needed(users: &[Player]) -> u64 {
        let mut res = 0;
        for user in users.iter() {
            res += (6 - user.hand.cards.len().min(6)) as u64;
        }
        res
    }

    fn give_card_to_user(users: &mut [Player], card: Card, give_card_user_index: usize) -> usize {
        let mut next_card_user_index = give_card_user_index % users.len();

        for _ in 0..users.len() {
            if users[next_card_user_index].hand.cards.len() < 6 {
                users[next_card_user_index].hand.cards.push(card);
                break;
            } else {
                next_card_user_index = (next_card_user_index + 1) % users.len()
            }
        }
        (next_card_user_index + 1) % users.len()
    }

    fn deal_cards(&mut self) {
        if self.deck.cards.is_empty() { return; }

        let num_of_cards = GameState::count_cards_needed(&self.users);
        let mut give_card_user_index = self.round.turn;

        for _ in 0..num_of_cards {
            if let Some(card) = self.deck.pop() {
                give_card_user_index = GameState::give_card_to_user(&mut self.users, card, give_card_user_index);
            }
        }
    }

    fn shift_turn(&mut self) {
        self.round.shift_turn(self.users.len());
    }

    fn shift_turn_to(&mut self, index: usize) {
        self.round.shift_turn_to(index);
    }

    fn check_winners(users: &mut Vec<Player>, self_winners: &mut Vec<PlayerId>, current_turn: usize) -> Option<usize> {
        let mut winners = vec![];
        let mut is_winner = vec![false; users.len()];
        for i in 0..users.len() {
            if users[i].hand.cards.is_empty() {
                winners.push(users[i].id);
                is_winner[i] = true;
            }
        }
        let mut res_turn = (current_turn + 1) % users.len();
        for _ in 0..users.len() {
            if !(is_winner[res_turn]) {
                break;
            } else {
                res_turn = (res_turn + 1) % users.len();
            }
        }
        let turn_user_id = users[res_turn].id;

        for winner in winners.iter() {
           GameState::move_player_to_winners(users, *winner, self_winners);
        }

        if users.is_empty() {
            None
        } else {
            GameState::find_player_index(users, turn_user_id)
        }
    }

}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HandState {
    cards: Vec<Card>
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TableState {
    matched_pairs: Vec<CardPair>,
    active_cards: Vec<Card>
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub struct CardPair {
    attack: Card,
    defence: Card,
}

impl CardPair {

    pub fn is_valid_defence(&self, trump: Suit) -> bool {
        if self.attack.suit == self.defence.suit {
            self.attack.level < self.defence.level
        } else {
            self.defence.suit == trump
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameView {
    pub player_id: PlayerId,
    pub bottom_card: Card,
    pub table: TableState,
    pub hand: HandState,
    pub num_of_cards: HashMap<PlayerId, u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Move {
    Resign,
    Pass,
    TakeCards,
    CardMove { card: Card },
    CardDefend { cards: Vec<CardPair> },
    CardAttack { cards: Vec<Card> },
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Suit {
    Hearts, Diamonds, Clubs, Spades
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Level {
    Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Card {
    suit: Suit,
    level: Level,
}

impl Card {
    pub fn new(suit: Suit, level: Level) -> Self {
        Card { suit, level }
    }

    fn is_trump(&self, trump: &Suit) -> bool {
        self.suit == *trump
    }

    fn same_suit(&self, other: &Card) -> bool {
        self.suit == other.suit
    }

    pub fn beats(&self, trump: &Suit, other: &Card) -> bool {
        if self.is_trump(trump) && !other.is_trump(trump) {
            return true;
        }

        self.same_suit(other) && self.level > other.level
    }

    pub fn have_same_level(cards: &[Card]) -> bool {
        if cards.is_empty() {
            false
        } else {
            let level = cards[0].level;
            cards.len() == 1 || cards.iter().all(|&card| card.level == level)
        }
    }
}
