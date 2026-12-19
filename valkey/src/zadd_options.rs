use crate::CommandBuilder;

/// Options for [`Client::zadd`](crate::Client::zadd).
///
/// By default every member is written, and the new ones are counted. There is one
/// condition: setting another replaces it.
#[derive(Debug, Default, Clone, Copy)]
pub struct ZAddOptions {
    condition: Option<&'static str>,
    count_changed: bool,
}

impl ZAddOptions {
    /// Write every member, and count the new ones.
    pub fn new() -> Self {
        Self::default()
    }

    /// Only add new members. Leave existing ones alone.
    pub fn if_absent(self) -> Self {
        self.condition("NX")
    }

    /// Only update existing members. Add no new ones.
    pub fn if_present(self) -> Self {
        self.condition("XX")
    }

    /// Only update existing members whose score would go up. New members are still added.
    pub fn if_greater(self) -> Self {
        self.condition("GT")
    }

    /// Only update existing members whose score would go down. New members are still added.
    pub fn if_less(self) -> Self {
        self.condition("LT")
    }

    /// Count members whose score changed along with the new ones.
    pub fn count_changed(mut self) -> Self {
        self.count_changed = true;
        self
    }

    fn condition(mut self, condition: &'static str) -> Self {
        self.condition = Some(condition);
        self
    }

    pub(crate) fn append_to(self, command: CommandBuilder) -> CommandBuilder {
        command
            .with_all(self.condition)
            .with_all(self.count_changed.then_some("CH"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    #[test]
    fn options_follow_the_key() {
        let words = |options: ZAddOptions| options.append_to(Command::builder("ZADD")).words();
        assert_eq!(words(ZAddOptions::new()), "ZADD");
        assert_eq!(
            words(ZAddOptions::new().if_absent().if_greater().count_changed()),
            "ZADD GT CH"
        );
    }
}
