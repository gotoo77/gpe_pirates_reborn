//! Autonomous merchant traffic: three NPC ships follow verified waypoint
//! routes between the three ports, load lots from one port and unload them at
//! the next using collision checks and the existing Economy.
use crate::{
    economy::{Economy, GOODS},
    navigation::{HEADINGS, PORTS, SCALE, blocked_segment},
};
use std::collections::VecDeque;

pub const NPC_SPEED: u32 = 6000; // hundredths of world units per second: 60 u/s
pub const ARRIVAL_RADIUS: i64 = 8 * SCALE;
pub const WAYPOINT_RADIUS: i64 = 6 * SCALE;
pub const DWELL_TICKS: u32 = 240;
pub const CARGO_LOT: u8 = 4;
pub const MAX_EVENTS: usize = 16;
/// Port specialties: Port-Brise sugar, Port-Phare wood, Port-Anse tools.
pub const SPECIALTY: [usize; 3] = [0, 1, 2];
pub const TICK_MILLIS: i64 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcState {
    Docked,
    Sailing,
    Delivering,
}

impl NpcState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Docked => "À QUAI",
            Self::Sailing => "EN ROUTE",
            Self::Delivering => "LIVRAISON",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrafficEventKind {
    Departure,
    Delivery,
    PortFull,
    Shortage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrafficEvent {
    pub day: u64,
    pub kind: TrafficEventKind,
    pub port: usize,
    pub good: usize,
    pub quantity: u8,
    pub ship: &'static str,
    pub stock_after: u8,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpcShip {
    pub name: &'static str,
    pub origin: usize,
    pub destination: usize,
    pub good: usize,
    pub cargo: u8,
    pub capacity: u8,
    pub position: [i64; 2],
    pub remainder: [i64; 2],
    pub heading: u8,
    pub sails: bool,
    pub state: NpcState,
    pub dwell_ticks: u32,
    waypoints: Vec<[i64; 2]>,
    next_waypoint: usize,
    waiting_for_space: bool,
    waiting_for_stock: bool,
    blocked_ticks: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Traffic {
    pub ships: Vec<NpcShip>,
    pub events: VecDeque<TrafficEvent>,
}

/// Verified waypoint route between two ports, in world units.
/// Every leg is checked by `traffic_routes_never_cross_land`.
pub fn route_between(from: usize, to: usize) -> Vec<[i64; 2]> {
    let start = PORTS[from].position;
    let end = PORTS[to].position;
    match (from, to) {
        (0, 1) => vec![start, [560, 560], [1000, 560], end],
        (1, 0) => vec![start, [1000, 560], [560, 560], end],
        (1, 2) | (2, 1) => vec![start, [1000, 560], end],
        _ => vec![start, end],
    }
}

fn waypoints(from: usize, to: usize) -> Vec<[i64; 2]> {
    route_between(from, to)
        .into_iter()
        .skip(1)
        .map(|point| [point[0] * SCALE, point[1] * SCALE])
        .collect()
}

fn heading_towards(from: [i64; 2], to: [i64; 2]) -> u8 {
    let delta = [to[0] - from[0], to[1] - from[1]];
    HEADINGS
        .iter()
        .enumerate()
        .max_by_key(|(_, heading)| heading[0] * delta[0] + heading[1] * delta[1])
        .map_or(0, |(index, _)| index as u8)
}

impl TrafficEvent {
    fn new(
        economy: &Economy,
        kind: TrafficEventKind,
        port: usize,
        good: usize,
        quantity: u8,
        ship: &'static str,
        stock_after: u8,
    ) -> Self {
        let text = match kind {
            TrafficEventKind::Departure => format!(
                "{ship} quitte {} avec {quantity} {} (stock du port : {stock_after}).",
                PORTS[port].name, GOODS[good]
            ),
            TrafficEventKind::Delivery => format!(
                "{ship} livre {quantity} {} à {} (stock : {stock_after}).",
                GOODS[good], PORTS[port].name
            ),
            TrafficEventKind::PortFull => format!(
                "{ship} attend à {} : stock plein pour {} ({stock_after}/40).",
                PORTS[port].name, GOODS[good]
            ),
            TrafficEventKind::Shortage => format!(
                "{ship} attend à {} : pas assez de {} à charger.",
                PORTS[port].name, GOODS[good]
            ),
        };
        Self {
            day: economy.day(),
            kind,
            port,
            good,
            quantity,
            ship,
            stock_after,
            text,
        }
    }
}

fn push_event(events: &mut VecDeque<TrafficEvent>, event: TrafficEvent) {
    if events.len() >= MAX_EVENTS {
        events.pop_front();
    }
    events.push_back(event);
}

impl NpcShip {
    fn heading_to_current_waypoint(&mut self) {
        if let Some(&target) = self.waypoints.get(self.next_waypoint) {
            self.heading = heading_towards(self.position, target);
        }
    }

    fn tick(&mut self, economy: &mut Economy, events: &mut VecDeque<TrafficEvent>) {
        match self.state {
            NpcState::Delivering => {
                match economy.npc_unload(self.destination, self.good, self.cargo) {
                    Ok(()) => {
                        let stock = economy
                            .stock(self.destination, self.good)
                            .unwrap_or_default();
                        push_event(
                            events,
                            TrafficEvent::new(
                                economy,
                                TrafficEventKind::Delivery,
                                self.destination,
                                self.good,
                                self.cargo,
                                self.name,
                                stock,
                            ),
                        );
                        self.cargo = 0;
                        self.origin = self.destination;
                        self.state = NpcState::Docked;
                        self.dwell_ticks = DWELL_TICKS;
                        self.sails = false;
                        self.waiting_for_space = false;
                    }
                    Err(_) => {
                        if !self.waiting_for_space {
                            self.waiting_for_space = true;
                            let stock = economy
                                .stock(self.destination, self.good)
                                .unwrap_or_default();
                            push_event(
                                events,
                                TrafficEvent::new(
                                    economy,
                                    TrafficEventKind::PortFull,
                                    self.destination,
                                    self.good,
                                    self.cargo,
                                    self.name,
                                    stock,
                                ),
                            );
                        }
                    }
                }
            }
            NpcState::Docked => {
                if self.dwell_ticks > 0 {
                    self.dwell_ticks -= 1;
                    return;
                }
                let good = SPECIALTY[self.origin];
                match economy.npc_load(self.origin, good, self.capacity) {
                    Ok(()) => {
                        let stock = economy.stock(self.origin, good).unwrap_or_default();
                        self.good = good;
                        self.cargo = self.capacity;
                        self.destination = (self.origin + 1) % PORTS.len();
                        self.waypoints = waypoints(self.origin, self.destination);
                        self.next_waypoint = 0;
                        self.state = NpcState::Sailing;
                        self.sails = true;
                        self.remainder = [0, 0];
                        self.blocked_ticks = 0;
                        self.waiting_for_stock = false;
                        self.heading_to_current_waypoint();
                        push_event(
                            events,
                            TrafficEvent::new(
                                economy,
                                TrafficEventKind::Departure,
                                self.origin,
                                good,
                                self.cargo,
                                self.name,
                                stock,
                            ),
                        );
                    }
                    Err(_) => {
                        if !self.waiting_for_stock {
                            self.waiting_for_stock = true;
                            let stock = economy.stock(self.origin, good).unwrap_or_default();
                            push_event(
                                events,
                                TrafficEvent::new(
                                    economy,
                                    TrafficEventKind::Shortage,
                                    self.origin,
                                    good,
                                    self.capacity,
                                    self.name,
                                    stock,
                                ),
                            );
                        }
                        self.dwell_ticks = 60;
                    }
                }
            }
            NpcState::Sailing => {
                let Some(&target) = self.waypoints.get(self.next_waypoint) else {
                    self.arrive();
                    return;
                };
                let dx = target[0] - self.position[0];
                let dy = target[1] - self.position[1];
                let final_leg = self.next_waypoint + 1 == self.waypoints.len();
                let radius = if final_leg {
                    ARRIVAL_RADIUS
                } else {
                    WAYPOINT_RADIUS
                };
                if dx * dx + dy * dy <= radius * radius {
                    if final_leg {
                        self.arrive();
                    } else {
                        self.next_waypoint += 1;
                        self.heading_to_current_waypoint();
                    }
                    return;
                }
                self.heading = heading_towards(self.position, target);
                if self.try_move() {
                    self.blocked_ticks = 0;
                } else {
                    // Bounded local detour: try the closest free adjacent headings.
                    let mut moved = false;
                    for offset in [1_i16, -1, 2, -2, 3, -3] {
                        let candidate = ((i16::from(self.heading) + offset).rem_euclid(16)) as u8;
                        self.heading = candidate;
                        if self.try_move() {
                            moved = true;
                            break;
                        }
                    }
                    if !moved {
                        self.blocked_ticks = self.blocked_ticks.saturating_add(1);
                        self.sails = self.blocked_ticks.is_multiple_of(40);
                    }
                }
            }
        }
    }

    fn arrive(&mut self) {
        self.sails = false;
        self.remainder = [0, 0];
        if self.cargo > 0 {
            self.state = NpcState::Delivering;
        } else {
            self.origin = self.destination;
            self.state = NpcState::Docked;
            self.dwell_ticks = DWELL_TICKS;
        }
    }

    fn try_move(&mut self) -> bool {
        let mut proposed = self.position;
        let mut remainder = self.remainder;
        for (axis, coordinate) in proposed.iter_mut().enumerate() {
            let numerator =
                HEADINGS[usize::from(self.heading)][axis] * i64::from(NPC_SPEED) * TICK_MILLIS
                    + remainder[axis];
            *coordinate += numerator / 100_000;
            remainder[axis] = numerator % 100_000;
        }
        if blocked_segment(self.position, proposed) {
            return false;
        }
        self.position = proposed;
        self.remainder = remainder;
        true
    }

    pub fn cargo_label(&self) -> String {
        if self.cargo == 0 {
            "vide".to_owned()
        } else {
            format!("{} {}", self.cargo, GOODS[self.good])
        }
    }
}

impl Traffic {
    /// Standard living world: two ships already at sea and one docked at Port-Phare.
    /// Initial lots are really removed from the port stocks.
    pub fn new(economy: &mut Economy) -> Self {
        let mut traffic = Self {
            ships: Vec::new(),
            events: VecDeque::new(),
        };
        if economy.npc_load(1, 1, CARGO_LOT).is_ok() {
            let mut ship = NpcShip {
                name: "La Belle-Brise",
                origin: 1,
                destination: 0,
                good: 1,
                cargo: CARGO_LOT,
                capacity: CARGO_LOT,
                position: [520 * SCALE, 470 * SCALE],
                remainder: [0, 0],
                heading: 10,
                sails: true,
                state: NpcState::Sailing,
                dwell_ticks: 0,
                waypoints: vec![[PORTS[0].position[0] * SCALE, PORTS[0].position[1] * SCALE]],
                next_waypoint: 0,
                waiting_for_space: false,
                waiting_for_stock: false,
                blocked_ticks: 0,
            };
            ship.heading_to_current_waypoint();
            let stock = economy.stock(1, 1).unwrap_or_default();
            push_event(
                &mut traffic.events,
                TrafficEvent::new(
                    economy,
                    TrafficEventKind::Departure,
                    1,
                    1,
                    CARGO_LOT,
                    ship.name,
                    stock,
                ),
            );
            traffic.ships.push(ship);
        }
        traffic.ships.push(NpcShip {
            name: "L'Étoile d'Anse",
            origin: 1,
            destination: 2,
            good: 1,
            cargo: 0,
            capacity: CARGO_LOT,
            position: [PORTS[1].position[0] * SCALE, PORTS[1].position[1] * SCALE],
            remainder: [0, 0],
            heading: 4,
            sails: false,
            state: NpcState::Docked,
            dwell_ticks: 180,
            waypoints: Vec::new(),
            next_waypoint: 0,
            waiting_for_space: false,
            waiting_for_stock: false,
            blocked_ticks: 0,
        });
        if economy.npc_load(2, 2, CARGO_LOT).is_ok() {
            let mut ship = NpcShip {
                name: "Le Vent de Phare",
                origin: 2,
                destination: 0,
                good: 2,
                cargo: CARGO_LOT,
                capacity: CARGO_LOT,
                position: [680 * SCALE, 560 * SCALE],
                remainder: [0, 0],
                heading: 10,
                sails: true,
                state: NpcState::Sailing,
                dwell_ticks: 0,
                waypoints: vec![[PORTS[0].position[0] * SCALE, PORTS[0].position[1] * SCALE]],
                next_waypoint: 0,
                waiting_for_space: false,
                waiting_for_stock: false,
                blocked_ticks: 0,
            };
            ship.heading_to_current_waypoint();
            let stock = economy.stock(2, 2).unwrap_or_default();
            push_event(
                &mut traffic.events,
                TrafficEvent::new(
                    economy,
                    TrafficEventKind::Departure,
                    2,
                    2,
                    CARGO_LOT,
                    ship.name,
                    stock,
                ),
            );
            traffic.ships.push(ship);
        }
        traffic
    }

    pub fn tick(&mut self, economy: &mut Economy) {
        let Self { ships, events } = self;
        for ship in ships {
            ship.tick(economy, events);
        }
    }

    pub fn latest_event(&self) -> Option<&TrafficEvent> {
        self.events.back()
    }

    pub fn ship(&self, name: &str) -> Option<&NpcShip> {
        self.ships.iter().find(|ship| ship.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Side;

    #[test]
    fn traffic_routes_never_cross_land() {
        for from in 0..3 {
            for to in 0..3 {
                if from == to {
                    continue;
                }
                let route = route_between(from, to);
                for pair in route.windows(2) {
                    let start = [pair[0][0] * SCALE, pair[0][1] * SCALE];
                    let end = [pair[1][0] * SCALE, pair[1][1] * SCALE];
                    for step in 0..400 {
                        let t0 = step as f64 / 400.0;
                        let t1 = (step + 1) as f64 / 400.0;
                        let p0 = [
                            (start[0] as f64 + (end[0] - start[0]) as f64 * t0) as i64,
                            (start[1] as f64 + (end[1] - start[1]) as f64 * t0) as i64,
                        ];
                        let p1 = [
                            (start[0] as f64 + (end[0] - start[0]) as f64 * t1) as i64,
                            (start[1] as f64 + (end[1] - start[1]) as f64 * t1) as i64,
                        ];
                        assert!(!blocked_segment(p0, p1), "{from}->{to} blocked at {p0:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn traffic_is_deterministic_and_conserves_stock_plus_cargo() {
        let mut a = Economy::default();
        let mut b = Economy::default();
        let mut traffic_a = Traffic::new(&mut a);
        let mut traffic_b = Traffic::new(&mut b);
        let total = |economy: &Economy, traffic: &Traffic| -> i32 {
            (0..3)
                .flat_map(|port| (0..3).map(move |good| (port, good)))
                .map(|(port, good)| i32::from(economy.stock(port, good).unwrap()))
                .sum::<i32>()
                + traffic
                    .ships
                    .iter()
                    .map(|ship| i32::from(ship.cargo))
                    .sum::<i32>()
        };
        let initial_total = total(&a, &traffic_a);
        let cash = a.cash();
        let cargo = a.cargo();
        for _ in 0..1200 {
            traffic_a.tick(&mut a);
            traffic_b.tick(&mut b);
            assert_eq!(total(&a, &traffic_a), initial_total);
            assert_eq!(a.cash(), cash);
            assert_eq!(a.cargo(), cargo);
            for port in 0..3 {
                for good in 0..3 {
                    assert!(a.stock(port, good).unwrap() <= 40);
                }
            }
            for ship in &traffic_a.ships {
                assert!(ship.cargo <= ship.capacity);
            }
        }
        assert_eq!(traffic_a, traffic_b);
        assert_eq!(a, b);
    }

    #[test]
    fn first_npc_delivers_four_wood_to_port_brise_and_moves_the_price() {
        let mut economy = Economy::default();
        let mut traffic = Traffic::new(&mut economy);
        assert_eq!(economy.stock(1, 1), Some(28));
        assert_eq!(economy.stock(2, 2), Some(28));
        assert_eq!(traffic.ships.len(), 3);
        let before_quote = economy.quote(0, 1, Side::Buy, 4).unwrap().total();
        let before_stock = economy.stock(0, 1).unwrap();
        let mut delivered = false;
        for _ in 0..400 {
            traffic.tick(&mut economy);
            delivered |= traffic
                .events
                .iter()
                .any(|event| event.kind == TrafficEventKind::Delivery);
        }
        assert!(delivered);
        assert_eq!(economy.stock(0, 1), Some(before_stock + 4));
        let after_quote = economy.quote(0, 1, Side::Buy, 4).unwrap().total();
        assert!(after_quote < before_quote);
        let event = traffic
            .events
            .iter()
            .find(|event| event.kind == TrafficEventKind::Delivery)
            .expect("delivery event");
        assert_eq!(event.port, 0);
        assert_eq!(event.good, 1);
        assert_eq!(event.quantity, 4);
        assert_eq!(event.stock_after, before_stock + 4);
        assert!(event.text.contains("livre 4 BOIS"), "{:?}", traffic.events);
    }

    #[test]
    fn a_full_destination_keeps_the_npc_cargo_intact_until_space_is_free() {
        let mut economy = Economy::default();
        economy.npc_unload(0, 1, 32).unwrap();
        assert_eq!(economy.stock(0, 1), Some(40));
        let mut traffic = Traffic::new(&mut economy);
        for _ in 0..400 {
            traffic.tick(&mut economy);
        }
        let ship = traffic.ship("La Belle-Brise").expect("ship");
        assert_eq!(ship.state, NpcState::Delivering);
        assert_eq!(ship.cargo, 4);
        assert_eq!(economy.stock(0, 1), Some(40));
        assert!(
            traffic
                .events
                .iter()
                .any(|event| event.kind == TrafficEventKind::PortFull)
        );
        // Free space by simulating a player purchase (npc_load is a real stock removal).
        economy.npc_load(0, 1, 4).unwrap();
        for _ in 0..4 {
            traffic.tick(&mut economy);
        }
        let ship = traffic.ship("La Belle-Brise").expect("ship");
        assert_eq!(ship.cargo, 0);
        assert_eq!(ship.state, NpcState::Docked);
        assert_eq!(economy.stock(0, 1), Some(40));
    }
}
