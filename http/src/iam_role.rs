use crate::wit::momento::http::http;

/// An IAM role for Momento to federate into and SigV4-sign the request with.
pub struct IamRole {
    /// The ARN of the IAM role.
    pub role_arn: String,
    /// The AWS service the request is signed for, e.g. "s3".
    pub service: String,
}

impl From<IamRole> for http::IamRole {
    fn from(role: IamRole) -> Self {
        http::IamRole {
            role_arn: role.role_arn,
            service: role.service,
        }
    }
}
