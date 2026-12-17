use std::{collections::HashMap, rc::Rc};

use crate::wit::momento::bytes::bytes::Fields as WitFields;

/// Read-only name/value pairs held by the host, such as HTTP headers.
///
/// Nothing is copied into your function's memory until you ask for it, and every
/// accessor can be called again.
///
/// Cloning is cheap: clones share the same host resource.
#[derive(Clone)]
pub struct Fields {
    inner: Rc<WitFields>,
}

impl Fields {
    /// Every value for `name`, in arrival order. Empty if absent.
    pub fn get(&self, name: &str) -> Vec<Vec<u8>> {
        self.inner.get(name)
    }

    /// The first value for `name`, if any.
    pub fn get_first(&self, name: &str) -> Option<Vec<u8>> {
        self.get(name).into_iter().next()
    }

    /// Every name/value pair.
    pub fn entries(&self) -> Vec<(String, Vec<u8>)> {
        self.inner.entries()
    }

    /// All pairs as strings, converting values lossily from UTF-8. When a name has
    /// several values, the first one wins.
    pub fn to_string_map(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for (name, value) in self.entries() {
            map.entry(name)
                .or_insert_with(|| String::from_utf8_lossy(&value).into_owned());
        }
        map
    }
}

impl From<WitFields> for Fields {
    fn from(inner: WitFields) -> Self {
        Self {
            inner: Rc::new(inner),
        }
    }
}
