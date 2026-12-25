use super::*;

#[test]
fn the_note_is_good_markup_with_room_for_every_line() {
    NOTES.assert_good();
    let lang = Wording::default().0;
    let notes = [
        Tutorial::WayInn,
        Tutorial::FirstDeath,
        Tutorial::SecondDeath,
        Tutorial::LaterDeath,
    ];
    for note in notes {
        let (lines, close) = words(note);
        assert!(lines.len() <= MOST_LINES, "{note:?}");
        for id in lines.iter().chain([&close]) {
            assert!(lang.render(id, &Args::new()).is_ok(), "no words for {id}");
        }
    }
}
