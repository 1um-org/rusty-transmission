use std::path::PathBuf;

use super::*;

#[test]
fn oversized_dht_dat_is_skipped_not_fatal() -> Result<(), Box<dyn std::error::Error>> {
    let path: PathBuf = crate::seams::temp_root::unique_temp_root("tr-dhtp");
    std::fs::create_dir(&path)?;
    std::fs::write(path.join(STATE_FILE), vec![b'x'; MAX_FILE + 1])?;
    let profile = PrivacyProfile::UpstreamCompat;
    let dir = ConfinedDir::open_root(&path, profile)?;
    let mut rng = RngMode::Seeded(3);
    let loaded = Identity::load(&dir, profile, &mut rng, 100);
    let _ = std::fs::remove_file(path.join(STATE_FILE));
    let _ = std::fs::remove_dir(&path);
    let (identity, nodes) = loaded?;
    assert!(nodes.is_empty());
    assert_eq!(identity.timestamp, 100);
    Ok(())
}
