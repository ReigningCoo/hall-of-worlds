use super::*;

fn asked() -> ServerAddress {
    ServerAddress::parse("play.example.com").unwrap()
}

#[test]
fn a_server_found_is_at_the_port_that_answered() {
    let result = ProbeResult::Found {
        port: FALLBACK_PORT,
        version: ServerVersion::this(),
    };
    let found = checked(&asked(), &[DEFAULT_PORT, FALLBACK_PORT], result);
    let Checked::Found { address, .. } = found else {
        panic!("{found:?}");
    };
    assert_eq!(address.with_port(), "play.example.com:443");
}

#[test]
fn another_protocol_is_no_use() {
    let mut version = ServerVersion::this();
    version.protocol += 1;
    let result = ProbeResult::Found {
        port: 24691,
        version,
    };
    let Checked::Failed(reason) = checked(&asked(), &[24691], result) else {
        panic!("not failed");
    };
    assert!(reason.contains("newer build"), "{reason}");
}

#[test]
fn an_older_server_is_said_to_be_so_by_version_or_by_build() {
    let mut version = ServerVersion::this();
    version.protocol -= 1;
    let same = other_version(&version);
    assert!(same.contains("an older build of"), "{same}");
    version.version = "0.0.9".to_owned();
    let other = other_version(&version);
    assert!(other.contains("0.0.9, older than this game"), "{other}");
}

#[test]
fn reasons_name_the_ports_tried() {
    let both = checked(
        &asked(),
        &[DEFAULT_PORT, FALLBACK_PORT],
        ProbeResult::NoAnswer,
    );
    assert!(
        matches!(&both, Checked::Failed(reason) if reason.starts_with("No answer on port 24691 or 443"))
    );
    let one = checked(&asked(), &[9000], ProbeResult::NoAnswer);
    assert!(
        matches!(&one, Checked::Failed(reason) if reason.starts_with("No answer on port 9000"))
    );
}

#[test]
fn ready_only_for_the_text_checked() {
    let check = AddressCheck {
        of: Some(("play.example.com".into(), Vec::new())),
        checked: Checked::Found {
            address: asked(),
            version: ServerVersion::this(),
        },
        ..default()
    };
    assert!(check.ready_for("play.example.com").is_some());
    assert!(check.ready_for("play.example.co").is_none());
}
