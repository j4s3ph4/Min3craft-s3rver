//! A small deterministic world model. Not yet connected to the network protocol.
use std::collections::BTreeMap;
use std::io::{self, Read, Write};

pub const AIR: u8 = 0;
pub const STONE: u8 = 1;
pub const DIRT: u8 = 2;
pub const GRASS: u8 = 3;
const MAGIC: &[u8; 8] = b"SUNWORLD";
const MAX_EDITS: usize = 1_000_000;

#[derive(Default, Debug)]
pub struct World {
    edits: BTreeMap<(i32, i32, i32), u8>,
}

impl World {
    pub fn block(&self, x: i32, y: i32, z: i32) -> u8 {
        if let Some(&block) = self.edits.get(&(x, y, z)) {
            return block;
        }
        match y {
            ..=-1 => STONE,
            0..=2 => DIRT,
            3 => GRASS,
            _ => AIR,
        }
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: u8) -> io::Result<()> {
        if block > GRASS {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown block"));
        }
        if self.edits.len() >= MAX_EDITS && !self.edits.contains_key(&(x, y, z)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "world edit limit",
            ));
        }
        self.edits.insert((x, y, z), block);
        Ok(())
    }

    pub fn save<W: Write>(&self, mut out: W) -> io::Result<()> {
        out.write_all(MAGIC)?;
        out.write_all(&(self.edits.len() as u32).to_le_bytes())?;
        for (&(x, y, z), &block) in &self.edits {
            out.write_all(&x.to_le_bytes())?;
            out.write_all(&y.to_le_bytes())?;
            out.write_all(&z.to_le_bytes())?;
            out.write_all(&[block])?;
        }
        Ok(())
    }

    pub fn load<R: Read>(mut input: R) -> io::Result<Self> {
        let mut magic = [0; 8];
        input.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid world header",
            ));
        }
        let mut count = [0; 4];
        input.read_exact(&mut count)?;
        let count = u32::from_le_bytes(count) as usize;
        if count > MAX_EDITS {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "world edit limit",
            ));
        }
        let mut world = Self::default();
        for _ in 0..count {
            let mut pos = [0; 12];
            let mut block = [0];
            input.read_exact(&mut pos)?;
            input.read_exact(&mut block)?;
            let x = i32::from_le_bytes([pos[0], pos[1], pos[2], pos[3]]);
            let y = i32::from_le_bytes([pos[4], pos[5], pos[6], pos[7]]);
            let z = i32::from_le_bytes([pos[8], pos[9], pos[10], pos[11]]);
            world.set_block(x, y, z, block[0])?;
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_world_and_persistence() {
        let mut world = World::default();
        assert_eq!(world.block(0, 3, 0), GRASS);
        assert_eq!(world.block(0, 4, 0), AIR);
        world.set_block(-1, 4, 2, STONE).unwrap();
        let mut bytes = Vec::new();
        world.save(&mut bytes).unwrap();
        let loaded = World::load(&bytes[..]).unwrap();
        assert_eq!(loaded.block(-1, 4, 2), STONE);
        assert_eq!(loaded.block(0, 3, 0), GRASS);
    }

    #[test]
    fn rejects_invalid_world() {
        assert!(World::load(&b"invalid!"[..]).is_err());
        assert!(World::default().set_block(0, 0, 0, 255).is_err());
    }
}
