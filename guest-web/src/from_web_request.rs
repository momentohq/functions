use momento_functions_bytes::{Data, encoding::Extract};

use crate::{WebRequest, WebResponse};

/// What a function implemented with the [crate::invoke!] macro can accept as its
/// request: a body, or a [WebRequest] carrying one.
///
/// `TVia` only tells the two apart; you never name it.
pub trait FromWebRequest<TVia>: Sized {
    /// On failure, the response that answers the request instead of the function.
    fn from_web_request(request: WebRequest<Data>) -> Result<Self, WebResponse>;
}

#[doc(hidden)]
pub struct ViaBody;

#[doc(hidden)]
pub struct ViaRequest;

impl<TBody: Extract> FromWebRequest<ViaBody> for TBody {
    fn from_web_request(request: WebRequest<Data>) -> Result<Self, WebResponse> {
        request.extract_body().map(WebRequest::into_body)
    }
}

impl<TBody: Extract> FromWebRequest<ViaRequest> for WebRequest<TBody> {
    fn from_web_request(request: WebRequest<Data>) -> Result<Self, WebResponse> {
        request.extract_body()
    }
}
