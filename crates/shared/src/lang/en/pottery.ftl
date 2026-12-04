# The Pottery panel's words (glass and pottery plan PR 5, client: pottery):
# what to do, where the potter works, the boxes, the steps, what a form
# takes, and why a row can't be run. What each tool does is in craft.ftl.
# First guesses, for the owner to change.

pottery-words = Drag a tool down to add it, or click it; drag steps to reorder them, or off the row to take them out. Use a form from the Forms tab. To throw it, the Wedging Wire, the wheel and the Turning Tool with clay and Sand or Grog in the boxes; to fire the Greenware, the Kiln, or the Kiln, Glaze Mop and Kiln again with a glaze (the Kiln twice for salt).

## Where the potter works.
pottery-at-wheel = At a Potter's Wheel: its tools are used before yours, and its wheel throws. Fire at a Kiln.
pottery-at-kiln = At a lit Kiln: fire Greenware here, glazing with the Glaze Mop you carry.
pottery-at-cold-kiln = At a Kiln that isn't lit: light it with Make Campfire and kindling to fire here.
pottery-in-town = In a town with a potter: its wheel and kiln, and every tool at Common.
pottery-away = Away from a Potter's Wheel or Kiln: nothing is thrown or fired here. Face one, or be in a town with a potter.

## The boxes and steps.
pottery-box = To throw: clay, and Sand or Grog to temper it. To fire: Greenware, a glaze (a pot of glaze, Ash or Salt) and a Copper Oxide to turn lead glaze green. All carried.
pottery-box-filled = { pottery-box } Click to take it out, or drag it to another box.
pottery-form-space = The form: choose one on the Forms tab and press Use.
pottery-form-loaded = Form: { $name }. { $needs } Click to take it off.
pottery-drop-step = Drop a step here
pottery-not-to-hand = { $tool } (not to hand)
pottery-locked-wheel = Wheel (only at a Potter's Wheel: face one, or be in a town with a potter)
pottery-locked-kiln = Kiln (only at a Kiln: face one, or be in a town with a potter)
pottery-locked-skill = { $tool } (not known yet, carry one to learn { $skill })

## What one run makes.
pottery-chance = Chance { $percent }%
pottery-nothing = Nothing worth keeping.
pottery-needs = { $turned ->
    [yes] Wedged, thrown on the wheel and turned with the Turning Tool,
   *[no] Wedged and thrown on the wheel,
} then fired at a Kiln. { $refractory ->
    [yes] Tempered with Grog only, and never glazed.
   *[no] { $vessel ->
        [yes] Glaze it, or it stays porous and a step poorer.
       *[no] It may be glazed.
    }
}

## Why a row can't be run.
pottery-no-steps = Add a step.
pottery-no-form = Use a form from the Forms tab.
pottery-no-clay = Put clay in a box.
pottery-no-greenware = Put a Greenware pot in a box under the Kiln.
pottery-other-inputs = Clay and its temper go with the wheel; Greenware, a glaze and a colourant with the Kiln.
pottery-no-tool = The { $tool } isn't to hand (outlined in red).
pottery-not-carried = Something in a box isn't carried, or too little Sand or Grog is.
pottery-not-made = Pottery can't make that.
pottery-draft-unfit = The form asks for what can't be made.
pottery-not-ceramic = A form for clay asks for a clay body: Earthenware, Stoneware or Porcelain.
pottery-no-wheel = Throwing needs a Potter's Wheel: face one, or be in a town with a potter.
pottery-form-order = Throwing goes the Wedging Wire, the wheel, then the Turning Tool, each once.
pottery-missing-tool = The row lacks the { $tool } this needs.
pottery-wrong-clay = That isn't clay, or not the body the form asks for.
pottery-two-tempers = One temper at a time: Sand or Grog.
pottery-wrong-temper = A temper is wedged in with the Wedging Wire, and Sand never goes in what takes a forge's heat.
pottery-needs-grog = What takes a forge's heat is tempered with Grog.
pottery-too-little-temper = Too little Sand or Grog for this much clay: one for every 4 kg.
pottery-too-little-clay = Too little clay for it.
pottery-not-greenware = Only a Greenware pot is fired.
pottery-other-kind = The Greenware was thrown for something else: use its own form.
pottery-no-kiln = Firing needs a lit Kiln: face one and light it, or be in a town with a potter.
pottery-fire-order = Firing goes the Kiln; the Kiln, Glaze Mop and Kiln to glaze; or the Kiln twice for salt.
pottery-no-glaze = Glazing needs a glaze in a box: a pot of glaze, Ash or Salt.
pottery-wrong-glaze = That isn't a glaze, or the colourant isn't a Copper Oxide on lead glaze.
pottery-unsuited = Celadon and salt glaze need Stoneware or Porcelain.
pottery-refractory = What takes a forge's heat is never glazed.
pottery-too-little-glaze = Too little glaze for the pot.
