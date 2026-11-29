//! Hudson's core: the layout an agent arranges.
//!
//! Hudson is a display layer that agents can work with. A host (the program
//! that runs the agents' sessions) owns a set of surfaces; an agent arranges
//! its surface into panes and fills them, a renderer draws the result, and a
//! person looks at it and answers.
//!
//! This crate is the layout model underneath that: the tree a surface is
//! divided into, the changes an agent or the host can make to it, and the
//! rules a host sets so that no change loses what must stay on screen.
//!
//! Everything here is pure: no I/O, no threads, no clock. A host keeps the
//! trees, stores them and tells its renderers; this crate only decides.
//!
//! * [`tree`]: the pane tree ([`Tree`]) and its mutations.
//! * [`rules`]: what must stay true of a surface ([`Rules`]) and the checked
//!   changes of layout.
//! * [`layout`]: layouts as written by hand ([`layout::LayoutNode`]).
//! * [`placement`]: where a view lands when an agent says "show this"
//!   ([`placement::place`]).
//! * [`observe`]: what renderers say they drew, against the tree
//!   ([`observe::Reports`]).
//! * [`ask`]: a decision put in front of a person ([`ask::Asks`]).

pub mod ask;
pub mod layout;
pub mod observe;
pub mod placement;
pub mod rules;
pub mod tree;

pub use rules::{Author, Error, PaneDiff, Rules};
pub use tree::{Direction, Position, Tree};
