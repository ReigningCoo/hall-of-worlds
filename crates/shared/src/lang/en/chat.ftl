# Chat: the server's own lines (`shared::chat::SystemLine`), shown after the
# gold *** SYSTEM *** mark.

chat-unknown-command = Command not known.
chat-not-online = { $name } is not online.
chat-too-long = That is too long to say: { $most } characters at most.
chat-too-fast = You are talking too fast. Wait a moment.
chat-not-allowed = You may not chat here.
chat-not-carried = You can only show items you carry.
chat-claimed = You claimed this server: you are its Owner now.
chat-claim-guest = A guest can't claim this server: log in with an account.
chat-no-group = You are not in a group.

# The client's own lines: answering `/r` with nobody to answer, `/trade`, and `/help`.
chat-no-reply = Nobody has told you anything yet.
chat-trade-usage = /trade name: trade with someone near enough, as the trade window lists them.
chat-trade-nobody = Nobody called { $name } is near enough to trade.
chat-trade-never = { $name } won't trade.
chat-trade-busy = Finish or cancel the trade you are in first.
chat-help-say = Type and press Enter to talk to everyone, or to the player whose tab is chosen.
chat-help-tell = /tell name words (or /t, /w): talk to one player alone. Put a name with spaces in double quotes.
chat-help-reply = /r words: answer whoever last told you something.
chat-help-me = /me words: show something you do, as "* name words".
chat-help-trade = /trade name: open the trade window on someone near enough.
chat-help-group = /group: open the Group panel. /group invite, cancel, remove or promote name (the leader's), or /group leave.
chat-help-group-chat = /g words (or /group chat words): talk to your group, on its own tab.
chat-help-claim = /claim code: claim a server that has no Owner yet, with the code its host gave you.
chat-help-slash = //words: say a line that begins with /. /help lists these lines.
chat-help-tab = Tab completes a command or a name at the end of the line (Shift+Tab goes back); Right arrow or Space takes it.

# `/group` in chat, answered by the client.
chat-group-usage = Give a name: /group invite name, for one.
chat-group-not-member = { $name } is not in your group.
chat-group-not-invited = { $name } has no invite from your group waiting.
