//! Platform service host integrations.
mod windows;

pub(crate) use windows::run;

#[cfg(test)]
mod tests;