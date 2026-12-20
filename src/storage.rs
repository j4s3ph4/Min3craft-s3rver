//! Filesystem persistence for the local world model.
use crate::world::World;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;

pub fn load(path: &Path) -> io::Result<World> {
    match File::open(path) {
        Ok(file) => World::load(BufReader::new(file)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(World::default()),
        Err(e) => Err(e),
    }
}

// Write a complete temporary file before replacing the destination.
// A stale temporary file is deliberately not overwritten.
pub fn save(path: &Path, world: &World) -> io::Result<()> {
    let mut temp = path.as_os_str().to_os_string();
    temp.push(".tmp");
    let temp = std::path::PathBuf::from(temp);
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = (|| {
        let mut out = BufWriter::new(file);
        world.save(&mut out)?;
        out.flush()?;
        out.get_ref().sync_all()?;
        drop(out);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
