//! What a client asks to do that takes time, queued behind its steps.

use shared::id::Id;
use shared::movement::Step;
use shared::poi::ChunkPos;
use shared::spot::Spot;

use crate::ground::GroundAction;

/// Something that takes time, waiting its turn. Things that depend on where the
/// player is have to wait behind the steps that lead there.
#[derive(Clone, Debug)]
pub(super) enum Action {
    Step {
        number: u32,
        /// How many steps, moves and teleports the client had sent with it,
        /// by the server's own count (`StepCount::sent`): stumbles go by
        /// this, `number` only says which one is being answered.
        count: u32,
        step: Step,
    },
    /// A move on a level or in the Hall, to here (units, as the client
    /// counts them).
    Move {
        number: u32,
        /// As a step's.
        count: u32,
        to: Spot,
    },
    /// A Teleport's move, straight to here (`messages/teleport.rs`).
    Teleport {
        number: u32,
        to: shared::spot::Spot,
    },
    EnterSite {
        chunk: ChunkPos,
    },
    EnterGate {
        entrance: u8,
    },
    UseExit,
    Down,
    Up,
    OpenTrade {
        with: Id,
    },
    Trade(shared::protocol::TradeAsk),
    Quest(shared::protocol::QuestAsk),
    Ground(GroundAction),
    UseAbility {
        ability: shared::ability::Ability,
        /// `None`: on themselves.
        target: Option<Id>,
    },
    Door(shared::protocol::DoorAsk),
    /// Working a trap's safety (`sites::traps::answer_trap`).
    Trap(shared::trap::TrapAsk),
    /// Eating one of this (`consume.rs`).
    Consume {
        item: Id,
    },
    /// Pouring one container into another (`pour.rs`).
    Pour {
        from: Id,
        into: Id,
    },
    /// Filling a lantern from a bottle of oil (`lantern.rs`).
    FillLantern {
        lantern: Id,
        bottle: Id,
    },
    /// Harvesting the herb patch or fruit plant here (`pick_herb.rs`,
    /// `pick_fruit.rs`).
    Pick {
        x: i64,
        y: i64,
    },
    /// The harvest itself, once a `Pick`'s time has passed (`pick_herb/start.rs`).
    Picking {
        x: i64,
        y: i64,
    },
    /// Putting a tool on a crafting bench or taking one off (`bench.rs`).
    Bench(shared::protocol::BenchAsk),
    /// Putting part of a stack on one (`PartMove::PutOnBench`), lifted out
    /// when its turn comes.
    PutPart {
        bench: (i64, i64),
        on_top: bool,
        item: Id,
        part: crate::ground::StackPart,
    },
    /// Reading a scroll into the recipe book or taking a recipe out
    /// (`recipe_book.rs`).
    Recipe(shared::protocol::RecipeAsk),
    /// Scribing or learning a spell scroll (`SpellbookAsk::Scribe`, `Learn`).
    Scroll(shared::protocol::SpellbookAsk),
    /// Looking into a corpse or taking a part (`butcher.rs`); `now` once a
    /// part's time has passed.
    Butcher {
        ask: shared::protocol::ButcherAsk,
        now: bool,
    },
    /// Putting out the fire faced (`campfire/extinguish.rs`).
    Extinguish,
    /// Relighting the dark gate beside them (`connections/combat/relight.rs`).
    Relight,
    /// Choosing on their Astrolabe (`dark_gates::choose_on_astrolabe`).
    Astrolabe(shared::astrolabe::AstrolabeAsk),
}

impl Action {
    /// A step's or move's number, as the client counts them.
    pub(super) fn number(&self) -> Option<u32> {
        match *self {
            Self::Step { number, .. }
            | Self::Move { number, .. }
            | Self::Teleport { number, .. } => Some(number),
            _ => None,
        }
    }
}

impl super::Client {
    /// Queues an action behind the steps before it, unless far too much waits
    /// already: then it isn't done, and the client is put right on what it may
    /// have shown done. `false` if the client has gone.
    pub(super) fn queue(&mut self, action: Action) -> bool {
        if self.waiting.len() < super::waiting::MOST_WAITING_IN_ALL {
            self.waiting.push_back(action);
            return true;
        }
        match action {
            Action::Ground(_) | Action::PutPart { .. } => self.send_inventory(),
            _ => true,
        }
    }

    /// Counts the step numbered `number`, meant for `map`, and queues it.
    pub(super) fn queue_step(&mut self, map: u32, number: u32, step: Step) -> bool {
        self.queue_sent(map, |count| Action::Step {
            number,
            count,
            step,
        })
    }

    /// As `queue_step`, for a move on a level.
    pub(super) fn queue_level_move(&mut self, map: u32, number: u32, to: Spot) -> bool {
        self.queue_sent(map, |count| Action::Move { number, count, to })
    }

    /// Counts a step, move or teleport sent (each one, as the client numbers
    /// them) and queues it, given the count, unless it is meant for a map the
    /// player has since left. Always stays.
    pub(super) fn queue_sent(&mut self, map: u32, action: impl FnOnce(u32) -> Action) -> bool {
        let count = self.steps.count_sent();
        map != self.map || self.queue_move(action(count))
    }

    /// Queues a step or move, unless too many wait already (its `Position`
    /// then puts the client right). Always stays.
    fn queue_move(&mut self, action: Action) -> bool {
        let Some(number) = action.number() else {
            return true;
        };
        if self.waiting.len() < super::waiting::MOST_WAITING {
            self.waiting.push_back(action);
        } else {
            self.steps.dealt_with(number);
        }
        true
    }
}
