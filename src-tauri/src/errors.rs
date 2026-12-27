use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum IpcErrorCode {
    Validation,
    NotFound,
    Conflict,
    Persistence,
    Internal,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    code: IpcErrorCode,
    message: String,
}

impl IpcError {
    pub fn validation(message: &'static str) -> Self {
        Self {
            code: IpcErrorCode::Validation,
            message: message.to_owned(),
        }
    }

    pub fn not_found(message: &'static str) -> Self {
        Self {
            code: IpcErrorCode::NotFound,
            message: message.to_owned(),
        }
    }

    pub fn conflict(message: &'static str) -> Self {
        Self {
            code: IpcErrorCode::Conflict,
            message: message.to_owned(),
        }
    }

    pub fn persistence() -> Self {
        Self {
            code: IpcErrorCode::Persistence,
            message: "GameVault could not save the library change.".to_owned(),
        }
    }

    pub fn internal() -> Self {
        Self {
            code: IpcErrorCode::Internal,
            message: "GameVault could not complete the request.".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::IpcError;

    #[test]
    fn safe_errors_serialize_with_the_typed_wire_shape() {
        let persistence = serde_json::to_value(IpcError::persistence())
            .expect("persistence error should serialize");
        assert_eq!(
            persistence,
            serde_json::json!({
                "code": "persistence",
                "message": "GameVault could not save the library change."
            })
        );

        let validation = serde_json::to_value(IpcError::validation("Title is required."))
            .expect("validation error should serialize");
        assert_eq!(
            validation,
            serde_json::json!({
                "code": "validation",
                "message": "Title is required."
            })
        );
    }
}
