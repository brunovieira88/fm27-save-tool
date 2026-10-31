use std::fs;
use std::path::{Path, PathBuf};

use fm_save::{
    analyze, create_visible_copy, create_visible_copy_with_hook, make_visible, read_players,
    verify_patch, MaskState, SaveError,
};

const SUFFIX: &str = "atributos visiveis";
const TAD: &[u8] = b"\x03\x01tad.\x02\x00";

fn compress(raw: &[u8]) -> Vec<u8> {
    let mut encoder = zstd::stream::Encoder::new(Vec::new(), 3).unwrap();
    encoder.include_checksum(true).unwrap();
    encoder.include_contentsize(false).unwrap();
    std::io::Write::write_all(&mut encoder, raw).unwrap();
    encoder.finish().unwrap()
}

fn fog_hidden() -> Vec<u8> {
    let mut raw = TAD.to_vec();
    raw.push(1);
    raw.extend(1u32.to_le_bytes());
    raw.extend((0..4000u32).flat_map(|n| n.wrapping_mul(2654435761).to_le_bytes()));
    raw
}

fn fog_visible() -> Vec<u8> {
    let mut raw = TAD.to_vec();
    raw.extend([0; 5]);
    raw
}

fn summary() -> Vec<u8> {
    let version = b"27.0.0+2486695";
    let mut raw = b"\x03\x01tad.\x1f\x00header".to_vec();
    raw.extend((version.len() as u32).to_le_bytes());
    raw.extend(version);
    raw
}

fn build(blocks: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut data = Vec::new();
    let mut index = Vec::new();
    index.extend(22u32.to_le_bytes());
    index.extend(b"Bruno Vieira - Benfica");
    index.extend((blocks.len() as u32).to_le_bytes());
    for (name, raw) in blocks {
        let block = compress(raw);
        index.extend((name.len() as u32).to_le_bytes());
        index.extend(name.as_bytes());
        index.extend(4u32.to_le_bytes());
        index.extend(b".dat");
        index.extend((data.len() as u64).to_le_bytes());
        index.extend((block.len() as u64).to_le_bytes());
        index.extend((raw.len() as u64).to_le_bytes());
        index.extend([0; 16]);
        data.extend(block);
    }

    let mut file = b"\x02\x01fmf.\x08\x00\x00".to_vec();
    file.extend(((26 + data.len() - 9) as u64).to_le_bytes());
    file.extend(0x11u64.to_le_bytes());
    file.push(3);
    file.extend(data);
    file.extend(b"\x02\x01fmf.\x08\x00\x00");
    file.extend(compress(&index));
    file
}

fn save_with(fog: Vec<u8>) -> Vec<u8> {
    build(&[
        ("game_info", b"info".repeat(100)),
        ("save_game_summary", summary()),
        ("fog_of_war", fog),
        ("injury_manager", b"injuries".repeat(100)),
    ])
}

fn write_save(dir: &Path, bytes: &[u8]) -> PathBuf {
    let path = dir.join("Benfica.fm");
    fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn creates_visible_copy_and_keeps_original() {
    let dir = tempfile::tempdir().unwrap();
    let bytes = save_with(fog_hidden());
    let source = write_save(dir.path(), &bytes);

    let analysis = analyze(&source).unwrap();
    assert_eq!(analysis.state, MaskState::Hidden);
    assert_eq!(analysis.game_version.as_deref(), Some("27.0.0+2486695"));
    assert!(analysis.version_tested);

    let output = create_visible_copy(&source, SUFFIX).unwrap();
    assert_eq!(output.file_name().unwrap(), "Benfica (atributos visiveis).fm");
    assert_eq!(fs::read(&source).unwrap(), bytes);
    assert_eq!(analyze(&output).unwrap().state, MaskState::Visible);
    verify_patch(&bytes, &fs::read(&output).unwrap()).unwrap();
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn patched_blocks_use_the_game_frame_format() {
    let bytes = save_with(fog_hidden());
    let patched = make_visible(&bytes).unwrap();
    let frame_descriptor = 0x04;
    let tail = u64::from_le_bytes(patched[9..17].try_into().unwrap()) as usize + 18;
    assert_eq!(patched[tail + 4], frame_descriptor);
}

#[test]
fn accepts_several_managers() {
    let mut fog = fog_hidden();
    fog[9] = 3;
    let bytes = save_with(fog);
    let patched = make_visible(&bytes).unwrap();
    verify_patch(&bytes, &patched).unwrap();
}

#[test]
fn refuses_save_that_is_already_visible() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_save(dir.path(), &save_with(fog_visible()));
    assert_eq!(analyze(&source).unwrap().state, MaskState::Visible);
    assert!(matches!(
        create_visible_copy(&source, SUFFIX),
        Err(SaveError::AlreadyVisible)
    ));
}

#[test]
fn refuses_other_files() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_save(dir.path(), b"this is not a save file at all, just some text");
    assert!(matches!(analyze(&source), Err(SaveError::NotASave)));
    let empty = write_save(dir.path(), b"");
    assert!(matches!(analyze(&empty), Err(SaveError::NotASave)));
}

#[test]
fn refuses_unknown_fog_format() {
    let mut fog = fog_hidden();
    fog[6] = 9;
    assert!(matches!(
        make_visible(&save_with(fog)),
        Err(SaveError::UnknownFormat(_))
    ));
}

#[test]
fn refuses_missing_fog_block() {
    let bytes = build(&[("game_info", b"info".repeat(100))]);
    assert!(matches!(
        make_visible(&bytes),
        Err(SaveError::UnknownFormat(_))
    ));
}

#[test]
fn refuses_corrupted_block() {
    let mut bytes = save_with(fog_hidden());
    bytes[40] ^= 0xff;
    assert!(matches!(make_visible(&bytes), Err(SaveError::Corrupted(_))));
}

#[test]
fn refuses_truncated_save() {
    let bytes = save_with(fog_hidden());
    assert!(make_visible(&bytes[..bytes.len() / 2]).is_err());
}

#[test]
fn verification_catches_changes_elsewhere() {
    let bytes = save_with(fog_hidden());
    let mut patched = make_visible(&bytes).unwrap();
    patched[30] ^= 0xff;
    assert!(verify_patch(&bytes, &patched).is_err());
}

#[test]
fn never_replaces_an_existing_file() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_save(dir.path(), &save_with(fog_hidden()));
    let taken = dir.path().join("Benfica (atributos visiveis).fm");
    fs::write(&taken, b"keep me").unwrap();

    let output = create_visible_copy(&source, SUFFIX).unwrap();
    assert_eq!(output.file_name().unwrap(), "Benfica (atributos visiveis 2).fm");
    assert_eq!(fs::read(&taken).unwrap(), b"keep me");
}

#[test]
fn stops_when_the_original_changes_during_the_process() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_save(dir.path(), &save_with(fog_hidden()));
    let changed = source.clone();
    let result = create_visible_copy_with_hook(&source, SUFFIX, move || {
        fs::write(&changed, b"the game saved again").unwrap();
    });
    assert!(matches!(result, Err(SaveError::SourceChanged)));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// Runs against a real save: FM27_SAVE=/path/save.fm cargo test -- --ignored
#[test]
#[ignore = "needs a real save in FM27_SAVE"]
fn real_save() {
    let source = PathBuf::from(std::env::var("FM27_SAVE").unwrap());
    let bytes = fs::read(&source).unwrap();
    let analysis = analyze(&source).unwrap();
    println!("{analysis:?}");
    let patched = make_visible(&bytes).unwrap();
    verify_patch(&bytes, &patched).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("patched.fm");
    fs::write(&copy, &patched).unwrap();
    let analysis = analyze(&copy).unwrap();
    println!("{analysis:?}");
    assert_eq!(analysis.state, MaskState::Visible);
}

/// Compares two players with the values shown in the game.
/// Runs against a real save: FM27_SAVE=/path/save.fm cargo test -- --ignored
#[test]
#[ignore = "needs a real save in FM27_SAVE"]
fn real_players() {
    let source = PathBuf::from(std::env::var("FM27_SAVE").unwrap());
    let started = std::time::Instant::now();
    let players = read_players(&source).unwrap();
    println!("{} players in {:?}", players.len(), started.elapsed());
    let shown = |value: u8| (f32::from(value) / 5.0).round() as u8;
    let find = |name: &str, year: u16| {
        let matches: Vec<_> = players
            .iter()
            .filter(|p| p.name.contains(name) && p.birth_year == year)
            .collect();
        println!("{name}: {:?}", matches.iter().map(|p| (&p.name, p.current_ability, p.potential_ability)).collect::<Vec<_>>());
        matches[0].clone()
    };
    let otamendi = find("Otamendi", 1988);
    assert_eq!(shown(otamendi.attributes[40]), 20);
    assert_eq!(shown(otamendi.attributes[9]), 16);
    assert_eq!(otamendi.positions[3], 20);
    let trubin = find("Trubin", 2001);
    assert_eq!(shown(trubin.attributes[11]), 16);
    assert!((16_500_000..=20_000_000).contains(&trubin.value_euros.unwrap()));
    assert!(otamendi.not_for_sale);
    assert_eq!(otamendi.height_cm, 183);
    assert_eq!(otamendi.club.as_deref(), Some("River Plate"));
    assert_eq!(trubin.height_cm, 199);
    assert_eq!(trubin.club.as_deref(), Some("Benfica"));
    assert_eq!(trubin.age, 25);
    println!("contract {:?} wage {:?} joined {:?}", trubin.contract_end, trubin.wage_euros, trubin.joined);
    println!("contract {:?} wage {:?} joined {:?}", otamendi.contract_end, otamendi.wage_euros, otamendi.joined);
    println!("with club {} wage {} contract {} height {}",
        players.iter().filter(|p| p.club.is_some()).count(),
        players.iter().filter(|p| p.wage_euros.is_some()).count(),
        players.iter().filter(|p| p.contract_end.is_some()).count(),
        players.iter().filter(|p| p.height_cm > 0).count());
    assert!(!players.iter().any(|p| p.name == "Stiven Rua"));
    assert!(!players.iter().any(|p| p.birth_year == 1900));
    let mut by_value: Vec<_> = players.iter().filter(|p| p.value_euros.is_some()).collect();
    by_value.sort_by_key(|p| std::cmp::Reverse(p.value_euros));
    for player in by_value.iter().take(6) {
        println!("{} {:?} ability {}", player.name, player.value_euros, player.current_ability);
    }
    assert_eq!(trubin.positions[0], 20);
    for (name, year) in [("Harry Kane", 1993), ("Bruno Fernandes", 1994), ("Viktor Gyökeres", 1998), ("Rúben Dias", 1997)] {
        let player = find(name, year);
        println!("  {:?} {} cm age {}", player.club, player.height_cm, player.age);
    }
    for (name, year) in [("Mbapp", 1998), ("Haaland", 2000), ("Pavlidis", 1998), ("Bernardo Silva", 1994)] {
        let player = find(name, year);
        println!("  positions {:?}", player.positions);
    }
}
