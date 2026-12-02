# Shared state in labels

Sunna clients (the desktop app, the phone app, a terminal UI) share two
things through Sunna Core terminal labels: which agents a person has seen,
and which are pinned. Look at an agent on one client and it stops being
"done" on all of them; pin it on one and it's pinned everywhere.

Labels live on the terminal, so this state ends with it. Every client
already gets them: `events.subscribe` snapshots carry `labels` and `turn`,
and each `labels` event carries the whole map. Remote terminals
(`mac/t7`) work the same way.

Clients that don't know these labels keep working: everything here is
optional, and a missing label falls back to what the client did before.

## `sunna.seen=<turn>`: the last turn a person looked at

`turn` is core's counter: it goes up each time the terminal stops working.

Showing an agent:

1. `blocked` or `error`: needs you.
2. `working`: working.
3. Otherwise (`idle`, `done`, ...): **done** when `turn > sunna.seen`,
   else **idle**.

With no `sunna.seen` label, use your own seen rules for that terminal.
A missing label is not `0`.

Writing it:

- When a person is looking at an agent, write `sunna.seen=<turn>`. Write
  only to raise it, and also when it's missing (so terminals started
  elsewhere join).
- "Looking" means really in front of someone: the window or app in the
  foreground and that agent drawn on screen (a peek or a floating view
  counts; a pane covered by another terminal doesn't). A screen left on in an empty room
  shouldn't clear everyone's "done".
- Write once per turn while it stays on screen, not on every update: then
  a "mark unread" from another client isn't overruled by a screen nobody
  watches. Looking again later raises it again.
- A turn ends with a `status` event first, then a `turn` event. Decide on
  the `turn` event.
- Mark unread is the one lower write: `sunna.seen=<turn - 1>`. At turn 0
  nothing has finished yet, so there is nothing to mark.
- A terminal a client starts gets `sunna.seen=0`.

Last writer wins. Turn counts observed progress: an agent that goes from
blocked to idle without working again keeps its turn.

How long a done row stays in place while you look at it is up to each
client.

## `sunna.agent=<key>`, `sunna.agent_pid=<pid>` and `sunna.agent_session=<id>`: resuming

The desktop app writes `sunna.agent` (a programs.json key) and `sunna.agent_pid`
(the terminal's process id) while a resumable agent runs in the terminal's
foreground, and clears both when the agent ends. If the terminal's process is
a different one while `sunna.agent` is still set, core lost it and gave it a
fresh shell: the app starts the agent again with its `resume` arguments and
clears the labels.

For Claude Code (local terminals), the app also writes `sunna.agent_session`:
the conversation id Claude keeps in `~/.claude/sessions/<pid>.json`. A lost
terminal with that label resumes with the entry's `resume_id` plus the id
(`claude --resume <id>`) instead of `resume`, so tabs in the same folder each
get their own conversation back.

## `sunna.pinned=1`: pinned

Present and non-empty: pinned. Unpin by writing it empty
(`sunna.pinned=`), which removes it. Pinned agents go first, in the
client's usual order.

In the desktop app, mods pin with `terminal.pin {terminal, pinned}` and
read `pinned` from `agents()`; they never write the label themselves.

## Adding more

Labels written before the rename use `herdr.` instead of `sunna.`; both are read, and `sunna.` wins.

Labels suit small values that change at human speed. Use the `sunna.`
prefix. Bigger or app-wide state belongs in documents (`doc.get`,
`doc.set`), and state for one device stays on that device.
