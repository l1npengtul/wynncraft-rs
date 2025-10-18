use std::fmt::{Debug, Display, Formatter};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ApiHideable<T> where T: Serialize + DeserializeOwned {
    NotHidden(T),
    Error {
        error: String
    },
    #[default]
    None,
    Redacted(String),
}

impl<T> ApiHideable<T> {
    pub fn is_hidden(&self) -> bool {
        match self {
            ApiHideable::NotHidden(_) => false,
            ApiHideable::None | ApiHideable::Error { .. } | ApiHideable::Redacted(_) => true,
        }
    }
}

impl<T> Clone for ApiHideable<T> where T: Clone +  {
    fn clone(&self) -> Self {
        match self {
            ApiHideable::NotHidden(v) => {
                ApiHideable::NotHidden(v.clone())
            }
            ApiHideable::Error { error } => {
                ApiHideable::Error{ error: error.clone() }
            }
            ApiHideable::None => ApiHideable::None,
            ApiHideable::Redacted(a) => {
                ApiHideable::Redacted(a.clone())
            }
        }
    }
}

impl<T> Debug for ApiHideable<T> where T: Debug {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiHideable::NotHidden(v) => {
                        write!(f, "{v:?}")
                    }
            ApiHideable::Error{ error } => {
                        write!(f, "Error: {error}")
                    }
            ApiHideable::None => {
                        write!(f, "Error: Hidden")

                    }
            ApiHideable::Redacted(_) => write!(f, "Error: Redacted"),
        }
    }
}

impl<T> PartialEq for ApiHideable<T> where T: PartialEq {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ApiHideable::NotHidden(a), ApiHideable::NotHidden(b)) => a == b,
            (ApiHideable::Error { error: a }, ApiHideable::Error {error: b}) => a == b,
            (ApiHideable::None, ApiHideable::None) => true,
            (ApiHideable::Redacted(a), ApiHideable::Redacted(b)) => a == b,
            (_, _) => false,
        }
    }
}

impl<T> From<ApiHideable<T>> for Option<T> {
    fn from(value: ApiHideable<T>) -> Self {
        match value {
            ApiHideable::NotHidden(t) => Some(t),
            ApiHideable::Error { .. } | ApiHideable::None | ApiHideable::Redacted(_) => None,
        }
    }
}

#[cfg(test)]
mod test {
    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    use crate::utils::visibility::ApiHideable;

    #[test]
    pub fn test_redacted() {

        #[derive(Debug, Serialize, Deserialize)]
        struct RedactedUuid {
            uuid: ApiHideable<Uuid>
        }

        let json_redacted = r#"
{
    "uuid": "redacted"
}
        "#;
        let json_uuid = r#"
{
    "uuid": "c44d019b-0abb-46bb-8ec5-5db0fce9dd87"
}
        "#;

        let redacted_uuid = serde_json::from_str::<RedactedUuid>(json_redacted).unwrap();
        println!("{redacted_uuid:?}");

        let nonredacted = serde_json::from_str::<RedactedUuid>(json_uuid).unwrap();
        println!("{nonredacted:?}");

    }
}