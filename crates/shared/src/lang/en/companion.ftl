# Companions: why an ask was refused (`shared::companion::CompanionRefusal`).

companion-too-many-pets = Your Animals skill allows no more pets with you ({ $most } at most).
companion-too-many-hirelings = Your Leading skill allows no more hirelings with you ({ $most } at most).
companion-too-many-with-you = No more companions can be with you ({ $most } at most).
companion-group-full = The group is full: { $size } at most, hirelings counted.
companion-not-yours = That companion isn't yours.
companion-not-hireling = Only hirelings can be told that.
companion-bad-name = That name can't be used.
companion-no-bed = No bed is free for another hireling in your room at The Way Inn.
companion-no-pet-bed = No pet basket is free in your room at The Way Inn.
companion-not-kept = Whoever you are escorting won't stay at The Way Inn.
companion-not-at-inn = Companions can be called or left only at The Way Inn.
companion-no-room-hireling = No more hirelings can be with you, and no bed is free for one in your room at The Way Inn.
companion-no-room-pet = No more pets can be with you, and no pet basket is free in your room at The Way Inn.

# Taming a wild animal (`shared::companion::tame::Taming`).

companion-tame-tamed = It takes the food from your hand and stays by you.
companion-tame-unmoved = It eats, but stays wild.
companion-tame-scared = It takes fright and runs.
companion-tame-angered = It turns on you!
companion-tame-not-calm = It is too wary to come near.
companion-tame-not-animal = Only animals can be tamed.
companion-tame-too-wild = That one will never be tamed.
companion-tame-owned = It belongs to someone already.
companion-tame-no-food = You carry nothing it eats.

# What the pointer names a companion (`shared::companion::CompanionLook::hover`).

companion-hover-pet = { $name }, { POSSESSIVE($owner) } { $creature }
companion-hover-hireling = { $name }, { POSSESSIVE($owner) } hireling
companion-hover-escort = { $name }, escorted by { $owner }
companion-not-pet = Only pets learn tricks.
companion-knows-trick = It knows that trick already.
companion-too-many-tricks = It can't learn any more tricks ({ $most } at most).
companion-unknown-trick = It hasn't learned that trick.
companion-not-beside = It must be with you, beside you and up to be trained.
companion-busy = You are busy with something else.

# Training a pet (`shared::companion::Trained`).

companion-trained-progress = { $name } is learning to { $trick } ({ $done }%).
companion-trained-learned = { $name } has learned to { $trick }!
companion-trained-interrupted = The training was broken off.

# What a pet doing a trick tells (`shared::companion::TrickReport`).

companion-fetched = { $name } brings you { $coins }.
companion-scouted = { $name } is back from scouting { $way }: { $seen }.
companion-scouted-nobody = { $name } is back from scouting and saw nobody.
companion-smelled = { $name } smells { A($creature) } to the { $way }, { $cells ->
    [one] a cell off
   *[other] { $cells } cells off
}.
companion-found = { $name } has sniffed out something hidden.
