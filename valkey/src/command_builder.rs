use momento_functions_bytes::Data;

use crate::Command;

/// A builder for fully custom Valkey commands.
///
/// Obtain one via [`Command::builder`].
pub struct CommandBuilder {
    pub(crate) command: String,
    pub(crate) arguments: Vec<Data>,
}

impl CommandBuilder {
    /// Append an argument to the command.
    ///
    /// Your contract for argument types and ordering is between you and Valkey —
    /// nothing here is validated.
    pub fn argument(&mut self, argument: impl Into<Data>) -> &mut Self {
        self.arguments.push(argument.into());
        self
    }
}

impl From<CommandBuilder> for Command {
    fn from(builder: CommandBuilder) -> Self {
        Self {
            command: builder.command,
            arguments: builder.arguments,
        }
    }
}
