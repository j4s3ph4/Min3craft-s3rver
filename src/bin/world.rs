#![forbid(unsafe_code)]
use std::{env, io, path::Path};
use sunrise_server::{storage, world};

fn number(s: &str) -> io::Result<i32> {
    s.parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "expected integer"))
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, file] if cmd == "init" => {
            let path = Path::new(file);
            if path.exists() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "world already exists",
                ));
            }
            storage::save(path, &world::World::default())?;
            println!("Created {file}");
        }
        [cmd, file, x, y, z] if cmd == "get" => {
            let w = storage::load(Path::new(file))?;
            println!("{}", w.block(number(x)?, number(y)?, number(z)?));
        }
        [cmd, file, x, y, z, block] if cmd == "set" => {
            let path = Path::new(file);
            let mut w = storage::load(path)?;
            let block = u8::try_from(number(block)?)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid block"))?;
            w.set_block(number(x)?, number(y)?, number(z)?, block)?;
            storage::save(path, &w)?;
            println!("Saved {file}");
        }
        _ => {
            eprintln!("Usage: world init FILE | get FILE X Y Z | set FILE X Y Z BLOCK");
            eprintln!("Blocks: 0 air, 1 stone, 2 dirt, 3 grass");
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid arguments",
            ));
        }
    }
    Ok(())
}
