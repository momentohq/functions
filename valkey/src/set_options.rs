use std::time::{Duration, SystemTime};

use momento_functions_bytes::{Data, encoding::Encode};

use crate::{CommandBuilder, SetExpiry};

/// Options for [`Client::set`](crate::Client::set).
///
/// By default the value is always written and never expires. There is one expiry and one
/// condition: setting another replaces it.
#[derive(Debug, Default)]
pub struct SetOptions {
    expiry: Option<SetExpiry>,
    condition: Vec<Data>,
}

impl SetOptions {
    /// Always write, and never expire.
    pub fn new() -> Self {
        Self::default()
    }

    /// Expire this long from now. Valkey refuses zero.
    pub fn ttl(self, ttl: Duration) -> Self {
        self.expiry(SetExpiry::In(ttl))
    }

    /// Expire at this moment.
    ///
    /// With one that has already passed, the value is not kept and any existing one is
    /// deleted, yet [`Client::set`](crate::Client::set) still returns `true`.
    pub fn expire_at(self, time: SystemTime) -> Self {
        self.expiry(SetExpiry::At(time))
    }

    /// Keep the expiry the key already has.
    pub fn keep_ttl(self) -> Self {
        self.expiry(SetExpiry::Keep)
    }

    /// Write only if the key does not exist.
    pub fn if_absent(self) -> Self {
        self.condition(vec!["NX".into()])
    }

    /// Write only if the key exists.
    pub fn if_present(self) -> Self {
        self.condition(vec!["XX".into()])
    }

    /// Write only if the key currently holds exactly this value. If encoding it fails,
    /// returns an error.
    pub fn if_equal<V: Encode>(self, current: V) -> Result<Self, V::Error> {
        let current = current.try_serialize()?;
        Ok(self.condition(vec!["IFEQ".into(), current]))
    }

    fn expiry(mut self, expiry: SetExpiry) -> Self {
        self.expiry = Some(expiry);
        self
    }

    fn condition(mut self, condition: Vec<Data>) -> Self {
        self.condition = condition;
        self
    }

    pub(crate) fn append_to(self, command: CommandBuilder) -> CommandBuilder {
        let command = command.with_all(self.condition);
        match self.expiry {
            Some(expiry) => expiry.append_to(command),
            None => command,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::UNIX_EPOCH;

    use super::*;
    use crate::Command;

    fn words(options: SetOptions) -> String {
        options.append_to(Command::builder("SET")).words()
    }

    #[test]
    fn options_follow_the_value() {
        let options = SetOptions::new;
        assert_eq!(words(options()), "SET");
        assert_eq!(
            words(options().if_absent().ttl(Duration::from_secs(1))),
            "SET NX PX 1000"
        );
        assert_eq!(words(options().if_present().keep_ttl()), "SET XX KEEPTTL");
        let Ok(if_old) = options().if_equal("old");
        assert_eq!(words(if_old.expire_at(UNIX_EPOCH)), "SET IFEQ old PXAT 0");
    }

    #[test]
    fn the_last_condition_and_expiry_win() {
        let Ok(if_old) = SetOptions::new().if_equal("old");
        let options = if_old.if_absent().ttl(Duration::from_secs(1)).keep_ttl();
        assert_eq!(words(options), "SET NX KEEPTTL");
    }
}
