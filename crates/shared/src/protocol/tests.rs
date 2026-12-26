use super::level::{LevelChunk, LevelInfo, RememberedLevel, SeenStairs};
use super::link::{LinkError, local_pair, wired};
use super::login::{CharacterId, Credentials, GuestToken, LoginMethod};
use super::world_chunk::GateInfo;
use super::*;
use crate::astrolabe::AstrolabeAsk;
use crate::creature::{CreatureKind, Size};
use crate::dungeon::Cell;
use crate::ground::Load;
use crate::id::Id;
use crate::item::StackLimits;
use crate::item::{Favour, Holder, Inventory, ItemKind, Quality, Rotation};
use crate::mob::EntityLook;
use crate::movement::Step;
use crate::poi::{ChunkPos, PoiKind};
use crate::rng::Seed;
use crate::sheet::{Appearance, Sheet};
use crate::site::PoiLook;
use crate::site::{StairsDirection, StairsStyle};
use crate::world::{ClockRate, WorldTime};

#[test]
fn pings_and_pongs_are_recognised_from_their_bytes() {
    let ping = ClientMessage::ping_bytes(1.5);
    assert_eq!(ClientMessage::read_ping(&ping), Some(1.5));
    let pong = ServerMessage::pong_bytes(1.5, 6.75);
    assert_eq!(ServerMessage::read_pong(&pong), Some((1.5, 6.75)));

    // Whatever else is sent, however long, isn't taken for one.
    let (client, server) = every_message();
    for message in client {
        let bytes = postcard::to_allocvec(&message).unwrap();
        assert_eq!(ClientMessage::read_ping(&bytes), None, "{message:?}");
    }
    for message in server {
        let bytes = postcard::to_allocvec(&message).unwrap();
        let is_pong = matches!(message, ServerMessage::Pong { .. });
        assert_eq!(ServerMessage::read_pong(&bytes).is_some(), is_pong);
    }
}

/// One of every message, so a message that can't be sent fails here.
fn every_message() -> (Vec<ClientMessage>, Vec<ServerMessage>) {
    let client = vec![
        ClientMessage::SetLockdown(true),
        ClientMessage::Chat(crate::chat::ChatAsk::Tell {
            to: "Brin".into(),
            text: "hi".into(),
        }),
        ClientMessage::Chat(crate::chat::ChatAsk::Claim("code".into())),
        ClientMessage::Hello {
            protocol: PROTOCOL_VERSION,
            makes_characters: false,
            difficulty: crate::difficulty::Difficulty::Hard,
        },
        ClientMessage::Login(Credentials::Guest(GuestToken([7; 32]))),
        ClientMessage::ChooseCharacter {
            id: CharacterId(crate::id::Id::for_test(1)),
        },
        ClientMessage::DeleteCharacter {
            id: CharacterId(crate::id::Id::for_test(2)),
        },
        ClientMessage::Role(super::RoleAsk::ShowAs(crate::role::RoleId::new(
            crate::role::PLAYER,
        ))),
        ClientMessage::Role(super::RoleAsk::FollowDiscord {
            character: CharacterId(crate::id::Id::for_test(3)),
            reason: "back to Discord".into(),
        }),
        ClientMessage::Role(super::RoleAsk::Give {
            character: CharacterId(crate::id::Id::for_test(3)),
            role: crate::role::RoleId::new(crate::role::BANNED),
            minutes: Some(60),
            reason: "spam".into(),
        }),
        ClientMessage::CreateCharacter(super::NewCharacter {
            name: "Some One".into(),
            kind: CreatureKind::Kobold,
            gender: crate::gender::Gender::Female,
            appearance: Appearance::default(),
            build: crate::sheet::Build::CENTRED,
            difficulty: crate::difficulty::Difficulty::Ironman,
        }),
        ClientMessage::SetDifficulty(crate::difficulty::Difficulty::Easy),
        ClientMessage::SetDifficulties(crate::difficulty::Difficulties::only(
            crate::difficulty::Difficulty::Normal,
        )),
        ClientMessage::Step {
            map: 2,
            number: 9,
            step: Step::new(-1, 1).unwrap(),
        },
        ClientMessage::Move {
            map: 2,
            number: 10,
            to: crate::spot::Spot::new(-250, 481),
        },
        ClientMessage::EnterSite {
            chunk: ChunkPos { x: 2, y: -1 },
        },
        ClientMessage::UseExit,
        ClientMessage::Down,
        ClientMessage::Up,
        ClientMessage::SetPaused(true),
        ClientMessage::MoveItem {
            item: Id(uuid::Uuid::from_u128(7)),
            to: Holder::Inside(Id(uuid::Uuid::from_u128(8))),
            x: 2,
            y: 3,
            rotation: Rotation::Quarter,
        },
        ClientMessage::StackItem {
            item: Id(uuid::Uuid::from_u128(7)),
            onto: Id(uuid::Uuid::from_u128(8)),
        },
        ClientMessage::SortGrid {
            holder: Holder::Inside(Id(uuid::Uuid::from_u128(8))),
        },
        ClientMessage::FromStack {
            stack: Id(uuid::Uuid::from_u128(7)),
            items: vec![Id(uuid::Uuid::from_u128(8))],
            then: PartMove::BinItem {
                item: Id(uuid::Uuid::from_u128(8)),
            },
        },
        ClientMessage::PartOfStack {
            stack: Id(uuid::Uuid::from_u128(7)),
            count: 40,
            then: PartMove::DropItem {
                item: Id::stand_in(1),
            },
        },
        ClientMessage::StackFromGround {
            item: Id(uuid::Uuid::from_u128(7)),
            onto: Id(uuid::Uuid::from_u128(8)),
        },
        ClientMessage::BinItem {
            item: Id(uuid::Uuid::from_u128(7)),
        },
        ClientMessage::GiveItem {
            item: Id(uuid::Uuid::from_u128(7)),
            to: Id(uuid::Uuid::from_u128(8)),
        },
        ClientMessage::WearItem {
            item: Id(uuid::Uuid::from_u128(7)),
            at: crate::wear::WearAt::Back,
        },
        ClientMessage::TieBag {
            item: Id(uuid::Uuid::from_u128(7)),
            slot: 2,
        },
        ClientMessage::DevGiveItem(crate::protocol::DevGive {
            kind: ItemKind::Pouch,
            size: Some(Size::Large),
            magical: true,
            quality: Quality::Epic,
            set: false,
            favour: Some(Favour::Cursed),
            seed: None,
            count: 1,
            identical: true,
            request: crate::item_form::RollRequest::NONE,
            herb: Some("roseroot".to_owned()),
            to: None,
        }),
        ClientMessage::OpenTrade {
            with: Id::for_test(3),
        },
        ClientMessage::Quest(super::QuestAsk::Talk {
            town: ChunkPos { x: 2, y: -1 },
            building: 4,
        }),
        ClientMessage::Quest(super::QuestAsk::Log),
        ClientMessage::Quest(super::QuestAsk::Inn(super::InnAsk::Talk {
            mob: Id::for_test(6),
        })),
        ClientMessage::Quest(super::QuestAsk::Inn(super::InnAsk::Accept(
            crate::tutorial::InnQuest::Cooking,
        ))),
        ClientMessage::Mark(super::MarkAsk::Add {
            at: (-3, 70),
            icon: crate::map_mark::MarkIcon::Camp,
            colour: crate::map_mark::MarkColour::Cyan,
        }),
        ClientMessage::Mark(super::MarkAsk::Remove(Id::for_test(5))),
        ClientMessage::Door(super::DoorAsk::Open { x: -2, y: 5 }),
        ClientMessage::Door(super::DoorAsk::CloseNear),
        ClientMessage::Door(super::DoorAsk::DevAll { open: false }),
        ClientMessage::Pick { x: 4, y: -9 },
        ClientMessage::DevHerbs(super::DevHerbs::Learn("roseroot".to_owned())),
        ClientMessage::DevHerbs(super::DevHerbs::LearnAll),
        ClientMessage::DevHerbs(super::DevHerbs::ForgetAll),
        ClientMessage::Face(crate::facing::Heading(40_000)),
        ClientMessage::Trade(super::TradeAsk::Buy {
            item: Id::for_test(4),
            at: Some(crate::trade::BoxPlace {
                x: 1,
                y: 2,
                rotation: Rotation::Quarter,
            }),
        }),
        ClientMessage::Trade(super::TradeAsk::Buy {
            item: Id::for_test(4),
            at: None,
        }),
        ClientMessage::Trade(super::TradeAsk::Pay(Some(-12))),
        ClientMessage::Trade(super::TradeAsk::Complete),
        ClientMessage::Trade(super::TradeAsk::Offer(crate::trade::Offer {
            item: Id::for_test(4),
            count: 3,
            x: 7,
            y: 0,
            rotation: Rotation::None,
        })),
        ClientMessage::Trade(super::TradeAsk::Lock { version: 3 }),
        ClientMessage::Trade(super::TradeAsk::Unlock),
        ClientMessage::Trade(super::TradeAsk::Sell {
            item: Id::for_test(5),
            count: 2,
        }),
        ClientMessage::Trade(super::TradeAsk::Clear),
        ClientMessage::Trade(super::TradeAsk::Answer {
            by: Id::for_test(8),
            allow: false,
        }),
        ClientMessage::Trade(super::TradeAsk::TakeAll),
        ClientMessage::SetTrading(crate::trade::TradingSetting::Never),
        ClientMessage::DropItem {
            item: Id::for_test(5),
        },
        ClientMessage::TakeFromGround {
            item: Id::for_test(6),
            to: Holder::Inventory,
            x: 1,
            y: 2,
            rotation: Rotation::Quarter,
        },
        ClientMessage::WearFromGround {
            item: Id::for_test(7),
            at: crate::wear::WearAt::Usual,
        },
        ClientMessage::BinFromGround {
            item: Id::for_test(8),
        },
        ClientMessage::DevSetCreature {
            kind: CreatureKind::Chicken,
            how: crate::protocol::KindChange::Temporary,
        },
        ClientMessage::DevVitals(super::DevVitals::Hurt(4)),
        ClientMessage::DevSkills {
            who: None,
            change: super::DevSkills::LearnSome,
        },
        ClientMessage::ActionBar(crate::ability::BarChange::Swap { a: 0, b: 9 }),
        ClientMessage::DevDetectMonsters(true),
        ClientMessage::DevTruesight(true),
        ClientMessage::DevGodMode(true),
        ClientMessage::DevKillMob {
            mob: Id::for_test(9),
        },
        ClientMessage::LookUpItems(vec![Id::for_test(10), Id::for_test(11)]),
        ClientMessage::DevTeleport { x: -3, y: 4 },
        ClientMessage::DevGoToWorld {
            seed: Some(77),
            gate: Some(3),
        },
        ClientMessage::EnterGate { entrance: 5 },
        ClientMessage::DevSetWorldClock {
            minutes: Some(90.5),
            rate: ClockRate::new(3, 2),
        },
        ClientMessage::DevBackToStart,
        ClientMessage::DevToHall {
            seed: None,
            gate: None,
        },
        ClientMessage::DevToInn,
        ClientMessage::DevLightning,
        ClientMessage::DevFog,
        ClientMessage::DevGates(DevGates::Relight),
        ClientMessage::DevGates(DevGates::Skip { ticks: 72_000 }),
        ClientMessage::DevGates(DevGates::Won(true)),
        ClientMessage::DevGates(DevGates::Runes(true)),
        ClientMessage::DevGates(DevGates::DialKey),
        ClientMessage::Astrolabe(AstrolabeAsk::Beyond(crate::rune::TriedKey([31; 8]))),
        ClientMessage::Astrolabe(AstrolabeAsk::Turn { forward: true }),
        ClientMessage::Astrolabe(AstrolabeAsk::Planet { seed: 77 }),
        ClientMessage::Astrolabe(AstrolabeAsk::Rune {
            at: 6,
            from: 3,
            to: 31,
        }),
        ClientMessage::Astrolabe(AstrolabeAsk::Close),
        ClientMessage::DevRevealPois,
        ClientMessage::DevRevealMap,
        ClientMessage::DevForgetMap,
        ClientMessage::DevForgetMapOnServer,
        ClientMessage::DevGenerateSite {
            kind: PoiKind::Castle,
            seed: 9,
            ruin: 2,
        },
        ClientMessage::DevGenerateArea(crate::site::DevArea {
            size: 64,
            layout: crate::site::DevLayout::Moat,
            mobs: crate::site::DevMobs::Kind {
                kind: crate::creature::CreatureKind::Wolf,
                count: 3,
            },
            seed: 5,
        }),
        ClientMessage::DevMobs(super::DevMobTool::Create(super::DevMob {
            kind: crate::creature::CreatureKind::Goblin,
            x: -4,
            y: 9,
            attitude: Some(crate::sheet::Feeling::Friendly),
            gear: true,
            still: true,
            void: true,
            boss: true,
            seed: 12,
        })),
        ClientMessage::DevFurniture(super::DevFurniture::Piece(crate::furniture::Piece {
            at: (3, -2),
            size: (1, 2),
            facing: crate::door::Side::West,
            material: crate::furniture::Material::Wood(crate::furniture::Wood::Elm),
            furniture: crate::furniture::Furniture::Bench {
                style: crate::furniture::BenchStyle::BoardEnded,
            },
        })),
        ClientMessage::DevFurniture(super::DevFurniture::Decor(crate::decor::Decor::Rug {
            at: (2, -1),
            size: (3, 2),
            rug: crate::decor::Rug {
                pattern: crate::decor::RugPattern::Medallion,
                colour: crate::decor::RugColour::Indigo,
            },
        })),
        ClientMessage::DevGoToPlace(super::DevGoToPlace {
            place: crate::debug_report::Where::Site {
                seed: crate::rng::Seed::new(5),
                x: 70,
                y: -3,
                chunk: crate::poi::ChunkPos { x: 1, y: -1 },
                kind: crate::poi::PoiKind::RockCave,
                ruined: false,
                level: 2,
                levels: 4,
                at: crate::spot::Spot::new(500, -260),
                heading: crate::facing::Heading::EAST,
            },
            planet: Some(77),
            dev: None,
            clock: Some(crate::debug_report::ReportClock {
                minutes: 900.0,
                rate: crate::world::ClockRate::default(),
            }),
        }),
        ClientMessage::DevMobs(super::DevMobTool::Inspect(crate::id::Id::for_test(4))),
        ClientMessage::DevMobs(super::DevMobTool::Freeze(true)),
        ClientMessage::DevEnterSite {
            kind: PoiKind::Crypt,
            seed: 3,
            level: 1,
            ruin: 2,
        },
    ];
    let server = vec![
        ServerMessage::Lockdown(true),
        ServerMessage::Chat(crate::chat::ChatLine {
            kind: crate::chat::ChatKind::TellFrom,
            name: "Brin".into(),
            mark: None,
            place: crate::chat::Where::HallOrInn,
            text: "hi".into(),
            args: Vec::new(),
        }),
        ServerMessage::Chat(crate::chat::ChatLine::system(
            crate::chat::SystemLine::NotOnline { name: "Odo".into() },
        )),
        ServerMessage::Herbs(crate::herb::Herbs::built_in()),
        ServerMessage::DevMobInfo {
            mob: crate::id::Id::for_test(4),
            lines: vec!["Goblin".into(), "Doing: Idle".into()],
        },
        ServerMessage::LoginOptions {
            methods: vec![LoginMethod::Guest],
            address: Some("https://game.example.com".into()),
        },
        ServerMessage::Characters {
            list: vec![ListedCharacter {
                summary: CharacterSummary {
                    id: CharacterId(crate::id::Id::for_test(1)),
                    name: "Some One".into(),
                    last_played: 99,
                    created: 42,
                },
                kind: crate::creature::CreatureKind::default(),
                appearance: crate::sheet::Appearance::default(),
                worn: Vec::new(),
                sheet: crate::sheet::Sheet::default(),
                difficulty: Some(crate::difficulty::Difficulty::Hard),
            }],
            can_create: true,
            difficulties: crate::difficulty::Difficulties::ALL,
        },
        ServerMessage::CharacterRefused("Bo is taken: choose another name".into()),
        ServerMessage::Killed { permanent: true },
        ServerMessage::Difficulty {
            current: Some(crate::difficulty::Difficulty::Easy),
            allowed: crate::difficulty::Difficulties::ALL,
        },
        ServerMessage::Welcome {
            name: "Brin".into(),
            character: Some(super::CharacterId(crate::id::Id::NOBODY)),
            world: WorldInfo {
                id: crate::world::WorldSeed::new(7).id(),
                terrain_seed: Seed::new(8),
                world_map_version: 1,
                gates: vec![GateInfo {
                    entrance: 3,
                    x: 40,
                    y: -12,
                    place: 1_234_567,
                }],
            },
            time: WorldTime::at(5.25, 2.0, ClockRate::NORMAL),
            server_clock: 2.0,
            x: -4,
            y: 9,
            debug_tools: crate::role::DebugTool::ALL.into(),
            can_pause: true,
            stacks: StackLimits::default(),
            role: crate::role::RoleBadge {
                id: crate::role::RoleId::new(crate::role::ADMIN),
                name: "Admin".into(),
                title: Some("Archmage".into()),
            },
            powers: crate::role::Powers {
                permissions: [crate::role::Permission::LookUp].into(),
                grants: [crate::role::RoleId::new(crate::role::MODERATED)].into(),
                appears_as: Default::default(),
            },
            shown: crate::role::ShownRole {
                current: crate::role::RoleId::new(crate::role::PLAYER),
                choices: Vec::new(),
            },
        },
        ServerMessage::Role(super::RoleAnswer::Shown(crate::role::ShownRole::default())),
        ServerMessage::Role(super::RoleAnswer::Found(super::FoundAccount {
            character: CharacterId(crate::id::Id::for_test(3)),
            name: "Brin".into(),
            others: vec!["Bo".into()],
            guest: false,
            yours: false,
            role: crate::role::RoleBadge {
                id: crate::role::RoleId::new(crate::role::BANNED),
                name: "Banned".into(),
                title: None,
            },
            until: Some("2026-11-10 10:00:00 UTC".into()),
            reason: "spam".into(),
            source: super::RoleSource::Hand,
            discord_linked: true,
            may_follow_discord: false,
            may_give: Vec::new(),
        })),
        ServerMessage::ForgetWorldMap,
        ServerMessage::Hour(6),
        ServerMessage::Lightning {
            flash: true,
            strike: Some(Strike {
                x: -40,
                y: 7,
                seed: 9,
            }),
        },
        ServerMessage::Weather(super::LevelWeather {
            fog: 40,
            snow_lies: true,
            precipitates: true,
        }),
        ServerMessage::WorldClock(WorldTime::at(405.0, 10.0, ClockRate::NORMAL)),
        ServerMessage::Paused {
            paused: true,
            clock: 405.0,
        },
        ServerMessage::Pong {
            sent: 1.5,
            clock: 6.75,
        },
        ServerMessage::Refused("no".into()),
        ServerMessage::TradeStock {
            with: Id::for_test(3),
            items: Vec::new(),
        },
        ServerMessage::Trade(super::TradeNews::Opened {
            with: Id::for_test(3),
            rates: crate::trade::Rates::default(),
            shop: crate::site::BuildingKind::Blacksmith,
        }),
        ServerMessage::Trade(super::TradeNews::State(crate::trade::ShopTrade::new(
            Id::for_test(3),
        ))),
        ServerMessage::Trade(super::TradeNews::Between(crate::trade::Between {
            with: Id::for_test(8),
            mine: crate::trade::Side::default(),
            theirs: crate::trade::Side {
                offers: Vec::new(),
                locked: true,
            },
            hireling: true,
            version: 4,
        })),
        ServerMessage::Trade(super::TradeNews::Asked {
            by: Id::for_test(8),
            name: "Ada".into(),
        }),
        ServerMessage::Trade(super::TradeNews::Received(crate::trade::Received {
            items: vec![crate::item::Item::new(
                Id::for_test(9),
                crate::item::ItemKind::Dagger,
            )],
        })),
        ServerMessage::Trade(super::TradeNews::Setting(
            crate::trade::TradingSetting::Allow,
        )),
        ServerMessage::Trade(super::TradeNews::Ended {
            with: Id::for_test(8),
            why: super::TradeEnd::Exchanged,
        }),
        ServerMessage::Trade(super::TradeNews::Ended {
            with: Id::for_test(3),
            why: super::TradeEnd::Completed {
                paid: -4,
                payment: crate::trade::Payment::Haggled { copper: 1 },
            },
        }),
        ServerMessage::Quest(super::QuestNews::Markers {
            town: ChunkPos { x: 2, y: -1 },
            markers: vec![
                (4, super::Marker::Available(crate::quest::QuestKind::Daily)),
                (5, super::Marker::Locked),
                (6, super::Marker::Taken),
            ],
        }),
        ServerMessage::Quest(super::QuestNews::Inn(super::InnNews::Talk {
            mob: Id::for_test(6),
            occupation: crate::mob::Occupation::Innkeeper,
            offer: Some(super::InnOffer {
                quest: crate::tutorial::InnQuest::Ale,
                state: super::InnOfferState::Ready,
            }),
        })),
        ServerMessage::Quest(super::QuestNews::Inn(super::InnNews::Book {
            entries: vec![super::InnEntry {
                quest: crate::tutorial::InnQuest::Hall,
                state: super::QuestState::Taken,
                counts: vec![1, 0, 0],
            }],
            tracked: Some(crate::tutorial::InnQuest::Hall),
        })),
        ServerMessage::Quest(super::QuestNews::Inn(super::InnNews::Began(
            crate::tutorial::InnQuest::BrokenGates,
        ))),
        ServerMessage::Quest(super::QuestNews::Inn(super::InnNews::WayBack(Some((7, 9))))),
        ServerMessage::Quest(super::QuestNews::Inn(super::InnNews::Markers(vec![(
            Id::for_test(6),
            super::Marker::Ready(crate::quest::QuestKind::Normal),
        )]))),
        ServerMessage::Quest(super::QuestNews::Inn(super::InnNews::Dots(vec![(20, -3)]))),
        ServerMessage::Quest(super::QuestNews::Talk {
            town: ChunkPos { x: 2, y: -1 },
            building: 4,
            offers: vec![super::Offer {
                id: crate::quest::QuestId {
                    town: ChunkPos { x: 2, y: -1 },
                    slot: crate::quest::Slot::Feeder,
                },
                kind: crate::quest::QuestKind::Normal,
                giver: crate::story::Person {
                    kind: crate::creature::CreatureKind::Human,
                    gender: crate::gender::Gender::Female,
                    given: "Mara".into(),
                    family: Some("Tull".into()),
                },
                state: super::OfferState::Locked(vec![
                    super::Hint::Standing {
                        least: crate::quest::Standing::Known,
                    },
                    super::Hint::Earlier,
                    super::Hint::Ahead(super::Ahead::Found),
                ]),
            }],
        }),
        ServerMessage::Quest(super::QuestNews::Planets(vec![super::PlanetQuests {
            world: crate::world::WorldSeed::new(5).id(),
            code: crate::hall::GateCode::of_planet(crate::world::WorldSeed::new(5)),
            here: false,
            taken: true,
            ready: true,
        }])),
        ServerMessage::Quest(super::QuestNews::Tracked(None)),
        ServerMessage::Marks(super::MarkNews::All(vec![crate::map_mark::MapMark {
            id: Id::for_test(6),
            at: (40, -8),
            icon: crate::map_mark::MarkIcon::Logs,
            colour: crate::map_mark::MarkColour::White,
            auto: true,
            pile: Some(crate::spot::Spot::new(9_720, -1_800)),
        }])),
        ServerMessage::Marks(super::MarkNews::Removed(Id::for_test(6))),
        ServerMessage::Quest(super::QuestNews::Dots(vec![super::QuestDots {
            id: crate::quest::QuestId {
                town: crate::poi::ChunkPos { x: 1, y: -2 },
                slot: crate::quest::Slot::Feeder,
            },
            cells: vec![(4, -7)],
        }])),
        ServerMessage::Quest(super::QuestNews::Bosses(vec![
            super::BossMark {
                id: crate::id::Id::for_test(9),
                sign: super::BossSign::Unknown,
            },
            super::BossMark {
                id: crate::id::Id::for_test(10),
                sign: super::BossSign::Quest(crate::quest::QuestKind::Normal),
            },
        ])),
        ServerMessage::Quest(super::QuestNews::Finds(vec![super::FindMark {
            at: crate::spot::Spot::new(250, -30),
            sign: super::BossSign::Unknown,
        }])),
        ServerMessage::Quest(super::QuestNews::Ahead(vec![super::DoneAhead {
            id: crate::quest::QuestId {
                town: crate::poi::ChunkPos { x: 1, y: -2 },
                slot: crate::quest::Slot::Feeder,
            },
            kind: crate::quest::QuestKind::Normal,
            ahead: super::Ahead::Slain,
        }])),
        ServerMessage::GroundItems {
            bags: vec![crate::spot::Spot::new(1, -2)],
            items: Vec::new(),
        },
        ServerMessage::GroundSeen {
            at: crate::spot::Spot::new(1, -2),
            load: Load::Half,
        },
        ServerMessage::GroundGone {
            at: crate::spot::Spot::new(1, -2),
        },
        ServerMessage::Keepers(vec![super::Keeper {
            building: 3,
            id: Id::for_test(4),
            person: crate::story::Person {
                kind: crate::creature::CreatureKind::Human,
                gender: crate::gender::Gender::Female,
                given: "Mara".to_owned(),
                family: Some("Tull".to_owned()),
            },
        }]),
        ServerMessage::WorldChunk(WorldChunk {
            chunk: ChunkPos { x: 1, y: -2 },
            poi: Some(SeenPoi {
                kind: PoiKind::Castle,
                look: PoiLook::Town {
                    buildings: 9,
                    wall: None,
                    millers: 1,
                },
                chunk: ChunkPos { x: 1, y: -2 },
                x: 70,
                y: -100,
            }),
            name: Some("Village of Thornbury".into()),
        }),
        ServerMessage::WorldChunk(WorldChunk {
            chunk: ChunkPos { x: 0, y: 0 },
            poi: None,
            name: None,
        }),
        ServerMessage::Road(crate::road::Road {
            link: crate::road::RoadLink::new(ChunkPos { x: 2, y: 0 }, ChunkPos { x: 1, y: -1 }),
            kind: crate::road::RoadKind::Track,
            points: vec![(70, -10), (71, -9), (-3, 4)],
        }),
        ServerMessage::EnterLevel(LevelInfo {
            kind: LevelKind::Poi(PoiKind::RockCave),
            ruined: true,
            building: false,
            index: 1,
            levels: 3,
            basement: false,
            bounds: (-20, -10, 40, 30),
            arrival: crate::spot::Spot::new(4 * 240, 5 * 240 + 17),
            entering_site: true,
            place_name: None,
            ground: Default::default(),
        }),
        ServerMessage::RememberedLevel(RememberedLevel {
            index: 2,
            bounds: (-20, -10, 40, 30),
            walls: Vec::new(),
            chunks: vec![LevelChunk {
                chunk: (0, 0),
                mask: 1,
                cells: vec![Cell::Floor],
                stairs: Vec::new(),
                doors: Vec::new(),
                furniture: Vec::new(),
                decor: Vec::new(),
                herbs: Vec::new(),
                fruit: Vec::new(),
                vegetables: Vec::new(),
                fungi: Vec::new(),
                felled: Vec::new(),
                trees: Vec::new(),
                campfires: Vec::new(),
                remembered: true,
            }],
        }),
        ServerMessage::Buildings(vec![crate::site::BuildingLook {
            id: 3,
            kind: crate::site::BuildingKind::Bank,
            walls: crate::site::WallKind::Brick,
            roof: crate::site::RoofKind::SlateTiles,
            rects: vec![crate::site::Rect {
                x: 1,
                y: -2,
                width: 3,
                height: 4,
            }],
            door: (2, -2),
            faces: (0, -1),
        }]),
        ServerMessage::Fields(vec![crate::site::FieldLook {
            rect: crate::site::Rect {
                x: -12,
                y: 3,
                width: 8,
                height: 9,
            },
            livestock: false,
            variety: 77,
            orchard: true,
            pen: None,
        }]),
        ServerMessage::Walls(vec![crate::site::WallLook {
            rect: crate::site::Rect {
                x: -4,
                y: -5,
                width: 40,
                height: 36,
            },
            material: crate::site::WallMaterial::Log,
            gates: vec![crate::site::Gate {
                x: 15,
                y: 30,
                runs_east_west: true,
            }],
            towers: vec![crate::site::Rect {
                x: -7,
                y: -8,
                width: 7,
                height: 7,
            }],
            gaps: vec![(3, -5)],
        }]),
        ServerMessage::LevelCells(LevelChunk {
            chunk: (-1, 2),
            mask: 0b101,
            cells: vec![Cell::Floor, Cell::Door],
            stairs: vec![SeenStairs {
                open_to_sky: false,
                x: -6,
                y: 16,
                direction: StairsDirection::Down,
                descends: (0, 1),
                style: StairsStyle::Spiral,
            }],
            doors: vec![crate::door::DoorLook {
                x: -6,
                y: 16,
                swing: crate::door::Swing::Open(crate::door::Side::North),
                material: crate::material::Material::Wood,
                style: crate::door::DoorStyle::Plain,
                lock: true,
            }],
            furniture: vec![crate::furniture::Piece {
                at: (-6, 15),
                size: (3, 2),
                facing: crate::door::Side::East,
                material: crate::furniture::Material::Wood(crate::furniture::Wood::Walnut),
                furniture: crate::furniture::Furniture::Chair {
                    style: crate::furniture::ChairStyle::LadderBack,
                    arms: true,
                },
            }],
            decor: vec![crate::decor::Decor::Wall {
                wall: (-6, 14),
                face: crate::door::Side::South,
                hanging: crate::decor::Hanging::Sconce,
            }],
            herbs: vec![super::SeenHerb {
                x: -6,
                y: 16,
                patch: crate::herb::HerbPatch {
                    herb: "chamomile".into(),
                    phase: 1234,
                    picked: Some(98_765),
                },
            }],
            fruit: vec![super::SeenFruit {
                x: -5,
                y: 16,
                plant: crate::fruit::FruitPlant {
                    fruit: "apple".into(),
                    phase: 4321,
                    picked: None,
                },
            }],
            vegetables: vec![super::SeenVegetable {
                x: -4,
                y: 16,
                plant: crate::vegetable::VegetablePlant {
                    vegetable: "turnip".into(),
                    phase: 777,
                    picked: Some(12),
                },
            }],
            fungi: vec![super::SeenFungus {
                x: -2,
                y: 16,
                patch: crate::fungus::FungusPatch {
                    fungus: "glowcap".into(),
                    phase: 99,
                    picked: Some(40),
                },
            }],
            felled: vec![super::SeenFelled {
                x: -3,
                y: 16,
                stage: crate::tree::TreeStage::Young,
            }],
            trees: vec![super::SeenTree {
                x: -3,
                y: 16,
                kind: crate::tree::TreeKind::Oak,
            }],
            campfires: vec![super::SeenCampfire {
                x: -2,
                y: 16,
                pieces: 3,
            }],
            remembered: true,
        }),
        ServerMessage::CastEnded,
        ServerMessage::Breath(super::BreathNews::Begun {
            who: crate::id::Id::for_test(5),
            mouth: 0,
            kind: crate::breath::BreathKind::Steam,
            millis: 1500,
        }),
        ServerMessage::Breath(super::BreathNews::Out {
            who: crate::id::Id::for_test(5),
            mouth: 0,
            kind: crate::breath::BreathKind::Cold,
            from: crate::spot::Spot::middle_of((3, 4)),
            ends: vec![crate::spot::Spot::middle_of((8, 4))],
        }),
        ServerMessage::Breath(super::BreathNews::Over(crate::id::Id::for_test(5))),
        ServerMessage::TreeChopped {
            x: -3,
            y: 16,
            done: 450,
        },
        ServerMessage::Pick(super::PickNews::Picked {
            x: -6,
            y: 16,
            herb: "chamomile".into(),
            quality: crate::item::Quality::Uncommon,
            count: 3,
        }),
        ServerMessage::Pick(super::PickNews::PickedFruit {
            x: -5,
            y: 16,
            fruit: "apple".into(),
            count: 4,
        }),
        ServerMessage::Pick(super::PickNews::PickedVegetable {
            x: -4,
            y: 16,
            vegetable: "turnip".into(),
            count: 2,
        }),
        ServerMessage::Pick(super::PickNews::PickedFungus {
            x: -2,
            y: 16,
            fungus: "glowcap".into(),
            count: 3,
            named: true,
        }),
        ServerMessage::Pick(super::PickNews::Started {
            x: 2,
            y: -3,
            takes: 36,
        }),
        ServerMessage::Pick(super::PickNews::Refused { x: 1, y: -2 }),
        ServerMessage::DoorRefused {
            x: 3,
            y: -4,
            locked: true,
        },
        ServerMessage::OnWorldMap { x: 100, y: -4 },
        ServerMessage::WildernessWindow {
            bounds: (-64, 128, 192, 192),
        },
        ServerMessage::EnterHall {
            at: crate::spot::Spot::new(8 * 240, 30),
            origin: 1 << 32,
        },
        ServerMessage::Teleported { x: 6, y: -7 },
        ServerMessage::Position {
            map: 1,
            step: 30,
            x: -2,
            y: 5,
        },
        ServerMessage::Sheet(Sheet::new(CreatureKind::Horse)),
        ServerMessage::Clock { tick: 123_456 },
        ServerMessage::Tutorial(Tutorial::WayInn),
        ServerMessage::DevPlace(super::PlaceAnswer::Arrived {
            heading: crate::facing::Heading::SOUTH,
        }),
        ServerMessage::DevPlace(super::PlaceAnswer::Refused(super::PlaceRefusal::NoSuchPoi)),
        ServerMessage::Vitals {
            who: None,
            health: crate::vitals::VitalNow {
                value: crate::vitals::Points(3_500),
                most: 20,
                refills_in: 150,
                refill: 3_000,
                restore: 1_000,
                restore_ends_in: 600,
                deadly: true,
                drain: 1_000,
            },
            mana: crate::vitals::VitalNow::default(),
        },
        ServerMessage::VisitedGates(vec![3, 175_562_835]),
        ServerMessage::Gates(GateNews::Near(vec![BrokenGate {
            place: 175_562_835,
            state: crate::dark_gate::GateState::Recovering { share: 512 },
            open: true,
        }])),
        ServerMessage::Gates(GateNews::Own {
            runes: crate::rune::KnownRunes::default(),
            won: true,
            past: false,
            learnt: Some(31),
        }),
        ServerMessage::Gates(GateNews::Dark),
        ServerMessage::Gates(GateNews::NoGate(crate::hall::GateCode([31; 7]))),
        ServerMessage::Gates(GateNews::Unmoved),
        ServerMessage::Gates(GateNews::Beyond(BeyondNews::Answers)),
        ServerMessage::Gates(GateNews::Beyond(BeyondNews::Resting { ticks: 12_000 })),
        ServerMessage::Gates(GateNews::ShutIn),
        ServerMessage::Gates(GateNews::Astrolabe(ChosenGate {
            place: 175_562_835,
            state: crate::dark_gate::GateState::Dark,
            open: false,
        })),
        ServerMessage::EntitySeen(EntityLook {
            id: Id(uuid::Uuid::from_u128(4)),
            kind: CreatureKind::Giant,
            gender: crate::gender::Gender::Male,
            name: Some("Brin".into()),
            appearance: Appearance::default(),
            feeling: crate::sheet::Feeling::Friendly,
            x: 3,
            y: -4,
            worn: Vec::new(),
            mark: Some(crate::role::RoleBadge {
                id: crate::role::RoleId::new(crate::role::MODERATOR),
                name: "Moderator".into(),
                title: None,
            }),
            heading: crate::facing::Heading::WEST,
            boss: Some(crate::mob::BossLook {
                boss: crate::story::Boss::new(CreatureKind::Giant, crate::rng::Seed::new(3)),
                tier: crate::item::Quality::Rare,
            }),
            rank: Some(crate::mob::BossRank::Silver),
            void: true,
            stage: crate::livestock::Stage::Juvenile,
            light: crate::lantern::LANTERN_LIGHT,
            never_trades: true,
            sneaking: true,
            title: None,
            size: Some(crate::creature::Size::Small),
            flight: None,
            asleep: false,
            gripping: false,
            companion: None,
            health: crate::mob::HealthSeen {
                left: 250,
                calm_in: 199,
            },
        }),
        ServerMessage::Moves(vec![crate::protocol::Stretch {
            id: Id(uuid::Uuid::from_u128(4)),
            from: (4, -4),
            to: (1200, -960),
            ticks: 12,
        }]),
        ServerMessage::Turned(vec![(
            Id(uuid::Uuid::from_u128(4)),
            crate::facing::Heading::NORTH,
        )]),
        ServerMessage::EntityGone {
            id: Id(uuid::Uuid::from_u128(4)),
            died: true,
        },
        ServerMessage::ActionBar(crate::ability::ActionBar::default()),
        ServerMessage::ItemsLookedUp {
            found: vec![crate::item::Item::new(Id::for_test(10), ItemKind::Ring)],
            unknown: vec![Id::for_test(11)],
        },
        ServerMessage::Inventory({
            let mut inventory = Inventory::default();
            let pouch = crate::item::Item::new(Id(uuid::Uuid::from_u128(1)), ItemKind::Pouch);
            inventory
                .give(pouch, StackLimits::NONE, &mut crate::id::stand_ins())
                .unwrap();
            // A counted stack: its count goes with it.
            let coins = crate::item::Item {
                count: 37,
                ..crate::item::Item::new(Id::for_test(2), ItemKind::SilverCoin)
            };
            inventory
                .give(coins, StackLimits::NONE, &mut crate::id::stand_ins())
                .unwrap();
            inventory
        }),
    ];
    (client, server)
}

#[test]
fn every_message_survives_the_link() {
    let (client, server) = local_pair();
    let (to_server, to_client) = every_message();
    for message in &to_server {
        assert!(client.send(message));
        assert_eq!(server.receive(), Ok(Some(message.clone())));
    }
    for message in &to_client {
        assert!(server.send(message));
        assert_eq!(client.receive(), Ok(Some(message.clone())));
    }
    assert_eq!(client.receive(), Ok(None));
}

#[test]
fn a_link_knows_when_the_other_end_has_gone() {
    let (client, server) = local_pair();
    drop(server);
    assert_eq!(client.receive(), Err(LinkError::Closed));
    assert!(!client.send(&ClientMessage::UseExit));
}

#[test]
fn wires_carry_the_bytes_both_ways() {
    // Two wired links joined by their wires, as over a socket.
    let (client, client_wire) = wired::<ClientMessage, ServerMessage>();
    let (server, server_wire) = wired::<ServerMessage, ClientMessage>();
    let (to_server, to_client) = every_message();
    for message in &to_server {
        assert!(client.send(message));
        let bytes = client_wire.take().unwrap().unwrap();
        assert!(server_wire.deliver(bytes));
        assert_eq!(server.receive(), Ok(Some(message.clone())));
    }
    for message in &to_client {
        assert!(server.send(message));
        let bytes = server_wire.take().unwrap().unwrap();
        assert!(client_wire.deliver(bytes));
        assert_eq!(client.receive(), Ok(Some(message.clone())));
    }
    // Garbage from the socket is noticed, not misread.
    assert!(server_wire.deliver(vec![0xff, 0xff, 0xff]));
    assert_eq!(server.receive(), Err(LinkError::Garbled));
    // Either side going is noticed by the other.
    drop(client);
    assert_eq!(client_wire.take(), Err(LinkError::Closed));
    drop(server_wire);
    assert_eq!(server.receive(), Err(LinkError::Closed));
}

#[test]
fn a_counted_link_says_what_is_unread_and_hands_on_what_is_sent() {
    let (sent, taken) = std::sync::mpsc::channel();
    let (link, far) =
        super::link::counted::<ServerMessage, ClientMessage>(move |bytes| sent.send(bytes).is_ok());
    let bytes = postcard::to_allocvec(&ClientMessage::UseExit).unwrap();
    assert_eq!(far.unread(), 0);
    assert!(far.deliver(bytes.clone()) && far.deliver(bytes));
    let both = far.unread();
    assert_eq!(link.receive().unwrap(), Some(ClientMessage::UseExit));
    assert_eq!(far.unread() * 2, both);
    link.receive().unwrap();
    assert_eq!(far.unread(), 0);
    assert!(link.send(&ServerMessage::ForgetWorldMap));
    assert!(taken.recv().is_ok());
    drop(link);
    // Nothing can be sent any more, and nothing taken.
    assert!(taken.recv().is_err() && !far.deliver(Vec::new()));
}
