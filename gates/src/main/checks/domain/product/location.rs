//! Where in a product a module stands, by its path.

const COMPOSITION: &str = "composition";
const SHARED: &str = "shared";
const INFRASTRUCTURE: &str = "infrastructure";
const DOMAIN: &str = "domain";
const APPLICATION: &str = "application";
const INBOUND: &str = "in";
const OUTBOUND: &str = "out";
const MAIN: &str = "main";
const FAKES: &str = "fakes";

/// What the composition may depend on: everything but `main`.
const WIRED: [Layer; 7] = [
    Layer::Domain,
    Layer::Application,
    Layer::Inbound,
    Layer::Outbound,
    Layer::Composition,
    Layer::Shared,
    Layer::Other,
];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layer {
    Domain,
    Application,
    Inbound,
    Outbound,
    Composition,
    Shared,
    Main,
    /// A crate root, the entry of a module, catalogs.
    Other,
}

impl Layer {
    /// The layer of the module these segments name, from the root of a crate.
    pub(super) fn of(segments: &[&str]) -> Layer {
        match segments {
            [COMPOSITION, ..] => Layer::Composition,
            [SHARED, ..] => Layer::Shared,
            [MAIN] => Layer::Main,
            [_, DOMAIN, ..] => Layer::Domain,
            [_, APPLICATION, ..] => Layer::Application,
            [_, INFRASTRUCTURE, side, ..] if *side == INBOUND => Layer::Inbound,
            [_, INFRASTRUCTURE, side, ..] if *side == OUTBOUND => Layer::Outbound,
            _ => Layer::Other,
        }
    }

    /// The layers a unit of this one may depend on.
    fn seen(self) -> &'static [Layer] {
        use Layer::{Application, Composition, Domain, Inbound, Main, Other, Outbound, Shared};
        match self {
            Domain => &[Domain, Other],
            Application => &[Domain, Application, Shared, Other],
            Inbound => &[Domain, Application, Shared, Inbound, Other],
            Outbound => &[Domain, Application, Shared, Outbound, Other],
            Composition => &WIRED,
            Main => &[Composition],
            Shared => &[Shared],
            Other => &[Domain, Application, Inbound, Outbound, Shared, Main, Other],
        }
    }

    /// ARC-1: whether a unit of this layer may depend on these segments.
    pub(super) fn sees(self, target: &[&str]) -> bool {
        let fake = self == Layer::Composition && target.contains(&FAKES);
        self.seen().contains(&Layer::of(target)) && !fake
    }

    /// The layer that may do no input or output.
    pub(super) fn is_pure(self) -> bool {
        self == Layer::Domain
    }

    /// The layers that list the crates they may use.
    pub(super) fn is_core(self) -> bool {
        matches!(self, Layer::Domain | Layer::Application)
    }

    pub(super) fn said(self) -> &'static str {
        match self {
            Layer::Domain => "domain",
            Layer::Application => "application",
            Layer::Inbound => "in/",
            Layer::Outbound => "out/",
            Layer::Composition => "composition",
            Layer::Shared => "shared",
            Layer::Main => "main",
            Layer::Other => "this unit",
        }
    }
}
