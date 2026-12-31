use gate::checks::domain::agents::{Form, Named, unfixed};

/// A tag at an address and a commit at it.
const TAG: &str = "git+https://host/o/r@1.2.3";
const PINNED: &str = "git+https://host/o/r@bbf0250c9672175517039bce8e01e0ec1dfc7b23";

/// Names of one form, fixed and loose.
struct Given {
    form: Form,
    identifiers: &'static [&'static str],
}

fn loose(given: Given) -> Vec<String> {
    let Given { form, identifiers } = given;
    let named = identifiers.iter().map(|identifier| Named {
        path: "p".to_string(),
        identifier: identifier.to_string(),
        form,
    });
    let named: Vec<Named> = named.collect();
    let kept = named.iter().filter(|named| !named.is_fixed());
    kept.map(|named| named.identifier.clone()).collect()
}

#[test]
fn shouldReportEachVersionWhenItIsNotExact() {
    let expected = ["latest", "2.1", "^2.1.0", "2.1.x", "2.1.0-"];
    let result = loose(Given {
        form: Form::Version,
        identifiers: &[
            "2.1.345",
            "3.0.0-beta.1",
            "latest",
            "2.1",
            "^2.1.0",
            "2.1.x",
            "2.1.0-",
        ],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachReferenceWhenItNamesNoCommitOrDigest() {
    let expected = ["a/b@v1", "a/b@bbf0250", "plugin@market"];
    let result = loose(Given {
        form: Form::Commit,
        identifiers: &[
            "a/b@bbf0250c9672175517039bce8e01e0ec1dfc7b23",
            "bbf0250c9672175517039bce8e01e0ec1dfc7b23",
            "s@sha256:ae700e8ead0ca546017716bb07d708b13647de63e0cb9218eed14f3ec59139d6",
            "a/b@v1",
            "a/b@bbf0250",
            "plugin@market",
        ],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEachPackageWhenItStatesNoExactVersion() {
    let expected = ["server", "@scope/server", "server@latest", "1.2.3", TAG];
    let result = loose(Given {
        form: Form::Package,
        identifiers: &[
            "@scope/server@1.2.3",
            "server==1.2.3",
            "server",
            "@scope/server",
            "server@latest",
            "1.2.3",
            TAG,
            PINNED,
        ],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheNameWhenNothingCanFixIt() {
    let expected = 1;
    let result = unfixed(&[Named {
        path: "p".to_string(),
        identifier: "x@1.2.3".to_string(),
        form: Form::Unfixable,
    }])
    .violations
    .len();
    assert_eq!(result, expected);
}
