use shared::protocol::{ClientMessage, DevSkills, ServerMessage};
use shared::skill::{SkillId, Skills};

use super::tests::TestClient;

/// The skills the server last told this client of its own.
fn told(answers: &[ServerMessage]) -> Skills {
    answers
        .iter()
        .rev()
        .find_map(|message| match message {
            ServerMessage::DevSkillsOf { who: None, skills } => Some(skills.clone()),
            _ => None,
        })
        .expect("told the skills")
}

fn change(test: &mut TestClient, change: DevSkills) -> Skills {
    told(&test.send(&[ClientMessage::DevSkills { who: None, change }]))
}

#[test]
fn dev_tools_set_learn_forget_and_clear_skills() {
    let mut test = TestClient::new();
    let leaf = SkillId::all()
        .find(|id| id.children().is_empty() && id.depth() > 1)
        .expect("a leaf");
    let skills = change(
        &mut test,
        DevSkills::Set {
            skill: leaf,
            percent: 40,
        },
    );
    assert_eq!(skills.percent(leaf), 40);
    let skills = change(&mut test, DevSkills::Forget(leaf));
    assert!(!skills.knows(leaf));
    let skills = change(&mut test, DevSkills::Learn(leaf));
    assert!(skills.knows(leaf.parent().expect("a parent")));
    let skills = change(&mut test, DevSkills::SetAll(7));
    assert!(SkillId::shown().all(|id| skills.percent(id) == 7));
    let rune = SkillId::find("runes/feoh").unwrap();
    let set = DevSkills::Set {
        skill: rune,
        percent: 50,
    };
    assert!(!change(&mut test, set).knows(rune), "hidden");
    assert!(change(&mut test, DevSkills::Clear).is_empty());
    assert!(change(&mut test, DevSkills::Ask).is_empty());
}

#[test]
fn what_is_set_counts_as_used_now() {
    let mut test = TestClient::new();
    let played = 100 * shared::skill::HOUR;
    test.client.activity.played = played;
    let leaf = SkillId::all()
        .find(|id| id.children().is_empty() && id.rust().disuse_after.is_some())
        .expect("one that rusts by disuse");
    let set = DevSkills::Set {
        skill: leaf,
        percent: 50,
    };
    for dev in [set, DevSkills::Learn(leaf), DevSkills::SetAll(30)] {
        test.client.sheet.skills = Skills::default();
        change(&mut test, dev);
        let skills = &mut test.client.sheet.skills;
        let before = skills.percent(leaf);
        assert!(before > 0 && !skills.rust(played));
        assert_eq!(skills.percent(leaf), before);
    }
}
