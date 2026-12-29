use gate::checks::application::parser::Parser;
use gate::checks::infrastructure::out::language::Rust;

/// The line and depth of what nests more than two deep.
fn deep(text: &str) -> Vec<(usize, usize)> {
    let language = Rust;
    let functions = language.facts(text).expect("facts").form.measured.functions;
    let found = functions.into_iter();
    let found = found.map(|found| (found.line, found.size.nesting));
    found.filter(|(_, nesting)| *nesting > 2).collect()
}

#[test]
fn shouldChargeTheOutermostClosureWhenNoFunctionIsAround() {
    let expected = vec![(1, 3)];
    let result = deep("static A: B = B::new(|| { for c in d { if e { g(|| while h {}) } } });\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldChargeTheOutermostConstructWhenTheBlockSpansLines() {
    let expected = vec![(2, 3)];
    let result = deep(
        "const A: u8 = {\n    while b {\n        if c {\n            loop {}\n        }\n    }\n};\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldChargeOnceWhenClosuresStandInADeepBlock() {
    let expected = vec![(2, 3)];
    let result = deep(
        "const A: u8 = {\n    while b {\n        if c {\n            g(|| if x {});\n            \
         g(|| if y {});\n        }\n    }\n    0\n};\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldChargeNothingWhenAMacroRepetitionDoesNotParse() {
    let expected = Vec::<(usize, usize)>::new();
    let result = deep(
        "macro_rules! m {\n    ($($n:ident -> $t:ty),*) => {\n        $(pub fn $n() -> $t {\n            \
         if a() {\n                return 1;\n            } else if c() {\n                return 2;\n            \
         } else {\n                b();\n            }\n            for x in 0..3 {\n                \
         if x > 1 {\n                    b();\n                }\n            }\n            2\n        \
         })*\n    };\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldChargeNothingWhenAConditionalMacroWrapsItems() {
    let expected = Vec::<(usize, usize)>::new();
    let result = deep(
        "cfg_if! {\n    if #[cfg(unix)] {\n        const A: u8 = match x { _ => if b { 1 } else { 2 } };\n    \
         } else { const A: u8 = 1; }\n}\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldCountOnlyParsedConstructsWhenAConditionalMacroWrapsAMacro() {
    let expected = Vec::<(usize, usize)>::new();
    let result = deep(
        "cfg_if! {\n    if #[cfg(unix)] {\n        macro_rules! m { () => { if a { if b {} } }; }\n    }\n}\n",
    );
    assert_eq!(result, expected);
}
