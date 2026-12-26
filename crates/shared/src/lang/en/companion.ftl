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
companion-hover-pet-yours = { $name }, your { $creature }
companion-hover-hireling-yours = { $name }, your hireling
companion-hover-escort-yours = { $name }, escorted by you
companion-not-pet = Only pets learn tricks.
companion-knows-trick = It knows that trick already.
companion-too-many-tricks = It can't learn any more tricks ({ $most } at most).
companion-unknown-trick = It hasn't learned that trick.
companion-not-beside = It must be with you, beside you and up to be trained.
companion-busy = You are busy with something else.
companion-not-at-board = Hirelings are hired at a town inn's or tavern's door.
companion-hireling-gone = They have found other work today.
companion-too-dear = You need { $wage } copper for the first day's wage.
companion-no-room-change = There is no room in your pack for the change.
companion-escort-stays = You promised to see them home: give up the quest to let them go.
companion-wont-eat = They won't take that.
companion-too-far = They are too far away to take it.
companion-unconscious = They are knocked out.
companion-knows-recipe = That recipe is in their recipe book already.
companion-knows-spell = That spell is in their spellbook already.
companion-spellbook-full = Their spellbook is full.
companion-cant-cast-yet = Their Magic can't cast that spell yet.
companion-still-cooling = They drank a potion like that too lately.
companion-not-in-room = Their things are changed only in your room at The Way Inn, with them there.
companion-too-unhappy = They won't give that up: it would leave them too unhappy.
companion-no-room-there = There is no room there for it.
companion-cant-wear = They can't wear that.
companion-cant-work-there = Only a hireling with you here, or at The Way Inn, can work for you.
companion-lacks-things = They lack what that needs: ingredients, tools, skill or a fire.
companion-nothing-to-repair = There is nothing they can mend there.
companion-owed-share = They won't go until they are paid the { $copper } copper you owe them.

# A hireling working at a craft (`shared::companion::Worked`, `Working`).

companion-work-going = { $name } is on their way to work.
companion-work-at = { $name } is working ({ $seconds } s, { $left } more after).
companion-work-cooked = { $name } cooked { $made }.
companion-work-cooked-failed = { $name } spoilt the dish.
companion-work-repaired = { $name } mended one of their things to { $percent }%.
companion-work-repaired-yours = { $name } hands back what you asked them to mend, now at { $percent }%.
companion-work-made = { $name } made { $made }.
companion-work-failed = { $name } spoilt the work.
companion-work-quench-failed = { $name }'s quench failed: the blank is back a step poorer.
companion-work-soaking = { $name } put a hide in the Vat to tan.
companion-work-done = { $name } has finished.
companion-work-stopped = { $name } stops working.
companion-work-cant-get-there = { $name } can't get there, and stops working.
companion-work-ran-out = { $name } has run out of what the work needs, and stops.
companion-work-gone = { $name } is no longer there to work, and stops.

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

# Hireling boards at town inns and taverns (`shared::companion::board`).

hireling-none = Nobody is looking for work today.
hireling-row = { $name }, { $job } · { $creature } ({ $quality }) · { $wage } copper a day
hireling-title = { $name }, { $job } · { $creature } ({ $quality })
hireling-wage = Wage: { $wage } copper a day, paid now and each day after.
hireling-attributes = Strength { $strength }, Agility { $agility }, Toughness { $toughness }, Intellect { $intellect }, Perception { $perception }, Will { $will }
hireling-gear = Carries: { $gear }
hireling-gear-none = Carries nothing of note.
hireling-hired = { $name } joins you.
hireling-script-archer = Archer
hireling-script-healer = Healer
hireling-script-guardian = Guardian
hireling-script-berserker = Berserker
hireling-script-caster = Caster
hireling-script-skirmisher = Skirmisher
hireling-script-warder = Warder
hireling-job-archer = archer
hireling-job-guardian = guardian
hireling-job-skirmisher = skirmisher
hireling-job-berserker = berserker
hireling-job-healer = healer
hireling-job-caster = caster
hireling-job-warder = warder
hireling-line-0 = "I've walked every road from here to the coast. I'll walk yours."
hireling-line-1 = "Fair pay and a dry bed, that's all I ask."
hireling-line-2 = "I can hold a door shut against most things. Most."
hireling-line-3 = "My last employer didn't come back. Not my fault, mind."
hireling-line-4 = "I don't scare easy, and I don't drink on the job."
hireling-line-5 = "Point me at trouble and stand back."
hireling-line-6 = "I know which mushrooms not to eat. That's worth something."
hireling-line-7 = "Quiet work suits me. So does quiet company."
hireling-line-8 = "I've buried better than me. Hope I don't bury you."
hireling-line-9 = "Coin first, questions after."
hireling-line-10 = "I'm looking for a reason to leave this town. You'll do."
hireling-line-11 = "Ask anyone here: { $name } finishes what { $name } starts."
companion-wage-paid = You paid { $name } { $copper } copper for the day.
companion-wage-missed = You couldn't pay { $name } for the day ({ $copper } copper): their morale falls.
companion-left = { $name } has had enough and leaves your service.
companion-stays-behind = { $name } won't leave this world, and waits there for you to come back.
companion-went-home = { $name } has had enough of waiting and sets off home alone.
