mod ws;

use ringue_core::{Game, GameState, MODE_ONLINE, SNAP_LEN};
use std::collections::{HashMap, VecDeque};
use std::env;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

const RECONNECT_GRACE_SECS: f32 = 6.0;

enum ServerMsg {
    Join {
        cid: u64,
        room: String,
        name: String,
        pref_role: String,
        tx: Sender<OutMsg>,
    },
    Input {
        cid: u64,
        action: u32,
        down: bool,
    },
    Emote {
        cid: u64,
        code: u8,
    },
    Leave {
        cid: u64,
    },
}

enum OutMsg {
    Text(String),
    Bin(Vec<u8>),
}

struct ClientInfo {
    cid: u64,
    name: String,
    tx: Sender<OutMsg>,
}

struct GraceHold {
    slot: u8, // 1 = p1, 2 = p2
    name: String,
    ttl: f32,
}

struct Room {
    code: String,
    game: Game,
    p1: Option<ClientInfo>,
    p2: Option<ClientInfo>,
    queue: VecDeque<ClientInfo>,
    spectators: HashMap<u64, ClientInfo>,
    holds: Vec<GraceHold>,
    reset_timer: f32,
}

impl Room {
    fn new(code: String) -> Self {
        let mut game = Game::new();
        game.set_mode(MODE_ONLINE, 0);
        Self {
            code,
            game,
            p1: None,
            p2: None,
            queue: VecDeque::new(),
            spectators: HashMap::new(),
            holds: Vec::new(),
            reset_timer: 0.0,
        }
    }

    fn all_senders(&self) -> Vec<&Sender<OutMsg>> {
        let mut out = Vec::new();
        if let Some(c) = &self.p1 {
            out.push(&c.tx);
        }
        if let Some(c) = &self.p2 {
            out.push(&c.tx);
        }
        for c in &self.queue {
            out.push(&c.tx);
        }
        for c in self.spectators.values() {
            out.push(&c.tx);
        }
        out
    }

    fn has_any_member(&self) -> bool {
        !self.all_senders().is_empty() || !self.holds.is_empty()
    }

    fn broadcast_roster(&self) {
        let p1 = self
            .p1
            .as_ref()
            .map(|c| c.name.as_str())
            .or_else(|| self.holds.iter().find(|h| h.slot == 1).map(|h| h.name.as_str()))
            .unwrap_or("");
        let p2 = self
            .p2
            .as_ref()
            .map(|c| c.name.as_str())
            .or_else(|| self.holds.iter().find(|h| h.slot == 2).map(|h| h.name.as_str()))
            .unwrap_or("");
        let q = self.queue.len();
        let total = (self.p1.is_some() as usize)
            + (self.p2.is_some() as usize)
            + q
            + self.spectators.len();
        let msg = format!(
            "{{\"t\":\"room\",\"code\":\"{}\",\"p1\":\"{}\",\"p2\":\"{}\",\"queue\":{},\"total\":{},\"proto\":3}}",
            self.code,
            escape_json(p1),
            escape_json(p2),
            q,
            total
        );
        for tx in self.all_senders() {
            let _ = tx.send(OutMsg::Text(msg.clone()));
        }
    }

    fn send_role(&self, cid: u64, role: &str, tx: &Sender<OutMsg>) {
        let _ = tx.send(OutMsg::Text(format!(
            "{{\"t\":\"role\",\"room\":\"{}\",\"cid\":{},\"role\":\"{}\",\"proto\":3}}",
            self.code, cid, role
        )));
    }

    fn slot_held(&self, slot: u8) -> bool {
        self.holds.iter().any(|h| h.slot == slot)
    }

    fn fill_slots(&mut self) {
        if self.p1.is_none() && !self.slot_held(1) {
            if let Some(next) = self.queue.pop_front() {
                self.send_role(next.cid, "p1", &next.tx);
                self.p1 = Some(next);
            }
        }
        if self.p2.is_none() && !self.slot_held(2) {
            if let Some(next) = self.queue.pop_front() {
                self.send_role(next.cid, "p2", &next.tx);
                self.p2 = Some(next);
            }
        }
        if self.p1.is_some() && self.p2.is_some() && self.game.state == GameState::Title {
            self.game.setup_bout(0, true);
        }
    }

    fn add_client(&mut self, info: ClientInfo, pref_role: &str) {
        if pref_role == "spec" {
            self.send_role(info.cid, "spec", &info.tx);
            self.spectators.insert(info.cid, info);
            self.broadcast_roster();
            return;
        }

        // Resume held slot if player reconnected within grace window!
        if let Some(pos) = self
            .holds
            .iter()
            .position(|h| h.name.eq_ignore_ascii_case(&info.name))
        {
            let h = self.holds.remove(pos);
            if h.slot == 1 && self.p1.is_none() {
                self.send_role(info.cid, "p1", &info.tx);
                self.p1 = Some(info);
                self.broadcast_roster();
                return;
            }
            if h.slot == 2 && self.p2.is_none() {
                self.send_role(info.cid, "p2", &info.tx);
                self.p2 = Some(info);
                self.broadcast_roster();
                return;
            }
        }

        if pref_role == "p1" && self.p1.is_none() && !self.slot_held(1) {
            self.send_role(info.cid, "p1", &info.tx);
            self.p1 = Some(info);
        } else if pref_role == "p2" && self.p2.is_none() && !self.slot_held(2) {
            self.send_role(info.cid, "p2", &info.tx);
            self.p2 = Some(info);
        } else if self.p1.is_none() && !self.slot_held(1) {
            self.send_role(info.cid, "p1", &info.tx);
            self.p1 = Some(info);
        } else if self.p2.is_none() && !self.slot_held(2) {
            self.send_role(info.cid, "p2", &info.tx);
            self.p2 = Some(info);
        } else {
            self.send_role(info.cid, "queue", &info.tx);
            self.queue.push_back(info);
        }
        self.fill_slots();
        self.broadcast_roster();
    }

    fn remove_client(&mut self, cid: u64) {
        let mut changed = false;
        let in_fight = matches!(
            self.game.state,
            GameState::Intro | GameState::Fight | GameState::OppDown | GameState::PlayerDown | GameState::RoundEnd
        );
        if self.p1.as_ref().map(|c| c.cid) == Some(cid) {
            if let Some(old) = self.p1.take() {
                if in_fight && self.p2.is_some() {
                    self.holds.push(GraceHold {
                        slot: 1,
                        name: old.name,
                        ttl: RECONNECT_GRACE_SECS,
                    });
                }
            }
            changed = true;
        }
        if self.p2.as_ref().map(|c| c.cid) == Some(cid) {
            if let Some(old) = self.p2.take() {
                if in_fight && self.p1.is_some() {
                    self.holds.push(GraceHold {
                        slot: 2,
                        name: old.name,
                        ttl: RECONNECT_GRACE_SECS,
                    });
                }
            }
            changed = true;
        }
        let qlen = self.queue.len();
        self.queue.retain(|c| c.cid != cid);
        if self.queue.len() != qlen {
            changed = true;
        }
        if self.spectators.remove(&cid).is_some() {
            changed = true;
        }
        if changed {
            if (self.p1.is_none() && !self.slot_held(1))
                || (self.p2.is_none() && !self.slot_held(2))
            {
                self.game.state = GameState::Title;
            }
            self.fill_slots();
            self.broadcast_roster();
        }
    }

    fn handle_input(&mut self, cid: u64, action: u32, down: bool) {
        if self.p1.as_ref().map(|c| c.cid) == Some(cid) {
            self.game.input(0, action, down);
        } else if self.p2.as_ref().map(|c| c.cid) == Some(cid) {
            self.game.input(1, action, down);
        }
    }

    fn tick(&mut self, dt: f32) {
        // Expire reconnect grace holds if player didn't come back in time
        if !self.holds.is_empty() {
            let before = self.holds.len();
            for h in self.holds.iter_mut() {
                h.ttl -= dt;
            }
            self.holds.retain(|h| h.ttl > 0.0);
            if self.holds.len() != before {
                if self.p1.is_none() || self.p2.is_none() {
                    self.game.state = GameState::Title;
                }
                self.fill_slots();
                self.broadcast_roster();
            }
        }

        if self.p1.is_some() && self.p2.is_some() {
            let sfx = self.game.tick(dt);
            let snap = self.game.pack_snapshot();
            let mut pkt = Vec::with_capacity(SNAP_LEN + 4);
            pkt.extend_from_slice(&snap);
            pkt.extend_from_slice(&sfx.to_le_bytes());
            for tx in self.all_senders() {
                let _ = tx.send(OutMsg::Bin(pkt.clone()));
            }

            if matches!(
                self.game.state,
                GameState::WinBout | GameState::Champion | GameState::GameOver
            ) {
                if self.reset_timer == 0.0 {
                    let p2_won = self.game.state == GameState::GameOver;
                    let n1 = self.p1.as_ref().map(|c| c.name.as_str()).unwrap_or("P1");
                    let n2 = self.p2.as_ref().map(|c| c.name.as_str()).unwrap_or("P2");
                    let (winner, loser) = if p2_won { (n2, n1) } else { (n1, n2) };
                    let reason = if self.game.round_time <= 0.0 {
                        "DECISAO"
                    } else {
                        "KO"
                    };
                    let ev = format!(
                        "{{\"t\":\"match_end\",\"room\":\"{}\",\"winner\":\"{}\",\"loser\":\"{}\",\"reason\":\"{}\",\"score\":{}}}",
                        self.code,
                        escape_json(winner),
                        escape_json(loser),
                        reason,
                        self.game.score
                    );
                    for tx in self.all_senders() {
                        let _ = tx.send(OutMsg::Text(ev.clone()));
                    }
                }
                self.reset_timer += dt;
                if self.reset_timer >= 3.5 {
                    self.reset_timer = 0.0;
                    let p2_won = self.game.state == GameState::GameOver;
                    if !self.queue.is_empty() {
                        if p2_won {
                            if let Some(old_p1) = self.p1.take() {
                                self.send_role(old_p1.cid, "queue", &old_p1.tx);
                                self.queue.push_back(old_p1);
                            }
                            if let Some(winner) = self.p2.take() {
                                self.send_role(winner.cid, "p1", &winner.tx);
                                self.p1 = Some(winner);
                            }
                        } else if let Some(old_p2) = self.p2.take() {
                            self.send_role(old_p2.cid, "queue", &old_p2.tx);
                            self.queue.push_back(old_p2);
                        }
                        self.fill_slots();
                        self.broadcast_roster();
                    }
                    self.game.setup_bout(0, true);
                }
            } else {
                self.reset_timer = 0.0;
            }
        }
    }
}

fn escape_json(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '"' && *c != '\\' && !c.is_control())
        .take(18)
        .collect()
}

fn json_str<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let idx = s.find(&needle)? + needle.len();
    let rest = s[idx..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn json_u64(s: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{}\"", key);
    let idx = s.find(&needle)? + needle.len();
    let rest = s[idx..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse::<u64>().ok()
}

fn json_u32(s: &str, key: &str) -> Option<u32> {
    json_u64(s, key).map(|v| v as u32)
}

fn room_loop(rx: Receiver<ServerMsg>) {
    let mut rooms: HashMap<String, Room> = HashMap::new();
    let mut client_room: HashMap<u64, String> = HashMap::new();
    let tick_dur = Duration::from_nanos(16_666_667); // 60 Hz authoritative server
    let mut last = Instant::now();
    let mut next_tick = last + tick_dur;

    loop {
        while let Ok(msg) = rx.try_recv() {
            match msg {
                ServerMsg::Join {
                    cid,
                    room,
                    name,
                    pref_role,
                    tx,
                } => {
                    let code = room
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric())
                        .take(6)
                        .collect::<String>()
                        .to_ascii_uppercase();
                    let code = if code.is_empty() {
                        "RING".to_string()
                    } else {
                        code
                    };
                    if let Some(prev) = client_room.remove(&cid) {
                        if let Some(r) = rooms.get_mut(&prev) {
                            r.remove_client(cid);
                        }
                    }
                    client_room.insert(cid, code.clone());
                    let r = rooms.entry(code.clone()).or_insert_with(|| Room::new(code));
                    r.add_client(ClientInfo { cid, name, tx }, &pref_role);
                }
                ServerMsg::Input { cid, action, down } => {
                    if let Some(code) = client_room.get(&cid) {
                        if let Some(r) = rooms.get_mut(code) {
                            r.handle_input(cid, action, down);
                        }
                    }
                }
                ServerMsg::Emote { cid, code: ecode } => {
                    if let Some(code) = client_room.get(&cid) {
                        if let Some(r) = rooms.get_mut(code) {
                            r.game.trigger_emote(ecode);
                            let msg = format!("{{\"t\":\"emote\",\"e\":{}}}", ecode);
                            for tx in r.all_senders() {
                                let _ = tx.send(OutMsg::Text(msg.clone()));
                            }
                        }
                    }
                }
                ServerMsg::Leave { cid } => {
                    if let Some(code) = client_room.remove(&cid) {
                        let empty = if let Some(r) = rooms.get_mut(&code) {
                            r.remove_client(cid);
                            !r.has_any_member()
                        } else {
                            false
                        };
                        if empty {
                            rooms.remove(&code);
                        }
                    }
                }
            }
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().clamp(0.001, 0.05);
        last = now;

        let mut expired_rooms = Vec::new();
        for (code, room) in rooms.iter_mut() {
            room.tick(dt);
            if !room.has_any_member() {
                expired_rooms.push(code.clone());
            }
        }
        for code in expired_rooms {
            rooms.remove(&code);
        }

        let now = Instant::now();
        if now < next_tick {
            thread::sleep(next_tick - now);
        }
        next_tick += tick_dur;
        if next_tick < now {
            next_tick = now + tick_dur;
        }
    }
}

fn handle_client(cid: u64, mut stream: TcpStream, server_tx: Sender<ServerMsg>) {
    if ws::perform_handshake(&mut stream).is_err() {
        return;
    }
    let _ = stream.set_read_timeout(Some(Duration::from_millis(20)));
    let (out_tx, out_rx) = mpsc::channel::<OutMsg>();
    let mut joined = false;

    loop {
        while let Ok(out) = out_rx.try_recv() {
            let res = match out {
                OutMsg::Text(s) => ws::write_text(&mut stream, &s),
                OutMsg::Bin(b) => ws::write_binary(&mut stream, &b),
            };
            if res.is_err() {
                let _ = server_tx.send(ServerMsg::Leave { cid });
                return;
            }
        }

        match ws::read_frame(&mut stream) {
            Ok(Some(ws::WsFrame::Text(txt))) => {
                let t = json_str(&txt, "t").unwrap_or("");
                match t {
                    "join" => {
                        let room = json_str(&txt, "room").unwrap_or("RING").to_string();
                        let name = json_str(&txt, "name").unwrap_or("BOXEADOR").to_string();
                        let pref_role = json_str(&txt, "role").unwrap_or("").to_ascii_lowercase();
                        joined = true;
                        let _ = server_tx.send(ServerMsg::Join {
                            cid,
                            room,
                            name,
                            pref_role,
                            tx: out_tx.clone(),
                        });
                    }
                    "input" if joined => {
                        let action = json_u32(&txt, "a").unwrap_or(0);
                        let down = json_u32(&txt, "d").unwrap_or(1) != 0;
                        let _ = server_tx.send(ServerMsg::Input { cid, action, down });
                    }
                    "emote" if joined => {
                        let code = json_u32(&txt, "e").unwrap_or(1) as u8;
                        let _ = server_tx.send(ServerMsg::Emote { cid, code });
                    }
                    "ping" => {
                        let ts = json_u64(&txt, "ts").unwrap_or(0);
                        let _ = ws::write_text(&mut stream, &format!("{{\"t\":\"pong\",\"ts\":{}}}", ts));
                    }
                    _ => {}
                }
            }
            Ok(Some(ws::WsFrame::Ping(p))) => {
                let _ = ws::write_frame(&mut stream, 0xA, &p);
            }
            Ok(Some(ws::WsFrame::Close)) => {
                break;
            }
            Ok(None) => {}
            Err(_) => {
                break;
            }
        }
    }

    let _ = server_tx.send(ServerMsg::Leave { cid });
}

fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).expect("bind failed");
    println!("Ringue 8-Bit multiplayer server v3 ouvindo em ws://{}", addr);

    let (tx, rx) = mpsc::channel::<ServerMsg>();
    thread::spawn(move || room_loop(rx));

    let mut next_cid: u64 = 1;
    for incoming in listener.incoming() {
        if let Ok(stream) = incoming {
            let cid = next_cid;
            next_cid += 1;
            let tx_c = tx.clone();
            thread::spawn(move || handle_client(cid, stream, tx_c));
        }
    }
}
