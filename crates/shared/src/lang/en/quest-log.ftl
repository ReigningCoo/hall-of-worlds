### English: the Quest Log (L): its headings, who gave each quest, how far
### along it is, and the dailies done for each giver.

## The planet chooser: the planet the player is on is called this beside its
## runes (other planets show only theirs).

log-here = Here

## The tabs above the list: quests under way, handed in, failed or given up.

log-tab-active = Active
log-tab-completed = Completed
log-tab-failed = Failed

## The list's headings: town quests (after The Way Inn's), and the dailies
## (on the Completed tab).

log-towns = Town quests
log-dailies = Dailies

## When a tab has nothing to show.

log-none-active = No quests under way.
log-none-completed = No quests handed in yet.
log-none-failed = No quests failed or abandoned.
log-choose = Choose a quest to read it.
log-asking = Asking...

## Who gave a quest, and where.

log-giver = From { $giver } of { $town }

## Where a quest stands, beside its name in full.

log-state-taken = Under way
log-state-ready = Done: hand it in
log-state-done = Handed in
log-state-failed = Failed
log-state-abandoned = Abandoned

## The places a quest sends you to, as buttons showing them on the map.

log-targets = Where to go:

## One line for each giver of dailies.

log-daily = { $giver } of { $town }: { $count ->
    [one] one done
   *[other] { $count } done
}, last { $when }
