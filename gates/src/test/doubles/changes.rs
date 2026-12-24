use gate::docs::application::changes::Changes;
use gate::docs::domain::change::Change;
use gate::docs::domain::shared::ReadError;

pub struct UnreadableChanges;

impl Changes for UnreadableChanges {
    fn since(&self, _base: &str) -> Result<Change, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }
}
