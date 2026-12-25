use crate::{Player, ATTRIBUTE_COUNT, POSITION_COUNT};

/// Attributes that cost ability, in the save's order. Hidden values, flair,
/// aggression, determination and natural fitness are free, as the community
/// analysis of the game's Recommended Current Ability found.
const OUTFIELD: &[usize] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 17, 18, 20, 22, 23, 24, 25, 27, 28, 29, 30, 34, 35, 36, 37,
    38, 39, 40, 42, 43, 46, 52, 53,
];
/// Goalkeepers also skip set pieces, eccentricity, punching and rushing out.
const GOALKEEPER: &[usize] = &[
    3, 6, 7, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 28, 29, 34, 36, 37,
    38, 39, 40, 42, 43, 46, 52, 53,
];
const ATTRIBUTE_SCALE: f64 = 5.0;
/// Attributes above this level cost more than the linear share.
const ELITE_LEVEL: f64 = 16.0;
const NATURAL_RATING: u8 = 15;
/// Intercept, the elite cost and the number of natural positions.
const EXTRA_FEATURES: usize = 3;
const MIN_TRAINING_ABILITY: u16 = 20;
const MIN_TRAINING_PLAYERS: usize = 200;
const RIDGE: f64 = 1.0;
const MAX_ABILITY: f64 = 200.0;
const GROUP_COUNT: usize = 10;
const GOALKEEPER_POSITION: usize = 0;
/// Groups of the game's 15 positions that value attributes alike.
const POSITION_GROUP: [usize; POSITION_COUNT] = [0, 1, 2, 1, 2, 3, 4, 5, 4, 6, 7, 6, 8, 9, 9];

/// Estimates current ability from attributes, one model per position group,
/// fitted on the players of the loaded save.
#[derive(Debug, Clone)]
pub struct AbilityModel {
    weights: Vec<Option<Vec<f64>>>,
}

fn main_position(positions: &[u8; POSITION_COUNT]) -> usize {
    (0..POSITION_COUNT).max_by_key(|&i| (positions[i], POSITION_COUNT - i)).unwrap_or(0)
}

fn group_of(positions: &[u8; POSITION_COUNT]) -> usize {
    POSITION_GROUP[main_position(positions)]
}

fn used_attributes(group: usize) -> &'static [usize] {
    if group == POSITION_GROUP[GOALKEEPER_POSITION] {
        GOALKEEPER
    } else {
        OUTFIELD
    }
}

fn features(
    positions: &[u8; POSITION_COUNT],
    attributes: &[u8; ATTRIBUTE_COUNT],
    used: &[usize],
) -> Vec<f64> {
    let values = used.iter().map(|&i| f64::from(attributes[i]) / ATTRIBUTE_SCALE);
    let elite: f64 = values.clone().map(|v| (v - ELITE_LEVEL).max(0.0).powi(2)).sum();
    let natural = positions.iter().filter(|&&rating| rating >= NATURAL_RATING).count();
    let mut row = Vec::with_capacity(used.len() + EXTRA_FEATURES);
    row.push(1.0);
    row.extend(values);
    row.push(elite);
    row.push(natural as f64);
    row
}

/// Solves the square system by Gaussian elimination with pivoting.
fn solve(mut matrix: Vec<Vec<f64>>, mut target: Vec<f64>) -> Option<Vec<f64>> {
    let size = target.len();
    for column in 0..size {
        let pivot = (column..size)
            .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))?;
        if matrix[pivot][column].abs() < f64::EPSILON {
            return None;
        }
        matrix.swap(column, pivot);
        target.swap(column, pivot);
        for row in column + 1..size {
            let factor = matrix[row][column] / matrix[column][column];
            for k in column..size {
                matrix[row][k] -= factor * matrix[column][k];
            }
            target[row] -= factor * target[column];
        }
    }
    let mut result = vec![0.0; size];
    for row in (0..size).rev() {
        let known: f64 = (row + 1..size).map(|k| matrix[row][k] * result[k]).sum();
        result[row] = (target[row] - known) / matrix[row][row];
    }
    Some(result)
}

fn fit_group(players: &[&Player], used: &[usize]) -> Option<Vec<f64>> {
    let size = used.len() + EXTRA_FEATURES;
    let mut matrix = vec![vec![0.0; size]; size];
    let mut target = vec![0.0; size];
    for player in players {
        let row = features(&player.positions, &player.attributes, used);
        let ability = f64::from(player.current_ability);
        for i in 0..size {
            target[i] += row[i] * ability;
            for j in 0..size {
                matrix[i][j] += row[i] * row[j];
            }
        }
    }
    for (i, line) in matrix.iter_mut().enumerate().skip(1) {
        line[i] += RIDGE;
    }
    solve(matrix, target)
}

impl AbilityModel {
    pub fn fit(players: &[Player]) -> Self {
        let mut groups: Vec<Vec<&Player>> = vec![Vec::new(); GROUP_COUNT];
        for player in players.iter().filter(|p| p.current_ability >= MIN_TRAINING_ABILITY) {
            groups[group_of(&player.positions)].push(player);
        }
        let weights = groups
            .iter()
            .enumerate()
            .map(|(group, members)| {
                (members.len() >= MIN_TRAINING_PLAYERS)
                    .then(|| fit_group(members, used_attributes(group)))
                    .flatten()
            })
            .collect();
        Self { weights }
    }

    pub fn estimate(
        &self,
        positions: &[u8; POSITION_COUNT],
        attributes: &[u8; ATTRIBUTE_COUNT],
    ) -> Option<u16> {
        let group = group_of(positions);
        let weights = self.weights[group].as_ref()?;
        let row = features(positions, attributes, used_attributes(group));
        let value: f64 = row.iter().zip(weights).map(|(x, w)| x * w).sum();
        Some(value.round().clamp(1.0, MAX_ABILITY) as u16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GameDate, PERSONALITY_COUNT};

    fn player(level: u8, spread: u8) -> Player {
        let mut attributes = [level; ATTRIBUTE_COUNT];
        attributes[2] = level + spread;
        attributes[38] = level + spread / 2;
        let mut positions = [1; POSITION_COUNT];
        positions[12] = 20;
        Player {
            name: String::new(),
            birth_year: 2000,
            birth_date: GameDate { year: 2000, day: 1 },
            age: 25,
            gender: Some(crate::Gender::Male),
            uid: None,
            height_cm: 180,
            nation_id: 0,
            club_id: 0,
            club: None,
            joined: None,
            contract_end: None,
            wage_euros: None,
            current_ability: u16::from(level) + u16::from(spread),
            potential_ability: 200,
            positions,
            attributes,
            personality: [10; PERSONALITY_COUNT],
            value_euros: None,
            not_for_sale: false,
        }
    }

    #[test]
    fn solves_a_small_system() {
        let solved = solve(vec![vec![2.0, 1.0], vec![1.0, 3.0]], vec![5.0, 10.0]).unwrap();
        assert!((solved[0] - 1.0).abs() < 1e-9 && (solved[1] - 3.0).abs() < 1e-9);
    }

    #[test]
    fn higher_attributes_recommend_higher_ability() {
        let players: Vec<Player> = (0..300u32)
            .map(|i| player(40 + (i % 40) as u8, (i % 7) as u8 * 3))
            .collect();
        let model = AbilityModel::fit(&players);
        let low = player(45, 3);
        let high = player(75, 15);
        let low = model.estimate(&low.positions, &low.attributes).unwrap();
        let high = model.estimate(&high.positions, &high.attributes).unwrap();
        assert!(high > low + 20, "{low} {high}");
    }

    #[test]
    fn gives_no_estimate_without_enough_players() {
        let few = vec![player(50, 3); 10];
        let model = AbilityModel::fit(&few);
        assert_eq!(model.estimate(&few[0].positions, &few[0].attributes), None);
    }
}
