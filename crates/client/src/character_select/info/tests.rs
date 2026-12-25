use super::*;

#[test]
fn play_waits_for_someone_chosen_and_for_discord_where_it_must_be_linked() {
    assert!(usable(Button::Play, true, false));
    assert!(!usable(Button::Play, false, false));
    assert!(!usable(Button::Play, true, true));
    assert!(usable(Button::Delete, true, true));
    assert!(!usable(Button::Delete, false, true));
}

#[test]
fn linking_discord_and_leaving_never_need_a_character() {
    for button in [Button::Cancel, Button::ChangeUser, Button::LinkDiscord] {
        assert!(usable(button, false, true));
    }
}
