use gate::checks::domain::shared::ReadError;
use gate::checks::infrastructure::out::secrets::config::open;

#[test]
fn shouldDropPrefilterWhenTheConfigurationHasOne() {
    let expected = Ok("title = 'x'\nfilter = '''\ny\n'''\n[[rules]]\n".to_string());
    let result = open(
        "title = 'x'\nprefilter = '''\nmatchesAny(p, [\n  `a`,\n])\n\n'''\nfilter = '''\ny\n'''\n[[rules]]\n",
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseConfigurationWhenThereIsNoPrefilterToRemove() {
    let expected = Err(ReadError {
        message: "no prefilter to remove".to_string(),
    });
    let result = open("title = 'x'\n[[rules]]\nprefilter = '''\na\n'''\n");
    assert_eq!(result, expected);
}

#[test]
fn shouldRefuseConfigurationWhenPrefilterDoesNotEnd() {
    let expected = Err(ReadError {
        message: "no prefilter to remove".to_string(),
    });
    let result = open("prefilter = '''\nmatchesAny(p, [])\n");
    assert_eq!(result, expected);
}
