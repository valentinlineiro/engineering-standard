use gate::checks::application::changes::Changes;
use gate::checks::domain::change::Change;
use gate::checks::domain::shared::ReadError;

pub struct UnreadableChanges;

impl Changes for UnreadableChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }
}
