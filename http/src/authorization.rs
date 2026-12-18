use crate::{IamRole, wit::momento::http::http};

/// Authorization strategy for an HTTP request.
pub enum Authorization {
    /// No special authorization. You can still include an `Authorization` header yourself.
    None,
    /// Federate into an IAM role and SigV4-sign the request with it.
    Federated(IamRole),
}

impl From<Authorization> for http::Authorization {
    fn from(authorization: Authorization) -> Self {
        match authorization {
            Authorization::None => http::Authorization::None,
            Authorization::Federated(role) => http::Authorization::Federated(role.into()),
        }
    }
}
