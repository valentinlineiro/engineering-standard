//! Where in a product a module stands, by its path.

const COMPOSITION: &str = "composition";
const SHARED: &str = "shared";
const INFRASTRUCTURE: &str = "infrastructure";
const DOMAIN: &str = "domain";
const APPLICATION: &str = "application";
const INBOUND: &str = "in";
const OUTBOUND: &str = "out";
const MAIN: &str = "main";
const CATALOGS: &str = "catalogs";
const GLOB: &str = "*";
const FAKES: &str = "fakes";

/// What the composition may depend on: everything but `main`.
const WIRED: &[Layer] = &[
    Layer::Domain,
    Layer::Application,
    Layer::Inbound,
    Layer::Outbound,
    Layer::Infrastructure,
    Layer::Composition,
    Layer::Shared,
    Layer::Catalogs,
    Layer::Other,
];
const BY_APPLICATION: &[Layer] = &[Layer::Domain, Layer::Shared, Layer::Other];
/// What the entry of a module or a crate root may depend on.
const ROOTED: &[Layer] = &[
    Layer::Domain,
    Layer::Application,
    Layer::Inbound,
    Layer::Outbound,
    Layer::Infrastructure,
    Layer::Shared,
    Layer::Other,
];
/// What `infrastructure/` may depend on besides its own side.
const AROUND: &[Layer] = &[
    Layer::Domain,
    Layer::Application,
    Layer::Shared,
    Layer::Catalogs,
    Layer::Other,
];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layer {
    Domain,
    Application,
    Inbound,
    Outbound,
    /// `infrastructure/` on neither side.
    Infrastructure,
    Composition,
    Shared,
    Catalogs,
    Main,
    /// A crate root or the entry of a module.
    Other,
}

impl Layer {
    /// The layer of the module these segments name, from the root of a crate.
    pub(super) fn of(segments: &[&str]) -> Layer {
        match segments {
            [COMPOSITION, ..] => Layer::Composition,
            [SHARED, ..] => Layer::Shared,
            [CATALOGS, ..] => Layer::Catalogs,
            [MAIN] => Layer::Main,
            [_, DOMAIN, ..] => Layer::Domain,
            [_, APPLICATION, ..] => Layer::Application,
            [_, INFRASTRUCTURE, rest @ ..] => Layer::side(rest),
            _ => Layer::Other,
        }
    }

    fn side(rest: &[&str]) -> Layer {
        match rest.first() {
            Some(&INBOUND) => Layer::Inbound,
            Some(&OUTBOUND) => Layer::Outbound,
            _ => Layer::Infrastructure,
        }
    }

    /// The layers a unit of this one may depend on, its own apart.
    fn seen(self) -> &'static [Layer] {
        match self {
            Layer::Domain => &[Layer::Other],
            Layer::Application => BY_APPLICATION,
            Layer::Inbound | Layer::Outbound | Layer::Infrastructure => AROUND,
            Layer::Composition => WIRED,
            Layer::Main => &[Layer::Composition],
            Layer::Shared => &[],
            Layer::Catalogs => &[Layer::Shared, Layer::Other],
            Layer::Other => ROOTED,
        }
    }

    /// ARC-1: whether a unit of this layer may depend on these segments. A glob
    /// over what has no layer reaches everything under it.
    pub(super) fn sees(self, target: &[&str]) -> bool {
        let other = Layer::of(target);
        let fake = self == Layer::Composition && target.contains(&FAKES);
        let wide = target.last() == Some(&GLOB) && other == Layer::Other;
        let whole = wide && self.is_layered();
        (self == other || self.seen().contains(&other)) && !fake && !whole
    }

    /// The layers a glob over a module would break.
    fn is_layered(self) -> bool {
        use Layer::{Application, Domain, Inbound, Outbound};
        matches!(self, Domain | Application | Inbound | Outbound)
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
            Layer::Infrastructure => "infrastructure",
            Layer::Composition => "composition",
            Layer::Shared => "shared",
            Layer::Catalogs => "catalogs",
            Layer::Main => "main",
            Layer::Other => "this unit",
        }
    }
}
