# Interface

How the client's screens, panels, input, maps, settings and debug tools work, and why. What each piece looks like is in the palette, [ui-design.md](../ui-design.md).

See also: [looks-sound.md](looks-sound.md) (graphics, models and sound), [social.md](social.md) (chat, groups, companions), [items.md](items.md) (inventory rules), [characters.md](characters.md) (attributes, skills, making a character), [movement-senses.md](movement-senses.md) (travel and sight), [server.md](server.md) (accounts, roles, pausing), [../project.md](../project.md) (builds and testing).

## Principles

- **The interface decides no rules.** It shows what the client knows and sends intents; the server checks every one.
- **Anything the mouse does must also work by touch (owner).** If it is not clear how, ask the owner.
- **One look.** Every screen is written in the game's own markup and drawn in one parchment style: no dark mode, square corners, the Lexend font, four text sizes, gaps in multiples of 4. A new kind of piece is agreed for the palette first.
- **Everything that can be worked has an id**, written `form/name`. Repeated things carry theirs too (`bag#<id>/...`, `connect/server.2`). Ids are in every build: scroll places and the debug API use them, and gamepad focus, players' own layouts and mods will.
- **Modules do not reach into each other to show things.** The hover box, progress bars, notices and menu of choices are each fed through shared types in `common`.
- **A setting that can't be used now is disabled and says why.** One that can never apply on this device is hidden, such as the window settings on a phone.

## The markup

Screens are written as text that looks like HTML and closes like XML. It is familiar, and a base for mods later that keeps them out of the game's insides.

- **Names.** Where HTML has the thing, its element and attribute names are used. Yes or no attributes are written bare. The game's own elements need no hyphen.
- **No CSS and no scripts.** An element's look comes from its kind and its `class`, looked up in one theme table in Rust. Behaviour is Rust code answering events by id.
- **Strict.** An unknown element or attribute, a missing or repeated id, or a `for` naming nothing is an error, found by each module's tests.
- **Sizes are automatic.** A control fills the column it is stacked in and takes its own size in a row. Stacked things are 8 apart and rows 4. Widths and heights are written only where a design needs them. Pieces over the game's view lie along a window edge.
- **Built into the program**, never read from disk while running.
- **Changes go by id and are queued**, then made together at the end of the frame. Events come back by id.
- **Our own parser**, not a library: ids need to be slices of the source, and errors need a line and column.
- **Screens are built a few a frame** after the loading screen appears, so a browser can keep drawing while the game starts.

Elements worth knowing about:

- **Items and abilities share one set of elements** (`object`, `object-slot`, `object-grid`), told apart by `type`, so both are drawn, held and dropped alike.
- **`container`** is the titled frame round every grid. It is its own element so all grids match (owner).
- **`popup`** is a dark box that closes on Esc or a press elsewhere. Its padlock keeps it open, and it can then be dragged by its top 24 pixels; Esc still closes it. A `hover` one that isn't locked leaves that Esc to what is behind it, too. A `hover` popup opens after the pointer rests for 0.15 s and closes 0.3 s after the pointer has left both the thing and the popup. A held finger opens it and it stays.
- **`details` and `summary`** make accordions. Those with the same `name` close each other, open rows stay at the top while scrolling, and they open and close at once, with no slide.
- **`canvas`** is where a module draws for itself, such as the maps.

The older `widgets` toolkit stays underneath as what the elements are built from. Folding it in would change nothing a player sees and make the markup module too large.

Kept as code on purpose: controls spawned inside canvases, the ring of the menu of choices (markup has no way to place things at angles), and the "Logged in as" words. Those hold the player's email address, and the debug API writes out whatever the markup module holds, so they must never go into it.

## Pointer, touch and holding

One search a frame finds what the pointer is on, drilling down from the top layer. Only that thing and what holds it react. A press travels up to the nearest button and stops at the first surface, so **a press on the interface never reaches the game behind it**, and the wheel over a panel never zooms the view. Bevy's own picking and `Interaction` are not used: picking tests every node, brings its own pointers and blocks all or nothing, which does not fit nested panels.

Touch follows the mouse:

| Mouse | Finger |
| --- | --- |
| Click | Tap, counted on lifting |
| Right click | Held still for 0.5 s |
| Wheel | Two fingers pinching |
| Right drag | Two fingers twisting to turn, or both moving up or down to tilt |
| Resting on something | Held on it |

In a browser, a hidden HTML input raises the on-screen keyboard. It, and a phone's own keyboard, hold a copy of the box's writing: only what is typed after they are told what the box says goes into it.

**Holding things.** The markup draws and turns what is held and says what it is over. The module that owns the grid decides what picking up or dropping means. The rules for items are in [items.md](items.md).

**Esc** goes to whatever is on top, one thing at a time (something held, a text box, a dropdown, a layer), and only then opens the system menu. While a menu layer is open it takes all input.

## Layers, panels and scrolling

- **Layers** cover the game. The first covers 90% of the window, and each one above it 15 points less, so the second covers 75%. Each darkens what is behind it, and the darkening adds up (owner). A click outside closes only the top one. Settings is narrower, half the window wide and three quarters high.
- **Moving panels** leave the game playable behind them. They have lighter stripes than layers, a title bar to drag and a close button on the right.
- **Grip panels** (the movement pad and chat) have only a thin grip.
- **Scroll areas remember their place** by id for the session, as a share of the way down rather than a distance (owner), so it still fits when the list or window changes size. Always Show Scroll Bars is a setting, off by default.

## Text boxes and items in text

A selection stays, paler, when the box loses focus, and a click that only brings focus back keeps it. A triple click selects everything. There is no right-click menu in text boxes for now (owner). The box is our own rather than Bevy's `EditableText`.

Items can be written into text. They are kept as `${item:<uuid>}` for one item and `${kind:...}` for a kind of thing, and drawn as a small picture. Only boxes that say they take items show them, and each item counts as one place in the text.

## Settings

Settings are kept on the player's own device: `client.ron` in the client's data folder (`HOW_PREFERENCES` names another file), or the browser's local storage. A missing or unreadable file means the defaults. An unreadable one is copied aside first. Tabs are Gameplay, Controls, Interface, Audio and Graphics.

- **Every on or off setting is a switch**, not a dropdown with On and Off (owner).
- **Interface size** is Auto or 50% to 300% in steps of 25. Auto calls a 1920 × 1080 window 100% and goes by whichever of width and height is tighter. Enable Touch keeps it at 100% or more, and is always on where touch is the only input. The minimap and full map keep their share of the window instead of following this size.
- **The window** opens as it was left, including on which monitor, so there is no monitor setting. A change of display mode or resolution waits for Apply, then asks "Keep these settings?" and goes back by itself after 15 s, so a bad mode can't lock anyone out. Alt+Enter switches full screen.
- **Graphics presets** are Low, Medium (the default) and High. Which one shows is worked out from the settings, never saved, and anything else reads Custom. Presets never touch Brightness or Reduce Motion, which are the player's own.
- **Brightness** stops at 49%, just under half of daylight, so it can't turn night into day (owner).
- **Render Scale** (50% to 100%) and **Max Resolution** (Off, 720p, 1080p, 1440p) both make the game's picture smaller; the smaller result wins. The interface is always drawn sharp at full size. Presets hold browsers to fewer lines (720p, 1080p and 1440p for Low, Medium and High) than native (1080p on Low, otherwise off), as browsers draw more slowly (owner).
- **Slow drawing warning.** If the game is being drawn without a graphics card, the startup menu says so once a run, with Play Anyway and Don't Warn Again.

What each graphics setting draws is in [looks-sound.md](looks-sound.md). When single player pauses is in [server.md](server.md).

## Key bindings

Every key the game reads is a named action with two bindings, each with modifiers if wanted. A plain binding works whatever modifiers are held, unless a more exact one matches. Only what the player changed is saved. Esc and Backspace can't be bound. Typing, moving through lists and the character creation screen use fixed keys.

**New keys are always added as actions, never read directly.** A gamepad will be a third column on the same page (owner).

Letters already settled: C, I, B and K open the Character panel's four tabs, L the Quest Log, T Trade, G Group, P the Grimoire, M the map, O doors, Enter chat, `/` a chat command.

## Starting up and the system menu

The game opens on its title screen with the system menu over it, and connects to nothing until the player chooses Continue, Characters or Connect. The same menu opens with Esc while playing. Its sections are Continue, Online and Connect, then Settings and Credits, then Logout and Quit. It has no title and no close button (owner). Quit asks first, and is hidden on iOS.

The loading screen covers everything until the game can take input, and comes back if the connection is lost. The system menu can be opened over it then, with Esc or the gear, so the player can leave or connect elsewhere; connecting goes on behind it, and Continue goes back to it (owner). Its bar moves by fixed steps, not by guessed time. The web page has its own copy of it for the download, so its colours and sizes are kept in two places and must be changed together. The page's bar uses the true download size and hands over half full, so it never jumps back.

**The title screen** is the Hall of Worlds seen between its gates, with the game's name over it in 3D gold, both pictures (owner). It is behind the startup menu and the screens for logging in and choosing or making a character. The picture is pinned to the top and as wide as the window, so wider windows show less floor; squarer ones cut both sides alike; past 3:1 it stops and its ends fade into stars (owner). It is loaded after the first frame and let go of on Play, so starting is no slower and phones have the memory for the world. The startup menu doesn't darken it; Settings and the other layers over the menu do. The loading screen and the browser's own page have only the name, on the dark.

## Around the screen

| Where | What |
| --- | --- |
| Top left | Position, frame rate and ping for everyone; more with the debug menu's Show Debug Info |
| Top middle | Timed effects, then progress bars, then notices (4 s each) |
| Top right | The gear, ladybird and warning buttons; the minimap with the tracked quest under it |
| Left side | Group members and companions ([social.md](social.md)) |
| Bottom left | Chat, above the panel buttons |
| Bottom middle | The Health and Mana circle with the action bar either side; the hover box above it |
| Bottom right | The movement pad |

- **Health and Mana** share one circle half as wide as the minimap: Health red on the left, Mana blue on the right, both filling from the bottom. The client refills it by the shared formula between the server's messages.
- **The action bar** has ten slots, five each side, on keys 1 to 0. A slot holds an ability, a kind of food, a potion or a spell. Things are dragged on and between slots, and off by dropping them on the page they came from. Dropping one anywhere else changes nothing (owner), so none is lost by accident. A right click or held finger makes a slot automatic, shown by a moving metal edge; a queued one has chasing yellow and black stripes.
- **The movement pad** is open by default, and whether it is open and where are remembered. Arrows step while held. Its ladder buttons, like the Down (Shift + .) and Up (Shift + ,) keys, explore a place, take stairs and leave. They act once a press, so holding one can't run through several floors. The turn buttons turn an eighth on a tap and half a turn a second when held.
- **The hover box** only names what is under the pointer; details are for popups. It takes the first of sky, creature, bag, then map place, and names nothing that is behind the interface.
- **Symbols** come from Noto Emoji, since Lexend has none.

## The Character panel

One moving panel with four tabs: Character, Inventory, Abilities and Skills. Each tab's key opens the panel there, switches to that tab, or closes it if it is already showing.

**Skills** is a set of nested accordions of the skills the character knows, one open at each level. Which are open is remembered per character and server. Each skill's circle is coloured by its attribute, and the ring round it fills with the skill's own value from 0 to 100, in five colours from Common to Legendary by fifths. Not a radial tree: it stopped being readable after a few skills.

Colours are picked from swatches, not a list of names.

## Maps

- **The minimap** is round, at the top right, and turns with the camera, with a notch for north. Holding it for 0.5 s puts the view back to its start.
- **The full map** (M, or a click on the minimap) has north up on parchment. It opens at twice the minimap's scale and zooms from 1 to 4 times.
- **Only what the character knows is shown.** Remembered cells are drawn in the memory colours.
- **Maps are painted on the CPU** into a picture. That keeps poi pictures and marks upright while the map turns.
- **Floors** of a building have buttons on the full map. The ground floor is 0 in the EU, the UK and Latin America, and 1 elsewhere, by the player's locale.
- **Clicks on the full map** open its own popups to travel, place a mark or remove one. How marks work is in [social.md](social.md).

## The camera

One camera orbits the player in every 3D view. A right drag turns and tilts, the wheel zooms and Home resets it. It stays where it is left, and walking never turns it. It glides with the player even under Reduce Motion (owner), as play needs that.

Tilt runs from 10° to 85°. It zooms in to 0.3 of the starting distance (owner) and no further out than the start, except where a view asks for more, as the Hall of Worlds does. Movement keys go by the camera, so up is always away from the viewer. On the world map the edge of the drawn land stays still on the screen and the world turns inside it.

The sun is fixed to the world, not to the camera. Values that only debug tools can reach must still draw correctly (owner).

## The menu of choices

A ring of round buttons round the pointer. A right click opens it and leaves it open. A right press held for 0.25 s opens it to slide onto a choice and let go. A finger held still for 0.5 s opens it. A right drag still turns the camera.

- **Layout.** Buttons are 48 px, 30° apart from twelve o'clock, 110 px out, so at most twelve. The whole wedge counts as the button. Resting 0.2 s on a button with a submenu opens it, and names show after 0.4 s. Keys 1 to 0 choose too, though the buttons don't show them.
- **What it is about.** The topmost thing under the pointer. Others there are under "Also here". Each thing has categories (a creature, a trader, a door, a body), and each module offers choices for the categories it knows, so a new feature adds its own without changing the menu.
- **Choices keep their places.** One that can't be used now is greyed and says why, rather than left out.
- **Too far away** is not a reason to grey something. Choosing it walks there first.
- **Marks** can only be placed through it on the world map (owner). The full map keeps its own popups.
- **Opening it on a creature targets that creature.**
- **On an item** it is about that item alone: quick move, lock, repair or clean, identify, and Examine, which opens the item's popup locked open. Two taps still quick-move an item.

## Creatures on screen

Creatures have no coloured disc under them. Feeling is shown by a health bar in front of their feet: always for enemies, in red; for the player's own side in green, and for neutral creatures and other players in blue, only when hurt, pointed at, targeted, or near a fight. Near means 10 cells, for 10 s after the last blow (first guess). Names show when pointed at or targeted, and always for companions.

A bar has a border of 2 px of black. A boss's has, from the outside in, 2 px of black, 3 px of rough silver with an almost jagged edge, and 1 px of black (owner). The coloured part is the same size for everyone.

Anyone in sight who is harmed flashes red ([looks-sound.md](looks-sound.md)). Opening the menu of choices on nothing clears the target; on anything else that answers, it keeps it.

The target has a ring drawn on the ground round its feet. Native and browser draw it the same way: projected decals need a depth pass that WebGL 2 lacks.

## Debug tools

**The debug menu** (backtick, or the warning button) is a full-screen list with a filter box, in the groups Display, Galleries, Travel, Character, Mobs, Level and World, with Admin Tools for staff. An entry ending in "..." opens something more.

- Each tool is its own permission, held by a role ([server.md](server.md)). World Time, Freeze Mobs and the dark gates' tools change the world for everyone in it, so by default only Owners and Admins have them, and `HOW_DEBUG_TOOLS`, which gives everyone the rest on a private test server, leaves them out.
- A tool the player may not use is hidden. One that can't be used here is greyed.
- God Mode is one switch for everything it comes to do.

**Debug Info** (the ladybird button) is for everyone, for bug reports. It makes one string with the build, character, place, time, camera and the player's own words, starting `HOW1.`; a layout that older builds can't read gets `HOW2.`. It never holds an email address, a server's address or an account's name. The world is named by its terrain seed.

Loading a string is one request that the server checks like any other, needing its own permission. It rebuilds the generated place, not another server's saved changes to it.

## Decided, not built

- **Gamepad.** The D-pad or stick moves a highlighted cell, A picks up and puts down, a shoulder button turns, B cancels and Y shows details. Bindings are the third column in Controls (owner).
- **Mobile action bar.** Narrow screens show only the first 4 or 6 slots, and may move the Health and Mana circle. Its own design task.
- **Pointer by context.** The mouse pointer changes with what it is over. Until then a locked popup's drag strip is unmarked.
- **Players' own layout.** Pieces of the screen moved and kept by id.
- **Interface for mods**, through the markup and ids. Rules not settled.
- **Status text options** in Gameplay, for position, ping and frame rate.
- **Choosing players** from a list, for Teleport to Player and permissions.
- **Other languages.** The wording system (`shared::lang`) is built with English only. Simplified Chinese comes first, then the owner's list of 21 languages. Lexend has no Greek, Cyrillic or Chinese letters, so more fonts are needed.
- **Attributes as nested bars**, with fewer numbers.
- **A second skill ring** for specialising ([characters.md](characters.md)).
- **Several pointers at once, and moving focus by keys**, once something needs them.
- **Grids and slots set up wholly in markup.** Some attributes are still set from code.
- **Menu of choices:** key numbers on the buttons (not settled), and turning one's own furniture.
- **Touch in a browser and on real phones** has hardly been tried, the menu of choices above all.
- **"Pause When Not in Focus" hidden on phones** (owner), where it can never apply.

## Where to look

- The palette: [ui-design.md](../ui-design.md).
- Markup and input: [dom.md](../client/dom.md), the toolkit beneath: [widgets.md](../client/widgets.md), fingers: [touch.md](../client/touch.md), phones: [phone.md](../client/phone.md).
- Menus and settings: [system_menu.md](../client/system_menu.md), [loading_screen.md](../client/loading_screen.md), [login.md](../client/login.md), [common.md](../client/common.md) (preferences and key bindings).
- Around the screen: [ui.md](../client/ui.md), [hover.md](../client/hover.md), [notices.md](../client/notices.md), [progress.md](../client/progress.md), [effect_bar.md](../client/effect_bar.md), [vitals.md](../client/vitals.md), [step_pad.md](../client/step_pad.md), [abilities.md](../client/abilities.md) (the action bar).
- Panels: [inventory.md](../client/inventory.md), [character.md](../client/character.md), [skills_page.md](../client/skills_page.md), [item_popup.md](../client/item_popup.md), [item_text.md](../client/item_text.md).
- Maps, camera and creatures: [minimap.md](../client/minimap.md), [map_marks.md](../client/map_marks.md), [view3d.md](../client/view3d.md), [entities.md](../client/entities.md), [target.md](../client/target.md), [fab_menu.md](../client/fab_menu.md).
- Debugging: [debug_menu.md](../client/debug_menu.md), [debug_info.md](../client/debug_info.md), [debug_report.md](../shared/debug_report.md), [debug-api.md](../debug-api.md).
- Players' pages: [client.md](../../client.md), [controls.md](../../controls.md), [debug-menu.md](../../debug-menu.md), [installation.md](../../installation.md).
