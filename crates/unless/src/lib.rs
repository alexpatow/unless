//! Track why a claim stands and observe changes to its grounds.
//!
//! ```
//! use unless::{Engine, Standing};
//!
//! let mut engine = Engine::new();
//! let arrived = engine.claim("The shipment arrived");
//! let scan = engine.support(arrived, "depot_scan")?;
//! let release = engine.claim("Release payment");
//! engine.support_if(release, "Pay on delivery", &[arrived])?;
//! assert_eq!(engine.critical_evidence(release)?, [scan]);
//! let before = engine.explain(release)?;
//! engine.withdraw(scan)?;
//!
//! let mut watch = engine.watch(release, before.revision)?;
//! let change = engine.poll(&mut watch).unwrap();
//! assert_eq!(change.path, [arrived, release]);
//! assert_eq!(change.before, before);
//! assert_eq!(change.after.standing, Standing::Unsupported);
//! # Ok::<(), unless::Error>(())
//! ```

mod engine;

pub use engine::Engine;

use std::fmt;

/// An assertion in one engine. Equal wording can describe distinct claims.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ClaimId {
    engine: usize,
    index: usize,
}

/// One use of a source to support or oppose a claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ReasonId {
    claim: ClaimId,
    index: usize,
}

impl ReasonId {
    /// The claim this reason bears on, which can differ from a watched conclusion.
    pub fn claim(self) -> ClaimId {
        self.claim
    }
}

/// A position in one engine's history.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Revision {
    engine: usize,
    number: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    For,
    Against,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ground {
    pub id: ReasonId,
    /// Source of a direct observation or rationale for a conditional argument.
    pub source: String,
    pub side: Side,
    /// Each premise must be supported. An empty list denotes direct evidence.
    pub premises: Vec<ClaimId>,
}

/// The balance of active reasons. Absence of support alone gives `Unsupported`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Standing {
    Supported,
    Refuted,
    Contested,
    Unsupported,
}

impl Standing {
    fn from_sides(sides: impl Iterator<Item = Side>) -> Self {
        let mut support = false;
        let mut opposition = false;
        for side in sides {
            match side {
                Side::For => support = true,
                Side::Against => opposition = true,
            }
        }
        match (support, opposition) {
            (true, false) => Self::Supported,
            (false, true) => Self::Refuted,
            (true, true) => Self::Contested,
            (false, false) => Self::Unsupported,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Explanation {
    pub claim: ClaimId,
    pub revision: Revision,
    pub standing: Standing,
    /// Active reasons in the order they were introduced.
    pub grounds: Vec<Ground>,
    /// Active reasons behind the premises, with each shared reason listed once.
    pub upstream: Vec<Ground>,
}

impl Explanation {
    fn new(
        claim: ClaimId,
        revision: Revision,
        grounds: Vec<Ground>,
        upstream: Vec<Ground>,
    ) -> Self {
        let standing = Standing::from_sides(grounds.iter().map(|g| g.side));
        Self {
            claim,
            revision,
            standing,
            grounds,
            upstream,
        }
    }

    fn same_grounds(&self, other: &Self) -> bool {
        self.grounds == other.grounds && self.upstream == other.upstream
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Cause {
    Added,
    Withdrawn,
    Restored,
    /// The host accepted an objection to this use of the evidence.
    Undercut {
        source: String,
        rationale: String,
    },
}

impl Cause {
    fn active(&self) -> bool {
        matches!(self, Self::Added | Self::Restored)
    }
}

/// A change is identified by its claim and the revision of `after`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Change {
    pub reason: ReasonId,
    pub cause: Cause,
    /// A shortest path through arguments active before or after the change,
    /// from the changed claim to the watched claim.
    pub path: Vec<ClaimId>,
    pub before: Explanation,
    pub after: Explanation,
}

impl Change {
    /// Did the active reasons for or against the claim change, directly or
    /// upstream? A new independent observation can change the grounds while
    /// [`Self::standing_changed`] stays false.
    ///
    /// ```
    /// # use unless::{Engine, Error};
    /// # fn main() -> Result<(), Error> {
    /// let mut engine = Engine::new();
    /// let particle = engine.claim("A new particle near 125–126 GeV");
    /// engine.support(particle, "ATLAS")?;
    /// let mut watch = engine.watch(particle, engine.revision())?;
    /// engine.support(particle, "CMS")?;
    /// let change = engine.poll(&mut watch).unwrap();
    /// assert!(change.grounds_changed());
    /// assert!(!change.standing_changed());
    /// # Ok(())
    /// # }
    /// ```
    pub fn grounds_changed(&self) -> bool {
        !self.before.same_grounds(&self.after)
    }

    /// Did the claim move from one [`Standing`] to another?
    ///
    /// Use this to trigger a review when the conclusion changes. Use
    /// [`Self::grounds_changed`] to refresh the evidence behind it even
    /// when the conclusion holds.
    pub fn standing_changed(&self) -> bool {
        self.before.standing != self.after.standing
    }
}

/// An independent cursor. Cloning it forks the reading position.
#[derive(Clone, Debug)]
pub struct Watch {
    claim: ClaimId,
    cursor: Revision,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    WrongEngine,
    WrongClaim,
    BeforeClaim,
    InactiveReason,
    Cycle {
        conclusion: ClaimId,
        premise: ClaimId,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::WrongEngine => "this handle belongs to another engine",
            Self::WrongClaim => "this reason is unrelated to the requested claim",
            Self::BeforeClaim => "the claim did not exist at this revision",
            Self::InactiveReason => "cannot undercut an inactive reason",
            Self::Cycle {
                conclusion,
                premise,
            } => {
                return write!(
                    f,
                    "claim {} cannot depend on claim {} because it would create a cycle",
                    conclusion.index, premise.index
                );
            }
        })
    }
}

impl std::error::Error for Error {}
