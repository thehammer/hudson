# Vision: a display agents can work with

An agent can read files, run commands and call services. What it mostly
cannot do is use the screen. The person looks at a display the agent neither
arranged nor can see, so the two of them share a conversation and nothing
else. Hudson makes the display a tool they both hold: the agent arranges it,
fills it and reads it back, and the person looks, points and answers.

This document is the why. [design.md](design.md) is the how, and says what is
built. [prior-art.md](prior-art.md) is what else exists.

## The screen belongs to the application

In most software that hosts agents, the layout is frozen in the application's
own code. Someone decided in advance that the diff goes on the right and the
log goes below, for every task and every person.

```mermaid
flowchart LR
  subgraph Today
    direction LR
    A1[Agent<br/>works in a session] -- text --> P1[Person<br/>reads a transcript]
    App[Application<br/>fixed layout] -- shows what its<br/>authors foresaw --> P1
  end
```

```mermaid
flowchart LR
  subgraph With Hudson
    direction LR
    A2[Agent] -- compose --> S[Surface<br/>panes, layout, content]
    S -- observe --> A2
    S -- renders on<br/>whatever is near --> P2[Person]
    P2 -- answers,<br/>rearranges --> S
    A2 -- ask --> P2
  end
```

Three things follow from the first picture.

- **The agent cannot show its work.** It has a diff, a plan and a failing test
  in hand, and all it can do is describe them in prose.
- **The agent cannot see what the person sees.** It does not know whether the
  pane it filled is on screen, behind a tab, or on a window that was closed.
- **Every new kind of work needs new application code.** The layout cannot
  follow the task, so the application grows a view per feature.

## Compose, observe, ask

Hudson gives an agent three capabilities over a surface.

| Capability | What the agent does | What it replaces |
| --- | --- | --- |
| **Compose** | Divides its surface into panes and says what each one shows | A layout fixed in application code |
| **Observe** | Reads back the layout and what a renderer actually drew | Guessing, or a screenshot |
| **Ask** | Puts a decision in front of the person and gets the answer | A question buried in a transcript |

Composing is arranging, not drawing. An agent says "a diff beside the
conversation, the checklist below"; it does not place pixels. Reading back is
structure, not an image: which panes exist, which are visible, what each is
bound to.

## The host owns the sessions

Hudson has no sessions and runs no agents. A **host** does: the program that
starts agents, keeps their conversations and decides what they may touch. The
host attaches surfaces to its sessions and sets the rules for each one.

This split is what lets one display model serve very different hosts: one
that runs coding agents on a workstation, one that runs everyday assistant
agents on a small always-on server. Each maps its own words onto Hudson's at its edge, and
Hudson learns nothing about either.

## One model, many displays

A surface is not a window. The same model should reach whatever display is
near the person.

| Display | Input | What it is good for |
| --- | --- | --- |
| Desk | Pointer and keyboard | Dense work: many panes, long sessions |
| Phone | Touch | Glancing, answering, approving |
| Tablet | Touch | Reading and reviewing |
| Wall panel | Touch, at arm's length | A shared room's view; a team's board |
| Television | A remote; no pointer | Ambient: arranged by agents, watched by people |

A surface declares what it is, and agents compose against that:

- **Input**: pointer, touch, focus navigation from a remote, or none.
- **Size and viewing distance**: a wall is read from across a room.
- **Role**: *ambient* (agents arrange it, people glance at it) or
  *interactive* (it accepts edits).
- **Audience**: *personal* or *shared room*.

Two rules keep this honest. No interaction may depend on hover or a second
mouse button, so everything is reachable by tap and by focus navigation. And
on a large display the agent is the primary input: asking for something to be
shown is more natural than navigating to it, so composing by agent has to be
good enough that touch is the second path.

## What must stay true whoever asks

A display that agents can change needs rules that agents cannot change.

- **The person keeps their place.** Every surface has an anchor pane, the one
  where the person's hands are. It is always there and never behind a tab.
- **Live things are not lost.** A host can protect a pane. No layout drops
  it, and no layout an agent writes hides it or shrinks it to nothing.
- **Some answers are only a person's.** Approving an action is a gesture by a
  person, on a device the host trusts. An agent can ask; it can never answer
  for the person, and neither can a script driving the interface.
- **A shared screen never shows personal content.** Content carries how
  sensitive it is and a surface carries its audience. The rule is enforced in
  one place, not by every agent remembering it.
- **Refusal is quiet and complete.** A change that would break a rule changes
  nothing, and the agent is told which rule.

## Chrome floats, content stays put

Hudson separates two layers: the content a pane shows, and the chrome around
it (bars, tabs, overlays, sheets). Content is opaque and steady, because text
and diffs need a background whose contrast can be measured. Chrome may be
translucent and float above content where a platform offers such a material,
and falls back to an opaque surface where it does not.

That is a statement of intent, not of pixels. A renderer maps it to what its
platform provides, so the same surface looks native on each device and no
host draws its own blur.

## Displays and events

A display is one half of how a person and an agent stay in step; the other
half is the agent hearing about things that happen. Hudson is the first half
only. When a person answers a question on a surface, that answer is an event
some session is waiting for. Hudson reports it; it does not decide who hears
it or when. An event plane such as
[Jonesy](https://github.com/thehammer/jonesy) does that.

## What a host built on Hudson can become

- **The agent is the window manager.** A session starts with one pane and the
  agent builds the workspace the task needs.
- **Views stop being features.** A new kind of work needs a new arrangement of
  existing parts, not a new screen in the application.
- **The same session follows the person.** Desk in the morning, phone on the
  train, a wall in the evening: one surface model, a renderer on each.
- **Agents can check their own display.** "Is the plan visible?" has an
  answer, so an agent can fix what the person cannot see.
- **A second host costs little.** The layout, the rules and the renderers are
  already there; a new host brings its sessions and its own content.

## How we will know it works

- An agent builds a useful workspace on its first turn, without a person
  dragging anything.
- A host adds a display (a tablet, a wall) without changing how its agents
  compose.
- A second host adopts Hudson and writes only an edge: its names, its rules,
  its content.
- No rule above is ever broken by an agent, whatever it is told.

## Where to start

Hudson is being extracted from a system that already works this way, one
piece at a time, with that system staying at parity after each step. The
layout model came first because it is the part every later piece stands on.
[design.md](design.md) has the sequence.
