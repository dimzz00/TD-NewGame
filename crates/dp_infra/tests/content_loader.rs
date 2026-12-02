//! Loads the shipped RON catalog and validates it.

use dp_domain::content::ContentRepository;
use dp_infra::RonContentLoader;

fn loader() -> RonContentLoader {
    RonContentLoader::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data"))
}

#[test]
fn shipped_content_loads_and_validates() {
    let content = loader().load().expect("data files are valid");

    assert_eq!(content.towers.len(), 5);
    assert_eq!(content.zombies.len(), 9);
    assert_eq!(content.skills.len(), 3);
    assert_eq!(content.stages.len(), 3);

    for stage in &content.stages {
        assert_eq!(stage.waves.len(), content.balance.waves_per_stage);
        assert!(!stage.slots.is_empty());
        assert_eq!(stage.waves.len(), 10);
    }

    assert!(content.stage(1, 1).is_some());
    assert!(content.stage(1, 3).is_some());
    assert!(content.stage(2, 1).is_none());
}

#[test]
fn missing_directory_reports_content_error() {
    let loader = RonContentLoader::new("/definitely/not/a/data/dir");
    assert!(loader.load().is_err());
}
