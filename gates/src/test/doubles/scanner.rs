use gate::checks::application::scanner::Scanner;
use gate::checks::domain::secrets::Leak;
use gate::checks::domain::shared::ReadError;

pub struct SilentScanner;

impl Scanner for SilentScanner {
    fn leaks(&self) -> Result<Vec<Leak>, ReadError> {
        Ok(Vec::new())
    }
}

pub struct UnreadableScanner;

impl Scanner for UnreadableScanner {
    fn leaks(&self) -> Result<Vec<Leak>, ReadError> {
        Err(ReadError {
            message: "boom".to_string(),
        })
    }
}
