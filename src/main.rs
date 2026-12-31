//! Save a finite catalog, then serve only the original signed packets.
use ndn_catalog::{Object, Policy};
use std::{
    collections::HashMap,
    error::Error,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};
use svs_v3_lab::{
    MAX_BYTES,
    packet::{generic_name, verify_data},
    unix::{fetch_verified, respond_once},
};
use tokio::net::UnixStream;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Packets = HashMap<Vec<u8>, Vec<u8>>;

fn file_name(obj: &Object) -> Result<String> {
    let digest = obj
        .packet_sha256
        .as_deref()
        .ok_or("repository requires pinned packet revisions")?;
    Ok(format!("{}.ndn", digest.to_ascii_lowercase()))
}

fn load(dir: &Path, policy: &Policy) -> Result<Packets> {
    let mut packets = HashMap::new();
    for obj in &policy.objects {
        let mut wire = Vec::new();
        File::open(dir.join(file_name(obj)?))?
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut wire)?;
        let name = generic_name(&obj.name)?;
        obj.check_revision(&wire)?;
        verify_data(&wire, &name, &generic_name(&obj.key_name)?, &obj.pin()?)?;
        packets.insert(name.to_vec(), wire);
    }
    Ok(packets)
}

async fn capture(dir: &Path, policy: &Policy) -> Result<()> {
    // Verify the entire bounded batch before creating any files. Never overwrite
    // an existing snapshot. A partial directory cannot pass load().
    let mut entries = Vec::new();
    for obj in &policy.objects {
        let file = file_name(obj)?;
        let data = fetch_verified(
            &policy.socket,
            &generic_name(&obj.name)?,
            &generic_name(&obj.key_name)?,
            &obj.pin()?,
        )
        .await?;
        obj.check_revision(&data.wire)?;
        entries.push((file, data.wire));
    }
    fs::create_dir(dir)?;
    for (name, bytes) in entries {
        let mut file = File::create_new(dir.join(name))?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }
    File::open(dir)?.sync_all()?;
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    let [_, mode, path, dir] = &args[..] else {
        return Err("usage: ndn-repo capture|check|serve POLICY.json DIRECTORY".into());
    };
    let policy: Policy = serde_json::from_slice(&fs::read(path)?)?;
    policy.check()?;
    let dir = Path::new(dir);
    match mode.to_str() {
        Some("capture") => capture(dir, &policy).await?,
        Some("check") => println!("verified {} packets", load(dir, &policy)?.len()),
        Some("serve") => {
            let packets = load(dir, &policy)?;
            let mut face = UnixStream::connect(&policy.socket).await?;
            // Routing belongs to the operator. This process never changes the FIB.
            println!("ready");
            std::io::stdout().flush()?;
            loop {
                if respond_once(&mut face, &packets).await? {
                    println!("served");
                    std::io::stdout().flush()?;
                }
            }
        }
        _ => return Err("unknown mode".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use svs_v3_lab::packet::{public_key, sign_data};

    #[test]
    fn snapshot_is_complete_and_bound_to_a_trusted_catalog() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("ndn-repo-test-{}", std::process::id()));
        let mut object = Object {
            id: "a".into(),
            name: "/lab/a".into(),
            key_name: "/lab/KEY/test".into(),
            public_key: hex::encode(public_key(&[1; 32])?),
            packet_sha256: None,
        };
        let packet = sign_data(
            &generic_name(&object.name)?,
            &generic_name(&object.key_name)?,
            b"evidence",
            &[1; 32],
            60000,
        )?;
        assert!(file_name(&object).is_err());
        object.packet_sha256 = Some(object.check_revision(&packet)?);
        let file = dir.join(file_name(&object)?);
        let mut policy = Policy {
            socket: "/unused".into(),
            objects: vec![object],
        };
        policy.check()?;
        fs::create_dir(&dir)?;
        assert!(load(&dir, &policy).is_err());
        fs::write(&file, &packet)?;
        assert_eq!(load(&dir, &policy)?.len(), 1);
        fs::write(&file, &packet[1..])?;
        assert!(load(&dir, &policy).is_err());
        fs::write(&file, &packet)?;
        policy.objects[0].public_key = hex::encode(public_key(&[2; 32])?);
        assert!(load(&dir, &policy).is_err());
        fs::remove_file(file)?;
        fs::remove_dir(dir)?;
        Ok(())
    }
}
