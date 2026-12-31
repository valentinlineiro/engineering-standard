use crate::doubles::repository::UnreadableRepository;
use crate::doubles::sources::reading;
use gate::checks::application::check_files::check_files;
use gate::checks::domain::shared::ReadError;

#[test]
fn shouldNotAssessTheUnitsWhenTheRepositoryIsUnreadable() {
    let expected = Some(Some(ReadError {
        message: "boom".to_string(),
    }));
    let result = check_files(&reading(Box::new(UnreadableRepository)))
        .into_iter()
        .map(|ran| ran.outcome.err())
        .next();
    assert_eq!(result, expected);
}
