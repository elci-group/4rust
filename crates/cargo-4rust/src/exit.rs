//! Exit-code classification (directive §10.2).

/// Exit codes other elci-group tools rely on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    Problem = 1,
    Environment = 3,
    Internal = 4,
}

/// An error with the exit code it maps to.
#[derive(Debug)]
pub struct Failure {
    pub code: Code,
    pub error: anyhow::Error,
}

impl Failure {
    pub fn problem(error: impl Into<anyhow::Error>) -> Self {
        Self {
            code: Code::Problem,
            error: error.into(),
        }
    }
    pub fn environment(error: impl Into<anyhow::Error>) -> Self {
        Self {
            code: Code::Environment,
            error: error.into(),
        }
    }
    pub fn internal(error: impl Into<anyhow::Error>) -> Self {
        Self {
            code: Code::Internal,
            error: error.into(),
        }
    }
}

/// Converts a fallible step into a [`Failure`] with the given code.
pub trait Classify<T> {
    fn or_env(self) -> Result<T, Failure>;
    fn or_internal(self) -> Result<T, Failure>;
}

impl<T, E: Into<anyhow::Error>> Classify<T> for Result<T, E> {
    fn or_env(self) -> Result<T, Failure> {
        self.map_err(Failure::environment)
    }
    fn or_internal(self) -> Result<T, Failure> {
        self.map_err(Failure::internal)
    }
}
