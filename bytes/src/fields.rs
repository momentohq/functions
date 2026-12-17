/// Name/value pairs held on the host, such as request headers or query parameters.
///
/// Nothing is copied into your function's memory until you ask for it, and every
/// method can be called as often as you like.
///
/// Values are returned as text. Bytes that are not valid UTF-8 are replaced with
/// U+FFFD.
pub struct Fields {
    resource: crate::wit::momento::bytes::bytes::Fields,
}

impl Fields {
    /// The first value for `name`, if there is one.
    pub fn get(&self, name: &str) -> Option<String> {
        self.resource.get(name).into_iter().next().map(text)
    }

    /// Every value for `name`, in arrival order.
    pub fn get_all(&self, name: &str) -> Vec<String> {
        self.resource.get(name).into_iter().map(text).collect()
    }

    /// Every name/value pair, in arrival order. A repeated name appears once per value.
    pub fn entries(&self) -> Vec<(String, String)> {
        self.resource
            .entries()
            .into_iter()
            .map(|(name, value)| (name, text(value)))
            .collect()
    }
}

fn text(value: Vec<u8>) -> String {
    String::from_utf8(value)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

impl From<crate::wit::momento::bytes::bytes::Fields> for Fields {
    fn from(resource: crate::wit::momento::bytes::bytes::Fields) -> Self {
        Self { resource }
    }
}

impl std::fmt::Debug for Fields {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fields").finish_non_exhaustive()
    }
}
