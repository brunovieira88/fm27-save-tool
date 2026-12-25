//! Moving a player to another club in the running game. A player belongs to a
//! team in four places: the player object, the contract (twice) and the
//! team's list of players. The list has a fixed size and the editor cannot
//! ask the game for memory, so a full list trades places with a longer one
//! that already exists: every list keeps exactly one owner.

use serde::{Deserialize, Serialize};

use crate::contract::{Write, DATE_LEN};

/// Counted back from the player's position ratings.
pub const PLAYER_TEAM_OFFSET: u64 = 32;
/// Lists point to the start of the player object, this far before the ratings.
pub const PLAYER_START_OFFSET: u64 = 336;
/// Counted from the position ratings, like the ones in `contract`.
pub const PLAYER_JOINED_OFFSET: u64 = 264;
pub const PLAYER_PERSON_OFFSET: u64 = 312;
pub const PLAYER_FLAGS_OFFSET: u64 = 337;
pub const FEMALE_FLAG: u8 = 0x10;

pub const TEAM_LEN: usize = 184;
/// The team's id, the same the save uses for a player's club.
pub const TEAM_ID_OFFSET: usize = 8;
const TEAM_CLUB_OFFSET: usize = 48;
const TEAM_PLAYERS_OFFSET: usize = 56;
/// 0 for a club's main team; reserve and youth teams have other values.
const TEAM_KIND_OFFSET: usize = 176;
const MAIN_TEAM: u8 = 0;
const POINTER_LEN: usize = 8;
/// The longest list seen has 104 players. More would not fit in one write.
const MAX_PLAYERS: u64 = 512;

/// Where a player is, or should be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    pub team: u64,
    /// The club's main team, also when the player is in another of its teams.
    pub contract_team: u64,
    /// The arrival date as the game stores it, in the contract and the player.
    pub contract_joined: [u8; DATE_LEN],
    pub player_joined: [u8; DATE_LEN],
}

/// A team object and its list of players.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub address: u64,
    pub vtable: Vec<u8>,
    pub club: u64,
    kind: u8,
    pub begin: u64,
    end: u64,
    capacity: u64,
    /// The whole list, including the room after its last player.
    pub buffer: Vec<u8>,
}

fn read_u64(bytes: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(bytes.get(at..at + POINTER_LEN)?.try_into().ok()?))
}

impl Team {
    /// Refuses objects whose list does not make sense. The buffer is read next.
    pub fn read(address: u64, object: &[u8]) -> Option<Self> {
        if object.len() != TEAM_LEN {
            return None;
        }
        let team = Self {
            address,
            vtable: object[..POINTER_LEN].to_vec(),
            club: read_u64(object, TEAM_CLUB_OFFSET)?,
            kind: object[TEAM_KIND_OFFSET],
            begin: read_u64(object, TEAM_PLAYERS_OFFSET)?,
            end: read_u64(object, TEAM_PLAYERS_OFFSET + POINTER_LEN)?,
            capacity: read_u64(object, TEAM_PLAYERS_OFFSET + 2 * POINTER_LEN)?,
            buffer: Vec::new(),
        };
        let ordered = team.begin <= team.end && team.end <= team.capacity;
        let aligned = [team.begin, team.end, team.capacity]
            .iter()
            .all(|pointer| pointer.is_multiple_of(POINTER_LEN as u64));
        let short = ordered && team.capacity - team.begin <= MAX_PLAYERS * POINTER_LEN as u64;
        let empty = team.begin != 0 || team.capacity == 0;
        (team.club != 0 && short && aligned && empty).then_some(team)
    }

    pub fn is_main(&self) -> bool {
        self.kind == MAIN_TEAM
    }

    pub fn count(&self) -> usize {
        (self.end - self.begin) as usize / POINTER_LEN
    }

    pub fn room(&self) -> usize {
        (self.capacity - self.begin) as usize / POINTER_LEN
    }

    pub fn players(&self) -> Vec<u64> {
        (0..self.count()).filter_map(|i| read_u64(&self.buffer, i * POINTER_LEN)).collect()
    }

    /// The writes that give this team `players`, stored in the list `buffer`
    /// has now.
    fn store(&self, players: &[u64], buffer: &Team) -> Vec<Write> {
        let new: Vec<u8> = players.iter().flat_map(|player| player.to_le_bytes()).collect();
        let list = Write {
            address: buffer.begin,
            expected: buffer.buffer[..new.len()].to_vec(),
            new,
        };
        let pointers = |begin: u64, end: u64, capacity: u64| {
            [begin, end, capacity].iter().flat_map(|pointer| pointer.to_le_bytes()).collect()
        };
        let end = buffer.begin + (players.len() * POINTER_LEN) as u64;
        let owner = Write {
            address: self.address + TEAM_PLAYERS_OFFSET as u64,
            expected: pointers(self.begin, self.end, self.capacity),
            new: pointers(buffer.begin, end, buffer.capacity),
        };
        [list, owner].into_iter().filter(|write| write.expected != write.new).collect()
    }
}

/// How the player's new team gets room for one more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Room {
    /// Its own list has a free place.
    Own,
    /// It trades lists with the team the player leaves.
    Origin,
    /// It trades lists with a third team, which stays as it was.
    Donor,
}

/// `None` when only a third team's list can make room.
pub fn room_without_donor(from: &Team, to: &Team) -> Option<Room> {
    if to.room() > to.count() {
        Some(Room::Own)
    } else if from.room() > to.count() && from.count() <= to.room() + 1 {
        Some(Room::Origin)
    } else {
        None
    }
}

/// A third team can trade lists when each fits in the other's.
pub fn can_donate(donor: &Team, to: &Team) -> bool {
    donor.room() > to.count() && donor.count() <= to.room()
}

/// The writes that take a player out of one list and put it in another.
/// Nothing when the lists do not hold what they should.
pub fn list_writes(player: u64, from: &Team, to: &Team, donor: Option<&Team>) -> Option<Vec<Write>> {
    let (mut leaving, mut joining) = (from.players(), to.players());
    if leaving.iter().filter(|&&other| other == player).count() != 1 || joining.contains(&player) {
        return None;
    }
    leaving.retain(|&other| other != player);
    joining.push(player);
    let room = room_without_donor(from, to).unwrap_or(Room::Donor);
    let writes = match (room, donor) {
        (Room::Own, _) => [from.store(&leaving, from), to.store(&joining, to)].concat(),
        (Room::Origin, _) => [from.store(&leaving, to), to.store(&joining, from)].concat(),
        (Room::Donor, Some(donor)) if can_donate(donor, to) => [
            from.store(&leaving, from),
            to.store(&joining, donor),
            donor.store(&donor.players(), to),
        ]
        .concat(),
        (Room::Donor, _) => return None,
    };
    Some(writes)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const TEAM_VTABLE: u64 = 0x1_5607_0008;

    pub fn team_object(id: u32, club: u64, kind: u8, list: [u64; 3]) -> Vec<u8> {
        let mut bytes = vec![0; TEAM_LEN];
        bytes[..8].copy_from_slice(&TEAM_VTABLE.to_le_bytes());
        bytes[TEAM_ID_OFFSET..TEAM_ID_OFFSET + 4].copy_from_slice(&id.to_le_bytes());
        bytes[TEAM_CLUB_OFFSET..TEAM_CLUB_OFFSET + 8].copy_from_slice(&club.to_le_bytes());
        bytes[TEAM_KIND_OFFSET] = kind;
        for (i, pointer) in list.into_iter().enumerate() {
            let at = TEAM_PLAYERS_OFFSET + i * 8;
            bytes[at..at + 8].copy_from_slice(&pointer.to_le_bytes());
        }
        bytes
    }

    fn team(address: u64, players: &[u64], room: usize) -> Team {
        let begin = if room == 0 { 0 } else { address + 0x1000 };
        let list = [begin, begin + players.len() as u64 * 8, begin + room as u64 * 8];
        let mut team = Team::read(address, &team_object(1, 0x99, 0, list)).unwrap();
        team.buffer = players.iter().flat_map(|player| player.to_le_bytes()).collect();
        team.buffer.resize(room * 8, 0xcc);
        team
    }

    /// Applies the writes to a copy of the teams' memory and reads them back.
    fn after(writes: &[Write], teams: &[&Team]) -> Vec<Vec<u64>> {
        let mut memory = std::collections::HashMap::new();
        for team in teams {
            let list = [team.begin, team.end, team.capacity];
            let object = team_object(1, 0x99, 0, list);
            for (start, bytes) in [(team.address, &object), (team.begin, &team.buffer)] {
                memory.extend(bytes.iter().enumerate().map(|(i, byte)| (start + i as u64, *byte)));
            }
        }
        for write in writes {
            for (i, (expected, new)) in write.expected.iter().zip(&write.new).enumerate() {
                assert_eq!(memory.insert(write.address + i as u64, *new), Some(*expected));
            }
        }
        let read = |start: u64, len: usize| -> Vec<u8> {
            (0..len as u64).map(|i| memory[&(start + i)]).collect()
        };
        let mut owners = std::collections::HashSet::new();
        teams
            .iter()
            .map(|team| {
                let mut team = Team::read(team.address, &read(team.address, TEAM_LEN)).unwrap();
                assert!(team.begin == 0 || owners.insert(team.begin), "two owners for one list");
                team.buffer = read(team.begin, team.room() * 8);
                team.players()
            })
            .collect()
    }

    #[test]
    fn refuses_objects_that_are_not_teams() {
        assert!(Team::read(0, &team_object(1, 0x99, 0, [0x1000, 0x1010, 0x1018])).is_some());
        assert!(Team::read(0, &team_object(1, 0x99, 0, [0, 0, 0])).is_some());
        assert_eq!(Team::read(0, &team_object(1, 0, 0, [0x1000, 0x1010, 0x1018])), None);
        assert_eq!(Team::read(0, &team_object(1, 0x99, 0, [0x1000, 0x1020, 0x1018])), None);
        assert_eq!(Team::read(0, &team_object(1, 0x99, 0, [0x1000, 0x1011, 0x1018])), None);
        assert_eq!(Team::read(0, &team_object(1, 0x99, 0, [0x1000, 0x1000, 0x9000])), None);
        assert_eq!(Team::read(0, &team_object(1, 0x99, 0, [0, 8, 8])), None);
    }

    #[test]
    fn uses_the_new_teams_own_room() {
        let (from, to) = (team(0x10_0000, &[1, 2, 3], 3), team(0x20_0000, &[7], 2));
        assert_eq!(room_without_donor(&from, &to), Some(Room::Own));
        let writes = list_writes(2, &from, &to, None).unwrap();
        assert_eq!(after(&writes, &[&from, &to]), [vec![1, 3], vec![7, 2]]);
    }

    #[test]
    fn trades_lists_with_the_old_team() {
        let (from, to) = (team(0x10_0000, &[1, 2, 3], 3), team(0x20_0000, &[7, 8], 2));
        assert_eq!(room_without_donor(&from, &to), Some(Room::Origin));
        let writes = list_writes(1, &from, &to, None).unwrap();
        assert_eq!(after(&writes, &[&from, &to]), [vec![2, 3], vec![7, 8, 1]]);
    }

    #[test]
    fn trades_lists_with_a_third_team() {
        let (from, to) = (team(0x10_0000, &[1], 1), team(0x20_0000, &[7, 8], 2));
        let donor = team(0x30_0000, &[5], 4);
        assert_eq!(room_without_donor(&from, &to), None);
        assert_eq!(list_writes(1, &from, &to, None), None);
        let writes = list_writes(1, &from, &to, Some(&donor)).unwrap();
        assert_eq!(after(&writes, &[&from, &to, &donor]), [vec![], vec![7, 8, 1], vec![5]]);
    }

    #[test]
    fn refuses_a_third_team_that_does_not_fit() {
        let (from, to) = (team(0x10_0000, &[1], 1), team(0x20_0000, &[7, 8], 2));
        for donor in [team(0x30_0000, &[5], 2), team(0x30_0000, &[4, 5, 6], 4)] {
            assert_eq!(list_writes(1, &from, &to, Some(&donor)), None);
        }
    }

    #[test]
    fn gives_an_empty_team_its_first_list() {
        let (from, to) = (team(0x10_0000, &[1], 1), team(0x20_0000, &[], 0));
        let writes = list_writes(1, &from, &to, None).unwrap();
        assert_eq!(after(&writes, &[&from, &to]), [vec![], vec![1]]);
    }

    #[test]
    fn refuses_a_player_the_lists_do_not_agree_on() {
        let (from, to) = (team(0x10_0000, &[1, 2], 2), team(0x20_0000, &[7, 1], 3));
        assert_eq!(list_writes(9, &from, &to, None), None);
        assert_eq!(list_writes(1, &from, &to, None), None);
        let twice = team(0x10_0000, &[2, 2], 2);
        assert_eq!(list_writes(2, &twice, &to, None), None);
    }
}
