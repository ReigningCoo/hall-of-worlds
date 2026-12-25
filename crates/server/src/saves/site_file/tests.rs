use super::*;

#[test]
fn a_quests_dungeon_is_found_by_its_files_name() {
    let far = ChunkPos { x: -31, y: 7 };
    let slots = [
        Slot::Giver {
            building: 12,
            slot: 1,
            chain: 2,
        },
        Slot::Feeder,
        Slot::Daily {
            building: 3,
            day: 20_448,
        },
        Slot::Artifact { step: 6 },
        Slot::Bounty { camp: far },
    ];
    for slot in slots {
        let site = SiteId::Quest {
            character: CharacterId(Id::for_test(9)),
            quest: QuestId { town: far, slot },
        };
        let file = site_file_name(site);
        assert_eq!(quest_copy_named(&file), Some(site), "{file}");
        // Put aside as broken, or half written: not one.
        assert_eq!(quest_copy_named(&format!("{file}.broken")), None);
    }
    for file in ["poi_1_2.ron", "the_way_inn.ron", "quest_x_1_2_f.ron"] {
        assert_eq!(quest_copy_named(file), None, "{file}");
    }
}
