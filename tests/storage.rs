use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use sunrise_server::{
    storage,
    world::{STONE, World},
};

#[test]
fn save_reload_and_replace() -> std::io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sunrise-test-{}-{stamp}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join("world.bin");
    let mut world = World::default();
    world.set_block(4, 5, -2, STONE)?;
    storage::save(&path, &world)?;
    let loaded = storage::load(&path)?;
    assert_eq!(loaded.block(4, 5, -2), STONE);
    storage::save(&path, &loaded)?;
    assert_eq!(storage::load(&path)?.block(4, 5, -2), STONE);
    fs::remove_dir_all(dir)
}

#[test]
fn corrupt_world_is_not_silently_reset() -> std::io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("sunrise-bad-{}-{stamp}", std::process::id()));
    fs::create_dir(&dir)?;
    let path = dir.join("world.bin");
    fs::write(&path, b"broken")?;
    assert!(storage::load(&path).is_err());
    assert_eq!(fs::read(&path)?, b"broken");
    fs::remove_dir_all(dir)
}
