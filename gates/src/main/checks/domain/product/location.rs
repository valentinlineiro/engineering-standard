//! Where in a product a module stands, by its path.

const COMPOSITION: &str = "composition";
const SHARED: &str = "shared";
const INFRASTRUCTURE: &str = "infrastructure";
const DOMAIN: &str = "domain";
const APPLICATION: &str = "application";
const INBOUND: &str = "in";
const OUTBOUND: &str = "out";
const MAIN: &str = "main";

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

    /// ARC-1: whether a unit of this layer may depend on one of that layer.
    pub(super) fn sees(self, other: Layer) -> bool {
        let inner = matches!(other, Layer::Domain | Layer::Application | Layer::Shared);
        match self {
            Layer::Domain => other == Layer::Domain || other == Layer::Other,
            Layer::Application => {
                matches!(other, Layer::Domain | Layer::Shared | Layer::Other) || self == other
            }
            Layer::Inbound | Layer::Outbound => inner || self == other || other == Layer::Other,
            Layer::Composition => other != Layer::Main,
            Layer::Main => other == Layer::Composition,
            Layer::Shared => other == Layer::Shared,
            Layer::Other => other != Layer::Composition,
        }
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
